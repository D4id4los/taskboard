# Engine wake re-arm guard — the state loop's defense-in-depth against a past timer wake (chunk plan)

Date: 2026-12-19. Owner: compressed dispatch chunk (docs/agent_dispatch.org
§7: one coherent edit across 2 files + changelog; plan committed first,
edits, full gate suite — no PR from this chunk, the dispatcher owns
push/PR). Issue: #2011 ("the state engine has no defense-in-depth against
a past timer wake"). Ruling: Decision 43, option (a) — FINAL (operator,
2026-12-19). Worktree: `taskboard-WT-fix-engine-wake-rearm-guard`,
branch `fix/engine-wake-rearm-guard` (off `origin/main` `206062361`).
Input evidence: `.artifacts/reports/2026-12-19-mutation-sweep-followup-report.md`
§3.1 (the busy-loop mechanism, run 50204138900's `actor.rs:888:45` /
`:899:50` `+` → `-` TIMEOUTs).

## Scope (exactly the ruling)

The engine `select!` loop's **post-wake re-arm** (actor.rs, the timer
arm's tail, currently `next_wake = arm_next_wake(&core, clock.as_ref(),
day_roll.offset, false)`) gains a progress guard: when the freshly
computed wake would not advance past the instant the loop just woke for,
the loop arms the tick cadence (`tokio::time::Instant::now() + tick`)
instead, with a `tracing::warn!`. No user-visible change, no schema/wire
change. The pin test `the_wake_never_lies_behind_now` STAYS untouched as
the killer of record for the arithmetic; this guard is the second line
of defence.

## The exact rule

**Progress definition**: the newly armed wake is *progressing* iff it is
**strictly later than the instant the timer just fired for**
(`previous_wake`, the `next_wake` value the `sleep_until` completed on).
A wake at or before that instant is already reached by tokio time
(`sleep_until(X)` with `now ≥ X` is immediately Ready), so re-arming it
re-polls a Ready timer with nothing new awaited — precisely the spin of
report §3.1.

**Rule**: `resolve_rearm(previous_wake, candidate, now, tick) ->
tokio::time::Instant` — return `candidate` when
`candidate > previous_wake`; otherwise return `now + tick` and emit one
`tracing::warn!` per engagement (structured fields, no text asserted
anywhere). `now` is the tokio instant at re-arm time.

**Where it sits**: the guard wraps ONLY the post-wake re-arm (the timer
arm's tail). The command and sync-report re-arms
(`honor_due_now = true`, actor.rs:587 and :663) are deliberately NOT
guarded: a due-now re-arm legitimately targets `tokio_now` (the
`Err(_)` leg of `arm_next_wake` fires a mutation-created past-due
reminder at once), and a command arriving mid-sleep may legitimately
re-arm earlier than the pending wake — guarding those would delay a
legitimately-due reminder, changing normal-path behavior. They also
cannot start the spin: every timer fire flows through the guarded
post-wake re-arm, so any cause (broken arithmetic, a mutant, a stuck
deadline) is caught at the single guarded site on the first repeated
fire.

**Why single-strike (no two-consecutive allowance)**: in correct code
the post-wake re-arm provably ALWAYS advances past `previous_wake` —
`sleep_until(previous_wake)` completed, so tokio time ≥ `previous_wake`;
the floor leg returns `tokio_now + tick` with `tick ≥ 1 s`
(`TickSecs`'s fallible mint rejects zero, settings.rs:117-127), and the
deadline leg honors only `due > clock_now` (delta > 0) as
`tokio_now + delta`. Both are strictly ahead of `previous_wake`. A
candidate at or before it is therefore always a bug (mutant, broken
arithmetic), and a legitimate immediate follow-up never exists at this
site — the due-now flavor is the command/report arms' job, which keeps
its unguarded shape. Single strike it is.

**Why the fallback is computed in the guard, not taken from
`arm_next_wake`**: under the historical mutants the floor arithmetic
itself is broken (`now + tick` → `now - tick`), so a re-clamp of the
returned value cannot repair it (issue #2011's own note). The guard
trusts nothing from the candidate: the fallback is
`now + tick` from raw `tokio::time::Instant::now()` and
`settings.tick_secs.duration()`.

**Rate limiting**: none needed beyond construction — the fallback is
one tick ahead, so the earliest possible re-engagement is one tick
later; the warn fires at most once per tick cadence in a degenerate
engine, never per spin iteration.

## Named tests (helper isolation — the preferred shape)

A loop-level guard test is **not constructible deterministically**: on
fixed code no public seam produces a past wake (`honor_due_now=false`
filters past deadlines; the floor is `now + tick`; tokio paused time
freezes both legs), so engaging the guard through `run_loop` requires
breaking `arm_next_wake`'s arithmetic from a test — impossible — and on
unfixed code such a test HANGS (the spin is the bug's signature), which
the dispatch forbids. The existing timer suites
(`a_quiet_day_is_a_full_no_op`, `the_roll_re_arms_reminders_by_
construction`, `the_day_boundary_wakes_a_deadline_armed_engine`, the
pin) prove the normal path unchanged; the full workspace gate re-runs
them.

In `crates/taskboard-state/src/actor.rs` `mod tests` (lib binary, next
to the pin), `#[tokio::test(start_paused = true)]`, frozen tokio
instants, exact-eq asserts:

