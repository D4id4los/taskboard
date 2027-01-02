# [Plan] Harness Merge Queue — Chunk 2 "Batch build and evidence"

- **Date**: 2027-01-02
- **Kind**: stage-1 chunk plan (dispatch stage 1; TDD-first; no
  implementation here).
- **Origin**: design round
  `.artifacts/plans/2027-01-02-harness-merge-queue-design-plan.md` §3
  (P1–P7, binding), §4 D2, D4, D5, D7, §5 (the due-step table and what
  `attempts` counts), §6 (the CLI surface and exit codes), §7 (failure
  handling), §9, §10 (safety), §12 risks 1 and 4, §13; dispatch plan
  `.artifacts/plans/2027-01-02-harness-merge-queue-dispatch-plan.md` §1
  and §3 (Covers, non-goals, Acceptance, prompt 2.1's decision list).
- **Issue / branch**: #2506, `dx/harness-queue-build`, lane
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-queue-build`.
- **Depends on**: chunk 1 (#2505) landed — its store and decision
  functions are called here, never re-implemented. Names below follow
  chunk 1's plan (`.artifacts/plans/2027-01-02-harness-queue-core-plan.md`
  §6–§7); where the landed code differs, the landed names win and this
  plan is corrected before stage 2 starts.
- **Planned by**: the dispatcher's interactive session (the planner
  route is off — #2514, #2515, #2516).
- **Rust**: none; the gate is the harness's own.

## 0. Execution protocol (binding for stages 2 and 3; #2518)

Stage agents on this chain died at the transition from reading to
writing (a request whose reasoning ran to the provider's output cap,
`--variant high` and `medium` alike); the protocol below — proven on
chunk 1's implementer — keeps every request small:

1. **Read, then write at once.** After reading §2–§10 once, start
   commit 1 of §11 immediately. The plan *is* the deliberation.
2. **Small steps, one tool call per turn.** Write a file in pieces of
   at most ~150 lines; never compose a whole module inside one request.
3. **Commit after every green step**, before any longer command.
4. If a turn ends without a tool call, the next turn starts with the
   next concrete write.

**Stage 3 (the reviewer) works the same way** (#2518 hit a reviewer
too): review file by file — read one file, note the findings in a
scratch list under `/var/tmp`, move on; never hold the whole diff in
one deliberation. When the per-file pass is done, fix the findings one
at a time (amend/reword, each commit still standalone), re-run the
gates, and write the report at once. A turn that ends without a tool
call is the failure this protocol avoids.

## 1. Scope

**Lands**: the build of a batch branch in a scratch worktree (cherry-pick
in landing order, drift and non-linearity refusals, conflict ejection,
the per-position trees, the rebuild onto a newer `main`); the batch pull
request through `pr_open`; the guarded teardown of the scratch lane; the
evidence wait on the batch PR with `pr_wait` unchanged and its outcome
table; `advance` for `building` and `testing`; `harness queue status`;
`harness queue abort <batch>` and its one new `gh` write carrier.

**Does not land**: any landing — `pr_merge` is not called and
`pr/merge.py` is byte-unchanged; any change to the walk
(`dispatch/orchestrator.py` untouched); `queue add`; `queue run`; any new
event kind; any change to `harness status`; any new dependency.

## 2. Facts (read on `main` at `268d2b03a`)

1. `pr_open(client, runner, worktree, *, title, body_path, draft,
   push_mode="push") -> ExistingPr | OpenedPr`: detects an open PR for
   the head first and returns it **without pushing**; otherwise pushes
   `-u`, creates, reads back (`harness/src/harness/pr/open.py:236-268`).
   The body rides `--body-file` (`pr_create_argv`, `gh/pulls.py`).
2. The push spelling and its retry: `_push_argv(worktree, branch, *,
   force_lease)` (`:140-147`) and `_push_retrying(runner, argv, *,
   store, clock, sleeper) -> RunResult` (`:167-`), with `push_mode_of`
   deciding the lease from the remote-tracking ref (`:148-165`); the
   public `push_branch(runner, worktree, branch, *, force_lease, store,
   clock, sleeper)` (`:204-`) wraps them — the orchestrator's fixup
   push already calls it (`dispatch/orchestrator.py:1045`).
3. `render_pr_body` loads `templates/pr/body.md` through `_load`
   (`pr/open.py:51-73`); the orchestrator writes the body to
   `seams.home / "runs" / run.run_id / "pr-body.md"`
   (`dispatch/orchestrator.py:666-668`).
4. `pr_wait(runner, script, pr, *, timeout_minutes=90,
   interval_seconds=30, store, clock, sleeper, policy=None) -> Green |
   Failing(checks) | BehindOrDirty(merge_state) | PendingTimeout |
   PrClosed` (`pr/watch.py:387-450`); the child `scripts/pr-watch.sh`
   exits 1 when a check failed, 2 while checks are pending, 3 when no
   check failed and `mergeStateStatus` is `BEHIND` or `DIRTY`, 5 on a
   conflict, 6 on a lookup failure (`scripts/pr-watch.sh:24-33, 51,
   269-274, 347`); its `wait` stops early on `DIRTY`, never on `BEHIND`.
5. Writing git children log an intent event before and an outcome event
   after: `log_script_intent(store, clock, *, argv, subcommand)` and
   `log_script_outcome(…, returncode=…)` (`pr/watch.py:41-62`); the
   `git -C <worktree> …` spelling is `_git(worktree, *args)`
   (`git/stack.py:56-58`); the abort path verifies the branch is back at
   its pre-state (`_abort_to_pre_state`, `git/stack.py:191-205`).
6. `create(main_checkout, branch, *, parent, runner, leases_home, clock,
   store, scratch_dir, run_id=None, stage=None, resume=False,
   target_env=None) -> WorktreeCreated`: the doctor first, a fetch, the
   branch-exists refusal unless `resume`, `git worktree add -b <branch>
   <path> origin/main` (or `<path> <branch>` under `resume`), a minted
   lease (`worktrees/lifecycle.py:343-423`). The lane path is
   `<parent>/taskboard-WT-<slug>`.
7. `teardown(main_checkout, path, *, parent, runner, leases_home,
   proc_root, store, clock, run_id=None, force=False, reason=None,
   delete_branch=False, pr=None)` evaluates five guards twice
   (`not_main_branch`, `path_under_parent`, `no_live_lease`,
   `clean_tree`, `nothing_unpushed` — `lifecycle.py:150-165`) and removes
   through `git -C <main checkout> worktree remove --force <path>`
   (`:274-341`). A live lease refuses — the orchestrator releases its
   own ticket first (`_release_own_lease`, `orchestrator.py:1204-1230`,
   which unlinks `lease_path(home, slug)`); `leases.py` has no release
   function of its own (`mint_lease` `:77-98`, `lease_path` `:46-50`).
8. `GhClient.call_ok(argv, *, write)` is the no-output write carrier
   (`gh/client.py:229-233`); `gh/pulls.py` carries no close verb
   (`:31-183`); `REPOSITORY_SLUG` is `config.py:20`.
9. The CLI is a declarative `VerbSpec` table — `("pr", "open")` at
   `cli.py:1873-1884` — with no logic and no subprocess in `cli.py`;
   the human tables are pinned by goldens under `tests/goldens/`
   (`tests/test_cli.py:16, 215, 266`).
10. Test idioms: a repository pair with a local-path `origin`
    (`make_repo_pair(tmp_path, *, doctor_exit=0) -> (upstream, main)`,
    `tests/fixtures/git_repo.py:93-131`), `add_worktree`
    (`:140-145`); the `InterceptRunner` scripts `gh`/`bash`/`uv`
    children by prefix and refuses an unscripted `gh` loudly
    (`tests/fixtures/intercept.py:48-91`); `pr_list_json` /
    `pr_list_row` build the PR listing (`tests/fixtures/gh_json.py:292-299`).
11. `git cherry-pick` runs neither `pre-commit` nor `commit-msg` (design
    D4) — the build fires no hook and no cargo.

## 3. Decisions

**D1 — Module layout** (all under `harness/src/harness/queue/`):

- `git.py` — every argv builder (pure) and the three git effects that
  need a worktree (fetch-and-read a member head, pick a member, reset).
- `build.py` — the build procedure: scratch lane → members → push and
  open → teardown → the ledger write.
- `advance.py` — the due step for `building` and `testing`.
- `retire.py` — closes a dead batch's PR and deletes its local branch
  (`retire_batch_pr`): the split path, `queue abort`, and (chunk 3) the
  finalize and the landing-phase stops call the same function.
- `body.py` + `templates/queue/body.md` — the batch PR's body.
- `report.py` — `queue status`'s document and table rows.
- `abort.py` — `queue abort`.
- `gh/pulls.py` gains `pr_close_argv`; `worktrees/leases.py` gains
  `release_lease`.

**D2 — A member's head is fetched into a private ref.**
`git -C <main> fetch --quiet origin +refs/pull/<pr>/head:refs/harness/pull/<pr>`,
then `git -C <main> rev-parse --verify --quiet refs/harness/pull/<pr>`.
`refs/harness/*` is the harness's own namespace: never pushed, never a
branch, deterministic to read (no `FETCH_HEAD` parsing). The scratch
lane shares the main checkout's object store, so the fetch in the main
checkout serves the lane. A nonzero exit of either child is `Tooling`.

**D3 — Drift at build time drops the member before anything is picked.**
The fetched tip differs from the entry's recorded `head_sha` → the entry
becomes `dropped` (`eject_detail "head_moved_at_build"`, a NOTE
`dispatch.queue`/`eject`) and the build continues without it; no CI has
run, so this *is* the "rebuilt without it" of design §7. (The member's
own walk re-enqueues on its new head — chunk 4, `enqueue_rule`
`REACTIVATED`.)

**D4 — A non-linear member is ejected at build time** (`eject_reason
"non_linear"`): `git -C <main> rev-list --merges --count
origin/main..<head>` printing a positive integer. The design places this
refusal at enqueue (chunk 4); the build repeats it as the belt.

**D5 — The pick and its conflict.** For each remaining member in
position order: `git -C <scratch> cherry-pick origin/main..<head>`; the
position's TREE `git -C <scratch> rev-parse HEAD^{tree}` recorded as
`tips[i-1]` (D17). A nonzero exit of
any kind is a conflict for this member: `git -C <scratch> cherry-pick
--abort`, verify `HEAD ==` the pre-pick tip (else `Tooling`, the
`_abort_to_pre_state` law), the entry → `ejected` (`"conflict"`), the
build continues with the next member. Each writing child is wrapped in
`log_script_intent` / `log_script_outcome` (`subcommand`:
`queue-fetch`, `queue-cherry-pick`, `queue-cherry-pick-abort`,
`queue-reset`, `queue-push`).

**D6 — The scratch lane** is created through `lifecycle.create(main,
"queue/<batch_id>", parent=main.parent, run_id="queue-<batch_id>",
stage=0, …)` — the doctor first, the fetch, the lease — and is torn
down after the push through the guarded `teardown`, preceded by the new
public `release_lease(home, slug)` (the orchestrator's private
`_release_own_lease` also logs an event and resolves the slug; it is
left untouched in this chunk — the walk is not edited — and may
delegate to the public function in a later refactor). The local branch
`queue/<batch_id>` outlives the lane: finalize (chunk 3) and `queue
abort` delete it.

**D7 — The rebuild** of a stale batch re-uses the batch id and branch:
`create(…, resume=True)` re-adds the lane on the existing branch,
`git -C <scratch> reset --hard origin/main` (a writing child, logged)
brings it to the new `main`, the members are picked again (drops and
conflicts as above), the push is `--force-with-lease` through the
existing public `push_branch(…, force_lease=True)` of `pr/open.py` —
because `pr_open` returns `ExistingPr` without pushing when the batch
PR already exists.

**D8 — The batch PR.** Title `queue: #a, #b → main` (the members in
landing order). Body from `templates/queue/body.md` (§9), written to
`<home>/runs/queue-<batch_id>/batch-body.md`, passed as `body_path`;
`pr_open(client, runner, scratch, title=…, body_path=…, draft=False)`.
No `Closes` line — the batch PR must never close an issue.

**D9 — The evidence wait** is `pr_wait` with its own defaults (90 min,
30 s) on the batch PR; its outcome table is §7. `PendingTimeout` is a
park: `record_park` first, then the actor parks.

**D10 — `evidence_run_id` stays NULL in this chunk.** `pr_wait` returns
no run id; the evidence-run lookup is chunk 4's argv builder, which
also fills the batch's column. The `dispatch.queue`/`evidence` NOTE
carries the PR number.

**D11 — `advance(batch_id)`** (§8) decides from a fresh read, claims
with the chunk-1 conditional writes, and acts only after a won claim; a
lost claim is `NotMine` and touches nothing.

**D12 — `queue status`** reads the ledger only — no `gh`, no git child.
JSON `harness/queue/status` v1: `{in_flight, waiting, ejected}`; the
human table is pinned by `tests/goldens/queue_status_table.txt`; exit 0
always.

**D13 — `queue abort <batch>`**: a batch outside `BATCH_TERMINAL` →
`abort_batch` (chunk 1); then `retire_batch_pr(seams, batch)` — the
one new write carrier `["gh", "pr", "close", str(pr), "--repo",
REPOSITORY_SLUG, "--delete-branch"]` through `call_ok(…, write=True)`
when the batch has a PR and it is still open (its lifecycle state read
first through `pull_get`; no comment in this chunk — the closing
comment is chunk 3's finalize template), then the local branch
`queue/<batch_id>` deleted with `git -C <main> branch -D` — only when
the name starts with `QUEUE_BRANCH_PREFIX` (a `Usage` refusal otherwise,
before any child). A close that fails transport-wise is a NOTE
(`retire_refused`) and the branch delete still runs; the PR then stays
for the operator (`queue status` shows the batch `aborted`). Refusals,
exit 3: `NoSuchBatch`, `BatchNotInFlight`. Success exit 0.

**D14 — Events.** `dispatch.queue` NOTEs through the ledger's
`log_run_event(conn, store, clock, kind=EventKind.NOTE, data={"verb":
"dispatch.queue", "action": …, "batch_id": …, …})` with `run_id=None`
(the queue has no walk of its own); actions in this chunk: `claim`,
`build`, `eject`, `drop`, `push`, `open`, `evidence`, `split`, `park`,
`abort`, `not_mine`. No new `EventKind`.

**D15 — Two actors, one build.** The loser's `claim_build` returns
`False` before it creates anything.

**D17 — `tips` hold TREE ids, not commit SHAs.** Chunk 1's
`main_is_where_batch_expects` compares `main.tree` with `tips[i-2]` —
the design's `tree(T_{i-1})` (GitHub's rebase-merge writes new SHAs, so
only a tree can match). Its plan said "branch tip" and its test
fixtures name the values `tip-1`, which reads as a commit; this chunk,
the first consumer, makes the contract explicit: the builder records
`HEAD^{tree}`, and the docstrings of `QueueBatch.tips` and
`main_is_where_batch_expects` plus the fixture values in
`tests/test_queue_decisions.py` say `tree` (a clarification of chunk 1
riding its first consumer; no behaviour changes).

**D18 — No members left after the drops** (every member drifted or was
non-linear): the batch is aborted with `note "no_members"`, no branch,
no PR.

## 4. The git children (`queue/git.py`; every one a list)

| Purpose | argv | Exit ≠ 0 |
|---|---|---|
| fetch a member's head | `git -C <main> fetch --quiet origin +refs/pull/<pr>/head:refs/harness/pull/<pr>` | `Tooling` |
| read it | `git -C <main> rev-parse --verify --quiet refs/harness/pull/<pr>` | `Tooling` |
| count merge commits | `git -C <main> rev-list --merges --count origin/main..<head>` | `Tooling` |
| pick a member | `git -C <scratch> cherry-pick origin/main..<head>` | conflict (D5) |
| abort the pick | `git -C <scratch> cherry-pick --abort` | `Tooling` |
| read a position's tree | `git -C <scratch> rev-parse HEAD^{tree}` | `Tooling` |
| read the branch head | `git -C <scratch> rev-parse HEAD` | `Tooling` |
| rebuild reset | `git -C <scratch> reset --hard origin/main` | `Tooling` |
| delete the local branch | `git -C <main> branch -D queue/<n>` | `Tooling` |

`fetch_member_head(runner, store, clock, main, pr) -> str`,
`member_is_linear(runner, main, head) -> bool` (a non-integer stdout is
`Tooling`), `pick_member(runner, store, clock, scratch, *, base, head,
pre_tip) -> PickOutcome` (`Picked(tip, tree)` | `Conflict`), `reset_to(
runner, store, clock, scratch, base) -> str`. The builders are pure:
`fetch_argv`, `rev_parse_argv`, `merges_count_argv`, `cherry_pick_argv`,
`cherry_pick_abort_argv`, `branch_delete_argv`.

## 5. The build procedure (`queue/build.py`)

`build_batch(seams, batch) -> BuildOutcome` where `QueueSeams` carries
`main_checkout, runner, client, ledger (conn), store, clock, sleeper,
home, scratch_dir, watch_script`. `BuildOutcome` is `Built(pr, head,
tips, base)` | `Aborted(reason)` | `NotMine` (when the claim is lost
before the first write).

1. `members = members_of(conn, batch_id)`; `claim_build`; lost → `NotMine`.
2. `create` the scratch lane (`resume=batch.pr is not None` — a rebuild
   has a PR and a branch already); on a rebuild `reset_to(origin/main)`.
3. `base = rev-parse origin/main` in the main checkout (the design's
   `base_sha`; the lane was created at it).
4. For each member in position order: fetch the head (D2); drifted →
   drop (D3) and continue; non-linear → eject (D4) and continue; pick
   (D5); conflict → eject and continue; else record `(pr, tree_i)`.
5. No member left → release the lease, teardown, `abort_batch(note=
   "no_members")` → `Aborted`.
6. Push and open: first build → `pr_open` (pushes `-u`); rebuild →
   `push_branch(force_lease=True)`. `head = rev-parse HEAD` of the
   scratch lane before teardown.
7. `release_lease(home, slug)`, `teardown(...)` (guarded twice). A
   teardown refusal is logged (NOTE `teardown_refused`) and does not
   fail the build — the lane is empty of value and the doctor sweeps it.
8. `transition_batch(sources={building}, target=testing,
   patch=BatchPatch(pr=…, head_sha=head, tips=tuple(tips),
   base_sha=…))` — the batch's `base_sha` is rewritten here (D7's newer
   `main`); a lost condition (the batch was aborted meanwhile) → the PR
   is left open, NOTE, `NotMine`.

## 6. The batch PR body (`templates/queue/body.md`)

```markdown
## Batch

Branch `{branch}`, built from `main` at `{base_sha}` for the harness
merge queue. Its green run is the evidence that these pull requests
land together; the members then merge one by one through `harness pr
merge` and this pull request is closed at finalize — never merged.

| position | pull request | head | tree at this position |
|---|---|---|---|
{member_rows}
```

`render_batch_body(*, branch, base_sha, members: Sequence[tuple[int,
str, str]]) -> str` (mechanical substitution, the `render_pr_body`
idiom). Member rows: `| 1 | #2505 | `<head>` | `<tree>` |`.

## 7. The evidence wait and its outcome table

`await_evidence(seams, batch) -> EvidenceOutcome`:

| `pr_wait` returns | Meaning | Ledger write | Evidence outcome |
|---|---|---|---|
| `Green()` | every check passed, state CLEAN | `testing → green` | `Green` |
| `BehindOrDirty("BEHIND")` | every check passed; `main` moved under the run | `testing → green` — the evidence is complete; staleness is `admit`'s `MAIN_MOVED` (chunk 3 rebuilds) | `Green` |
| `BehindOrDirty("DIRTY")` | the batch conflicts with `main` | `red_batch_rule(members)`: one → `eject_red_singleton("dirty", …)`; else `split_batch` | `Split` |
| `Failing(checks)` | a check failed | same rule, reason `"red"`, detail = the failed check names | `Split` |
| `PendingTimeout()` | 90 min without a verdict | `record_park` → `COUNT` (park, exit 2) or `ABORT` | `Parked` / `Aborted` |
| `PrClosed()` | someone closed the batch PR | `abort_batch(note="batch_pr_closed")` | `Aborted` |
| `BehindOrDirty(other)` | a merge state the script never yields | no write; `Tooling` (P3: could-not-check is never green) | — |

Every write is conditional on `testing`; a lost condition → `NotMine`.
Both `Split` rows then call `retire_batch_pr(seams, batch)` — a red
batch's PR is dead the moment its members return to waiting; a close
that fails is a NOTE (`retire_refused`), never a failure of the split
(the members are already waiting; the PR is the operator's to close —
`queue status` shows the batch terminal).

## 8. `advance` (`queue/advance.py`)

`advance(seams, batch_id) -> AdvanceOutcome`:
`Built` | `Green` | `Split` | `Parked` | `Aborted` | `NotMine` |
`NotDue` | `NoBatch`.

- read the batch; `NoBatch` when absent; `NotDue` unless `building` or
  `testing`;
- `building` → `build_batch` (§5) → `Built` (or its `Aborted`/`NotMine`);
- `testing` (a PR recorded) → `await_evidence` (§7);
- `testing` without a PR → `Tooling` (the row cannot be in this shape).

Re-read before act: each step's write names the state it read; the
loser of a race sees `False` and returns `NotMine` without a second
attempt — the next actor's poll performs the step.

## 9. `queue status` and `queue abort`

- `status_document(conn) -> dict` (JSON): `{"in_flight": batch row or
  null, "waiting": [entry rows in readiness order], "ejected": [entry
  rows, newest first]}`; `status_table(doc) -> str` (the golden).
- `abort(seams, batch_id) -> AbortOutcome` per D13; the CLI verb
  `("queue", "abort")` with one positional `batch`; schema
  `harness/queue/abort` v1.

## 10. Test catalogue (typed assertions; no network; real git only in throwaway repositories)

**`tests/test_queue_git.py`** (real repository pairs)
- `test_fetch_member_head_reads_the_private_ref` — the upstream carries
  `refs/pull/7/head`; the SHA equals the pushed tip.
- `test_member_is_linear_accepts_a_linear_branch`, `test_member_is_linear_refuses_a_merge_commit`.
- `test_pick_member_records_the_tip_in_order` — two members, trees `tree_1`,
  `tree_2` (each `HEAD^{tree}` after its pick); `git log --oneline origin/main..T_2` lists member 1's commits
  then member 2's.
- `test_pick_member_conflict_restores_the_pre_pick_tip` — a member
  touching the same line; `Conflict`; `rev-parse HEAD == pre_tip`.
- `test_reset_to_moves_the_branch_to_the_new_base`.

**`tests/test_queue_build.py`** (repository pair, `InterceptRunner`
with scripted `gh`, the ledger file, `EventStore`)
- `test_build_picks_in_landing_order_and_records_every_tip`.
- `test_build_ejects_a_conflicting_member_and_continues`.
- `test_build_drops_a_drifted_member_before_any_pick`.
- `test_build_ejects_a_non_linear_member`.
- `test_build_aborts_when_no_member_remains` — no `gh` child scripted
  and none called (the intercept's loud refusal proves it), batch
  `aborted` with `note "no_members"`.
- `test_build_pushes_only_the_queue_branch_and_opens_the_pr` — the
  recorded `gh` argv: `pr create` with `--body-file`; the push argv
  names `queue/<n>`; no argv contains `--no-verify`, `--force` (bare),
  `--admin`, `--auto`; the upstream's `refs/heads/queue/<n>` equals the
  recorded `head`.
- `test_build_rebuild_pushes_with_force_with_lease` — a batch with a PR
  (second build): the argv carries `--force-with-lease`; no `pr create`.
- `test_build_tears_the_scratch_lane_down_and_releases_the_lease` —
  `git worktree list` lacks the path; the lease file is gone; the local
  branch `queue/<n>` still exists.
- `test_build_fires_no_hook_and_no_cargo` — the upstream carries a
  `pre-commit` hook that writes a sentinel; the sentinel is absent; no
  `uv`/`cargo` child was scripted.
- `test_build_loser_does_nothing` — `claimed_by` set by "other" before
  the call → `NotMine`; no worktree, no `gh` child.

**`tests/test_queue_evidence.py`** (scripted `bash pr-watch.sh wait` /
`status` children through the intercept, as `test_pr_merge` does)
- one test per row of §7: `test_evidence_green`, `…_behind_is_green`,
  `…_dirty_splits`, `…_dirty_batch_of_one_ejects`, `…_failing_splits`,
  `…_failing_batch_of_one_ejects_with_the_failed_checks`,
  `…_pending_timeout_counts_a_park`, `…_pending_timeout_third_park_aborts`,
  `…_closed_aborts`, `…_unknown_merge_state_is_tooling`.
- `test_evidence_loser_after_a_lost_condition_is_not_mine`.
- `test_evidence_split_retires_the_batch_pr` — after `Failing(checks)`
  the recorded `gh` argv carries one `pr close` naming the batch PR and
  no `pr merge`; the local branch is gone.

**`tests/test_queue_advance.py`**
- `test_advance_routes_each_state` — `building` → build, `testing` →
  evidence, `green`/`split`/… → `NotDue`, absent → `NoBatch`.

**`tests/test_queue_cli.py`**
- `test_queue_status_envelope_and_golden` — an empty queue and a full
  one; `out == _GOLDENS / "queue_status_table.txt"`; exit 0 both; no
  `gh`/`git` child was scripted.
- `test_queue_abort_closes_the_pr_once_and_deletes_the_branch` —
  recorded argv; the upstream branch is gone; the local branch is gone.
- `test_queue_abort_refuses_unknown_batch`, `…_refuses_a_terminal_batch`
  — exit 3, the typed kind in the error document, no `gh` child.
- `test_queue_abort_refuses_a_branch_without_the_queue_prefix` — a raw
  row with `branch "main"` → `Usage`, no child.

**`tests/test_leases.py`** — `test_release_lease_removes_and_reports`.

## 11. RED→GREEN order

1. `feat(harness): queue git children — fetch, linearity, pick, reset (#2506)`
2. `feat(harness): queue build — the scratch lane, the picks, the ejections (#2506)`
3. `feat(harness): queue build — push, the batch PR, the teardown (#2506)`
   (with `release_lease`, the body template)
4. `feat(harness): queue evidence wait and its outcome table (#2506)`
5. `feat(harness): queue advance for building and testing (#2506)`
6. `feat(harness): queue status (#2506)` (with the golden, same commit)
7. `feat(harness): queue abort and the gh pr close carrier (#2506)`

## 12. Acceptance mapping (dispatch plan §3 → here)

| Acceptance | Pinned by |
|---|---|
| pick order = landing order, tips recorded, conflicting member ejected with the branch restored | `test_build_picks_in_landing_order_and_records_every_tip`, `test_pick_member_conflict_restores_the_pre_pick_tip`, `test_build_ejects_a_conflicting_member_and_continues` |
| a non-linear member refused before anything is picked | `test_build_ejects_a_non_linear_member` |
| every child an argv list; only `queue/<n>` pushed; no `--no-verify`/bare `--force`/member push | `test_build_pushes_only_the_queue_branch_and_opens_the_pr`, `test_build_rebuild_pushes_with_force_with_lease` (argv assertions) |
| `pr_open` reused; body rides `--body-file` | the recorded `pr create` argv |
| scratch lane gone, lease released, local branch kept | `test_build_tears_the_scratch_lane_down_and_releases_the_lease` |
| the outcome table row by row; a red batch of one ejects; the third park aborts; nothing lands | `tests/test_queue_evidence.py`; `git diff --stat` shows `pr/merge.py` and `orchestrator.py` untouched |
| two actors build once | `test_build_loser_does_nothing`, `test_evidence_loser_after_a_lost_condition_is_not_mine` |
| `queue status` exits 0, matches its golden | `test_queue_status_envelope_and_golden` |
| `queue abort` refuses typed, closes once | `tests/test_queue_cli.py` |

## 13. Risks

- **`pr_open`'s `ExistingPr` path** would skip the push on a rebuild —
  D7 pushes first through `push_branch`.
- **A `--delete-branch` close** also tries the local branch from gh's
  cwd; the harness's own guarded `branch -D` is the deliberate second
  step and tolerates the branch being already gone (exit ≠ 0 → `Tooling`
  only when the branch still exists afterwards — checked with
  `rev-parse --verify`).
- **`BehindOrDirty("BEHIND")` treated as green**: correct under the
  non-strict ruleset (design D1/§11); a strict ruleset would need the
  rebuild here instead — recorded in the plan for the next reader.

## 14. Out of scope

Landing, the tree check, `queue run` — chunk 3 (#2507). The walk's queue
step, `queue add`, `harness status`, `evidence_run_id` — chunk 4
(#2508). The orchestrator's `_release_own_lease` delegating to
`release_lease` — a later refactor (the walk is not edited here).

## 15. Stage-3 amendments (review of the landed chunk, 2027-01-02)

Recorded by the stage-3 review; each supersedes the decision or step
it names. The code is the reference — these notes keep the plan
truthful for chunk 3, which builds on it.

1. **A failed build gives its claim back (design §7, D10).** D5's
   procedure raised after a won claim without releasing it, and
   `claim_build` matches only `claimed_by IS NULL`: one transport
   failure in `pr_open` wedged the batch in `building` — every later
   `advance` was `NotMine` until an operator ran `queue abort`.
   `build_batch` now wraps its claimed effects: on any failure the lane
   is discarded (reset to `origin/main` — the guarded `teardown`
   refuses unpushed commits — then lease released, teardown), the claim
   released through chunk 1's `release_claim`, the error re-raised;
   NOTE actions `release` and `teardown_refused`.
2. **`resume` is keyed on the branch, not on `batch.pr` (D6/D7).** The
   local `queue/<n>` branch outlives a failed attempt, and `create`
   refuses an existing branch unless resuming; `_open_lane` now always
   resumes and always resets to `origin/main`.
3. **The base is the lane's head after that reset (§5 step 3).** The
   second `origin/main` read in the main checkout (`base_sha_of`,
   removed) was a proxy a concurrent fetch could move under the lane.
4. **The push is keyed on the remote, not on `batch.pr` (D7).** The
   ledger is written last (step 8), so after a crash it lags the
   remote; `_push_and_open` reads `push_mode_of` (the ship's
   resume-after-a-crash rule): a diverged remote branch leases its push
   — through `pr_open` itself when no PR exists, through `push_branch`
   when `pr_open` returns the existing PR. The rebuild therefore pays
   `pr_open`'s one detection read.
5. **`queue status` lists the batch's members** (design §6: "the
   in-flight batch with its members in order") — `in_flight.members` in
   position order and one `member` row each; the golden carries the two
   member rows. The ejected-entries SQL moved from `report.py` into the
   store as `ejected_entries` (beside `waiting_entries`).
6. **`Aborted.reason` is the `AbortReason` enum** (`outcomes.py`), and
   the evidence table matches `PrClosed` explicitly (`assert_never`
   closes the union).
7. **A member whose head is already on `main` drops before any pick
   (D3's sibling, `eject_detail "head_on_main"`).** Its pick range is
   empty, and `git cherry-pick` of an empty range fails without a pick
   in progress — D5's abort then failed as `Tooling` and the build
   raised on every retry. Reachable when a queued PR merges outside
   the harness (design §7: the batch rebuilds).
8. **A member that leaves a batch which goes on detaches from it**
   (`eject_entry(..., leave_batch=True)`, the drop's `leave_batch`),
   **and the survivors' positions follow the picked order**
   (`renumber_members`, called before the push). Chunk 1's count-based
   rules (`red_batch_rule`, `eject_red_singleton`'s `len == 1`) read
   `members_of`; with a departed row still attached a de-facto
   singleton split instead of ejecting (an extra run against D7), and
   a departed position 1 left the turn (`next_position`, from 1)
   waiting for ever while `tips` was indexed by picked order. The
   `drop`/`eject` NOTEs keep the batch linkage.

Still open, for the tracker: a builder killed outright (no exception)
holds its claim until an operator aborts — no staleness rule exists;
and a batch that aborts itself (the third park, a closed batch PR)
leaves its PR and local branch with no retirement path, since
`queue abort` refuses terminal batches.
