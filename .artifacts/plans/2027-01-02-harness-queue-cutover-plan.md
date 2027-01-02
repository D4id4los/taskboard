# [Plan] Harness Merge Queue — Chunk 4 "Walk integration and cutover"

- **Date**: 2027-01-02
- **Kind**: stage-1 chunk plan (dispatch stage 1; TDD-first; no
  implementation here).
- **Origin**: design round
  `.artifacts/plans/2027-01-02-harness-merge-queue-design-plan.md` §3
  (P1, P4, P7 binding), §4 D1, D8, D10–D14, §5 (the due-step table), §6
  (the CLI surface), §8 (cost), §11 (interaction with existing law),
  §12, §16; dispatch plan
  `.artifacts/plans/2027-01-02-harness-merge-queue-dispatch-plan.md` §1
  and §5 (Covers, non-goals, Acceptance, prompt 4.1's decision list).
- **Issue / branch**: #2508, `dx/harness-queue-cutover`, lane
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-queue-cutover`.
- **Depends on**: chunks 1–3 landed (#2505, #2506, #2507) — the queue
  package's store, decisions, `advance`, the landing doors, `retire_batch_pr`
  and `QueueSeams` are called here, never re-implemented. Names follow the
  three plans; where the landed code differs, the landed names win.
- **Planned by**: the dispatcher's interactive session (the planner
  route is off — #2514, #2515, #2516).
- **Rust**: none; the gate is the harness's own.

## 0. Execution protocol (binding for stages 2 and 3; #2518)

As chunk 1's §0 (#2518): read once, then write at once; one tool call
per turn; files in pieces of at most ~150 lines; the smallest commit of
§11 first; commit after every green step.

**Stage 3 (the reviewer) works the same way** (#2518 hit a reviewer
too): review file by file — read one file, note the findings in a
scratch list under `/var/tmp`, move on; never hold the whole diff in
one deliberation. When the per-file pass is done, fix the findings one
at a time (amend/reword, each commit still standalone), re-run the
gates, and write the report at once. A turn that ends without a tool
call is the failure this protocol avoids.

## 1. Scope

**Lands**: the queue step at the top of the walk's `MERGING` arm — the
idempotent enqueue (the evidence-run lookup and the merges-into-`main`
read as new argv builders with pure parsers), the due step for the
entry's batch, the decision; `QUEUE_MODE = "shadow"` logs every
decision and merges as today, `enforce` acts on it; the forward
transition `MERGING --queue_ejected--> FIXUP_RUNNING` with its fixup
task and the existing `FIXUP_MAX_ATTEMPTS` bound; `dispatch resume` at
`MERGING` re-entering the arm; the completion step after the walk's own
merge (chunk 3's `after_landing` for a batched member);
`harness queue add <pr> [--force-batch]`; the walk-less *waiting*
decision inside `queue run` (the direct landing and the batch
formation for entries without a walk); the `queue` section of
`harness status`; the law edits.

**Does not land**: the flip of `QUEUE_MODE` to `enforce` (the
operator's, after a shadow week); any change to `pr_merge`'s guard
list, argv or exit codes (only the lifting of two private names — D9);
any change to the stage digests or to `dispatch status`; any CI
workflow change; any new `EventKind` (the logstore's); any new
dependency.

## 2. Facts (read on `main` at `268d2b03a`; re-anchor by name)

1. The `MERGING` arm (`dispatch/orchestrator.py:1426-1464`): `_merge`
   with `MainRed`'s bounded wait, `Transport`'s park; `_merge`
   (`:1092-1155`) is the only merge call under `dispatch/` and applies
   `MERGE_CONFIRMED` itself. `READY_FOR_MERGE → MERGING` is
   `MERGE_START` (`:1417-1425`). The loop's counters `conflict_lag`
   and `main_red_polls` are loop-local (`:1266-1267`).
2. The transition table (`dispatch/ledger.py:244-461`): rows are
   `Transition(state, event, next, cite, path, outcome, stage)`;
   `outcome` qualifies a row (`watch_outcome` green/failing/conflict/
   timeout, `:352-382`); `DispatchEventKind` (`:183-202`) has no queue
   member. `FIXUP_RUNNING` (`:1387-1416`) checks
   `fixup_attempts >= FIXUP_MAX_ATTEMPTS` → `FIXUP_EXHAUSTED`, else
   `_fixup_round`; `FIXUP_PUSHED → WATCHING`.
3. `_fixup_task(seams, run)` (`:979-993`) derives the task from the
   PR's own check state (`pr_status`): failures → `bundle`, else
   `rebase`; `_fixup_round` (`:996-1076`) builds the dossier
   (`pr_bundle` or the rebase sentence), increments the attempts,
   spawns the fixer, runs the package gates, pushes
   `--force-with-lease`, re-pins the head.
4. `resume_run` at `MERGING` (`:1718-1733`): `pr_watch_merge`; merged
   → `MERGE_CONFIRMED`, else `_reenter_watching("resume_merge_unconfirmed")`;
   then `_drive_guarded` (`:1747`).
5. `ci_main_runs_argv()` (`gh/runs.py:33-53`) is the run-list read's
   model (`--workflow ci.yml --event push --branch main --limit …
   --json <fields>`); `CiRun` (`:55-74`), `ci_main_push_runs`
   (`:75-89`). The PR's own run is the same workflow on
   `pull_request` events (`--event pull_request --branch <head
   branch>`).
6. `pr_merge`'s snapshot helpers are private: `_evaluate_guards`
   (`pr/merge.py:351-373`) is snapshot + guard list + refusal event,
   without the merge call; `_draft_and_labels_of` (`:240-258`) reads
   `isDraft` and the labels. The guard list `_first_guard`
   (`:302-337`) is byte-unchanged by this chunk.
7. `pull_get(client, ref) -> Pull` (`gh/pulls.py:114`) carries
   `head_ref_name`, `head_ref_oid`, `state`; `member_is_linear`
   (chunk 2, `queue/git.py`) is the linearity read;
   `merged_pulls` does not exist yet.
8. `compose_status_document(…)` (`status.py:116-146`) and
   `status_summary_rows` (`:172-`) build `harness status`; the golden
   is `tests/goldens/status_summary_table.txt` (`tests/test_cli.py`).
9. Chunk 3's doors (as landed, §14): `admit_for_landing(seams, batch_id)
   -> Admission` — ONE kind-tagged record, not a union:
   `kind ∈ {"land", "wait", "stale", "requeued", "already_landed",
   "finalize_due", "stop_due"}` with the optional fields `entry`,
   `proxy`, `wait: Wait | None`, `batch` (the per-kind contract is
   §14's table; `Wait(reason)` carries a `WaitReason`). The plan's
   shorthand below — `Land(entry, proxy)`, `Wait`, `Stale`, `Requeued`,
   `AlreadyLanded(entry)`, `FinalizeDue` — names these kinds.
   `land_member(seams, batch, entry, *, proxy)`,
   `after_landing(seams, batch, entry)`; chunk 2's
   `advance(seams, batch_id)`; chunk 1's `enqueue`, `form_batch`,
   `formation_plan`, `decide_entry`, `get_entry`, `batch_in_flight`,
   `waiting_entries`, `members_of`, `QueueSnapshot`, `MergeEvent`.
10. `QUEUE_MODE = "shadow"` is already a constant (chunk 1, §8) with no
    reader.

## 3. Decisions

**D1 — Module layout.** `gh/runs.py` gains `ci_pull_runs_argv(branch)`
and `ci_pull_runs(client, branch)`; `gh/pulls.py` gains
`merged_pulls_argv(limit)` and `merged_pulls(client)`; `queue/facts.py`
— the pure parsers (`evidence_run_of`, `merge_events_of`,
`window_saturated`) and `read_snapshot(seams) -> QueueSnapshot`;
`queue/walk.py` — the step: `ensure_entry`, `queue_step`,
`complete_landing`, `ejection_outcome`; `queue/add.py` — `queue add`;
`queue/runner.py` (chunk 3's) gains the waiting walk-less decision;
`status.py` gains the queue section; `config.py` reads nothing new
(`QUEUE_MODE` exists); `dispatch/ledger.py` gains the event kind and
the rows; `dispatch/orchestrator.py` gains the arm, the resume change
and `Seams.queue_mode`; `pr/merge.py` gains two public names (D9).

**D2 — The evidence-run lookup.** `gh run list --repo
D4id4los/taskboard --workflow ci.yml --event pull_request --branch
<head branch> --limit 20 --json
databaseId,headSha,status,conclusion,createdAt,event,headBranch`. The
pure `evidence_run_of(runs, head_sha) -> CiRun | None`: the newest run
whose `headSha` equals the head exactly, `status == "completed"` and
`conclusion == "success"`; a run for an older head, one in progress, a
failure or a cancel is not evidence. `None` is the typed
`NoEvidenceRun(Refused)` at the enqueue (design §7 row 1) — nothing is
written. `evidence_run_id = databaseId`, `evidence_started_at =
createdAt` (an aware instant; a naive or unparseable cell is
`Transport`).

**D3 — The merges-into-`main` read.** `gh pr list --repo
D4id4los/taskboard --state merged --base main --limit 100 --json
number,mergedAt,headRefOid`. The pure `merge_events_of(payload) ->
tuple[MergeEvent, …]`: a row without an integer `number` or an aware
`mergedAt` is wire drift (`Transport`). **Saturation reads as moved**
(`window_saturated(merges, limit)`): when the window is full and its
oldest merge is still after the evidence start, `nothing_merged_since`
is fed a merge at the evidence start — a full window inside one
evidence run (100 merges in about 17 minutes) cannot be read as
"nothing merged". `nothing_merged_since` (chunk 1, D12) stays strict
on time.

**D4 — The snapshot.** `read_snapshot(seams)` assembles
`QueueSnapshot(batch=batch_in_flight(conn), waiting=(e.pr for e in
waiting_entries(conn)), merges=merged_pulls(client), main=None)` — the
walk's decision reads no git; `admit`'s `main` read is chunk 3's.

**D5 — The enqueue is idempotent and ride-along.** `ensure_entry(seams,
run) -> QueueEntry`: `get_entry(conn, pr)`; a row that needs nothing
(`waiting`, `batched`, `landed`) is returned as is; otherwise the
facts are read (the evidence run by `run.branch`, D2) and
`enqueue(conn, pr=run.pr, branch=run.branch, head_sha=run.verified_sha,
evidence_run_id=…, evidence_started_at=…, run_id=run.run_id,
singleton=False, clock)` executes `enqueue_rule` (`ACCEPTED`,
`NO_OP`, `REACTIVATED` — an `ejected`/`dropped` row re-activates on a
new head; the same head stays ejected). A `ci-fix` PR is never
enqueued (D13): its labels are read once per step entry through the
lifted `pr_draft_and_labels` (D9) — hmm, one read per poll is waste;
the label check rides the evidence read only when an entry is about to
be created, and an existing entry is trusted until it ends. Recorded:
the `ci-fix` bypass is decided at enqueue time.

**D6 — The step's control flow.** `queue_step(seams, run) ->
StepOutcome`:

| The entry after `ensure_entry` | In `enforce` | In `shadow` |
|---|---|---|
| none (a `ci-fix` PR) | `Proceed` | `Proceed` |
| `waiting` | `read_snapshot`; `decide_entry`: `DIRECT` → `Proceed`; `FORM_BATCH` → `formation_plan` + `form_batch` (when no batch is in flight; `MemberNotWaiting`/a formed batch → re-read, `Wait`) → `Wait("batch_formed")`; `WAIT` → `Wait("queue_wait")` | the decision over a hypothetical entry (no row is written, D7) → NOTE → `Proceed` |
| `batched`, batch `building`/`testing` | `advance(seams, batch_id)`; then `Wait("evidence")` — `advance`'s own `Transport` parks | NOTE → `Proceed` |
| `batched`, batch `green`/`landing` | `admit_for_landing` (§14's record): `kind == "land"` with `entry.pr == run.pr` → `Proceed`; `kind == "land"` for another member → `land_member(…, proxy=admission.proxy)` (the walk is the proxy actor; a `proxy` that is False is NOT this walk's turn — no landing, see §14) then `Wait`; `kind == "wait"` → `Wait(admission.wait.reason)`; `stale`/`requeued` → `Wait("requeued")`; `already_landed` with this run's entry → `complete_landing` → `AlreadyMerged` (another member's → `Wait("stop_due")`, the runner completes it); `finalize_due` → chunk 3's `finalize(seams, admission.batch)` → `Wait`; `stop_due` → `Wait("stop_due")` (the runner completes the stop) | NOTE → `Proceed` |
| `landed` | `AlreadyMerged` | `AlreadyMerged` |
| `ejected` with a build/evidence reason (`conflict`, `non_linear`, `red`, `dirty`) | `Ejected(outcome, reason)` (D8) | `Ejected` |
| `ejected` with a landing-phase reason (`merge_refused`, `draft`, `base_not_main`, `checks_pending`, `checks_failing`, `required_checks_unknown`) | `Fail("queue:<reason>")` — the walk's own merge would have failed the same way | `Fail` |
| `dropped`, or `ejected` with `head_moved*`/`pr_closed` | `ensure_entry` re-reads: a new head re-activates the row (then the row is `waiting`); the same head → `Fail("queue:<reason>")` (`pr_closed` fails as the watch's `pr_closed` does) | same |

**D7 — Shadow writes nothing.** In `shadow` the step assembles the
facts a `waiting` entry would have (the PR, its evidence run when
readable, `waiting = ()`) and logs ONE NOTE per poll with the decision
and its facts (`action="decide"`, `mode="shadow"`, `evidence_run`,
`merges_since`: count); it inserts no `queue_entry` row, forms no
batch, calls no landing door — the walk merges exactly as today. The
shadow week therefore leaves no ledger rows to clean.

**D8 — The ejection transition and its fixup task.**
`DispatchEventKind.QUEUE_EJECTED = "queue_ejected"`; two rows:
`Transition(RunState.MERGING, QUEUE_EJECTED, RunState.FIXUP_RUNNING,
"merge-queue design §4 D11 (an ejection is the queue's red watch:
the fixup round takes its evidence)", outcome="conflict")` and the
same with `outcome="red"`. `ejection_outcome(reason) -> "conflict" |
"red"` is pure: `conflict`, `non_linear` → `conflict`; `red`, `dirty`
→ `red`. The fixup task for a queue ejection does NOT come from
`_fixup_task`'s PR check read (the member's own checks are green):
`_fixup_round` receives the task — `rebase` for `conflict` (the
existing rebase sentence, extended with the ejection's detail), the
`bundle` dossier for `red` with the ejection's evidence (the failed
checks, the batch PR number) prepended to `pr_bundle`'s text. The
dossier addition is a pure function `ejection_brief(entry) -> str`.
The bound is the arm's existing check (`fixup_attempts >=
FIXUP_MAX_ATTEMPTS` → `FIXUP_EXHAUSTED`): a run ejected three times
fails as today. After `FIXUP_PUSHED → WATCHING` the walk re-verifies
and re-enters the step, whose `ensure_entry` re-activates the entry on
the new head.

**D9 — Two private names lifted, nothing else.** `pr/merge.py`:
`_evaluate_guards` → `evaluate_guards` (public; `_evaluate_guards`
kept as a one-line alias? No — a rename, the two internal call sites
updated) and `_draft_and_labels_of` → `pr_draft_and_labels`. The diff
of the file shows renames and nothing else; `_first_guard`'s text is
byte-identical to `origin/main` (the review pastes both).

**D10 — The arm.** At the top of the `MERGING` arm, before `_merge`:

```python
try:
    step = queue_step(seams, run)
