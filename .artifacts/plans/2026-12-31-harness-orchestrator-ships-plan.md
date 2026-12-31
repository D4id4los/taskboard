# [Plan] Chunk 12 — The orchestrator ships, and a run can always record its failure

**Ruling assumed: A (#2461). If the operator rules B, §8 is the delta.**

- **Date**: 2026-12-31
- **Issue**: #2461 (the orchestrator must open the PR; `needs-design`) and
  #2460 (a failure in seven non-terminal states cannot be recorded — the
  trial crash). This chunk closes both.
- **Branch**: `dx/harness-orchestrator-ships` (worktree
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-orchestrator-ships`,
  base `origin/main` = `377ebf709`).
- **Kind**: implementation chunk (Python harness code + law-text edits; no
  Rust-relevant path; no UX surface delta — developer tooling,
  `NO_UX_DELTA_LINE` applies).
- **Normative origins**: the design plan
  `.artifacts/plans/2026-12-29-pipeline-harness-design-plan.md` §3 (P1,
  P3–P5, P9), §10 (`pr open`), §12 (`COMPRESSED_NOTE`), §13 (the walk,
  verification, the loop), §14 (enforcement/Q5), §16 (safety), §17 (Q5,
  A1), §20; issue #2461 (option A's change list); issue #2460 (the fix
  list); the cutover plan
  `dx/harness-cutover:.artifacts/plans/2026-12-31-harness-cutover-plan.md`
  §D8 (the law edits this chunk must not collide with) and §D9 (the trial
  this chunk's resume tail completes); `docs/agent_dispatch.org` §2, §5,
  §7; AGENTS.md §7, §8, §10.
- **Status**: READY — planning stage's deliverable; stage 2 implements
  exactly §4–§6; stage 3 reviews against §7.

## 1. Measured facts (read on this tree; do not re-derive)

1. **Both walks rely on the stage agent to ship.** Normal walk: the
   dispatch-plan template's prompt-1.3 step 6 says "Ship: push the
   branch, open the PR to main with gh" and the shared execution model
   item 2 says stage 3 "pushes, opens the PR and reports"
   (`.artifacts/templates/dispatch-plan.md` lines 104–108, 210–211,
   315); the reviewer digest repeats it
   (`.artifacts/templates/stage-digests/reviewer.md` lines 10–13).
   Compressed walk: `COMPRESSED_NOTE`
   (`harness/src/harness/prompts/assemble.py:34-39`) tells the stage-2
   agent "… then the full gates, then the PR", and
   `_run_compressed_stage`'s docstring says the stage-2 agent ships and
   the walk lands at `PR_OPEN`
   (`harness/src/harness/dispatch/orchestrator.py:499-507`).
2. **The orchestrator never ships.** No push, no `pr open` call in the
   run path (`orchestrator.py` read in full: `_run_stage` 451–496,
   `_run_compressed_stage` 499–560, `_drive` 966–1089 — the only PR
   interaction after a stage is reading facts: `_record_pr_facts`
   1092–1107).
3. **The shipping verb exists**: `pr_open`
   (`harness/src/harness/pr/open.py:129-166`) — branch read →
   existing-PR detection (`gh pr list --head`, `ExistingPr`, no push, no
   create) → `git push -u origin <branch>` (intent+outcome logged
   through the client's store, `_push_argv` at 117–118) →
   `gh pr create --repo D4id4los/taskboard --base main --head <branch>
   --title <t> --body-file <f>` (`pr_create_argv`, body never argv) →
   read-back via the same head listing. `main` is refused outright. The
   body template `harness/src/harness/templates/pr/body.md` carries
   Summary / `{closes_lines}` / Stage evidence / UX surface through
   `render_pr_body` (`open.py:37-51`).
4. **Stage-3 verification reads PR facts** (`_verify_stage3`,
   `harness/src/harness/dispatch/verify.py:199-239`): remote-tracking
   ref ≠ HEAD → `BRANCH_NOT_PUSHED`; missing client/branch or a
   Transport → `PR_MISSING`; empty body → `PR_BODY_EMPTY`; plus the
   report finding. It does NOT check the tree or gates.
5. **The trial crash** (run `9788e1224a8e4be6b8ef3f40bfd3b53f`,
   verified live on the dispatcher's ledger and lane): the stage-2
   agent exited 0 with two commits (`77d2aeeea`, `fede6ca03`, both on
   top of `377ebf709` in lane
   `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-docs-harness-usage-report`,
   branch `docs/harness-usage-report`, never pushed), stage 2 verified
   (exit recorded, evidence spilled), then the stage-3 facts
   verification failed (`BRANCH_NOT_PUSHED`, `PR_MISSING`),
   `_fail` → `apply_transition(FAIL)` from `STAGE2_VERIFIED` → no such
   row → `TransitionDenied` escaped `_run_compressed_stage` → `_drive`
   → the process died printing one word. Ledger row now:
   `state=stage2_verified, error_reason=NULL, pr=NULL, compressed=1`,
   plan_path pointing INTO the cutover lane's worktree.
6. **The transition table has no FAIL edge from `PREPARED`,
   `STAGE1_VERIFIED`, `STAGE2_VERIFIED`, `PR_OPEN`, `WATCHING`,
   `READY_FOR_MERGE` or `MERGED`**
   (`harness/src/harness/dispatch/ledger.py:242-441`; FAIL rows exist
   only from `ADMITTED`, the four running states, `FIXUP_RUNNING`,
   `MERGING`, `FINISHING`). `next_state_of` returns `None` for an
   unlisted pair and `apply_transition` raises `TransitionDenied`
   (`ledger.py:485-491`, `927-960`). The abort wildcard row
   (`state=None`, `ledger.py:433-440`) is the table's one
   state-unpinned row and denies terminal states via `_matches`
   (`ledger.py:473-482`).
7. **The run path has no catch-all**: a `HarnessError` raised inside
   `_drive`'s arms (except the ADMITTED arm, `orchestrator.py:980-985`)
   propagates out of `run_dispatch`/`resume_run` (`orchestrator.py:1120-1150`,
   `1255-1315`) and kills the process with the ledger in a
   non-terminal state.
8. **The fixup loop ships through the agent too**: the fixup prompt's
   scope line says "`git push --force-with-lease`"
   (`harness/src/harness/templates/prompts/fixup.md`), and
   `_fixup_round` (`orchestrator.py:713-760`) pushes nothing itself —
   under the cutover's deny list the fixer cannot push either (same
   defect class; §3 D7).
9. **The fixture world models agent shipping today**: the default
   playbooks' reviewer `on_exit` calls `push_branch()`
   (`harness/tests/fixtures/dispatch_world.py:171-198`), and the
   compressed implementer's `on_exit` pushes in
   `test_compressed_runs_stage2_only_and_merges`
   (`harness/tests/test_dispatch_orchestrator.py:202-238`). `git`
   children are REAL against the fixture repo pair; `gh` children are
   always scripted and an unscripted `gh` child raises
   (`harness/tests/fixtures/intercept.py:109-117`).
10. **The compressed row exists**: `STAGE2_VERIFIED --STAGE_VERIFIED
    (stage=3)--> PR_OPEN` ("the shipped implementer's PR facts verify
    without a stage-3 spawn", `ledger.py:311-318`) — the row this
    chunk re-cites when the orchestrator becomes the shipper.
    `DispatchEventKind.PR_OPENED` exists as a record-only kind
    (`ledger.py:182-186`).
11. **Digest caps**: `DIGEST_CAP_BYTES=3584`
    (`scripts/stage-digest-check.sh:25`); current sizes: planner 3484,
    implementer 3048, reviewer 2578 bytes.
12. **Parser shape**: `ParsedChunk` carries number, branch,
    issue_number, covers_lines, acceptance_lines, docs_only — NO title
    (`harness/src/harness/prompts/dispatch_plan.py:106-118`); the
    heading regex captures the full tail
    (`_CHUNK_HEADING`, `dispatch_plan.py:28`).

## 2. What the chunk delivers (one paragraph)

Under ruling A the orchestrator gains a `_ship` step in both walks:
after a stage's LOCAL facts verify, it composes the PR title and body
(`render_pr_body`), pushes the branch through `pr open` (plain
`-u` push; `--force-with-lease` only when the remote branch exists and
history was rewritten), verifies the PR facts fresh (typed findings),
and enters `PR_OPEN`. Stage prompts for harness-dispatched runs lose
their "Ship" step (the template, the discipline template, `COMPRESSED_NOTE`,
the fixup template, and the implementer/reviewer digests — each edit
phrased for BOTH worlds, citing Q5 and, where the unattended merge is
the reason, A1). #2460 closes with one wildcard FAIL row (failing is
never denied from a non-terminal state), a crash guard that records
`failed` with `error_reason = "crash:<Type>"` before re-raising, and an
exhaustive table test. The fixup round's push moves to the orchestrator
(the fixer cannot push under the deny list). The trial run
`9788e1224a8e4be6b8ef3f40bfd3b53f` resumes into the new walk without
re-running any agent.

## 3. Decisions (each with its recorded reason)

### D1 — Ruling A assumed; the deny list stays as designed

Stage agents keep losing `gh`, a bare `cargo` and `git push`
(design §14; cutover D1–D5). Nothing in this chunk widens agent
permissions; it removes the need for the agent to have them. Q5's
answer ("explicitly forbid gh commands if possible") plus A1 (the
harness merges once the pipeline ran through all stages and CI is
green) make the orchestrator the only actor that can ship: a denied
agent cannot reach `PR_OPEN`, and A1's unattended merge starts from
`PR_OPEN`. The alternative (B) is recorded in §8 as the delta, not
planned.

### D2 — The shipping step's contract (`_ship`)

**Where**: a new `_ship(seams, run, parsed, chunk) -> DispatchOutcome |
None` in `orchestrator.py`, driven by `_drive` as its own arm (§3 D4),
so a crash mid-ship leaves the row at a verified state and a resume
re-ships idempotently.

**Order** (each numbered step's failure is typed before the next):

1. Compose the body: `render_pr_body(summary=…, closes_lines=…,
   evidence=…)` with
   - `summary = f"Chunk {chunk.number} — {chunk.title}."`,
   - `closes_lines = f"Closes #{chunk.issue_number}"` when the chunk
     heading names an issue, else `""` — this is where the close
     keyword comes from; `run_closures` scans the body for it at merge
     (`dispatch/closures.py:65-80`), so the `Closes #N` line in the
     composed body is the at-merge closure's trigger,
   - `evidence` = the spilled stage-2 evidence file's text
     (`_stage2_evidence`, `orchestrator.py:441-448`), or a literal
     placeholder line when the spill is missing (a pre-#2461 row) —
     the spill exists for every run this walk ships (stage-2
     verification persists it, `orchestrator.py:537-538`), including
     the resumed trial run,
   - `ux_line` = the default `NO_UX_DELTA_LINE` (all harness chunks
     are developer tooling; no parsed fact carries a UX journey
     reference — recorded limitation, revisit when a harness chunk
     ships user-visible work).
   The rendered text is written to
   `<home>/runs/<run_id>/pr-body.md` (the run's own directory —
   auditable, survives for a resume; never `/tmp`).
2. Compose the title: `f"{chunk.title} (#{chunk.issue_number})"`, or
   `chunk.title` alone when the heading names no issue.
3. Compute the push mode (`push_mode_of(runner, worktree, branch)`,
   new, in `pr/open.py`): the remote-tracking ref
   `refs/remotes/origin/<branch>` absent → `push`; present and
   `git merge-base --is-ancestor <ref> HEAD` exits 0 → `push`; present
   and not an ancestor (history rewritten) → `force-with-lease`.
   Reason: under A nobody pushes before the ship, so the force case is
   the resume-after-a-crash case only — but the resumed stage may have
   rewritten history, and a plain push would die as a non-fast-forward
   Tooling with no lease protection. `--force-with-lease` without an
   explicit lease ref leases the remote-tracking ref we just read —
   exactly AGENTS §8's law ("`--force-with-lease` is mandatory; never
   plain `--force`").
4. Call `pr_open(client, runner, worktree, title=…, body_path=…,
   draft=False, push_mode=…)` — the existing verb, unchanged order
   (detect → push → create → read back). `draft` is always False: the
   merge-on-green law (A1, design §10) needs a real PR;
   `pr_merge` refuses drafts. `pr_open`'s `ExistingPr` short-circuit
   IS the idempotency mechanism: a re-ship after a crash, a
   `--from` entry, or an agent that shipped anyway (a plan body that
   still says "Ship") returns the existing PR and never pushes or
   creates twice (`open.py:148-150`).
5. Verify the PR facts fresh (`verify_pr_facts`, §3 D3): typed
   findings, never trust the create.
6. Log a NOTE event `{"verb": "dispatch.ship", "outcome":
   "OpenedPr"|"ExistingPr", "pr": N}` (P5's outcome-after; the push
   intent/outcome events are already `pr_open`'s), then
   `apply_transition(STAGE_VERIFIED, stage=3)` — the row enters
   `PR_OPEN`. `_record_pr_facts` at `PR_OPEN` pins `pr` and
   `verified_sha` exactly as today (`orchestrator.py:1003-1012`,
   `1092-1107`) — unchanged, so the `--from` entry and the merge
   guards keep their facts.

**What a refusal does to the run**: any `HarnessError` from steps 2–4
is caught by `_ship` and recorded
`_fail(seams, run_id, f"ship:{type(error).__name__}")` — with D5's
wildcard FAIL row the failure lands from `STAGE3_VERIFIED` /
`STAGE2_VERIFIED` (the trial's exact crash, now typed) — and the run
returns `FAILED`. A failed push is `ship:Tooling`; a refused `main`
branch is `ship:Refused`; a PR that never appears in the read-back is
`ship:Transport`. No retry inside the ship step: the fixup loop and
`dispatch resume` are the retry surfaces.

**PR title source** (recorded decision): the chunk heading's title —
the parser gains `ParsedChunk.title` (the heading tail before the
backticked branch group, trailing separators stripped:
`tail.split("`", 1)[0].rstrip(" -—(").strip()`). Rejected alternative:
a plan-carried `**PR title**` bullet — it duplicates the heading and
extends the template contract for every future plan; the heading title
is the chunk's own name and deterministic. The title's shape
(`<chunk title> (#<issue>)`) does not carry a `<type>(<scope>)`
prefix — no honest derivation exists from the parsed plan (docs_only
does not imply `docs:`), and the dispatch plan's heading is the
identity the PR represents. Recorded as accepted.

### D3 — The verification split

**Stage-3 LOCAL facts (before shipping)** —
`verify_stage(stage=3, …)` loses its `client` parameter and its PR
reads; it becomes the local check: the parsed hand-off block
(`REPORT_MISSING`/`REPORT_MALFORMED`) and **a new `DirtyTree` check**
(the stage-2 discipline's double-check idiom, `verify.py:179-183`,
applied to stage 3). Recorded deviation from design §13's stage-3 list
(no `DirtyTree` there): under A the orchestrator pushes what is
COMMITTED — uncommitted work would silently vanish at the push, so the
tree must be clean before shipping. Gates are NOT re-run at stage 3
(design §13's stage-3 list has none; the reviewer's evidence block
covers them, `docs/agent_dispatch.org` §3) — recorded, unchanged.

**PR facts (after shipping)** — new `verify_pr_facts(runner, *,
facts, client) -> Verification` in `verify.py`, used only by `_ship`:
`pull_get(client, branch)` → Transport or missing branch →
`PR_MISSING`; `pull.head_ref_oid != worktree HEAD` →
`BRANCH_NOT_PUSHED` (the finding's meaning — the branch's remote head
is not the local tip — holds; GitHub's view is the P6-authoritative
one, and it is the value `pr merge`'s `HeadDrifted` guard later
consumes, design §10); `pull_body` empty → `PR_BODY_EMPTY`;
`verified_sha = worktree HEAD`. The finding variants are the design's,
unchanged; no new variant.

**Compressed walk**: `_run_compressed_stage` runs the stage-2
verification exactly as today (commits, tree, report, package gates,
`orchestrator.py:519-538`), applies `STAGE_VERIFIED(2)` →
`STAGE2_VERIFIED`, persists the evidence, and RETURNS — no stage-3
facts verification, no `client`. The ship is `_drive`'s arm.

**Normal walk**: `_run_stage(stage=3)` verifies locally, applies
`STAGE_VERIFIED(3)` → the NEW state `STAGE3_VERIFIED`, and returns.
The `client=seams.client if stage == 3 else None` arguments disappear
from `_run_stage` and `_reconcile_stage` (`orchestrator.py:479`,
`:1406`).

### D4 — The state machine (ledger.py)

1. **New `RunState.STAGE3_VERIFIED = "stage3_verified"`** — the row
   sits between the stage-3 local verification and the ship, so a
   crash mid-ship resumes into the ship, not into a stage re-run.
2. **The stage-3 verify row re-targets**: `STAGE3_RUNNING
   --STAGE_VERIFIED(3)--> STAGE3_VERIFIED` (was `→ PR_OPEN`;
   `ledger.py:319-325`), citation: ruling Q5/#2461 — the local facts
   verify first, the orchestrator ships after.
3. **New row** `STAGE3_VERIFIED --STAGE_VERIFIED(3)--> PR_OPEN`,
   citation: ruling Q5/#2461 option A — the orchestrator's ship
   verified the PR facts (`pr_open` ran; `verify_pr_facts` clean).
4. **The compressed row stays, re-cited**: `STAGE2_VERIFIED
   --STAGE_VERIFIED(3)--> PR_OPEN` (`ledger.py:311-318`) — under A the
   facts verified are the ORCHESTRATOR's ship, not the agent's. The
   event's name is the precedent's own (`AGENT_SPAWN` stage=2 already
   fires from both `PREPARED` (compressed) and `STAGE1_VERIFIED`
   (normal) — the source state pins the row). Rejected alternative: a
   `PR_OPENED` state edge — it would add a walk-overshoot-permissive
   row from `STAGE2_VERIFIED` reachable by a normal-walk run, a lie the
   current table does not contain; `PR_OPENED` stays record-only.
5. **The wildcard FAIL row (#2460)**: one `Transition(state=None,
   FAIL, FAILED, …)` appended last, citing #2460 + design §13 +
   `agent_dispatch` §3. `_matches` already implements the exact
   semantics for the abort wildcard (`state is None` → any
   non-terminal state; terminal states deny — a done run cannot fail,
   a failed run is not re-failed). The seven existing per-state FAIL
   rows STAY (their citations name the specific failure laws — the
   doctor refusal, the typed findings, the merge/teardown refusals;
   `next_state_of` returns the first match and every row targets
   `FAILED`, so no behavioural difference). Rejected alternative: one
   wildcard replacing all seven — collapses seven law citations into
   one for zero behavioural gain.
6. **Row count**: 29 → 31 (`test_table_rows_carry_citations` re-pinned;
   comment updated).
7. `_drive`'s arms: the ship arm
   `if state is STAGE3_VERIFIED or (state is STAGE2_VERIFIED and
   run.compressed): shipped = _ship(...)` placed BEFORE the stage arm
   (order matters: a compressed `STAGE2_VERIFIED` must never reach the
   stage arm's `STAGE2_VERIFIED → 3` mapping, `orchestrator.py:986-1002`);
   the stage arm's map keeps `{PREPARED: 1, STAGE1_VERIFIED: 2,
   STAGE2_VERIFIED: 3}` with the compressed dispatch
   `state is PREPARED and run.compressed` unchanged.
   `resume_run` needs NO new arm: `STAGE3_VERIFIED` and compressed
   `STAGE2_VERIFIED` are not RUNNING states, so they fall through to
   `_drive` and ship.

### D5 — The crash guard (#2460 item 2)

A module-level `_record_crash(seams, run_id, error)` in
`orchestrator.py`: reads the row; if it is non-terminal, `_fail(seams,
run_id, f"crash:{type(error).__name__}")`; if terminal, records
nothing (the ledger already agrees with reality). A `_drive_guarded`
wrapper around `_drive` catches `HarnessError`, calls `_record_crash`,
re-raises. Applied in `run_dispatch` and `resume_run` (both drive) and
around `finish_run`'s `_finish_flow` call (the same one-line pattern;
the issue names the run path — `finish` is the same walk's tail).
`abort_run` is NOT guarded: its transition is written first and its
tail signals recorded pids only. The reason string is the issue's own
spec (`crash:{type}`); #2428 (the CLI printing a refusal's `detail()`)
STAYS ITS OWN ISSUE — the catch-all needs none of it: the state/event
pair of a `TransitionDenied` is recoverable from the events log, and
`error_reason = "crash:TransitionDenied"` identifies the class.

### D6 — Resume semantics; the trial run `9788e1224a8e4be6b8ef3f40bfd3b53f`

**Recognition of the old-crash row**: none needed, and that is the
decision. The trial row (`stage2_verified`, `error_reason NULL`,
`pr NULL`, `compressed=1`, stage-2 exit recorded, evidence spilled) is
EXACTLY the state the new walk parks in between local verification and
shipping — the crash's only damage was the UNRECORDED failure, and the
wildcard row + guard (D5) close that class forward. No migration, no
row repair, no special case: `harness dispatch resume 9788e122…`
re-reads the plan (`resume_run` → `_plan_of_run`), the state falls
through `_drive` to the compressed ship arm, and the walk continues —
zero agent spawns (`verified stages are never re-run`,
`orchestrator.py:1255-1259`).

**The trial's ship**: the lane's branch `docs/harness-usage-report`
was never pushed (remote-tracking ref absent) → `push_mode = push` →
plain `git push -u`. The PR composes from the spilled stage-2 evidence
(it exists — the trial's `report_path` is set, verified live). After
the ship, `main` will have moved past `377ebf709` (this chunk's PR),
so the walk's watch will see `BehindOrDirty` and the existing
`pr_rebase` conflict path (`orchestrator.py:1017-1040`) brings the
branch forward — the harness's own verb, unchanged.

**Recorded dispatch-ordering dependency (not code)**: the trial row's
`plan_path` points INTO the cutover lane's worktree
(`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-cutover/.artifacts/plans/2026-12-30-harness-usage-report-dispatch-plan.md`,
verified live). The resume works while that lane exists — it does
(its PR #2457 is open and gated on this ruling). If a future resume
hits a torn-down lane, that is the plan-path archive fragility filed
as backlog (see §9): `_read_plan` fails with Tooling and the row stays
resumable — nothing is corrupted. The fallback (persisting the plan
text to `<home>/runs/<run_id>/plan.md` at admission) is deliberately
OUT of this chunk's scope — recorded reason: the trial tail does not
need it, and a ledger-semantics change deserves its own review.

### D7 — The fixup round's push moves to the orchestrator

The fixer agent cannot push under the deny list (fact 8), so
`_fixup_round` (`orchestrator.py:713-760`) gains the push after its
gates re-run comes back clean: `push_branch(runner, worktree, branch,
force_lease=True, store, clock)` — a new public helper in `pr/open.py`
(`git -C <wt> push --force-with-lease origin <branch>`, intent+outcome
logged through the client's store, the `pr_open` push's own spelling).
Always force-with-lease: the remote exists (the PR is open), the fixer
may have amended/rebased, and the lease protects against clobbering a
remote that moved (AGENTS §8). A push failure is
`_fail(seams, run_id, f"fixup:{type(error).__name__}")` and the round
returns False (the row is FAILED; `_drive`'s `FIXUP_PUSHED` applies
only on True). The fixup template's scope line drops the push
instruction (§5's law edit). The rebase path's pushes stay the
harness's own (`pr_rebase` already pushes `--force-with-lease`).

### D8 — The law edits (exact texts; phrased for both worlds)

Each edit cites ruling Q5 (2026-12-29) and #2461; where the unattended
merge (A1) is the reason the orchestrator must be the shipper, the
text cites A1 too. No text collides with the cutover's D8 (which edits
the template's item 0 and the three backlog prompt steps, the
planner/implementer backlog digest lines, and `agent_dispatch.org`
§10 — different lines, same files; §9 lists the overlap for the rebase).

1. **`.artifacts/templates/dispatch-plan.md` §1 item 2** becomes:

   > 2. *Stage 3's scope ends at PR-open*: the stage-3 agent rebases,
   >    reviews, fixes, and reports. Shipping splits by world (ruling
   >    Q5, 2026-12-29; #2461): in a harness-dispatched run NO stage
   >    pushes or opens a PR — after the stage's local facts verify,
   >    the orchestrator pushes the branch and opens the PR through
   >    the harness's `pr open` path, then owns the watch (the
   >    unattended merge of ruling A1 runs from there); in an
   >    interactive/by-hand protocol run the stage-3 agent pushes the
   >    branch (`--force-with-lease` when needed, never plain
   >    `--force`), opens the PR, and reports the URL. The dispatcher
   >    owns `gh pr checks --watch` either way, the
   >    `mergeStateStatus CLEAN` verification, teardown, and at-merge
   >    issue closures.

2. **The template's stage-3 description** (the "**Its scope ends at
   PR-open**: push the branch, open the PR to `main` with `gh`, and
   report the URL" sentence) becomes:

   > **Its scope ends at PR-open** (interactive/by-hand protocol):
   > push the branch, open the PR to `main` with `gh`, and report the
   > URL. Under harness dispatch no stage ships: after the stage's
   > local facts verify, the orchestrator pushes and opens the PR
   > (ruling Q5; #2461). Either way the *dispatcher* owns the CI
   > watch, the `mergeStateStatus CLEAN` verification, **the
   > teardown** … (the existing tail continues unchanged).

3. **The template's prompt 1.2 step 5** becomes:

   > 5. No push, no PR. Shipping is not a stage task: a
   >    harness-dispatched run's orchestrator opens the PR after the
   >    stage reports (ruling Q5; #2461); the interactive protocol's
   >    stage 3 ships as its last task.

4. **The template's prompt 1.3 step 6** becomes (this also removes
   the step's `gh pr checks --watch` self-assignment, which
   contradicted §1 item 2 — recorded collateral fix):

   > 6. Ship (interactive/by-hand protocol only — under harness
   >    dispatch do NOT push or open a PR: the orchestrator ships
   >    after your report verifies, ruling Q5 #2461): push the branch
   >    (`--force-with-lease` when needed, never plain `--force`),
   >    open the PR to main with gh, and report the URL. Do not watch
   >    checks — the dispatcher owns the watch and sends any failing
   >    check back as a finding; diagnose, fix, push
   >    `--force-with-lease`, repeat until all checks are green.

5. **`harness/src/harness/templates/prompts/discipline.md` Scope
   split** section becomes:

   > ## Scope split
   >
   > Interactive and by-hand protocol sessions: stage 2 does not push
   > and does not open a pull request; stage 3's scope ends at
   > PR-open — it rebases, reviews, fixes, pushes, opens the PR and
   > reports. Harness-dispatched sessions (ruling Q5, 2026-12-29;
   > #2461): no stage pushes or opens a PR — after a stage's local
   > facts verify, the orchestrator pushes the branch and opens the
   > PR, and the unattended merge (ruling A1) runs from there. Either
   > way the dispatcher (the harness on its behalf) owns the CI watch,
   > the merge on green, the teardown and the at-merge issue closures
   > — a stage agent never watches CI, never merges, never touches
   > `main`.
   > [src: docs/agent_dispatch.org §2] [src: AGENTS.md §8]

6. **`harness/src/harness/templates/prompts/fixup.md` scope line**
   becomes:

   > Fix only what the bundle names; re-run the gates; no
   > PR-description edits, no issue writes, no merge. Do not push —
   > the orchestrator pushes the round's commits with
   > `--force-with-lease` after the gates verify clean (ruling Q5;
   > #2461).

7. **`COMPRESSED_NOTE`** (`harness/src/harness/prompts/assemble.py:34-39`)
   becomes:

   > Compressed mode (docs/agent_dispatch.org §7): this chunk is
   > marked docs-only in the dispatch plan, so one stage does all
   > three — write the chunk plan first and commit it, then the
   > edits, then the full gates, then report. Do not push and do not
   > open a PR: the orchestrator ships after your report verifies
   > (ruling Q5; #2461). State the compression choice in the plan.

8. **`docs/agent_dispatch.org` §2**, appended to the "*The dispatcher
   owns the CI watch and teardown*" bullet:

   > Under harness dispatch (ruling Q5; #2461) no stage ships at all:
   > after a stage's local facts verify, the orchestrator itself
   > pushes the branch and opens the PR through the `pr open` path, so
   > a stage agent's scope ends at its report even in the last stage.

9. **`reviewer.md`** (replaces the rule at lines 10–13; ~600 bytes,
   total stays under the 3584 cap):

   > - Shipping splits by world (ruling Q5, #2461): interactive
   >   sessions — push the branch (`--force-with-lease` when needed,
   >   never plain `--force`) and open the PR, then stop;
   >   harness-dispatched sessions — do not push or open a PR, the
   >   orchestrator ships after your report verifies. Either way: do
   >   not watch checks, merge, comment on or close issues, or remove
   >   the worktree — the dispatcher owns all of that.
   >   [src: docs/agent_dispatch.org §2]

10. **`implementer.md`** (the rule at lines 7–9 becomes):

    > - Work only inside the worktree the dispatch message names, on
    >   its branch. No push, no pull request: the orchestrator ships
    >   after your report verifies (#2461); the interactive protocol
    >   ships at stage 3. [src: AGENTS.md §8]

11. **`planner.md`: NOT EDITED** (recorded): its "No push, no pull
    request" rule (`planner.md:10-11`) is world-independent — a
    planning agent never ships under either protocol. Byte arithmetic
    for the two edited digests: reviewer 2578 + ~250 ≈ 2830; 
    implementer 3048 + ~80 ≈ 3130; both < 3584. The cutover's D8 adds
    ~50 to planner (3484 → ~3534 < 3584) and touches different lines
    in implementer/reviewer — both branches' edits coexist within the
    cap. Stage 2 re-runs `scripts/stage-digest-check.sh --self-test`
    and the real check plus `wc -c` after every digest edit.

## 4. TDD plan — behaviours, named tests, RED→GREEN

Rules in force (design §15; AGENTS §5 applied to Python): typed
assertions only (variants, exit codes, structure, argv — never message
text); no network; no sleeps; the recording fakes; every `gh` child a
test causes is scripted (`intercept.py:109-117`); real git in the
fixture repo pair models the push. Order of work = the RED→GREEN order
below; each phase's tests are written first and fail for the named
reason, then the module change lands.

### Phase A — failing is never denied (#2460)

- **A1 (RED)** `harness/tests/test_dispatch_ledger.py::test_fail_from_stage2_verified_lands_failed`
  — the issue's literal repro: a hand-set `stage2_verified` row,
  `apply_transition(DispatchEvent(DispatchEventKind.FAIL,
  reason="verify:BranchNotPushed+PrMissing"))` → asserts the returned
  row `is RunState.FAILED` with `error_reason ==
  "verify:BranchNotPushed+PrMissing"`. Fails today with
  `TransitionDenied`. **GREEN**: the wildcard FAIL row (D4.5).
- **A2 (RED)** `harness/tests/test_dispatch_table.py::test_fail_reaches_failed_from_every_non_terminal_state`
  — exhaustive over `set(RunState) - TERMINAL_STATES`:
  `next_state_of(state, DispatchEvent(DispatchEventKind.FAIL)) is
  RunState.FAILED`, and for every terminal state it `is None`. Fails
  for the seven states today. **GREEN**: same row.
- **A3 (UPDATE)** `test_dispatch_table.py::test_table_rows_carry_citations`
  — count 29 → 31 (RED with A1: the count is still 29 until the row
  lands; the comment's history note extends).
- **A4 (RED)** `harness/tests/test_dispatch_orchestrator.py::test_crash_records_failed_before_reraising`
  — a run driven to `PR_OPEN` whose `_record_pr_facts` `pull_get` read
  scripts a non-object stdout (→ `Transport` out of `_drive`); asserts
  `pytest.raises(Transport)` AND the row `is RunState.FAILED` with
  `error_reason == "crash:Transport"`. Fails today (the process-side
  equivalent of the trial's one-word log). **GREEN**: `_drive_guarded`
  + `_record_crash` (D5), applied to `run_dispatch`, `resume_run`,
  `finish_run`.

### Phase B — the verification split (D3)

- **B1 (RED, rewrite)** `harness/tests/test_dispatch_verify.py::test_stage3_local_findings`
  — replaces `test_stage3_findings` (its `BRANCH_NOT_PUSHED`/
  `PR_MISSING`/`PR_BODY_EMPTY` expectations MOVE to B2 at the correct
  layer — the same assertion strength, never weakened; the move is
  recorded in the commit body): an unpushed branch with a clean tree
  and a valid report → `findings == ()` and NO PR read on the recording
  runner (the `gh` child count is zero — the local verification never
  touches `gh`); a dirty tree → `DirtyTree` with the file names; a
  missing report → `REPORT_MISSING`. `verify_stage`'s signature has no
  `client`. **GREEN**: `_verify_stage3_local` + the signature change.
- **B2 (RED)** `test_dispatch_verify.py::test_pr_facts_findings` —
  scripted `gh` rows over a real fixture worktree: head_ref_oid ==
  HEAD + non-empty body → `findings == ()`; head_ref_oid ≠ HEAD →
  `BRANCH_NOT_PUSHED`; a Transport read → `PR_MISSING`; an empty body
  → `PR_BODY_EMPTY`; `verified_sha == worktree HEAD` in every ok case.
  **GREEN**: `verify_pr_facts`.

### Phase C — the orchestrator ships (D2/D4/D7)

- **C1 (RED)** `harness/tests/test_pr_open.py::test_open_pushes_with_force_with_lease_when_asked`
  — `pr_open(..., push_mode="force-with-lease")` pins the push argv
  `["git", "-C", <wt>, "push", "--force-with-lease", "-u", "origin",
  <branch>]` and the default spelling unchanged (the existing
  `test_open_pushes_before_create` pins `push_mode="push"`'s argv by
  remaining green). **GREEN**: the `push_mode` parameter on
  `pr_open`/`_push_argv`.
- **C2 (RED)** `test_pr_open.py::test_push_mode_of_detects_rewritten_history`
  — real git in a fixture repo (the `fixtures/git_repo` idiom): no
  remote-tracking ref → `push`; remote is an ancestor → `push`;
  remote diverged (amend after a push) → `force-with-lease`. **GREEN**:
  `push_mode_of` in `pr/open.py`.
- **C3 (RED)** `test_pr_open.py::test_push_branch_argv_and_logging` —
  the fixup helper's argv pin (`--force-with-lease`, no `-u` — the
  upstream is already set by the ship) plus the intent-before /
  outcome-after GATE_RUN event pair. **GREEN**: `push_branch` in
  `pr/open.py`.
- **C4 (RED)** `harness/tests/test_prompts_dispatch_plan.py::test_chunk_title_parsed_from_heading`
  — a heading with issue (`the fixture chunk (`dx/fixture-chunk`,
  #2399)`) → `title == "the fixture chunk"`; without issue → same;
  an em-dash title survives intact. The template-drift count pins stay
  green. **GREEN**: `ParsedChunk.title` + `_heading_title_of`.
- **C5 (RED→GREEN, updates)** the full-loop orchestrator tests with
  the ship in the loop —
  `test_happy_path_parks_at_ready_for_merge_with_no_merge`,
  `test_happy_path_merges_tears_down_closes`,
  `test_compressed_runs_stage2_only_and_merges` (implementer `on_exit`
  commits only — the agent no longer ships), and the
  watch/fixup/conflict tests whose `_stage3_reads` scripting shifts to
  the ship's children (`_ship_children(world, *, parked_pulls=1)`
  replaces `_stage3_reads`: `gh pr list` ×2 around the create, the
  create call, `pull_get`, `pull_body`, the `PR_OPEN` record read, the
  parked URL read). New assertions: the push argv ran exactly once
  through `pr_open`'s spelling (a real git child — the reviewer's
  `on_exit` no longer pushes, `dispatch_world.py:184-186` loses
  `push_branch`), the create argv carried the composed title
  `--title "the fixture chunk (#2399)"` and `--body-file` under
  `<home>/runs/<run_id>/`, and the `dispatch.ship` NOTE event carries
  `outcome: "OpenedPr"`. RED because the ship does not exist: the walk
  ends at a verified state with no `PR_OPEN` row and no park, so the
  verdict is `PENDING` where the tests assert
  `READY_FOR_MERGE`/`DONE`. **GREEN**: `_ship` + the `_drive` arms
  (D4.7).
- **C6 (RED)** `test_dispatch_orchestrator.py::test_ship_refusal_fails_the_run_from_stage2_verified`
  — the trial's crash, now typed: a hand-shaped compressed row at
  `stage2_verified` over a lane whose remote branch exists and DIVERGED
  (real git: push the branch, amend locally) and `gh pr list` scripted
  empty → the plain push dies non-fast-forward → the outcome is
  `FAILED`, `error_reason == "ship:Tooling"`, the row's state is
  `failed` (the wildcard row from `STAGE2_VERIFIED`), and NO create
  argv ran. **GREEN**: exists once C5's `_ship` catches
  `HarnessError` → `_fail`.
- **C7 (RED)** `test_dispatch_orchestrator.py::test_ship_is_idempotent_when_the_pr_exists`
  — the same hand-shaped row, `gh pr list` returns one row →
  `ExistingPr`: zero push, zero create argv; the PR-facts verify; the
  row lands `PR_OPEN` with `pr` pinned by `_record_pr_facts`. **GREEN**:
  free with `pr_open`'s detection, pinned by the test.
- **C8 (RED)** `test_dispatch_orchestrator.py::test_resume_stage2_verified_compressed_ships_without_rerunning`
  — the trial fixture: a hand-shaped compressed row (worktree + two
  commits + evidence spill, `stage2_verified`), NO agent playbooks
  armed; `resume_run` → `PARKED`/`READY_FOR_MERGE`; zero agent spawns
  (`spawn_count(kind) == 0` for planner/implementer/reviewer); one
  push argv. **GREEN**: falls out of the `_drive` arms; pins the
  "verified stages are never re-run" law against the new walk.
- **C9 (RED)** `test_dispatch_orchestrator.py::test_fixup_round_pushes_with_force_with_lease`
  — a fixup round whose fixer `on_exit` amends; after the gates re-run
  the push argv carries `--force-with-lease`; `FIXUP_PUSHED` applied.
  The fixer prompt's push-instruction removal is pinned by the Phase-D
  template commit (the discipline template's drift tests plus a read
  of the fixup template in that commit's own verification — no text
  assertion in the orchestrator tests); this test asserts the push
  argv only. **GREEN**: D7's `_fixup_round` tail.
- **C10 (UPDATE)** `harness/tests/test_prompts_assemble.py::test_compressed_note_part`
  stays green (it asserts the part's text IS `COMPRESSED_NOTE` —
  identity, not content). The template drift tests
  (`test_prompts_discipline.py`) stay green: the Scope-split edit
  keeps its `[src:]` annotations and the seven-item section.

### Phase D — the law edits land last (D8)

Each edit its own commit, in this order, so a bisect never lands text
describing unbuilt behaviour: (1) `COMPRESSED_NOTE`; (2) the discipline
template + fixup template (one commit — both are harness-internal
prompt scaffolds); (3) the dispatch-plan template's four edits; (4)
`docs/agent_dispatch.org` §2; (5) the two digests. Stage 2 runs
`scripts/stage-digest-check.sh --self-test && scripts/stage-digest-check.sh`
and `wc -c` on the digests after (5) — the gate is the pre-commit hook
for the template's token check is not applicable here (no HTML); the
digest gate is.

## 5. What stage 2 and stage 3 read (this plan writes no stage prompts)

- **Stage 2 reads**: this plan in full; issue #2460 and #2461; design
  plan §10, §13, §15; the seams it extends —
  `harness/src/harness/dispatch/orchestrator.py` (the walk, `_fail`,
  `_drive`, `_fixup_round`), `dispatch/verify.py`, `dispatch/ledger.py`
  (`TRANSITIONS`, `apply_transition`, `_matches`),
  `pr/open.py`, `prompts/assemble.py` (`COMPRESSED_NOTE`),
  `prompts/dispatch_plan.py` (`ParsedChunk`,
  `_chunk_heading_of`); the tests it must not break —
  `harness/tests/test_dispatch_orchestrator.py`,
  `test_dispatch_table.py`, `test_dispatch_ledger.py`,
  `test_dispatch_verify.py`, `test_pr_open.py`, `test_cli_pr.py`,
  `test_prompts_assemble.py`, `test_prompts_discipline.py`,
  `test_prompts_dispatch_plan.py`, `fixtures/dispatch_world.py`,
  `fixtures/intercept.py`; the cutover plan's D8
  (`git show dx/harness-cutover:.artifacts/plans/2026-12-31-harness-cutover-plan.md`)
  for the exact lines its own law edits must not collide with.
- **Stage 3 reads**: this plan; the stage-2 evidence block; AGENTS §5
  (the no-weakening law — `test_stage3_findings`' move to
  `test_stage3_local_findings` + `test_pr_facts_findings` is the
  review's first checkpoint); the diff-shape rules in §6.
- **Gate spelling for both stages** (harness-only chunk, no
  Rust-relevant path, pre-commit admits in skip/preflight — discipline
  template item 7): from `harness/`, `uv run ruff check .`, `uv run
  ruff format --check .`, `uv run mypy .`, `uv run pytest .` —
  foreground is fine; the pre-commit hooks run on every commit; never
  `--no-verify`.

## 6. File-by-file change list (stage 2's diff shape)

| File | Change |
|---|---|
| `harness/src/harness/dispatch/ledger.py` | `RunState.STAGE3_VERIFIED`; the stage-3 verify row re-targets; the new `STAGE3_VERIFIED → PR_OPEN` row; the wildcard FAIL row |
| `harness/src/harness/dispatch/verify.py` | `_verify_stage3_local` (tree + report), `verify_pr_facts`, `verify_stage` loses `client` |
| `harness/src/harness/dispatch/orchestrator.py` | `_ship`, `_ship`'s `_drive` arm, `_drive_guarded`/`_record_crash`, `_run_compressed_stage` ends at `STAGE2_VERIFIED`, `_fixup_round`'s push tail, the `client=` args removed |
| `harness/src/harness/pr/open.py` | `push_mode` param + `push_mode_of` + `push_branch` |
| `harness/src/harness/prompts/dispatch_plan.py` | `ParsedChunk.title` + `_heading_title_of` |
| `harness/src/harness/prompts/assemble.py` | `COMPRESSED_NOTE` reword |
| `harness/src/harness/templates/prompts/discipline.md` | Scope split, both worlds |
| `harness/src/harness/templates/prompts/fixup.md` | scope line loses the push |
| `.artifacts/templates/dispatch-plan.md` | §1 item 2, stage-3 description, prompts 1.2/5 and 1.3/6 |
| `.artifacts/templates/stage-digests/{implementer,reviewer}.md` | the no-push / ship-split rules (planner.md untouched) |
| `docs/agent_dispatch.org` | §2 one appended sentence |
| tests | the catalogue in §4 (~+380/−120 across the named files) |

Non-goals: no `pr push` CLI verb; no plan-path home-copy fallback (§3
D6, backlog); no change to `_enter_from`/`--from` semantics; no change
to the merge guards or the closures; no UX plan (no user-visible
surface).

## 7. Ordering against the cutover (#2457) and the trial tail

This chunk lands BEFORE #2457 (the dispatch's own ordering: it is
coherent before and after the cutover, and the cutover's merge is held
on this ruling). **#2457's branch must rebase over every file this
chunk touches** — the table in §6 plus `harness/tests/fixtures/dispatch_world.py`.
Known collision zones, both textual and small:

1. `.artifacts/templates/dispatch-plan.md` — the cutover's D8 rewrites
   item 0 and the three backlog prompt steps (1.1/6, 1.2/6, 1.3/7);
   this chunk rewrites item 2, the stage-3 description, 1.2/5 and
   1.3/6. Distinct lines; 1.2 and 1.3 sit in the same prompt blocks —
   the rebase may need hand-adjacency, no semantic conflict.
2. `.artifacts/templates/stage-digests/{implementer,reviewer}.md` —
   the cutover's D8 edits the backlog line (implementer) and the
   read-on-demand line (reviewer); this chunk edits the no-push line
   (implementer) and the scope line (reviewer). Distinct lines.
3. `harness/src/harness/dispatch/orchestrator.py` — the cutover adds
   the filing step (its D7) inside the run path; this chunk
   restructures `_run_stage`/`_run_compressed_stage`/`_drive`'s arms.
   The rebase resolves by keeping both: the filing step stays after
   stage verification, the ship stays after the filing step (the
   filing happens on the stage's report BEFORE the ship — the trial's
   filing ran before the failed stage-3 verification, and the order
   report→filing→ship is the walk's own).
4. `docs/agent_dispatch.org` — the cutover appends to §10; this chunk
   appends to §2. No overlap.

**The trial tail (the dispatcher's procedure after this chunk's PR
merges; recorded in §3 D6)**: resume run `9788e1224a8e4be6b8ef3f40bfd3b53f`
from a checkout holding the new code while the cutover lane (the
trial's plan_path host) still exists; the walk ships the trial lane's
two commits, opens the PR, rebases over the moved main, merges on
green — the first unattended merge completes; only then does #2457
merge.

## 8. Option B delta (planned only if the operator rules B)

If the operator rules B (agents keep `git push`; the deny list narrows
to `gh` + bare `cargo`; the orchestrator only opens the PR after the
push verifies):

- D2's steps 3–4 collapse: no orchestrator push — the ship step
  verifies the agent's push facts (`refs/remotes/origin/<branch> ==
  HEAD`, the OLD `_verify_stage3` check) and calls `pr_open`, whose
  own detection finds the PR the agent created… no: under B the AGENT
  opens the PR too (it keeps `gh`? No — B narrows the deny list to
  `gh` + `cargo`, so the agent CANNOT open the PR). Under B the agent
  pushes; the orchestrator opens (`pr_open` with its `ExistingPr`
  detection absorbing an agent-created PR). `push_mode_of` and
  `push_branch` (D7) survive unchanged (the fixer keeps `git push`
  under B — no; B keeps `git push` for STAGE agents, so the fixup push
  stays the fixer's and D7 is dropped). The verification split (D3)
  survives: the stage-3 local facts gain `BRANCH_NOT_PUSHED` back (the
  agent's push is verified before the orchestrator opens). The law
  edits (D8) shrink to the compressed-note and the digests' one-line
  world notes. The wildcard FAIL row, the crash guard, and the resume
  semantics are IDENTICAL under B — #2460 is independent of the ruling.
  Estimated B-delta on this plan: ~−120 lines of the diff.

## 9. Backlog findings during planning

- **The run row's `plan_path` dangles when its host lane is torn
  down** (fact 5: the trial row points into the cutover lane). Filed
  during planning — see the report's issue numbers.
- No other out-of-scope findings: the fixup-template cargo-pair
  sentence stays legal (the wrapper spelling
  `scripts/run-quality-gates.sh cargo …` is not a bare `cargo` under
  the cutover's classifier).

## 10. Gates, risks, size

- **Gates** (no cargo in this chunk): pre-commit hooks on every commit;
  `uv run ruff check .`, `uv run ruff format --check .`, `uv run mypy
  .`, `uv run pytest .` from `harness/`; `scripts/stage-digest-check.sh
  --self-test && scripts/stage-digest-check.sh` after the digest
  edits. No coverage trio (CI's job); no mutants (dedicated-chunk law).
- **Risks**:
  1. The `_drive` arm ordering (ship arm before the stage arm) — a
     wrong order silently spawns a stage-3 agent in the compressed
     walk; C8/C5 pin it.
  2. The template rebase collisions (§7) — textual, small, listed.
  3. `verify_stage`'s signature change touches every caller — mypy
     catches a miss; the catalogue names all three.
  4. The composed PR body is a new surface for text drift — pinned by
     `render_pr_body`'s existing substitution test plus C5's argv pin
     (`--body-file` path under the run home); no text assertions on
     the body's prose.
- **Estimated diff**: ~+700/−250 lines across ~15 files (src ~330,
  tests ~380–120, law texts ~90). Size M.
- **Open questions for the operator**: none new — the one ruling
  (#2461 A vs B) is assumed A at the top and §8 carries the B delta.
