# [Plan] Harness Merge Queue — Design Round (phase 5 of the CI cycle-time strategy)

- **Date**: 2027-01-02
- **Kind**: design round. It precedes its dispatch plan (AGENTS.md §7: a
  dispatch plan chunks an already-accepted design; open design questions
  belong here, not in it).
- **Origin**: `.artifacts/plans/2027-01-01-ci-cycle-time-strategy-plan.md`
  §6 phase 5, rulings Q1 and Q7 (2027-01-01). Tracking issue #2500.
- **Target**: `harness/` (the pipeline harness package), plus the law
  edits in `AGENTS.md` §8 and `docs/agent_dispatch.org` that retire phase
  2's "transient state" clause.
- **Branch-worktree**: one `dx/harness-queue-<chunk>` branch and worktree
  per chunk (§14).
- **Goal**: every merge into `main` lands a tree that a completed green
  CI run has already tested — *tested == landed* — without re-running a
  pull request because another pull request merged.
- **Status**: RULED 2027-01-02 — the operator accepted all nine
  recommendations (§13). Dispatch plan:
  `.artifacts/plans/2027-01-02-harness-merge-queue-dispatch-plan.md`.
- **Does a user see it**: no. Developer tooling; nothing in the app
  changes (AGENTS.md §7's UX journey-plan exemption for tooling).

## 0. Summary

- **What is wrong today.** Since ruling Q1 the ruleset no longer requires
  a PR to be up to date, so a PR merges on evidence computed against an
  older `main`. Two PRs that are green alone can be red together; the
  controls are reactive (`MainRed`, the `Main CI Triage` issue).
- **The design in one paragraph.** A *landing gate* in front of
  `pr merge`. When a PR is ready to land the harness asks one question:
  has anything merged into `main` since this PR's evidence run started?
  If not, the PR's own green run already tested exactly the tree that
  will land, and the walk merges as it does today — no extra CI, no
  delay. If something did land, the PR waits for a *batch*: the harness
  builds a branch `queue/<n>` from the current `main`, replays the
  waiting PRs' commits onto it in landing order, opens it as a PR, and
  lets one CI run test the combination. On green the members land in
  order, each through the unchanged guarded `pr merge`, each verified
  against the tree the batch tested.
- **Shape.** No owner process and no new lock: the queue is two tables
  in the dispatch ledger, and every waiting walk runs the same idempotent
  step — decide, act only if the action is still due. One batch is in
  flight at a time. A red batch is split into single-member batches,
  which land as soon as they are green and expose a culprit as a red
  singleton. Member branches are never rewritten.
- **What it costs.** By the measurements in §8 the batch path is the
  exception: in the window measured, a second PR's evidence run
  finished within 15 minutes of another's for 5 of 423 PRs (1.2 %) and
  within 30 minutes for 94 (22 %). The common merge pays nothing.
  Because the batch path will therefore be rare in production, the
  rollout is shadow mode first (decisions logged, landings unchanged)
  and a `--force-batch` flag exercises the path on purpose.
- **Size.** Four chunks (§14), about six days.

## 1. Context and verified facts (anchored; do not re-derive)

Line numbers are as of `main` `45cbaaf6b` unless stated.

1. **Landing today.** `pr merge` is the only code that merges
   (`harness/src/harness/pr/merge.py:1-25`). Its guard list, first match
   wins (`merge.py:302-337`): `PrNotOpen`, `Draft`, `BaseNotMain`,
   `RequiredChecksUnknown`, `HeadDrifted`, `ChecksFailing`,
   `ChecksPending`, `MainRed` (bypassed by the `ci-fix` label),
   `MergeStateNotClean`. The argv is exactly
   `gh pr merge <n> --repo D4id4los/taskboard --rebase`
   (`merge.py:207-211`) and is never retried (`merge.py:223-237`).
2. **The walk's end.** `READY_FOR_MERGE --merge_start--> MERGING`,
   `_merge` is "the ONLY merge call under `dispatch/`"
   (`harness/src/harness/dispatch/orchestrator.py:1092-1155`),
   `MERGING --merge_confirmed--> MERGED`, then `_finish_flow`
   (`orchestrator.py:1158-1201`): merge confirmation, the at-merge issue
   closures `run_closures` (`dispatch/closures.py:65-80`), `finish_start`,
   the guarded worktree teardown, `DONE`. Verdicts: completed → exit 0,
   parked/pending → 2, failed → 1, aborted → 3 (`cli.py:2039-2045`).
3. **No merge ordering exists.** Each walk merges its own PR
   independently through `pr_merge`'s guards; nothing coordinates
   landings between walks, and the only bound on concurrency is
   admission (three live stage sessions) and the scheduler's
   `--max-parallel` (default 2, at most 3: `config.py:117`,
   `scheduler.py:303-304`). Nothing in `harness/src` or `docs/` mentions
   a merge queue; the design exists only in the strategy plan.
4. **The ruleset since 2027-01-01** (#2501): rebase-only merges, the
   strict up-to-date requirement off, four required contexts (Code
   Quality & Linting, Security & License Audit, Test Execution, MSRV
   Check). A PR that is merely behind reports `mergeStateStatus` `CLEAN`.
5. **GitHub platform facts.** A `pull_request` run tests the merge
   commit computed when the run is created. "Rebase and merge" always
   writes new SHAs, so a PR becomes `MERGED` only through its own merge
   or by its head commits landing verbatim. The repository allows
   rebase merges only and deletes head branches on merge
   (`delete_branch_on_merge=true`). The native merge queue needs an
   organization — ruled out (Q7).
6. **CI cost per PR run** (#2501's three runs): Code Quality & Linting
   11.8–15.2 min, Test Execution 12.1–17.4, Code Coverage 14.2–16.8;
   `Changed paths` seconds; deny and MSRV under 2.5.
7. **Merge lead under the old strict policy**: from the final head's
   first run starting to the merge, median 23 min, p90 37 (423 merged
   PRs, 2026-11-24 → 2027-01-01).
8. **In 423 of 423 of those PRs nothing merged into `main` between the
   final head's evidence run starting and the PR merging** — by
   construction: strict forced a rebase and a new run whenever `main`
   moved. History therefore cannot show how often `main` *would* move
   under a non-strict policy; §8 estimates it from arrivals.
9. **Arrivals**: 423 merged PRs in 38 days (11 a day). Grouping PRs by
   when their final head's run finished (start + 17 min): evidence runs
   overlapped for 5 pairs of PRs within a 15-minute window and 94 pairs
   within 30.
10. **First-run red rate, recomputed 2027-01-02** (corrects the strategy
    plan's "4 %, 8 of 201 PR runs"): first run of each PR red 13 of 423
    (3.1 %; December 2.5 %); first run of the merged head red 0 of 407;
    any red run during a PR's life 18 of 423 (4.3 %). GitHub reports a
    run's latest attempt and 14 runs were re-run, so up to 14
    first-attempt failures could be hidden.
11. **Primitives to reuse.** `pr_open` — detect, push `-u`, create, read
    back, idempotent through `ExistingPr` (`pr/open.py:236-269`);
    `_push_retrying` (`open.py:167-201`); `pr_status` / `pr_wait` with
    the outcomes `Green`, `Failing(checks)`, `BehindOrDirty`,
    `PendingTimeout`, `PrClosed` (`pr/watch.py:322-447`);
    `pr_watch_merge` (`pr/merge_watch.py:72-95`);
    `required_contexts` (`gh/rulesets.py:55-74`);
    `ci_main_push_runs` and the pure `main_ci_verdict` (`gh/runs.py`);
    `run_closures`; `contained_in_origin_main` — strict ancestry or
    `git cherry` equivalence (`worktrees/collect.py:154-171`); the
    worktree pair `create` / `teardown` with the doctor first and the
    twice-evaluated guard list (`worktrees/lifecycle.py:343-421`,
    `274-340`).
12. **What does not exist**: a cherry-pick helper (`rebase_stack` only
    rebases onto `origin/main` past a landed tip, runs a fmt/clippy pair
    and force-pushes: `git/stack.py:271-341`); any remote-branch
    deletion; a `gh pr close` carrier; check-run writes; a label-create
    verb.
13. **The ledger** is `<harness home>/ledger.db`, schema version 2 with
    `migrate` (`dispatch/ledger.py:38-112`); the transition table is
    data, first match wins (`ledger.py:244-464`); `force_state` is for
    resume only. Walks coordinate through nothing but this SQLite ledger
    (WAL, `busy_timeout` 5000 ms: `ledger.py:115-121`); leases are
    per-worktree files minted at `wt create` (`lifecycle.py:420`).
14. **Seams.** `Seams` carries runner, client, store, ledger, clock,
    sleeper and more (`orchestrator.py:134-156`).
    `SubprocessRunner.run(argv, *, cwd)` has no environment parameter
    (`runner.py:37-45`). `GhClient` retries `Transport` and 5xx five
    times from a 2 s base (`gh/client.py:286-312`).
15. **The contract.** Exit codes 0 ok / 1 red / 2 pending / 3 refused /
    4 usage / 5 could-not-check (`errors.py:13-21`); every document
    carries `schema: harness/<noun>/<verb>`; the nine event kinds are
    law (`logstore.py:31-42`).
16. **Test idioms.** The World fixture (real git, scripted `gh`,
    `InterceptRunner`), `FrozenClock`, `RecordingSleeper`, a suite-wide
    no-network audit, byte-pinned goldens for human tables
    (`harness/tests/goldens/`), typed assertions only
    (`harness/tests/fixtures/dispatch_world.py:1-22`,
    `harness/tests/conftest.py:1-17`).

## 2. Problem statement

1. **Skew lands.** A PR green against `main` at 10:00 merges at 10:20
   onto a `main` that changed at 10:10. Nothing tested the combination;
   the post-merge run finds it minutes later, and until a fix lands,
   `MainRed` pauses every other landing.
2. **The controls are reactive.** `MainRed` and the triage issue detect
   a red `main` and prioritise its fix; neither prevents one.
3. **The old cure is the thing we left.** Requiring PRs to be up to date
   prevented skew by re-running every PR that `main` moved under — 1.88
   runs per PR — and by rewriting the PR's branch.
4. **The harness is the natural place.** It already owns every landing
   through one guarded call, and its walks already wait on injected
   sleeps. What is missing is a decision in front of that call.

## 3. Principles (binding on every chunk)

- **P1 — `pr merge` stays the only code that merges.** The queue decides
  *when*; it never issues its own merge.
- **P2 — The queue never rewrites a member.** Member branches, heads and
  `verified_sha` pins are untouched; a batch lives on its own branch.
- **P3 — Could-not-check is never green.** An unknown `main` position,
  an unreadable batch status or a failed tree comparison stops landing.
- **P4 — Effects are idempotent and ledger-atomic.** A write claims the
  right to act (`UPDATE … WHERE state = …`); any actor may re-run a due
  step; a repeated step is a no-op.
- **P5 — Wrap, never port.** Git and `gh` are the only writers; no lock,
  floor or removal is re-implemented (design plan P2, 2026-12-29).
- **P6 — The guarantee is verified, not assumed.** After each landing
  the harness compares `main`'s tree with the tree the batch tested.
- **P7 — Nothing new for a stage agent.** Queue work happens in the walk
  after the CI watch; the stage digests do not change.

## 4. Decisions

**D1 — The invariant, and the two ways to satisfy it.** For every
merge into `main` there is a completed green CI run whose tree equals
the tree the merge produces.

- *Direct landing.* The PR's own evidence run — the `pull_request` CI
  run its watch saw green — tested the merge of its head with `main` as
  of the run's start. If nothing has merged into `main` since, the tree
  that lands is that tree. Cost: nothing.
- *Batch landing.* Otherwise the PR cannot land on its own evidence. It
  waits for a batch branch built on the current `main`, whose run tests
  the combination.

"Nothing merged since" is read from GitHub: the evidence run's
`createdAt` against the merged-at times of PRs merged into `main`. The
equivalence "no merge → `main` unmoved" holds under the ruleset, which
admits changes to `main` only by PR merge; the landing guards and P6's
tree check are the belt to that brace.

**D2 — The evidence carrier is a batch pull request.** The strategy plan
left two ways. *Reported contexts* — writing the required contexts onto
each member's head through the Checks API — existed to satisfy a strict
ruleset; under the non-strict ruleset members already satisfy GitHub,
so it buys nothing and adds a check-run writer. *A batch PR* needs no
new trigger: the required checks are real Actions runs on that PR, the
UI shows the members and the checks, and `pr_wait`, `pr_status` and
`pr merge` apply to it unchanged. Rejected: a workflow triggered on
`queue/**` pushes — it would need a harness-defined green verdict where
the PR form gets GitHub's for free.

**D3 — Members land one by one** (ruling Q1). After a green batch each
member merges through the unchanged `pr_merge(member, verified_sha =
head recorded at enqueue)`, in order. The member keeps its `MERGED`
state, GitHub closes the issues its body links and deletes its branch,
and the member's own walk performs its finish flow exactly as today.

What this costs, stated plainly: the batch tests its tip; the prefixes
`main` passes through between landings are not tested. They are
transient (seconds per member), and D6 verifies every landing against
the batch's tree and stops the sequence on any mismatch.

Rejected: landing the batch PR itself in one rebase-merge. It is atomic
— `main` never holds an untested tree — and it is what the strategy
plan sketched. But the members would then be *closed*, not merged:
their head branches would not be auto-deleted, GitHub would not close
their linked issues, the walk's merge confirmation (which reads the PR
state) and the scheduler's "landed" test (a `MERGED` PR on the branch,
`dispatch/scheduler.py:189-191`) would both need re-keying, and GitHub's
rebase of a multi-member branch becomes the one operation the guarantee
rests on. Q1 offers it as the alternative.

**D4 — Building a batch.** In a scratch worktree `taskboard-WT-queue-<n>`
created through the lifecycle `create` (doctor first, fetch,
`-b queue/<n> … origin/main`, lease minted). For each member in order:
`git fetch origin pull/<n>/head`, then
`git cherry-pick origin/main..<head>` — the range is exactly the
member's own commits because `main`'s newer commits are not ancestors
of its head. A conflict runs `git cherry-pick --abort` and ejects the
member (reason `conflict`); the rest continue. After each member the
builder records the branch tip `T_i`. Then `pr_open` pushes `queue/<n>`
and opens the PR — title `queue: #a, #b → main` (landing order), body
listing the members, their positions and `T_i` — and the scratch
worktree is torn down through the guarded `teardown`. The branch lives
on the remote; later tree checks read it after a fetch.

A member whose branch is not linear (any merge commit in
`origin/main..head`) is refused at enqueue: the project's branches are
linear by law and GitHub's rebase-merge would flatten a merge commit
differently from a cherry-pick.

Nothing is compiled locally: CI is the only test (P5). The build fires
no repository hook — `git cherry-pick` runs neither `pre-commit` nor
`commit-msg`, the only two this repository defines (`.githooks/`) — so
it is a pure-git operation of seconds. The replayed commits exist only
on the batch branch and never land.

**D5 — The evidence run and its gate set** (ruling Q7). The batch PR's
own `pull_request` run, awaited with `pr_wait` unchanged. That waits
for *every* check, so a Rust batch is gated on L1 plus coverage and
deny. Reusing `pr_wait` costs no code and no CI change; coverage runs
in parallel and was not even the longest job in two of #2501's three
runs (fact 6), and its result is an early warning for `main`'s
authority run. Rejected: gating on the required contexts only — it
needs a second, queue-specific green predicate to save about a minute.

**D6 — The landing protocol.** For position *i* = 1 … k, in order:

1. *Admit* (pure, §5): the batch is green, it is this member's turn,
   and `main` is where the batch expects it — for *i* = 1 the SHA equals
   the batch's base; otherwise `main`'s tree equals `tree(T_{i-1})`.
2. *Land*: `pr_merge(member_i, verified_sha = head_i)`. Every existing
   guard applies; `HeadDrifted` refuses a member whose head moved while
   it waited, `MainRed` still stops a landing onto a red `main`.
3. *Verify*: fetch; `main`'s tree must equal `tree(T_i)`. Equal →
   record `landed`, advance the turn. Unequal → `landing_tree_mismatch`:
   stop the sequence, return the remaining members to waiting, and let
   `main`'s post-merge run judge what landed.

A refusal at step 2 is handled as the walk handles it today
(`MergeStateNotClean` re-enters the watch; `Transport` parks). A member
whose turn outlasts `TURN_SECONDS` (300) is *proxy-landed* (below); if
the proxy attempt is refused as well, it is ejected, the sequence stops
after it — the members behind it were tested *with* it — and the rest
are re-batched on the new `main`.

*Proxy landing.* Normally the member's own walk lands it. If the entry
has no walk, or its turn has lasted longer than `TURN_SECONDS`, any
actor may land it through the same `pr_merge` call with the recorded
head. Two actors racing are safe: the second meets `PrNotOpen(MERGED)`.

After the last member: *finalize* — comment on and close the batch PR
(`gh pr close --delete-branch`, the one new `gh` write carrier) and
delete the local `queue/<n>` branch. The batch PR is never merged.

**D7 — A red batch is split into single-member batches** (ruling Q4). A
batch can only go red before anything lands, so nothing is undone: the
members return to waiting **marked singleton** and form singleton
batches in order. A green
singleton lands at once (its evidence is `main` + itself, and `main`
does not move before it lands); a red singleton is a culprit by
definition — a semantic conflict with the current `main` or a flake
that recurs — and is ejected with the failed checks as evidence. With
one runway the singletons are sequential: at most k × 17 min for k
members, against 17 min for a green batch.

Rejected for this version: attributing the culprit from the failing
crate before splitting (it saves the singleton runs but needs a
crate-to-member mapping and is wrong whenever two members touch the
same crate); bisecting (fact 10: red is rare); parallel singleton
runways (several batches in flight multiply CI demand and the landing
protocol's state).

**D8 — Batching policy and the lone PR** (rulings Q3, Q5).

- A PR becomes *ready* when its walk reaches `MERGING`, or when
  `queue add` accepts it.
- An idle queue with one ready PR and an unmoved `main` lands it
  directly (D1).
- Otherwise the idle queue forms a batch from **every** waiting PR not
  marked singleton, in readiness order, capped at `MAX_BATCH = 4`. A
  PR marked singleton forms a batch alone — the first in order — and
  stays a singleton until it lands or is ejected (without the mark, a
  split batch would re-form as the same batch and go red forever).
- Arrivals while a batch is in flight wait for the next batch. They do
  not join: a join rebuilds the branch and restarts the run, and under
  steady arrivals a batch might never finish.
- One batch is in flight at a time.

Rejected: *rebase-on-movement* — when `main` moved, rebase the PR onto
it and re-run on the PR's own branch. It restores the guarantee with far
less machinery, but it is the strict policy's cascade by another name:
a full re-run per moved PR and a rewritten member branch (the SHA churn
that breaks stacked branches). Q3 offers it as the alternative.

**D9 — PR-level CI stays the entry ticket** (ruling Q6). A PR enters
the queue only with its own checks green. Dropping PR runs would halve
CI demand, but it would blind the fast feedback loop, turn every "red
alone" PR into a red *batch* (which then costs a split), and rewrite
the walk's watch-and-fixup flow. Runs per PR under this design: 1 for
the PR, plus 1 per batch — against 1.88 under strict.

**D10 — Queue state lives in the ledger, and there is no owner.** The
strategy plan suggested "a single batch owner among the ≤ 3 concurrent
dispatch walks — the existing lease machinery". Leases are per-worktree
files, advisory to status, and there is no cross-walk lock to borrow.
This design needs none: every waiting walk runs the same step each poll
— *decide* (pure), then *act only if the action is still due* (§5). The
one-time effects are made exclusive by the ledger: forming a batch is
one `BEGIN IMMEDIATE` transaction that inserts the batch and assigns its
members, so a second walk finds the batch already formed and waits.
Crash-safety follows: a walk that dies leaves due work that any other
walk, a resumed walk, or `queue run` performs.

**D11 — The walk's `MERGING` arm gains the queue step.** Before
`_merge`: ensure the entry exists (idempotent), run the due step for the
entry's batch, and act on the decision — land (fall through to the
unchanged `_merge`), or wait (one NOTE, `sleep(QUEUE_POLL_SECONDS)`,
re-loop), bounded by `QUEUE_POLL_LIMIT` into the pending park
(`reason="queue_wait"`, exit 2, resumable). An ejection is a new
forward transition `MERGING --queue_ejected--> FIXUP_RUNNING` with the
outcome `conflict` or `red`: the existing fixup round then takes the
evidence (the batch PR's failed checks, or a rebase task), pushes, and
the walk re-enters the queue with fresh evidence. `fixup_attempts`
bounds it at three, as today.

`dispatch resume` at `MERGING` keeps its first rule — never re-issue a
merge; a merged PR goes to `MERGED` — and otherwise re-enters the arm,
whose step re-evaluates, instead of re-entering the watch.

**D12 — Walk-less entries: `queue add` and `queue run`** (ruling Q8). A
PR the harness did not dispatch — the operator's, an interactive
session's, Dependabot's — enters with `harness queue add <pr>`, which
runs the `pr_merge` guard list as it stands (so a draft, a red PR, a
dirty PR or a red `main` is refused on the spot) plus the linearity
check, and returns the plan at once: `direct`, `batch` or `waiting`.
`harness queue add` returns without landing; `harness queue run`,
started in the background, drives walk-less entries (advance,
proxy-land, sleep) until the queue is empty.
Rejected: a label the queue polls — a poller, label hygiene, and a
refusal discovered only on the next poll instead of at `queue add`.

**D13 — `ci-fix` pull requests bypass the queue** (ruling Q9). They
already bypass `MainRed`; they land directly through `pr_merge` as
today. A batch adds 17 minutes to the one merge that must not wait, and
"tested == landed" has no meaning on a red `main`.

**D14 — Rollout: shadow mode, then forced batches.** `QUEUE_MODE` in
`config.py`: `shadow` computes every decision and logs it as a NOTE
(`dispatch.queue`, with the decision and its facts) but lets the walk
merge as today; `enforce` acts on it. The cutover chunk lands in
`shadow`; a week of notes shows how many landings would have been
direct; the default flips to `enforce` in a one-line follow-up. Because
the batch path is rare in production, `queue add --force-batch` sends a
PR through a batch even when a direct landing would do, to exercise the
path on real PRs.

## 5. The queue model

**Tables** (ledger schema version 3, one migration):

```sql
CREATE TABLE queue_entry (
  pr INTEGER PRIMARY KEY, branch TEXT NOT NULL, head_sha TEXT NOT NULL,
  evidence_run_id INTEGER NOT NULL, evidence_started_at TEXT NOT NULL,
  state TEXT NOT NULL,             -- waiting | batched | landed | ejected | dropped
  batch_id INTEGER, position INTEGER,
  run_id TEXT,                     -- the owning walk, or NULL for a walk-less entry
  attempts INTEGER NOT NULL DEFAULT 0, singleton INTEGER NOT NULL DEFAULT 0,
  eject_reason TEXT, eject_detail TEXT,
  enqueued_at TEXT NOT NULL, updated_at TEXT NOT NULL
);
CREATE TABLE queue_batch (
  batch_id INTEGER PRIMARY KEY, state TEXT NOT NULL,
  -- building | testing | green | landing | split | landed | aborted
  base_sha TEXT NOT NULL, branch TEXT NOT NULL, pr INTEGER, head_sha TEXT,
  tips_json TEXT NOT NULL,         -- position -> T_i, in order
  next_position INTEGER NOT NULL DEFAULT 1, next_since TEXT,
  evidence_run_id INTEGER, note TEXT, claimed_by TEXT,
  created_at TEXT NOT NULL, updated_at TEXT NOT NULL
);
```

**The decisions** (pure functions over a snapshot; no IO):

```python
def decide_entry(entry, snapshot) -> Literal["DIRECT", "FORM_BATCH", "WAIT"]:
    # snapshot: the in-flight batch (or None), the waiting entries, main's merged-since facts
    if entry.state != "waiting" or snapshot.batch_in_flight is not None:
        return "WAIT"
    alone = snapshot.waiting == (entry.pr,)
    if alone and snapshot.nothing_merged_since(entry.evidence_started_at):
        return "DIRECT"
    return "FORM_BATCH"

def admit(entry, batch, snapshot) -> Literal["LAND"] | WaitReason:
    if batch.state != "green":                 return WaitReason("batch_not_green")
    if batch.next_position != entry.position:  return WaitReason("not_my_turn")
    if not snapshot.main_is_where_batch_expects(batch, entry.position):
        return WaitReason("main_moved")          # the batch is stale: rebuild it
    return "LAND"
```

`main_is_where_batch_expects` is D6 step 1: the SHA for position 1,
otherwise a tree comparison with `T_{i-1}`.

**The due step** (idempotent; any actor; each effect claims its right
with one conditional `UPDATE` and re-reads before acting):

| Batch state | Fact | Action | Claim |
|---|---|---|---|
| `building` | not yet claimed | build, push, open (D4) → `testing` | `UPDATE … SET claimed_by = ? WHERE state='building' AND claimed_by IS NULL`; a claim that matches no row means another actor builds |
| `testing` | batch PR green | → `green` | conditional `UPDATE` |
| `testing` | failing, dirty or closed | → `split`; members → `waiting`, marked singleton | one transaction |
| `testing` | a member closed or its head moved | → `split` without it | one transaction |
| `green`/`landing` | last member landed | finalize → `landed` | conditional `UPDATE` |
| any | `queue abort` | → `aborted`; unlanded members → `waiting` | conditional `UPDATE` |

**What `attempts` counts** (clarified 2027-01-02 after the rulings; no
ruled decision changes). `queue_entry.attempts` is the parked-wait
count: each time a batch in `testing` parks — `pr_wait` returned
`PendingTimeout` at its own bound — the count rises by one on every
member, and at three the batch is aborted and its unlanded members
return to `waiting` (§7). The count stays on the entry, so a repeat
offender is visible in `queue status` and its next park aborts at
once; no batch parks more than three times. Ejections are not counted
here — a walk's ejections are bounded by its existing `fixup_attempts`
(D11), and a walk-less ejection is a fact for the operator, shown by
`queue status` and exited 1 by `queue run`.

**Events.** NOTE `dispatch.queue` with `verb` ∈ {`enqueue`, `decide`,
`build`, `evidence`, `admit`, `landed`, `tree_mismatch`, `eject`,
`split`, `finalize`, `park`, `abort`}; refusals through
`log_refusal("queue_add", …)`. No new event kind.

## 6. The CLI surface

| Verb | Does | Writes to | Exit |
|---|---|---|---|
| `queue add <pr> [--force-batch]` | entry guards; insert the entry; report the plan | ledger | 0 accepted · 3 refused (typed guard) · 5 transport |
| `queue status [--batch <id>]` | the in-flight batch with its members in order, the waiting and ejected entries; ledger facts only, no `gh` | — | 0 always (a report never refuses) |
| `queue run [--once]` | drive walk-less entries and due steps until the queue is empty | ledger, the batch branch, the batch PR | 0 drained · 2 parked (bound reached) · 1 an entry was ejected · 3 aborted |
| `queue abort <batch>` | abort the batch; unlanded members return to waiting; close the batch PR | ledger, the batch PR | 0 · 3 refused (no such batch, or already landed) |

Schema strings `harness/queue/{add,status,run,abort}`. `harness status`
gains a `queue` section — *n waiting; batch `<id>` `<state>` i/k* — in
the JSON and in the one-screen summary (the `status_summary_table.txt`
golden is re-pinned in the same commit). `dispatch status` is unchanged:
a waiting walk shows `merging`.

## 7. Failure handling

| Situation | Behaviour |
|---|---|
| No completed green CI run for the PR's head | the entry is refused (`NoEvidenceRun`, exit 3): nothing can vouch for the tree |
| A walk-less PR is a draft, dirty, red, or `main` is red | `queue add` refuses with the `pr_merge` guard's own type, before anything is written |
| `main` moved while a batch was testing | the batch is stale: not landed, rebuilt on the new `main` (one more run); members' own PRs are untouched |
| `main` moved between admit and the merge call | detected by the tree check: `landing_tree_mismatch`; the sequence stops, the rest re-batch; `main`'s post-merge run judges what landed |
| Batch red | split into singletons (D7); a red singleton is ejected with evidence |
| A member conflicts during the build | ejected (`conflict`) before any CI runs; the batch is built without it |
| A member's head moved or its PR closed while queued | the entry is dropped; a batch that contained it is rebuilt |
| A member's walk dies before its turn | after `TURN_SECONDS` another actor proxy-lands it (D6) |
| Every actor dies (the dispatcher session ends) | the batch record and the batch PR persist; `dispatch resume` or `queue run` continues — every step is idempotent |
| The batch run hangs | bounded by the jobs' `timeout-minutes` and `pr_wait`'s own timeout; three parks abort the batch and re-queue its members |
| A flaky test reddens a singleton | ejected like any culprit; the walk's fixup round sees the evidence. No automatic re-run in this version (the flaky-test regime owns flakes) |
| The batch PR cannot be closed at finalize | noted; `queue status` shows the batch `landed` with `finalize_pending`; the next `queue run` retries |
| Transport at any read or write | the parkable class, as everywhere: the row stays, exit 2, resumable |

## 8. Cost model

- **The common merge pays nothing.** A direct landing is today's merge
  plus two reads (the PR's runs, `main`'s recent merges).
- **How often a batch is needed** is the share of PRs whose evidence
  run overlaps another PR's. Fact 9 bounds it from arrivals: 1.2 % of
  PRs within a 15-minute window, 22 % within 30. The true figure sits
  between (an evidence run is about 17 minutes); the shadow week (D14)
  measures it before anything is enforced.
- **A batch costs** one PR run (four jobs, about 17 minutes) and delays
  its members by that long; a red batch costs up to k singleton runs,
  sequential. How often a batch of individually green members turns
  red is not measurable from history (fact 8); every split is a
  `dispatch.queue` NOTE, so the first weeks under `enforce` will say.
- **Against strict**: 1 run per PR plus 1 per batch, against 1.88; no
  member branch is ever rewritten.
- **Operational load**: one `pr_status` child per waiting walk per
  minute (`QUEUE_POLL_SECONDS = 60`), at most three walks.

## 9. Testing strategy

- **Pure cores tested directly** (`decide_entry`, `admit`,
  `main_is_where_batch_expects`, the split rule, the tree arithmetic):
  table-driven, typed outcomes; a `hypothesis` property test that,
  for random interleavings of arrivals and landings, never admits two
  members at once and never admits member *i* before *i−1* landed.
- **The build in real throwaway repositories** (the `git_repo.py` /
  `stack_repo.py` fixture idiom): cherry-pick order equals landing
  order, a conflicting member is ejected with the branch restored, a
  non-linear member is refused, `T_i` is recorded per position.
- **The landing protocol through the World fixture**: the scripted `gh`
  serves the batch PR's status, the merge and the read-backs; asserts on
  typed outcomes, ledger rows, the recorded `pr_merge` argv (exactly the
  member PR and the recorded head — never a batch PR), the tree-check
  verdicts and the parks.
- **Crash and idempotency**: every due step run twice is a no-op; a
  walk dying after each effect leaves a state the next actor completes.
- **CLI routing** for the four verbs: envelopes, schema strings, exit
  codes; the human tables pinned by goldens.
- No network, no wall clock, no real sleep — the suite-wide audit
  already enforces it.

## 10. Safety and security posture

- **New writes, all logged**: `git cherry-pick` (local, scratch worktree
  only); `git push -u origin queue/<n>` and its `--force-with-lease`
  rebuild through the existing `_push_retrying`; `gh pr close
  --delete-branch` on the batch PR only; `git branch -D queue/<n>`
  (local). The queue never pushes to, closes or labels a member PR, and
  never touches `main` or `ci-fix` PRs.
- **The batch branch is recognisable** by the `queue/` prefix; an entry
  whose head branch has it is refused, so a batch can never be enqueued.
- **Scratch worktrees** follow the worktree law: created by the
  lifecycle `create` (doctor first), removed by the guarded `teardown`,
  named `taskboard-WT-queue-<n>`, holding no build artifacts.
- **Stage sessions notice nothing** (P7): no new command a stage agent
  may or must run, so the enforce classifier is unchanged.
- **The harness never** merges a batch PR, force-pushes a member, or
  lands on `main` it could not read.

## 11. Interaction with existing law

- **`MainRed` stays.** It guards every landing, including a queue's;
  with the queue, a red `main` comes only from a non-queue merge, a
  `ci-fix` merge, or a `landing_tree_mismatch`.
- **The `Main CI Triage` workflow stays** as the authority's record.
- **Merge-on-green** (AGENTS.md §8) is restated: a PR merges on its own
  green *and* an unmoved `main`, else as a member of a green batch. The
  "transient state" sentence in the non-strict bullet is replaced.
- **`docs/agent_dispatch.org`**: the dispatcher's merge duty becomes
  "the walks enqueue themselves; run `harness queue run` in the
  background when walk-less entries are waiting".
- **The stage digests do not change.**

## 12. Risks

1. **The batch path is rare, so bugs can hide.** Mitigated by the
   shadow week, `--force-batch` dogfooding on real PRs during rollout,
   and the crash/idempotency tests.
2. **GitHub's `mergeStateStatus` lags after each landing.** The next
   member's `pr_merge` may read `UNKNOWN`; the existing
   `MergeStateNotClean` re-entry handles it at the cost of a short
   watch cycle. `TURN_SECONDS` is sized for it (300 s).
3. **A prefix of the batch is on `main` for seconds untested.** Stated
   in D3; narrowed to the mid-sequence failure case by the tree check;
   Q1's alternative removes it at the bookkeeping cost listed there.
4. **Merges outside the harness** (the GitHub UI) move `main` under a
   batch; the batch rebuilds. They are also the one way to land untested
   — as with every rule in this repository, the guarantee covers
   harness-driven merges.
5. **Sequential singletons after a red batch** can take k × 17 min.
   Rare (fact 10); parallel runways are the later optimisation if it
   ever shows.

## 13. Rulings — answered by the operator on 2027-01-02

The operator accepted the recommendation on every row ("accept
recommendation", Q1–Q9). Each alternative below is therefore the
recorded rejected option, kept for the next reader.

| # | Question | The operator's answer | What it decides, and what it rejected |
|---|---|---|---|
| Q1 | How does a green batch land? | "accept recommendation" — **Members one by one** through `pr merge` (D3): members stay `MERGED`, nothing is re-keyed; prefixes of the batch are on `main` untested for seconds, verified by the tree check. | *Land the batch PR in one merge*: atomic, but members are closed not merged — branches kept, linked issues closed by the harness, the walk's merge confirmation and the scheduler's landed test re-keyed. |
| Q2 | What carries a batch's evidence? | "accept recommendation" — **A batch pull request** `queue/<n>` (D2): GitHub's own required checks, visible, reusable. | *A workflow run on `queue/**` pushes*: no PR noise, but a harness-defined green verdict and a new trigger. |
| Q3 | What happens to a lone PR? | "accept recommendation" — **Direct when `main` is unmoved since its evidence run, a batch of one otherwise** (D1, D8): the guarantee at no cost in the common case. | *Always a batch*: +17 min and one run on every merge. *Lone PRs always direct*: today's rule, skew stays for the common case. *Rebase and re-run on its own branch when `main` moved*: no batch machinery for singletons, but a rewritten branch and a full run per moved PR. |
| Q4 | What happens to a red batch? | "accept recommendation" — **Split into single-member batches** (D7): simple, complete, sequential. | *Attribute the culprit from the failing crate first*: saves singleton runs, wrong when members share a crate. *Bisect*: more machinery for a rare event. |
| Q5 | May a PR join a batch that is already testing? | "accept recommendation" — **No** — it waits for the next batch; at most **4** members per batch (D8). | *Join*: a rebuild and a restart per join; a batch may never finish under steady arrivals. |
| Q6 | Do PRs keep their own CI run? | "accept recommendation" — **Yes — a PR enters the queue only with its own checks green** (D9): fast feedback stays, and a red batch means an interaction, not a PR that was red alone. | *No PR runs, batches only*: about halves CI demand, but every red-alone PR becomes a red batch and the walk's watch-and-fixup flow is rewritten. |
| Q7 | Which checks gate a batch? | "accept recommendation" — **Every check on the batch PR** — L1, coverage, deny — by reusing `pr_wait` (D5): no new code, about a minute. | *The required contexts only*: a queue-specific green predicate. |
| Q8 | How does a PR the harness did not dispatch enter? | "accept recommendation" — **`harness queue add <pr>`, driven by `harness queue run`** in the background (D12). | *A label the queue polls*: convenient, but a poller and label hygiene. |
| Q9 | Do `ci-fix` PRs go through the queue? | "accept recommendation" — **No** — they land directly, as today (D13). | *Through the queue*: +17 min on the merge that must not wait. |

## 14. Implementation slicing (what the dispatch plan chunks)

| Chunk | Covers | Depends on | Size | Days |
|---|---|---|---|---|
| 1. Queue core | schema v3 migration; the row types; `decide_entry`, `admit`, `main_is_where_batch_expects`, the split rule; unit and property tests. No effects. | — | S | 1 |
| 2. Build and evidence | the scratch worktree pair; the cherry-pick build with ejection; `pr_open` of the batch PR; the evidence wait; `queue status`, `queue abort`; goldens | 1 | M | 1.5 |
| 3. Landing | `admit` → `pr_merge`; the tree check; turns, timeouts and proxy landing; finalize; split; `queue run` | 2 | M | 2 |
| 4. Walk and cutover | the `MERGING` arm's queue step and the `queue_ejected` transition; resume at `MERGING`; `queue add`; `harness status`; `QUEUE_MODE=shadow` first; README, AGENTS.md §8, `docs/agent_dispatch.org`; dogfood | 3 | M | 1.5 |

Chunks run in order (3 needs a batch PR to land). The default flips to
`enforce` in a one-line follow-up after the shadow week. A milestone is
the operator's call.

## 15. Deliberately out of scope, and where each lives

- Joining an in-flight batch; parallel singleton runways; culprit
  attribution from the failing crate — §13 Q4, Q5; revisit if the
  shadow week or the first months show batches are common.
- An automatic re-run of a red batch before splitting — the flaky-test
  regime owns flakes; a `queue` knob later if fixup rounds prove costly.
- Stacked PRs through the queue (`BaseNotMain` refuses them) — they
  keep `harness git rebase-stack`.
- A GitHub-UI path that respects the queue — impossible without an
  organization; the guarantee covers harness-driven merges.
- Phase 4's CI timing report and the PR-lane red-rate report — tracked
  on #2500.

## 16. What each landed chunk retires

| Chunk | Law text it makes redundant | The mechanism |
|---|---|---|
| 4 | AGENTS.md §8, non-strict bullet: "This is a transient state: phase 5 of the plan replaces it with the harness merge queue, which restores tested == landed." | The queue step in front of `pr merge`, with the direct-landing rule |
| 4 | `docs/agent_dispatch.org` §2: the dispatcher "merges on green … performs teardown" | The dispatcher enqueues; the walk merges on the queue's admit, then finishes as before |
| 4 | Strategy plan §9 Q1, "what it changes": the queue "restores tested == landed" (a promise) | D1's invariant, verified per landing by the tree check |
