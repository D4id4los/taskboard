# [Plan] The B-series `eventually()` deadline wait over engine signals (issue #2202)

- **Date**: 2026-12-22
- **Kind**: chunk plan — test-infrastructure rewrite, single chunk, single
  file. Three-stage protocol (planner → implementer → reviewer); no code
  in this commit.
- **Issue**: https://github.com/D4id4los/taskboard/issues/2202 (`backlog:`
  p3 / testing / backlog / effort:low / scope:existing) — filed from the
  #1998 planning round; this plan is the accepted-work chunk for it.
- **Branch**: `test/eventually-deadline-wait-2026-12-22` (cut at
  `origin/main` = `5277c7b20`). Worktree:
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-eventually-deadline-wait-2026-12-22`.
- **Status**: READY. No ruling needed (§12). Related, untouched by this
  chunk: #2225 (the workspace-wide sleep-poller inventory).

## 1. Premise check (the inventory)

Every claim below was read on this tree at `5277c7b20` (2026-12-22); the
issue's line numbers predate several merges and are repointed here.

**The banned helper.** `eventually(app, pred)` at
`crates/taskboard-app/tests/core/bootstrap.rs:156-168` polls a predicate
over `app.engine.shared_state()` in a loop whose wait primitive is
`tokio::time::sleep(Duration::from_millis(10))`, bounded by an outer
`tokio::time::timeout(Duration::from_secs(60))` and convicted by
`.expect("predicate satisfied within the deadline")`. `AGENTS.md` §5 and
`docs/testing_strategy.org` §6 ban `tokio::time::sleep` in tests outright
(pause/advance or deadline waits only). The helper predates the law's
enforcement and is grandfathered debt — but it is the first thing every
B-series test reader sees, and the #1998 planning round had to warn stage
2 not to copy it (its plan §2 hazard bullet, on branch
`fix/session-config-watcher-2026-12-22`).

**Premise correction (commented on #2202).** The file holds a *second*
banned site the issue does not name: the GateSink delivery poll at
`crates/taskboard-app/tests/core/bootstrap.rs:1038-1044` (test
`notifier_join_is_bounded_with_a_delivery_in_flight`) — the same
`tokio::time::sleep(10ms)`-in-a-loop shape, polling its own fake's
`entered: AtomicBool` under a 30 s timeout. The module doc at
`:7-10` already claims "No sleeps"; this chunk makes that claim true for
the whole file. The chunk therefore covers both sites; the issue's
"rewrite `eventually`" end state is applied to the file's whole debt.

**The callers of `eventually` (complete; `grep -rn "eventually" crates/`
verifies no others in this file).** Four call sites, two tests:

| Site | Test | Predicate | What produces the state |
|---|---|---|---|
| `:276-282` | `b2_seeded_cycle_pulls_and_authenticates` | `last_success.is_some() && boards contain the bound board` | a real sync cycle: engine → sync actor → wiremock HTTP → sqlite → report ingest → publish |
| `:533` | `b7_restart_continuity_with_validators` (first boot) | `last_success.is_some()` | same |
| `:585-591` | `b7` (post-restart cycle 1) | `last_success.is_some() && boards contain the bound board` | same |
| `:598-601` | `b7` (cycle 2) | `phase == SyncPhase::Idle` | same |

All four predicates are **pure in-memory reads of engine-published
state**; the *conditions* they wait for are produced by real IO (the
wiremock cycle, the sqlite persist) that lands **through the engine's
publish**. No caller waits on anything outside `AppState`: no child
processes, no files, no sockets — the wiremock server is only the
producer behind the publish.

**What each caller has at hand.** `app.engine` is an
`EngineHandle` (`crates/taskboard-state/src/actor.rs`) exposing exactly
the sanctioned seams:

- `subscribe()` (`actor.rs:205`) — a
  `tokio::sync::broadcast::Receiver<EngineSignal>`. Every state publish
  sends `EngineSignal::StateUpdated` (`actor.rs:852-856`), and `publish`
  (`actor.rs:863`) swaps the ArcSwap **before** signalling, so a woken
  reader always sees fresh state — the order is pinned by
  `publish_signals_only_after_the_swap_is_visible` (the spy-sink test).
- `shared_state()` (`actor.rs:219`) — the lock-free read side the
  predicates already use.

**The tree's own sanctioned shape.** Production
`wait_for_boot_pull` (`crates/taskboard-app/src/bootstrap.rs:2037-2083`)
is exactly this wait: `engine.subscribe()`, loop { predicate on
`shared_state().load_full()` … `signals.recv()` under a bounded
timeout } — no sleep, each iteration awaiting a real event. The
settle-contract pins at `tests/core/bootstrap.rs:1326-1375` drive it
under the paused clock. The #1998 plan's §2 hazard bullet names the two
sanitized wait shapes for this suite: "an event-source `recv` under
`tokio::time::timeout` … and a deadline poll whose iterations await real
IO … never a bare sleep". The clock class of the B-series is the §6.1
boot-level standing exception (real sqlite pools — no pause()), so the
wait must tolerate real time: the recv shape does, because each
iteration awaits the real broadcast event.

**Out of scope.** The workspace holds ~45 further `tokio::time::sleep`
sites in other suites (state common, e2e_hermetic siblings, docker/live
tiers, CLI/subprocess tiers, files-sync convergence), in three distinct
clock classes. They are catalogued in #2225 and are NOT this chunk —
this chunk is the one file the issue names. (For calibration: the
sibling `eventually` copies — `taskboard-state/tests/common/mod.rs:393`,
`sync_pair.rs:146`, `e2e_hermetic.rs:181`, `it_docker.rs:282` — stay
untouched; `e2e_hermetic` is already fully sanctioned (explicit
`advance`), the others are #2225's material.)

## 2. Measured reality (binding decisions)

**D1 — Rewrite, not delete.** The issue offers "rewrite over a
sanctioned shape, or delete if callers migrate to per-test waits".
Deletion would inline four copies of the same wait into B2/B7 and make
every future B-test re-derive it; the callers legitimately wait for
async sync-cycle effects on engine state, and a shared helper over the
engine's own event source is the DRY, reviewable form. Decision:
rewrite in place, signature unchanged
(`async fn eventually(app: &App, pred: impl Fn(&taskboard_domain::AppState) -> bool)`),
all four call sites byte-identical.

**D2 — The shape: engine-signal subscription (the issue's first
proposed option).** The new body subscribes to the engine's broadcast
bus *before* the first predicate read (so no wakeup can be lost), then
loops: check `pred` on `shared_state().load_full()`, on `false` await
`signals.recv()`. The outer `tokio::time::timeout(Duration::from_secs(60))`
and the `.expect("predicate satisfied within the deadline")` conviction
are kept byte-identical. Arms:

- `Ok(_)` / `Err(Lagged)` → loop: re-check the predicate. A lagged
  receiver lost *signals*, never *state* — the loop re-reads the whole
  snapshot each iteration, so a lag window cannot miss the predicate
  going true.
- `Err(Closed)` → panic immediately
  (`"engine stopped before the predicate was satisfied"`). Reachable
  only if the engine died while the predicate is unsatisfied — no future
  publish can satisfy it then. The old shape hot-spins `recv`'s
  immediate `Closed` error until the 60 s deadline and then panics with
  the deadline message; the new arm fails faster with a named cause.
  No B-series assertion is touched (all four callers run with the app
  alive, so the arm is unreachable in green runs).

Why not the other sanctioned shapes: the real-IO deadline poll (#1998
REPL db read-back idiom) is for state that changes *without* the engine
publishing (files, subprocess output) — every predicate here rides an
engine publish; the bounded yield loop (`0..2_000`) still polls and
burns iterations. The recv shape has zero polling: the loop wakes only
on publishes (plus the one initial read that covers pre-subscription
state).

**D3 — The GateSink poll becomes an event.** `GateSink`'s
`entered: std::sync::atomic::AtomicBool` field (its only readers are the
`deliver` store at `:952-953` and the poll load at `:1039`) becomes
`entered: tokio::sync::Notify`; `deliver` calls
`self.entered.notify_one()` at the same point where the store was
(before parking on the release receiver, so the notification still
proves the delivery is *in flight* when shutdown starts). The test's
wait becomes
`tokio::time::timeout(Duration::from_secs(30), sink.entered.notified()).await.expect("the delivery entered the gate")`
— timeout and expect message unchanged. Race-free by `Notify`'s permit
semantics: a `notify_one` fired before the test awaits `notified()` is
stored and released to the later waiter. The observed fact is identical
("the delivery entered the gate") but the await fires *at* the entry
instead of observing it up to 10 ms late.

**D4 — Semantics preservation contract.** For every caller: same
predicate, same deadline, same conviction message, same wall-clock
class (real time — §6.1 boot-level exception, no pause() involvement),
same pass/fail meaning. The only change is the wait primitive: an
event receive replaces a timed sleep. A test that passed before passes
after; a test that failed before fails after (at the same expect).

**D5 — Scope is the one file.** Both sites in
`crates/taskboard-app/tests/core/bootstrap.rs`; no other file, no
production code, no sibling helpers (#2225), no signature changes, no
new tests. This is stage-1-measured scope, matching the issue; the
premise correction (two sites, not one) is commented on #2202 and does
not widen the chunk beyond the file.

**D6 — No test is added or deleted.** AGENTS §5 forbids testing
helpers; the `eventually` rewrite is proven by the preservation proof
and the bite experiments (§4), not by a new unit test. The affected
tests are named in §4/§5; their set is unchanged by the diff.

## 3. The whole allowed diff

Exactly one file: `crates/taskboard-app/tests/core/bootstrap.rs`.
Three hunks, nothing else — no signature change, no caller edits, no
new `use` lines (the `RecvError` path is spelled inline; `tokio`'s
`sync` feature is already exercised by the file's `oneshot` use at
`:931`).

**Hunk 1 — the helper (`:156-168`), before:**

```rust
/// Polls `pred` against the app's shared state under a deadline.
async fn eventually(app: &App, pred: impl Fn(&taskboard_domain::AppState) -> bool) {
    tokio::time::timeout(Duration::from_secs(60), async {
        loop {
            if pred(&app.engine.shared_state().load_full()) {
                return;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("predicate satisfied within the deadline");
}
```

**Hunk 1 — after (the whole new body):**

```rust
/// Polls `pred` against the app's shared state under a deadline. The
/// wait is event-driven: every state publish signals the engine's
/// broadcast bus (`EngineSignal::StateUpdated`, sent only after the
/// ArcSwap swap — `taskboard_state`'s `publish`), so each iteration
/// awaits a real event and nothing sleeps (AGENTS §5, testing_strategy
/// §6). Subscribe happens before the first predicate read, so no
/// wakeup can be lost.
async fn eventually(app: &App, pred: impl Fn(&taskboard_domain::AppState) -> bool) {
    let mut signals = app.engine.subscribe();
    tokio::time::timeout(Duration::from_secs(60), async move {
        loop {
            if pred(&app.engine.shared_state().load_full()) {
                return;
            }
            match signals.recv().await {
                // A publish landed — or some were lost to receiver lag;
                // the loop re-reads the whole state, so a lagged window
                // cannot miss the predicate going true.
                Ok(_) | Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {}
                // The engine is gone: no future publish can satisfy the
                // predicate. Convict now instead of hot-spinning recv's
                // `Closed` error until the deadline.
                Err(tokio::sync::broadcast::error::RecvError::Closed) => {
                    panic!("engine stopped before the predicate was satisfied")
                }
            }
        }
    })
    .await
    .expect("predicate satisfied within the deadline");
}
```

**Hunk 2 — the fake (`:928-932` struct, `:952-953` store).** The field
`entered: std::sync::atomic::AtomicBool` becomes
`entered: tokio::sync::Notify` (with the doc comment from D3); in
`deliver`, the `self.entered.store(true, …)` pair becomes
`self.entered.notify_one();` at the same point (before the release
receive). `Notify` implements `Debug` + `Default`, so the derives stay.

**Hunk 3 — the wait (`:1038-1044`), before:**

```rust
    tokio::time::timeout(Duration::from_secs(30), async {
        while !sink.entered.load(std::sync::atomic::Ordering::SeqCst) {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the delivery entered the gate");
```

**Hunk 3 — after:**

```rust
    tokio::time::timeout(Duration::from_secs(30), sink.entered.notified())
        .await
        .expect("the delivery entered the gate");
```

**Also allowed**: adjusting the module doc (`:7-10`) so the
"Determinism" sentence names the signal-driven wait accurately (its
"No sleeps" claim becomes true; the sentence may be reworded to say the
waits are event receives and bounded timeouts — no other prose churn).

**Explicitly not in the diff**: any change to the four predicate
closures, the expect messages, the deadlines (60 s / 30 s), the other
B-tests, any production file, any sibling helper.

## 4. Proof protocol (stage 2 pastes into the commit body)

This is test-infrastructure work: there is no RED/GREEN pair, because
no behaviour changes and no test is added (D6). The proof is a
GREEN-side preservation proof plus two bite experiments. All quote
verbatim in the `test(app)` commit body.

1. **Caller inventory before/after.** On the stub-commit tree (before)
   and on the final tree (after): `grep -n "eventually(&app" crates/taskboard-app/tests/core/bootstrap.rs`
   → the same four sites (`:276`, `:533`, `:585`, `:598` — line numbers
   may shift only by Hunk-1's own delta). The diff shows zero changed
   lines inside any predicate closure. Quote both greps and the
   `git diff` hunk headers.

2. **Test-set preservation.**
   `scripts/memory-gate.sh cargo nextest list -p taskboard-app --test app_core`
   before and after → identical test sets (same count, same names, no
   skips added). Quote both counts.

3. **The pass set.** The three tests whose behaviour the hunks can
   reach — `bootstrap::b2_seeded_cycle_pulls_and_authenticates`,
   `bootstrap::b7_restart_continuity_with_validators`,
   `bootstrap::notifier_join_is_bounded_with_a_delivery_in_flight` —
   plus the rest of the touched crate, green on both sides:
   `scripts/run-quality-gates.sh cargo nextest run -p taskboard-app`.
   Quote the pass/fail counts before (stub tree) and after.

4. **Bite A — the deadline still convicts, and the wait truly waits**
   (scratch patch, never committed; restored byte-exact afterwards):
   in the same scratch edit, change one predicate to `|_| false` and
   shrink the helper's deadline `60` → `1`; run
   `scripts/memory-gate.sh cargo nextest run -p taskboard-app --test app_core b7_restart_continuity_with_validators`.
   Expected: FAIL, the panic message "predicate satisfied within the
   deadline" after ~1 s. Interpretation: if the new wait were a no-op
   (returned without waiting for a satisfying publish), the never-true
   predicate would return immediately and the test would *pass* — the
   failure proves the wait blocks on signals and the deadline still
   bites. Single revert (the scratch patch) re-greens the test.

5. **Bite B — the GateSink wakeup carries the weight** (scratch patch,
   never committed; restored byte-exact): delete the
   `self.entered.notify_one();` line from `deliver` and shrink the
   wait's `30` → `2`; run
   `scripts/memory-gate.sh cargo nextest run -p taskboard-app --test app_core notifier_join_is_bounded_with_a_delivery_in_flight`.
   Expected: FAIL at the expect "the delivery entered the gate" after
   ~2 s. Single revert re-greens.

6. **Timing sanity (recorded, not asserted).** The three touched
   tests' nextest wall times before/after are recorded in the report.
   The event-driven wait is strictly faster than a 10 ms poll (no
   quality ceiling: this is an observation, never an assertion).

## 5. Local gate (touched crate; the workspace suite is CI's)

- Pre-commit hooks run on every commit (fmt, workspace clippy through
  the memory gate, slint token lint, digest check) — never
  `--no-verify`.
- Touched-crate suite through the wrapper:
  `scripts/run-quality-gates.sh cargo nextest run -p taskboard-app`
  (backgrounded; commit all landed work first). The dispatcher owns
  the full `--workspace` suite between stages; CI's Code Coverage job
  is the coverage oracle — the coverage trio never runs locally.
- Format/dependency checks that compile nothing run preflight:
  `scripts/memory-gate.sh --preflight cargo fmt --all -- --check`,
  `scripts/memory-gate.sh --preflight cargo deny check`.
- Every cargo invocation routes through `scripts/memory-gate.sh`;
  `CARGO_TARGET_DIR` exports scheme-D per-branch automatically in an
  agent worktree (`scripts/target-dir-for-branch.sh`); never bare
  cargo, never `cargo mutants` (not a mutation chunk — §10 operator
  ruling 2026-12-16), no coverage trio.
- **SonarCloud duplication stand-in** before the report and again
  before the PR opens:
  `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"`
  — pass iff exit 0 and no `counted:` line reports more than 0 new
  lines; quote the exact lines. Risk note: the new helper body's
  closest unchanged twins (state `common/mod.rs:393`, `sync_pair.rs:146`,
  production `wait_for_boot_pull`) differ in identifiers and structure;
  identifiers are not normalized by the gate, so any flag is broken by
  a local identifier change — but verify, never assume.
- CI-env law: the diff reads no `TASKBOARD_*` variable and touches no
  config/env/settings handling, so the `TASKBOARD_PTY_TEST_GAP_LOG`
  pre-PR suite run is not required for this chunk (AGENTS-RULES, CI's
  environment note).

## 6. Golden ledger

**No goldens change.** The diff touches only
`crates/taskboard-app/tests/core/bootstrap.rs` — no UI-crate source, no
`ui/` or `crates/taskboard-ui-slint/tests/` path, no named accessible
element, no golden PNG / `.geometry.toml` sidecar / golden-ledger row.
Expected golden delta: zero, with cause "no UI surface in the diff".
The PR is therefore not held for render review.

## 7. UX-gate statement

**No user-visible change** — the chunk adds no verb, badge, view, or
setting a human can perceive or act on; it rewrites test-infrastructure
waits inside one hermetic test file. Exempt from the UX journey law
under AGENTS §7's engine/storage/sync-internals carve-out (a test suite
is not a surface; `scripts/ux-coverage.sh` has no plan to gate and is
not run). No HTML mockup sheet (no visual/UX proposal exists).

## 8. Stage 2 prompt

```text
You are the stage-2 IMPLEMENTATION agent for the issue-#2202 chunk ("the
B-series eventually() deadline wait over engine signals", branch
test/eventually-deadline-wait-2026-12-22) of D4id4los/taskboard.

READ FIRST, IN THIS ORDER:
1. /var/tmp/tbdisp-verify/AGENT-RULES.md — the dispatcher's binding rules
   for every stage agent.
2. Your stage digest .artifacts/templates/stage-digests/implementer.md,
   then the chunk plan .artifacts/plans/2026-12-22-eventually-deadline-wait-plan.md
   (§1 premise, §2 decisions D1-D6 — binding, §3 the whole allowed diff,
   §4 the proof protocol, §5 gates, §12 ruling status), then AGENTS.md §5
   and docs/testing_strategy.org §6.

WHERE YOU WORK
- Worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-eventually-deadline-wait-2026-12-22
  (recreate on the branch if missing; if that branch's PR already landed,
  use <branch>-v2 off fetched origin/main instead). THE CWD TRAP: your
  shell resets cwd on EVERY command — every command starts with
  cd <that worktree> && . Check `git rev-parse --abbrev-ref HEAD` and
  `git status --short` before touching anything. NEVER read or measure
  code in /home/viktoria/src/taskboard — that main checkout is stale.

THE LONG-COMMAND DISCIPLINE (binding, restated verbatim from the dispatch
law): a subagent is killed after ~600s without observable activity. The
coverage trio never runs inside a subagent — your gate is the pre-commit
hooks plus scripts/run-quality-gates.sh cargo nextest run -p taskboard-app
(flock-safe; background + useful work between polls; commit all landed
work BEFORE any wait). Flock deferral: when a gate lock is contended and
no other useful work remains, never block — commit, report "gate
deferred: lock held by <holder>", end the stage. Any command you expect
over ~5 minutes runs backgrounded. EVERY cargo invocation routes through
scripts/memory-gate.sh (never bare cargo, never --no-verify); commands
that compile nothing (fmt, cargo deny) run in --preflight mode. Never
run cargo mutants (operator ruling 2026-12-16 — not a mutation chunk);
no coverage trio locally (CI's Code Coverage job is the oracle).

THE TASK (exactly the plan; do not re-plan it):
- Apply §3's three hunks to crates/taskboard-app/tests/core/bootstrap.rs
  and nothing else: the signal-driven eventually body (D2), the
  GateSink Notify field + notify_one (D3), the notified() wait (Hunk 3),
  the module-doc touch-up. No signature change, no caller edits, no new
  use lines, no deadline or expect-message change, no other file.
- NO SLEEPS: the ban this chunk restores (AGENTS §5,
  testing_strategy.org §6) applies to your diff too — the new wait is
  an event receive under the existing timeout; never add a sleep.
- The diff must leave all four predicate closures, the 60s/30s
  deadlines, and every expect message byte-identical. A weakened
  assertion is a failed review.

PROOF (§4 — paste verbatim into the commit body):
1. Caller greps before/after (same four sites, closures unchanged).
2. nextest list before/after (identical sets).
3. scripts/run-quality-gates.sh cargo nextest run -p taskboard-app —
   green before (on the stub tree) and after; quote counts.
4. Bite A: scratch-patch one predicate to |_| false and the deadline
   60 -> 1, run b7 through the gate, quote the failure, restore
   byte-exact (git diff must be empty after).
5. Bite B: scratch-remove the notify_one line, deadline 30 -> 2, run
   notifier_join... through the gate, quote the failure, restore
   byte-exact.
Bites are never committed; only the three-hunk diff is.

DUPLICATION GATE: before reporting, run
  python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"
Pass iff exit 0 AND no counted: line reports more than 0 new lines.
Quote the exact lines in your report; fix a flag by changing local
identifiers (identifiers are not normalized), then re-run.

COMMIT: one commit, subject
  test(app): the B-series eventually waits on engine signals, not sleeps (#2202)
with a body recording the §4 evidence. Every commit must build and pass
hooks on its own (rebase-merge hygiene).

BOUNDARIES: no push, no PR, no worktree removal, never touch main,
never scripts/worktree-doctor.sh. Out-of-scope findings become backlog:
issues (search first with gh issue list --search) or comments on
existing ones; report the numbers.

REPORT (evidence first): every gate command verbatim with exit code and
pass/fail counts; the bite outputs; the dupscan lines; tests touched
(none added/deleted — say so); goldens touched (none — say so); a facts
digest with file:line per decision; every deviation from the plan and
why. Times from date.
```

## 9. Stage 3 prompt

```text
You are the stage-3 REVIEW agent for the issue-#2202 chunk ("the
B-series eventually() deadline wait over engine signals", branch
test/eventually-deadline-wait-2026-12-22) of D4id4los/taskboard.

READ FIRST, IN THIS ORDER:
1. /var/tmp/tbdisp-verify/AGENT-RULES.md — the dispatcher's binding rules.
2. Your stage digest .artifacts/templates/stage-digests/reviewer.md, then
   the chunk plan .artifacts/plans/2026-12-22-eventually-deadline-wait-plan.md
   (§2 decisions, §4 proof protocol — the implementer's evidence block you
   receive carries its §4 results, §5 gates) and AGENTS.md §5.

WHERE YOU WORK
- Worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-eventually-deadline-wait-2026-12-22.
  THE CWD TRAP: every command starts with cd <that worktree> && .
  Verify branch + clean tree first. Never read or measure code in
  /home/viktoria/src/taskboard.

THE LONG-COMMAND DISCIPLINE (binding, restated verbatim from the dispatch
law): your scope ENDS at PR-open — push the branch and open the PR, then
stop; the dispatcher owns gh pr checks --watch, the mergeStateStatus
CLEAN verification, teardown, and issue closures. The coverage trio never
runs inside a subagent — your gate is the pre-commit hooks plus
scripts/run-quality-gates.sh cargo nextest run --workspace. Any command
over ~5 minutes runs backgrounded; commit all landed work BEFORE any
wait; flock deferral when a gate lock is contended and no other useful
work remains. EVERY cargo invocation routes through
scripts/memory-gate.sh; never --no-verify; never cargo mutants.

START: rebase onto main first — git fetch origin --prune, then rebase
the branch onto origin/main (drop already-merged duplicates per the
rebase dance; resolve only real conflicts), push --force-with-lease if
history was rewritten. Review the full branch diff versus the
POST-REBASE base (three-dot).

FUNCTIONAL FOCUS — the invariants that could silently break; check each:
1. The diff is exactly the plan §3's three hunks in the one file
   crates/taskboard-app/tests/core/bootstrap.rs (plus the module-doc
   touch-up) — no production file, no sibling helper, no new test.
2. All four predicate closures (b2 :~276, b7 :~533/:~585/:~598) are
   byte-identical to origin/main's; the 60s/30s deadlines and the two
   expect messages are unchanged. Any loosening is a finding.
3. grep -n "tokio::time::sleep" crates/taskboard-app/tests/core/bootstrap.rs
   returns NOTHING — the file's whole debt is gone (the premise
   correction: two sites, not one).
4. The Closed arm exists (no hot-spin on a dead engine) and panics with
   the engine-gone message; Lagged re-checks the predicate.
5. The GateSink notify_one fires BEFORE the delivery parks on the
   release receiver (the in-flight proof ordering).
6. Test set unchanged: nextest list matches origin/main's for
   -p taskboard-app --test app_core.
Evidence blocks you hold (from stage 2's report) are claims, not proof:
the dispatcher's worktree verification already happened; re-run a
command only if you doubt a specific result — name the doubt first.

CODE-QUALITY MANDATE (verbatim): beyond functional review, evaluate
(a) code quality: naming, comment discipline (comments state
constraints, not narration), idiomatic use of the approved stack, no
dead code or speculative generality, test quality per AGENTS §5;
(b) the Single Responsibility Principle: the crate-role boundaries of
AGENTS §2 are the SRP line — a boundary violation is an SRP violation;
(c) a single level of abstraction per function body: a function either
orchestrates named operations or works in primitive data, never mixes.
Findings are fixed on the branch like any other finding (amend/reword,
no duplicate-subject fixups; a fix with a failing-first check where
applicable).

GATES before handoff: pre-commit hooks +
scripts/run-quality-gates.sh cargo nextest run --workspace; plus the
dupscan stand-in
  python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"
(pass iff exit 0 and no counted: line > 0 new lines; quote the lines).
No coverage trio. No cargo mutants.

SHIP: push the branch (--force-with-lease when needed, never plain
--force), open the PR to main with gh. PR title:
  test(app): the B-series eventually waits on engine signals, not sleeps (#2202)
Body: Closes #2202; mention #2225 as related, untouched by this PR (do
NOT put a close keyword before #2225). No goldens changed (state so).
Then STOP — no check-watching, no merge, no issue comments, no
worktree removal (the dispatcher owns all of that).

BACKLOG DUTY: out-of-scope findings become backlog: issues (search
first) or comments on existing ones; report the numbers.

REPORT: verdict; findings (functional + mandate); what you fixed; the
dupscan lines; PR URL; the exact diff shape vs the plan; deviations
with reasons. Times from date.
```

## 10. PR title, merge class, closes

- **PR title**: `test(app): the B-series eventually waits on engine signals, not sleeps (#2202)`
- **Merge class**: ordinary single-commit PR targeted at `main`,
  rebase-merge, no stack. Commit subject
  `test(app): the B-series eventually waits on engine signals, not sleeps (#2202)`
  — one commit, rebase-merge hygiene (stands alone, hooks pass).
- **Closes line**: `Closes #2202` (the chunk's own issue). `#2225` is
  named in the body as *related, untouched* — never after a close
  keyword. No milestone (unscheduled-queue issue; the merge is the
  schedule).
- **Not held**: no golden/sidecar/ledger change, no keyboard-interaction
  change.

## 11. Risks

- **R1 — a wakeup races the predicate**: impossible by construction —
  the loop re-checks the predicate *first* on every iteration; a
  received signal only causes the next check. The pre-loop subscribe
  plus the initial check cover pre-subscription publishes.
- **R2 — receiver lag**: `Lagged` loses signals, never state; the loop
  re-reads the whole snapshot, so a lag window cannot strand the wait
  past a satisfied predicate.
- **R3 — the Closed arm's stricter failure**: immediate panic instead
  of a 60 s hot-spin then panic. Unreachable in green runs (all four
  callers run while the app is alive); strictly faster diagnosis if a
  future test breaks the engine mid-wait. No assertion touched.
- **R4 — Notify permit semantics**: a notify_one before the waiter
  registers is stored (one permit), so the GateSink wakeup cannot be
  missed; a second delivery already panics at
  `expect("only one delivery is gated")` — unchanged.
- **R5 — slower suite?** The event-driven wait cannot be slower than a
  10 ms poll; recorded in the report (§4 item 6), never asserted.
- **R6 — duplication gate**: the new body's nearest unchanged twins
  differ in identifiers/structure; dupscan before report and before PR
  (§5) verifies rather than assumes; a flag is broken by local
  identifier changes.
- **R7 — box contention**: the lane's clippy hook queued behind another
  lane's build at plan time (measured: the stub commit's hook waited
  151 s for the memory-gate lock). Stage 2 commits first, backgrounds
  every gate, and defers on contention per the long-command discipline.

## 12. Needs a ruling

**None.** Reason: the adopted shape is the issue's own first proposed
end state ("a broadcast / engine-event receive under the existing
timeout"), already catalogued as sanctioned by the #1998 plan's hazard
bullet ("an event-source `recv` under `tokio::time::timeout`") and
structurally identical to production's `wait_for_boot_pull`
(`bootstrap.rs:2037`) — applying an established shape, not making
policy. The GateSink fix (D3) is the same law applied to a test fake,
with no alternative worth a ruling (a poll-free event is strictly
stronger). The genuinely open policy questions — whether the no-sleep
law reaches the live/docker/subprocess tiers and the paused-clock sleep
pollers — are outside this chunk's file and are parked with the operator
via #2225 (its class-2 and class-3 lists carry the decision-ready
inventory). If the dispatcher prefers the narrower reading of the issue
(`eventually` only, GateSink poll left for #2225), strike Hunk 2/3 from
§3 and Bite B from §4 — the chunk still closes #2202.
