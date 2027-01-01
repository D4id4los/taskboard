# [Plan] Harness Merge Queue — Implementation Dispatch Plan & Agent Prompts

- **Date**: 2027-01-02
- **Kind**: dispatch plan — three-stage agent prompts (planning →
  implementation → review) for the **4 chunks** of the harness merge
  queue: a landing gate in front of `pr merge` that lands a pull
  request directly when `main` has not moved since its evidence run,
  and otherwise as a member of a tested batch branch `queue/<n>` —
  restoring *tested == landed* under the non-strict ruleset without
  re-running a PR because another PR merged. No code in this commit.
- **Origin**: the design round
  `.artifacts/plans/2027-01-02-harness-merge-queue-design-plan.md`
  (normative sections cited per chunk below; its §13 carries the nine
  rulings Q1–Q9, every one accepted by the operator on 2027-01-02, and
  §14 the slicing this plan dispatches); the strategy plan
  `.artifacts/plans/2027-01-01-ci-cycle-time-strategy-plan.md` §6
  phase 5 (rulings Q1 and Q7); tracking issue #2500.
- **Status**: READY, awaiting the operator's **dispatch decision**
  (AGENTS.md §7: the chunking decision and the dispatch decision are
  human gates; the design and its rulings are accepted). Precondition
  for every chunk: both plans are on `main` — they ride the docs
  branch `docs/harness-merge-queue-design-2027-01-02`, whose PR the
  dispatcher merges on green before chunk 1 is dispatched. Every
  prompt is paste-ready. Deliberately **not** dispatched here: the
  flip of `QUEUE_MODE` from `shadow` to `enforce` (a human gate after
  a shadow week of `dispatch.queue` notes), joining an in-flight
  batch, parallel singleton runways, culprit attribution from the
  failing crate, an automatic re-run of a red batch, and stacked PRs
  through the queue (design §15).

## 1. Chunks & ordering

