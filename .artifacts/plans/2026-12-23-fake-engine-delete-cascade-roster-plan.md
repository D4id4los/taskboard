# [Plan] The journeys' FakeEngine board-delete cascade, its undo face and its redo replay re-derive `AppState.roster` (#2287)

- **Date**: 2026-12-23
- **Kind**: stage-1 TDD plan (single chunk, three-stage dispatch:
  plan → implement → review) for issue #2287.
- **Origin**: issue #2287 (filed from the #2256 planning pass, whose
  §1 rows 6–7 measured this gap and whose §8 recorded the deferral);
  the settled per-arm posture (the #2256 plan's §2, itself transferred
  from the parent chunk #2242 / PR #2260, plan
  `.artifacts/plans/2026-12-22-fake-engine-settle-delete-habit-plan.md`,
  record on #2242); the fake's contract comment
  (`crates/taskboard-ui-slint/tests/support/fake_engine.rs:9-12`); the
  #881 precedent (no face-less fold).
- **Status**: READY — one chunk, test-only, one ruling question (§7,
  recommended option A). **Sequencing: implementation starts strictly
  AFTER #2256's PR has merged** — that chunk establishes the fold
  spelling (`RestoreRoster::derive_tombstones` on the restore arms and
  the `RestoredEntity` undo faces) and the journey-leg vocabulary this
  chunk reuses; stage 2's first step verifies the fold is in its base
  tree and STOPs otherwise (§9 step 1). Base: `origin/main` at
  `c36dc8e27` (branch `test/fake-engine-delete-cascade-roster-2026-12-23`,
  zero commits at planning).
- **Diff shape**: two files, ~120–160 added `.rs` lines (three splice
  blocks in the fake + one fixture block and three journey legs), zero
  production bytes, zero `.slint` bytes (§4).

## 1. The gap, measured on the base tree (`c36dc8e27`)

The real engine re-derives the whole `AppState.roster` at every
publish (`crates/taskboard-state/src/core.rs:129-157`, the `app()`
snapshot assembly; the roster field at `:151-156` via the domain's
journal-full `RestoreRoster::derive_parts`,
`crates/taskboard-domain/src/roster.rs:90-156`). The fake's `settle`
applies commands one-by-one and stores once at the tail
(`fake_engine.rs:1359`); the only roster fold landed today is the
parent's `DeleteHabit` half-splice (`fake_engine.rs:846-856`, PR
#2260). The board family mutates label/habit liveness in three places
without folding:

| # | Arm | Base lines | Mutates | Roster fold? | Stale direction | Journey-visible face today |
|---|---|---|---|---|---|---|
| 1 | `DeleteBoard` cascade | `fake_engine.rs:909-980` (labels tombstoned `:963-967`, habits `:968-976`, ledger push `:977`) | the board's live labels + habits flip `deleted = true` in place | none | stale-**absent** (the cascade's new tombstones never enter `roster.tombstoned_labels` / `.tombstoned_habits`) | the deleted-habits section never offers the cascade's habits for restore (`refresh.rs:1079-1105` renders the roster rows straight, `set_habits_has_deleted` at `:1104`); the labels overlay likewise (roster read at `refresh.rs:1023`) — real, but **no existing journey trips it**: every settling board journey runs on `two_board_state()` which seeds no labels and no habits (`fixture.rs:899-944`) |
| 2 | `Undo` face `BoardDeleted` (`apply_board_undo`, `fake_engine.rs:212-269`; the face `:235-266`, labels restored `:252-256`, habits `:257-261`; dispatched from the Undo arm at `:1105-1111`) | the subtree's label/habit rows flip back to live | none | stale-**present** once arm 1 folds (the drained rows linger and the unguarded habits section keeps rendering the restored rows — `refresh.rs:1079-1105` has no live-map re-filter) | none today (green-by-accident: the hand-seeded roster is never drained by the cascade because arm 1 does not fold) |
| 3 | `Redo` replay of a delete (`apply_board_redo`, `fake_engine.rs:274-318`; the face `:291-315`, labels re-tombstoned `:305-309`, habits `:310-314`; called from the Redo arm at `:1153`) | the subtree's rows flip back to dead | none | stale-**absent** (follows arms 1–2) | same — no journey needs the precondition today |

Measured non-arms: `apply_board_undo`/`apply_board_redo`'s
`BoardEdited` faces (`:217-234`, `:276-290`) touch board fields only —
no fold; `replace_redo_head_out_of_band` (`:161-183`) mutates no state
map — no fold; the Redo arm's two refusal exits (`:1125-1135`,
`:1136-1150`) `continue` before `apply_board_redo` runs — no fold, and
the refused path leaves the state untouched (existing typed-refusal
journeys unaffected).

**Why the faces are reachable only as one set**: after arm 1's fold
lands, arms 2–3 MUST fold too or the round-trip hides/restores rows
wrongly — the undo of a folded delete would leave stale-present rows
rendering live habits (the unguarded habits section), and the redo
would leave the re-tombstoned rows absent. That measured dependency is
why the three arms are one chunk (§2), exactly as the #2256 plan's §1
measured the same restore/undo coupling.

