# Mutation sweep follow-up — the 2026-12-18 sweep's 6 enforced survivors, 5 state timeouts, 3+1 cancelled shards, and the app-core/app-pdf overlap

Chunk of issue #1993 (the 2026-12-18 comment's follow-up list). Sweep
input: GitHub Actions run
[50204138900](https://github.com/D4id4los/taskboard/actions/runs/50204138900),
2026-12-18, complete, `main` @ `fe2aaa0c6`; result: failure — 98 shards
green, 4 red on survivors/timeouts, 3 cancelled by the runner, 1
cancelled at the 240-min cap, baseline ref NOT advanced (100/104
markers). Branch `test/mutation-sweep-followup` (at `origin/main`
`0ec1382a2`); plan
`.artifacts/plans/2026-12-19-mutation-sweep-followup-plan.md` (committed
`d2bcf8dd6` before any code or mutants work). Coordinates: the six
commits `fe2aaa0c6..0ec1382a2` touch only ui tests/goldens and
`adapter/effects.rs` — every sweep coordinate is unchanged; verified by
the scoped `--list` runs below (each listed at its exact
`file:line:col`).

## 1. Verdict tally (scope A — the 6 enforced survivors)

| verdict | count | verification |
|---|---|---|
| killed by a new test | 6 | all verified caught by scoped mutants runs (§4) |
| real bug (production fix landed) | 0 | |
| proposed-equivalent (operator to rule) | 0 | |
| unresolved | 0 | |

Per-survivor detail: §2. Scoped-run evidence: §4.

## 2. Per-survivor verdicts

### `ui-pure` — `view_state.rs:2635:9` `replace ViewState::clear_today_walk with ()`

**Killed** by
`the_all_collapsed_toggle_lands_the_walks_clear`
(view_state.rs, the 2026-12-16-triage test block).

**Why the previous chunk's kill claim failed**: the claimed killer,
`a_roster_focused_walk_clears_when_the_timers_section_collapses`,
exercises the RETARGET arm, not the clear arm — its fixture leaves
tasks + habits visible after the Timers collapse, so `focused_rows`
is non-empty, `focused_rows.get(...)` answers `Some(row)`, and
`focus_today_row` (a different function, unaffected by the mutant)
demotes the cursor. `clear_today_walk`'s ONLY call site is the
toggle's `None` arm (view_state.rs:2610), which fires iff
`focused_rows` is EMPTY after the collapse — no test drove it, so the
FnValue mutant (body → `()`) was never observed. The 2026-12-17
chunk's scoped run ("4 caught / 0 missed") predates the #2005 landing's
final fixture shape; the sweep on `fe2aaa0c6` is the ground truth.

The new test collapses the five task sections + Habits + Timers with a
roster cursor armed: each earlier toggle keeps the roster row visible
(cursor survives — asserted), the Timers collapse strands the cursor
over an empty row set, the `None` arm calls `clear_today_walk`, and all
three cursors read `None`. Under the mutant the roster cursor survives
→ typed assert fails.

### `app-pdf` — `commands/mod.rs` `refuse_not_live_for_placement` (`:1185:5` body → `Ok(())`, `:1188:20` guard → `true`, `:1188:31` `&&` → `||`)

**Killed** (all three) by
`the_placement_refusal_distinguishes_all_three_not_live_postures`
(a new `#[cfg(test)] mod placement_refusal_tests` in
commands/mod.rs).

**Why the existing CLI journeys cannot see these mutants**: the domain
planner carries the IDENTICAL guard (command.rs:3669–3679, the D2.1
placement leg). Under every mutant the dispatch proceeds and the
ENGINE rejects with the same wrapped
`CommandError::Engine(Rejected(HabitBoardNotLive { habit, board }))`
the app-level guard would have produced — `cli_habit_board.rs`'s three
refusal legs (absent/archived/deleted) are outcome-equivalent under
all three mutants. The kill runs at the function's own layer: a booted
engine whose repository holds a live, a tombstoned, and an archived
board; the read answers `Ok(())` for the live board and the typed
refusal for each of absent/deleted/archived. Body removal dies on every
refusal leg; guard→`true` and the `&&`→`||` flop die on the deleted and
archived legs (both satisfy the flopped disjunct `!d || !a`).

### `state` — `actor.rs:987:5` body → `()` and `:995:23` `==` → `!=` in `execute_roaming_publish`

**Killed** (both) by two new actor-layer tests in `actor.rs`'s
`#[cfg(test)]` module (the `us2_s1…` direct-call pattern):
`publishing_a_fresh_roaming_key_applies_persists_and_answers_applied`
and `republishing_an_identical_roaming_row_answers_noop_without_persisting`.

**Why they survived**: the arm is unreachable from the state crate's
tests — no state-layer test sends `StateCommand::PublishRoamingSetting`
(its only senders are app-side: config_watcher.rs:145, ui.rs:2107,
ui_requests.rs:1237), and `--test-workspace=false` runs only the
mutated package's tests. The kills drive `execute_roaming_publish`
directly with a oneshot reply and a counting repository:

- applied leg: a fresh key adopts → reply `Ok(Applied)`, the repo
  records exactly one apply batch, the interpret lands the row in
  `core.app().roaming`, the publish signals, the stored row carries the
  row's own clock. Body removal never replies (the dropped oneshot
  errors the await); the `==` flip takes the no-op branch for an
  applied row and answers `Ok(NoOp)` without a write.