1. `a_rearm_behind_the_fired_wake_falls_back_to_the_tick_cadence` —
   `resolve_rearm(t0, t0 - 5 s, t0, 60 s) == t0 + 60 s` (the `:899:50`
   flip's shape: the candidate lies behind the instant just woke for).
2. `a_rearm_repeating_the_fired_wake_falls_back_to_the_tick_cadence` —
   `resolve_rearm(t0, t0, t0, 60 s) == t0 + 60 s` (the equality edge:
   no progress, spin).
3. `an_advancing_rearm_is_honored_unchanged` —
   `resolve_rearm(t0, t0 + 5 s, t0, 60 s) == t0 + 5 s` (the normal
   path: a legitimately earlier but future deadline passes through
   exactly; the guard does not clamp, delay, or alter it).

**TDD sequencing (red for the right reason)**: the loop-level red is
impossible without hanging the suite (above), so per the dispatch's
preferred shape the red is taken at the helper layer against the
*unfixed behavior embodied*: first land the wiring with
`resolve_rearm` as a pass-through (returns `candidate`
unconditionally — exactly today's no-guard behavior), run the three
tests → 1 and 2 FAIL (the past/repeating candidate is returned as-is),
3 passes; then implement the rule → green. The red failure mode is a
typed assert-eq mismatch in milliseconds, never a hang.

## Non-goals

- No change to `arm_next_wake`'s return-value contract or body (the
  pin kills the arithmetic; Decision 43 keeps it as the killer of
  record). Its doc comment gains one sentence naming the caller-side
  guard.
- No guard on the command/report re-arms (reasoned above).
- No `scripts/mutation-accepted.txt` edits. actor.rs carries no
  accepted entries (verified at plan time), so nothing can shift out of
  the accept list; note for future sweeps: the plan-time mutant
  coordinates `:888:45`/`:899:50` shift by the doc-comment + guard
  insertions above them (historical coordinates only — the §3.1/§4
  report rows).
- No loop-level guard test (not constructible; stated above).
- No rate-limit machinery, no config surface, no metrics counter.

## Deliverables

1. `resolve_rearm` (private fn, next to `arm_next_wake`, thiserror/tracing
   idioms, `#![forbid(unsafe_code)]` already crate-level), wired into
   the timer arm's tail.
2. Doc comment updates: `arm_next_wake` names the guard; the timer
   arm's re-arm comment states the progress rule.
3. The three tests above.
4. CHANGELOG `[Unreleased]` → **Fixed**: one sentence (engine timer
   re-arm falls back to the tick cadence when a wake would not advance
   past the instant just fired, preventing a busy-spin — #2011).
5. Full gate suite green (fmt, clippy -D warnings, nextest workspace,
   doc-tests, cargo deny), zero golden changes.

## Commits

- `docs(state): plan the engine wake re-arm guard (issue #2011)` — the
  plan file.
- `test(state): pin the re-arm guard rule at the helper layer (red)` —
  pass-through wiring + tests, red evidenced.
- `fix(state): fall back to the tick cadence when a wake re-arm does
  not advance (issue #2011)` — the rule, doc comments, CHANGELOG.