**Journeys using the board-delete family — measured**:
`board_verb_undo_journeys.rs` owns the family — the delete commit
(`us2_s2_board_delete_commit_queues_intent`, `:190-202`), the undo
(`us2_s3_board_delete_undo_restores_subtree`, `:209-255`; `us2_s4`,
`:261-287`) and the redo ceremony (`us2_s5_redo_of_delete_re_arms_confirm`,
`:295-346`; the consent-pinning and cancel legs `:354-474`). All stage
on `two_board_state()` (no labels/habits). `m3a_confirm_strip_and_autofocus_journeys.rs:44-97`
and `batch2a_undo_tracking_journeys.rs` hand-seed the `UndoView`
(presentation staging — they never settle the delete arm);
`action_roundup_and_walk_journeys.rs:240-252` drains `DeleteBoard`
without settling. The m3a deleted-habits routing leg hand-seeds a
roster row and never settles (`m3a...:577`). **No existing test
settles a board-delete family arm on a state carrying labels or
habits** — the contamination analysis in §4.2.

## 2. The arms' shape — the settled posture, transferred

The posture (binding: the #2256 plan's §2, from the parent #2242):
the domain's grammar decides what dies and what survives; the fake
splices the affected halves via the journal-free
`RestoreRoster::derive_tombstones(labels, habits)`
(`roster.rs:171-185`; empty `deleted_entries` by design — the splice
assigns only the two tombstone halves, `deleted_entries` carries); no
hand-rolled filter twin; no clock/`by` stamps; no new ledger faces.
Every board-family arm touches BOTH halves (a delete cascades labels
and habits; the undo and redo faces restore/re-tombstone both), so
each site is the one-call-both-halves spelling — one derive, two half
assignments (the single-half arms of #2256 keep their per-half
expression; here both halves are affected and the shape states that
once):

```rust
// The roster re-projection's continuity (the engine derives the
// roster at every publish — taskboard-state core.rs:151): both
// halves re-derive from the post-mutation maps — this arm's
// <new deaths / restored rows> enter, the other boards' tombstones
// carry.
let tombstones = taskboard_domain::RestoreRoster::derive_tombstones(
    &state.labels,
    &state.habits,
);
state.roster.tombstoned_labels = tombstones.tombstoned_labels;
state.roster.tombstoned_habits = tombstones.tombstoned_habits;
```

with the `<...>` clause arm-specific (never a verbatim copy of a
sibling site's comment). Three sites:

1. **`DeleteBoard` (`:909-980`)** — the block goes **unconditionally
   after the cascade `if let` block closes (`:979`)**, the parent's
   idempotent shape (`DeleteHabit`'s fold sits outside its `if let`,
   `:851`): a repeat delete of an already-dead board re-derives the
   unchanged maps — a no-op assignment.
2. **`apply_board_undo`'s `BoardDeleted` face (`:235-266`)** — after
   the habits restore loop (`:261`), before the `Some(RedoDeleteTarget)`
   return (`:262`).
3. **`apply_board_redo`'s `BoardDeleted` face (`:291-315`)** — after
   the habits re-tombstone loop (`:314`), before the match arm closes
   (`:315`).

No other arm gains a fold: `BoardEdited` faces and the
out-of-band head move mutate no label/habit liveness (§1).

**Dupscan analysis (digest rule)**: each site is ~9 non-blank lines
(comment + `let` + two assignments), all NEW lines of one file — a
block whose twins are other new lines of the same file is invisible to
the PR gate. Against UNCHANGED code (the parent's landed `DeleteHabit`
half-splice `:846-856` and #2256's four per-half sites): the `let
tombstones = ...` receiver line differs textually from the parent's
`state.roster.tombstoned_<half> = ...` expression line, and each
site's comment carries an arm-specific clause, so no ≥12-line verbatim
window forms against the landed blocks. No shared helper is planned —
a helper used by only three of the file's eight fold sites would
half-migrate the settled spelling for no counted-window reason. The
dupscan stand-in stays mandatory at stages 2 and 3 regardless (§6);
if it flags, the fix is comment wording or statement order, never a
weakened assert.

## 3. The legs — RED lines, typed pins, contamination gates, bites

Three new legs in
`crates/taskboard-ui-slint/tests/journeys/board_verb_undo_journeys.rs`,
appended after `us2_s5_redo_cancelled_delete_stays_on_stack` (ends
`:474`; the file is `journey_suites`' `board_verb_undo_journeys`
module, `tests/journey_suites.rs:47`), on the file's established
idiom (`fixture::two_board_state()` + the file's `board_journey` /
`commit_board_delete` helpers + `harness.press(ActionId::...)` +
`engine.settle(&harness.handle)` + `advance_time(0)`); the redo press
follows the `us2_s5` ceremony shape (`:312-338`).

**Fixture block** — one file-local seeder after `commit_board_delete`
(`:154`), reusing the shared recipes (no new habit-literal copy — the
#2194 constraint):

```rust
/// Seeds the cascade's subjects: two live habits on board one (the
/// shared journeys-support recipe, #2194), two live labels (the
/// fixture's shared seeder), and one tombstoned habit on board two —
/// the fold-must-preserve discriminator, hand-seeded into the roster
/// (the undo-family file's documented idiom).
fn seed_cascade_subjects(
    state: &mut taskboard_domain::AppState,
    fx: &fixture::TwoBoardFixture,
) -> (HabitId, HabitId, LabelId) { ... }
```

Body: `crate::journeys_support::state_habit(state, fx.board_one)`
twice (live habits `h1`, `h2` — capture their ids by reading the board
one habits back out of the map, the helper returns `()`); one more
`state_habit` on `fx.board_two`, flipped `deleted = true` with its
`RestoreRow` pushed into `state.roster.tombstoned_habits`;
`fixture::seed_labels(state, fx.board_one, &[])` (two live labels —
keep `green`). Plus the file's import line gains
`use crate::journeys_support::state_habit;` (the cross-module idiom,
e.g. `core_session_and_menu_journeys.rs:5`).

**The counts** (all assertions are counts, typed flags, and id
membership — order-free, text-free): seed = 2 live habits (board one)
+ 1 tombstoned habit (board two, hand-seeded roster row) + 2 live
labels (board one) ⇒ section precondition 1 row; after the delete
settle ⇒ 3 rows + `tombstoned_labels` contains `green`; after the undo
settle ⇒ 1 row (the discriminator survives, the restored rows leave) +
`green` gone + the habit rows live; after the redo settle ⇒ 3 rows +
`green` back.

1. **`us2_s6_cascade_tombstones_enter_the_deleted_sections`** — arm 1.
   Staging: seed; `board_journey`; precondition
   `get_habits_deleted_rows().row_count() == 1` (the hand-seeded row
   renders); `commit_board_delete(harness)`; settle; `advance_time(0)`;
   pins: `row_count() == 3` ("the cascade's tombstones enter the
   deleted-habits section"), `get_habits_has_deleted()`, typed roster
   membership (`tombstoned_habits` contains `h1`, `h2`, and the board
   two discriminator's id — "the fold preserves the unrelated
   tombstone"), and the labels half
   (`tombstoned_labels` contains `green`).
   - **RED on the un-edited tree**: the roster never folds ⇒ the
     section stays at 1 ⇒ the `row_count() == 3` pin fails
     `left: 1, right: 3`.
2. **`us2_s7_delete_undo_drains_the_cascade_tombstones`** — arm 2.
   Staging: seed; delete; settle; typed midpoint precondition
   `row_count() == 3` (the cascade entered — arm 1's face); then
   `harness.press(ActionId::AppUndo)`, `advance_time(0)`, settle,
   `advance_time(0)`; pins: the habit rows live again
   (`snapshot().habits.habits[&h1].deleted == false`, and `h2` — the
   fake's existing restore face, green before and after, and the
   habits-half twin of `us2_s3`'s subtree assertions), the section
   drains to exactly the discriminator (`row_count() == 1`), and the
   labels half drains (`!tombstoned_labels.iter().any(|row| row.id ==
   green)`).
   - **RED on the un-edited tree**: the midpoint fails first
     (`left: 1, right: 3` — the stale roster never gained the
     cascade's rows). **RED again on a delete-fold-only tree** (arm 1
     landed, arm 2 not): the midpoint passes, the drain pin fails
     (`left: 3, right: 1` — the restored rows keep rendering, the
     unguarded section's stale-present shape).
3. **`us2_s8_delete_redo_reenters_the_cascade_tombstones`** — arm 3.
   Staging: seed; delete; settle; undo; settle; typed midpoint
   precondition `row_count() == 1` (the drained state — arm 2's face)
   and `let pinned = snapshot().undo.redo_delete.expect("the undo
   published the redo-delete target")` (typed — the `us2_s5` idiom
   `:304-310`); then `harness.press(ActionId::AppRedo)`,
   `advance_time(0)` (re-arms the strip, dispatches nothing — the
   consent grammar `us2_s5` owns; unasserted here),
   `invoke_board_delete_strip_confirmed()`, `advance_time(0)`,
   `harness.assert_commands(&[StateCommand::Redo { consent:
   RedoConsent::ForEntry(pinned.entry) }])` (the staging's grammar
   dispatch), settle, `advance_time(0)`; pins: the cascade re-ran
   (`snapshot().habits.habits[&h1].deleted`), the section refills to
   `row_count() == 3`, and the labels half re-enters (`green` present
   again).
   - **RED on the un-edited tree**: the midpoint passes by accident
     (the hand-seeded row persists through both unfolded arms), the
     refill pin fails (`left: 1, right: 3`). **RED again on a
     delete+undo-folds tree** (arms 1–2 landed, arm 3 not): the
     midpoint passes, the refill fails at the same pin.

**Leg-name filter caution**: #2256 lands `us2_s6_*`/`us2_s7_*` legs in
the SIBLING file `undo_family_restore_clear_surfaces_journeys.rs`
before this chunk — bare `us2_s6` as a nextest filter substring would
run theirs too. The targeted runs use the distinctive fragments
`us2_s6_cascade`, `us2_s7_delete_undo`, `us2_s8_delete_redo` (§9 step
2), and stage 2 re-checks the sibling file's landed leg names before
relying on the fragments.

**Contamination gates (binding on stage 2)**: §3.1's RED line is what
MUST fail on the un-edited tree; if it greens un-edited, the staging
is contaminated (the fake never folds — a green means the staging
never dispatched the delete or read the wrong model): fix the staging,
never the assert. If §3.2 fails anywhere OTHER than its midpoint on
the un-edited tree, or §3.3 fails anywhere OTHER than its refill pin,
the staging is wrong. A failing new test may also be a production bug
— evaluate both before changing anything (AGENTS §5).

**Bite proof (partial-revert matrix)** — each single revert re-reddens
exactly its legs:
- revert the `DeleteBoard` arm's splice → §3.1 reddens (count 1);
  §3.2 reddens at its midpoint; §3.3 reddens at its midpoint.
- revert the `apply_board_undo` face's splice (arm 1 intact) → §3.2
  reddens at its drain pin (`left: 3, right: 1`); §3.3 reddens at its
  midpoint; §3.1 stays green.
- revert the `apply_board_redo` face's splice (arms 1–2 intact) →
  §3.3 reddens at its refill pin (`left: 1, right: 3`); §3.1, §3.2
  stay green.

## 4. Test law (AGENTS §5) and the byte-zero claims

### 4.1 Law

- **Typed outcomes only**: `row_count()` (structural), the typed bool
  property `get_habits_has_deleted`, typed id-keyed map lookups
  (`habits.habits[&id].deleted`), typed id-vec membership on the
  roster halves, typed `RedoConsent::ForEntry`. No row name, habit
  title, label title, or display text is read anywhere. No text
  assertions.
- **No sleep**: the harness `advance_time(0)` discipline; the settle
  is synchronous. No timers involved — no `tokio::time::pause`/`advance`.
- **Lowest layer**: the journey layer is the lowest rig that proves
  these folds — the same verdict as the parent chunk (`h4_remove_s3`,
  `habits_journey.rs:730-762`: "s2 owns routing; this leg owns
  application") and the #2256 plan's §4. The fake's contract comment
  (`fake_engine.rs:9-12`) declines fake-level arm tests ("deliberately
  not tested: the state engine's own insta suite owns command
  semantics"); the fake's `#[cfg(test)]` mod (`:1445-1554`) is the
  LEDGER's layer (the #1219 cross-family pop law), not the settle
  arms'. The rendered section (the refresh pass's roster mapping) is
  the fold's meaningful face, exactly as in the parent chunk.
- **The labels overlay's rendered face is snapshot-pinned, not
  staged**: the overlay's rows re-filter through the live label map
  AND the overlay board (`refresh.rs:1019-1028`) — staging it over a
  DELETED board would test the overlay's subject routing on a dead
  board, not the fold. The labels half's fold is pinned typed on the
  snapshot; the roster→rows render mapping is production code already
  covered by the restore-family legs.
- **No pin of today's behaviour, no quality ceiling**: every pin is a
  drain/refill/continuity fact on the fake's continuity contract; if
  the fake got strictly better, all still pass.
- **Never weaken a test**: every existing test stays byte-untouched —
  `us1_s1..s3`, `us2_s1..s5` of `board_verb_undo_journeys.rs`, the
  whole restore-family file, `h4_remove_s2..s4`, the fake's ledger
  self-tests. No assertion changes; no existing seeder is edited (the
  new seeder is additive).
- **#2194 constraint honoured**: the habit rows come from the shared
  `crate::journeys_support::state_habit` recipe — no ninth-plus copy
  of the `Habit` literal; the tombstoned discriminator is that
  recipe's output flipped, not a new literal. The wall-clock stamps in
  that recipe do not contaminate: no assertion reads a stamp.

### 4.2 Contamination analysis (why the targeted runs suffice)

The three splices change `AppState.roster` only when one of the three
arms settles on a state whose labels/habits maps are non-empty.
Measured: every existing settling leg of the board-delete family runs
on `two_board_state()` (`fixture.rs:899-944` — no labels, no habits),
so `derive_tombstones(&{}, &{empty maps})` derives EMPTY tombstone
halves and the re-assignment is the identity on an already-empty
roster. The m3a/batch2a legs hand-seed `UndoView` or roster rows but
never settle these arms; the action-roundup leg never settles the
delete. The splice assigns only the two tombstone halves —
`deleted_entries` and every other `AppState` field carry. No golden
PNG, `.geometry.toml` sidecar, census, or insta snapshot reads the
journeys' fake roster. Hence: no existing test can move.

### 4.3 Byte-zero verification

The diff touches exactly two test-side `.rs` files plus the plan. No
`.slint` byte, no named element added/removed/renamed (no
`.geometry.toml` sidecar moves), no census, no insta snapshot, no
golden PNG, **golden-ledger expectation: EMPTY**. Stage 2 proves it
with `git diff origin/main...HEAD --stat` showing exactly
`fake_engine.rs`, `board_verb_undo_journeys.rs` and the plan, and an
empty diff for `crates/taskboard-ui-slint/ui` and
`crates/taskboard-ui-slint/tests/goldens`. The PR is not HELD for
render or keyboard review.

- **Commits**: ONE commit lands the three splices + the fixture block
  + the three legs together (the RED runs are quoted in the body per
  the digest; the tree must be standalone-green at every commit — a
  legs-only commit would be red, forbidden by rebase-merge hygiene).
  A plan correction is its own `docs(plan): ...` commit.

## 5. UX journey plan question (AGENTS §7)

**Exempt — nothing a human can perceive changes** (the same verdict as
the parent chunk and #2256, plan §5): the chunk edits a test fake's
continuity arms and adds journey tests; the app's verbs, views,
badges, settings and rendering are byte-identical. "Pure
engine/storage/sync internals exempt" covers a journey fake; test
internals are not a user-visible capability. There is no UX journey
plan for this chunk and no `scripts/ux-coverage.sh` line to reproduce;
stage 2 states the exemption in its report instead of running the
gate.

## 6. Allowed files, gates, PR shape

- **Allowed files (exhaustive)**:
  - `crates/taskboard-ui-slint/tests/support/fake_engine.rs` — the
    three splice blocks (§2).
  - `crates/taskboard-ui-slint/tests/journeys/board_verb_undo_journeys.rs`
    — the fixture seeder + the three new legs (§3).
  - `.artifacts/plans/2026-12-23-fake-engine-delete-cascade-roster-plan.md`
    — plan-correction commits only (`docs(plan): ...`).
  - Nothing else: no production code, no `taskboard-domain` /
    `taskboard-state` edits, no `fixture.rs`, no
    `journeys_support.rs`, no `.slint`, no other test files, no
    `scripts/mutation-accepted.txt`, no golden regen of any kind.
- **Line-number drift note**: every `file:line` in this plan was
  measured at `c36dc8e27`. After #2256 lands (its four splices shift
  the fake's later lines by roughly +10–15), the stage-2 anchors are
  the arm names and structures of §2/§3 — re-measure, never splice by
  bare number.
- **Gates for stages 2 and 3**: no app `.slint` byte changes, so the
  binding gates are the targeted suites (the RED run and the GREEN
  run, §9 step 2/4) plus the dupscan stand-in, plus the pre-commit
  hooks (fmt + clippy through the memory gate) at commit time. The
  WHOLE UI-crate suite runs only if a `.slint` byte changes (not
  expected — the byte-zero proof gates that), in the sanctioned
  spelling only:
  `scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --no-fail-fast`.
  Rationale recorded: §4.2's contamination analysis is why targeted
  runs suffice for a support-file change here (the touched arms have
  no other callers with data); if stage 2 or 3 finds any doubt about a
  support-file side effect on another test binary, the whole-crate
  spelling above is the sanctioned fallback — run it, don't argue it.
  `cargo fmt --all -- --check` and `cargo deny check` run in the
  gate's `--preflight` mode if needed standalone. No coverage trio, no
  mutants (AGENTS §10; mutations only in dedicated mutation work —
  never in stage 2 or 3).
- **Dupscan stand-in** (both stages, mandatory before the report/PR):
  `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main
  10; echo "exit=$?"` — pass iff exit 0 AND no `counted:` line reports
  more than 0 new lines; quote the exact lines in the report.
- **PR title**: `test(ui): the journeys' FakeEngine board-delete
  cascade, its undo and redo faces re-derive the roster (#2287)`.
- **Merge class**: a test-only PR merges on green — no golden-ledger
  change (nothing HELD for render review), no keyboard-interaction
  change (nothing HELD for keyboard review). `Closes #2287` is the
  body's only close-linker; #2256 and the parent #2242 are named
  "related, untouched by this PR" — never behind a close keyword.
- **Long-command discipline (verbatim, binding for stages 2 and 3)**:
  a subagent is killed after ~600s without observable activity, so
  long silent commands kill working agents. The coverage trio never
  runs inside a subagent. Any command a subagent expects to exceed ~5
  minutes runs backgrounded with short interleaved polls and useful
  work between polls — and the agent commits all landed work BEFORE
  any wait. Flock deferral (#879): when the gate lock is contended and
  no other useful work remains, never block — commit all landed work,
  report "gate deferred: lock held by <holder>", and end the stage;
  the dispatcher runs the gate. Stage 3's scope ends at PR-open: it
  rebases, reviews, fixes, pushes, opens the PR, and reports — it does
  NOT watch CI; the dispatcher owns `gh pr checks --watch`, the
  `mergeStateStatus CLEAN` verification, teardown, and at-merge issue
  closures. Every cargo invocation goes through
  `scripts/memory-gate.sh` (or `scripts/run-quality-gates.sh` in its
  argument form for the suite); never bare cargo, never `--no-verify`.
  No local workspace suite, never the coverage trio, never
  `cargo mutants`. nextest 0.9.148 rejects `--no-fail-fast` together
  with `--no-run` — never combine them.

## 7. Needs a ruling

**R1 — does each fold need the journey that needs it, or is the
stale-absent roster itself the need?** The fake's contract
(`fake_engine.rs:9-12`) defers a fold "until legs exist"; the #881
precedent refused a face-less fold ("a future journey adds the face in
its own chunk"); #2287 was filed because the fake's PUBLISHED
projection diverges from the engine's derivation — a projection gap
with no journey today. Two readings:

1. **(Recommended) The legs create the need; the folds ride with
   them.** This chunk lands the three journey legs that stage the
   cascade and read the sections, and the three folds in the same
   standalone-green commit — the #2256 pattern (its §2 arms + §3 legs
   landed together), applied to the board family. The projection gap
   closes exactly when a test exists that needs it closed; no fold
   lands leg-less; the contract's letter and the #881 precedent both
   hold.
2. Defer the folds until some future journey organically needs the
   cascade's restore face (keep #2287 open as a projection-gap
   tracking issue). This keeps the contract's letter more literally
   but leaves the fake's published `AppState.roster` wrong after every
   board delete/undo/redo indefinitely — the divergence the issue
   measures — and this chunk would shrink to nothing.

Ruling class note: option 1 does not reverse any recorded decision
(both parent postures landed their folds together with their legs);
option 2 would keep a recorded deferral in place. The dispatcher may
take the recommended option under the 2026-12-23 standing
authorisation (internal-only chunk) and record it on #2287.

**Does a user see anything of this chunk: no** — the chunk is
test-only; the app binary and every rendered surface are
byte-identical.

No other decision here has live alternatives: the proving layer
(journey legs) follows the recorded #2242/#2256 precedent; the arm set
(three sites) is measured, not chosen; the fold spelling is the
settled per-arm posture the issue prescribes; the gate shape is this
dispatch brief's prescription.

## 8. Backlog bookkeeping

- **This chunk closes #2287 at merge** (`Closes #2287` in the PR
  body): the issue's named arms (the cascade, the `BoardDeleted` undo
  face, the `Redo` replay) land with their legs.
- **No new `backlog:` issue is expected from this chunk**: the only
  out-of-scope candidate found in planning — a rendered labels-overlay
  face for the cascade's tombstones — is deliberately snapshot-pinned
  instead (§4.1: the overlay's board filter over a deleted board is
  subject-routing staging, not the fold; recording it as work would
  file a staging question, not a gap). `DeleteLabel`'s fold stays
  deferred under the #2256 plan's §2.5 (its record lives on #2256, not
  re-filed here).
- Stages 2 and 3 comment on #2287 if they learn new facts (use
  `gh api`, never `gh issue view`), and file any new out-of-scope
  finding per the standing authorization — search first
  (`gh issue list --repo D4id4los/taskboard --search "<keywords>"
  --state all --limit 20`), full label set, title prefixed `backlog:`,
  body = summary + a link to this plan marked "branch copy; the
  dispatcher repoints it at main after the merge". Report the numbers.

## 9. Stage 2 prompt (implementation) — paste-ready

```text
You are the stage-2 IMPLEMENTATION agent for #2287 ("the journeys' FakeEngine board-delete cascade and its undo/redo faces never re-derive AppState.roster"), branch test/fake-engine-delete-cascade-roster-2026-12-23, worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-fake-engine-delete-cascade-roster-2026-12-23 (recreate it on that branch if missing, off the fetched origin/main — never on main; if the branch's PR already landed, work <branch>-v2 per AGENTS §8; if the worktree disappears, STOP and report — never recreate it yourself beyond the AGENTS §8 recreation). The CWD LAW: your shell resets cwd on EVERY command — every command starts with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-fake-engine-delete-cascade-roster-2026-12-23 && …`. The main checkout /home/viktoria/src/taskboard is STALE — never read or measure code there, never run any script from there.

1. SEQUENCING GATE — do this first; STOP and report if it fails: `git fetch origin --prune`, then verify #2256's fold is in your base tree: `git show origin/main:crates/taskboard-ui-slint/tests/support/fake_engine.rs | grep -n "derive_tombstones"` must show splices on the RestoreLabel/RestoreHabit arms and the RestoredEntity undo faces (the #2256 chunk), not only the DeleteHabit arm. If #2256's PR has not merged, STOP and report "sequencing: #2256 not in origin/main". Then rebase the branch onto origin/main (`git rebase origin/main` — the branch is empty or carries only plan commits; resolve nothing unless a real conflict appears). Line numbers in the plan were measured at c36dc8e27 and DRIFT after #2256 — anchor on the arm names and structures of plan §2/§3, never bare numbers.

2. Read AGENTS.md, docs/testing_strategy.org, the approved plan .artifacts/plans/2026-12-23-fake-engine-delete-cascade-roster-plan.md (§2 the three splice sites and their shape, §3 the legs and their RED lines, §4 the law and the contamination analysis, §6 the allowed files and gates — all normative), and the issue: gh api repos/D4id4los/taskboard/issues/2287 (body) and .../issues/2287/comments.

3. TDD, RED first. Write the fixture seeder and ALL THREE legs exactly as plan §3 spells them — us2_s6_cascade_tombstones_enter_the_deleted_sections, us2_s7_delete_undo_drains_the_cascade_tombstones, us2_s8_delete_redo_reenters_the_cascade_tombstones, appended after us2_s5_redo_cancelled_delete_stays_on_stack in crates/taskboard-ui-slint/tests/journeys/board_verb_undo_journeys.rs, with the seeder after commit_board_delete and the journeys_support import added — WITHOUT touching fake_engine.rs. Re-check the sibling file's landed leg names first (grep -n "us2_s6\\|us2_s7" crates/taskboard-ui-slint/tests/journeys/undo_family_restore_clear_surfaces_journeys.rs) so the filter fragments below stay distinctive; extend your fragments if they now collide. Run ONE targeted RED run (the ceiling for this stage's targeted runs; background it and poll — the first build on this lane may be cold):

   cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-fake-engine-delete-cascade-roster-2026-12-23 && scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites -E 'test(us2_s6_cascade) or test(us2_s7_delete_undo) or test(us2_s8_delete_redo)'

   (Stage-2 correction, 2026-12-24, measured live on nextest 0.9.148: the
   originally spelled quoted positional string `'us2_s6_cascade or …'` is
   ONE literal substring — it selected 0 of 1301 tests and nextest exited
   `no tests to run`. The `or` DSL rides `-E` with `test(<fragment>)`
   predicates; three bare positional patterns (implicit OR) select the
   same three legs.)

   Expected RED on the un-edited tree: us2_s6 fails its row_count pin ("the cascade's tombstones enter the deleted-habits section") with left: 1, right: 3; us2_s7 fails at its typed midpoint (left: 1, right: 3 — the stale roster never gained the cascade's rows); us2_s8 fails at its refill pin (left: 1, right: 3 — its midpoint passes by accident, plan §3.3 spells why). All pre-existing legs stay green. CONTAMINATION GATES (plan §3): if us2_s6 greens un-edited, or us2_s7/us2_s8 fail anywhere OTHER than their named lines, the staging is wrong — fix the staging, never the assert. A failing new test may also be a production bug — evaluate both before changing anything (AGENTS §5).

4. Land the three splice blocks per plan §2 in crates/taskboard-ui-slint/tests/support/fake_engine.rs — each block is the one-call-both-halves spelling (let tombstones = taskboard_domain::RestoreRoster::derive_tombstones(&state.labels, &state.habits); then both half assignments) with an ARM-SPECIFIC comment (plan §2's template; never a verbatim copy of a sibling site's comment): (a) the DeleteBoard arm — unconditionally after the cascade if-let block closes; (b) apply_board_undo's BoardDeleted face — after the habits restore loop, before the Some(RedoDeleteTarget) return; (c) apply_board_redo's BoardDeleted face — after the habits re-tombstone loop, before the match arm closes. NO fold on the BoardEdited faces or replace_redo_head_out_of_band; NO clock/by stamps, no new ledger faces, no hand-rolled filter twin, no shared helper. NOTHING else changes — allowed files are exhaustive (plan §6): no production code, no domain/state edits, no fixture.rs, no journeys_support.rs, no .slint, no other test files, no scripts/mutation-accepted.txt.

5. GREEN: re-run the step-3 targeted filter — all three legs pass. Then commit ONE standalone-green commit (the three splices, the seeder and the three legs together — a legs-only commit would be red on the tree, which rebase-merge hygiene forbids): subject `test(ui): the journeys' FakeEngine board-delete cascade, its undo and redo faces re-derive the roster (#2287)`, body quoting the RED run's failures verbatim and the GREEN run's counts as evidence. Never --no-verify. Before committing, `grep MemAvailable /proc/meminfo` must be ≥ 16000000 kB — poll with a background until-loop (no foreground sleeps ≥ 25 s); below the floor a commit's pre-commit clippy stalls — wait, never force. The pre-commit hooks run fmt + clippy through the memory gate; let them.

6. Byte-zero proof: `git diff origin/main...HEAD --stat` shows exactly fake_engine.rs, board_verb_undo_journeys.rs and the plan file; `git diff origin/main...HEAD -- crates/taskboard-ui-slint/ui crates/taskboard-ui-slint/tests/goldens` is empty. Quote both in the report. The whole UI-crate suite runs ONLY if a .slint byte changed (plan §6) — expected: it did not, so it does not run; if any doubt arises about a support-file side effect on another test binary, the sanctioned fallback is the whole-crate spelling `scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --no-fail-fast` (background + polls; commit all landed work BEFORE any wait; if the gate lock is contended and no useful work remains, report "gate deferred: lock held by <holder>" and end the stage — the dispatcher runs the gate).

7. Dupscan stand-in, mandatory before you report:

   cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-fake-engine-delete-cascade-roster-2026-12-23 && python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"

   Pass iff exit 0 AND no `counted:` line reports more than 0 new lines. Quote the exact lines in your report. A failure is a finding: restructure per plan §2's dupscan analysis (the arm-specific comments and the let-tombstones receiver line are the designed window-breakers) — never by weakening an assert.

8. No push, no PR — shipping is stage 3's job. Never merge, never touch main.

9. UX exemption: state in your report that this chunk is test-only (nothing a human can perceive changes) so the AGENTS §7 UX journey mandate and its gate do not apply (plan §5). Do NOT run scripts/ux-coverage.sh.

10. Backlog duty (standing authorization, AGENTS §7): comment new facts on #2287 (use gh api, never gh issue view) and file any new out-of-scope finding as a `backlog:` issue with the full label set (search first with `gh issue list --repo D4id4los/taskboard --search "<keywords>" --state all --limit 20`). Report the numbers.

11. Long-command discipline, verbatim: every cargo call goes through scripts/memory-gate.sh or scripts/run-quality-gates.sh <command>; the whole UI-crate suite only as scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --no-fail-fast; no local workspace suite; never the coverage trio; never cargo mutants. No tokio::time::sleep, no text assertions, no quality ceilings, no pins of today's behaviour; typed outcomes only. nextest 0.9.148 rejects --no-fail-fast together with --no-run — never combine them.

Report: the RED run's failing lines verbatim, the GREEN run's counts, the byte-zero proof lines, the dupscan lines, any whole-crate fallback run with its counts, any deviation from the plan and why, issues filed/commented.
```

## 10. Stage 3 prompt (review) — paste-ready

```text
You are the stage-3 REVIEW agent for #2287 ("the journeys' FakeEngine board-delete cascade and its undo/redo faces never re-derive AppState.roster"), branch test/fake-engine-delete-cascade-roster-2026-12-23, worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-fake-engine-delete-cascade-roster-2026-12-23. The CWD LAW: every command starts `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-fake-engine-delete-cascade-roster-2026-12-23 && …`; never read or measure code in /home/viktoria/src/taskboard (STALE). The code-quality mandate applies to you.

1. Begin by rebasing onto main: `git fetch origin --prune`, rebase the branch onto origin/main (the AGENTS §8 rebase dance — drop already-merged duplicate commits, resolve only real conflicts), push --force-with-lease if history was rewritten. Then review the FULL branch diff versus the post-rebase base (`git diff origin/main...HEAD`) against the approved plan .artifacts/plans/2026-12-23-fake-engine-delete-cascade-roster-plan.md (§2/§3/§4/§6 normative) and AGENTS rules. Read the issue via gh api repos/D4id4los/taskboard/issues/2287.

2. Functional focus — this chunk's specific traps: (a) exactly THREE splice blocks of plan §2 — the DeleteBoard arm, apply_board_undo's BoardDeleted face, apply_board_redo's BoardDeleted face — each the one-call-both-halves derive_tombstones spelling with an arm-specific comment, the DeleteBoard one UNCONDITIONAL after the cascade if-let; reject a whole-roster overwrite (it would wipe hand-seeded deleted_entries and roster fixtures), a hand-rolled filter twin, clock/by stamps, new ledger faces, any shared helper (the half-migration trap), or any fold on the BoardEdited faces / replace_redo_head_out_of_band; (b) the diff must contain ZERO production bytes outside the three allowed files (plan §6's exhaustive list) — no .slint byte, no named element, no golden/census/snapshot change, no fixture.rs or journeys_support.rs edit; (c) every existing test must be byte-untouched — a weakened or reworded existing assert (us2_s2..s5 especially: they are the legs the fix must not bend) is a blocker; (d) the three legs pin the typed facts of plan §3 with their midpoints intact — any row-name/habit-title/label-title read violates the no-text-assertions law; the counts are 1 → 3 → 1 → 3 through the round-trip; (e) the commit body quotes the RED and GREEN evidence; the commit is standalone-green on the post-rebase tree.

