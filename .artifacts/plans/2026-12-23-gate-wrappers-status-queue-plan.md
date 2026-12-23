# [Plan] Gate wrappers' `--status` grows the waiting-queue report (issue #2257)

- **Date**: 2026-12-23
- **Kind**: implementation plan — single chunk, three-stage dispatch
  (planning → implementation → review), for an additive, report-only
  waiting-queue section in both gate wrappers' `--status` output.
  No code in this commit.
- **Origin**: `backlog:` issue
  [#2257](https://github.com/D4id4los/taskboard/issues/2257) (labels at
  filing: `p3`, `dx`, `backlog`, `effort:low`, `scope:new`). The chunk is
  the pre-recorded reversal point of decision **D9** of
  `.artifacts/plans/2026-12-22-run-quality-gates-arrival-order-plan.md`
  (PR #2266, issue #2230): "a reversal means a follow-up `backlog:` issue
  and a new machine contract" — the issue is that follow-up; this plan
  defines the new machine contract.
- **Status**: READY for stage 2 **only after PR #2266 lands** (the
  dispatcher confirms; the precondition check is in the stage-2 prompt).
  The plan is written against PR #2266's head `dc4ba2e16c61c8158add55f177341f3a0dca4ae2`
  (branch `fix/run-quality-gates-arrival-order-2026-12-22`); today's
  `origin/main` (`2d9cc285b`) has no suite-wrapper ticket layer yet.
  Not dispatched here: anything beyond `--status` reporting (see
  §8 non-goals).

## 1. Facts (all measured 2026-12-23, this box)