- no-op leg: an identical republish (same value, same clock) answers
  `Ok(NoOp)` with ZERO repo applies and no signal. The flip persists
  the identical row and answers `Ok(Applied)` — both asserts fail.

## 3. The 5 state timeouts (scope B) — per-timeout outcomes

Mechanism common to all five (from the sweep's own per-mutant logs,
`mutants.out/log/…` of run 50204138900, and the local reproductions):
each mutant's package suite ALREADY produced typed failures in
milliseconds (`a4_nudge_forwarded_iff_ops_enqueued`,
`storage_failure_defers_the_roll_until_it_heals`,
`the_day_boundary_wakes_a_deadline_armed_engine`, `h1…`), but one test
HUNG, nextest's fail-fast cancellation could not exit past the hung
test, cargo-mutants killed the run at the auto-set 20 s, and the Timeout
outcome outranks the caught failures.

| timeout mutant | the hanging test | outcome |
|---|---|---|
| `:888:45` `+` → `-` in `arm_next_wake` | `engine::a_quiet_day_is_a_full_no_op` (SIGTERM at 18.8 s) | KILLED — the wake pin (§3.1); CAUGHT in the scoped re-run (§4) |
| `:899:50` `+` → `-` in `arm_next_wake` | `engine::the_roll_re_arms_reminders_by_construction` (SIGTERM at 18.7 s) | KILLED — the wake pin (§3.1); CAUGHT in the scoped re-run (§4) |
| `:1199:39` `&&` → `||` in `execute_journaled` | `engine::a16_move_stack_routes_applies_and_nudges_iff_changed` — a BARE `sync_in.recv().await` | FIXED (§3.2): the receive is bounded; mutant CAUGHT (§4) |
| `:1221:5` `forward_sync_now` → `true` | same bare recv | FIXED (§3.2): mutant CAUGHT (§4) |
| `:1221:5` `forward_sync_now` → `false` | same bare recv | FIXED (§3.2): mutant CAUGHT (§4) |

