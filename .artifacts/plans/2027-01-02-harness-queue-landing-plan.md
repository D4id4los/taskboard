# [Plan] Harness Merge Queue — Chunk 3 "Landing"

- **Date**: 2027-01-02
- **Kind**: stage-1 chunk plan (dispatch stage 1; TDD-first; no
  implementation here).
- **Origin**: design round
  `.artifacts/plans/2027-01-02-harness-merge-queue-design-plan.md` §3
  (P1, P3, P4, P6 binding), §4 D3, D6, D7, §5 (the due-step table), §6
  (the CLI surface and exit codes), §7 (failure handling), §9, §10
  (safety), §12 risks 2–4, §13; dispatch plan
  `.artifacts/plans/2027-01-02-harness-merge-queue-dispatch-plan.md` §1
  and §4 (Covers, non-goals, Acceptance, prompt 3.1's decision list).
- **Issue / branch**: #2507, `dx/harness-queue-landing`, lane
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-dx-harness-queue-landing`.
- **Depends on**: chunks 1 (#2505) and 2 (#2506) landed — their store,
  decisions, `advance`, `retire_batch_pr` and `QueueSeams` are called
  here, never re-implemented. Names below follow the two plans
  (`.artifacts/plans/2027-01-02-harness-queue-core-plan.md` §6–§7 and
  `.artifacts/plans/2027-01-02-harness-queue-build-plan.md`); where the
  landed code differs, the landed names win and this plan is corrected
  before stage 2 starts. Also #2521's fix (PR #2526): `pr_wait` and
  `pr_status` take `required: Sequence[str]`, `Green` carries
  `advisory_failed` (D19 here).
- **Planned by**: the dispatcher's interactive session (the planner
  route is off — #2514, #2515, #2516).
- **Rust**: none; the gate is the harness's own.

## 0. Execution protocol (binding for stages 2 and 3; #2518)

Stage agents on this chain died at the transition from reading to
writing (a request whose reasoning ran to the provider's output cap,
`--variant high` and `medium` alike); the protocol below — proven on
chunk 1's implementer — keeps every request small: read once, then write
at once; one tool call per turn; files in pieces of at most ~150 lines;
the smallest commit of §11 first; commit after every green step.

**Stage 3 (the reviewer) works the same way** (#2518 hit a reviewer
too): review file by file — read one file, note the findings in a
scratch list under `/var/tmp`, move on; never hold the whole diff in
one deliberation. When the per-file pass is done, fix the findings one
at a time (amend/reword, each commit still standalone), re-run the
gates, and write the report at once. A turn that ends without a tool
call is the failure this protocol avoids.

## 1. Scope

**Lands**: the landing step for the member holding the turn — `admit`,
the unchanged `pr_merge(member, verified_sha = head recorded at
enqueue)`, confirmation, the tree check of `main` against the batch's
tested tree at that position, `landed`, the turn advanced; the turn
bookkeeping (`next_position`, `next_since`, `TURN_SECONDS`) and proxy
landing; the stops (a `landing_tree_mismatch`, a refused proxy, `main`
moved under a landed prefix) through chunk 1's `abort_batch(after_position
= …)`; finalize (comment, close, branch delete, the `finalize_pending`
retry); `harness queue run [--once]`; the `dispatch.queue` NOTEs of this
chunk. A batch of one lands through the same protocol.

**Does not land**: any edit to `pr/merge.py` (`git diff origin/main...HEAD
-- harness/src/harness/pr/merge.py` is empty); a merge of the batch PR;
any edit to the walk (`dispatch/orchestrator.py` untouched); `queue add`;
`harness status`; the split of a red batch (chunk 2's); any new
`EventKind`; any new dependency. The walk's own landing through this
step (the `MERGING` arm's composition), the decision for a *waiting*
entry and the merges-into-`main` read are chunk 4's (#2508).

## 2. Facts (read on `main` at `268d2b03a`; re-anchor by name)

1. `pr_merge(client, runner, script, pr, *, verified_sha, sleeper, clock,
   store) -> MergeOutcome` (`harness/src/harness/pr/merge.py:476-533`)
   reads a snapshot (the script's `status --json`, the draft/labels read,
   the ruleset contexts, `main`'s CI run listing), runs the guard list
   first-match-wins, then issues exactly `gh pr merge <n> --repo
   D4id4los/taskboard --rebase` and confirms through `pr_watch_merge`.
   It raises typed: `PrNotOpen(state)` (the first guard — `MERGED` and
   `CLOSED` alike, `:72-84`), `Draft`, `BaseNotMain`,
   `RequiredChecksUnknown`, `HeadDrifted`, `ChecksFailing`,
   `ChecksPending`, `MainRed(run_id, conclusion)`, `MergeStateNotClean`,
   `MergeRefused`; `Transport` for every could-not-check; `WatchTimedOut`
   (exit 2) when the merge was accepted but unconfirmed
   (`pr/merge_watch.py:35-45`); `Usage`/`Tooling` for script bugs.
2. The walk treats them (`dispatch/orchestrator.py:1092-1155`, the
   `MERGING` arm `:1426-1464`): `MergeStateNotClean` re-enters the
   watch, `MainRed` is a bounded wait (`MAIN_RED_POLL_SECONDS` ×
   `MAIN_RED_POLL_LIMIT`, then the pending park), `WatchTimedOut`
   re-enters the watch, `Transport` parks, every other `HarnessError` is
   `_fail("merge_refused:<Type>")`. This chunk classifies the same
   exceptions for a landing actor (§7) — the walk's own arms are not
   edited.
3. `pr_watch_merge` polls `gh pr view <n> --json state,mergeCommit` and
   returns `MergeOutcome(merged, merge_commit_sha)`
   (`pr/merge_watch.py:72-95`); `pull_get(client, ref) -> Pull` carries
   `state` (`gh/pulls.py:60-90, 114`).
4. `abort_batch(conn, batch_id, *, note, clock, after_position=None)`
   is chunk 1's stop-and-requeue transaction: the batch (any non-terminal
   state) → `aborted`; members in `batched` beyond `after_position` →
   `waiting` (`leave_batch`, marks kept). `mark_landed(conn, pr, *,
   batch_id, clock)`, `advance_turn(conn, batch_id, *,
   expected_position, clock)`, `eject_entry(conn, pr, *, reason, detail,
   clock)`, `set_finalize_pending`, `finalize_batch` and
   `finalize_pending_batches` are its neighbours.
5. `contained_in_origin_main` (`worktrees/collect.py:157-171`) is the
   landed predicate the teardown guards use; `lifecycle.create` fetched
   with `git -C <main> fetch origin --prune` (`lifecycle.py:381`) and
   `git/stack.py:165` spells the same fetch with an intent/outcome event
   pair. The queue's reads fetch **one named ref** instead (D3): a
   prune-everything fetch is not the queue's to issue.
6. `GhClient.call_ok(argv, *, write)` (`gh/client.py:229-233`) is the
   no-output write carrier; `request_file(client, payload)` (`:364-374`)
   writes a canonical-JSON body under `<home>/tmp/` — the package's
   no-body-in-argv rule. `pr_close_argv(pr)` (chunk 2,
   `gh/pulls.py`) is `["gh", "pr", "close", str(pr), "--repo",
   REPOSITORY_SLUG, "--delete-branch"]`; `retire_batch_pr(seams, batch)
   -> None` (chunk 2, `queue/retire.py`) closes an OPEN batch PR (every
   close failure a NOTE) and deletes the local `queue/<n>` branch behind
   the `QUEUE_BRANCH_PREFIX` guard (the delete always runs), and is what
   `queue abort` and the split call; chunk 2 carries NO closing comment —
   D17 widens the function with a `body_path: Path | None = None`
   keyword (re-verified against the landed chunk 2, 2027-01-02).
7. `log_run_event(conn, store, clock, *, kind, data, run_id=None, …)`
   (`dispatch/ledger.py:898`) appends to the logstore and mirrors into
   the ledger's `event` table; the queue's NOTEs ride it with
   `run_id=None` and `data = {"verb": "dispatch.queue", "action": …}`
   (chunk 2, D14).
8. The CLI is a declarative `VerbSpec` table; `cli.py` holds no logic
   and no subprocess; human tables are pinned by goldens under
   `tests/goldens/`.
9. Test idioms: `tests/test_pr_merge.py` scripts one merge's children
   (`_merge_script` `:91`, `_merged_watch_row` `:122`);
   `tests/test_dispatch_orchestrator.py::_merge_children` (`:140-`) the
   same through the World; `tests/fixtures/git_repo.py::make_repo_pair`
   a repository pair with a local-path `origin`; the `InterceptRunner`
   refuses an unscripted `gh` loudly.
10. GitHub's `mergeStateStatus` lags after each landing (design §12
    risk 2): the next member's `pr_merge` may read `UNKNOWN`; under the
    non-strict ruleset an out-of-date-but-clean PR reads `CLEAN`.

## 3. Decisions

**D1 — Module layout** (all under `harness/src/harness/queue/`):

- `trees.py` — the tree check's git children and the pure comparison.
- `landing.py` — the landing step: the admission, the landing effect
  with its outcome table, the post-landing step, the stops.
- `finalize.py` — finalize and its retry.
- `runner.py` — `queue run`'s one poll and its loop.
- `templates/queue/finalize.md` — the batch PR's closing comment.

`pr/merge.py`, `dispatch/orchestrator.py`, `cli.py`'s law and the
chunk-1/2 modules are not edited, for one recorded widening (D9).

**D2 — The tree check compares trees, never commit SHAs.** After the
landing of position *i*, `main`'s tree must equal `batch.tips[i-1]` —
the TREE chunk 2 recorded for that position (chunk 2's D17). The landed
member's commits on `main` are rebase-merged copies — new SHAs, the
same tree — so only a tree can prove the landing (design D3/D6; the
review prompt's trap (c)). Position 1's *admission* compares `main`'s
SHA with `batch.base_sha` (chunk 1's `main_is_where_batch_expects`);
every *post-landing* check compares trees, position 1 included. The
comparison is pure: both sides are tree ids, no commit is resolved.

**D3 — The fetch names its ref.** `git -C <main> fetch --quiet origin
+refs/heads/main:refs/remotes/origin/main` (a writing child in the
log's sense — intent/outcome pair, `subcommand="queue-fetch"`). The
batch branch is not fetched: its per-position trees are in the ledger
(`tips`), and the batch PR is closed at finalize.

**D4 — Could-not-check is the parkable class.** A nonzero exit of the
fetch or of either `rev-parse`, or an empty stdout, raises the new
`TreeUnreadable(Transport)` (`queue/errors.py`): exit 2, the row
unchanged, resumable — never "equal", never a refusal (P3; design §7's
last row). A `rev-parse` that prints a non-hex string is `Tooling`.

**D5 — Who holds the turn, and when a proxy is due.** The turn holder
is the member whose `position == batch.next_position`. The pure
`proxy_rule(entry, turn_age: timedelta | None) -> bool`: `True` when
`entry.run_id is None` (a walk-less entry has no walk to land it — at
once) or when `turn_age is not None and turn_age >= TURN_SECONDS`. The
turn's age is `clock.now() - batch.next_since`; a `next_since` that is
`None` (a batch that just turned `green`) reads as age zero.
`queue run` is the proxy actor in this chunk; the walk composes the same
functions in chunk 4.

**D6 — The landing step is one function with three doors**, so the walk
(chunk 4) re-uses exactly what the proxy path runs:
- `admit_for_landing(seams, batch_id) -> Admission` — the reads and the
  pure `admit` (chunk 1) for the turn holder; returns
  `Land(entry, proxy)` | `Wait(wait: Wait)` | `Stale` | `Requeued` |
  `AlreadyLanded(entry)` (crash recovery, D12).
- `land_member(seams, batch, entry, *, proxy) -> LandingOutcome` — the
  proxy path: the `pr_merge` call with `verified_sha = entry.head_sha`
  (the head recorded at enqueue — never `batch.head_sha`, never the
  batch PR), then `after_landing`.
- `after_landing(seams, batch, entry) -> LandingOutcome` — the tree
  check, `mark_landed`, `advance_turn`, and the finalize when the last
  member landed. The walk calls this one after its own `_merge`.

**D7 — `pr_merge` is called exactly as the walk calls it.** Same six
arguments, `pr = entry.pr`, `verified_sha = entry.head_sha`. The batch
PR's number never reaches `merge_argv`: the only call site takes the
entry, and the tests search every recorded merge argv (§10).

**D8 — The outcome table** (§7) classifies every typed exit of
`pr_merge`. A refusal that says the *member* can no longer land as
recorded (`HeadDrifted`, `Draft`, `BaseNotMain`, `RequiredChecksUnknown`,
`ChecksPending`, `ChecksFailing`, `PrNotOpen` other than `MERGED`,
`MergeRefused`) ejects the member with the guard's name as evidence and
stops the sequence after it (design D6: the members behind it were
tested with it). Weather — `MergeStateNotClean` (lag), `MainRed`,
`WatchTimedOut`, `Transport` — writes nothing and waits or parks.

**D9 — `finalize_pending` marks any terminal batch whose PR is open.**
Chunk 1's `set_finalize_pending` moves `green`/`landing` → `landed`
with the note; `finalize_batch` and `finalize_pending_batches` act on
`landed` only. A batch that ends `aborted` with a landed prefix (a
mismatch, a refused landing) also has a PR to close, so chunk 3 widens
the two readers' state filter to the three terminal states (one `WHERE`
each; recorded deviation — the design's "the next `queue run` retries"
covers every closed-late batch PR). The abort reason moves out of the
`note` column into the NOTE when the close fails (the events keep it).

**D10 — Finalize is state-driven, so a retry is a no-op.** The PR's
lifecycle state is read fresh (`pull_get`): `OPEN` → comment (the
template's text) then close; `CLOSED`/`MERGED` → nothing on GitHub.
Then the local `queue/<n>` branch is deleted (already gone is fine —
verified with `rev-parse --verify --quiet` afterwards; still present →
`Tooling`). Then `finalize_batch` (the ledger write last: the effects
are idempotent by construction, the row says "done"). Any `Transport`
on the way → `set_finalize_pending` when the batch is still
`green`/`landing`, else the note is written through
`transition_batch(sources=TERMINAL, target=same, patch=note=
"finalize_pending")`; the outcome `FinalizePending` is a NOTE, not a
park — the queue moves on and `finalize_pending_batches` is retried by
the next poll.

**D11 — A mismatch stops the sequence, and the member counts as
landed.** `after_landing` finds `main`'s tree ≠ `tree(T_i)`: the member's
PR *did* merge, so `mark_landed` is written (its walk's finish flow must
run), then `abort_batch(note="landing_tree_mismatch", after_position=
entry.position)` returns the members behind it to `waiting`. No later
member is admitted from that batch: `batch_in_flight` no longer returns
it and `admit` refuses on `batch.state != green`.

**D12 — Crash recovery is the step's own shape.** `admit_for_landing`
reads the entry at `next_position`: `batched` → the normal path;
`landed` → `AlreadyLanded` (the actor died between `mark_landed` and
`advance_turn`; `after_landing` completes it); no entry at that position
(`next_position > len(members)`) → the last member landed and finalize
is due (`FinalizeDue`). Every effect is written before the next one
starts, so an actor dying after any of them leaves one of these three
shapes (§10's crash tests, one per effect).

**D13 — `main` moved under the batch at admission.** `admit`'s
`MAIN_MOVED` at `next_position == 1` (nothing landed): the batch is
stale and rebuilds — `transition_batch(sources={green, landing} →
building, patch=BatchPatch(clear_claim=True, note="stale_main"))`; the
next poll's `advance` builds it again on the new `main` (chunk 2, D7).
At `next_position > 1` (a prefix landed): the tested combination is
broken — `abort_batch(note="main_moved", after_position=next_position -
1)`; the rest re-batch (design §7 row 3 and D6 step 3).

**D14 — The lag bound.** `MergeStateNotClean` returns `Lag` with no
write; the runner notes it, sleeps `QUEUE_POLL_SECONDS` through the
injected sleeper and re-polls; `TURN_SECONDS // QUEUE_POLL_SECONDS` (5)
consecutive lags park (exit 2, reason `merge_state_lag`). A poll that
made progress restarts the count. `MainRed` is the walk's own bounded
wait (`MAIN_RED_POLL_SECONDS`, `MAIN_RED_POLL_LIMIT`, then the park with
reason `main_red`), re-typed here through the same constants — no second
set of numbers.

**D15 — `queue run`'s poll.** `run_once(seams, *, actor) -> PollOutcome`
reads the ledger first: a batch in flight → `advance` (chunk 2) for
`building`/`testing`, `admit_for_landing` + the landing doors for
`green`/`landing`, finalize for a `FinalizeDue`; no batch in flight →
`finalize_pending_batches` (oldest first, one per poll), then `Idle`.
The loop `run_queue(seams, *, once, actor)`: poll, then return on
`Drained`/`Ejected`/`Aborted`/`Parked`, else `sleeper.sleep(
QUEUE_POLL_SECONDS)` and poll again; `QUEUE_POLL_LIMIT` (120) consecutive
polls without a state change park (reason `queue_wait`). The counters
are loop-local, like the walk's `conflict_lag`.

**D16 — Exit codes and the outcome document.** `harness/queue/run` v1:
`{"schema": "harness/queue/run", "v": 1, "once": bool, "outcome":
"drained" | "parked" | "ejected" | "aborted", "batch_id": int | null,
"pr": int | null, "polls": int, "reason": str | null}`; exits 0
drained, 2 parked, 3 aborted, 1 ejected (the dispatch plan's acceptance;
3 here is the verb's outcome code, not a refusal — recorded). When an
ejection and an abort both happened, the ejection is reported (exit 1)
and the NOTEs carry both. `--once` performs one poll and reports what
the poll left: `drained` only when nothing is due.

**D17 — The closing comment** (`templates/queue/finalize.md`, rendered
mechanically like chunk 2's body): the batch's outcome — `landed`: the
members and their positions, "this pull request is closed, never
merged"; `aborted`/`split`: the note and the members returned to the
queue. It rides `gh pr comment <n> --repo D4id4los/taskboard --body-file
<path>` through a file under `<home>/runs/queue-<n>/finalize-comment.md`
(no body in argv). `queue abort` (chunk 2) gains the comment through
the same function (a one-line call, its tests extended).

**D18 — Events.** `dispatch.queue` NOTEs, `action` ∈ {`admit`, `land`,
`landed`, `tree_mismatch`, `eject`, `requeue`, `stale`, `finalize`,
`finalize_pending`, `lag`, `main_red`, `park`, `idle`}; the refusal
events are `pr_merge`'s own (`log_refusal("pr_merge", …)` — the queue
adds none; design §5 names `queue_add` refusals only).

**D19 — The evidence wait counts the ruleset's required checks**
(#2521, ruling Q2; landed for the walk by PR #2526). Chunk 2's
`await_evidence` (`queue/advance.py`) calls `pr_wait` "unchanged" (its
plan D9) — before #2526 that meant every check decides; since #2526
`pr_wait` takes `required: Sequence[str]` and an empty value still
means every check. The queue must not wait for an advisory job (the
Rust coverage job, ~3 min longer than the tests) nor route a red
advisory job through the red-batch rule, so this chunk widens that one
call — the walk's `_watch_required` pattern, re-implemented in the
queue module (no import from `dispatch.orchestrator`; the queue is
not the walk): `await_evidence` reads
`required_contexts(seams.client)` (`harness.gh.rulesets`, the merge
verb's helper) through a module-private
`_required_or_all(seams) -> tuple[str, ...]` in `queue/advance.py`;
a `Transport` from the read is ONE `dispatch.queue` NOTE
(`action="evidence"`, `required_contexts="unknown"`) and `()` — never
a park, exactly as in the walk — and the value rides `pr_wait(…,
required=…)`. A `Green` with a non-empty `advisory_failed` is green:
the existing evidence NOTE (`action="evidence"`) gains
`"advisory_failed": list(...)` only on that path (the NOTE's shape is
otherwise byte-identical to chunk 2's). `Failing` arrives only for a
required failure (the script's tallies are the required checks'), so
the outcome table is unchanged. Nothing else in `advance.py` moves.
Tests (in chunk 2's `tests/test_queue_evidence.py`, where its evidence
tests live — re-verified against the landed chunk 2): the two ruleset
argvs are answered as a standing answer on the `InterceptRunner`
(`runner.standing(argv, result)`, the dispatch world fixture's pattern
since #2526 — one helper in the test module, never per test); `test_await_evidence_passes_the_rulesets_required_contexts`
(both verb children's argv end `--required CI`; no NOTE on a clean
green), `test_await_evidence_green_with_a_failed_advisory_check_is_green`
(`Green` evidence outcome; the NOTE carries the names; no red rule),
`test_await_evidence_unreadable_ruleset_counts_every_check` (no
`--required` in either argv; the `required_contexts="unknown"` NOTE;
the outcome unchanged).

## 4. The git children (`queue/trees.py`; every one a list)

| Purpose | argv | Exit ≠ 0 |
|---|---|---|
| fetch main | `git -C <main> fetch --quiet origin +refs/heads/main:refs/remotes/origin/main` | `TreeUnreadable` |
| read `main`'s SHA | `git -C <main> rev-parse --verify --quiet refs/remotes/origin/main` | `TreeUnreadable` |
| read main's tree | `git -C <main> rev-parse --verify --quiet refs/remotes/origin/main^{tree}` | `TreeUnreadable` |
| the branch is gone | `git -C <main> rev-parse --verify --quiet refs/heads/queue/<n>` | expected after the delete |

`fetch_queue_refs(runner, store, clock, main, branch)`,
`read_main_position(runner, store, clock, main) -> MainPosition`
(fetch, `origin/main`'s SHA, its tree — chunk 1's `MainPosition(sha,
tree)`). Pure: `landing_tree_matches(main: MainPosition, expected_tree:
str) -> bool` and `expected_tree(batch, position) -> str`
(`tips[position - 1]`; a position without a tree is `QueueRowDrift`).

## 5. The landing step (`queue/landing.py`)

```python
@dataclass(frozen=True)
class Admission:
    kind: Literal["land", "wait", "stale", "requeued", "already_landed", "finalize_due"]
    entry: QueueEntry | None; proxy: bool = False; wait: Wait | None = None
    batch: QueueBatch | None = None

def admit_for_landing(seams: QueueSeams, batch_id: int) -> Admission
def land_member(seams: QueueSeams, batch: QueueBatch, entry: QueueEntry, *, proxy: bool) -> LandingOutcome
def after_landing(seams: QueueSeams, batch: QueueBatch, entry: QueueEntry) -> LandingOutcome
```

`admit_for_landing`: read the batch (`None` → `wait/not_mine`); unless
`green`/`landing` → `Wait(BATCH_NOT_GREEN)`; `members_of`; the entry at
`next_position` → D12's three shapes; `read_main_position` (D4);
`admit(entry, batch, QueueSnapshot(batch, (), (), main))` → `LAND` →
`Land(entry, proxy_rule(...))`; `MAIN_MOVED` → D13; the other waits →
`Wait`.

`land_member`: NOTE `land` (pr, position, proxy); `pr_merge(...)` in a
`try`; the table of §7 decides; on merged or `PrNotOpen("MERGED")` →
`after_landing`.

`after_landing`: `read_main_position`, `expected_tree(batch,
entry.position)`; `landing_tree_matches` → `mark_landed`, NOTE `landed`, then
`advance_turn(expected_position=entry.position)`; when
`entry.position == len(members)` → `finalize(seams, batch)` (§6) and
`Landed`; else `Landed`. Unequal → NOTE `tree_mismatch`,
`mark_landed`, `abort_batch(note="landing_tree_mismatch",
after_position=entry.position)`, then `retire_batch_pr` (D17) →
`Mismatch`.

## 6. Finalize (`queue/finalize.py`)

`finalize(seams, batch) -> FinalizeOutcome` (`Done` |
`FinalizePending`): D10's order — read the PR state; comment + close
when `OPEN`; delete the local branch; `finalize_batch`. The retry door:
`finalize(seams, batch)` for a row from `finalize_pending_batches`.

## 7. The outcome table of one landing

| `pr_merge` raised / returned | Meaning | Ledger write | `LandingOutcome` |
|---|---|---|---|
| `MergeOutcome(merged=True)` | landed, confirmed | `after_landing` | `Landed` / `Mismatch` |
| `PrNotOpen("MERGED")` | a racing actor landed it | `after_landing` (verify, record) | `Landed` / `Mismatch` |
| `PrNotOpen(state)` else | the member PR is gone | `eject_entry(reason="pr_closed", detail=state)`; `abort_batch(note="ejected:<pr>", after_position=position-1)`; retire | `Ejected` |
| `HeadDrifted` | head moved while it waited | eject `"head_moved"`; stop | `Ejected` |
| `Draft`, `BaseNotMain`, `RequiredChecksUnknown`, `ChecksPending`, `ChecksFailing` | the member's own evidence is gone | eject `"<guard name>"`; stop | `Ejected` |
| `MergeRefused` | GitHub refused, PR still open | eject `"merge_refused"`; stop | `Ejected` |
| `MergeStateNotClean(state)` | GitHub's lag after a landing | none; NOTE `lag` | `Lag` |
| `MainRed` | `main`'s latest completed run is red | none; NOTE `main_red` | `RedWait` |
| `WatchTimedOut` | accepted, unconfirmed in 600 s | none; NOTE | `Unconfirmed` (park) |
| `Transport` | could-not-check | none | `Parked` |
| `Usage`, `Tooling` | a harness bug | none; propagate | — |

"Stop" is `abort_batch(after_position = entry.position - 1)`: the
members behind the ejected one return to `waiting`; a landed prefix
stays landed; the batch PR is retired (D17).

## 8. `queue run` (`queue/runner.py`)

```python
def run_once(seams: QueueSeams, *, actor: str, lag: int, red: int) -> PollOutcome
def run_queue(seams: QueueSeams, *, once: bool, actor: str) -> RunOutcome
```

`PollOutcome`: `Advanced(kind)` | `Landed` | `Mismatch` | `Ejected` |
`Aborted` | `Finalized` | `FinalizePending` | `Lag` | `RedWait` |
`Unconfirmed` | `Parked(reason)` | `Idle`. `RunOutcome` carries the
document of D16 and the exit code. The loop's park: `QUEUE_POLL_LIMIT`
polls with no state change (D15).

## 9. The closing comment (`templates/queue/finalize.md`)

```markdown
## Queue batch {batch_id} — {outcome}

{line}

| position | pull request | head |
|---|---|---|
{member_rows}
```

`render_finalize_comment(*, batch_id, outcome, note, members) -> str`;
`line` is `Landed every member through \`harness pr merge\`; this pull
request is closed, never merged.` for `landed`, and `Stopped:
\`{note}\`. The members beyond the stopped position returned to the
queue and re-batch on the current \`main\`.` for `aborted`/`split`.

## 10. Test catalogue (typed assertions; no network; real git only in throwaway repositories)

**`tests/test_queue_trees.py`** (repository pairs)
- `test_fetch_main_updates_origin_main`.
- `test_read_main_position_reads_the_sha_and_its_tree`.
- `test_rebased_commits_elsewhere_keep_the_batch_tree` — the fact
  D2 rests on: cherry-pick a member onto `queue/1` and record
  `HEAD^{tree}` as its position's tree; rebase the same commits onto
  `main` in another lane (new SHAs); assert
  `landing_tree_matches(read_main_position(...), tips[0])`.
- `test_unreadable_main_is_tree_unreadable`, `test_failed_fetch_is_tree_unreadable`.
- `test_expected_tree_is_position_indexed_and_drift_is_typed`.

**`tests/test_queue_landing.py`** (repository pair + scripted `gh`)
- `test_admit_for_landing_lands_the_turn_holder_with_the_proxy_rule` —
  `proxy` False with a live walk inside `TURN_SECONDS`, True for a
  walk-less entry and for an older turn.
- `test_land_member_merges_the_member_with_the_head_recorded_at_enqueue`
  — the recorded `pr merge` argv is exactly `merge_argv(member)`; the
  script's status child received the member's number; `verified_sha` is
  pinned by the `HeadDrifted` fixture: a status document at another head
  refuses with `HeadDrifted` (so the passed SHA is the entry's).
- `test_no_merge_argv_ever_names_the_batch_pr` — over every test's
  recording (a module-level audit helper).
- `test_tree_check_equal_marks_landed_and_advances_the_turn`.
- `test_tree_check_mismatch_marks_the_member_landed_and_stops_the_sequence`.
- `test_trees_unreadable_parks_without_a_write`.
- `test_racing_actor_pr_not_open_merged_records_landed_with_one_merge_argv`.
- `test_landing_refusals_eject_the_member_and_stop` — parametrized over
  the table's refusal rows; `eject_reason` is the guard's name.
- `test_merge_state_lag_writes_nothing`, `test_main_red_writes_nothing`,
  `test_transport_parks_without_a_write`, `test_watch_timed_out_parks`.
- `test_main_moved_at_position_one_marks_the_batch_stale`,
  `test_main_moved_after_a_landed_prefix_stops_and_requeues`.
- `test_last_member_landed_finalizes` (§6's tests below).
- `test_step_twice_is_a_no_op` — after `Landed`, a second
  `admit_for_landing` names the next member, never the landed one.
- Crash recovery, one per effect: `test_crash_after_the_merge_is_completed_by_the_next_actor`
  (`PrNotOpen(MERGED)` path), `test_crash_after_mark_landed_is_completed_by_the_next_actor`
  (`AlreadyLanded`), `test_crash_after_the_turn_advanced_is_completed_by_the_next_actor`
  (`FinalizeDue`).

**`tests/test_queue_finalize.py`**
- `test_finalize_comments_closes_and_deletes_the_branch_once` — recorded
  argv: one `pr comment` with `--body-file`, one `pr close`, one `branch
  -D`; no `pr merge`.
- `test_finalize_retry_skips_a_closed_pr_and_still_deletes_the_branch`.
- `test_finalize_close_failure_records_finalize_pending` and
  `test_finalize_pending_batch_is_retried_by_the_next_poll` (landed and
  aborted rows both).
- `test_finalize_refuses_a_branch_without_the_queue_prefix` (`Usage`, no
  child).

**`tests/test_queue_runner.py`**
- `test_run_once_routes_each_batch_state` — `building`/`testing` →
  `advance`'s outcome; `green` → the landing doors; no batch with a
  pending finalize → `Finalized`; nothing → `Idle`.
- `test_run_queue_drains_an_empty_queue` — exit 0, `outcome "drained"`.
- `test_run_queue_parks_at_the_poll_limit` — 120 no-change polls, exit 2.
- `test_run_queue_parks_on_lag_at_its_bound`, `…_on_main_red_at_the_limit`.
- `test_run_queue_reports_ejected` (exit 1), `…_aborted` (exit 3).
- `test_run_queue_once_performs_one_poll`.
- `test_run_queue_sleeps_through_the_sleeper_and_reads_the_injected_clock`.

**D19's evidence-wait tests** (chunk 2's evidence test file, extended;
the ruleset reads are a standing answer on the intercept runner)
- `test_await_evidence_passes_the_rulesets_required_contexts`.
- `test_await_evidence_green_with_a_failed_advisory_check_is_green`.
- `test_await_evidence_unreadable_ruleset_counts_every_check`.

**`tests/test_queue_cli.py`** (existing file, extended)
- `test_queue_run_envelope_and_golden` — `out == _GOLDENS /
  "queue_run_table.txt"`; the exit codes of D16.
- `tests/test_dispatch_ledger.py` — the two `finalize_pending` reader
  tests widen with D9 (no test weakened: the old rows still pass).

## 11. RED→GREEN order

1. `feat(harness): queue tree check — named-ref fetch, tree reads, the pure comparison (#2507)`
2. `feat(harness): queue landing — admit, the member merge, the outcome table (#2507)`
3. `feat(harness): queue landing — the tree check, landed, the turn, the stops (#2507)`
4. `feat(harness): queue finalize and its retry (#2507)`
5. `feat(harness): queue run — the poll, the loop, the exit codes (#2507)`
   (with the golden, same commit)
6. `feat(harness): queue evidence wait — the ruleset's required contexts (#2507, #2526)`
   (D19; its own commit — a behaviour change with the tests that
   witness it)

## 12. Acceptance mapping (dispatch plan §4 → here)

| Acceptance | Pinned by |
|---|---|
| the batch PR's evidence is the ruleset's REQUIRED checks: an advisory job neither holds the wait nor turns a batch red (#2521, D19) | `test_await_evidence_passes_the_rulesets_required_contexts`, `test_await_evidence_green_with_a_failed_advisory_check_is_green`, `test_await_evidence_unreadable_ruleset_counts_every_check` |
| `pr_merge` called with the member and the recorded head; never the batch PR | `test_land_member_merges_the_member_with_the_head_recorded_at_enqueue`, `test_no_merge_argv_ever_names_the_batch_pr` |
| the tree check reads trees from fetched refs; unequal → `landing_tree_mismatch`, stop, rest waiting; could-not-check ≠ equal | `tests/test_queue_trees.py`, `test_tree_check_*`, `test_trees_unreadable_parks_without_a_write` |
| the turn advances only after `landed`; a racing actor's `PrNotOpen(MERGED)` is landed with no second merge | `test_tree_check_equal_marks_landed_and_advances_the_turn`, `test_racing_actor_…` |
| proxy landing: walk-less at once, timed-out turn, refused proxy ejects and stops | `test_admit_for_landing_lands_the_turn_holder_with_the_proxy_rule`, the refusal rows |
| finalize closes once, never merges, deletes the branch, `finalize_pending` on failure | `tests/test_queue_finalize.py` |
| a batch of one lands the same way; a landing-phase ejection stops after it | the refusal rows (position 1 of 1 and 2 of 3 fixtures) |
| every due step twice is a no-op; a crash after each effect is completed | `test_step_twice_is_a_no_op`, the three crash tests |
| `queue run` exits 0/2/1/3 | `tests/test_queue_runner.py`, `test_queue_run_envelope_and_golden` |

## 13. Risks

- **`pr_merge`'s `MergeStateNotClean` at `UNKNOWN`** after a landing —
  the lag bound (D14) is sized for it; a park is resumable.
- **A prefix on `main` untested for seconds** (design D3): narrowed by
  the tree check; a mismatch's `main` is judged by its post-merge run.
- **Two actors, one member** — safe by the `PrNotOpen(MERGED)` row; the
  turn's claim is `advance_turn`'s conditional update.

## 14. Out of scope

The walk's composition of these doors (chunk 4), `queue add`, the
merges-into-`main` read, `harness status`, `QUEUE_MODE`.

## 15. Stage-3 amendments (review, 2027-01-02 — the landed shapes win)

Recorded by the stage-3 review; chunk 4's planner reads these as the
binding shapes (the sections above keep their original wording).

1. **§7 gains a row, and the call's verdict is read.** `pr_merge`
   *returns* `MergeOutcome(merged=False)` when the confirmation watch
   reads the member PR `CLOSED` (nothing is raised). That is the
   `pr_closed` ejection row read late — ejected, the sequence stopped —
   never a landing: before this amendment the returned value was
   ignored, and a closed member was recorded `landed` with a false
   `tree_mismatch`. The walk's own arm fails the run as
   `merge_unconfirmed` for the same fact.
2. **D12 has a fourth crash shape.** A landing-phase stop is two
   writes (`eject_entry`, then `abort_batch`); an actor dying between
   them left an `EJECTED` entry at the turn of a live batch, which the
   admission reported as `QueueRowDrift` — every poll, a wedged queue.
   `admit_for_landing` now returns `Admission(kind="stop_due")` for it
   and the public `finish_stop(seams, batch, entry)` completes the stop
   (the evidence read fresh from the row); `_stop_ejected` is the
   ejection write followed by that same function. The runner routes
   `stop_due` to it.
3. **Every stop finalizes the dead batch (D9's intent).** The three
   stops — a landing-phase ejection, a `landing_tree_mismatch`, and
   `main_moved` behind a landed prefix (D13's requeue, which previously
   left the batch PR open) — call `finalize` through
   `finalize_stopped(seams, batch_id, members=…)`, not
   `retire_batch_pr`: a failed close marks the batch
   `finalize_pending`, so the widened readers list it and the next poll
   retries, where the NOTE-only retire leaked an open PR that no verb
   could close (`queue abort` refuses a terminal batch). The one
   shared `close_batch_pr` (in `queue/retire.py`) issues the comment
   and the close; `retire_batch_pr` (NOTE policy) and `finalize`
   (pending policy) both call it. D17's last sentence is landed:
   `queue abort` comments on the PR through the same function.
4. **The closing comment names the returned members.** A stop returns
   members before the comment renders, and they have left the batch by
   then: `write_finalize_comment` and `finalize` take the member list
   read BEFORE the abort (`members=None` reads the ledger — a landed
   sequence still holds every member). The comment is pinned by two
   goldens (`tests/goldens/queue_finalize_comment_{landed,aborted}.md`).
5. **The first turn's clock starts at green (D5).** Only
   `advance_turn` wrote `next_since`, so the first member of every
   batch held a `NULL` turn start — "reads as age zero" — and a
   walk-driven first member was never proxy-due; a dead walk stalled
   the batch. `_mark_green` stamps `next_since` now. The `NULL` read
   stays as a defensive shape.
6. **D15/D16, the loop's classes.** A poll is terminal (drained — only
   with nothing in flight —, ejected, aborted, an unconfirmed merge
   parked), progress, or a wait of one of four classes: `lag`, `red`,
   `check` (could-not-check, a finalize that could not complete) and
   `held` (a batch is in flight and nothing is this actor's to do — a
   turn a live walk holds, a lost claim). Every wait counts toward
   `QUEUE_POLL_LIMIT`; before this amendment any `Idle` poll returned
   "drained" with the batch in flight (walk-less members behind a
   walk-driven one lost their driver), a pending finalize reset the
   counts (a failing close looped forever), and a tree mismatch — an
   abort of the batch — reported exit 0; it reports `aborted` exit 3
   with reason `landing_tree_mismatch` now. `--once` maps a wait to
   `parked` exit 2 with the class's reason (`merge_state_lag`,
   `main_red`, `could_not_check`, `queue_wait`) — "drained only when
   nothing is due" — and progress to `drained` exit 0 as recorded.
   `Ejected` carries the member's `pr`: the `harness/queue/run`
   document names the ejected member and its reason, never the batch
   PR (the golden is unchanged: the drained table).