except Transport:
    return _park_transport(seams, run_id, touch="queue", attempts=_PARK_ATTEMPTS)
if isinstance(step, Fail):
    _fail(seams, run_id, step.reason); continue
if isinstance(step, Ejected):
    apply_transition(…, DispatchEvent(QUEUE_EJECTED, outcome=step.outcome, reason=step.reason))
    queue_polls = 0
    continue
if step is AlreadyMerged:
    apply_transition(…, DispatchEvent(MERGE_CONFIRMED)); continue
if isinstance(step, Wait) and seams.queue_mode == "enforce":
    queue_polls += 1
    seams.sleeper.sleep(QUEUE_POLL_SECONDS)
    if queue_polls >= QUEUE_POLL_LIMIT:
        return _park_transport(seams, run_id, touch="queue", attempts=queue_polls, reason="queue_wait")
    continue
# Proceed (or shadow): the unchanged _merge block
```

`queue_polls` is loop-local like `conflict_lag`; every non-wait
iteration restarts it. In shadow a `Wait` falls through to `_merge`.

**D11 — After the walk's own merge.** The `MERGED` arm gains, before
`_finish_flow`: `complete_landing(seams, run)` — when the run's entry
is `batched`, chunk 3's `after_landing(seams, batch, entry)` (the tree
check, `landed`, the turn, the finalize when last); its `Transport`
parks at `MERGED` (resumable: the entry is still `batched`, the next
pass repeats it; a `Mismatch` is a NOTE and the finish flow proceeds —
the member's PR did merge). The entry is looked up by `run.pr`.

**D12 — `dispatch resume` at `MERGING`.** The first rule stays: a
merged PR goes to `MERGED`. Otherwise the `_reenter_watching` call is
removed — the row stays at `MERGING` and `_drive_guarded` re-enters
the arm, whose step re-evaluates (`ensure_entry` is idempotent; a
merged PR met `AlreadyMerged`, never a second merge argv).

**D13 — `ci-fix` bypasses the queue** (design D13): at `ensure_entry`,
before a row is created, the PR's labels are read; `ci-fix` present →
no entry, `Proceed` every time (the `MainRed` bypass inside `pr_merge`
is untouched).

**D14 — `queue add <pr> [--force-batch]`** (`queue/add.py`): read
`pull_get` → the `queue/` head-branch refusal `QueueBranchRefused`
(exit 3, before any guard read); `evaluate_guards(client, runner,
script, pr, verified_sha=pull.head_ref_oid, …)` (the merge's own
guard list: a draft, a red PR, a dirty PR or a red `main` refuses with
that guard's type — one `pr_status` child, one draft read, two
`gh api` reads, one run listing); `member_is_linear` →
`NonLinearBranch(Refused)`; the evidence run (D2) → `NoEvidenceRun`;
`enqueue(run_id=None, singleton=force_batch, …)`; the plan over
`read_snapshot` + `decide_entry` → `direct` | `batch` | `waiting`.
Document `harness/queue/add` v1: `{pr, verdict: accepted|no_op|
reactivated, entry_state, plan, batch_id}`. Exits: 0 accepted; 3 each
typed refusal; 2 transport (the package's parkable class — the design
table's "5" is a slip, recorded deviation).

**D15 — The walk-less waiting decision in `queue run`.** Chunk 3's
`run_once`, in its idle branch, now iterates the walk-less waiting
entries (readiness order): `read_snapshot` → `decide_entry`:
`DIRECT` → `direct_landing(seams, entry)` — the decision re-read
immediately before the merge call (`nothing_merged_since` over a fresh
`merged_pulls`; no longer true → the entry stays `waiting`, next poll
forms a batch), then `pr_merge(entry.pr, verified_sha=entry.head_sha)`
through chunk 3's outcome table (`landed` without a batch on merged or
`PrNotOpen(MERGED)`; `MergeStateNotClean` → the entry stays waiting
and re-decides — a moved `main` forms a batch next poll); `FORM_BATCH`
→ `formation_plan` + `form_batch` → the next poll's `advance`; `WAIT`
→ the next entry. A walk-less ejection is reported by exit 1 (chunk 3).

**D16 — `QUEUE_MODE` and the test seam.** `Seams.queue_mode: str =
QUEUE_MODE`; `cli._dispatch_seams` passes `QUEUE_MODE`. A test forces
`enforce` with `replace(world.seams, queue_mode="enforce")`; the
production default is not touched by any test or by this chunk.

**D17 — The `harness status` queue section.** `compose_status_document`
gains `"queue": {"waiting": n, "ejected": n, "batch": {"id", "state",
"landed", "size"} | null}` (`landed` = members in `landed`, `size` =
`len(members)`); the summary row `("queue", "<n> waiting; batch <id>
<state> <landed>/<size>")`, or `("queue", "idle")` when nothing waits
and nothing is in flight. The golden `status_summary_table.txt` is
re-pinned in the same commit. `cli.py` reads the three facts through
the queue store's readers on the dispatch ledger it already opens for
`dispatch status` (no subprocess, no logic in `cli.py` beyond the
call).

**D18 — The law edits** (exact texts; each cites design §11 or §16):

1. `AGENTS.md` §8, merge-on-green bullet — after "the teardown and the
   at-merge issue closures;" insert: "Since the harness merge queue
   (phase 5 of the CI cycle-time plan, #2500) the merge goes through
   its step: a PR lands directly when nothing has merged into `main`
   since its evidence run, otherwise as a member of a tested batch
   branch `queue/<n>` (design:
   `.artifacts/plans/2027-01-02-harness-merge-queue-design-plan.md`);
   `QUEUE_MODE` in `harness/src/harness/config.py` is the operator's
   switch — `shadow` logs every decision and merges as before,
   `enforce` acts on it, and the flip is the operator's after a
   shadow week;"
2. `AGENTS.md` §8, non-strict bullet — replace the last sentence
   ("This is a transient state: … restores tested == landed.") with:
   "Phase 5's harness merge queue restores tested == landed under
   this ruleset — a batch's green run is the evidence for every
   member (the merge-on-green bullet)."
3. `docs/agent_dispatch.org` §2, "The dispatcher owns the CI watch and
   teardown" — append: " The walks enqueue themselves at `merging`
   (the queue step); when `harness queue status` shows walk-less
   entries waiting, the dispatcher runs `harness queue run` in the
   background, and judges an ejection as it judges a red watch (the
   fixup round, bounded at three)."
4. `docs/agent_dispatch.org` §10 — after "the CI watch and the merge
   on green," insert "the queue step before every merge (the merge
   queue, #2500 phase 5),".
5. `harness/README.md` — a "## The merge queue" section after the
   `pr merge` section: the invariant (tested == landed), the four
   verbs with their exits, `QUEUE_MODE` and the shadow week, and the
   operator's flip (text in §9).

`scripts/stage-digest-check.sh` exits 0 before and after; the digests
are byte-unchanged.

**D19 — The existing orchestrator tests keep their `gh` queues (the
queue's reads are standing answers).** Every test that reaches the
`MERGING` arm now passes the queue step, and in `shadow` (the World's
default, D16) the step still READS: the evidence-run lookup (D2) and
the merges-into-`main` read (D3). As queued children they would shift
every merge test's `gh` FIFO by two and break the suite; so the World
answers them as standing facts, never from a queue — the #2526 pattern:
`make_world` registers, on the World's `InterceptRunner`,
`runner.standing(ci_pull_runs_argv(BRANCH), FakeResult(returncode=0,
stdout=b"[]"))` and
`runner.standing(merged_pulls_argv(REPOSITORY_SLUG), … b"[]")`. The
fixture gains `InterceptRunner.standing_lazy(argv, factory)` beside
`standing` (a `_Lazy` resolution at consumption time, as the queues
have) for the tests whose answer must carry the run's head. No existing
orchestrator test's scripted children change and no existing assertion
is edited: the walk merges exactly as today. The queue step's own
tests (`tests/test_queue_walk.py`) OVERRIDE the two standing answers per
test (a successful evidence row for the worktree's head through
`standing_lazy`, merged rows as the test needs) — never by queueing
them. In `shadow` an ABSENT evidence run (`evidence_run_of` → `None`)
is not a refusal: the NOTE records `decision="no_evidence"` and the
step proceeds (D7 — the walk merges as today); `NoEvidenceRun` is
`ensure_entry`'s refusal in `enforce` only (D5). The `dispatch.queue`
NOTEs the step logs in shadow are additive: the existing tests that
count NOTEs by verb (`dispatch.main_red`, `dispatch.park`, …) are
unaffected because the verb is new.

**§0 addition for step 2.** The queue step (RED→GREEN step 2, D6) is
written in three green pieces, each committed on its own when its tests
pass: (a) `ensure_entry` with the two reads and its tests; (b) the
shadow decision (D7, D19) with `test_shadow_logs_the_decision_and_writes_no_row`
and the unchanged existing suite; (c) the `enforce` branches of D6's
table with their tests. Never hold the whole table in one request: the
first implementer session on this chunk ended its turn empty at exactly
that deliberation (#2518; the read→write transition).

## 4. The gh children (every one a list)

| Purpose | argv | Exit ≠ 0 |
|---|---|---|
| the PR's runs | `gh run list --repo D4id4los/taskboard --workflow ci.yml --event pull_request --branch <branch> --limit 20 --json databaseId,headSha,status,conclusion,createdAt,event,headBranch` | `Transport` (the client's retry) |
| merges into main | `gh pr list --repo D4id4los/taskboard --state merged --base main --limit 100 --json number,mergedAt,headRefOid` | `Transport` |

## 5. The pure functions (`queue/facts.py`, `queue/walk.py`)

```python
def evidence_run_of(runs: Sequence[CiRun], head_sha: str) -> CiRun | None
def merge_events_of(payload: object) -> tuple[MergeEvent, ...]
def window_saturated(merges: Sequence[MergeEvent], limit: int) -> bool
def ejection_outcome(reason: str) -> Literal["conflict", "red"]
def step_kind(entry: QueueEntry | None) -> Literal["proceed", "decide", "batch", "land", "merged", "ejected", "fail"]
```

## 6. Documents

`harness/queue/add` v1 (D14); `harness status`'s `queue` section (D17);
the NOTE `dispatch.queue` gains `action="decide"` with `mode`,
`decision`, `evidence_run`, `merges_since`, `batch_id`.

## 7. The new errors (`queue/errors.py`)

`NoEvidenceRun(Refused)` (detail: pr, head), `QueueBranchRefused(Refused)`
(detail: branch), `NonLinearBranch(Refused)` (detail: pr).

## 8. Test catalogue (typed assertions; no network; real git only in throwaway repositories)

**`tests/test_gh_queue_reads.py`**
- `test_evidence_run_of_requires_success_for_the_exact_head` — a
  success for an older head, an in-progress run, a failure and a
  success for the head: the head's run and only that one.
- `test_evidence_run_of_none_when_nothing_qualifies`.
- `test_merge_events_of_parses_and_refuses_drift`.
- `test_window_saturated_reads_as_moved`.
- `test_ci_pull_runs_argv_and_merged_pulls_argv_are_pinned`.

**`tests/test_queue_walk.py`** (the World; `replace(world.seams,
queue_mode=…)`; the queue's `gh` reads scripted like the merge's)
- `test_ensure_entry_enqueues_once_with_the_walk_as_owner`.
- `test_ensure_entry_reactivates_an_ejected_entry_on_a_new_head_only`.
- `test_ensure_entry_refuses_without_an_evidence_run` (`_fail`, no row).
- `test_ci_fix_pr_is_never_enqueued`.
- `test_shadow_logs_the_decision_and_writes_no_row` — the walk merges
  as today (`_merge_argv_count == 1`), one `dispatch.queue` NOTE per
  poll with `mode == "shadow"`, `queue_entry` empty.
- `test_enforce_direct_proceeds_to_the_merge`.
- `test_enforce_wait_never_reaches_merge_and_parks_queue_wait` — exit 2,
  the row at `MERGING`, zero merge argv.
- `test_enforce_forms_the_batch_and_waits` — one `queue_batch` row,
  the entry `batched`.
- `test_enforce_lands_when_it_is_my_turn` — batch `green`, position 1:
  the merge argv names the member; `complete_landing` advanced the turn.
- `test_enforce_proxy_lands_a_stale_turn_holder`.
- `test_already_merged_by_a_proxy_transitions_without_a_merge_argv`.
- `test_queue_ejected_conflict_moves_to_fixup_running_with_the_rebase_task`.
- `test_queue_ejected_red_moves_to_fixup_running_with_the_bundle_task`.
- `test_fixup_exhaustion_counts_queue_ejections` — three ejections →
  `FIXUP_EXHAUSTED` → `failed`.
- `test_ejected_head_moved_fails_the_run`.
- `test_resume_at_merging_merged_goes_to_merged_without_a_merge`.
- `test_resume_at_merging_unmerged_reenters_the_arm`.
- `test_transition_table_carries_the_queue_ejected_rows`
  (`tests/test_dispatch_ledger.py`).
- `test_pr_merge_guard_list_is_byte_identical` — `_first_guard`'s
  source (`inspect.getsource`) equals `origin/main`'s (read through
  `git show`), a structural pin against a second copy of a guard.

**`tests/test_queue_add.py`**
- `test_queue_add_refuses_each_merge_guard_with_its_own_type`
  (parametrized over the guard fixtures of `test_pr_merge.py`).
- `test_queue_add_refuses_a_queue_head_branch`,
  `…_a_non_linear_branch`, `…_without_an_evidence_run`.
- `test_queue_add_reports_direct_batch_and_waiting`.
- `test_queue_add_force_batch_reports_batch_when_direct_was_possible`.
- `test_queue_add_writes_the_entry_without_a_walk`.

**`tests/test_queue_runner.py`** (chunk 3's file, extended)
- `test_run_once_direct_lands_a_lone_walk_less_entry`,
  `test_run_once_direct_redecides_when_main_moved`,
  `test_run_once_forms_a_batch_for_walk_less_entries`.

**`tests/test_cli.py`** (existing) — `test_status_queue_section_and_golden`.

## 9. The README section (verbatim)

> ## The merge queue
>
> Under the non-strict ruleset a pull request merges on its own green
> when nothing has merged into `main` since its evidence run; otherwise
> it waits for a batch branch `queue/<n>` whose green run tests the
> combination, and lands as its member — tested == landed, without
> re-running a PR because another PR merged. The walk's `merging` state
> runs the queue step; `harness queue status` shows the queue;
> `harness queue add <pr> [--force-batch]` enters a PR the harness did
> not dispatch; `harness queue run [--once]` drives walk-less entries
> (0 drained · 2 parked · 1 an entry was ejected · 3 aborted);
> `harness queue abort <batch>` stops a batch. `QUEUE_MODE`
> (`harness/src/harness/config.py`) is the operator's switch: `shadow`
> logs every decision and merges as before; `enforce` acts on it.

## 10. Acceptance mapping (dispatch plan §5 → here)

| Acceptance | Pinned by |
|---|---|
| shadow: the merge happens whatever the decision; one NOTE with facts | `test_shadow_logs_the_decision_and_writes_no_row` |
| enforce: a wait never reaches `_merge`; direct and a landing turn do | `test_enforce_wait_never_reaches_merge_and_parks_queue_wait`, `test_enforce_direct_proceeds_to_the_merge`, `test_enforce_lands_when_it_is_my_turn` |
| the park: `queue_wait`, exit 2, row at `MERGING`; resume re-enters, never re-issues a merged merge | `…_resume_at_merging_…` |
| an ejection → `FIXUP_RUNNING` with its outcome, counted on `fixup_attempts` | the two `queue_ejected` tests, `test_fixup_exhaustion_counts_queue_ejections` |
| `queue add` refuses each guard typed, non-linear, `queue/` head; reports direct/batch/waiting; `--force-batch` | `tests/test_queue_add.py` |
| the evidence run: success for exactly the head; nothing-merged strict on time | `test_evidence_run_of_…`, chunk 1's `nothing_merged_since` tests |
| the law edits exactly as listed; digests unchanged | the review's `git diff` evidence; `scripts/stage-digest-check.sh` |
| the status golden re-pinned in the same commit | `test_status_queue_section_and_golden` |

## 11. RED→GREEN order

1. `feat(harness): the queue's gh reads — the evidence run and the merges into main (#2508)`
2. `feat(harness): the queue step at the walk's merging arm — enqueue and decision, both modes (#2508)`
3. `feat(harness): the queue step — batches, landing turns, the park and the resume change (#2508)`
4. `feat(harness): the queue_ejected transition and its fixup task (#2508)`
5. `feat(harness): queue add — the guard list, the refusals, the plan (#2508)`
   (with the two lifted names in `pr/merge.py`)
6. `feat(harness): queue run drives waiting walk-less entries (#2508)`
7. `feat(harness): harness status gains the queue section (#2508)` (the golden in the same commit)
8. `docs(harness): the merge queue in the law — AGENTS.md, agent_dispatch.org, the README (#2508)`

## 12. Risks

- **Shadow week noise**: one NOTE per poll per waiting walk (≤ 3
  walks, one per minute) — bounded by `QUEUE_POLL_LIMIT`.
- **The evidence read by head SHA** misses a run GitHub re-ran on the
  same head (two runs, one green, one not): the newest green one is
  taken — correct (a later failed re-run would fail the PR's own checks
  first).
- **The step's `advance` blocks the walk for the batch's evidence run**
  (≤ 90 min) — the same wait the walk's own watch performs; a park is
  resumable.

## 13. Out of scope

The flip to `enforce`; culprit attribution; parallel singleton runways;
joining an in-flight batch; stacked PRs through the queue (design §15);
turning `Admission` into a union (#2536 — a refactor of landed code,
its own chunk if the operator wants it).

## 14. Verification against the landed chunk 3 (2027-01-02, before stage 2)

Chunk 3 landed as PR #2537 (lane head `bf8f3cd92`, tree identical to
`main`). Every name this plan borrows exists as written —
`admit_for_landing`, `land_member`, `after_landing`, `finalize`,
`fetch_queue_refs`, `read_main_position`, `landing_tree_matches`,
`expected_tree`, `run_once(seams, *, actor) -> PollOutcome`,
`run_queue(seams, *, once, actor) -> RunOutcome`, `RunExit`,
`render_finalize_comment`, `TURN_SECONDS` (`config.py:148`),
`QUEUE_POLL_SECONDS`/`QUEUE_POLL_LIMIT` (`:140`, `:144`), `QUEUE_MODE`
(`:158`) — with ONE difference from chunk 3's plan that this plan had
inherited: `Admission` is a single kind-tagged record, not a union of
dataclasses (#2536). The landed shape wins:

| `kind` | fields set | meaning for the walk |
|---|---|---|
| `land` | `entry`, `proxy`, `batch` | the turn holder is `entry`; `proxy` says any actor may land it (D5's `proxy_rule`: a walk-less entry, or a turn older than `TURN_SECONDS`) |
| `wait` | `wait`, `batch` | `wait.reason` is the typed refusal (`BATCH_NOT_GREEN`, `NOT_MY_TURN`, `MAIN_MOVED`, `MAIN_UNKNOWN`) |
| `stale`, `requeued` | `batch` | D13's two `main_moved` shapes: the entry is back in `waiting` (a new batch forms) — `Wait("requeued")` |
| `already_landed` | `entry`, `batch` | the entry at `next_position` is `landed` and the turn was not advanced: a crash between `mark_landed` and `advance_turn` |
| `finalize_due` | `batch` | no entry at `next_position`: the last member landed, finalize is due |
| `stop_due` | `entry`, `batch` | the entry at `next_position` is `ejected`: a crash between the ejection and the stop's abort |

Narrow on `kind` and read only the fields the row names (mypy narrows
`Optional` through a local `assert admission.entry is not None` or an
early `continue` — the runner's own spelling in `queue/runner.py`
`_from_admission` is the model). **`land` is this walk's turn only when
`admission.entry.pr == run.pr`**; a `land` verdict for another member
reaches this walk only as a proxy (the turn older than `TURN_SECONDS`,
D5): the walk lands it through `land_member(…, proxy=True)` and waits;
a `proxy` that is False for another member's entry is not this walk's
call — `Wait("not_my_turn")`, never a landing. `PollOutcome`'s members
(`Advanced | Landed | Mismatch | Ejected | Aborted | Finalized |
FinalizePending | Lag | RedWait | Unconfirmed | Parked | Idle`) are the
runner's vocabulary; this chunk's `StepOutcome` keeps its own names and
translates at the `run_once`/`admit_for_landing` doors only.

**Chunk 3's own §15 (stage-3 amendments, landed with PR #2537) is
binding here** — read it first; the five that touch this chunk:

- `pr_merge` *returns* `MergeOutcome(merged=False)` when the
  confirmation watch reads the member PR `CLOSED` (nothing is raised).
  The walk's `MERGING` arm keeps failing the run as `merge_unconfirmed`
  for that fact; the queue's ejection row is the same fact read by the
  landing actor. Do not "fix" either side into the other's shape.
- `stop_due` is completed by the public `finish_stop(seams, batch,
  entry)` — the runner routes it; the walk only waits for it.
- Every stop finalizes the dead batch through `finalize_stopped(…)`
  and the shared `close_batch_pr` (`queue/retire.py`): a failed close
  marks `finalize_pending` and the next poll retries. `queue abort`
  comments on the PR through the same function (D17's last sentence).
- The first turn's clock starts at green (`_mark_green` stamps
  `next_since`), so a walk-driven first member IS proxy-due once the
  turn is older than `TURN_SECONDS` — D5's proxy rule below applies to
  it; a dead walk no longer stalls the batch.
- `run_once`'s polls are terminal (drained — only with nothing in
  flight —, ejected, aborted, an unconfirmed merge parked), progress,
  or a wait of four classes (`lag`, `red`, `check`, `held`), each
  counting toward `QUEUE_POLL_LIMIT`; `--once` maps a wait to `parked`
  exit 2; `Ejected` carries the member's `pr`; a tree mismatch reports
  `aborted` exit 3 with reason `landing_tree_mismatch`. D15 below
  extends the idle branch of that loop and must keep these classes.