(The 5th timeout, absent from the issue's list, is the second
`forward_sync_now` FnValue variant — `-> false` — read from the shard
artifact's `timeout.txt`.)

### 3.1 The `arm_next_wake` busy-loop hazard (prominent), and how the timeouts were killed

Lines 888/899's `+`s ARE the anti-busy-loop clamp the function's own
doc describes (actor.rs:874–877: "a permanently-unresolvable deadline
degrades to the tick cadence instead of spinning"). Under either `+` →
`-` the computed wake lies BEHIND `now`; `sleep_until(past)` fires
immediately; the post-wake re-arm (`honor_due_now = false`) recomputes
the same past instant on a not-yet-advanced clock; and the `select!`
loop re-polls a Ready timer forever WITHOUT a yield point — the engine
task monopolizes its current-thread runtime, every timer-armed test
starves (`one_wake()`'s `advance` can never be scheduled), and the run
hangs. This is a REAL production shape, not just a test artifact: a
past wake in production busy-spins the engine actor at full CPU with
no bounded-cadence fallback — exactly the failure the clamp's doc
claims cannot happen.

Why CI classified TIMEOUT despite typed kills existing: the killers
(`storage_failure_defers_the_roll_until_it_heals`,
`the_day_boundary_wakes_a_deadline_armed_engine`) are integration-bin­ary
tests that run at best ALONGSIDE the already-spinning timer-armed
tests; nextest's fail-fast cancellation could not exit past a spinning
test process, and the runner kill (20 s) outranked every failure.

The fix that flips both mutants to CAUGHT:
`the_wake_never_lies_behind_now` — a `#[tokio::test(start_paused)]`
direct call of `arm_next_wake` in `actor.rs`'s LIB unit-test binary,
with exact frozen-clock asserts: the floor leg (reminders off →
wake == now + 60 s) kills `888:45`; the honored-future-deadline leg
(reminders on, tick 60 s, due at +5 s → wake == now + 5 s) kills
`899:50`. Because the lib binary runs FIRST in nextest's order and the
pin fails in ~10 ms, fail-fast cancels the integration suites BEFORE
the spinning tests start — the run completes and the mutants classify
CAUGHT (the §4 scoped run: 31 mutants → 26 caught, 5 unviable, ZERO
timeouts; both `+` → `-` mutants in caught.txt with the pin named as
the failing test).

Fragility note for the operator: the catch leans on (a) the pin living
in the lib binary (first in nextest's order) and (b) nextest's
fail-fast default. If the pin is ever removed, or the binary ordering
changes such that a timer-armed integration test runs first, the two
mutants revert to TIMEOUT-via-spin. Defense-in-depth for the spin
itself is proposed as a backlog item (§7).

**Stage-3 verification (2026-12-19, review chunk)**: re-ran the scoped
run through `scripts/mutants-gate.sh --in-place --timeout-multiplier
2.0 --test-tool nextest --test-workspace=false -p taskboard-state
--file crates/taskboard-state/src/actor.rs --re 'in arm_next_wake'` —
30 mutants, 26 caught, 4 unviable, **zero timeouts**, 2 m wall. Both
`+` → `-` coordinates are in caught.txt; the `888:45` per-mutant log
shows the pin failing at 0.010 s with nextest cancelling via fail-fast
("212/251 tests were not run due to test failure") and the run exiting
Failure(100) in 0.9 s — CAUGHT, not TIMEOUT.

Robustness verdict (no change implemented): the classification leans
on nextest's fail-fast, which is CI's *committed* configuration — the
workflow's test-tool comment pins fail-fast as the intent (#1570:
"nextest stays for its fail-fast"). Under `--no-fail-fast` or plain
`cargo test` both mutants revert to TIMEOUT-via-spin (the log's own
hint names the counterfactual: running all 251 tests would start the
spinning integration suites, nothing would exit, and the 20 s kill
would classify TIMEOUT). No test-side bound can fix that case: the
spin starves the current-thread runtime entirely (every await inside
the loop completes immediately; `sleep_until(past)` is always Ready),
so a `tokio::time::timeout` around an engine interaction is never even
polled — and multi-thread runtimes cannot use paused time, so a
wall-clock bound is the banned alternative. The only kill robust under
any spelling is the production defense-in-depth (#2011 option (a), the
operator's to schedule). Note the lib-binary-first ordering is NOT
load-bearing under fail-fast: the pin is a separate test process and
fails on its own worker in ~10 ms regardless of binary order, and
fail-fast then cancels whatever is in flight — the fragility reduces
to "keep the pin, keep nextest's fail-fast", both committed facts.

### 3.2 The a16 bare receive (the three fixable timeouts)

`a16_move_stack_routes_applies_and_nudges_iff_changed` awaited the
op-carrying command's sync nudge on a bare `sync_in.recv().await`.
Under all three mutants the nudge never lands (`&&` → `||`
short-circuits `forward_sync_now` away for op-carrying batches; both
FnValue bodies skip the actual `try_send` while lying about the return
value), the channel stays empty, and a bare recv under a paused clock
never resolves — no timer pending, nothing for tokio's idle
auto-advance to reach — so nextest hung past the runner kill. The
receive now rides the a7 shape (`tokio::time::timeout(60 s, recv)` —
under pause the deadline is a real bound once the runtime goes idle),
failing the test typed instead of hanging the run. Clean code: the
test passes unchanged (6 ms).

**Stage-3 verdict (review chunk): acceptable as-is, no change.**
(a) The 60 s bound is the established house shape — `a7` (engine.rs:487)
and ~20 further sites use the identical
`tokio::time::timeout(Duration::from_secs(60), …)` spelling, so the
chunk introduced no new convention. (b) The test is
`#[tokio::test(start_paused = true)]`: in the green case the nudge
arrives in microseconds and the deadline is never waited (clean-code
run 6 ms — the bound adds no wall time to the passing suite), and in
the mutant case the paused runtime auto-advances to the deadline once
idle, so it fires in milliseconds of wall time regardless of its
nominal length — a shorter bound would buy nothing. (c) The change
STRENGTHENS the assertion: the bare `is_some()` became a typed
`matches!(nudge, Ok(Some(SyncCommand::SyncNow)))`. Deterministic by
construction on all three counts (AGENTS.md §5).

## 4. Verification evidence (scoped mutants runs)

All through `scripts/mutants-gate.sh --in-place --timeout-multiplier
2.0 --test-tool nextest --test-workspace=false -p <pkg> --file <path>
--re '<unanchored pattern>'`, sequential, one mutants process at a
time, tree committed before every run, `mutants.out` deleted after.
The StructField-genre mutants every `--re` drags in (the #1739 caveat)
are the unviables; no viable escape.

### 4.1 Completed runs

| run (scope) | mutants | caught | missed | outcome |
|---|---|---|---|---|
| state: `execute_roaming_publish` | 21 | 21 | 0 | kills `987:5` + `995:23` (A5/A6) verified |
| state: `forward_sync_now` | 21 | 21 | 0 | both former TIMEOUTs CAUGHT after the a16 fix (B4/B5) |
| state: `&& with \|\| in execute_journaled` | 21 | 21 | 0 | the former TIMEOUT `1199:39` (and sibling `1199:70`) CAUGHT (B3) |
| state: `arm_next_wake` | 31 | 26 (+5 unviable) | 0 | ZERO timeouts: `888:45` + `899:50` CAUGHT by the wake pin (§3.1) |
| ui: `ViewState::clear_today_walk` | 5 | 5 | 0 | kills `2635:9` (A1) verified |
| app (pdf-export): `refuse_not_live_for_placement` | 6 | 6 | 0 | kills `1185:5` + `1188:20` (guard→true) + `1188:31` (&&→||) — and the guard→false/delete-! siblings — verified |

Six runs, 105 viable mutants tested, ZERO timeouts anywhere: every
survivor and every former timeout now carries a CAUGHT classification.

### 4.2 CI-log ground truth (run 50204138900, state shard)

Per-mutant logs (`mutation-testing-report-state-1of1-50204138900`):
each of the five timeout runs shows its typed kills completing in
milliseconds while exactly one test hung — `a_quiet_day_is_a_full_no_op`
(888), `the_roll_re_arms_reminders_by_construction` (899),
`a16_move_stack_routes_applies_and_nudges_iff_changed` (1199:39 and
both 1221 variants; SIGTERM at ~18.8 s each; "warning: N/248 tests were
not run due to signal"). `a4_nudge_forwarded_iff_ops_enqueued` failed
typed in ALL five runs — the killer existed; the hang outranked it.

### 4.3 Clean-code evidence

The five new tests pass on clean code through the memory gate:
state 3/3 (5 ms each), ui 1/1 (10 ms), app 1/1 (9 ms), a16 (6 ms).

### 4.4 The wake pin's kill, observed in-run

The arm_next_wake scoped run's per-mutant log for `888:45` shows the
pin failing at 0.010 s (`taskboard-state actor::tests::
the_wake_never_lies_behind_now ... FAILED`) while the lib binary ran
FIRST; nextest's fail-fast cancellation then finished the remaining
in-flight tests (29 passed, 1 failed) and exited in 0.912 s — the
timer-armed integration suites never started, so the CI spin never
reproduced. Same shape for `899:50`.

## 5. Scope C — the three cancelled app-core shards + ui-pure 13

**Cause: runner-side loss, not a workflow defect. Nothing to fix.**

Evidence:

- The three app-core jobs (29/32 job 154832527443, 30/32 job
  154832526889, 32/32 job 154832526975) died mid-run with
  `The runner has received a shutdown signal. This can happen when the
  runner service is stopped, or a manually started runner is canceled`
  followed by `ERROR interrupted phase=Test` / `The operation was
  canceled` — at 07:35:49 (32/32), 07:37:19 (30/32) and 10:12:22 (29/32)
  UTC, i.e. 27, 97, and 108 minutes into those jobs, far from the
  240-min cap.
- No workflow mechanism singles out individual matrix jobs: `fail-fast:
  false` is set; the workflow-level `timeout-minutes: 240` explains
  ONLY ui-pure 13/31 (02:18:10 → 06:18:33 = 240 m 21 s, the expected
  cap kill — its log shows the runner terminating the in-flight
  cargo/rustc orphan processes).
- A concurrency-group cancellation is excluded: the workflow's group is
  `Mutation Testing-refs/heads/main` and `gh run list` shows
  run 50204138900 is the ONLY Mutation Testing run created in
  2026-12-17/18 — there was no second run to cancel it, and the
  run-level conclusion is `failure` (not `cancelled`), consistent with
  individual job loss rather than a run-level cancel.
- The workflow's own contract responded exactly as designed: the three
  jobs uploaded no swept marker, and finalize refused the baseline
  advance — `swept markers: 100/104 — refusing to advance the
  mutation-baseline ref (cap kill, infra failure, or cancellation)`.
- GitHub-hosted ephemeral runners are lost sporadically to platform
  events; two of the three losses are 90 s apart (07:35:49, 07:37:19),
  the third 2.5 h later — consistent with infrastructure events, not
  with anything in the workflow text.

Operator note: `gh run rerun --failed 50204138900` re-runs only the
failed/cancelled jobs (the 98 green shards are kept) — the cheapest
recovery if a complete sweep's marker count matters soon; otherwise the
next monthly complete sweep supersedes it.

**Rerun-safety evidence (stage-3, from the workflow text)**: the
suggestion is SAFE in correctness terms but only time-boxed useful.

- `finalize` is `needs: [matrix-setup, mutants]` with
  `if: always() && … && !cancelled()`. It FAILED in the original
  attempt (the marker-count refusal), so `rerun --failed` re-runs it;
  `matrix-setup` succeeded and is NOT re-run — its outputs (`scope`,
  `shard_count`) persist across attempts, which is what finalize's
  `want` reads.
- The finalizer's guard is attempt-agnostic by construction: it
  downloads `mutation-swept-*-${{ github.run_id }}` (run_id is stable
  across attempts) with `merge-multiple: true` and counts FILES —
  `find swept-markers -type f | wc -l` — against `shard_count`.
  Attempt-1 markers from kept-green shards and attempt-2 markers from
  re-run jobs count side by side; the push to
  `refs/mutation-baseline/main` targets the run's own `github.sha`
  (reruns always run the original SHA — the swept commit), and the
  advance fires only at exactly 104. A rerun therefore can never
  advance a partial or wrong baseline; any shortfall is the same
  hard refusal.
- Effectiveness caveats: (a) the marker artifacts carry
  `retention-days: 1` — the attempt-1 markers uploaded 2026-12-18 UTC
  expire 2026-12-19, after which a rerun's finalize sees only the
  re-run jobs' markers (≤ 10 of 104) and refuses — safe, but useless
  for the baseline; (b) ui-pure 13/31 is a genuinely >240-min shard
  (240 m 21 s in attempt 1), so its rerun likely gets capped again and
  even a fresh-window rerun would land at 103/104 and refuse.
  Verdict: safe (correctness), unlikely to complete (effectiveness);
  the next monthly complete sweep supersedes it.

## 6. Scope D — the app-core / app-pdf overlap (proposal, NOT applied)

Measured by scoped `--list` runs of the two selectors at `0ec1382a2`
(through `scripts/mutants-gate.sh`, no build):

- The `app-pdf` row (`-p taskboard-app --features pdf-export --file
  commands/mod.rs --file commands/output.rs`) lists **153 mutants** —
  ZERO of them under `src/pdf/`. The family's NAME is misleading: it is
  the two pdf-export COMMAND files, not the pdf tree. (The stage-3
  re-measure confirmed the count at `0ec1382a2`; the originally
  reported 155 was a counting artifact — the memory-gate wrapper's
  banner lines echo the selector's file paths and were picked up by a
  per-file `grep -c`. CI's shard tested exactly 153: 126 caught,
  24 unviable, 3 missed — listing and tested total match.)
- The `app-core` row (the exclude-complement) lists **3440 mutants**, of
  which **271 (7.9 %) live under `src/pdf/`**: `layout.rs` 197,
  `render.rs` 38, `deliver.rs` 24, `measure.rs` 12 (stage-3 re-measure:
  the per-file pdf numbers and the 271 total verified exactly; the
  originally reported 3442 carried the same banner-line artifact,
  3440 real mutants). The pdf tree has never been swept by an enforced
  family — its mutants sit in the `measure`-gate app-core shard.

There is no file overlap (the rows are a disjoint complement); the
overlap is in the NAME and in the GATE: enforced "app-pdf" enforces
nothing pdf, and the 271 pdf mutants ride the measurement window.

Options for the operator (in increasing churn):

1. **Label-only (pure comment/renaming, no selector change)**: rename
   the SPECS row `app-pdf` → `app-commands` (job names, artifact names,
   and the sizing comment follow) and add one comment line to app-core's
   noting it carries the pdf tree (271 mutants ≈ 8 % of its wall).
   Zero behavioural change.
2. **Give the pdf tree its own enforced window**: `app-pdf` becomes
   `--file crates/taskboard-app/src/pdf/*` (271 mutants, sized ~80
   s/mutant → 1 shard ≈ 6 h — needs its own slice arithmetic or 2
   slices), and app-core gains `--exclude crates/taskboard-app/src/pdf/…`
   (3442 − 271 = 3171, ~8 % lighter per shard). The pdf family then
   opens on `measure` like any first sweep and arms with its first
   triage wave. Shard-count arithmetic and the next complete dispatch's
   re-measurement would ride the standard SPECS-comment procedure.
3. Leave as is (the pdf tree stays measure-windowed inside app-core).

This chunk applied nothing (beyond this report); the SPECS table is
untouched.

## 7. Backlog issues opened

- **#2011** — `backlog: the state engine has no defense-in-depth against
  a past timer wake (arm_next_wake's tick floor is load-bearing,
  unguarded)` (labels: backlog, performance, p2, effort:low,
  scope:existing). The §3.1 hazard: the two `+` → `-` mutants are now
  caught by the lib-binary pin, but the catch leans on the pin's
  first-position run plus nextest's fail-fast; the spin itself remains
  an unguarded production shape. Carries the ruling options (loop
  guard / accept the fragility / both). Searched first — no existing
  issue covered it (#1993 is the sweep parent).

## 8. Gates, commits, shifted pins

**Gates — ALL GREEN** (2026-12-19, on the final tree):

- `scripts/memory-gate.sh cargo fmt --all -- --check` → exit 0;
- `scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D
  warnings` → exit 0 (Finished dev profile in 1 m 11 s);
- `scripts/run-quality-gates.sh cargo nextest run --workspace` → exit 0,
  **7194 tests run: 7194 passed**, 65 skipped;
- `scripts/memory-gate.sh cargo test --doc --workspace` → exit 0;
- `scripts/memory-gate.sh cargo deny check` → exit 0
  (advisories ok, bans ok, licenses ok, sources ok).

Zero golden-image changes (no goldens touched).

**Commits** (branch `test/mutation-sweep-followup`):

- `d2bcf8dd6` docs(artifacts): the chunk plan (committed before any
  code or mutants work);
- `f9347d824` test(mutation): the six survivor kills (ui walk-clear,
  state roaming-publish pair + wake pin, app placement refusal);
- `344727fdf` test(state): the a16 bounded receive (the three fixable
  timeouts);
- (this report's commit — the last one on the branch).

**Shifted pins: NONE.** `scripts/mutation-accepted.txt` was NOT edited
(zero edits, zero renumbers). Analysis: this chunk's code inserts sit
at view_state.rs ~11480 (the accepted list's only view_state entry is
at 1952:72 — far above the insert region, byte-identical line),
commands/mod.rs file tail after ~4025 (the placement-refusal test
module — the accepted list has NO commands/mod.rs entries), actor.rs
file tail after ~2370 (no actor.rs entries), and tests/suite/engine.rs
(a16's bounded receive — a test file with no accepted entries). No
pinned file line moved; the checker's next sweep matches exactly.

## 9. PR-ready summary

The 2026-12-18 complete mutation sweep (run 50204138900) left 6 new
survivors in enforced families, 5 timeouts in the state shard, 4 shards
cut short, and a baseline ref that refused to advance. This chunk
closes the survivors and the timeouts with tests, diagnoses the shard
cancellations, and measures the app-core/app-pdf overlap. All six
survivors are now genuinely killed — `clear_today_walk`'s FnValue
mutant by the first test driving the all-collapsed clear arm (the old
"killer" exercised the retarget arm instead), the three
`refuse_not_live_for_placement` mutants by a guard-layer unit test (the
CLI journeys cannot see them: the domain planner carries the identical
guard and rejects with the same wrapped error), and the two
`execute_roaming_publish` mutants by the arm's first state-layer tests
(no state test had ever sent `PublishRoamingSetting`). All five state
timeouts are resolved: three hung on one unbounded
`sync_in.recv().await` in `a16` (now a bounded 60 s receive that fails
typed under pause), and the two `arm_next_wake` `+` → `-` busy-loop
mutants are killed by a start_paused lib-binary pin whose early failure
cancels the suite before the spinning tests start — with the underlying
production hazard (a past wake spins the engine with no bounded-cadence
fallback) filed as issue #2011 for a ruling. The four cancelled shards:
ui-pure 13/31 was the expected 240-min cap; app-core 29/30/32 died to
runner-side loss (no competing run, fail-fast false, run conclusion
`failure`) — the workflow responded correctly (finalize refused at
100/104 markers) and needs no change. The app-core/app-pdf overlap is
measured and proposed, not applied: `app-pdf` sweeps 153 command-file
mutants and ZERO pdf-tree mutants — the 271 `src/pdf/` mutants
(7.9 % of app-core's 3440) ride the measure-gate app-core shard; three
separation options (label-only, a dedicated enforced pdf window, or
leave) are laid out in §6 for the operator. Gates all green (fmt,
clippy -D warnings, 7194/7194 workspace tests, doc tests, cargo deny);
`scripts/mutation-accepted.txt` untouched with zero pin shifts; six
scoped mutants runs through `scripts/mutants-gate.sh` verified every
kill (105 viable mutants, zero timeouts).

## 10. Pointers

- Issue: #1993; sweep run 50204138900 (`fe2aaa0c6`); spin hazard: #2011.
- Plan: `.artifacts/plans/2026-12-19-mutation-sweep-followup-plan.md`.
- Prior chunk: `.artifacts/reports/2026-12-17-mutation-sweep-triage-report.md`.
- Lane law: `docs/testing_strategy.org` §13; `scripts/mutants-gate.sh`;
  `scripts/mutation-accepted-check.sh`; `.github/workflows/mutation-testing.yml`.

## 11. Stage-3 review record (2026-12-19)

Every dispatch claim was re-verified from the source, the workflow, the
run's GitHub data, and one fresh scoped mutants run. Verdicts:

| claim | verdict | evidence |
|---|---|---|
| A1 `clear_today_walk` kill legitimate | VERIFIED | only call site view_state.rs:2610 (the toggle's `None` arm, `Some`-arm retarget sibling at 2609); the new test drives the Timers collapse with the cursor armed, asserts cursor survival through the six earlier toggles and all three cursors (`roster`/`task`/`habit`) `None` after — under the FnValue mutant the roster assert fails typed |
| A2 `refuse_not_live_for_placement` ×3 kill legitimate | VERIFIED | guard-layer test over a booted engine; four postures (live `Ok(())`; deleted/archived/absent → typed `HabitBoardNotLive` naming the exact board). Body removal dies on every refusal leg; guard→`true` dies on deleted+archived (absent still hits `_`); `&&`→`||` dies on the same two legs (`!d \|\| !a` is true for a half-live board). The three postures share one domain variant, distinguished by the `board` payload assert — the correct layer, not a text assert |
| A2 duplicated guard a design smell → backlog? | DECIDED: no issue | the duplication is deliberate and documented at the call site (commands/mod.rs:1160–1168: "the engine's identical guard stays the backstop for the race between this state read and the engine's plan"); the domain twin (command.rs:3669–3679) carries its own typed test (`update_habit_board_refused_typed_when_target_not_live`, command.rs:13896). Both sides are now pinned at their own layers — nothing unowned remains |
| A3 `execute_roaming_publish` ×2 kill legitimate | VERIFIED | direct-call tests with a counting repo + ManualClock (no wall clock; the arm touches no tokio timers, so no pause needed). `995:23` is `if import.applied == 0`: the applied leg's `Ok(Applied)` reply assert kills `==`→`!=` one way (mutant answers `NoOp`, no write); the no-op leg kills it the other (`Ok(NoOp)` + `applies()==0` + no signal all fail when the flip persists). `987:5` (body→`()`) never replies — the dropped oneshot fails `.expect("the arm replies")` in both tests |
| B a16 bounded receive | VERIFIED, no fix | §3.2 stage-3 verdict (house shape, paused-clock auto-advance, green-case cost zero, assert strengthened) |
| B `arm_next_wake` robustness | VERIFIED with fragility PRECISELY scoped | fresh scoped run (§3.1 stage-3 block): 30 mutants, 26 caught, 4 unviable, 0 timeouts; `888:45`/`899:50` in caught.txt; per-mutant log shows the pin failing at 0.010 s, fail-fast cancelling 212/251 tests, exit Failure(100) in 0.9 s. `--no-fail-fast`/`cargo test` would revert to TIMEOUT-via-spin — but fail-fast is CI's committed spelling (workflow test-tool comment, #1570), a per-test `tokio::time::timeout` cannot work (the spin never polls it on the current-thread runtime), and the only spelling-proof kill is the production guard (#2011, operator's). No change implemented |
| B hazard filed as #2011 | VERIFIED | OPEN, labels `backlog, performance, p2, effort:low, scope:existing`, no milestone; body carries the three ruling options |
| C runner-side loss | VERIFIED | workflow: mutants job `timeout-minutes: 240` (line 327), `fail-fast: false` (line 336), concurrency `cancel-in-progress: true` on group `Mutation Testing-refs/heads/main`; `gh run list` shows no second run in the window (50204138900 created 2026-12-18T01:47:58Z is the only one until the 19th); run conclusion `failure` not `cancelled`; job data: ui-pure 13/31 02:18:10→06:18:33 (cap), app-core 32/32 27 min, 30/32 shutdown at 97 min, 29/32 shutdown at 108 min — all far from the cap. Job conclusions now read `failure` (runner-loss signature); the verbatim "shutdown signal" log tails were no longer fetchable at review time (log blob expired) — the conclusions, timings, and the no-competitor check corroborate the diagnosis independently |
| C `rerun --failed` safety | VERIFIED SAFE, time-boxed useful | §5 rerun-safety block (finalizer re-runs — it failed; attempt-agnostic file-count guard; 104-exact advance at the run's own SHA; `retention-days: 1` on markers and the >240-min ui-pure shard make completion unlikely) |
| D overlap counts | VERIFIED with corrections | re-measured at `0ec1382a2` via the two selectors: app-pdf **153** (report said 155 — memory-gate banner lines counted), app-core **3440** (report said 3442 — same artifact), pdf tree **271 exact** (layout 197 / render 38 / deliver 24 / measure 12); 7.9 % holds; §6/§9 corrected |
| E accepted list untouched, zero pin shifts | VERIFIED | `git diff d2bcf8dd6..HEAD -- scripts/mutation-accepted.txt` empty; the list's only view_state entry is `1952:72` (line 259) and every insert sits after it (view_state ~11477, commands/mod.rs tail 4026+, actor.rs tail 2372+, engine.rs test file); no accepted entries exist for commands/mod.rs, actor.rs, or suite/engine.rs — nothing to shift |
| F per-commit builds | VERIFIED | detached `scripts/memory-gate.sh cargo check --workspace --all-targets` at `f9347d824` (Finished 4 m 14 s) and `344727fdf` (Finished 55.7 s), sequential, no suite concurrent, returned to the branch clean |

Gates re-run on the final tree by the review chunk (all green): fmt
`--check` exit 0; clippy `-D warnings` exit 0 (1 m 09 s);
`scripts/run-quality-gates.sh cargo nextest run --workspace` exit 0 —
**7194 run: 7194 passed, 65 skipped** (matches §8's count); doc tests
exit 0; `cargo deny check` — advisories/bans/licenses/sources all ok.
Zero golden files in the branch diff (6 files: plan, report, and the
four code locations).
