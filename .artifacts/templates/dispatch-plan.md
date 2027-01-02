# Dispatch Plan Template

<!--
How to use: copy this file to
`.artifacts/plans/YYYY-MM-DD-<topic>-dispatch-plan.md`
(`...-implementation-dispatch-plan.md` when it dispatches an accepted
design plan; `...-wave<N>-dispatch-plan.md` for roadmap waves), delete
these guidance comments, and fill every `<...>` placeholder. Never
commit a filled-in copy into `templates/`.

A dispatch plan chunks an ALREADY-ACCEPTED body of work (a design
plan, a roadmap wave, a triage batch) into independently shippable
pieces and prescribes the three-stage agent execution for each chunk.
It contains no code and no implementation decisions — those belong to
the chunk plans its stage-1 agents write. Design questions that are
still open belong in a design round *before* the dispatch plan, not
in it.

Exemplars to imitate (newest house style first):
- `.artifacts/plans/2026-10-14-future-directions-wave0-dispatch-plan.md`
  — research/docs chunks, human gates, evidence & artefact mandate
- `.artifacts/plans/2026-10-12-connect-flow-implementation-dispatch-plan.md`
  — the canonical implementation-chunk shape + code-quality mandate
- `.artifacts/plans/2026-10-12-reminders-implementation-dispatch-plan.md`
  — serial implementation chunks across crate boundaries

Fill-in quality bar: every chunk's prompts must name their normative
origin sections by number, name the chunk's specific traps (from the
origin's facts/risks — not generic advice), and leave nothing
implicit. When the origin includes a UX journey plan, prompts name its
sections by ID (US-n stories, US-n/S-k steps, W-x wiring rows, R-x
rulings) the same way they name origin sections by number. A reader
who has never seen the origin must be able to dispatch the chunks
from this document alone.
-->

# [Plan] <Topic> — Dispatch Plan & Agent Prompts

- **Date**: <YYYY-MM-DD>
- **Kind**: dispatch plan — three-stage agent prompts (planning →
  <implementation | execution | research> → review) for the <N>
  <chunks | work items> of <one-line description of the accepted
  work being dispatched>. No code in this commit.
- **Origin**: <path(s) of the accepted design plan / roadmap /
  backlog-review session this dispatches, with the normative section
  numbers>, plus the user's <date> chunking/approval decision.
- **Status**: <READY | PARTIALLY READY> — what is dispatchable now;
  which chunks are gated on which merges or human decisions; and what
  is deliberately **not** dispatched here (<deferred items + their
  homes>).

## 1. Chunks & ordering

| Chunk | <Origin> slice | Branch | Covers | UX coverage | Size |
|---|---|---|---|---|---|
| 1 | <WI-x / D-y / §z> | `<category>/<scope>-<desc>` | <one line: files + behaviour + explicit non-goals> | <US-n/S-k + W-x IDs this chunk implements, or `n/a — no surface delta` for engine-only chunks. Only when the origin cites a UX journey plan; otherwise `no UX plan in origin`> | S/M/L |
| … | | | | | |

<!-- UX coverage column (only meaningful when the origin cites a UX
journey plan — docs/ux_planning.org): the chunk set as a whole must
cover every P1 story step end-to-end (the P1-slice rule); a dispatch
plan whose origin includes a UX plan and whose chunks leave a P1 step
uncovered is invalid at planning time. -->

**Dependency graph**: <which chunks are order-independent (both off
`main`, disjoint files — serial or parallel), which are gated on
which merges or on a human gate, and the default dispatch order.>