| Chunk | Origin slice (design plan) | Branch | Covers | UX coverage | Size |
|---|---|---|---|---|---|
| 1 (#2505) | §3, §4 D1, D8, D10; §5 | `dx/harness-queue-core` | Ledger schema v3 (`queue_entry`, `queue_batch`), the row types and the store's claim-style setters, the pure decisions (`decide_entry`, `admit`, `main_is_where_batch_expects`, the formation and split rules), the constants; unit, ledger and property tests. No effects. | no UX plan in origin | S |
| 2 (#2506) | §4 D2, D4, D5; §6, §7 | `dx/harness-queue-build` | The build in a scratch worktree (cherry-pick in landing order, ejection on conflict, per-position tips, rebuild), the batch PR through `pr_open`, the guarded teardown, the evidence wait, `advance` up to `green`/`split`, `queue status`, `queue abort`. No landing. | no UX plan in origin | M |
| 3 (#2507) | §3, §4 D6, D7; §6, §7, §10 | `dx/harness-queue-landing` | The landing protocol (`admit` → the unchanged `pr_merge`, the per-landing tree check), turns and proxy landing, finalize, the split into singletons, `queue run`. | no UX plan in origin | M |
| 4 (#2508) | §4 D8, D10–D12, D14; §6, §8, §11, §12, §16 | `dx/harness-queue-cutover` | The `MERGING` arm's queue step and the `queue_ejected` transition, resume at `MERGING`, `queue add`, the `queue` section of `harness status`, `QUEUE_MODE=shadow` on landing, the law edits. | no UX plan in origin | M |

**Dependency graph.** Chunk 1 gates everything (its tables and pure
decisions are what 2, 3 and 4 act on). 2 → 3 is strict: 3 lands what
2 builds. 4 needs 3 (the walk's queue step calls the landing step).
**Default order: serial, 1 → 4.** Every PR targets `main` alone;
nothing is stacked. With the scheduler the order is
`--all-ready --needs 2=1 --needs 3=2 --needs 4=3`; one chunk at a
time it is `--chunk N` after chunk N−1's PR is merged.

**Dispatch mechanics.** Harness-dispatched (AGENTS.md §7;
`docs/agent_dispatch.org` §10): the dispatcher runs
`harness dispatch run --plan <this file> --chunk N` from `harness/`;
the orchestrator's admission runs a current `scripts/worktree-doctor.sh`
first (a nonzero exit stops the chunk), prepares the lane
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-queue-<name>`
off the fetched `origin/main` (the flat suffix is #395;
`/home/viktoria/src/taskboard` resolves to
`/home/viktoria/nextcloud/viktoria/programming/taskboard`), drives the
three stages with the roster, verifies each stage's landed state, then
ships — pushes the branch and opens the PR through `pr open` — watches,
merges on green through the guarded `pr merge` (`MainRed` applies), and
finishes with the guarded teardown and the at-merge issue closures.
**No stage pushes or opens a PR** (ruling Q5, #2461), and no stage
merges or touches `main`. A vanished lane is a STOP-and-report, never
a recreation. **Branch names are never reused after their PR lands**
(AGENTS.md §8, #415): a resume or second round works on
`<branch>-v2` off the fetched `origin/main`. Before dispatching stage
N+1 — and before dispatching chunk N+1 — the dispatcher verifies the
previous landed state (`harness dispatch status`, the merged PR, a
clean lane); a stalled or quota-cut stage is resumed with
`harness dispatch resume`, never re-dispatched blind. Stage sessions
may not call `gh`, a bare `cargo` or `git push` (the workspace hook
denies them); the dispatcher's duties have harness verbs. No milestone
is assigned to the chunk issues; assigning one is the operator's
decision, and `dispatch run --milestone <name>` then keeps it.

**Shared execution model** (binding for every chunk):

**Long-command discipline** *(binding for every chunk, every stage —
full law: `docs/agent_dispatch.org` §2)*: a subagent is killed after
~600 s without observable activity, so long silent commands kill
working agents.

1. *The coverage trio never runs inside a subagent*: a stage-2/stage-3
   agent's gate is the pre-commit hooks (automatic) plus, when the
   chunk touches Rust, `scripts/run-quality-gates.sh cargo nextest run
   $(scripts/affected-crates.sh)`. These chunks touch no Rust: the
   harness's own gates are the whole gate — from `harness/`, `uv run
   ruff check .`, `uv run ruff format --check .`, `uv run mypy .`,
   `uv run pytest .`. CI's Code Coverage job is the coverage oracle,
   on `main` after the merge.
2. *Stage 3's scope ends before the ship*: the stage-3 agent rebases,
   reviews, fixes, and reports. In a harness-dispatched run NO stage
   pushes or opens a PR — the orchestrator ships after the stage's
   local facts verify, then owns the watch, the merge on green, the
   teardown and the at-merge issue closures.
3. *Any command a subagent expects to exceed ~5 minutes runs
   backgrounded* with short interleaved polls and useful work between
   polls — and the agent commits all landed work BEFORE any wait.
   Flock deferral (#879): when the gate lock is contended and no other
   useful work remains, commit all landed work, report "gate deferred:
   lock held by <holder>", and end the stage.
4. *Stage prompts restate this discipline verbatim* (an agent that
   must find it in another file will not carry it).
5. *Dispatcher stage-exit verification*: the orchestrator verifies
   stage N's landed state before dispatching stage N+1; the dispatcher
   verifies each chunk's landed state before the next chunk.
6. *Resource law (concurrency cap + memory gate)*: at most **3
   concurrent work-performing agents per box**, staggered ≥3 minutes
   apart; the dispatcher's own suite run counts as ONE slot; every
   `cargo` goes through `scripts/memory-gate.sh`. Mutations only in
   dedicated mutation work — stage agents never run `cargo mutants`.

0. **Every stage, every agent**: out-of-scope findings reach the
   tracker the moment they are discovered, without asking (AGENTS §7
   standing authorization): interactive sessions open `backlog:` GitHub
   issues (or comment on existing ones); harness-dispatched stage
   sessions put them in the hand-off block's `out_of_scope` and the
   pipeline files it (ruling Q5, #2395). "No push / no PR" governs git
   refs only — never issues.

**Agent-facing read verbs (#2391)**: stage prompts hand agents the
read-only fact surface once — `harness version`, `harness status`,
`harness issue search/show/rank/due`, `harness wt status`, `harness
pr status`, `harness log show/tail` — documented in
`.agents/skills/harness-read/SKILL.md`; a prompt references the skill
instead of restating the verbs' documentation.

1. **Stage 1 — planning agent**: works in the lane the orchestrator
   prepared, writes the TDD-first plan at
   `.artifacts/plans/<today>-<topic>-plan.md` in the house `[Plan]`
   style, resolving every open question with a recorded decision,
   commits it (`docs(plan): … (#<issue>)`). No implementation, no
   push. Origin sections marked normative are binding; deviations need
   a recorded reason.
2. **Stage 2 — implementation agent**: continues in that lane,
   executes per the plan — TDD, every commit standalone (rebase-merge
   hygiene) — with the harness gates green. Does **not** push or open
   a PR. Reports deviations.
3. **Stage 3 — review agent**: **begins by rebasing onto `main`**
   (`git fetch origin --prune`, rebase onto `origin/main`, drop
   already-merged duplicates, resolve only real conflicts; push nothing
   — the orchestrator ships), then reviews the entire branch diff
   versus the **post-rebase** base against the chunk's acceptance
   criteria and AGENTS rules plus the mandate below, re-runs the
   gates, and implements fixes for every finding on the branch
   (amend/reword, never duplicate-subject fixups). **Its scope ends
   there**: it does not push, open a PR, watch checks, tear down,
   close issues or merge — the orchestrator does each of those. Reports
   a verdict.

**Code-quality mandate** (stage 3, every chunk — all four are
implementation chunks): beyond functional review, evaluate (a) code
quality: naming, comment discipline (comments state constraints, not
narration), idiomatic use of the approved stack, no dead code or
speculative generality, test quality per AGENTS §5; (b) the Single
Responsibility Principle — for this package the SRP line is the design
plan of 2026-12-29's module law (§4): `cli.py` contains no logic and
no subprocess, every decision is a pure function over injected seams,
and a composing verb re-implements none of what it calls; (c) a single
level of abstraction per function body: a function either orchestrates
named operations or works in primitive data, never mixes. Findings are
fixed on the branch like any other finding.

## 2. Chunk 1 — Queue core (`dx/harness-queue-core`, #2505)

- **Covers** (normative: design §3, §4 D1, D8, D10; §5):
  1. Ledger schema version 3 — one migration in the ledger's own
     `migrate` path — adding `queue_entry` and `queue_batch` exactly as
     design §5's DDL reads (including the `singleton` mark), with the
     indices and constraints the stage-1 plan records. An existing
     version-2 database migrates forward with its rows intact; a fresh
     one arrives at version 3 directly.
  2. The row types (frozen dataclasses) and the store: the idempotent
     enqueue; the one transaction that forms a batch and assigns its
     members; the claim-style setters for every state change the
     design's due-step table names — split, eject, abort, landed, the
     turn, finalize, the parked-wait count — each a conditional
     `UPDATE` or one transaction that reports whether a row changed.
     Row changes only: chunks 2 and 3 decide when they run.
  3. The pure decisions: `decide_entry` (direct landing, form a
     batch, or wait), the formation rule (FIFO, cap 4, a singleton
     alone), `admit` (green batch, my turn, `main` where the batch
     expects it), `main_is_where_batch_expects`, the split rule,
     `nothing_merged_since`, and the parked-wait rule
     (`queue_entry.attempts`, design §5: each park of a batch in
     `testing` counts on every member; at three the batch aborts and
     its unlanded members return to waiting).
  4. The constants in `config.py`: `MAX_BATCH`, `QUEUE_POLL_SECONDS`,
     `QUEUE_POLL_LIMIT`, `TURN_SECONDS`, `QUEUE_MODE` (default
     `shadow`) — none the design does not name.
  5. The tests: table-driven unit tests for every decision and every
     setter; a `hypothesis` property test over random interleavings of
     arrivals and landings; a real-file-database test of the migration
     and of two connections racing one claim.
- **Explicit non-goals**: no git or `gh` children; no CLI verb; no
  change to `orchestrator.py`, to `pr/merge.py` or to `harness status`;
  no change to any existing transition or guard; no new dependency.
- **Acceptance**:
  - [ ] A fixture version-2 ledger migrates to version 3 with every
        row intact; `migrate` is idempotent; a fresh ledger reports
        version 3.
  - [ ] `decide_entry` returns direct landing only for a lone waiting
        entry with no batch in flight and nothing merged since its
        evidence run started; each violated condition yields the
        typed alternative the design's §5 names.
  - [ ] `admit` returns land only when the batch is green, the entry
        holds the turn, and `main` is where the batch expects it (the
        base SHA for position 1, the previous tip's tree otherwise);
        every refusal is a typed wait reason.
  - [ ] Formation is one transaction and respects the cap, the FIFO
        order and the singleton rule; two connections racing the same
        claim see exactly one changed row.
  - [ ] Every setter the due-step table names changes exactly the rows
        the design says and reports whether a row changed — split
        (members → waiting, marked singleton), abort (unlanded
        members → waiting), eject, landed, the turn; a claim that
        matches no row reports "not mine".
  - [ ] The parked-wait rule holds on a real ledger: the third park of
        a batch in `testing` aborts it, an earlier park only counts.
  - [ ] The property test holds for its generated interleavings and
        names its two invariants (never two members admitted at once;
        never member *i* before *i−1* landed).
  - [ ] The harness gates are green (`uv run ruff check .`, `uv run
        ruff format --check .`, `uv run mypy .`, `uv run pytest .`);
        no existing test weakened; no network, no sleep, no wall-clock
        read; typed assertions only.

**Prompt 1.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 1 of the harness merge-queue implementation dispatch plan ("queue core", branch dx/harness-queue-core, issue #2505) in the taskboard repo.

Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-queue-core on branch dx/harness-queue-core, prepared for this run by the harness's orchestrator off the fetched origin/main. THE CWD TRAP: your shell resets cwd on EVERY command — start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-queue-core && `. If the worktree is missing, STOP and report — never recreate it. Never read or measure code in the main checkout /home/viktoria/src/taskboard and never run a script from there; scratch files go under /var/tmp, never /tmp.

Precondition: `git rev-parse --abbrev-ref HEAD` prints dx/harness-queue-core, and both plans are on your branch — `ls .artifacts/plans/2027-01-02-harness-merge-queue-design-plan.md .artifacts/plans/2027-01-02-harness-merge-queue-dispatch-plan.md` succeeds. If not, STOP and report instead of planning.

1. FIRST action: create your deliverable with its title and outline stub before any further reading — .artifacts/plans/<today>-harness-queue-core-plan.md (#2136).
2. Read, in order: .artifacts/templates/stage-digests/planner.md; AGENTS.md §5, §7, §8; docs/agent_dispatch.org §2 and §5; the design plan .artifacts/plans/2027-01-02-harness-merge-queue-design-plan.md — §0, §1 (facts 2, 3, 10, 12, 13, 14, 15), §3 (the principles, binding), §4 D1, D8 and D10, §5 (normative: the DDL, the two decision functions and the due-step table), §8, §9, §13 (the nine rulings, all accepted), §14; the dispatch plan .artifacts/plans/2027-01-02-harness-merge-queue-dispatch-plan.md §1 and §2 (the Acceptance list is what stage 3 will review against). The digest's Rust-only rules are inert for this package; its discipline rules bind.
3. Read the seams you extend: harness/src/harness/dispatch/ledger.py (the schema-version constant, `migrate`, the DDL style, the connection pragmas, `update_run`'s never-null rule, the event mirror), harness/src/harness/config.py (how constants are documented), harness/src/harness/errors.py (the typed-error and exit-code contract), harness/src/harness/logstore.py (the event kinds — you add none), and the tests you must not break: every file under harness/tests/ and every tests/scripts/*-test.sh. Find how an existing test builds a ledger (in-memory and on disk) and whether hypothesis is already a test dependency.
4. Write the TDD-first chunk plan in the house [Plan] style. Settle, with a recorded decision each: the module layout under harness/src/harness/ (a `queue/` package is the natural shape — say what lives in it and what stays in dispatch/ledger.py, given that `migrate` is the one migration entry); the final DDL — every column of design §5 including `singleton`, the indices, and any CHECK constraint in the existing schema's style; the row dataclasses; the store API — which functions touch the ledger and which are pure — and what the enqueue does for an entry already present in each state (a no-op while waiting or batched; for a landed, ejected or dropped entry: re-activate only on a different head SHA, or refuse with a typed reason — decide and record, so an ejected PR can never be silently stuck); the snapshot type the pure decisions take (the facts: the in-flight batch, the waiting entries, the merges into main, main's position) so that chunk 4 can fill it from git and gh reads; the exact signature and return type of each decision (`decide_entry`, the formation rule, `admit`, `main_is_where_batch_expects`, the split rule, `nothing_merged_since`) and of each claim-style setter (a conditional UPDATE returning whether a row changed); how the batch-forming transaction serialises two racing connections; the constants' values and docstrings; the test catalogue — every test named (file and function) at the lowest layer that observes its behaviour, typed assertions, the two-connection claim test on a real file under tmp_path, the property test's generators and its two invariants — and the RED→GREEN order per behaviour. Resolve every open question with a recorded decision; a deviation from the design needs a recorded reason.
5. Commit it: `docs(plan): <subject> (#2505)` with a body. No implementation; no push; never --no-verify. You need no cargo command; if you ever run one it goes through scripts/memory-gate.sh.
6. Backlog duty: see every out-of-scope finding reach the tracker autonomously (AGENTS.md §7 standing authorization) — open or comment on `backlog:` GitHub issues when your session can call `gh`; a harness-dispatched stage puts each finding in the report block's `out_of_scope` instead (ruling Q5, #2395). "No push" never means "no issues"; report the numbers where filing happened.

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` carrying: v: 1, chunk: 1, stage: 1, status (done | blocked | deferred), commits (shas), gates (a list of {cmd, exit, passed, failed}), tests_added, goldens_touched (an empty list), deviations, out_of_scope (a list of {title, body}), blocker. The harness parses this block — produce it exactly.

Report: plan path, the module layout, decisions, risks, estimated diff size.
```

**Prompt 1.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 1 of the harness merge-queue implementation dispatch plan ("queue core", branch dx/harness-queue-core, issue #2505).

DISCIPLINE (binding — AGENTS.md and docs/agent_dispatch.org are the law; this is the restatement):
- Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-queue-core on branch dx/harness-queue-core. THE CWD TRAP: your shell resets cwd on EVERY command — start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-queue-core && `. The orchestrator prepared your worktree; if it is missing, STOP and report — never recreate it. Never read or measure code in the main checkout /home/viktoria/src/taskboard and never run a script from there; scratch files go under /var/tmp, never /tmp.
- Do not stage any Rust-relevant path (.rs, Cargo.toml, Cargo.lock, .cargo/*.toml) — that would turn the pre-commit hook into a gated clippy build. This chunk needs none; if you find it does, STOP and report instead. If you ever run cargo it goes through scripts/memory-gate.sh — never bare, never --no-verify.
- The harness's own gates, from harness/: `uv run ruff check .`, `uv run ruff format --check .`, `uv run mypy .`, `uv run pytest .` — fast enough for the foreground; run them after every change. Quote every command you ran with its exit code.
- Long commands (>~5 min or >~600 s silent) run backgrounded with useful work between polls; no sleep-loop pollers; commit all landed work BEFORE any wait. Gate-lock deferral: when the lock is contended and no useful work remains, commit, report "gate deferred: lock held by <holder>", and end the stage. Never cargo mutants; never the coverage trio (CI's Code Coverage job is the oracle).
- Commits: `<type>(harness): <short-desc> (#2505)` plus a body; every commit stands alone; fixups are folded by amend/reword, never committed as duplicate-subject commits.
- Background hygiene: stop only background commands YOU started, by task id or PID — never by command pattern. Never print a token or credential.

1. Read, in order: .artifacts/templates/stage-digests/implementer.md; AGENTS.md §5, §7, §8; docs/agent_dispatch.org in full; the design plan .artifacts/plans/2027-01-02-harness-merge-queue-design-plan.md §3, §4 D1, D8, D10, §5, §9; the dispatch plan .artifacts/plans/2027-01-02-harness-merge-queue-dispatch-plan.md §1 and §2; then the stage-1 plan .artifacts/plans/*-harness-queue-core-plan.md in your worktree (its DDL, signatures, test catalogue, decisions and RED→GREEN order are binding; a deviation needs a recorded reason). The digest's Rust-only rules are inert for this package; its discipline rules bind.
2. Implement exactly per the stage-1 plan, TDD: write or flip the test first, see it fail for the expected reason, then implement. A failing new test is as likely a production bug as a test bug — judge both before changing anything. Never weaken a correct test to make it pass.
3. HARNESS HARD RULES (design §3, binding): a decision is a pure function over values a caller supplies — no runner, no clock, no ledger handle inside it; the ledger-bound functions take the connection as a parameter; errors are typed variants, never strings; argv is a list, never a shell string; no test touches the network; typed assertions only; no sleeps and no wall-clock reads — every time comes from the injected clock; no quality ceilings; Python 3.12 syntax only; mypy strict clean with no unjustified `type: ignore`; the dependency set is unchanged in this chunk.
4. THIS CHUNK'S OWN LAW (design §5 and P4): every state change is a conditional UPDATE that returns whether a row changed — no read-then-write anywhere; the batch-forming transaction writes the batch and every member's assignment together or not at all; `migrate` stays the one migration entry and never drops or rewrites an existing table; no existing transition row, guard or exit code changes.
5. Order of work: the migration with its forward-migration test, the row types, the setters with their claim tests, the pure decisions with their tables, the property test. Commit after each behaviour goes green; no WIP subjects.
6. Before every commit confirm `git diff --cached --name-only` contains no Rust-relevant path.
7. No push, no PR — the orchestrator ships after your report verifies (ruling Q5; #2461). Never merge; never touch main.
8. Backlog duty: see every out-of-scope finding reach the tracker autonomously (AGENTS.md §7 standing authorization) — open or comment on `backlog:` GitHub issues when your session can call `gh`; a harness-dispatched stage puts each finding in the report block's `out_of_scope` instead (ruling Q5, #2395). "No push" never means "no issues"; report the numbers where filing happened.

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` carrying: v: 1, chunk: 1, stage: 2, status (done | blocked | deferred), commits (shas), gates (a list of {cmd, exit, passed, failed}), tests_added, goldens_touched (an empty list), deviations, out_of_scope (a list of {title, body}), blocker. The harness parses this block — produce it exactly.

Report before the block: every gate command verbatim with exit code and counts, the tests you added, each deviation from the plan with its reason, the issues filed or commented.
```

**Prompt 1.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 1 of the harness merge-queue implementation dispatch plan ("queue core", branch dx/harness-queue-core, issue #2505).

DISCIPLINE (binding — AGENTS.md and docs/agent_dispatch.org are the law; this is the restatement):
- Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-queue-core on branch dx/harness-queue-core (recreate nothing; if missing, STOP and report). THE CWD TRAP: your shell resets cwd on EVERY command — start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-queue-core && `. Never read or measure code in the main checkout /home/viktoria/src/taskboard and never run a script from there; scratch under /var/tmp.
- Do not stage any Rust-relevant path (.rs, Cargo.toml, Cargo.lock, .cargo/*.toml). If `git diff --name-only origin/main...HEAD` lists one, that is a finding — this chunk has no Rust.
- The harness's own gates, from harness/: `uv run ruff check .`, `uv run ruff format --check .`, `uv run mypy .`, `uv run pytest .`; and `uv run harness commit lint --range origin/main..HEAD` — a violation is a finding; the commit-msg hook is live and refuses a non-conforming subject. Quote every command you ran with its exit code.
- Long commands (>~5 min or >~600 s silent) run backgrounded with useful work between polls; no sleep-loop pollers; commit all landed work BEFORE any wait. Gate-lock deferral: when the lock is contended and no useful work remains, commit, report "gate deferred: lock held by <holder>", and end the stage. Never cargo mutants; never the coverage trio.
- Commits: `<type>(harness): <short-desc> (#2505)` plus a body; fix every finding by amend/reword — no duplicate-subject fixups; every commit still stands alone.
- Background hygiene: stop only background commands YOU started, by task id or PID — never by command pattern. Never print a token or credential.

1. Read .artifacts/templates/stage-digests/reviewer.md, AGENTS.md §5, §7, §8, docs/agent_dispatch.org §2 and §5, the design plan .artifacts/plans/2027-01-02-harness-merge-queue-design-plan.md §3, §4 D1, D8, D10, §5, §9, §13, the dispatch plan .artifacts/plans/2027-01-02-harness-merge-queue-dispatch-plan.md §1 and §2 (the Acceptance list is your checklist; the code-quality mandate applies to you), and the stage-1 plan with its DDL and decision table.

EVIDENCE BLOCK — stage 2's hand-off block, pasted by the dispatcher between the markers:
<<<EVIDENCE
(EVIDENCE)
EVIDENCE>>>
Do not re-run a command whose evidence you hold unless you doubt a specific result — then name the doubt and re-run that one thing.

2. Begin by rebasing onto main: `git fetch origin --prune`, rebase the branch onto origin/main (AGENTS.md §8's rebase dance; drop already-merged duplicates; resolve only real conflicts). Push nothing — the orchestrator ships. Then review the FULL branch diff versus the POST-rebase base (`git diff origin/main...HEAD`).
3. Functional focus — this chunk's specific traps: (a) every decision is pure: read each one and confirm it takes values, not a runner, a clock or a connection — a decision that reads the ledger is a finding; (b) every state change is one conditional UPDATE whose changed-row count is returned — a read-then-write is a finding; (c) the batch-forming transaction inserts the batch and all member assignments in one unit: read the test that races two connections and confirm it uses a real file, not an in-memory database; (d) the forward migration test starts from a populated version-2 fixture and asserts the old rows and the version — a test that only builds a fresh schema does not cover the migration and is a finding; (e) `decide_entry` returns direct landing only when the entry is the lone waiter, no batch is in flight and nothing merged since the evidence run started — probe the three conjuncts by reading the tests, not by trusting names; the singleton rule in the formation (a marked entry batches alone, the first in order) is pinned by a test; (f) `main_is_where_batch_expects` compares the base SHA for position 1 and the previous tip's TREE otherwise — a SHA comparison for a later position is a finding (GitHub's rebase-merge writes new SHAs); (g) the property test really generates interleavings and states its two invariants in its names or docstring; (h) the diff touches no existing transition row, no guard, no exit code, `orchestrator.py` and `pr/merge.py` not at all (`git diff origin/main...HEAD --stat` is your evidence).
4. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle — for this package the SRP line is the module law of the 2026-12-29 design plan (§4): cli.py contains no logic and no subprocess, every decision is a pure function over injected seams, and a composing verb re-implements none of what it calls; (c) a single level of abstraction per function body. Findings are fixed on the branch like any other finding.
5. Test review is the core: no test weakened; new tests assert typed outcomes or structure, not text; no sleeps; each new test sits at the lowest layer that can observe its behaviour; no test reaches the network.
6. Your scope ENDS at the reviewed, fixed branch: do NOT push, do NOT open a PR, do NOT tear down the worktree, do NOT close issues, do NOT merge — the orchestrator ships after your report verifies, then owns the CI watch, the merge on green, the teardown and the at-merge closures (ruling Q5; #2461). Never touch main.
7. Backlog duty: see every out-of-scope finding reach the tracker autonomously (AGENTS.md §7 standing authorization) — open or comment on `backlog:` GitHub issues when your session can call `gh`; a harness-dispatched stage puts each finding in the report block's `out_of_scope` instead (ruling Q5, #2395). "No push" never means "no issues"; report the numbers where filing happened.

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` carrying: v: 1, chunk: 1, stage: 3, status, commits, gates, tests_added, goldens_touched (empty), deviations, out_of_scope, blocker.

Report before the block: verdict, findings (functional and mandate), what you fixed. Never touch main.
```

## 3. Chunk 2 — Batch build and evidence (`dx/harness-queue-build`, #2506)

- **Covers** (normative: design §4 D2, D4, D5, D7; §6; §7):
  1. The build: a scratch worktree `taskboard-WT-queue-<n>` through the
     lifecycle `create` (doctor first, lease minted); for each member
     in order — fetch its head, refuse a non-linear member, cherry-pick
     its commits onto `queue/<n>`, abort and eject on conflict, record
     the tip `T_i`; the same function rebuilt onto a newer `main`.
  2. `pr_open` for the batch PR — title `queue: #a, #b → main`, body
     naming the members in landing order — and the guarded `teardown`
     of the scratch worktree once the branch is pushed (the local
     branch stays until finalize).
  3. The evidence wait on the batch PR with `pr_wait` unchanged, and
     the outcome table: green → `green`; failing, dirty or closed →
     `split` (members → waiting, marked singleton — or, for a batch
     of one, that member `ejected` with the failed checks as
     evidence); a member closed or drifted → `split` without it; the
     third park → `abort`; bounded polls into a park.
  4. `advance` for the states `building` and `testing` — decide, then
     act only on a won claim; the split, eject and abort it triggers
     are chunk 1's store functions, called, never re-implemented.
  5. `harness queue status` (ledger facts only; a golden table) and
     `harness queue abort <batch>` (close the batch PR through one new
     `gh pr close` carrier, delete the batch branch); schema strings
     and exit codes per design §6.
- **Explicit non-goals**: no landing — `pr_merge` is not called and its
  guards are byte-unchanged; no change to the walk; no `queue add`; no
  `queue run`; no new event kind; no change to `harness status`.
- **Acceptance**:
  - [ ] In a fixture repository the cherry-pick order is the landing
        order, every `T_i` is recorded, and a conflicting member is
        ejected with the branch back at the pre-pick tip and the ledger
        saying so.
  - [ ] A member with a merge commit in `origin/main..head` is refused
        with a typed reason before anything is picked.
  - [ ] Every git and `gh` child is an argv list; the only pushes are
        `queue/<n>` (`-u` on first build, `--force-with-lease` on a
        rebuild); no argv anywhere contains `--no-verify`, a bare
        `--force`, or a push of a member branch.
  - [ ] `pr_open`'s four steps are reused, not re-implemented; the
        batch body rides `--body-file`.
  - [ ] The scratch worktree is gone after the build (`git worktree
        list` in the test), its lease released, the local branch kept.
  - [ ] The outcome table is pinned row by row; a `split` marks its
        members singleton; a red batch of one ejects its member with
        the failed checks recorded; the third park aborts the batch;
        no code path lands anything.
  - [ ] Two actors running the same due step build once and open one
        batch PR — the loser's unmatched claim does nothing.
  - [ ] `queue status` exits 0 for an empty queue and for a full one;
        its human table matches a golden added in the same commit.
  - [ ] `queue abort` refuses (exit 3, typed) an unknown or landed
        batch and otherwise closes the batch PR exactly once.
  - [ ] The harness gates are green; no existing test weakened; no
        network, no sleep, no wall-clock read; typed assertions only.

**Prompt 2.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 2 of the harness merge-queue implementation dispatch plan ("batch build and evidence", branch dx/harness-queue-build, issue #2506) in the taskboard repo.

Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-queue-build on branch dx/harness-queue-build, prepared for this run by the harness's orchestrator off the fetched origin/main. THE CWD TRAP: your shell resets cwd on EVERY command — start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-queue-build && `. If the worktree is missing, STOP and report — never recreate it. Never read or measure code in the main checkout /home/viktoria/src/taskboard and never run a script from there; scratch files go under /var/tmp, never /tmp.

Precondition: `git rev-parse --abbrev-ref HEAD` prints dx/harness-queue-build, and chunk 1 has landed — `git log --oneline -8 --grep='(#2505)'` shows its commits. If not, STOP and report instead of planning.

1. FIRST action: create your deliverable with its title and outline stub before any further reading — .artifacts/plans/<today>-harness-queue-build-plan.md (#2136).
2. Read, in order: .artifacts/templates/stage-digests/planner.md; AGENTS.md §5, §7, §8 (the worktree lifecycle and the worktree-doctor law); docs/agent_dispatch.org §2 and §5; the design plan .artifacts/plans/2027-01-02-harness-merge-queue-design-plan.md — §0, §1 (facts 5, 6, 11, 12, 13, 14, 15), §3, §4 D2, D4, D5, D7, §5 (the due-step table), §6, §7, §9, §10, §12 (risks 1 and 4), §13, §14; the dispatch plan .artifacts/plans/2027-01-02-harness-merge-queue-dispatch-plan.md §1 and §3 (the Acceptance list is what stage 3 will review against). The digest's Rust-only rules are inert for this package; its discipline rules bind.
3. Read the seams you extend: the chunk-1 queue package and its tests (the row types, the store's claim-style setters, the due-step decisions); harness/src/harness/pr/open.py (`pr_open`'s order-is-law steps, `push_mode_of`, `_push_retrying`); harness/src/harness/pr/watch.py (`pr_status`, `pr_wait`, the outcome types and constants); harness/src/harness/worktrees/lifecycle.py (`create`, `teardown`, the guard list, the lease calls) and harness/src/harness/worktrees/collect.py; harness/src/harness/git/stack.py (its intent/outcome event idiom and its conflict handling — the model for a build that aborts cleanly); harness/src/harness/gh/pulls.py and gh/client.py; harness/src/harness/templates/ (how `pr/body.md` is loaded); harness/src/harness/cli.py (the verb tables and how a verb gets a golden). Tests you must not break: every file under harness/tests/ (in particular the dispatch-world fixtures) and every tests/scripts/*-test.sh. Read harness/tests/fixtures/git_repo.py and stack_repo.py for the throwaway-repository idiom.
4. Write the TDD-first chunk plan in the house [Plan] style. Settle, with a recorded decision each: the argv of every git child — the member-head fetch and how its SHA is obtained deterministically, the linearity check, the cherry-pick and its conflict detection (exit code plus a state read), the abort, the tip read, the rebuild's reset — each a list, never a shell string, with its intent/outcome events; how the scratch worktree is created and torn down through the lifecycle functions, which run id its lease carries and which call releases it, and what happens to the local `queue/<n>` branch; the batch PR's title and body template (a template file, in the house idiom) and that the body rides `--body-file`; the evidence wait's timeout, interval and outcome table (the split, the red batch-of-one ejection, the third-park abort), and the bound after which it parks; that the split, eject and abort row changes call chunk 1's store functions and are never re-implemented here; `advance`'s claim for `building` and `testing` and its re-read-before-act rule; the `queue status` document and table (the golden's file name) and `queue abort`'s semantics — including the one new `gh pr close` carrier's exact argv, how its comment rides (the package's rule that a body never rides argv) and the guard that deletes only a branch with the `queue/` prefix; the test catalogue — every test named (file and function) at the lowest layer that observes its behaviour, real git in throwaway repositories, scripted gh, typed assertions — and the RED→GREEN order. Resolve every open question with a recorded decision; a deviation from the design needs a recorded reason.
5. Commit it: `docs(plan): <subject> (#2506)` with a body. No implementation; no push; never --no-verify. You need no cargo command; if you ever run one it goes through scripts/memory-gate.sh.
6. Backlog duty: see every out-of-scope finding reach the tracker autonomously (AGENTS.md §7 standing authorization) — open or comment on `backlog:` GitHub issues when your session can call `gh`; a harness-dispatched stage puts each finding in the report block's `out_of_scope` instead (ruling Q5, #2395). "No push" never means "no issues"; report the numbers where filing happened.

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` carrying: v: 1, chunk: 2, stage: 1, status (done | blocked | deferred), commits (shas), gates (a list of {cmd, exit, passed, failed}), tests_added, goldens_touched (an empty list), deviations, out_of_scope (a list of {title, body}), blocker. The harness parses this block — produce it exactly.

Report: plan path, the argv table, decisions, risks, estimated diff size.
```

**Prompt 2.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 2 of the harness merge-queue implementation dispatch plan ("batch build and evidence", branch dx/harness-queue-build, issue #2506).

DISCIPLINE (binding — AGENTS.md and docs/agent_dispatch.org are the law; this is the restatement):
- Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-queue-build on branch dx/harness-queue-build. THE CWD TRAP: your shell resets cwd on EVERY command — start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-queue-build && `. The orchestrator prepared your worktree; if it is missing, STOP and report — never recreate it. Never read or measure code in the main checkout /home/viktoria/src/taskboard and never run a script from there; scratch files go under /var/tmp, never /tmp.
- Do not stage any Rust-relevant path (.rs, Cargo.toml, Cargo.lock, .cargo/*.toml) — that would turn the pre-commit hook into a gated clippy build. This chunk needs none; if you find it does, STOP and report instead. If you ever run cargo it goes through scripts/memory-gate.sh — never bare, never --no-verify.
- The harness's own gates, from harness/: `uv run ruff check .`, `uv run ruff format --check .`, `uv run mypy .`, `uv run pytest .` — fast enough for the foreground; run them after every change. Quote every command you ran with its exit code.
- Long commands (>~5 min or >~600 s silent) run backgrounded with useful work between polls; no sleep-loop pollers; commit all landed work BEFORE any wait. Gate-lock deferral: when the lock is contended and no useful work remains, commit, report "gate deferred: lock held by <holder>", and end the stage. Never cargo mutants; never the coverage trio (CI's Code Coverage job is the oracle).
- Commits: `<type>(harness): <short-desc> (#2506)` plus a body; every commit stands alone; fixups are folded by amend/reword, never committed as duplicate-subject commits. A golden is added in the SAME commit as the behaviour it pins.
- Background hygiene: stop only background commands YOU started, by task id or PID — never by command pattern. Never print a token or credential.

1. Read, in order: .artifacts/templates/stage-digests/implementer.md; AGENTS.md §5, §7, §8; docs/agent_dispatch.org in full; the design plan .artifacts/plans/2027-01-02-harness-merge-queue-design-plan.md §3, §4 D2, D4, D5, D7, §5, §6, §7, §9, §10; the dispatch plan .artifacts/plans/2027-01-02-harness-merge-queue-dispatch-plan.md §1 and §3; then the stage-1 plan .artifacts/plans/*-harness-queue-build-plan.md in your worktree (its argv table, outcome table, test catalogue, decisions and RED→GREEN order are binding; a deviation needs a recorded reason). The digest's Rust-only rules are inert for this package; its discipline rules bind.
2. Implement exactly per the stage-1 plan, TDD: write or flip the test first, see it fail for the expected reason, then implement. A failing new test is as likely a production bug as a test bug — judge both before changing anything. Never weaken a correct test to make it pass.
3. HARNESS HARD RULES (design §3 and P5, binding): argv is a list, never a shell string; every writing child logs an intent event before it runs and an outcome event after; the worktree is created and removed only through the lifecycle functions, never around their guards; `pr_open`, `pr_wait`, the push retry and the client are called, never re-implemented; errors are typed; every JSON document carries `schema` and `v`; no test touches the network — gh is scripted, git is real only in throwaway fixture repositories; typed assertions only; no sleeps and no wall-clock reads; mypy strict clean; the dependency set is unchanged.
4. THIS CHUNK'S OWN LAW (design D2, D4, D5, P2): nothing here lands — `pr_merge` is not called and `pr/merge.py` is not edited; the queue pushes only `queue/<n>` and never a member's branch; no argv contains `--no-verify`, a bare `--force`, `--admin` or `--auto`; a cherry-pick conflict leaves the scratch branch exactly where the pick began (abort, verify, then record the ejection); the batch PR is opened through `pr_open` and its body rides `--body-file`; the evidence wait reuses `pr_wait` unchanged — you add no green predicate of your own.
5. Order of work: the git argv builders with their tests, the build with ejection and the rebuild, the push and open, the scratch teardown, the evidence wait and outcome table, `advance` for building and testing, `queue status` with its golden, `queue abort`. Commit after each behaviour goes green; no WIP subjects.
6. Before every commit confirm `git diff --cached --name-only` contains no Rust-relevant path.
7. No push, no PR — the orchestrator ships after your report verifies (ruling Q5; #2461). Never merge; never touch main.
8. Backlog duty: see every out-of-scope finding reach the tracker autonomously (AGENTS.md §7 standing authorization) — open or comment on `backlog:` GitHub issues when your session can call `gh`; a harness-dispatched stage puts each finding in the report block's `out_of_scope` instead (ruling Q5, #2395). "No push" never means "no issues"; report the numbers where filing happened.

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` carrying: v: 1, chunk: 2, stage: 2, status (done | blocked | deferred), commits (shas), gates (a list of {cmd, exit, passed, failed}), tests_added, goldens_touched, deviations, out_of_scope (a list of {title, body}), blocker. The harness parses this block — produce it exactly.

Report before the block: every gate command verbatim with exit code and counts, the tests you added, the golden you added, each deviation from the plan with its reason, the issues filed or commented.
```

**Prompt 2.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 2 of the harness merge-queue implementation dispatch plan ("batch build and evidence", branch dx/harness-queue-build, issue #2506).

DISCIPLINE (binding — AGENTS.md and docs/agent_dispatch.org are the law; this is the restatement):
- Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-queue-build on branch dx/harness-queue-build (recreate nothing; if missing, STOP and report). THE CWD TRAP: your shell resets cwd on EVERY command — start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-queue-build && `. Never read or measure code in the main checkout /home/viktoria/src/taskboard and never run a script from there; scratch under /var/tmp.
- Do not stage any Rust-relevant path (.rs, Cargo.toml, Cargo.lock, .cargo/*.toml). If `git diff --name-only origin/main...HEAD` lists one, that is a finding — this chunk has no Rust.
- The harness's own gates, from harness/: `uv run ruff check .`, `uv run ruff format --check .`, `uv run mypy .`, `uv run pytest .`; and `uv run harness commit lint --range origin/main..HEAD` — a violation is a finding; the commit-msg hook is live. Quote every command you ran with its exit code.
- Long commands (>~5 min or >~600 s silent) run backgrounded with useful work between polls; no sleep-loop pollers; commit all landed work BEFORE any wait. Gate-lock deferral: when the lock is contended and no useful work remains, commit, report "gate deferred: lock held by <holder>", and end the stage. Never cargo mutants; never the coverage trio.
- Commits: `<type>(harness): <short-desc> (#2506)` plus a body; fix every finding by amend/reword — no duplicate-subject fixups; every commit still stands alone; a golden and the behaviour it pins stay in one commit.
- Background hygiene: stop only background commands YOU started, by task id or PID — never by command pattern. Never print a token or credential.

1. Read .artifacts/templates/stage-digests/reviewer.md, AGENTS.md §5, §7, §8, docs/agent_dispatch.org §2 and §5, the design plan .artifacts/plans/2027-01-02-harness-merge-queue-design-plan.md §3, §4 D2, D4, D5, D7, §5, §6, §7, §9, §10, §13, the dispatch plan .artifacts/plans/2027-01-02-harness-merge-queue-dispatch-plan.md §1 and §3 (the Acceptance list is your checklist; the code-quality mandate applies to you), and the stage-1 plan with its argv table and outcome table.

EVIDENCE BLOCK — stage 2's hand-off block, pasted by the dispatcher between the markers:
<<<EVIDENCE
(EVIDENCE)
EVIDENCE>>>
Do not re-run a command whose evidence you hold unless you doubt a specific result — then name the doubt and re-run that one thing.

2. Begin by rebasing onto main: `git fetch origin --prune`, rebase the branch onto origin/main (AGENTS.md §8's rebase dance; drop already-merged duplicates; resolve only real conflicts). Push nothing — the orchestrator ships. Then review the FULL branch diff versus the POST-rebase base (`git diff origin/main...HEAD`).
3. Functional focus — this chunk's specific traps: (a) read every argv builder in the diff: each returns a list; the only pushes name `queue/<n>`; no argv carries `--no-verify`, a bare `--force`, `--admin` or `--auto` — quote the grep you ran; (b) `pr/merge.py` and `orchestrator.py` are untouched and `pr_merge` has no new caller (`git diff origin/main...HEAD -- harness/src/harness/pr/merge.py harness/src/harness/dispatch/orchestrator.py` is empty) — the queue does not land in this chunk; (c) the cherry-pick's range is `origin/main..<head>` and the non-linear refusal runs BEFORE any pick: read the test that plants a merge commit and confirm nothing was replayed; (d) a conflict aborts the pick and the test asserts the branch's SHA equals the pre-pick tip — not merely that an error was raised; (e) the build fires no repository hook and no cargo: grep the diff for `cargo` and for hook paths — a hit is a finding; (f) the scratch worktree is created and removed only through `lifecycle.create` and `lifecycle.teardown`, and the lease minted for it is released before teardown — read the call sites and the test that lists worktrees afterwards; (g) the evidence wait is `pr_wait` called with its own contract — no second green predicate; the outcome table has one test per row and every `split` path marks the members singleton; a red batch of one ejects its member with the failed checks recorded, and the third park aborts the batch; the split, eject and abort row changes are chunk 1's store functions — a re-implementation here is a finding; (h) `advance` acts only after a won claim and re-reads before acting — find both in the code, not just in a name; (i) the batch PR's body rides `--body-file`; the new `gh pr close` carrier is used by `queue abort` only, once, and the local branch deletion is guarded on the `queue/` prefix; (j) `queue status` makes no gh or git child at all (it is a ledger report); its golden sits in the commit that added the table.
4. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle — for this package the SRP line is the module law of the 2026-12-29 design plan (§4): cli.py contains no logic and no subprocess, every decision is a pure function over injected seams, and a composing verb re-implements none of what it calls — in particular nothing re-implements `pr_open`, the push retry or the client; (c) a single level of abstraction per function body. Findings are fixed on the branch like any other finding.
5. Test review is the core: no test weakened; new tests assert typed outcomes or structure, not text; no sleeps; each new test sits at the lowest layer that can observe its behaviour; no test reaches the network.
6. Your scope ENDS at the reviewed, fixed branch: do NOT push, do NOT open a PR, do NOT tear down the worktree, do NOT close issues, do NOT merge — the orchestrator ships after your report verifies, then owns the CI watch, the merge on green, the teardown and the at-merge closures (ruling Q5; #2461). Never touch main.
7. Backlog duty: see every out-of-scope finding reach the tracker autonomously (AGENTS.md §7 standing authorization) — open or comment on `backlog:` GitHub issues when your session can call `gh`; a harness-dispatched stage puts each finding in the report block's `out_of_scope` instead (ruling Q5, #2395). "No push" never means "no issues"; report the numbers where filing happened.

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` carrying: v: 1, chunk: 2, stage: 3, status, commits, gates, tests_added, goldens_touched, deviations, out_of_scope, blocker.

Report before the block: verdict, findings (functional and mandate), what you fixed. Never touch main.
```

## 4. Chunk 3 — Landing (`dx/harness-queue-landing`, #2507)

- **Covers** (normative: design §3, §4 D6, D7; §6; §7; §10):
  1. The landing protocol for the member holding the turn: `admit`,
     then the unchanged `pr_merge(member, verified_sha = head recorded
     at enqueue)`, confirmation, the tree check of `main` against the
     batch's tested tree at that position, `landed`, the turn advanced.
  2. Turns: `next_since`, `TURN_SECONDS`, proxy landing (a walk-less
     entry at once by `queue run`; a timed-out turn by any actor), and
     the stop-and-requeue rule after a refused proxy or a
     `landing_tree_mismatch`.
  3. Finalize: comment on and close the batch PR, delete its branch
     (local and remote), `finalize_pending` on a failed close.
  4. An ejection in the landing phase — a turn holder whose proxy
     attempt is refused — and its consequence: the member `ejected`
     with the refusal as evidence, the sequence stopped after it, the
     members behind it returned to waiting to re-batch on the new
     `main` (the split of a red batch is chunk 2's and is not touched
     here).
  5. `harness queue run [--once]` and the `dispatch.queue` NOTE and
     refusal events.
- **Explicit non-goals**: `pr merge`'s guard list, argv and exit codes
  are byte-unchanged; the batch PR is never merged; no walk
  integration, no `queue add`, no `harness status` change; no force-push
  of a member.
- **Acceptance**:
  - [ ] `pr_merge` is called with exactly the member's PR number and
        the head recorded at enqueue — the recorded argv of every test
        shows it; no test's argv ever merges the batch PR.
  - [ ] The tree check reads `main`'s tree and the batch tip's tree at
        the position from fetched refs; equal advances the turn;
        unequal records `landing_tree_mismatch`, stops the sequence
        and returns the remaining members to waiting.
  - [ ] The turn advances only after `landed`; a second actor racing
        the same member meets `PrNotOpen(MERGED)` and records `landed`.
  - [ ] Proxy landing: a walk-less entry is landed by `queue run` at
        once; a turn older than `TURN_SECONDS` is proxy-landed; a
        refused proxy ejects the member and stops the sequence.
  - [ ] Finalize closes the batch PR exactly once (recorded argv),
        never merges it, deletes the `queue/<n>` branch, and records
        `finalize_pending` when the close fails.
  - [ ] A batch of one lands through the same protocol (position 1
        against the base SHA); a member ejected in the landing phase
        stops the sequence after it and the members behind it are
        waiting again.
  - [ ] Every due step run twice is a no-op, and an actor dying after
        each effect leaves a state the next actor completes (design
        §9) — one test per effect.
  - [ ] `queue run` exits 0 drained, 2 parked at its bound, 1 when an
        entry was ejected, 3 when the batch was aborted.
  - [ ] The harness gates are green; no existing test weakened; no
        network, no sleep, no wall-clock read; typed assertions only.

**Prompt 3.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 3 of the harness merge-queue implementation dispatch plan ("landing", branch dx/harness-queue-landing, issue #2507) in the taskboard repo.

Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-queue-landing on branch dx/harness-queue-landing, prepared for this run by the harness's orchestrator off the fetched origin/main. THE CWD TRAP: your shell resets cwd on EVERY command — start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-queue-landing && `. If the worktree is missing, STOP and report — never recreate it. Never read or measure code in the main checkout /home/viktoria/src/taskboard and never run a script from there; scratch files go under /var/tmp, never /tmp.

Precondition: `git rev-parse --abbrev-ref HEAD` prints dx/harness-queue-landing, and chunks 1 and 2 have landed — `git log --oneline -8 --grep='(#2505)'` and `git log --oneline -8 --grep='(#2506)'` both show commits. If not, STOP and report instead of planning.

1. FIRST action: create your deliverable with its title and outline stub before any further reading — .artifacts/plans/<today>-harness-queue-landing-plan.md (#2136).
2. Read, in order: .artifacts/templates/stage-digests/planner.md; AGENTS.md §5, §7, §8 (merge-on-green and the non-strict bullet); docs/agent_dispatch.org §2 and §5; the design plan .artifacts/plans/2027-01-02-harness-merge-queue-design-plan.md — §0, §1 (facts 1, 2, 5, 11, 12, 13, 14), §3 (P1, P3, P4 and P6 above all), §4 D3, D6, D7, §5 (the due-step table), §6, §7, §9, §10, §12 (risks 2, 3 and 4), §13, §14; the dispatch plan .artifacts/plans/2027-01-02-harness-merge-queue-dispatch-plan.md §1 and §4 (the Acceptance list is what stage 3 will review against). The digest's Rust-only rules are inert for this package; its discipline rules bind.
3. Read the seams you extend: the chunk-1 and chunk-2 queue package and tests (the row types, the claim-style setters, `advance`, the build, the evidence wait); harness/src/harness/pr/merge.py IN FULL (the guard list and its order, the snapshot reads, `verified_sha`, the merge argv, the confirmation and re-evaluation window — you call this and edit nothing in it); harness/src/harness/pr/merge_watch.py; harness/src/harness/gh/pulls.py (the state read) and gh/client.py (`call_ok`, the write flag); the chunk-2 `gh pr close` carrier; harness/src/harness/dispatch/orchestrator.py, `_merge` and `_finish_flow` only (lines 1092-1201 as of main at 45cbaaf6b — re-anchor by name if they moved), to see how each typed outcome is treated today — you do not edit the orchestrator in this chunk; harness/src/harness/worktrees/collect.py (`contained_in_origin_main`). Tests you must not break: every file under harness/tests/ — in particular test_pr_merge.py and test_dispatch_orchestrator.py — and every tests/scripts/*-test.sh. Read harness/tests/fixtures/dispatch_world.py for how a scripted gh serves a merge and its read-backs.
4. Write the TDD-first chunk plan in the house [Plan] style. Settle, with a recorded decision each: the landing step as an ordered sequence of ledger writes and effects (design P4 and the ledger's write-before-apply law) and which function owns it; exactly how `pr_merge` is invoked from the queue — the seams it needs, that `verified_sha` is the head recorded at enqueue, and how each typed outcome is classified (landed, refused, park, retry-after-lag) with the bound on `MergeStateNotClean` retries; the tree check's git reads — the fetch, the two `rev-parse` spellings, how `tips_json` yields the position's tip, and the comparison as a pure function; the turn bookkeeping (`next_position`, `next_since`), the `TURN_SECONDS` rule and who may proxy-land when, and what a refused proxy does; the stop-and-requeue rule after a mismatch; finalize — its argv (the comment's carrier under the package's no-body-in-argv rule), the local branch deletion and its `queue/` guard, the remote deletion, and the `finalize_pending` retry; the landing-phase ejection and the stop-and-requeue transaction (the split of a red batch is chunk 2's and has landed — you call nothing of it and add no retry path); the `queue run` loop — what it does per poll, its bounds and parks, its exit for each end; the `dispatch.queue` NOTE vocabulary and the refusal events; the test catalogue — every test named (file and function) at the lowest layer that observes its behaviour, with the World fixture serving the batch PR, the member merges and the read-backs, real git in throwaway repositories for the tree checks, typed assertions — and the RED→GREEN order. Resolve every open question with a recorded decision; a deviation from the design needs a recorded reason.
5. Commit it: `docs(plan): <subject> (#2507)` with a body. No implementation; no push; never --no-verify. You need no cargo command; if you ever run one it goes through scripts/memory-gate.sh.
6. Backlog duty: see every out-of-scope finding reach the tracker autonomously (AGENTS.md §7 standing authorization) — open or comment on `backlog:` GitHub issues when your session can call `gh`; a harness-dispatched stage puts each finding in the report block's `out_of_scope` instead (ruling Q5, #2395). "No push" never means "no issues"; report the numbers where filing happened.

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` carrying: v: 1, chunk: 3, stage: 1, status (done | blocked | deferred), commits (shas), gates (a list of {cmd, exit, passed, failed}), tests_added, goldens_touched (an empty list), deviations, out_of_scope (a list of {title, body}), blocker. The harness parses this block — produce it exactly.

Report: plan path, the landing sequence and outcome table, decisions, risks, estimated diff size.
```

**Prompt 3.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 3 of the harness merge-queue implementation dispatch plan ("landing", branch dx/harness-queue-landing, issue #2507).

DISCIPLINE (binding — AGENTS.md and docs/agent_dispatch.org are the law; this is the restatement):
- Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-queue-landing on branch dx/harness-queue-landing. THE CWD TRAP: your shell resets cwd on EVERY command — start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-queue-landing && `. The orchestrator prepared your worktree; if it is missing, STOP and report — never recreate it. Never read or measure code in the main checkout /home/viktoria/src/taskboard and never run a script from there; scratch files go under /var/tmp, never /tmp.
- Do not stage any Rust-relevant path (.rs, Cargo.toml, Cargo.lock, .cargo/*.toml) — that would turn the pre-commit hook into a gated clippy build. This chunk needs none; if you find it does, STOP and report instead. If you ever run cargo it goes through scripts/memory-gate.sh — never bare, never --no-verify.
- The harness's own gates, from harness/: `uv run ruff check .`, `uv run ruff format --check .`, `uv run mypy .`, `uv run pytest .` — fast enough for the foreground; run them after every change. Quote every command you ran with its exit code.
- Long commands (>~5 min or >~600 s silent) run backgrounded with useful work between polls; no sleep-loop pollers; commit all landed work BEFORE any wait. Gate-lock deferral: when the lock is contended and no useful work remains, commit, report "gate deferred: lock held by <holder>", and end the stage. Never cargo mutants; never the coverage trio (CI's Code Coverage job is the oracle).
- Commits: `<type>(harness): <short-desc> (#2507)` plus a body; every commit stands alone; fixups are folded by amend/reword, never committed as duplicate-subject commits.
- Background hygiene: stop only background commands YOU started, by task id or PID — never by command pattern. Never print a token or credential.

1. Read, in order: .artifacts/templates/stage-digests/implementer.md; AGENTS.md §5, §7, §8; docs/agent_dispatch.org in full; the design plan .artifacts/plans/2027-01-02-harness-merge-queue-design-plan.md §3, §4 D3, D6, D7, §5, §6, §7, §9, §10; the dispatch plan .artifacts/plans/2027-01-02-harness-merge-queue-dispatch-plan.md §1 and §4; then the stage-1 plan .artifacts/plans/*-harness-queue-landing-plan.md in your worktree (its landing sequence, outcome table, test catalogue, decisions and RED→GREEN order are binding; a deviation needs a recorded reason). The digest's Rust-only rules are inert for this package; its discipline rules bind.
2. Implement exactly per the stage-1 plan, TDD: write or flip the test first, see it fail for the expected reason, then implement. A failing new test is as likely a production bug as a test bug — judge both before changing anything. Never weaken a correct test to make it pass.
3. HARNESS HARD RULES (design §3, binding): every decision is a pure function over supplied values; effects compose the existing primitives and re-implement none; errors are typed; argv is a list, never a shell string; every JSON document carries `schema` and `v`; no test touches the network — gh is scripted, git is real only in throwaway fixture repositories; typed assertions only; no sleeps and no wall-clock reads — every wait goes through the injected sleeper; mypy strict clean; the dependency set is unchanged.
4. THIS CHUNK'S OWN LAW (design P1, P2, P3, P6 and D6, D7): `pr_merge` stays the only code that merges and you do not edit `pr/merge.py` — `git diff origin/main...HEAD -- harness/src/harness/pr/merge.py` must be empty; the queue calls it only for a member, with the head recorded at enqueue, and never for the batch PR; every landing is followed by the tree check, and an unequal tree stops the sequence — it never continues on a guess; could-not-check (a failed fetch, an unreadable tree) never counts as equal; a member's branch is never pushed, closed or labelled; the batch PR is closed, never merged; a red batch is never retried — it is split (chunk 2's step; this chunk adds no retry path).
5. Order of work: the tree check as a pure function with its git reads, the landing step for the turn holder, the turn bookkeeping and proxy landing, the mismatch and refused-proxy stops, finalize, the landing-phase ejection, `queue run`, the events. Commit after each behaviour goes green; no WIP subjects.
6. Before every commit confirm `git diff --cached --name-only` contains no Rust-relevant path.
7. No push, no PR — the orchestrator ships after your report verifies (ruling Q5; #2461). Never merge; never touch main.
8. Backlog duty: see every out-of-scope finding reach the tracker autonomously (AGENTS.md §7 standing authorization) — open or comment on `backlog:` GitHub issues when your session can call `gh`; a harness-dispatched stage puts each finding in the report block's `out_of_scope` instead (ruling Q5, #2395). "No push" never means "no issues"; report the numbers where filing happened.

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` carrying: v: 1, chunk: 3, stage: 2, status (done | blocked | deferred), commits (shas), gates (a list of {cmd, exit, passed, failed}), tests_added, goldens_touched (an empty list), deviations, out_of_scope (a list of {title, body}), blocker. The harness parses this block — produce it exactly.

Report before the block: every gate command verbatim with exit code and counts, the tests you added, each deviation from the plan with its reason, the issues filed or commented.
```

**Prompt 3.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 3 of the harness merge-queue implementation dispatch plan ("landing", branch dx/harness-queue-landing, issue #2507).

DISCIPLINE (binding — AGENTS.md and docs/agent_dispatch.org are the law; this is the restatement):
- Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-queue-landing on branch dx/harness-queue-landing (recreate nothing; if missing, STOP and report). THE CWD TRAP: your shell resets cwd on EVERY command — start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-queue-landing && `. Never read or measure code in the main checkout /home/viktoria/src/taskboard and never run a script from there; scratch under /var/tmp.
- Do not stage any Rust-relevant path (.rs, Cargo.toml, Cargo.lock, .cargo/*.toml). If `git diff --name-only origin/main...HEAD` lists one, that is a finding — this chunk has no Rust.
- The harness's own gates, from harness/: `uv run ruff check .`, `uv run ruff format --check .`, `uv run mypy .`, `uv run pytest .`; and `uv run harness commit lint --range origin/main..HEAD` — a violation is a finding; the commit-msg hook is live. Quote every command you ran with its exit code.
- Long commands (>~5 min or >~600 s silent) run backgrounded with useful work between polls; no sleep-loop pollers; commit all landed work BEFORE any wait. Gate-lock deferral: when the lock is contended and no useful work remains, commit, report "gate deferred: lock held by <holder>", and end the stage. Never cargo mutants; never the coverage trio.
- Commits: `<type>(harness): <short-desc> (#2507)` plus a body; fix every finding by amend/reword — no duplicate-subject fixups; every commit still stands alone.
- Background hygiene: stop only background commands YOU started, by task id or PID — never by command pattern. Never print a token or credential.

1. Read .artifacts/templates/stage-digests/reviewer.md, AGENTS.md §5, §7, §8, docs/agent_dispatch.org §2 and §5, the design plan .artifacts/plans/2027-01-02-harness-merge-queue-design-plan.md §3, §4 D3, D6, D7, §5, §6, §7, §9, §10, §12, §13, the dispatch plan .artifacts/plans/2027-01-02-harness-merge-queue-dispatch-plan.md §1 and §4 (the Acceptance list is your checklist; the code-quality mandate applies to you), and the stage-1 plan with its landing sequence and outcome table.

EVIDENCE BLOCK — stage 2's hand-off block, pasted by the dispatcher between the markers:
<<<EVIDENCE
(EVIDENCE)
EVIDENCE>>>
Do not re-run a command whose evidence you hold unless you doubt a specific result — then name the doubt and re-run that one thing.

2. Begin by rebasing onto main: `git fetch origin --prune`, rebase the branch onto origin/main (AGENTS.md §8's rebase dance; drop already-merged duplicates; resolve only real conflicts). Push nothing — the orchestrator ships. Then review the FULL branch diff versus the POST-rebase base (`git diff origin/main...HEAD`).
3. Functional focus — this chunk's specific traps: (a) `git diff origin/main...HEAD -- harness/src/harness/pr/merge.py` is empty and `pr_merge`'s callers are the orchestrator's `_merge` and the queue's landing step only — quote the grep; (b) in every test's recorded argv the merge names a member PR and nothing else — search the tests for the batch PR's number ever reaching a merge argv; (c) the tree check compares TREES (`^{tree}`), reads both from fetched refs, and treats a failed read as not-equal — find the test for the unreadable case; a comparison of commit SHAs at a position after the first is a finding; (d) the turn advances only after `landed` is written, and a racing actor's `PrNotOpen(MERGED)` is handled as landed without a second merge argv — read the code path; (e) a mismatch or a refused proxy stops the sequence: after it, no later member can be admitted from that batch — find the test that tries and is refused; (f) a landing-phase ejection stops the sequence: after it no later member is admitted from that batch, and the members behind it are waiting again — read the transaction and its test; the diff adds no split logic (that is chunk 2's; a second copy is a finding); (g) finalize's close argv appears once per batch and there is no path that merges the batch PR; the local branch deletion is guarded on the `queue/` prefix; (h) `queue run` makes no merge without `admit` having returned land — a proxy landing for a walk-less entry still passes through `admit`; (i) every wait is the injected sleeper and every time the injected clock — grep the diff for `time.sleep` and `datetime.now`.
4. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle — for this package the SRP line is the module law of the 2026-12-29 design plan (§4): cli.py contains no logic and no subprocess, every decision is a pure function over injected seams, and a composing verb re-implements none of what it calls — in particular nothing re-implements a guard, a confirmation or a client call; (c) a single level of abstraction per function body. Findings are fixed on the branch like any other finding.
5. Test review is the core: no test weakened; new tests assert typed outcomes or structure, not text; no sleeps; each new test sits at the lowest layer that can observe its behaviour; no test reaches the network.
6. Your scope ENDS at the reviewed, fixed branch: do NOT push, do NOT open a PR, do NOT tear down the worktree, do NOT close issues, do NOT merge — the orchestrator ships after your report verifies, then owns the CI watch, the merge on green, the teardown and the at-merge closures (ruling Q5; #2461). Never touch main.
7. Backlog duty: see every out-of-scope finding reach the tracker autonomously (AGENTS.md §7 standing authorization) — open or comment on `backlog:` GitHub issues when your session can call `gh`; a harness-dispatched stage puts each finding in the report block's `out_of_scope` instead (ruling Q5, #2395). "No push" never means "no issues"; report the numbers where filing happened.

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` carrying: v: 1, chunk: 3, stage: 3, status, commits, gates, tests_added, goldens_touched (empty), deviations, out_of_scope, blocker.

Report before the block: verdict, findings (functional and mandate), what you fixed. Never touch main.
```

## 5. Chunk 4 — Walk integration and cutover (`dx/harness-queue-cutover`, #2508)

- **Covers** (normative: design §4 D8, D10, D11, D12, D14; §6; §8; §11;
  §12; §16):
  1. The queue step at the top of the walk's `MERGING` arm: the
     idempotent enqueue (the evidence-run lookup and the merges-into-
     `main` read as new argv builders with pure parsers), the due step,
     the decision; in `shadow` every decision is a NOTE and the walk
     merges as today, in `enforce` a wait never reaches `_merge`.
  2. The forward transition `MERGING --queue_ejected--> FIXUP_RUNNING`
     (outcomes `conflict`, `red`) with the fixup task derived from the
     ejection's evidence, bounded by the existing fixup-attempts
     counter (`FIXUP_MAX_ATTEMPTS`, three — as today; design D11);
     `dispatch resume` at `MERGING` re-entering the arm.
  3. `harness queue add <pr> [--force-batch]`: the `pr_merge` guard
     list as it stands plus the linearity check and the `queue/`
     head-branch refusal (design §10), the plan reported, the exit
     codes.
  4. The `queue` section of `harness status` (JSON and the one-screen
     summary; the golden re-pinned in the same commit).
  5. The law edits, exactly as the stage-1 plan lists them: `AGENTS.md`
     §8 (the non-strict bullet's transient-state sentence replaced;
     merge-on-green restated), `docs/agent_dispatch.org` §2 and §10,
     and a "queue verbs" section in `harness/README.md`.
- **Explicit non-goals**: `QUEUE_MODE` lands as `shadow` — the flip to
  `enforce` is a human gate after a shadow week; the stage digests and
  `dispatch status` are byte-unchanged; no CI workflow change; `ci-fix`
  handling is unchanged; `pr merge`'s guards are byte-unchanged.
- **Acceptance**:
  - [ ] In `shadow` the walk's `pr_merge` call happens whatever the
        decision, and each decision is one NOTE with its facts.
  - [ ] In `enforce` a wait decision never reaches `_merge`; a direct
        decision and a landing turn do.
  - [ ] The wait parks with reason `queue_wait`, exit 2, the row
        unchanged at `MERGING`; `dispatch resume` there re-enters the
        queue step and never re-issues a merge for a merged PR.
  - [ ] An ejection moves the row to `FIXUP_RUNNING` with its outcome
        and counts on the existing `fixup_attempts`; a run ejected
        `FIXUP_MAX_ATTEMPTS` times fails as today, never silently.
  - [ ] `queue add` refuses each guard with that guard's own type,
        refuses a non-linear branch and a PR whose head branch carries
        the `queue/` prefix, reports direct, batch or waiting, and
        `--force-batch` reports batch when direct was possible.
  - [ ] The evidence-run lookup requires a successful run for exactly
        the head SHA, and "nothing merged since" is strict on time.
  - [ ] The law edits are exactly those the stage-1 plan lists;
        `scripts/stage-digest-check.sh` exits 0; the digests are
        byte-unchanged.
  - [ ] The `harness status` golden is re-pinned in the same commit as
        the section it pins.
  - [ ] The harness gates are green; no existing test weakened; no
        network, no sleep, no wall-clock read; typed assertions only.

**Prompt 4.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 4 of the harness merge-queue implementation dispatch plan ("walk integration and cutover", branch dx/harness-queue-cutover, issue #2508) in the taskboard repo.

Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-queue-cutover on branch dx/harness-queue-cutover, prepared for this run by the harness's orchestrator off the fetched origin/main. THE CWD TRAP: your shell resets cwd on EVERY command — start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-queue-cutover && `. If the worktree is missing, STOP and report — never recreate it. Never read or measure code in the main checkout /home/viktoria/src/taskboard and never run a script from there; scratch files go under /var/tmp, never /tmp.

Precondition: `git rev-parse --abbrev-ref HEAD` prints dx/harness-queue-cutover, and chunks 1–3 have landed — `git log --oneline -8 --grep='(#2505)'`, `--grep='(#2506)'` and `--grep='(#2507)'` each show commits. If not, STOP and report instead of planning.

1. FIRST action: create your deliverable with its title and outline stub before any further reading — .artifacts/plans/<today>-harness-queue-cutover-plan.md (#2136).
2. Read, in order: .artifacts/templates/stage-digests/planner.md; AGENTS.md §5, §7, §8 (merge-on-green and the non-strict bullet — whose last sentence this chunk replaces) and §10; docs/agent_dispatch.org §2, §3, §4 and §10; the design plan .artifacts/plans/2027-01-02-harness-merge-queue-design-plan.md — §0, §1 (facts 1, 2, 3, 9, 10, 11, 13, 14, 15), §3, §4 D1, D8, D10, D11, D12, D14, §5, §6, §7, §8, §11, §12, §13, §16; the dispatch plan .artifacts/plans/2027-01-02-harness-merge-queue-dispatch-plan.md §1 and §5 (the Acceptance list is what stage 3 will review against). The digest's Rust-only rules are inert for this package; its discipline rules bind.
3. Read the seams you extend: harness/src/harness/dispatch/orchestrator.py IN FULL — the `_drive` loop, the READY_FOR_MERGE and MERGING arms, `_merge` and `_finish_flow`, `resume_run` at MERGING, `_fixup_round`, the MainRed wait and its constants (line numbers as of main at 45cbaaf6b: 1417-1464, 1092-1201, 1714-1733, 992-1072 — re-anchor by name if they moved); harness/src/harness/dispatch/ledger.py (the transition table and `DispatchEventKind`); harness/src/harness/pr/merge.py IN FULL (the snapshot reads and the guard list you reuse for `queue add` — note which helpers are private today); harness/src/harness/gh/runs.py (`ci_main_runs_argv` — the model for the evidence-run lookup) and gh/pulls.py; harness/src/harness/status.py and the status golden test in harness/tests/test_cli.py; the chunk 1–3 queue package and tests; harness/README.md; the two law files named in Covers. Tests you must not break: every file under harness/tests/ — in particular test_dispatch_orchestrator.py, test_pr_merge.py and test_cli.py — and every tests/scripts/*-test.sh.
4. Write the TDD-first chunk plan in the house [Plan] style. Settle, with a recorded decision each: the queue step's exact place in the MERGING arm and its control flow (enqueue, due step, decision, park) with the bound and the park reason; the evidence-run lookup's argv and parser (a successful CI run for exactly the head SHA) and the merges-into-main read's argv and parser, with `nothing_merged_since` strict on time; how the snapshot's facts are assembled from git and gh reads; the `queue_ejected` transition row and its `DispatchEventKind` member (the ledger's event mirror — distinct from the logstore's `EventKind`, of which design §5 adds none), the fixup task for each outcome, and how the existing `FIXUP_MAX_ATTEMPTS` bound applies to queue ejections (D11: as today); the `dispatch resume` change at MERGING; how `QUEUE_MODE` is read and how a test forces `enforce` without touching production defaults; whether `pr_merge`'s private snapshot helpers are lifted to public names for `queue add` (record the decision and keep the guard list byte-identical); the `queue add` document, its `queue/` head-branch refusal and exit codes; the `queue` section of `harness status` — JSON shape, the summary line, the golden; the exact text of every law edit, each citing design §11 or §16 (the transient-state sentence replaced; merge-on-green restated; the dispatcher's duty in agent_dispatch.org §2 and §10; the README section); the test catalogue — every test named (file and function) at the lowest layer that observes its behaviour, the World fixture scripting the queue's reads, typed assertions — and the RED→GREEN order. Resolve every open question with a recorded decision; a deviation from the design needs a recorded reason.
5. Commit it: `docs(plan): <subject> (#2508)` with a body. No implementation; no push; never --no-verify. You need no cargo command; if you ever run one it goes through scripts/memory-gate.sh.
6. Backlog duty: see every out-of-scope finding reach the tracker autonomously (AGENTS.md §7 standing authorization) — open or comment on `backlog:` GitHub issues when your session can call `gh`; a harness-dispatched stage puts each finding in the report block's `out_of_scope` instead (ruling Q5, #2395). "No push" never means "no issues"; report the numbers where filing happened.

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` carrying: v: 1, chunk: 4, stage: 1, status (done | blocked | deferred), commits (shas), gates (a list of {cmd, exit, passed, failed}), tests_added, goldens_touched (an empty list), deviations, out_of_scope (a list of {title, body}), blocker. The harness parses this block — produce it exactly.

Report: plan path, the queue step's control flow, the law-edit texts, decisions, risks, estimated diff size.
```

**Prompt 4.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 4 of the harness merge-queue implementation dispatch plan ("walk integration and cutover", branch dx/harness-queue-cutover, issue #2508).

DISCIPLINE (binding — AGENTS.md and docs/agent_dispatch.org are the law; this is the restatement):
- Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-queue-cutover on branch dx/harness-queue-cutover. THE CWD TRAP: your shell resets cwd on EVERY command — start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-queue-cutover && `. The orchestrator prepared your worktree; if it is missing, STOP and report — never recreate it. Never read or measure code in the main checkout /home/viktoria/src/taskboard and never run a script from there; scratch files go under /var/tmp, never /tmp.
- Do not stage any Rust-relevant path (.rs, Cargo.toml, Cargo.lock, .cargo/*.toml) — that would turn the pre-commit hook into a gated clippy build. This chunk needs none; if you find it does, STOP and report instead. If you ever run cargo it goes through scripts/memory-gate.sh — never bare, never --no-verify.
- The harness's own gates, from harness/: `uv run ruff check .`, `uv run ruff format --check .`, `uv run mypy .`, `uv run pytest .` — fast enough for the foreground; run them after every change. Quote every command you ran with its exit code.
- Long commands (>~5 min or >~600 s silent) run backgrounded with useful work between polls; no sleep-loop pollers; commit all landed work BEFORE any wait. Gate-lock deferral: when the lock is contended and no useful work remains, commit, report "gate deferred: lock held by <holder>", and end the stage. Never cargo mutants; never the coverage trio (CI's Code Coverage job is the oracle).
- Commits: `<type>(harness): <short-desc> (#2508)` plus a body; every commit stands alone; fixups are folded by amend/reword, never committed as duplicate-subject commits. The `harness status` golden is re-pinned in the SAME commit as the section it pins.
- Background hygiene: stop only background commands YOU started, by task id or PID — never by command pattern. Never print a token or credential.

1. Read, in order: .artifacts/templates/stage-digests/implementer.md; AGENTS.md §5, §7, §8, §10; docs/agent_dispatch.org in full; the design plan .artifacts/plans/2027-01-02-harness-merge-queue-design-plan.md §3, §4 D1, D8, D10, D11, D12, D14, §5, §6, §7, §8, §11, §12, §16; the dispatch plan .artifacts/plans/2027-01-02-harness-merge-queue-dispatch-plan.md §1 and §5; then the stage-1 plan .artifacts/plans/*-harness-queue-cutover-plan.md in your worktree (its control flow, law-edit texts, test catalogue, decisions and RED→GREEN order are binding; a deviation needs a recorded reason). The digest's Rust-only rules are inert for this package; its discipline rules bind.
2. Implement exactly per the stage-1 plan, TDD: write or flip the test first, see it fail for the expected reason, then implement. A failing new test is as likely a production bug as a test bug — judge both before changing anything. Never weaken a correct test to make it pass.
3. HARNESS HARD RULES (design §3, binding): every decision is a pure function over supplied values; effects compose the queue package and `pr merge` and re-implement none; argv is a list, never a shell string; every JSON document carries `schema` and `v`; no test touches the network; typed assertions only; no sleeps and no wall-clock reads — the walk waits through its injected sleeper; no quality ceilings; Python 3.12 syntax only; mypy strict clean; the dependency set is unchanged.
4. THIS CHUNK'S OWN LAW (design P1, P4, P7 and D10, D11, D12, D14): `pr_merge`'s guard list, its argv and its exit codes are byte-identical — `git diff origin/main...HEAD -- harness/src/harness/pr/merge.py` shows at most the lifting of private helpers to public names that the stage-1 plan records; the queue step writes the ledger before it acts and re-reads before every effect; a state transition goes through the transition table, never `force_state` on the forward path; `QUEUE_MODE` lands as `shadow` — you do not flip it; the stage digests under .artifacts/templates/stage-digests/ are byte-unchanged (`git diff origin/main...HEAD -- .artifacts/templates/stage-digests/` is empty); no stage agent gains a command to run; the law edits are exactly the texts the stage-1 plan lists.
5. Order of work: the two gh reads with their parsers, the snapshot assembly, the queue step in the MERGING arm in both modes, the park and the resume change, the `queue_ejected` transition and the fixup task, `queue add`, the `harness status` section with its golden, the law edits and the README. Commit after each behaviour goes green; no WIP subjects.
6. Before every commit confirm `git diff --cached --name-only` contains no Rust-relevant path. After the law edits run `scripts/stage-digest-check.sh --self-test && scripts/stage-digest-check.sh` and quote the exit code.
7. No push, no PR — the orchestrator ships after your report verifies (ruling Q5; #2461). Never merge; never touch main.
8. Backlog duty: see every out-of-scope finding reach the tracker autonomously (AGENTS.md §7 standing authorization) — open or comment on `backlog:` GitHub issues when your session can call `gh`; a harness-dispatched stage puts each finding in the report block's `out_of_scope` instead (ruling Q5, #2395). "No push" never means "no issues"; report the numbers where filing happened.

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` carrying: v: 1, chunk: 4, stage: 2, status (done | blocked | deferred), commits (shas), gates (a list of {cmd, exit, passed, failed}), tests_added, goldens_touched, deviations, out_of_scope (a list of {title, body}), blocker. The harness parses this block — produce it exactly.

Report before the block: every gate command verbatim with exit code and counts, the tests you added, the golden you re-pinned, each deviation from the plan with its reason, the issues filed or commented.
```

**Prompt 4.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 4 of the harness merge-queue implementation dispatch plan ("walk integration and cutover", branch dx/harness-queue-cutover, issue #2508).

DISCIPLINE (binding — AGENTS.md and docs/agent_dispatch.org are the law; this is the restatement):
- Where you work: /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-queue-cutover on branch dx/harness-queue-cutover (recreate nothing; if missing, STOP and report). THE CWD TRAP: your shell resets cwd on EVERY command — start every command with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-queue-cutover && `. Never read or measure code in the main checkout /home/viktoria/src/taskboard and never run a script from there; scratch under /var/tmp.
- Do not stage any Rust-relevant path (.rs, Cargo.toml, Cargo.lock, .cargo/*.toml). If `git diff --name-only origin/main...HEAD` lists one, that is a finding — this chunk has no Rust.
- The harness's own gates, from harness/: `uv run ruff check .`, `uv run ruff format --check .`, `uv run mypy .`, `uv run pytest .`; and `uv run harness commit lint --range origin/main..HEAD` — a violation is a finding; the commit-msg hook is live. Quote every command you ran with its exit code.
- Long commands (>~5 min or >~600 s silent) run backgrounded with useful work between polls; no sleep-loop pollers; commit all landed work BEFORE any wait. Gate-lock deferral: when the lock is contended and no useful work remains, commit, report "gate deferred: lock held by <holder>", and end the stage. Never cargo mutants; never the coverage trio.
- Commits: `<type>(harness): <short-desc> (#2508)` plus a body; fix every finding by amend/reword — no duplicate-subject fixups; every commit still stands alone; a golden and the change it pins stay in one commit.
- Background hygiene: stop only background commands YOU started, by task id or PID — never by command pattern. Never print a token or credential.

1. Read .artifacts/templates/stage-digests/reviewer.md, AGENTS.md §5, §7, §8, §10, docs/agent_dispatch.org §2, §3, §5 and §10, the design plan .artifacts/plans/2027-01-02-harness-merge-queue-design-plan.md §3, §4 D1, D8, D10, D11, D12, D14, §5, §6, §8, §11, §12, §13, §16, the dispatch plan .artifacts/plans/2027-01-02-harness-merge-queue-dispatch-plan.md §1 and §5 (the Acceptance list is your checklist; the code-quality mandate applies to you), and the stage-1 plan with its control flow and law-edit texts.

EVIDENCE BLOCK — stage 2's hand-off block, pasted by the dispatcher between the markers:
<<<EVIDENCE
(EVIDENCE)
EVIDENCE>>>
Do not re-run a command whose evidence you hold unless you doubt a specific result — then name the doubt and re-run that one thing.

2. Begin by rebasing onto main: `git fetch origin --prune`, rebase the branch onto origin/main (AGENTS.md §8's rebase dance; drop already-merged duplicates; resolve only real conflicts). Push nothing — the orchestrator ships. Then review the FULL branch diff versus the POST-rebase base (`git diff origin/main...HEAD`).
3. Functional focus — this chunk's specific traps: (a) `QUEUE_MODE` still defaults to `shadow` in config.py — a branch that lands in `enforce` is a finding; (b) in shadow the walk reaches its `pr_merge` call whatever the decision — read the test that pins the wait-then-merge path, not its name; in enforce a wait never does; (c) the evidence-run lookup accepts only a successful run for exactly the head SHA — probe with a fixture whose run succeeded for an older head, and one whose run is still in progress; "nothing merged since" compares strictly after the run's start — a merge at the same second counts as moved; (d) `git diff origin/main...HEAD -- harness/src/harness/pr/merge.py` shows only helper renames the stage-1 plan records, and the guard order in `_first_guard` is byte-identical to origin/main — paste both versions side by side as your evidence; (e) the `queue_ejected` row is in the transition table and nowhere is `force_state` used on a forward path — grep the diff; (f) `dispatch resume` at MERGING never re-issues a merge for a merged PR (the existing test still passes unchanged) and otherwise re-enters the arm; (g) `git diff origin/main...HEAD -- AGENTS.md docs/agent_dispatch.org harness/README.md` shows ONLY the law edits the stage-1 plan lists, each traceable to design §11 or §16 — any other law-text change is a finding and is reverted; `git diff origin/main...HEAD -- .artifacts/templates/stage-digests/` is empty; `scripts/stage-digest-check.sh --self-test && scripts/stage-digest-check.sh` exits 0 (quote it); (h) the `queue add` path runs the same guard list a merge runs — no second copy of a guard exists (grep for a re-typed check) — and refuses a PR whose head branch carries the `queue/` prefix; (i) the `harness status` golden was re-pinned in the commit that added the queue section (`git log --oneline -- harness/tests/goldens/status_summary_table.txt` is one commit inside this branch) and the table shows the queue line for an empty queue; (j) the enqueue is idempotent — a walk that re-enters the arm twice leaves one entry — and the entry's run id is the walk's.
4. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle — for this package the SRP line is the module law of the 2026-12-29 design plan (§4): cli.py contains no logic and no subprocess, every decision is a pure function over injected seams, and a composing verb re-implements none of what it calls — the MERGING arm orchestrates the queue step; it holds no queue logic of its own; (c) a single level of abstraction per function body. Findings are fixed on the branch like any other finding.
5. Test review is the core: no test weakened; new tests assert typed outcomes or structure, not text; no sleeps; each new test sits at the lowest layer that can observe its behaviour; no test reaches the network.
6. Your scope ENDS at the reviewed, fixed branch: do NOT push, do NOT open a PR, do NOT tear down the worktree, do NOT close issues, do NOT merge — the orchestrator ships after your report verifies, then owns the CI watch, the merge on green, the teardown and the at-merge closures (ruling Q5; #2461). Never touch main.
7. Backlog duty: see every out-of-scope finding reach the tracker autonomously (AGENTS.md §7 standing authorization) — open or comment on `backlog:` GitHub issues when your session can call `gh`; a harness-dispatched stage puts each finding in the report block's `out_of_scope` instead (ruling Q5, #2395). "No push" never means "no issues"; report the numbers where filing happened.

REPORT CONTRACT: your LAST message before you stop IS your report, and it ENDS with exactly one fenced yaml block keyed `harness_stage_report` carrying: v: 1, chunk: 4, stage: 3, status, commits, gates, tests_added, goldens_touched, deviations, out_of_scope, blocker.

Report before the block: verdict, findings (functional and mandate), what you fixed. Never touch main.
```

## 6. Completion bookkeeping

- **Issues.** Each chunk's PR closes its own issue through the PR body
  the orchestrator composes (`Closes #2505`, #2506, #2507, #2508 — one
  close keyword each, no other). #2500, the strategy's tracker, stays
  open after chunk 4: comment on it with the shadow week's counts when
  the flip to `enforce` is proposed.
- **Deliberately not dispatched here**: the flip of `QUEUE_MODE` to
  `enforce` — a human gate after a shadow week of `dispatch.queue`
  notes (design D14; a one-line change plus its tests, its own small
  PR); joining an in-flight batch, parallel singleton runways and
  culprit attribution (design §15) — revisit if the shadow week shows
  batches are common; an automatic re-run of a red batch (the
  flaky-test regime owns flakes); phase 4's CI timing report and the
  PR-lane red-rate report (#2500).
- **What opens once chunk 4 merges.** The dispatcher dogfoods the batch
  path deliberately — `harness queue add <pr> --force-batch` on the
  next real pull request — and records the outcome (one NOTE trail, one
  closed batch PR) on #2500. After a shadow week the operator decides
  the flip; once `enforce` is the default, AGENTS.md §8's non-strict
  bullet is already true as written.