Base commit citations: **[PR]** = `dc4ba2e16` (PR #2266 head),
**[main]** = `2d9cc285b` (today's `origin/main`, this lane's checkout).
The two trees' `scripts/memory-gate.sh` differ by exactly two comment
lines (PR adds a cross-reference at its :266-267); every fact below that
cites the memory gate holds on both trees.

### 1a. What `--status` prints today

Both wrappers' `--status` bodies are byte-identical between [main] and
[PR] (verified by diff of the blocks): the PR adds only the
arrival-order machinery; `--status` is untouched.

`scripts/run-quality-gates.sh --status` [PR :123-155; main :108-140]:

1. `run-quality-gates: lock is FREE: <lock_file>` (:125) or
   `run-quality-gates: lock is HELD: <lock_file>` (:127) — the documented
   machine contract (the in-file comment at :131-133 says so).
2. When HELD: `  holder info (best effort — the lock itself lives in the
   kernel):` plus the lock file's record indented (`pid=… branch=…
   worktree=… started=…`, :128-129; the record is written at :453-454).
3. When HELD: at most one #1110 liveness line — `likely-hung` or `gone`
   (:140-145).
4. Always: `run-quality-gates: MemAvailable <N> MiB (floor: <floor> MiB)`
   (:149-153), then `exit 0` (:154). "A status query never refuses"
   (:147-148 comment).

`scripts/memory-gate.sh --status` [main :204-239 = PR :204-239]: same
shape with the `memory-gate:` prefix and `memory-gate.lock` (:209-237);
`exit 0` at :238.

**Neither `--status` touches the ticket dir in any way** — the status
branch returns and exits before any ticket code exists textually or at
runtime. Pinned by [PR] `tests/scripts/run-quality-gates-arrival-order-test.sh`
row 10 `status_never_mints` (:569-585: exit 0, `lock is FREE` line, and
the ticket dir must NOT exist afterwards) and by
`tests/scripts/memory-gate-test.sh` row 11 `status_contract_unchanged`
(:563-573).

Live demonstration (run read-only from this lane worktree, 04:51–04:53
local): `run-quality-gates.sh --status` printed `lock is FREE` +
MemAvailable; `memory-gate.sh --status` printed `lock is HELD` (holder
pid 625970, branch `test/sleep-pollers-q2-state-suite-2026-12-22`) +
MemAvailable — while
`/home/viktoria/nextcloud/viktoria/programming/taskboard/.git/memory-gate-tickets/`
held **two tickets whose pids are alive right now** (`t0000000003`,
pid 678634, minted 04:50:27; `t0000000004`, pid 695605, minted 04:52:12).
Two real waiters were queued and invisible to `--status`. This is the
issue's gap, live.

### 1b. What the ticket dir holds ([PR] :228-322; [main] memory-gate :262-354)

- Location: `<git-common-dir>/quality-gates-tickets/` [PR :237] /
  `<git-common-dir>/memory-gate-tickets/` [main :269] — the lock file's
  own filesystem, never /tmp (:229-233 comment).
- One file per waiting process, minted ONLY on the waiting paths
  (full-suite and arbitrary-command forms; never `--status`, never the
  pre-flight refusal — header comment [PR :69-82]; mint call sites
  [PR :390-397], [main :391-398]).
- Name: `t%010d` (max 9999999999) [PR :274]; zero-padded, so **lexical
  glob order IS arrival order**.
- Contents [PR :278-279]: `pid=<pid> startticks=<stat field 22>
  boot=<boot_id> minted=<date -Is>` — a waiter is named by pid and start
  time; NOT by branch, worktree, or command (only the holder record
  carries those).
- Classification `ticket_is_live` [PR :293-305] = [main :325-337]:
  rc 0 live (pid alive with matching startticks on the current boot),
  rc 1 stale (malformed, foreign boot, dead pid, recycled pid), rc 2
  unknown (boot_id unreadable — order-conservative, never GC).
- GC: `first_live_ticket` [PR :307-322] = [main :339-354] deletes stale
  tickets — but only when a LIVE WAITER runs its scan. The #1654 law
  "no stale locks" holds for the flock itself (kernel releases on
  death; header comment [PR :14-16]) but does **not** extend to
  tickets: a waiter killed between mint and its EXIT trap
  ([PR :398-400], [main :399-401]) leaves a stale ticket on disk until
  some later gate run's scan collects it, and after a reboot every
  leftover ticket is stale (foreign boot). The status view therefore
  must make staleness VISIBLE rather than assume it away (see §3, D2).

### 1c. Consumers of `--status` output (complete survey, [PR] tree)

Programmatic (tests only; both text-assert ONLY the documented
`lock is FREE/HELD` contract lines, which these fixtures' charter
explicitly allows):

1. `tests/scripts/memory-gate-test.sh` row 11 `status_contract_unchanged`
   (:563-573): exit 0 + greps `lock is FREE`.
2. `tests/scripts/run-quality-gates-arrival-order-test.sh` row 10
   `status_never_mints` (:569-585): exit 0 + greps `lock is FREE` +
   ticket dir not created.

Prose (all remain true when lines are APPENDED; two get amended — §6):

3. `docs/agent_dispatch.org` ~:87 (memory-gate bullet): "=--status=
   reports the lock state and the current reading."
4. `AGENTS.md` §10, :508: "`--status` shows who holds the lock".
5. `.artifacts/templates/reviews/_common-rules.md` :148-149:
   "`--status` … show who holds each lock. Never signal a holder." —
   stays true unchanged.
6. `.artifacts/templates/dispatch-plan.md` :129, :137 (pressure rule via
   `memory-gate.sh --status` MemAvailable) — stays true unchanged.
7. `.github/workflows/ci.yml` :272 — comment only.

No script, hook, or workflow parses `--status` output (grepped
`scripts/`, `.githooks/`, `contrib/`, `docker/`; the four scripts that
mention the wrappers — `commit-clippy-mode.sh`, `target-dir-for-branch.sh`,
`ui-preview.sh`, `worktree-doctor.sh` — do so in comments only). The
remaining consumers are humans and agent briefs reading the report.

### 1d. Implementation constraint this plan must surface

In both wrappers the `--status` branch executes BEFORE the ticket
helpers are defined (bash function definitions run in textual order):
[PR] `--status` at :123-155, ticket block at :228-322; [main]
memory-gate `--status` at :204-239, ticket block at :262-354. A queue
view that calls `ticket_is_live`/`ticket_field`/`proc_startticks`/
`current_boot_id` from inside the current status branch would fail with
"command not found". Decision D5 (§3) relocates the `--status` branch.

## 2. Classification: additive reporting vs tool policy

**Additive reporting.** The chunk appends lines to a report; the
`lock is FREE/HELD` first lines — the documented machine contract — stay
byte-identical, as do the gate's enforced behaviors (flock exclusion,
ticket competition, floor, timeouts, exit codes, mint/GC semantics).
CI rejects nothing new (both fixture files are already registered in the
check job, #1675/#2230; rows are added inside them). No hook output
changes. Honest answer per the brief: **both wrappers' options are
additive; there is no enforcement-changing variant on the table.**

Two named caveats, stated because the rules require naming them:

- The chunk **reverses a recorded decision** (D9 of the #2230 plan) —
  but via D9's own pre-recorded reversal point ("a follow-up `backlog:`
  issue and a new machine contract"), which is exactly issue #2257 plus
  §3/D1 here. It is not a silent reversal.
- It is internal-only developer tooling (dx): **nothing a user of the
  app can see.** Under the operator's standing authorisation
  (2026-12-23, AGENT-RULES.md) the dispatcher may take the recommended
  ruling option and record it on the issue.

## 3. Design decisions (recorded)

- **D1 — Both wrappers grow the queue section together (parity).** The
  issue's own words: "Both wrappers' `--status` should grow it together
  (parity), or neither." The memory gate HAS a real queue since #2210
  landed (`memory-gate-tickets/` on main), so the ask applies to both
  wrappers, contrary to the dispatch brief's hypothesis that the memory
  gate "holds a plain exclusive lock" with no queue. The brief's
  hypothesis is FALSE on today's main and was re-measured, not trusted.
- **D2 — Staleness semantics: reuse the gate's own classifier,
  read-only.** `--status` classifies every `t*` file with the existing
  `ticket_is_live` and reports: live and unknown tickets as queue
  entries in arrival order; stale tickets as a COUNT only (they are
  garbage pending collection, not waiters); unknown carries an explicit
  `class=unknown` marker (order-conservative, same semantics the gate's
  own scan uses). This answers D9's objection (b): the stale/GC-pending
  surface problem is solved by classification + count, not by silently
  listing dead tickets as waiters. The queue view NEVER deletes (no GC
  from a report path — GC stays the live waiters' scan job), NEVER
  creates the dir, NEVER mints. The #1654 "no stale locks" law is
  hereby documented as NOT covering tickets (§1b); the status view
  makes leftovers visible instead.
- **D3 — The new machine contract (exact lines, appended after the
  MemAvailable line, before `exit 0`; pure append — every existing line
  keeps its position):**

  Summary line, ALWAYS exactly one (the single grep anchor):

      <prefix>: queue: <n> waiting, <m> stale (arrival order; report-only)

  with `<prefix>` = `run-quality-gates` or `memory-gate`, `<n>` = live +
  unknown count at scan time, `<m>` = stale count. `0 waiting, 0 stale`
  is the empty case (including ticket dir absent or unreadable —
  report-only best effort, same nature as the holder info).

  Entry lines, only when `<n>` ≥ 1, one per live/unknown ticket in
  numeric (= lexical, zero-padded) ticket order:

        <k>. <ticket-name> pid=<pid> minted=<minted>[ class=unknown]

  (two-space indent; `<k>` = 1-based position; `class=unknown` suffix
  only for rc 2 classifications). A vanished-mid-scan file is skipped
  (`[[ -e ]]` guards; `2>/dev/null`) — best-effort, race-tolerant,
  never fatal; a status query never refuses (parity with the existing
  contract comment [PR :147-148]).

  Deliberate field choice: `minted` is echoed verbatim from the ticket;
  NO derived wall-clock age (`age=`) — the ticket fields are the
  contract, derived time math is presentation, and an unparseable
  timestamp would need its own failure surface for zero report value
  ("since when" is answered by `minted=` itself). Plural-only
  `stale tickets` in the summary keeps one constant grep-able
  substring.
- **D4 — Where the queue section sits: appended at the END** (after
  MemAvailable). Rationale: pure-append keeps every existing line's
  position, so any consumer diffing outputs sees only additions; the
  FREE/HELD anchor stays first either way.
- **D5 — Relocate the `--status` branch below the ticket helper block
  in each wrapper** (the smaller of the two possible moves; the branch
  is ~35 lines, the ticket block ~95). The branch is self-contained
  (`if … exit`) and still runs before preflight/minting, so behavior is
  unchanged; this is a pure textual relocation plus the appended queue
  lines. Rationale recorded because a reviewer will ask why `--status`
  moved: bash definition order (§1d).
- **D6 — Duplication with cross-reference, house style.** The queue
  helper is duplicated into both wrappers with the same
  "duplicated with this cross-reference: shell, no shared config"
  comments the ticket protocol uses ([PR :232-233], [main :264-267]).
  No sourcing, no shared file, symmetric 4a/4d-style comments.
- **D7 — Test rows: one new row per fixture + one grep added to the
  existing status row.** One behaviour, one test, at the lowest layer
  (§4).
- **D8 — Commit shape: ONE implementation commit**
  `feat(scripts): the gate wrappers' --status reports the waiting queue (#2257)`
  carrying wrappers + fixtures + the two doc lines, RED/GREEN evidence
  in the body (rebase-merge hygiene: standalone).

## 4. Test plan (TDD)

Fixtures (the wrappers' own test layer, both already registered in CI's
check job — no ci.yml change):

- `tests/scripts/memory-gate-test.sh` — 11 rows today; helpers
  `tickets_of` (:108), `startticks_of` (:111), `plant_ticket` (:121-123),
  `current_boot`.
- `tests/scripts/run-quality-gates-arrival-order-test.sh` — 11 rows on
  [PR]; helpers `tickets_of` (:131), `run_gate_sync` (:204),
  `new_fixture_repo` (:97), same planting idioms.

**RED (fails on the pre-change wrappers):**

1. Extend the existing status rows with the empty-case contract grep —
   `grep -q 'queue: 0 waiting, 0 stale'` on `--status` output in a
   fixture repo with NO ticket dir (memory fixture row 11
   `status_contract_unchanged`; arrival fixture row 10
   `status_never_mints`, which already asserts the dir is not created —
   that assertion is retained unchanged). Same behaviour (the `--status`
   output contract), so it extends the existing row rather than adding
   a duplicate.
2. New row 12 `status_reports_queue *` in EACH fixture: create the
   fixture's ticket dir (the TEST creates it — `--status` must not);
   plant (a) two honestly-live tickets via
   `plant_ticket "$tickets" t0000000007 $$ "$(startticks_of $$)" "$(current_boot)"`
   and `t0000000009` likewise — the test shell's own pid is provably
   alive for the whole run, no sleeps, no wall-clock assertions
   (`minted` is echoed verbatim, never compared); (b) one dead-pid
   ticket `t0000000008` via the row-2/3 idiom
   (`plant_ticket "$tickets" t0000000008 999999999 1 "$(current_boot)"`).
   Run `--status` (via `run_gate_sync` / the memory fixture's sync
   helper) and assert, all typed/structural:
   - exit 0; the `lock is FREE` contract line still present;
   - summary line matches `queue: 2 waiting, 1 stale`;
   - entry lines for `t0000000007` then `t0000000009`, each carrying
     the test shell's pid, in that (arrival) order;
   - `t0000000008` appears in NO entry line;
   - all three planted files still exist after `--status`
     (the no-GC discriminator — a status implementation that GCs
     re-reddens here);
   - the summary line's `queue: ` anchor is greppable (the fixture
     charter's allowed text assertions: documented machine lines only).

**GREEN:** same rows pass against the changed wrappers in the worktree.

**Bite-proof:** reverting the chunk commit re-reddens row 12 in both
fixtures and the extended greps in rows 10/11; nothing else moves (the
pre-existing rows are untouched except the one added grep each).

**Proof sequence (stage 2 and stage 3, in the worktree):**

```sh
bash -n scripts/run-quality-gates.sh scripts/memory-gate.sh
bash tests/scripts/memory-gate-test.sh
bash tests/scripts/run-quality-gates-arrival-order-test.sh
uvx --from 'shellcheck-py==0.11.0.1' shellcheck -x scripts/*.sh tests/scripts/*.sh .githooks/*
```

plus the standard stage gate: pre-commit hooks (automatic, never
`--no-verify`) and the flock-wrapped suite
`scripts/run-quality-gates.sh cargo nextest run --workspace` (per the
long-command discipline; the Rust surface is untouched but the law is
the law). Quote the RED and GREEN runs in the commit body. RED
mechanics: the fixtures select the wrapper under test via
`GATES_UNDER_TEST` / `MEMORY_GATE_UNDER_TEST` — for the RED run, extract
the base-commit wrapper AND `scripts/gate-lock-liveness.sh` (the wrapper
sources the helper from its own dirname) to a temp dir from the
pre-change commit and point the env var there; after rebase the base is
the post-#2266 `origin/main` commit.

## 5. Allowed diff (entirety)

1. `scripts/run-quality-gates.sh` — relocated `--status` branch + queue
   helper + contract-line docs (header usage comments :24, :89).
2. `scripts/memory-gate.sh` — same, symmetric (usage comments :79, :105).
3. `tests/scripts/memory-gate-test.sh` — row 11 grep + new row 12.
4. `tests/scripts/run-quality-gates-arrival-order-test.sh` — row 10
   grep + new row 12.
5. `docs/agent_dispatch.org` — the `--status` sentence in the
   memory-gate bullet (~:87) extended: reports the lock state, the
   current reading, and the waiting queue (arrival order, report-only —
   never mints, GCs, or creates the dir).
6. `AGENTS.md` §10 (:508) — "`--status` shows who holds the lock" →
   "…who holds the lock and the waiting queue (report-only)".
7. This plan file (already committed separately).

Nothing else: no ci.yml (fixtures already registered), no
`_common-rules.md` (still true), no wrapper lock/wait semantics, no new
env dials.

## 6. Stage prompts

**Shared execution model (binding for both stages, restated per
docs/agent_dispatch.org §2):** a subagent is killed after ~600s without
observable activity — any command expected to exceed ~5 minutes runs
backgrounded with short interleaved polls and useful work between
polls, and all landed work is committed BEFORE any wait. The coverage
trio never runs inside a subagent; the stage gate is the pre-commit
hooks (automatic) plus `scripts/run-quality-gates.sh cargo nextest run
--workspace` (flock-safe, ~4–6 min). Flock deferral: when the gate lock
is contended and no other useful work remains, commit all landed work,
report "gate deferred: lock held by <holder>", and end the stage; the
dispatcher runs the gate. `memory-gate.sh --status` /
`run-quality-gates.sh --status` show who holds each lock; never signal
a holder. ShellCheck for any script change runs exactly CI's version:
`uvx --from 'shellcheck-py==0.11.0.1' shellcheck -x scripts/*.sh
tests/scripts/*.sh .githooks/*` (no severity filter on CI; quote
`version: 0.11.0`). Never `cargo mutants`. Out-of-scope findings become
`backlog:` issues (or comments on existing ones) immediately, without
asking — "no push" never means "no issues". Stop only background
commands you started, by task id or PID.

### Prompt 2.1 (implementation) — paste-ready

```text
You are the stage-2 IMPLEMENTATION agent for the single chunk of the
gate-wrappers --status queue report (issue #2257), branch
dx/gate-wrappers-status-queue-2026-12-23, worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-gate-wrappers-status-queue-2026-12-23.
Recreate the worktree on that branch if missing (git worktree add -b
dx/gate-wrappers-status-queue-2026-12-23
../taskboard-WT-dx-gate-wrappers-status-queue-2026-12-23 origin/main;
if that branch's PR already landed, use <branch>-v2 instead — never
git worktree add <path> main).

PRECONDITION (the dispatcher confirms too, you re-verify): PR #2266
(dc4ba2e16c61c8158add55f177341f3a0dca4ae2,
fix/run-quality-gates-arrival-order-2026-12-22) has LANDED —
git fetch origin --prune && git merge-base --is-ancestor
dc4ba2e16c61c8158add55f177341f3a0dca4ae2 origin/main must succeed.
If it does not hold, STOP and report; do not plan around it.

1. Read AGENTS.md (§5, §7, §8, §10), docs/agent_dispatch.org §2, your
   stage digest .artifacts/templates/stage-digests/implementer.md, and
   the stage-1 plan
   .artifacts/plans/2026-12-23-gate-wrappers-status-queue-plan.md — its
   §3 decisions D1-D8, §4 test catalogue and §5 allowed diff are
   binding; deviations need a recorded reason.
2. Rebase the branch onto the fetched origin/main (it now contains the
   plan commit and PR #2266). Never touch
   taskboard-WT-fix-run-quality-gates-arrival-order-2026-12-22 or any
   other taskboard-WT-* directory; never the main checkout.
3. TDD, exactly per plan §4: first the RED — extend row 11
   (status_contract_unchanged) of tests/scripts/memory-gate-test.sh and
   row 10 (status_never_mints) of
   tests/scripts/run-quality-gates-arrival-order-test.sh with the
   'queue: 0 waiting, 0 stale' grep, add row 12 status_reports_queue to
   both fixtures, and run them with GATES_UNDER_TEST /
   MEMORY_GATE_UNDER_TEST pointed at the base-commit wrappers (extract
   the wrapper AND scripts/gate-lock-liveness.sh from the pre-change
   commit to a temp dir; the wrapper sources the helper from its own
   dirname). Quote the RED failures. Then GREEN: implement decisions
   D1-D6 — queue helper duplicated in both wrappers (D6 cross-reference
   comments), --status branch relocated below the ticket helper block
   (D5), contract lines exactly as D3 spells them, appended after the
   MemAvailable line (D4), read-only: never mkdir, never GC, never
   mint (D2). The pre-existing assertions in rows 10/11 stay unchanged.
4. Proof sequence per plan §4 (bash -n, both fixtures, the ONE pinned
   ShellCheck spelling quoted there — quote shellcheck --version) and
   the stage gate: pre-commit hooks + scripts/run-quality-gates.sh
   cargo nextest run --workspace (background + polls; commands that
   compile nothing run via scripts/memory-gate.sh --preflight;
   everything that compiles keeps the default gated mode). Long
   commands backgrounded, useful work between polls, all landed work
   committed before any wait; if the gate lock is contended with no
   useful work left, report "gate deferred: lock held by <holder>" and
   end the stage.
5. ONE commit (rebase-merge hygiene: standalone):
   feat(scripts): the gate wrappers' --status reports the waiting queue (#2257)
   — body records the RED and GREEN runs verbatim (fixture names, row
   outcomes), and names the bite-proof (reverting the commit re-reddens
   row 12 in both fixtures and the extended greps in rows 10/11).
   Never --no-verify. No push, no PR.
6. Backlog issues: open/comment on backlog: GitHub issues autonomously
   for any out-of-scope finding (AGENTS §7 standing authorization) —
   list the numbers in your report.

Report: per-proof results (RED + GREEN quoted), any deviation from the
plan and why, issue numbers.
```

### Prompt 3.1 (review) — paste-ready

```text
You are the stage-3 REVIEW agent for the gate-wrappers --status queue
report chunk (issue #2257), branch
dx/gate-wrappers-status-queue-2026-12-23, worktree
/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-gate-wrappers-status-queue-2026-12-23.

1. Read AGENTS.md (§5, §7, §8, §10), docs/agent_dispatch.org §2, your
   stage digest .artifacts/templates/stage-digests/reviewer.md, and the
   stage-1 plan
   .artifacts/plans/2026-12-23-gate-wrappers-status-queue-plan.md (the
   code-quality mandate below applies to you). Begin by rebasing onto
   origin/main: git fetch origin --prune; rebase the branch onto
   origin/main, dropping any already-merged duplicate commits (the
   AGENTS §8 rebase dance), push --force-with-lease only if the rebase
   rewrote history. Review the full branch diff versus the POST-rebase
   base.
2. Functional focus — this chunk's specific traps: (a) the machine
   contract is additive ONLY — diff the pre-change and post-change
   --status outputs on a FREE fixture and on a HELD fixture and confirm
   every pre-existing line is byte-identical and in position (the
   'lock is FREE/HELD' first lines are the documented contract,
   run-quality-gates.sh and memory-gate.sh --status); (b) the queue
   path is strictly read-only — grep the changed wrappers for any
   mkdir/rm/redirect touching the ticket dir from the status branch
   (there must be none; GC stays in first_live_ticket, mint in the
   waiting paths, and row 10's dir-absence assertion must still pass);
   (c) staleness classification is the gate's own ticket_is_live — no
   new liveness heuristic, unknown marked class=unknown and listed,
   stale counted only (plan D2); (d) the --status relocation (plan D5)
   moved the branch below the ticket helpers — confirm it still exits
   before preflight_mem_floor/minting and that nothing else moved with
   it; (e) the tests: no wall-clock assertions, no sleeps, the
   honestly-live tickets carry the test shell's own pid via
   startticks_of, planted files survive --status (the no-GC
   discriminator), and the pre-existing assertions in rows 10/11 were
   not weakened (plan §4). 
3. Code-quality mandate: beyond functional review, evaluate (a) code
   quality: naming, comment discipline (comments state constraints, not
   narration), the duplication-with-cross-reference symmetry between
   the two wrappers (plan D6), no dead code or speculative generality,
   test quality per AGENTS §5; (b) the Single Responsibility Principle:
   the ticket layer orders waiters, the flock excludes, the queue view
   REPORTS — none bleeds into another; (c) a single level of
   abstraction per function body: the queue helper scans/classifies,
   the --status branch orchestrates report lines — never mixes.
   Findings are fixed on the branch (amend into the chunk's commit —
   no duplicate-subject fixups), then the proofs re-run.
4. Re-run the proofs yourself: bash -n on both wrappers, both fixtures,
   the ONE pinned ShellCheck spelling (uvx --from
   'shellcheck-py==0.11.0.1' shellcheck -x scripts/*.sh
   tests/scripts/*.sh .githooks/*; quote the version), pre-commit
   hooks, and scripts/run-quality-gates.sh cargo nextest run
   --workspace (background + polls; commit landed work first; if the
   gate lock is contended with no useful work left, report "gate
   deferred: lock held by <holder>" — the dispatcher runs the gate).
5. Ship — your scope ENDS at PR-open: push the branch and open the PR
   to main with gh. Body: summary + the measured before/after --status
   shapes + exactly 'Closes #2257'; name #2230, #2210, #1820 as
   related, untouched by this PR — no other close/covers/fixes keyword
   before any number. Do NOT watch CI, do NOT verify merge state, do
   NOT remove the worktree — the dispatcher owns checks-watch,
   CLEAN verification, teardown and at-merge closures.
6. Backlog issues: open/comment on backlog: GitHub issues autonomously
   for any out-of-scope finding (AGENTS §7 standing authorization) —
   list the numbers in your report.

Report: verdict, findings (functional + mandate), what you fixed, PR
URL. Never merge; never touch main.
```

## 7. Needs a ruling

Classification (from §2): **additive, report-only reporting** — nothing
the gate enforces changes, nothing CI or the hooks reject changes; and
it **reverses a recorded decision** (D9 of the #2230 plan) through
D9's own pre-recorded reversal point (issue #2257 + this plan's new
machine contract), so it is named as a decision reversal rather than
decided silently. Does a user see it: **no** — internal developer
wrapper scripts only (dx); the UX journey law does not apply.

Options:

1. **RECOMMENDED — both wrappers gain the queue section exactly as
   §3/D1–D6 specify** (parity, additive contract, read-only view,
   stale counted not listed). The dispatcher may take this under the
   operator's standing authorisation for internal-only chunks and
   record it on issue #2257.
2. Keep D9: close #2257 as wontfix/deferred; the queue remains visible
   only by listing the ticket dir by hand. Rejected because the gap is
   live (two real waiters invisible during this planning session,
   §1a) and the fix is small, additive, and testable.
3. Queue section in one wrapper only (suite wrapper first). Rejected:
   the issue's parity argument — divergent status formats across the
   documented gate pair would confuse every consumer of both (the same
   reason D9 gave for refusing a single-wrapper view).

## 8. Deliberately not in this chunk (non-goals)

- No /proc enrichment of queue entries (worktree or command per
  waiter): the ticket fields (pid, startticks, boot, minted) are the
  contract; foreign-process /proc reads are a best-effort hazard for
  zero enforced value. Recorded on #2257 as a possible follow-up, not
  filed separately (same idea's scope boundary).
- No GC-from-status, no mkdir-from-status, no mint changes, no new
  tickets anywhere, no lock/wait/timeout/exit-code changes.
- No mutants-gate changes (it has no ticket queue and is out of the
  issue's scope).
- No ci.yml changes (both fixture files are already registered; #1675,
  #2230).
- The two-lock overlap question stays #1820 (needs-design), untouched.

## 9. Merge class

Scripts + tests + docs only; no Rust bytes, no goldens, no UX surface.
On green **once ruled** (option 1 may be taken by the dispatcher under
the standing authorisation; options are recorded on the issue) — PR to
main, rebase-merge, the user merges on GitHub. Estimated diff: ~+60/−35
lines per wrapper (mostly the relocation), ~+45 lines per fixture,
2 doc-line edits.
