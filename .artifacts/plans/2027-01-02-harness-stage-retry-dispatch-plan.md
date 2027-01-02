# [Plan] Harness Stage Retry — Implementation Dispatch Plan & Agent Prompts

- **Date**: 2027-01-02
- **Kind**: dispatch plan — the three-stage agent prompts (planning →
  implementation → review) for **one chunk**: the bounded re-spawn of
  a stage agent that died a classified death (the output cap, a
  provider stream error) before writing its hand-off report — the
  retry half of #2514, with #2517 folded in. No code in this commit.
- **Origin**: issue #2514 and the #2518 death analysis
  (`.artifacts/reports/2027-01-02-ci-cycle-time-phases-dispatch-handoff-report.md`);
  the stage-1 plan
  `.artifacts/plans/2027-01-02-harness-stage-retry-plan.md` (its
  decisions D1–D10 are binding; planned interactively by the
  dispatcher, as the merge-queue chunks were — #2514, #2515, #2516
  name why the planner route is off).
- **Status**: READY — dispatched by the dispatcher under the operator's
  2027-01-02 ruling ("implement A through E"): stage 1 is the
  committed plan above, stages 2 and 3 run through the orchestrator
  (`dispatch run --plan <this file> --chunk 1 --from stage1_verified`).
- **Preconditions**: both landed on `main` before the lane was cut —
  #2542 (`a1f78e83c`, the execution protocols) and #2543 (`744f872e7`,
  the `[opencode]` settings); the lane
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-feat-harness-stage-retry`
  off `origin/main` at `a1f78e83c`, doctor exit 0.
- **This file is frozen once the first `dispatch run` is recorded**:
  the run row keys on the plan's sha256 — a later edit makes the
  `--from` re-entry look for a run that does not exist. Corrections
  ride the lane plan (the implementer's and reviewer's binding
  document), never this one.

## 1. Chunks & ordering

| Chunk | Origin | Branch | Covers | UX coverage | Size |
|---|---|---|---|---|---|
| 1 (#2514) | #2514's retry half; #2517; the #2518 analysis | `feat/harness-stage-retry` | Death classification from the opencode stream, the bounded re-spawn (fresh session, same lane, `STAGE_RETRY_MAX = 2`, one NOTE per decision), the typed `agent_death:<kind>` failure before any gate, `force_state` clearing `error_reason`, the law edits | none (harness internals; no user-visible surface) | one PR, ~350 lines + tests |

**Ordering.** One chunk; nothing is stacked; the PR targets `main`
alone.

**Deliberately not dispatched here** (each its own `backlog:` issue,
split from #2514 by the dispatcher): the stage wall-clock budget;
stage-1 resume-over-redo through `prepare` over an existing clean
lane. Also out: `_reconcile_stage`'s single re-spawn, a ZCode-runner
classification, a `[dispatch]` setting for the bound (lane plan §9).

**Dispatch mechanics.** Harness-dispatched (AGENTS.md §7;
`docs/agent_dispatch.org` §10): `harness dispatch run --plan <this
file> --chunk 1 --from stage1_verified` from `harness/`; the
orchestrator verifies the committed plan in the lane (stage 1's
landed fact), drives stage 2 and stage 3 with the roster, verifies
each stage's landed state, ships — pushes the branch and opens the PR
through `pr open` — watches, merges on green through the guarded
`pr merge` (`MainRed` applies), and finishes with the guarded teardown
and the at-merge closure of #2514. #2517 is closed by the dispatcher
at merge with the merge commit as evidence.

## 2. Chunk 1 — Bounded stage retry (`feat/harness-stage-retry`, #2514)

- **Covers** (normative: the lane plan
  `.artifacts/plans/2027-01-02-harness-stage-retry-plan.md` D1–D10,
  §4, §5):
  1. `AgentDeathKind` (`output_cap`, `provider`), `AgentDeath`,
     `classify_opencode_death` over the opencode JSON stream;
     `AgentExit.death` set by both opencode `_wait` closures; the
     fixture's `AgentPlaybook.death`.
  2. The retry trigger before verification (a classified death AND the
     missing hand-off block — `report_is_missing`), the loop in one
     private helper serving `_run_stage` and
     `_run_compressed_stage`: at most `STAGE_RETRY_MAX = 2`
     re-spawns per stage per walk, `STAGE_RETRY_DELAY_SECONDS = 60`
     through `seams.sleeper`, a fresh `spawn` on the untouched lane
     with the ledger's next attempt number, the `STAGE_RETRY` prompt
     part (`build_prompt(retry=)`, `render_retry_note`) and the
     `LANDED_STATE` digest when the stage landed.
  3. One NOTE per decision (`dispatch.stage_retry`, `outcome`
     `respawn` | `exhausted`); the typed failure
     `agent_death:<kind>` on exhaustion, with no gate run on a died
     stage.
  4. `force_state` clears `error_reason` (#2517).
  5. The law edits: `docs/agent_dispatch.org` §3, §4, §11's *What the
     harness owes*; `harness/README.md`.
- **Explicit non-goals**: the wall-clock budget; `prepare` over an
  existing lane; `_reconcile_stage`'s re-spawn; the fixer's death; a
  ZCode classification; a setting for the bound; a new
  `DispatchEventKind` or transition row; `dispatch resume`'s FAILED
  handling; the stage digests and their gate; any new dependency.
- **Acceptance**:
  - [ ] A stage agent that died a classified death (output cap /
    provider) before writing its report is re-spawned at most
    `STAGE_RETRY_MAX` times per stage and walk — a fresh session
    (`spawn`, never `resume`), the same lane, monotonic attempt
    numbers, one `dispatch.stage_retry` NOTE per decision, the retry
    prompt carrying the `STAGE_RETRY` part and the `LANDED_STATE`
    digest when the stage landed.
  - [ ] The exhaustion fails typed — `error_reason ==
    "agent_death:<kind>"`, verdict FAILED — and no stage gate runs on
    a died stage.
  - [ ] Every other stage exit takes exactly today's path: an
    unclassified death without a report still fails `verify:…`; a
    classified death whose report is present is judged by
    verification; no existing test is weakened.
  - [ ] `force_state` leaves `error_reason` NULL.
  - [ ] `docs/agent_dispatch.org` §3, §4 and §11 and the README state
    the landed behaviour; the stage digests and
    `scripts/stage-digest-check.sh` are untouched and the drift gate
    passes.
  - [ ] The harness gates are green (`ruff check`, `ruff format
    --check`, `mypy`, `pytest`); typed assertions only; no sleep, no
    network, no wall-clock read.

**Prompt 1.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 1 of the harness stage-retry implementation dispatch plan ("bounded stage retry", branch feat/harness-stage-retry, issue #2514) in the taskboard repo.

Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-feat-harness-stage-retry on branch feat/harness-stage-retry, prepared for this run by the harness's orchestrator off the fetched origin/main. THE CWD TRAP: your shell resets cwd on EVERY command — start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-feat-harness-stage-retry && `. If the worktree is missing, STOP and report — never recreate it. Never read or measure code in the main checkout /home/viktoria/src/taskboard and never run a script from there; scratch files go under /var/tmp, never /tmp.

