# Habit Pause Author Stamp — Implementation Plan (#1964)

- **Date:** 2026-12-20
- **Branch:** `fix/domain-habit-pause-stamps-author`
- **Worktree:**
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-domain-habit-pause-stamps-author`
- **Issues:** `#1964` (closes it at merge)
- **Ruling:** none required — the fix shape is the issue's own candidate
  (one stamp line per pause arm, the tracking planners' law), and the one
  fork the dispatch flagged (does an identity-less write erase a known
  author?) is settled by reading the code: the habit row's `by` is the
  stored duel rank (`crates/taskboard-domain/src/habit.rs:741-745`) and
  the codebase's identity posture never manufactures a `None` over a
  known author (the emitter lane fallback `habit.by.or(author)`,
  `crates/taskboard-domain/src/appdata.rs:3170`, `:3195`) — so the stamp
  is author-first, stored-preserving (`author.or(habit.by)`). Routine
  internal choice, recorded in §2.3.
- **UX Journey Plan:** exempt — pure domain internals with no surface
  delta (`docs/ux_planning.org:39-40`: "Pure engine/storage/sync
  internals with no surface delta are exempt"). Grep-verified: no habit
  `by`/author read exists anywhere in the presentation layer
  (`crates/taskboard-ui-slint/src/`, `crates/taskboard-ui-slint/ui/` —
  only the unrelated English words "authority"/"authoritative").
- **Worktree HEAD at planning:** `d95fba2e4` = `origin/main` tip (the
  line numbers below are re-located on THIS head, post-#1787).

---

## 1. Scope & Ruling

Exactly the #1964 defect: the `PauseHabit` planner writes the D20 pause
triple (`pause_span` + `paused_until` + `clocks.paused_until`,
`crates/taskboard-domain/src/command.rs:4250-4254`) but never touches
the habit row's `by` slot. Every other habit-row writer that moves
contested content at mint time stamps it (`CreateHabit`
`command.rs:3692`, `ConvertSeriesToHabit` `command.rs:4525`, both
`by: author`), the series pause stamps its slot
(`PauseSeries` → `updated.authors.recur = author`, `command.rs:4472`),
and the tracking planners stamp every moved leg
(`AdjustTimeEntry`, `command.rs:3520-3534`). A pause therefore emits a
row whose effective clock is new but whose duel-rank author is whatever
older write last set — including `None` from an identity-less boot,
which the emitter's `by: habit.by.or(author)` lane fallback
(`appdata.rs:3170`) only repairs while the slot is empty.

Consequence (the issue's, confirmed): the habit fold's whole-row tuple
duel `(row_clock, *by) > (effective_clock(local), local.by)`
(`crates/taskboard-domain/src/merge.rs:1568`) diverges only on a full
tuple tie — same `DateTime<Utc>` AND same (stale or absent) author keeps
local on both devices. The tie law itself is ADR 0004's documented
posture (`docs/adr/0004-sync-conflict-policy.org:40-43`, `:126-129`) and
is NOT changed by this fix; the stamp makes every tie that CAN occur
(distinct devices, equal clocks) carry distinct authors, so the tuple
decides deterministically instead of both sides keeping local.

The fix: ONE stamp line in the `PauseHabit` arm (the same arm serves
pause AND resume/cancel — `pause: None`), plus its doc-comment sentence
and three planner tests. That is the entire chunk. The series side is
already compliant (§2.2); the undo inverse is deliberately out (§2.4).

## 2. The fix shape — DECIDED

### 2.1 The stamp (the tracking planners' law, habit-row grain)

In `StateCommand::PauseHabit` (`command.rs:4223-4262`), after the
no-op guard (`:4241-4243`) and beside the triple writes (`:4250-4254`):

```rust
updated.by = author.or(habit.by);
```

Idiom provenance — this is the tracking planners' moved-leg stamp law
(`AdjustTimeEntry`: "The moved legs stamp `(now, author)`; the untouched
legs keep their stored stamps", `command.rs:3520-3534`; generalized as
chunk-3 ruling C3-7 "every mutating tracking plan writes the stamps of
the legs it touched", `.artifacts/plans/2026-12-14-time-storage-unification-chunk3-wire-plan.md:359-387`)
restated at habit-row grain: the habit row has no per-field author
slots — its ONE `by` is "F1's `by` leg, the stored duel rank"
(`habit.rs:741-745`), the companion of the effective clock in the fold
duel. The pause moves the row's contested content (the D20 triple under
the ONE `clocks.paused_until` leg), so the row's duel rank stamps the
writer. No helper exists to reuse (the per-slot `authors.<slot>` grammar
is task-side only); the one-line direct assignment IS the habit-row
spelling, with the None-preservation fork decided below.

### 2.2 Arm inventory (every pause-state writer, verified on HEAD)

| Arm | Writes pause state? | Stamps today? | This chunk |
|---|---|---|---|
| `PauseHabit` (`command.rs:4223-4262`) | yes — pause (`Some`) AND resume/cancel (`None`: the legacy-clear path `:4240-4243` and the span-clear path; there is NO separate resume/cancel verb) | NO — `by` untouched | **THE FIX** (§2.1) |
| `PauseSeries` (`command.rs:4434-4483`) | yes (rule triple + `clocks.recur`) | YES — `updated.authors.recur = author` (`:4472`), the task-side per-slot law | none — already compliant |
| `RestoreHabitPause` (`command.rs:4640-4675`) | restores the PRE pause triple (the undo inverse) | NO — deliberate | none (§2.4) |
| `plan_habit_restore` (`command.rs:5012-5033`) | no — liveness only (`deleted` + `clocks.deleted`) | n/a | none — not in the class |
| Minting arms (`CreateHabit` `:3692`, `ConvertSeriesToHabit` `:4525`) | mint with `pause_*: None` | YES at mint (`by: author`) | none |

`author` is `plan_command`'s parameter
`author: Option<crate::ids::AuthorId>` (`command.rs:1510-1518`),
plumbed from the engine actor's device identity
(`crates/taskboard-state/src/actor.rs:291`) — in scope at the arm
already (the `PauseSeries` arm uses it at `:4472`).

### 2.3 Identity-less boot — DECIDED: author-first, stored-preserving

`updated.by = author.or(habit.by)` — NOT the plain `updated.by = author`:

- When the commanding device HAS an identity, the stamp MUST win: the
  row's duel rank must name the last writer (the whole point — two
  devices pausing at the same instant then carry distinct authors and
  the tuple duel decides instead of tying). A stored-first shape
  (`habit.by.or(author)`) would keep the OLD author and leave the
  same-clock cross-device tie unbroken — the bug would survive.
- When the device has NO identity (`author == None`, the identity-less
  boot), the stored slot survives: a pause must never erase a known
  author (the dispatch's hard law). `None` over `Some` would also
  WEAKEN the duel rank (`None < Some` loses equal-clock duels the row
  should win) and contradict the codebase's identity posture — the
  emitter lane fallback is `habit.by.or(author)` precisely so a
  known author never degrades (`appdata.rs:3170`, doc `:3195`).
  The `Habit.by` doc's leniency line stays true: "`None` here means
  'author unknown', not 'authored by nobody'" (`habit.rs:743-745`).
- The task side's plain per-slot stamp (`authors.recur = author`,
  `:4472`, None-overwriting — pinned authorless at `:12274`) is a
  DIFFERENT grammar: task author slots are per-field attribution
  metadata; the habit `by` is the whole-row stored duel rank. The two
  shapes coexist deliberately; this chunk does not touch the task
  grammar.

The no-op guard order makes the stamp churn-free: an identical
pause/resume returns `no_op()` at `:4241-4243` BEFORE any mutation — no
clock churn, no author churn (the MoveTask posture the arm already
cites).

### 2.4 Undo — DECIDED: the inverse stays triple-scoped

`RestoreHabitPause` (`command.rs:4640-4675`) restores EXACTLY the
pre-pause triple — span, legacy through-date, clock, byte-exact
including the pre's clock — and that law is the #900 line ("a fresh
stamp or a re-derived through-date would forge a different stored
fact", `crates/taskboard-domain/src/undo.rs:2127-2139`). `by` is not
part of the triple; after pause+undo the row's author still names the
device that last moved the row (the pause+undo device), which is the
honest duel rank. The series twin needs even less: `PauseSeries` inverts
through the standard whole-pre-image `InverseClass::UpdateTask`
(`undo.rs:1993-1996`), which restores the pre-pause `authors.recur`
verbatim. NO undo change, no inverse payload change.

### 2.5 Fold duel — DECIDED: comparison untouched, ties that can occur now decide

The fold (`merge.rs:1563-1568`) keeps its strict `>` and its ADR 0004
tie-to-local law verbatim (`docs/adr/0004-sync-conflict-policy.org:40-43`,
`:126-129`); the wholesale adoption still lands the row's `by` with the
row (`merge.rs:1595-1596`). New winner rule in one sentence: at an equal
effective clock the row whose author slot is GREATER now adopts on both
devices (each device's pause names its own writer, so the tuple no
longer ties); a FULL tie — same clock AND same author, possible only
between writes of the same device or two identity-less devices — still
keeps local, exactly as ADR 0004 documents. No `merge.rs` change.

## 3. Verified premises — re-located on this worktree's HEAD (`d95fba2e4`)

| Claim | Anchor (verified this session) |
|---|---|
| `PauseHabit` writes span+date+clock, never `by` | `command.rs:4250-4254` (no `by` assignment anywhere in `:4223-4262`) |
| No-op guard precedes mutation (identical span, no legacy clear) | `command.rs:4240-4243` |
| Resume/cancel is the SAME arm (`pause: None`); no separate verb | `command.rs:4223` (`pause` payload), `:4240` (`legacy_clear`); enum has no `ResumeHabit`/`CancelPause` |
| `PauseSeries` stamps its slot already | `command.rs:4472` |
| Task per-slot fold duels `(clock, by)` per field, recur included | `merge.rs:717-724`, tuple gate `:755-762` |
| Tracking planners' stamp idiom (moved legs `(now, author)`) | `command.rs:3520-3534`; C3-7 generalization `.artifacts/plans/2026-12-14-time-storage-unification-chunk3-wire-plan.md:359-387` |
| `Habit.by` = the stored duel rank; `None` = unknown, never privileged | `habit.rs:741-745` |
| Fold duel: whole-row tuple, strict `>`, tie keeps local; adoption lands `by` with the row | `merge.rs:1563-1568`, `:1595-1596`; tie law `docs/adr/0004-sync-conflict-policy.org:40-43`, `:126-129`; `Verbatim` rows never fold `merge.rs:1534` |
| Emitter lane fallback keeps the stored author, fills only when empty | `appdata.rs:3170` (Live), `:3175` (Tombstone), `:3220` (Moved), posture doc `:3195`; `habits_for` signature `:3144-3148` |
| `author` origin: `plan_command` param ← engine actor identity | `command.rs:1510-1518`; `crates/taskboard-state/src/actor.rs:291`, `:307` |
| Proptest model ALREADY stamps every op (the chunk-3 stage-3 ruling the issue cites) | `merge.rs:8176-8216` (`apply_habit_op`, `habit.by = Some(by)` at `:8196`, identity-law comment `:8191-8195`); `proptest_habit_pause_triple_folds_converge` `:8512-8564` draws independently-stepped per-device clocks (equal cross-device clocks drawable) and converges BECAUSE of the stamps |
| Model's wire/local row mirrors carry `by` verbatim | `merge.rs:7889-7905` (`habit_row_of`), fixtures `:7527-7578` |
| Habit pause undo inverse: triple-only, byte-exact (#900) | `undo.rs:2127-2139`, `command.rs:4640-4675` |
| Series pause undo: whole pre-image (`InverseClass::UpdateTask`) | `undo.rs:1993-1996` |
| Chunk-2 pause tests run authorless and assert the triple only — no `by` pin exists | `command.rs:12156-12181` (first pause test), `:12274` (`authors.recur == None, "the tests run authorless"`) |
| Test harness: authorless `run`/`run_at` (`None` author), author-carrying `run_as`, `stamp_author()` (0xC1) | `command.rs:5510-5525`, `:5527-5543`, `:12707-12723`, `:12696-12698` |
| Fixture mints `by: None`; tests seed rows via `app.habits.habits.get_mut` | `command.rs:13789` (`habit_row`), `:13796-13801` (`habit_app`), seeding idiom `:12340-12346` |
| Snapshot scenarios spawn AUTHORLESS engines; pause scenarios are s43a/b/c | `crates/taskboard-state/tests/snapshots.rs:71` (literal `None` author), `:3330-3367` (s43 pause/extend/undo) — the `.or`-stamp keeps `by: ~` there; every habit `by` pin in `.snap` files is `~` |
| State-suite pause test asserts span/date only (no `by`) | `crates/taskboard-state/tests/suite/habits.rs:741`, `:803-805` |
| Wire round-trip pins emit authorless fixtures/hand-built rows | `appdata.rs:9991-10034` (`habits_for(&habits, board, None)`), decode pins `:9930-9948` |
| Mutation pins: all seven `command.rs` coordinates sit ABOVE the arm | `scripts/mutation-accepted.txt`: `1086:27`, `1086:49`, `1433:37`, `1433:76`, `2557:17`, `2571:17`, `4032:23` — all < 4223 |
| UX exemption | `docs/ux_planning.org:39-40`; UI grep clean (no habit `by` read) |

## 4. Tasks — commits in order

1. **`docs(plan)`** — this file, before any code (committed by the
   planner).
2. **`fix(domain): habit pause writes stamp the row's author slot (#1964)`**
   — ONE atomic commit, `crates/taskboard-domain/src/command.rs` only:
   - The stamp line `updated.by = author.or(habit.by);` beside the
     triple writes (`:4254`, after `updated.clocks.paused_until = now;`).
   - The arm's doc comment (`:4244-4248`) gains the stamp sentence: the
     pause is a real row write, so the row's duel rank stamps the
     writer — author-first, stored-preserving on an identity-less boot
     (a pause never erases a known author); no-op repeats stay
     churn-free (the guard at `:4241-4243` precedes any mutation).
   - TDD red/green: the three NEW tests (§5) are written FIRST; T1/T2
     run BEHAVIORALLY RED against the unmodified planner
     (`scripts/memory-gate.sh CARGO_TARGET_DIR=/var/tmp/taskboard-target/fix-domain-habit-pause-stamps-author cargo nextest run -p taskboard-domain pause_habit_stamps pause_habit_resume_stamps` → 2 failed), T3 runs GREEN
     against the unmodified planner (no touch = preserve) and is the
     guard that forces the `.or` shape: a plain `updated.by = author`
     fix turns T3 RED (None would erase the known author) — if that
     happens, the FIX is wrong, not the test (AGENTS §5). The final
     `.or` shape turns all three green. The red is demonstrated
     uncommitted; the commit carries the green final state only.
   - No `merge.rs`, no `appdata.rs`, no `undo.rs`, no `.slint`, no
     goldens, no new dependency, no snapshot acceptance.

No other commits. ADR 0004 is unchanged; no doc file records the old
gap as deliberate (grep verified — no `#1964`/by-slot debt comment in
the domain sources).

## 5. Named tests (exact)

All three live in the `command.rs` tests module beside the chunk-2
pause block (the planner layer — the lowest layer that can observe the
planned row), through the existing harness: `habit_app`
(`:13796`), `planned_pause`/`today_of`/`test_day` (`:12127`, `:12138`,
`:5547`), `run_as` (`:12707`), `stamp_author()` (`:12696`), and a
second inline author `AuthorId::from_uuid(Uuid::from_u128(0xC2))` for
T3's known-author fixture.

| Test | Layer | Asserts (typed) | RED reason |
|---|---|---|---|
| `pause_habit_stamps_the_rows_by_slot_with_the_commanding_author` | domain planner (`command.rs` tests) | `run_as(..., Some(stamp_author()))` pauses via `PauseHabit`; the planned `PersistenceAction::UpsertHabit` row has `by == Some(stamp_author())` and `clocks.paused_until == now()` | unmodified planner never touches `by` → stays the fixture's `None` (`:13789`) |
| `pause_habit_resume_stamps_the_rows_by_slot_too` | same | seed a DATE-ONLY paused row (`pause_span: None`, `paused_until: Some(through)` — the every-pre-chunk-2 shape, exercising the `legacy_clear` real-write path `:4240`); `run_as(..., Some(stamp_author()))` with `pause: None`; planned row has `by == Some(stamp_author())` and the cleared triple | same as T1 (the resume leg of the same arm; a distinct payload path, so a distinct test — not a duplicate) |
| `an_identity_less_pause_preserves_the_rows_known_author` | same | seed the row `by: Some(0xC2-author)`; `run_as(..., None)` pauses; planned row KEEPS `by == Some(0xC2-author)` (never erased) | GREEN on the unmodified tree (no touch = preserve); its role is forcing the `.or` shape — a plain-stamp fix fails it (None overwrite). The test stays in the commit as the permanent non-lossy pin |

Explicitly NOT added (one behaviour / one test / lowest layer, AGENTS §5):

- No fold-level tie test: the fold duel with distinct authors at equal
  clocks is already pinned by `proptest_habit_pause_triple_folds_converge`
  (`merge.rs:8516-8564` — independently-drawn per-device clocks can
  collide, converges by the author leg) and the tie-law units
  (`merge.rs:10641-10657`, `:10721-10750`). The planner tests observe
  the stamp; the fold proptests observe the duel. Nothing duplicates.
- No `PauseSeries` author test: its stamp is chunk-2's landed law,
  pinned authorless at `command.rs:12274`; this chunk does not touch
  that arm.
- No engine/snapshot/journey test: the engine test-suite pause test
  (`suite/habits.rs:741`) tests routing + published state, not the
  planned row's author slot; higher layers test routing only.

Typed outcomes only: `Option<AuthorId>` equality on the planned
`UpsertHabit` row and clock-leg equality — never message/status/log
text, never wall-clock.

## 6. Goldens

None — no UI surface changes (no `.slint` file, no presentation code,
no PNG/manifest/geometry change). `tests/goldens/` holds UI surfaces
only.

## 7. Mutation pins

NOT edited by stage 2/3 (the dispatcher or a dedicated mutation chunk
renumbers, the 2026-12-16 ruling's lane discipline; `cargo mutants`
never runs in stage 2/3). Analysis: the one production line lands at
~`command.rs:4255`; ALL seven accepted `command.rs` pins in
`scripts/mutation-accepted.txt` (`1086:27`, `1086:49`, `1433:37`,
`1433:76`, `2557:17`, `2571:17`, `4032:23`) sit ABOVE the arm → no
renumbering needed at all. The test-module additions are far below
every pin. No `merge.rs`/`appdata.rs`/`undo.rs` pin is touched (those
files are not edited).

## 8. Interplay notes (each verified, no change needed)

- **Wire/Files-lane bytes:** the emitted row's `by` rides
  `habit.by.or(author)` (`appdata.rs:3170`) — after the fix a pause by
  an authoring device uploads a row naming that device. The document
  changes because THE ROW CHANGED (an honest write), not because the
  format did: the `by` key already exists on `HabitRecord::Live`, the
  schema is untouched, old readers decode it today. No snapshot,
  round-trip, or decode pin moves (§3 rows; the s43 pause snapshots
  spawn authorless engines — `snapshots.rs:71` — and the `.or`-shape
  keeps their `by: ~` bytes identical). No `.snap` acceptance.
- **Fold/convergence:** the duel comparison is untouched (§2.5); the
  model already encodes the stamped writer law (`merge.rs:8189-8196`)
  so `proptest_habit_pause_triple_folds_converge` stays green and
  finally models the real writer. No model change.
- **Undo:** inverse classes untouched (§2.4); the pause undo suite
  (`suite/undo.rs`, `command.rs:12506-12590`) must stay green.
- **CLI/UI:** `PauseHabit` is minted unchanged (same command, same
  validation, same outcome receipt) — `crates/taskboard-app/src/commands/habits.rs`
  and the UI actions are invisible to the diff.
- **Out-of-scope finding → backlog:** the proptest model's `Edit` op
  stamps `by` (`merge.rs:8196` covers all three ops) while the real
  `UpdateHabit`/`MoveHabit`/`DeleteHabit`/`RestoreHabit` planners never
  stamp the row's `by` on their clock-moving writes — the SAME
  identity-neutral-tie divergence class as #1964, different (non-pause)
  arms. Filed as a `backlog:` issue at planning time (number in the
  dispatch report); NOT fixed here — the issue scopes this chunk to the
  pause arms.

## 9. Gates

Every cargo invocation via `scripts/memory-gate.sh`; the FULL suite
only as `scripts/run-quality-gates.sh cargo nextest run --workspace`
(warm ~4–6 min, background + poll); before the commit the pre-commit
hooks run automatically (never `--no-verify`). Handoff block:
`cargo fmt --all -- --check`, clippy `-D warnings`, full nextest,
`cargo test --doc --workspace`, `cargo deny check`. No coverage trio
locally (CI's Code Coverage job is the oracle); no `cargo mutants` run
(a `--list` listing stays allowed; none needed here).
`CARGO_TARGET_DIR` is pre-warmed at
`/var/tmp/taskboard-target/fix-domain-habit-pause-stamps-author`.

## 10. Explicit non-goals

- The task-side grammar is untouched: `PauseSeries` and every
  `authors.<slot>` stamp keep their landed law (None-overwriting per
  `command.rs:12274`'s pin) — the habit row's `.or` shape is the
  whole-row duel-rank grammar, not a task-grammar change.
- The undo inverse stays triple-scoped (`RestoreHabitPause` byte-exact,
  #900); no inverse payload gains a `by` leg.
- The fold duel, ADR 0004, the emitter lane fallback, and the wire
  schema are untouched.
- The non-pause habit arms (`UpdateHabit`/`MoveHabit`/`DeleteHabit`/
  `RestoreHabit`) keep today's no-stamp behaviour — debt recorded on
  the backlog issue, not fixed here.
- No CLI, UI, storage, migration, or dependency change.

---

## Stage-2 prompt (paste-ready)

You are the stage-2 IMPLEMENTATION agent for ONE single-issue chunk in
the taskboard repo (D4id4los/taskboard): GitHub issue #1964 "backlog:
habit pause writes leave the row by-slot stale — equal-clock duels fall
back to the identity-neutral tie". Read
`.artifacts/templates/stage-digests/implementer.md` first and follow
it, then AGENTS.md. Your plan is
`.artifacts/plans/2026-12-20-habit-pause-author-stamp-plan.md` on your
branch — read it FIRST; it carries every file:line premise, the decided
fix shape, and the named tests. Implement it exactly; do not redesign.

## Where you work (the dispatcher created it — never create, move, lock or delete it)

- Worktree path:
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-domain-habit-pause-stamps-author`
- Branch: `fix/domain-habit-pause-stamps-author` (off `origin/main` @
  `d95fba2e4`; the plan commit is already on it)
- Branch target dir (pre-warmed):
  `CARGO_TARGET_DIR=/var/tmp/taskboard-target/fix-domain-habit-pause-stamps-author`
  — export it explicitly on every cargo invocation.
- The main checkout `/home/viktoria/src/taskboard` is NOT yours: never
  touch it, never touch another worktree.

## DISCIPLINE

- A subagent is killed after ~600s without observable activity: no command may run silently for long. Anything expected over ~3 minutes runs with the Bash tool's `run_in_background`, polled with short checks and useful work between polls; no sleep-loop pollers. Commit all landed work BEFORE any wait.
- Every cargo invocation goes through `scripts/memory-gate.sh <command>` (full suites only through `scripts/run-quality-gates.sh cargo nextest run --workspace` — never the bare `scripts/run-quality-gates.sh`, whose no-argument mode appends the coverage trio); never a bare cargo command, never `--no-verify`. Set `CARGO_TARGET_DIR=/var/tmp/taskboard-target/<branch-slug>` explicitly (a slash in the branch name becomes `-`).
- Gate: the pre-commit hooks (automatic) plus `scripts/run-quality-gates.sh cargo nextest run --workspace` (flock-safe, ~4–6 min warm; background + poll). No coverage trio locally (`cargo llvm-cov …` is CI's oracle). Never run `cargo mutants` (a `--list` listing is allowed; no runs) — mutation testing is dedicated-chunk work only.
- Flock deferral (#879): when the gate lock is contended and no other useful work remains, never block — commit all landed work, report "gate deferred: lock held by <holder>", and end the stage; the dispatcher runs the gate.
- Work only inside the worktree named above, on its branch.
- Out-of-scope findings become `backlog:` GitHub issues in `D4id4los/taskboard` the moment they are found (search first: `gh issue list --repo D4id4los/taskboard --state open --search "<terms>"`; comment on the existing issue instead of duplicating). Every NEW issue gets, AT FILING TIME, the complete uniform label set (AGENTS.md §7): `backlog` + one or more category labels (`architecture`, `refactoring`, `testing`, `performance`, `ui`, `dx`, `ci`, `security`, `documentation`, `bug`, `enhancement`, `accessibility`, `storage`, `sync`, `reliability`, `observability`, `scaling`, `design`, `chore`) + exactly one of `p1`/`p2`/`p3` + exactly one of `effort:low`/`effort:medium`/`effort:high` + exactly one of `scope:existing`/`scope:new`; title prefixed `backlog:`; body a summary plus a permalink to the originating plan/report under `.artifacts/`. Use existing labels only; never act on another repository. Report the issue numbers.

## The work (plan §4 task 2 — ONE commit)

- TDD in the plan's order: write the THREE named tests of plan §5
  first (`pause_habit_stamps_the_rows_by_slot_with_the_commanding_author`,
  `pause_habit_resume_stamps_the_rows_by_slot_too`,
  `an_identity_less_pause_preserves_the_rows_known_author`), show T1/T2
  RED against the unmodified planner and T3 GREEN (targeted nextest via
  the memory gate, red/green output recorded in your report), then
  implement the stamp and turn all three green. The commit carries the
  green final state only.
- The fix lives ENTIRELY in `crates/taskboard-domain/src/command.rs`:
  the one stamp line `updated.by = author.or(habit.by);` in the
  `PauseHabit` arm beside the triple writes (plan §2.1) and the arm
  doc-comment sentence (plan §4). Commit message:
  `fix(domain): habit pause writes stamp the row's author slot (#1964)`
  with a body explaining the author-first stored-preserving shape and
  the untouched fold law.

## This chunk's traps (the invariants that could silently break)

- **A pause must NEVER erase a known author on an identity-less boot**:
  the stamp is `author.or(habit.by)` — author-first when the commanding
  device has an identity, stored-preserving when it does not. A plain
  `updated.by = author` is a WRONG fix; T3
  (`an_identity_less_pause_preserves_the_rows_known_author`) failing
  under it means the FIX is wrong, not the test (AGENTS §5).
- **The tracking planners' law is reused, not re-invented**: the moved
  legs stamp `(now, author)` (`command.rs:3520-3534`, C3-7) restated at
  habit-row grain. No new helper, no second grammar, no `merge.rs`
  change.
- **The fold duel's documented law stands**: strict `>` with
  tie-to-local (ADR 0004, `merge.rs:1563-1568`) is untouched; the stamp
  only makes equal-clock cross-device duels carry distinct authors. Any
  `merge.rs` diff is a finding.
- **No wire/format change**: the `by` key already exists on
  `HabitRecord::Live`; the emitter lane fallback
  (`appdata.rs:3170`) is untouched. No `.snap` file may need
  acceptance — the snapshot engines run authorless
  (`snapshots.rs:71`), so all s-series snapshots stay byte-identical.
  If any snapshot drifts, STOP and report — do not accept it.
- **No `.slint`/golden change, no app-crate/CLI change, no new
  dependency, no `undo.rs` change** (the inverse stays triple-scoped,
  `RestoreHabitPause` byte-exact per the #900 law). If you believe
  another file must change, STOP and report instead.
- **Do not weaken any test.** The chunk-2 pause pins
  (`pause_habit_…`, `pause_series_…`, the `legacy_clear` resume pin,
  `pause_unchanged_span_is_the_noop`) stay green unmodified — the
  no-op guard precedes the stamp, so no-op repeats still plan zero
  actions and zero author churn. `PauseSeries`' authorless pin
  (`command.rs:12274`) stays exactly as it is — the task-side grammar
  is not this chunk's.
- **Typed outcomes only**: `Option<AuthorId>` equality on the planned
  `UpsertHabit` row and clock-leg equality — never message/status/log
  text, never wall-clock (AGENTS §5).
- Do NOT comment on or close #1964, do not push, do not open a PR —
  the dispatcher owns all of that.

## Handoff

Run the full gate (`scripts/run-quality-gates.sh cargo nextest run
--workspace`, background + poll), then `scripts/memory-gate.sh cargo
fmt --all -- --check`, clippy `-D warnings` (both via the memory
gate), `scripts/memory-gate.sh cargo test --doc --workspace`, and
`scripts/memory-gate.sh cargo deny check`. Commit all landed work
BEFORE any wait. If the gate lock is contended with no useful work
left: commit, report "gate deferred: lock held by <holder>", end the
stage. Report: the red/green evidence, the commit sha, the exact diff
(`git diff --stat origin/main..HEAD` minus the plan commit), gate
results, and any `backlog:` issue numbers.

---

## Stage-3 prompt (paste-ready)

You are the stage-3 REVIEW agent for ONE single-issue chunk in the
taskboard repo (D4id4los/taskboard): GitHub issue #1964 "backlog:
habit pause writes leave the row by-slot stale — equal-clock duels fall
back to the identity-neutral tie". Read
`.artifacts/templates/stage-digests/reviewer.md` first and follow it,
then AGENTS.md. The plan is
`.artifacts/plans/2026-12-20-habit-pause-author-stamp-plan.md` on the
branch — read it first; it carries the verified premises, the decided
fix shape (author-first stored-preserving `by` stamp in the `PauseHabit`
arm), and the traps. Review the landed state against the plan; do not
redesign.

## Where you work (the dispatcher created it — never create, move, lock or delete it)

- Worktree path:
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-domain-habit-pause-stamps-author`
- Branch: `fix/domain-habit-pause-stamps-author`
- Branch target dir (pre-warmed):
  `CARGO_TARGET_DIR=/var/tmp/taskboard-target/fix-domain-habit-pause-stamps-author`
  — export it explicitly on every cargo invocation.
- The main checkout `/home/viktoria/src/taskboard` is NOT yours: never
  touch it, never touch another worktree.

## DISCIPLINE

- A subagent is killed after ~600s without observable activity: no command may run silently for long. Anything expected over ~3 minutes runs with the Bash tool's `run_in_background`, polled with short checks and useful work between polls; no sleep-loop pollers. Commit all landed work BEFORE any wait.
- Every cargo invocation goes through `scripts/memory-gate.sh <command>` (full suites only through `scripts/run-quality-gates.sh cargo nextest run --workspace` — never the bare `scripts/run-quality-gates.sh`, whose no-argument mode appends the coverage trio); never a bare cargo command, never `--no-verify`. Set `CARGO_TARGET_DIR=/var/tmp/taskboard-target/<branch-slug>` explicitly (a slash in the branch name becomes `-`).
- Gate: the pre-commit hooks (automatic) plus `scripts/run-quality-gates.sh cargo nextest run --workspace` (flock-safe, ~4–6 min warm; background + poll). No coverage trio locally (`cargo llvm-cov …` is CI's oracle). Never run `cargo mutants` (a `--list` listing is allowed; no runs) — mutation testing is dedicated-chunk work only.
- Flock deferral (#879): when the gate lock is contended and no other useful work remains, never block — commit all landed work, report "gate deferred: lock held by <holder>", and end the stage; the dispatcher runs the gate.
- Work only inside the worktree named above, on its branch.
- Out-of-scope findings become `backlog:` GitHub issues in `D4id4los/taskboard` the moment they are found (search first: `gh issue list --repo D4id4los/taskboard --state open --search "<terms>"`; comment on the existing issue instead of duplicating). Every NEW issue gets, AT FILING TIME, the complete uniform label set (AGENTS.md §7): `backlog` + one or more category labels (`architecture`, `refactoring`, `testing`, `performance`, `ui`, `dx`, `ci`, `security`, `documentation`, `bug`, `enhancement`, `accessibility`, `storage`, `sync`, `reliability`, `observability`, `scaling`, `design`, `chore`) + exactly one of `p1`/`p2`/`p3` + exactly one of `effort:low`/`effort:medium`/`effort:high` + exactly one of `scope:existing`/`scope:new`; title prefixed `backlog:`; body a summary plus a permalink to the originating plan/report under `.artifacts/`. Use existing labels only; never act on another repository. Report the issue numbers.

## Review checklist (the traps — verify each in the landed diff)

- The fix lives ENTIRELY in `crates/taskboard-domain/src/command.rs`
  (plus the plan doc commit): the one stamp line
  `updated.by = author.or(habit.by);` in the `PauseHabit` arm beside
  the triple writes, the arm doc-comment sentence, and the three new
  tests. No `merge.rs`/`appdata.rs`/`undo.rs`/`.slint`/app-crate diff,
  no golden change, no new dependency, no snapshot accepted.
- The identity-less law: the stamp is author-first,
  stored-preserving — verify
  `an_identity_less_pause_preserves_the_rows_known_author` seeds a
  known author and asserts it SURVIVES an authorless pause (a plain
  `updated.by = author` would fail it; its presence and shape are the
  non-lossy pin).
- The tracking planners' idiom is reused (moved legs stamp the writer;
  habit-row grain), not a new helper or a second grammar;
  `PauseSeries`' `authors.recur` stamp and its authorless pin
  (`command.rs:12274`) are untouched.
- The fold duel is untouched: strict `>`, tie-to-local
  (`merge.rs:1563-1568`, ADR 0004); the proptest model
  (`merge.rs:8189-8196`, `:8512-8564`) is untouched and stays green.
- The no-op guard still precedes the stamp:
  `pause_unchanged_span_is_the_noop` stays green (identical repeats
  plan zero actions, zero author churn).
- The named tests are exactly the plan §5 three, at the planner layer,
  with typed assertions (`Option<AuthorId>` + clock-leg equality) — no
  text assertions, no weakened pin, no today's-behavior pin, no
  duplicated fold-level or engine-level re-test of the stamp.
- No snapshot drift: `git status` clean of `.snap` changes; the s43
  pause snapshots byte-identical (authorless engines,
  `snapshots.rs:71`).
- Re-run the gates yourself (plan §9 spellings) unless deferred per
  DISCIPLINE; verify `git diff --stat origin/main..HEAD` shows exactly
  the plan commit + the one fix commit.

## Handoff and STOP

Your scope ends at PR-open: `git push -u origin
fix/domain-habit-pause-stamps-author`, open the PR to `main` with `gh`
(title `fix(domain): habit pause writes stamp the row's author slot
(#1964)`, body = summary + test evidence + `Closes #1964`), then STOP
— do not watch checks, do not merge, do not comment on or close issues,
do not remove the worktree; the dispatcher owns all of that.

Report: the review verdict per checklist item, gate results (or the
deferral line), the PR URL, and any `backlog:` issue numbers.
