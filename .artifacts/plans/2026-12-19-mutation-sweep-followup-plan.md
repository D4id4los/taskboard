# Mutation sweep follow-up — 6 enforced survivors + 5 state timeouts + shard cancellations + app-core/app-pdf overlap (chunk plan)

Date: 2026-12-19. Owner: dedicated mutation-test chunk (issue #1993, the
2026-12-18 comment's follow-up list). Worktree:
`taskboard-WT-test-mutation-sweep-followup`, branch
`test/mutation-sweep-followup` (at `origin/main` `0ec1382a2`). Inputs:
sweep run
[50204138900](https://github.com/D4id4los/taskboard/actions/runs/50204138900)
(2026-12-18, complete, `main` @ `fe2aaa0c6`; coordinates unchanged at
`0ec1382a2` — the six commits between touch only ui tests/goldens and
`adapter/effects.rs`); lane law `docs/testing_strategy.org` §13; method
and format: the 2026-12-17 triage chunk (plan + report).

## Scope

1. **A — the 6 new survivors in ENFORCED families**, each exactly one of
   kill / real-bug-fix / propose-accept (the operator owns accept-list
   edits; this chunk never touches `scripts/mutation-accepted.txt`):
   - `view_state.rs:2635:9` — `replace ViewState::clear_today_walk with
     ()` (ui-pure; the 2026-12-17 chunk REPORTED it killed — find why
     the claimed kill does not catch, then kill genuinely).
   - `commands/mod.rs:1185:5` (body → `Ok(())`), `:1188:20` (guard →
     `true`), `:1188:31` (`&&` → `||`) in
     `refuse_not_live_for_placement` (app-pdf).
   - `actor.rs:987:5` (body → `()`), `:995:23` (`==` → `!=`) in
     `execute_roaming_publish` (state).
2. **B — the 5 TIMEOUTS in the state shard** (from the shard artifact's
   `timeout.txt`): `actor.rs:888:45` and `:899:50` (`+` → `-` in
   `arm_next_wake`), `:1199:39` (`&&` → `||` in `execute_journaled`),
   `:1221:5` (`forward_sync_now -> bool` with `true` AND with `false` —
   the 5th, identified from the artifact). For each: find the hanging
   test / mechanism; fix the test (bounded, deterministic) or report the
   production hazard.
3. **C — diagnose the 3 cancelled app-core shards** (29, 30, 32 of 32;
   shutdown at 27/97/108 min, not the 240-min cap) and the cap-killed
   ui-pure 13/31, from the workflow + job logs; fix a workflow defect if
   there is one, else say runner-side.
4. **D — the app-core / app-pdf overlap**: measure what each selector
   really covers (mutant counts), propose the separation (do not apply
   beyond a pure label/comment fix), operator decides.

## Diagnoses at plan time (to verify by implementation)

- **A/ui (2635:9)**: the claimed kill (`a_roster_focused_walk_clears_
  when_the_timers_section_collapses`, view_state.rs:11438) actually
  exercises the RETARGET arm (`Some(row) => focus_today_row`) — after
  the Timers collapse the fixture still has tasks + habits visible, so
  `focused_rows` is non-empty and `clear_today_walk` is NEVER called.
  Its only call site (view_state.rs:2610) fires iff `focused_rows` is
  empty after the collapse. The FnValue mutant (body → `()`) is
  therefore unobserved. Kill: a test that collapses every section
  (the five task keys + Habits + Timers) so `today_rows` returns `[]`,
  drives the toggle's `None` arm, and asserts the walk is fully
  disarmed (`walk_focus()` all `None`). Under the mutant the roster
  cursor survives → the typed assert fails.
- **A/app (1185/1188)**: the existing CLI journey tests
  (`cli_habit_board.rs`, all three refusal legs) cannot distinguish the
  mutants because the DOMAIN planner carries the identical guard
  (command.rs:3669–3679) — under every mutant the dispatch proceeds and
  the ENGINE rejects with the same wrapped
  `CommandError::Engine(Rejected(HabitBoardNotLive))` the app guard
  would have produced. Kill at the function's own layer: a
  `#[cfg(test)]` unit test in `commands/mod.rs` that calls
  `refuse_not_live_for_placement` against a booted engine whose
  repository holds a live, a deleted, and an archived board: `Ok(())`
  for the live board, typed `HabitBoardNotLive` refusal for each of
  absent/deleted/archived. FnValue dies on every Err leg; guard→true
  dies on deleted+archived; `||` dies on deleted+archived (both legs
  satisfy `!d || !a`).
- **A/state (987/995)**: `execute_roaming_publish` is unreachable from
  the state crate's tests — no state-layer test sends
  `StateCommand::PublishRoamingSetting` (only app-side producers
  exist). Kill at the actor seam: direct-call tests in `actor.rs`'s
  existing `#[cfg(test)]` module (the `us2_s1…` pattern,
  EngineCore + `execute_roaming_publish` + a oneshot reply):
  - applied leg: a fresh key adopts → reply `Ok(Applied)`, the row is
    in `core.app().roaming`, the persist batch hit the repo (counting
    wrapper). Kills 987 (no reply → the dropped oneshot errors the
    await) and 995 (`!=` takes the no-op branch → `Ok(NoOp)`).
  - no-op leg: an identical republish (same value, same clock) →
    `Ok(NoOp)`, zero new repo applies. Kills 995's flipped branch
    (persist + `Ok(Applied)` under the mutant).
- **B (888:45 / 899:50)**: the `+` at 888 IS the anti-busy-loop clamp
  the function's own doc describes (actor.rs:874–877): under `+` → `-`
  the floor (or the due instant) lies behind `now`, `sleep_until` fires
  immediately, the post-wake re-arm recomputes the same past instant on
  a frozen/paused clock, and the engine loop spins without a yield
  point — every timer-armed test in the package starves (the reminders
  suites' advance-loop `eventually` cannot be scheduled either), the
  whole mutant run hangs, cargo-mutants classifies TIMEOUT. No
  test-side fix can remove this hang (the spin starts in the engine
  boot before any test interaction), so these two are **production
  hazards** per the dispatch's B route: report the unbounded wait
  prominently, propose the defensive fix for an operator decision, and
  pin the clamp law at the function's own layer — a `#[cfg(test)]
  start_paused` unit test calling `arm_next_wake` directly and
  asserting the returned wake never lies behind `tokio::time::
  Instant::now()` (floor leg kills 888; the honored-future-deadline leg
  kills 899). Verified by hand-applied mutant flips (edit, nextest the
  unit test through the memory gate, revert) — the full-suite mutants
  run still times out until the hazard is ruled, which the report
  states.
- **B (1199:39)**: `enqueued_ops && forward_sync_now(…) &&
  mark_bound_syncing(…)` → `||` short-circuits the nudge away whenever
  the batch carried ops: the op-carrying command's nudge never lands
  and the awaiting test hangs. Identify the exact hanging test(s) from
  the scoped run's log, then give the await a deadline that works under
  paused time (the reminders.rs sanctioned advance-loop shape), so the
  mutant FAILS fast instead of hanging the run.
- **B (1221:5 ×2)**: `forward_sync_now` → `false` drops the
  NetworkRestored/ConnectorRestored (and RequestSync) nudges — a test
  awaiting the nudge hangs; → `true` answers `SyncRequested` without a
  connector / marks bound boards without a nudge — the mismatching
  assert may sit behind a hanging test. Same identification + bounded
  fix, then verify CAUGHT by scoped re-runs.
- **C**: diagnosed from the run's job data (evidence in the report):
  run 50204138900 is the ONLY Mutation Testing run in the window
  (no concurrency-group competitor), `fail-fast: false`, run-level
  conclusion `failure` (not `cancelled`); jobs 32/32 and 30/32 died
  mid-run 90 s apart (07:35:49 / 07:37:19 UTC, "The runner has received
  a shutdown signal", `ERROR interrupted phase=Test`) and 29/32 the
  same way at 10:12:22 — ephemeral-runner loss, not a workflow defect.
  ui-pure 13/31 is the expected 240-min cap kill (02:18:10 → 06:18:33).
  finalize refused the baseline advance with `swept markers: 100/104`
  exactly as designed — nothing to fix in the workflow.
- **D**: measured via scoped `--list` runs of the two selectors;
  proposal (not applied): rename the `app-pdf` family label to what its
  selector really sweeps (the two command files) and/or give `src/pdf/`
  its own window — the operator decides.

## Method

- TDD per kill: write the test, see it fail under the mutant (scoped
  `scripts/mutants-gate.sh … --in-place --timeout-multiplier 2.0
  --test-tool nextest --test-workspace=false -p <pkg> --file <path>
  --re '<unanchored pattern>'`, one run at a time, tree committed
  before every run, `mutants.out` deleted after), see it pass on clean
  code (targeted nextest through `scripts/memory-gate.sh`).
- B hangs: scoped run → read `mutants.out/log` for the in-flight
  (never-finished) tests → bounded-wait fix → scoped re-run must show
  the mutant CAUGHT (or the hazard documented for 888/899).
- No sleeps; `tokio::time::pause`/`advance` only; typed/structural
  asserts; no text assertions; no quality ceilings; lowest layer; new
  tests named for the behaviour.
- Every other cargo command through `scripts/memory-gate.sh`; full
  suite only as `scripts/run-quality-gates.sh cargo nextest run
  --workspace`; mutants ONLY via `scripts/mutants-gate.sh`, always
  `--file` + unanchored `--re`, foreground with a generous tool
  timeout, never wrapped in `timeout`, never re-run the same failure
  twice without diagnosis.
- `scripts/mutation-accepted.txt` NOT edited; any pin-line shifts in
  pinned files reported as old→new for the dispatcher. Zero golden
  changes (a golden change ⇒ STOP).
- Out-of-scope discoveries → search first, then `backlog:` issues.

## Acceptance

- [ ] A: each of the 6 survivors has a run-level verdict (killed /
      real bug / proposed-equivalent verbatim for the operator) with
      scoped-run evidence in the report.
- [ ] B: each of the 5 timeouts has a per-timeout outcome (test fixed
      → CAUGHT, or production hazard documented) verified by a scoped
      run.
- [ ] C: the cancellation diagnosis with log evidence in the report.
- [ ] D: the measured per-selector counts + the separation proposal in
      the report.
- [ ] Gates green: fmt, clippy `-D warnings`, full nextest workspace,
      doc tests, cargo deny. Zero golden changes.
- [ ] Report at
      `.artifacts/reports/2026-12-19-mutation-sweep-followup-report.md`.