Precondition: `git rev-parse --abbrev-ref HEAD` prints feat/harness-stage-retry, and #2542 and #2543 have landed — `git log --oneline -6` shows their commits (a1f78e83c, 744f872e7). If not, STOP and report instead of planning.

Note: the dispatcher planned this chunk interactively; the committed plan .artifacts/plans/2027-01-02-harness-stage-retry-plan.md IS the stage-1 deliverable. This prompt exists so a re-dispatch of stage 1 has one; dispatched, it re-reads that plan against the code and amends it (a new commit, a recorded reason per change) instead of writing a second plan.

1. Read, in order: .artifacts/templates/stage-digests/planner.md; AGENTS.md §5, §7, §8; docs/agent_dispatch.org §2, §3, §4, §5 and §11; the dispatch plan .artifacts/plans/2027-01-02-harness-stage-retry-dispatch-plan.md §1 and §2 (the Acceptance list is what stage 3 will review against); then the lane plan in full and the seams it cites by name (dispatch/orchestrator.py `_run_stage`, `_run_compressed_stage`, `_reconcile_stage`; dispatch/agents.py `AgentExit`, `parse_opencode_events`; dispatch/verify.py `_parsed_report`, `_verify_stage2`; prompts/assemble.py `build_prompt`; dispatch/ledger.py `force_state`; tests/fixtures/agent_runner.py).
2. Re-derive every fact the lane plan states against the code you read; where the code differs, the landed names win — amend the plan with a recorded decision and a reason. Settle with a recorded decision each: the classification rule, the trigger's two facts, the bound's scope (per stage, per walk), the untouched lane, the prompt part and its text, the NOTE shape, the typed failure, the `force_state` change, the helper's boundaries, and the test catalogue (every test named at the lowest layer that observes its behaviour, typed assertions, no sleeps) with the RED→GREEN order.
3. Commit: `docs(plan): <subject> (#2514)` with a body — only if you amended the plan. No implementation; no push; never --no-verify. You need no cargo command; if you ever run one it goes through scripts/memory-gate.sh.
4. Backlog duty: see every out-of-scope finding reach the tracker autonomously (AGENTS.md §7 standing authorization) — open or comment on `backlog:` GitHub issues when your session can call `gh`; a harness-dispatched stage puts each finding in the report block's `out_of_scope` instead (ruling Q5, #2395). "No push" never means "no issues"; report the numbers where filing happened.

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` carrying: v: 1, chunk: 1, stage: 1, status (done | blocked | deferred), commits (shas), gates (a list of {cmd, exit, passed, failed}), tests_added, goldens_touched (an empty list), deviations, out_of_scope (a list of {title, body}), blocker. The harness parses this block — produce it exactly.

Report: plan path, the decisions you amended, risks, estimated diff size.
```