**Dispatch mechanics**: one agent session per prompt, in order
(N.1 → N.2 → N.3 within a chunk); independent chunks may run
concurrently as separate sessions; never two agents share a
worktree. Every chunk works in `../taskboard-WT-<branch>` next to
the project root (AGENTS §8), branched off the then-current `main`,
no PR ever stacked. **Branch names are never reused after their PR
lands** (AGENTS §8, issue #415): a resume/second round of a chunk
works on `<branch>-v2` (or re-branches off the fetched `origin/main`),
never on the landed branch — the doctor treats any worktree whose
`HEAD` is fully contained in `origin/main` as disposable. Create
worktrees with `git worktree add -b <branch>
../taskboard-WT-<branch>` (never `git worktree add <path> main`).
Disk hygiene (AGENTS §8 worktree lifecycle): any
agent creating or recreating a worktree first runs a **current** copy
of `scripts/worktree-doctor.sh` (a worktree at the fetched
`origin/main`, or `git show origin/main:scripts/worktree-doctor.sh`
written to a temp path) with `WORKTREE_DOCTOR_ROOT` anchored at the
main checkout — the main checkout's on-disk copy may be stale (#2286);
a nonzero exit (free disk below the floor) stops the chunk; stage 3
removes the worktree as its final handoff task.

**Shared execution model** (binding for every chunk):

**Long-command discipline** *(binding for every chunk, every stage —
added 2026-11-16 from the framework rollout; full law:
`docs/agent_dispatch.org`)*: a subagent is killed after ~600s without
observable activity, so long silent commands kill working agents.

1. *The coverage trio never runs inside a subagent*: a stage-2/stage-3
   agent's gate is the pre-commit hooks (automatic) plus
   `scripts/run-quality-gates.sh cargo nextest run $(scripts/affected-crates.sh)`
   (the affected crates, ruling Q3 2027-01-01 — the touched crates and
   every dependent, `--workspace` for a shared-root change;
   flock-safe; background + poll with useful work between polls if
   needed). The full suite is the PR's required checks; the dispatcher
   may run the full AGENTS §10 suite in its own session between stage
   2's landing and stage 3's ship; CI's Code Coverage check runs it
   authoritatively on `main` after the merge (the non-strict merge
   policy, 2027-01-01; #2500).
2. *Stage 3's scope ends at PR-open*: the stage-3 agent rebases,
   reviews, fixes, and reports. Shipping splits by world (ruling
   Q5, 2026-12-29; #2461): in a harness-dispatched run NO stage
   pushes or opens a PR — after the stage's local facts verify,
   the orchestrator pushes the branch and opens the PR through
   the harness's `pr open` path, then owns the watch (the
   unattended merge of ruling A1 runs from there); in an
   interactive/by-hand protocol run the stage-3 agent pushes the
   branch (`--force-with-lease` when needed, never plain
   `--force`), opens the PR, and reports the URL. The dispatcher
   owns `gh pr checks --watch` either way, the
   `mergeStateStatus CLEAN` verification, teardown, and at-merge issue
   closures.
3. *Any command a subagent expects to exceed ~5 minutes runs
   backgrounded* with short interleaved polls and useful work between
   polls — and the agent commits all landed work BEFORE any wait.
   *Flock deferral (#879)*: when the gate lock is contended and no
   other useful work remains, never block — commit all landed work,
   report "gate deferred: lock held by <holder>", and end the stage;
   the dispatcher runs the gate.
4. *Stage prompts restate this discipline verbatim* (an agent that
   must find it in another file will not carry it).
5. *Dispatcher stage-exit verification*: before dispatching stage N+1,
   the dispatcher verifies stage N's landed state in the worktree
   (commits present, tree clean, gate evidence re-runnable). A stalled
   or quota-cut stage is completed from its landed commits or resumed
   with a state-check message — never re-dispatched blind.
6. *Resource law (concurrency cap + memory gate)*: at most **3
   concurrent work-performing agents per box**, staggered ≥3 minutes
   apart (cold pre-commit build peaks must not align); the
   **dispatcher's full §10 suite counts as ONE slot toward the ≤3
   cap** (agents + suite runs ≤ 3 total; `run-quality-gates.sh`'s
   flock still serializes suites; the memory gate still guards every
   agent build) — the suite is the heaviest single slot on the box, so
   stagger it ≥3 minutes from any agent start like any other slot. The
   strict **zero-agent free window is reserved for when
   `memory-gate.sh --status` shows pressure** (MemAvailable below the
   floor — the always-on free-window framing was the 2026-11-17 OOM
   report's belt-and-braces rule, demoted to pressure-triggered by
   #1063). Bench/measurement worktrees live outside the
   `taskboard-WT-*` glob. Docs-only stages count toward the cap (their
   commits trigger hook builds). Any real build (>~1 min) and the
   pre-commit hook's clippy step route through `scripts/memory-gate.sh`
   (cross-worktree flock + `MemAvailable` floor, bounded wait,
   `--status`); the full §10 suite keeps
   `scripts/run-quality-gates.sh`. *Two-mode routing*: builds and
   the hook's clippy step route gated-hold; self-capped long runs
   (mutants/miri-style — own job cap + wall-clock cap) route
   `memory-gate.sh --preflight` only; never hold the gate lock across a
   multi-hour run. Gate deferral follows item 3. *Mutations only in
   dedicated mutation work* (operator ruling 2026-12-16): stage-2 and
   stage-3 agents never run `cargo mutants` — mutation testing belongs
   to a dedicated mutation-testing chunk or mutation-issue work only
   (AGENTS.md §10).
   Evidence: the 2026-11-17 global OOM
   (`.artifacts/reports/2026-11-17-oom-incident-concurrency-learning-report.md`);
   full law: `docs/agent_dispatch.org` §2.

**Execution protocol** *(binding for every chunk — added 2027-01-02
from the merge-queue round, #2518; full law: `docs/agent_dispatch.org`
§11)*: a stage agent that deliberates a whole write in one request
ends its turn empty (its reasoning runs to the output cap). The plan's
chunk spec therefore carries: the RED→GREEN steps as commit-sized
pieces (one file area, ≤~150 lines per write); the reading slices for
each section the planner writes; and, for any new child process, `gh`
read or event on an existing path, the fixture-impact decision — how
the existing tests keep their scripts, never the implementer's
question. Stage prompts restate the protocol (an agent that must find
it in another file will not carry it).

0. **Every stage, every agent**: out-of-scope findings reach the
   tracker the moment they are discovered, without asking (AGENTS
   §7 standing authorization): interactive sessions open
   `backlog:` GitHub issues (or comment on existing ones);
   harness-dispatched stage sessions put them in the hand-off
   block's `out_of_scope` and the pipeline files them (ruling Q5,
   #2395). "No push / no PR" governs git refs only — never issues.

**Agent-facing read verbs (#2391)**: stage prompts hand agents the
read-only fact surface once — `harness version`, `harness status`,
`harness milestone progress`, `harness issue search/show/rank/due`,
`harness wt status`, `harness cache status`, `harness gates
status`, `harness pr status`, `harness log show/tail` — documented
in `.agents/skills/harness-read/SKILL.md`; a prompt references the
skill instead of restating the verbs' documentation.

1. **Stage 1 — planning agent**: creates the worktree
   `../taskboard-WT-<branch>` on a new branch off the current
   `main`, writes the TDD-first plan at
   `.artifacts/plans/<today>-<topic>-plan.md` in the house `[Plan]`
   style, resolving every open question with a recorded decision,
   commits it (`docs(plan): …`). No implementation, no push. Origin
   sections marked normative are binding; deviations need a recorded
   reason.
2. **Stage 2 — <implementation | execution | research> agent**:
   continues in that worktree (recreates it on the branch if
   missing — if the branch or the worktree path's PR already landed,
   create `<branch>-v2` instead per AGENTS §8; never
   `git worktree add <path> main`), executes per the approved plan — <implementation: TDD,
   every commit standalone (rebase-merge hygiene) — when a chunk changes
   committed goldens, the golden re-baseline rides the SAME commit as the
   behaviour change it witnesses (a split produces a red intermediate
   commit under rebase merges; PNG review extracts both images from the
   single commit's tree and compares against the parent); a plan
   that names a golden regeneration cites the sanctioned spelling —
   (`scripts/regen-atlas-goldens.sh <job>` for the atlas tiers; for the
   journeys tier, the targeted per-test run that
   `docs/testing_strategy.org` §7 documents) — and never spells an
   atlas regeneration as a hand-inlined `TASKBOARD_REGEN_GOLDENS=1 ...`
   command (#2271); fast gate green per
   the long-command discipline above (the dispatcher owns the full
   suite) | research: the experiments and the deliverable
   report>. When the origin cites a UX journey plan: implement exactly
   the wiring inventory rows this chunk claims, embed journey-step
   tokens in test names, and run `scripts/ux-coverage.sh <plan> --gate`
   before reporting done (MISSING on a claimed row is not done). Does
   **not** push or open a PR. Reports deviations.
3. **Stage 3 — review agent** *(protocol amended 2026-10-18; scope
   narrowed 2026-11-16 per the long-command discipline)*:
   **begins by rebasing onto `main`** — `git fetch origin --prune`,
   rebase the branch onto `origin/main` (AGENTS §8's rebase dance:
   drop already-merged duplicate commits; resolve only real
   conflicts), push `--force-with-lease` if the rebase rewrote
   history — then reviews the entire branch diff versus the
   **post-rebase** base against the chunk's acceptance criteria +
   AGENTS rules **plus the mandate below**, re-runs whatever gates
   apply (fast gate per the discipline above), implements fixes for
   every finding on the branch (amend/reword, never duplicate-subject
   fixups). **Its scope ends at PR-open** (interactive/by-hand
   protocol): push the branch, open the PR to `main` with `gh`, and
   report the URL. Under harness dispatch no stage ships: after the
   stage's local facts verify, the orchestrator pushes and opens the
   PR (ruling Q5; #2461). Either way the *dispatcher* owns the CI
   watch, the `mergeStateStatus CLEAN`
   verification (`BEHIND`/`DIRTY` ⇒ rebase, push `--force-with-lease`,
   repeat), **the teardown** — from the project root, `git -C
   /home/viktoria/src/taskboard worktree remove --force
   ../taskboard-WT-<branch>` (absolute anchor per AGENTS §8; confirm
   via `git worktree list`) — and at-merge issue closures. Since the
   operator ruling 2026-12-29 the dispatcher also merges on green:
   `gh pr merge --rebase` once every required check is green and
   `mergeStateStatus` is `CLEAN` — never past a failing or pending
   check. The handoff contract is "PR open + checks green + merge
   state `CLEAN` + merged + worktree removed", so the chunk leaves no
   36–55G of build output behind. When the
   origin cites a UX journey plan, stage 3 additionally carries the
   **UX completeness mandate**: re-run `scripts/ux-coverage.sh <plan>
   --gate`; then execute the walkthrough protocol (docs/ux_planning.org)
   over every P1 story — the four walkthrough questions per step with
   evidence, then the six-heuristic pass over touched surfaces;
   BLOCKER/MAJOR findings are fixed on the branch, MINOR findings
   become backlog issues. Reports a verdict. Never merges;
   never touches `main`. (<`main` is
   branch-protected — the dispatcher merges on GitHub once the required
   checks pass; AGENTS §8.>)

**<Code-quality | Evidence & artefact> mandate** (stage 3, every
chunk — pick per chunk kind):

- **Implementation chunks — code-quality mandate**: beyond functional
  review, evaluate (a) code quality: naming, comment discipline
  (comments state constraints, not narration), idiomatic use of the
  approved stack, no dead code or speculative generality, test
  quality per AGENTS §5; (b) the Single Responsibility Principle:
  the crate-role boundaries of AGENTS §2 are the SRP line — a
  boundary violation is an SRP violation; (c) a single level of
  abstraction per function body: a function either orchestrates
  named operations or works in primitive data, never mixes. Findings
  are fixed on the branch like any other finding. <Copy the full
  verbatim text from an existing implementation dispatch plan rather
  than paraphrasing.>
- **Research/docs chunks — evidence & artefact mandate**: every
  factual claim carries evidence (the command run + observed
  outcome, or a verifiable source + what it states) and experiments
  are reproducible from the report's method section; recommendations
  are decision-grade (options, trade-offs, exactly **one**
  recommendation, consequences for later work); repo hygiene
  (scratch code and captured payloads never land — evidence is
  excerpts inside the report; the PR diff is exactly the chunk's
  artefacts); scope discipline (out-of-scope ideas go to the backlog
  per its template, not into the report).

## 2. Chunk 1 — <name> (`<branch>`)

- **Covers**: <origin sections by number — normative. The exact
  files/commands/behaviours, and the explicit non-goals ("no X, no
  Y, no Z") so the boundary is not re-derived.>
- **Deliverable** <research/docs chunks only>: <report/doc paths +
  bookkeeping edits that make up the entire allowed diff.>
- **Acceptance**: <the checklist stage 3 reviews against: behaviours
  pinned by which tests/journeys, gates green, the exact diff shape,
  the bookkeeping edits.>
- **Fixture impact** <only when the chunk adds child processes, `gh`
  reads, events or new exits to an existing path>: <how the existing
  tests keep their scripts — a standing answer on the intercept runner
  or one fixture helper; decided here, never by the implementer
  (`docs/agent_dispatch.org` §11).>

**Prompt 1.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk <N> of <dispatch-plan short name> ("<chunk name>", branch <branch>) in the taskboard repo at /home/viktoria/src/taskboard.

<Only if gated — precondition line: verify <merge/acceptance/state> before starting (git log / status header); if it does not hold, STOP and report instead of planning.>

1. Read AGENTS.md, then <origin docs with their normative section numbers> and the dispatch plan <path> §1/§<n>.
2. Read the current seams you will extend: <files + what to look for in each>, plus the tests you must not break: <paths>.
3. Run scripts/worktree-doctor.sh from the project root /home/viktoria/src/taskboard first (nonzero exit = free disk below the floor: STOP and report instead of planning), then create the worktree with git worktree add -b <branch> ../taskboard-WT-<branch> off main (never without -b and never on main — AGENTS §8 active-worktree safety).
4. Write a detailed TDD-first plan at .artifacts/plans/<today>-<topic>-plan.md: <enumerate the concrete decisions this plan must settle — shapes, semantics, seams, test catalogue, including the compile-carrier scan for any chunk that extends domain/state types — exhaustive `match`es on every enum the chunk extends (not only struct literals) and fixtures embedding the extended types' serialized form (insta snapshots, wire/storage round-trip assertions), each carrier with a forced-vs-deferred ruling in the plan (#1934)>. Resolve every open question with a recorded decision; deviations from the origin need a recorded reason.
5. Commit it as: docs(plan): <subject>. Do not implement; do not push.
6. Backlog duty: see every out-of-scope finding reach the tracker autonomously (AGENTS §7 standing authorization) — open/comment on `backlog:` GitHub issues when your session can call `gh`; a harness-dispatched stage puts it in the report block's `out_of_scope` instead (ruling Q5, #2395). "No push" never means "no issues"; report the numbers where filing happened.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 1.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk <N> of <dispatch-plan short name> ("<chunk name>").

1. Read AGENTS.md, <origin docs with section numbers>, the dispatch plan <path> §1/§<n>, and the stage-1 plan (.artifacts/plans/*<topic>*-plan.md) in the worktree ../taskboard-WT-<branch> (branch <branch>). Recreate the worktree on that branch if missing.
2. <Implement | Execute | Research> exactly per the approved plan, TDD where code is involved, every commit standalone (rebase-merge hygiene). When a chunk changes committed goldens, the golden re-baseline rides the SAME commit as the behaviour change it witnesses (a split produces a red intermediate commit under rebase merges; PNG review extracts both images from the single commit's tree and compares against the parent). A plan that names a golden regeneration cites the sanctioned spelling -- `scripts/regen-atlas-goldens.sh <job>` for the atlas tiers, or the journeys tier's documented targeted per-test run in `docs/testing_strategy.org` §7 -- and never spells an atlas regeneration as a hand-inlined `TASKBOARD_REGEN_GOLDENS=1 ...` command (#2271). <Chunk-specific hard rules: SPDX headers, #![forbid(unsafe_code)] boundaries, no sleeps in tests, hermetic-only tests, no text assertions, scratch code never lands, etc.>
3. Run the full gate suite from AGENTS.md §10 and make it green <research chunks: whatever gates apply — the pre-commit hooks run regardless>.
4. <Bookkeeping this chunk owns — backlog ✅ DONE / annotations, ADRs, architecture.org/README amendments — or: do NOT touch the backlog origin entries, chunk <M> lands them.>
5. No push, no PR. Shipping is not a stage task: a harness-dispatched run's orchestrator opens the PR after the stage reports (ruling Q5; #2461); the interactive protocol's stage 3 ships as its last task.
6. Backlog duty: see every out-of-scope finding reach the tracker autonomously (AGENTS §7 standing authorization) — open/comment on `backlog:` GitHub issues when your session can call `gh`; a harness-dispatched stage puts it in the report block's `out_of_scope` instead (ruling Q5, #2395). "No push" never means "no issues"; report the numbers where filing happened.

Report: per-gate results, any deviation from the plan and why.
```

**Prompt 1.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk <N> of <dispatch-plan short name> (branch <branch>).

1. Read AGENTS.md, <origin docs with section numbers>, the dispatch plan <path> §1/§<n> (the <code-quality | evidence & artefact> mandate applies to you), and the stage-1 plan; then review the full branch diff (git diff main...HEAD) in ../taskboard-WT-<branch>.
2. Functional focus: <this chunk's specific traps, named from the origin's facts/risks — the invariants that could silently break, the tests that must not have been weakened, the diff-shape rules. Not generic advice.>
3. <Code-quality | Evidence & artefact> mandate: <spell out the applicable one in full — copy verbatim from §1 of this dispatch plan.>
4. Re-run the full gate suite yourself (AGENTS §10); any failure is a finding.
5. Fix every issue directly on the branch (amend/reword — no duplicate-subject fixups).
6. Ship (interactive/by-hand protocol only — under harness dispatch do NOT push or open a PR: the orchestrator ships after your report verifies, ruling Q5 #2461): push the branch (`--force-with-lease` when needed, never plain `--force`), open the PR to main with gh, and report the URL. Do not watch checks — the dispatcher owns the watch and sends any failing check back as a finding; diagnose, fix, push `--force-with-lease`, repeat until all checks are green.
7. Backlog duty: see every out-of-scope finding reach the tracker autonomously (AGENTS §7 standing authorization) — open/comment on `backlog:` GitHub issues when your session can call `gh`; a harness-dispatched stage puts it in the report block's `out_of_scope` instead (ruling Q5, #2395). "No push" never means "no issues"; report the numbers where filing happened.
8. Teardown: from the project root, git -C /home/viktoria/src/taskboard worktree remove --force ../taskboard-WT-<branch> (everything is pushed; a resuming round starts a fresh <branch>-v2 branch per AGENTS §8 — never recreates on the landed branch). Confirm with git worktree list that the removed path was the intended one.

Report: verdict, findings (functional + mandate), what you fixed, PR URL, green-checks confirmation, worktree-removed confirmation. Never merge; never touch main.
```

## 3. Chunk 2 — <name> (`<branch>`)

<Repeat the per-chunk block for every chunk: heading, Covers,
Deliverable (if research/docs), Acceptance, Prompts N.1/N.2/N.3 —
each prompt adapted to the chunk, never pasted verbatim from
another chunk.>

## <N+1>. Completion bookkeeping

- <Which backlog entries each chunk closes (✅ DONE + one-line note)
  and which it only annotates (entry stays open — the future chunk
  that will close it); where ADRs and docs/architecture.org /
  README amendments land.>
- **Deliberately not dispatched here**: <the deferred items with the
  backlog entries / future rounds that own them, so nobody
  re-derives the boundary.>
- <What opens next once the last chunk merges — the follow-up plan
  or dispatch round this work feeds.>