3. Code-quality mandate (verbatim): beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation (here: the fake must not grow an oracle — no grammar semantics beyond fixture continuity, no fold a journey does not need); (c) a single level of abstraction per function body: a function either orchestrates named operations or works in primitive data, never mixes. Findings are fixed on the branch like any other finding.

4. Re-run the gates yourself: the targeted GREEN filter `scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites -E 'test(us2_s6_cascade) or test(us2_s7_delete_undo) or test(us2_s8_delete_redo)'` (the §9 step-3 correction's `-E` spelling — a quoted positional string is one literal substring on nextest 0.9.148; background + polls; commit all landed work BEFORE any wait; if the lock is contended with no useful work left, report "gate deferred: lock held by <holder>" instead of blocking), plus `scripts/memory-gate.sh --preflight cargo fmt --all -- --check` and `scripts/memory-gate.sh --preflight cargo deny check`. The whole UI-crate suite only if a .slint byte changed (plan §6; sanctioned fallback spelling scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --no-fail-fast if a support-file side-effect doubt arises). Any failure is a finding. No coverage trio, no cargo mutants, never bare cargo, never --no-verify, no local workspace suite.

5. Dupscan stand-in, mandatory before the PR opens: `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"` — pass iff exit 0 AND no `counted:` line reports more than 0 new lines; quote the exact lines.

6. Fix every finding on the branch (amend/reword into the chunk's commit — no duplicate-subject fixups; a plan correction is its own `docs(plan): ...` commit).

7. Ship — your scope ends at PR-open: push the branch, open the PR to main with gh. Title: `test(ui): the journeys' FakeEngine board-delete cascade, its undo and redo faces re-derive the roster (#2287)`. Body: summary, the RED/GREEN evidence, `Closes #2287` as the ONLY close-linker; name #2256 and #2242 "related, untouched by this PR" (never behind a close keyword). Merge class to state in the body: test-only, merges on green — no golden-ledger change, no keyboard-interaction claim. Do NOT watch CI — the dispatcher owns gh pr checks --watch, the mergeStateStatus CLEAN verification, teardown, and at-merge issue closures.

8. Backlog duty: comment new facts on #2287; file any new out-of-scope finding as a `backlog:` issue with the full label set (search first). Report the numbers.

9. Teardown is the DISPATCHER's (stage 3's scope ends at PR-open) — do not remove the worktree.

Report: verdict, findings (functional + mandate), what you fixed, PR URL, the push confirmation, the dupscan lines, issues filed/commented. Never merge; never touch main.
```

## 11. Completion bookkeeping

- This chunk closes #2287 at merge (`Closes #2287` in the PR body;
  the dispatcher verifies `closingIssuesReferences`).
- Sequencing for the dispatcher: dispatch stage 2 only after #2256's
  PR has merged into `main` (its fold spelling and leg vocabulary are
  this chunk's base); stage 2 re-verifies in-tree and STOPs otherwise.
- Deliberately not dispatched here: the `BoardEdited` faces' folds (no
  label/habit liveness mutated — measured §1), the
  `replace_redo_head_out_of_band` fold (mutates no state map), the
  labels overlay's rendered cascade face (snapshot-pinned instead —
  §4.1), `DeleteLabel`'s fold (still deferred under the #2256 plan's
  §2.5, recorded on #2256), and the whole-`settle`-tail re-derivation
  alternative (rejected by the parent posture: it would wipe
  hand-seeded fixtures on every settle).