**Prompt 1.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 1 of the harness stage-retry implementation dispatch plan ("bounded stage retry", branch feat/harness-stage-retry, issue #2514).

DISCIPLINE (binding — AGENTS.md and docs/agent_dispatch.org are the law; this is the restatement):
- Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-feat-harness-stage-retry on branch feat/harness-stage-retry. THE CWD TRAP: your shell resets cwd on EVERY command — start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-feat-harness-stage-retry && `. The orchestrator prepared your worktree; if it is missing, STOP and report — never recreate it. Never read or measure code in the main checkout /home/viktoria/src/taskboard and never run a script from there; scratch files go under /var/tmp, never /tmp.
- Do not stage any Rust-relevant path (.rs, Cargo.toml, Cargo.lock, .cargo/*.toml) — that would turn the pre-commit hook into a gated clippy build. This chunk needs none; if you find it does, STOP and report instead. If you ever run cargo it goes through scripts/memory-gate.sh — never bare, never --no-verify.
- The harness's own gates, from harness/: `uv run ruff check .`, `uv run ruff format --check .`, `uv run mypy .`, `uv run pytest .` — fast enough for the foreground; run them after every change. Quote every command you ran with its exit code.
- Long commands (>~5 min or >~600 s silent) run backgrounded with useful work between polls; no sleep-loop pollers; commit all landed work BEFORE any wait. Gate-lock deferral: when the lock is contended and no useful work remains, commit, report "gate deferred: lock held by <holder>", and end the stage. Never cargo mutants; never the coverage trio (CI's Code Coverage job is the oracle).
- Commits: `<type>(harness): <short-desc> (#2514)` plus a body; every commit stands alone; fixups are folded by amend/reword, never committed as duplicate-subject commits.
- Background hygiene: stop only background commands YOU started, by task id or PID — never by command pattern. Never print a token or credential.

1. Read, in order: .artifacts/templates/stage-digests/implementer.md; AGENTS.md §5, §7, §8; docs/agent_dispatch.org in full (§11's execution protocol binds you: read once, then write at once; files in pieces; the smallest commit first); the dispatch plan .artifacts/plans/2027-01-02-harness-stage-retry-dispatch-plan.md §1 and §2 (the Acceptance list); then the stage-1 plan .artifacts/plans/2027-01-02-harness-stage-retry-plan.md in your worktree IN FULL — its facts, decisions D1–D10, §4 (the constant and the note text, verbatim), §5 (the test catalogue) and §6 (the RED→GREEN order) are binding; a deviation needs a recorded reason in your report. Then read the seams it cites by name: dispatch/orchestrator.py (`_run_stage`, `_run_compressed_stage`, `_reconcile_stage`, `_run_agent`, `_next_attempt`, `_landed_text`, `_stage_landed`, `_fail`), dispatch/agents.py (`AgentExit`, `parse_opencode_events`, both `_wait` closures), dispatch/verify.py (`_parsed_report`, `_verify_stage2`), prompts/assemble.py (`build_prompt`, the `KIND_*` constants), dispatch/ledger.py (`force_state`), config.py, tests/fixtures/agent_runner.py, tests/fixtures/dispatch_world.py.
2. Implement exactly per the stage-1 plan, TDD: write or flip the test first, see it fail for the expected reason, then implement. A failing new test is as likely a production bug as a test bug — judge both before changing anything. Never weaken a correct test to make it pass.
3. HARNESS HARD RULES (binding): errors are typed; no test touches the network — gh is scripted, git is real only in throwaway fixture repositories; typed assertions only — never message, status, log or label text (the plan's one recorded exception is the rendered attempt numbers in `test_render_retry_note_names_the_attempts`); no sleeps and no wall-clock reads — the delay rides the injected `seams.sleeper`; mypy strict clean; the dependency set is unchanged.
4. THIS CHUNK'S OWN LAW (the plan's D1–D10): no new `DispatchEventKind`, no new transition row, no change to `dispatch resume`'s FAILED handling; `_reconcile_stage` is byte-unchanged; the retry trigger is evaluated BEFORE `verify_stage` and a died stage never reaches the gates; the re-spawn is `spawn`, never `resume`, with no git child between attempts (no stash, no reset, no checkout — grep your diff for them); the bound's count is loop-local in the walk (no ledger column, no run-row field); the stage digests and scripts/stage-digest-check.sh are untouched; the NOTE verb is `dispatch.stage_retry` with an `outcome` field; the failure reason is `agent_death:<kind>`.
5. Order of work: the plan's §6 — the ledger change first, then the classification with its tests, then `AgentExit.death` and the fixture, then the prompt part, then the helper with the loop and the NOTE in `_run_stage` and `_run_compressed_stage`, then the documents and the README. Commit after each step goes green; no WIP subjects.
6. Before every commit confirm `git diff --cached --name-only` contains no Rust-relevant path and no file under .artifacts/templates/stage-digests/.
7. No push, no PR — the orchestrator ships after your report verifies (ruling Q5; #2461). Never merge; never touch main.
8. Backlog duty: see every out-of-scope finding reach the tracker autonomously (AGENTS.md §7 standing authorization) — open or comment on `backlog:` GitHub issues when your session can call `gh`; a harness-dispatched stage puts each finding in the report block's `out_of_scope` instead (ruling Q5, #2395). "No push" never means "no issues"; report the numbers where filing happened.

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` carrying: v: 1, chunk: 1, stage: 2, status (done | blocked | deferred), commits (shas), gates (a list of {cmd, exit, passed, failed}), tests_added, goldens_touched, deviations, out_of_scope (a list of {title, body}), blocker. The harness parses this block — produce it exactly.

Report before the block: every gate command verbatim with exit code and counts, the tests you added, each deviation from the plan with its reason, the issues filed or commented.
```

**Prompt 1.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 1 of the harness stage-retry implementation dispatch plan ("bounded stage retry", branch feat/harness-stage-retry, issue #2514).

DISCIPLINE (binding — AGENTS.md and docs/agent_dispatch.org are the law; this is the restatement):
- Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-feat-harness-stage-retry on branch feat/harness-stage-retry (recreate nothing; if missing, STOP and report). THE CWD TRAP: your shell resets cwd on EVERY command — start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-feat-harness-stage-retry && `. Never read or measure code in the main checkout /home/viktoria/src/taskboard and never run a script from there; scratch under /var/tmp.
- Do not stage any Rust-relevant path (.rs, Cargo.toml, Cargo.lock, .cargo/*.toml). If `git diff --name-only origin/main...HEAD` lists one, that is a finding — this chunk has no Rust.
- The harness's own gates, from harness/: `uv run ruff check .`, `uv run ruff format --check .`, `uv run mypy .`, `uv run pytest .`; and `uv run harness commit lint --range origin/main..HEAD` — a violation is a finding; the commit-msg hook is live. Quote every command you ran with its exit code.
- Long commands (>~5 min or >~600 s silent) run backgrounded with useful work between polls; no sleep-loop pollers; commit all landed work BEFORE any wait. Gate-lock deferral: when the lock is contended and no useful work remains, commit, report "gate deferred: lock held by <holder>", and end the stage. Never cargo mutants; never the coverage trio.
- Commits: `<type>(harness): <short-desc> (#2514)` plus a body; fix every finding by amend/reword — no duplicate-subject fixups; every commit still stands alone.
- Background hygiene: stop only background commands YOU started, by task id or PID — never by command pattern. Never print a token or credential.
- Review protocol (docs/agent_dispatch.org §11): review file by file — read one file, note the findings in a scratch list under /var/tmp, move on; never hold the whole diff in one deliberation; when the per-file pass is done, fix the findings one at a time, re-run the gates, and write the report at once.

1. Read .artifacts/templates/stage-digests/reviewer.md, AGENTS.md §5, §7, §8, docs/agent_dispatch.org §2, §3, §4, §5 and §11, the dispatch plan .artifacts/plans/2027-01-02-harness-stage-retry-dispatch-plan.md §1 and §2 (the Acceptance list is your checklist; the code-quality mandate applies to you), and the stage-1 plan .artifacts/plans/2027-01-02-harness-stage-retry-plan.md in full (its decisions D1–D10 and its test catalogue are the contract the implementation must meet).

EVIDENCE BLOCK — stage 2's hand-off block, pasted by the dispatcher between the markers:
<<<EVIDENCE
(EVIDENCE)
EVIDENCE>>>
Do not re-run a command whose evidence you hold unless you doubt a specific result — then name the doubt and re-run that one thing.

2. Begin by rebasing onto main: `git fetch origin --prune`, rebase the branch onto origin/main (AGENTS.md §8's rebase dance; drop already-merged duplicates; resolve only real conflicts). Push nothing — the orchestrator ships. Then review the FULL branch diff versus the POST-rebase base (`git diff origin/main...HEAD`).
3. Functional focus — this chunk's specific traps: (a) `classify_opencode_death` reads only the stream's END — the last `step-finish` and the last parseable event; a `length` finish that a later step survived is `None`; read its tests against the two real signatures the lane plan's fact 4 quotes; (b) the retry trigger is evaluated BEFORE `verify_stage` — find the call order in the helper, and the test that proves a died stage runs no gate; (c) the bound's count is loop-local — grep the diff for any ledger column, run-row field or `UPDATE` that would persist it (none allowed) and find the re-entry test that shows a second walk counts afresh; (d) the re-spawn is `spawn`, never `resume` — read the helper's `_run_agent` call (no `session_id`, no `resume_session`) and the test that asserts both calls' verb; (e) no git child runs between attempts — grep the diff for `stash`, `reset`, `checkout` (a hit outside a comment is a finding); (f) the NOTE's shape (`verb`, `outcome`, `death`, `attempt`, `next_attempt`/`retries`) and that exactly one NOTE is written per decision; (g) `force_state`'s UPDATE sets `error_reason` to NULL and its test asserts the typed outcome; (h) `_reconcile_stage` is byte-unchanged — `git diff origin/main...HEAD -- harness/src/harness/dispatch/orchestrator.py` shows hunks only in the helper and its two callers; (i) the documents: §3's new paragraph, §4's `agent_death:*` note and §11's rewritten *What the harness owes* bullet say what the code does (the bound, the fresh session, the typed failure); the README paragraph likewise; (j) `git diff --stat origin/main...HEAD` names no file under .artifacts/templates/stage-digests/ and scripts/stage-digest-check.sh is unchanged — run `bash scripts/stage-digest-check.sh` from the worktree root and quote its exit code; (k) `build_prompt`'s part order test covers the new kind; (l) the fixture's `AgentPlaybook.death` is defaulted and no existing test changed an expectation (read `git diff origin/main...HEAD -- harness/tests/` for weakened assertions).
4. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle — for this package the SRP line is the module law of the 2026-12-29 design plan (§4): cli.py contains no logic and no subprocess, every decision is a pure function over injected seams, and a composing verb re-implements none of what it calls — in particular the helper re-implements neither `_run_agent`, `verify_stage`, `build_prompt` nor the ledger's writers; (c) a single level of abstraction per function body — the loop reads as spawn → trigger → retry-or-fail → verify. Findings are fixed on the branch like any other finding.
5. Test review is the core: no test weakened; new tests assert typed outcomes or structure, not text; no sleeps; each new test sits at the lowest layer that can observe its behaviour; no test reaches the network.
6. Your scope ENDS at the reviewed, fixed branch: do NOT push, do NOT open a PR, do NOT tear down the worktree, do NOT close issues, do NOT merge — the orchestrator ships after your report verifies, then owns the CI watch, the merge on green, the teardown and the at-merge closures (ruling Q5; #2461). Never touch main.
7. Backlog duty: see every out-of-scope finding reach the tracker autonomously (AGENTS.md §7 standing authorization) — open or comment on `backlog:` GitHub issues when your session can call `gh`; a harness-dispatched stage puts each finding in the report block's `out_of_scope` instead (ruling Q5, #2395). "No push" never means "no issues"; report the numbers where filing happened.

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` carrying: v: 1, chunk: 1, stage: 3, status, commits, gates, tests_added, goldens_touched, deviations, out_of_scope, blocker.

Report before the block: verdict, findings (functional and mandate), what you fixed. Never touch main.
```

## 3. Completion bookkeeping

- **Issues.** The PR body the orchestrator composes carries `Closes
  #2514` (the chunk heading's issue). #2517 is closed by the dispatcher
  at merge, citing the merge commit. The two split issues (the
  wall-clock budget; `prepare` over an existing lane) stay open as the
  unscheduled queue.
- **Deliberately not dispatched here**: the two split issues;
  `_reconcile_stage`'s single re-spawn; the fixer's death; a
  ZCode-runner classification; a `[dispatch]` setting for the bound.
- **What the dispatcher watches after the merge.** The next dispatched
  chunk's `agent.exit` events: a `dispatch.stage_retry` NOTE in a real
  run is the first live evidence that the classification reads the
  provider's tails — it is recorded on #2514's closure comment thread
  and on #2518 when it happens.
