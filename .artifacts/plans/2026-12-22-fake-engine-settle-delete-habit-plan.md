# [Plan] The journeys' FakeEngine settle gains the DeleteHabit tombstone arm (#2242)

- **Date**: 2026-12-22
- **Kind**: stage-1 TDD plan (single chunk, three-stage dispatch:
  plan → implement → review) for issue #2242.
- **Origin**: issue #2242 (`backlog: the journeys' FakeEngine settle has
  no DeleteHabit arm`), its two precedents #881 (the `DeleteLabel` arm)
  and #1024 (the `UpdateTask` effort-mask fold), the fake's own contract
  comment (`crates/taskboard-ui-slint/tests/support/fake_engine.rs:9-12`),
  and the domain's `DeleteHabit` grammar
  (`crates/taskboard-domain/src/command.rs:4378-4405`).
- **Status**: READY — one chunk, test-only, no operator ruling needed.
  Base: `origin/main` at `ba1ab6bbc` (branch
  `test/fake-engine-settle-delete-habit-2026-12-22`).
- **Diff shape**: two files, ~90 added `.rs` lines, zero production
  bytes. No `.slint` change of any kind (§4).

## 1. The gap, measured on the base tree (`ba1ab6bbc`)

- `FakeEngine::settle` is
  `crates/taskboard-ui-slint/tests/support/fake_engine.rs:540-1340`. Its
  apply `match` runs `:549-1336`; `StateCommand::DeleteHabit` has **no
  arm** — it falls into the log-and-keep fallback
  `other => tracing::debug!(...)` at `:1331-1335`. A settled
  `DeleteHabit` therefore mutates nothing: the habit row stays live in
  the published snapshot.
- The routing pin is real:
  `crates/taskboard-ui-slint/tests/journeys/habits_journey.rs:706-731`
  (`h4_remove_s2_confirm_tombstones_and_closes`) drains exactly
  `[StateCommand::DeleteHabit { .. }]` (`:726-729`). **Premise
  refinement** (not a refutation): the pin itself never calls `settle`
  — it pins routing only, per the file's routing-only law — so "the row
  stays live in the published snapshot" manifests in settle-bearing
  journeys, not in this pin. The recorded instance is the #2065 row-6
  leg's first staging (the issue body; the leg's landed doc comment on
  `fix/popover-walk-batch-2026-12-21` names the missing arm as the
  reason it staged through the fold instead).
- The settle carries habit-family arms for `HabitReorder` (`:824-826`),
  `StartHabitTracking`/`StopHabitTracking` (`:1185-1228`),
  `PauseHabit` (`:1251-1270`), `LogHabit` (`:1271-1295`) and
  `RestoreHabit` (`:1324-1330`) — only the delete verb is missing.
- **Roster continuity is missing too, and it is part of this gap**: the
  real engine re-derives `AppState.roster` at every publish
  (`crates/taskboard-state/src/core.rs:151-156`, via the domain's
  `RestoreRoster::derive_parts`,
  `crates/taskboard-domain/src/roster.rs:88-156`), but no settle arm
  ever touches `state.roster`. The UI's deleted-habits section reads
  `state.roster.tombstoned_habits`
  (`crates/taskboard-ui-slint/src/adapter/refresh.rs:1032-1048`; the
  `habits-has-deleted` property is pushed at `:1053`,
  `ui/app-window.slint:489`). Without a roster fold in the arm, a
  settled tombstone would flip `habits.habits[...].deleted` while the
  section stays empty — half the gap would survive the obvious fix.
  This is why the arm below has two halves.

## 2. The arm's shape — the precedents' pattern, decided

The domain's `DeleteHabit` grammar decides what dies and what survives
(`crates/taskboard-domain/src/command.rs:4378-4405`):

- the habit **row tombstones** (`deleted = true`, `clocks.deleted`,
  `by` stamp) — it is terminal-by-tombstone, *not* terminal-by-removal
  like #881's `DeleteLabel` (`fake_engine.rs:736-738`,
  `state.labels.remove(&id)`);
- **the log/events face outlives**: "The log is never touched — history
  outlives the tracker" (`command.rs:4397`); the log row's document
  shape has **no tombstone arm** by law (D-H5,
  `crates/taskboard-domain/src/appdata.rs:1436-1441`); the board-delete
  cascade states the same for the event maps (`command.rs:2524-2529`);
- a repeat is an accepted no-op (`command.rs:4380-4383`);
- the inverse is `RestoreHabit { id }` (`InverseClass::DeletedHabit`,
  `crates/taskboard-domain/src/undo.rs:1835-1838`, `:2050`).

**Decision — mirrored arm, reusing the domain's journal-free fold.**
`taskboard-state` exposes no reusable command fold (measured: no
`pub fn apply/fold` surface in `crates/taskboard-state/src/`), and the
real fold needs the journal (`derive_parts` takes
`&JournalState`; the fake carries no journal). The domain *does* expose
the journal-free tombstone fold the sync/push pipelines use:
`RestoreRoster::derive_tombstones(labels, habits)`
(`crates/taskboard-domain/src/roster.rs:168-187`). The arm is therefore:

```rust
StateCommand::DeleteHabit { habit } => {
    // The domain's DeleteHabit grammar (command.rs:4378): the row
    // tombstones; the log/events maps are never touched (D-H5). A
    // repeat tombstones a dead row — the accepted no-op falls out of
    // the same write. Fixture continuity, not an oracle (the file's
    // contract comment).
    if let Some(row) = state.habits.habits.get_mut(&habit) {
        row.deleted = true;
    }
    // The roster re-projection's continuity half: the engine derives
    // the roster at every publish (taskboard-state core.rs:151); the
    // fake folds the habits half with the domain's journal-free
    // tombstone fold (roster.rs:168) — the labels/journal sections
    // carry verbatim (the verb never touches them).
    state.roster.tombstoned_habits =
        taskboard_domain::RestoreRoster::derive_tombstones(
            &state.labels,
            &state.habits,
        )
        .tombstoned_habits;
}
```

- Spelling rationale: the tombstone half mirrors the grammar minimally
  (flag flip only — the journeys' re-derivations read `is_live()`
  (`crates/taskboard-domain/src/habit.rs:751`) and `deleted`; the
  clock/author stamps are the domain suite's oracle business, and the
  `DeleteTask` arm (`fake_engine.rs:832-836`) is the same minimal
  precedent). The roster half *reuses* the domain fold rather than
  re-deriving inline — a hand-rolled `filter(|h| h.deleted)` twin of
  `derive_tombstones` would be exactly the duplication the dupscan gate
  counts. Splice only the `tombstoned_habits` half: `derive_tombstones`
  returns empty `deleted_entries` by design (journal-free), and the
  fixtures seed no journal rows, but splicing keeps the labels half and
  any future seeded sections verbatim regardless.
- **No ledger face** — the #881 precedent posture exactly: the domain
  inverse exists (`RestoreHabit`, undo.rs:1835-1838) but no journey
  undoes a habit delete through the fake, and `DeleteLabel`'s arm
  pushes no face either despite `InverseClass::DeletedLabel`. A future
  Undo-after-DeleteHabit journey adds the face in its own chunk; this
  is the arm's one documented continuity limit.
- **Dupscan analysis (digest rule)**: the arm block (~12 non-blank
  lines) has no unchanged 12-line twin — `RestoreHabit`'s arm differs
  in its ledger-push tail and flag direction; the roster-splice
  expression has no twin anywhere. The new journey legs are the risk
  (§3): `h4_remove_s3` breaks the verbatim window with its
  precondition assert at closure line 3, `h4_remove_s4` diverges from
  line 1 of its closure (pause opener first); the longest contiguous
  verbatim run shared with unchanged code is 8 staging lines
  (`invoke_habits_context_requested` → confirm), under the 12-line
  gate floor. No shared helper needed; the stand-in dupscan is
  mandatory before the PR regardless (§6).

## 3. The real-grammar journeys — tests, RED lines, bite proof

**The #2065 row-6 premise, refuted and resolved.** The brief asks
whether "that existing leg" (`us2_s1_habit_pause_subject_death_
rebaselines_the_census`) switches to real-grammar staging or a new leg
pins a different behavior. Measured: **that leg does not exist on
`origin/main`** — the whole #2065 fix (commit `73b936a59`, the guarded
settle inside the absorbs) and its two subject-death legs live only on
the un-merged branch `fix/popover-walk-batch-2026-12-21` (open PR
#2254; `git merge-base --is-ancestor 73b936a59 HEAD` fails on this
base). There is nothing on this tree to switch. The decision:

- **New legs pin different behaviors.** The sibling leg's behavior is
  the *census re-baseline* (the guarded settle — #2065's fix, not on
  main; its leg stages the death through the fold because the fake had
  no arm). My legs pin the *apply-driven faces through the real
  grammar* — exactly what the sibling leg's doc comment says it could
  not pin. One behavior, one test holds across the two branches; when
  PR #2254 lands, its chunk may re-stage its leg onto the real grammar
  in its own round. Zero textual conflict measured: the sibling branch
  does not touch `fake_engine.rs` or `habits_journey.rs` (empty diff
  stat against `origin/main`).
- **Interference check (measured)**: on this base, opening the habit
  context menu over the open pause editor does NOT close it —
  `open_habit_context_menu`
  (`crates/taskboard-ui-slint/src/adapter/effects.rs:1358-1406`) runs
  `settle_pointer_conflict`
  (`crates/taskboard-ui-slint/src/adapter/seams/board.rs:465-489`,
  flows only) and `open_context_menu_with`
  (`crates/taskboard-ui-slint/src/adapter/seams/context.rs:240-274`,
  no popover funnel); the `settle_sibling_popovers(None)` modal
  takeovers (effects.rs `:100,132,618,989,1317,1331`; interpret.rs
  `:248,274,713,1157,1206`) do not include the habit context menu; the
  `HabitRemoveArm` effect (interpret.rs `:488-513`) and the confirm
  route (router.rs `:2047-2050`) run no funnel. The pause editor stays
  open until the settle's derive pass — the absorb
  (`refresh.rs:748-762`, HF1) is the only closer in the staged
  sequence. (The sibling branch's "context-menu route is unusable"
  note describes their tree's added settles, not this base.)

Two new tests in `crates/taskboard-ui-slint/tests/journeys/
habits_journey.rs`, immediately after `h4_remove_s2` (`:731`), both on
the `h4_remove` family's staging shape (`fixture::golden_state()` +
`state_habit(&mut state, board)` + `run_journey_no_escape`), layering
cleanly with the existing pin (s2 owns routing; s3/s4 own application):

1. **`h4_remove_s3_settled_tombstone_enters_the_deleted_section`** —
   the roster re-projection's apply-driven face. Staging: precondition
   assert first (`get_habits_deleted_rows().row_count() == 0`, "the
   fixture seeds no tombstones" — pins the delta *and* breaks the
   verbatim dup window with s2's body, §2), then the s2-shaped grammar
   dispatch (`invoke_habits_context_requested(0, 120.0, 120.0)` →
   `dispatch_action(ActionId::HabitRemove)` →
   `dispatch_action(ActionId::HabitRemoveConfirm)`), then
   `engine.settle(&harness.handle)`, `advance_time(0)`, and the pin:
   `get_habits_deleted_rows().row_count() == 1` (structural — the
   established oracle of
   `undo_family_restore_clear_surfaces_journeys.rs:424-435`; no row
   text is read). No drain re-assert: routing is s2's pin, not
   duplicated here.
   - **RED line on the un-edited tree**: the settle hits the
     `other =>` fallback, the row stays live, the roster never folds →
     `assert_eq!(rows.row_count(), 1, "the settled tombstone enters
     the deleted-habits section")` fails with `left: 0, right: 1`.
2. **`h4_remove_s4_settled_tombstone_absorbs_the_open_pause_editor`** —
   the pause editor's subject-death absorb's apply-driven face.
   Staging: open the pause editor first
   (`invoke_habits_pause_asked(0)` + `advance_time(0)` + assert
   `get_habits_pause_open()`, "the pause editor mounted"), then the
   same grammar dispatch over the same habit, then settle +
   `advance_time(0)`, then the pin:
   `assert!(!window.get_habits_pause_open(), "the settled tombstone
   absorbs the open pause editor")`. The fixture habit is the live
   roster's only row, so the pause opener, the context menu and the
   arm all resolve the same id (`effects.rs:1369`,
   `seams/habit.rs:169-186`).
   - **RED line on the un-edited tree**: the row stays live, the
     absorb at `refresh.rs:748-762` never fires → the closing assert
     fails with "the settled tombstone absorbs the open pause editor".

**Bite proof**: revert the settle arm (restore `DeleteHabit` into the
`other =>` catch-all) → both tests redden with exactly those two
lines; the arm is the single production-side delta. Partial-arm bite:
arm with the tombstone half only → s4 greens, s3 stays red (the roster
half is independently load-bearing — that is why the plan rejects the
flag-only arm).

**Contamination gate (binding on stage 2)**: if `h4_remove_s4` greens
on the *un-edited* tree, the staging is contaminated (something else
closed the editor) — fix the staging, never the assert. The RED-first
run decides this before the arm lands.

## 4. Test law (AGENTS §5) and the byte-zero claims

- **Typed outcomes only**: `row_count()` (structural), typed bool
  properties (`get_habits_pause_open`), no row-name/label text read
  anywhere. No text assertions.
- **No sleep**: the harness's `advance_time(0)` discipline; the settle's
  refresh is synchronous.
- **Lowest layer**: the journey layer *is* the lowest layer that can
  exercise `FakeEngine::settle` — the fake lives in the journeys'
  support module and no lower rig drives it. The grammar semantics
  themselves stay owned by the domain suite (`command.rs:10327`,
  `roster/tests.rs:153,219,249`) — nothing here re-pins them.
- **No pin of today's behaviour, no quality ceiling**: both pins are
  existence facts (the tombstoned row appears; the editor unmounts).
  If the code got strictly better, both still pass.
- **Never weaken a test**: `h4_remove_s2`, `h4_remove_s1`,
  `us2_s2_restore_habit_dispatches_log_untouched` and the ledger
  self-tests in `fake_engine.rs:1429-1532` are untouched; no assertion
  changes.
- **Byte-zero verification (measured)**: the diff touches exactly two
  test-side `.rs` files. No `.slint` byte changes, no named element
  added/removed/renamed (so no `.geometry.toml` sidecar moves), no
  census change, no snapshot change, no golden PNG or golden-ledger
  change (expected: none — a test-support arm and two journey legs;
  verified: no `ui/` file is in scope). The PR is therefore not HELD
  for render or keyboard review.
- Commits: ONE commit lands the legs + the arm together (the RED runs
  are quoted in the body per the digest; the tree itself must be
  standalone-green at every commit — a test-only commit without the
  arm would be red, so the split is forbidden by rebase-merge
  hygiene).

## 5. UX journey plan question (AGENTS §7)

**Exempt — nothing a human can perceive changes.** The chunk adds a
test-support match arm and two journey tests; the UI's behaviour,
views, verbs, badges and settings are byte-identical. The AGENTS §7
mandate covers "any new verb, badge, view, or setting a human can
perceive or act on; pure engine/storage/sync internals exempt" — a
journey fake's continuity arm is test internals. No UX journey plan
exists for this chunk, so there is no `scripts/ux-coverage.sh
<plan> --gate --root .` line to reproduce; stage 2 states the
exemption in its report instead of running the gate. (For the record,
the byte-identical spelling of the gate stage 2 would run *if* a plan
existed is: `scripts/ux-coverage.sh <plan> --gate --root .` — it does
not apply here.)

## 6. Allowed files, gates, PR shape

- **Allowed files (exhaustive)**:
  - `crates/taskboard-ui-slint/tests/support/fake_engine.rs` — the one
    arm (+ its comment).
  - `crates/taskboard-ui-slint/tests/journeys/habits_journey.rs` — the
    two new legs after `:731`.
  - `.artifacts/plans/2026-12-22-fake-engine-settle-delete-habit-plan.md`
    — plan-correction commits only (`docs(plan): ...`).
  - Nothing else: no production code, no `taskboard-domain` /
    `taskboard-state` edits, no `fixture.rs`, no `.slint`, no other
    test files, no `scripts/mutation-accepted.txt`.
- **Gates for stages 2 and 3 — the WHOLE UI-crate suite**, not a
  subset: `scripts/run-quality-gates.sh cargo nextest run -p
  taskboard-ui-slint --no-fail-fast`. Why whole: the dispatcher rules
  make the UI-crate suite a never-subset gate (named-element/golden
  law), and both touched files are shared journey infrastructure —
  `fake_engine.rs` compiles into every journey binary via
  `mod support`, so a support-file regression can surface in any
  journey, not only the new legs. The pre-commit hooks (fmt + clippy
  through the memory gate) run at commit time; `cargo fmt --all --
  --check` and `cargo deny check` run in the gate's `--preflight` mode
  if needed standalone. No coverage trio, no mutants (AGENTS §10; a
  plan's mutation note is a hand-off note, not a stage-2/3
  deliverable).
- **PR title**: `test(ui): the journeys' FakeEngine settle applies the
  DeleteHabit tombstone (#2242)`.
- **Merge class**: a test-only PR merges on green — no golden-ledger
  change (nothing HELD for render review), no keyboard-interaction
  change (nothing HELD for keyboard review). `Closes #2242` is the
  body's only close-linker; #2256 (filed from this plan, §8) is named
  "related, untouched by this PR" — never behind a close keyword.
- **Dupscan stand-in** (both stages, mandatory before the PR):
  `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main
  10; echo "exit=$?"` — pass iff exit 0 and no `counted:` line reports
  more than 0 new lines; quote the exact lines in the report.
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

## 7. Needs a ruling

**None.** The arm's shape (mirror + reuse the domain's
`derive_tombstones`), the splice-only-the-habits-half decision, the
no-ledger-face posture (#881 precedent), and the new-legs-vs-switch
resolution are technical continuity decisions inside the fake's
documented contract — no user-visible behaviour, no architecture
choice with live alternatives, no tool policy. The one operator-
adjacent item (whether PR #2254's row-6 leg should re-stage onto the
real grammar once both land) belongs to that chunk's own round and is
recorded here as a note, not a ruling request.

## 8. Backlog bookkeeping

- Filed from this plan: **#2256** ("backlog: the journeys' FakeEngine
  settle never re-derives AppState.roster — the restore/label arms
  leave the deleted sections stale", labels `backlog testing p3
  effort:low scope:existing`) — the general roster-continuity posture
  this chunk fixes only for the `DeleteHabit` arm's habits half.
  Stages 2 and 3 comment on it if they learn new facts, and file any
  new out-of-scope finding per the standing authorization.

## 9. Stage 2 prompt (implementation) — paste-ready

```text
You are the stage-2 IMPLEMENTATION agent for #2242 ("the journeys' FakeEngine settle gains the DeleteHabit tombstone arm"), branch test/fake-engine-settle-delete-habit-2026-12-22, worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-fake-engine-settle-delete-habit-2026-12-22 (recreate it on that branch if missing, off the fetched origin/main — never on main; if the branch's PR already landed, work <branch>-v2 per AGENTS §8). The CWD LAW: your shell resets cwd on EVERY command — every command starts with `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-fake-engine-settle-delete-habit-2026-12-22 && …`. The main checkout /home/viktoria/src/taskboard is STALE — never read or measure code there.

1. Read AGENTS.md, docs/testing_strategy.org, the approved plan .artifacts/plans/2026-12-22-fake-engine-settle-delete-habit-plan.md (§2 the arm, §3 the legs and their RED lines, §4 the law, §6 the allowed files and gates — all normative), and the issue: gh issue view 2242 -R D4id4los/taskboard.

2. TDD, RED first. Write BOTH journey legs exactly as §3 spells them — h4_remove_s3_settled_tombstone_enters_the_deleted_section and h4_remove_s4_settled_tombstone_absorbs_the_open_pause_editor, in crates/taskboard-ui-slint/tests/journeys/habits_journey.rs immediately after h4_remove_s2 (ends :731 on the base tree) — WITHOUT touching fake_engine.rs. Run ONE targeted RED run (the ceiling for this stage's targeted runs; background it and poll — the first build on this lane is cold):

   cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-fake-engine-settle-delete-habit-2026-12-22 && scripts/memory-gate.sh cargo nextest run -p taskboard-ui-slint --test journey_suites h4_remove_s

   (Erratum, corrected at stage 2: the original spelling `--test
   habits_journey` names no test target — the journeys file is a module
   of the `journey_suites` binary (`tests/journey_suites.rs:74-75`); the
   stage-2 RED run used `--test journey_suites h4_remove_s`.)

   Expected RED: s3 fails `assert_eq!(rows.row_count(), 1, "the settled tombstone enters the deleted-habits section")` with left: 0, right: 1; s4 fails `assert!(!window.get_habits_pause_open(), "the settled tombstone absorbs the open pause editor")`; s1/s2 stay green. CONTAMINATION GATE: if s4 is GREEN on this un-edited tree, the staging is contaminated (something else closed the editor) — fix the staging, never the assert, and re-run the RED run. A failing new test may also be a production bug — evaluate both before changing anything (AGENTS §5).

3. Land the arm per plan §2 in crates/taskboard-ui-slint/tests/support/fake_engine.rs: one DeleteHabit arm — the tombstone half (flag flip only) plus the roster splice via taskboard_domain::RestoreRoster::derive_tombstones(&state.labels, &state.habits).tombstoned_habits, splice ONLY the tombstoned_habits half, no ledger face (the #881 DeleteLabel posture), with §2's comment. No clocks/by stamps (fixture continuity; the DeleteTask arm precedent). NOTHING else changes — allowed files are exhaustive (plan §6): no production code, no domain/state edits, no fixture.rs, no .slint, no other test files.

4. Commit ONE standalone-green commit (the legs and the arm together — a test-only commit without the arm would be red on the tree, which rebase-merge hygiene forbids): subject `test(ui): the journeys' FakeEngine settle applies the DeleteHabit tombstone (#2242)`, body quoting the RED run (step 2's failures verbatim) and the GREEN run (step 5's pass) as evidence. Never --no-verify. Before committing, `grep MemAvailable /proc/meminfo` must be ≥ 16000000 kB — poll with a background until-loop (no foreground sleeps ≥ 25 s); below the floor a commit's pre-commit clippy stalls — wait, never force. The pre-commit hooks run fmt + clippy through the memory gate; let them.

5. Gate: run the WHOLE UI-crate suite (never a subset — both touched files are shared journey infrastructure):

   cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-fake-engine-settle-delete-habit-2026-12-22 && scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --no-fail-fast

   Background it and poll with useful work between polls (it exceeds ~5 minutes on a cold target dir). If the gate lock is contended and no useful work remains: commit all landed work, report "gate deferred: lock held by <holder>", and end the stage — the dispatcher runs the gate.

6. Dupscan stand-in, mandatory before you report:

   cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-fake-engine-settle-delete-habit-2026-12-22 && python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"

   Pass iff exit 0 AND no `counted:` line reports more than 0 new lines. Quote the exact lines in your report. A failure is a finding: restructure per plan §2's dupscan analysis (the precondition assert and the s4 ordering are the designed window-breakers) — never by weakening an assert.

7. No push, no PR — shipping is stage 3's job. Never merge, never touch main.

8. UX exemption: state in your report that this chunk is test-only (nothing a human can perceive changes) so the AGENTS §7 UX journey mandate and its gate do not apply — there is no plan line to reproduce (plan §5). Do NOT run scripts/ux-coverage.sh.

9. Backlog duty (standing authorization, AGENTS §7): comment new facts on #2256 (the roster-continuity posture this chunk only half-fixes, by design) and file any new out-of-scope finding as a `backlog:` issue with the full label set (search first). Report the numbers.

10. No tokio::time::sleep, no text assertions, no quality ceilings, no pins of today's behaviour; typed outcomes only; no coverage trio; never cargo mutants; every cargo invocation through scripts/memory-gate.sh (or scripts/run-quality-gates.sh in argument form for the suite). nextest 0.9.148 rejects --no-fail-fast together with --no-run — never combine them.

Report: the RED run's failing lines verbatim, the GREEN run's counts, the gate result (or the deferral), the dupscan lines, per-gate results, any deviation from the plan and why, issues filed/commented.
```

## 10. Stage 3 prompt (review) — paste-ready

```text
You are the stage-3 REVIEW agent for #2242 ("the journeys' FakeEngine settle gains the DeleteHabit tombstone arm"), branch test/fake-engine-settle-delete-habit-2026-12-22, worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-fake-engine-settle-delete-habit-2026-12-22. The CWD LAW: every command starts `cd /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-fake-engine-settle-delete-habit-2026-12-22 && …`; never read or measure code in /home/viktoria/src/taskboard (STALE). The code-quality mandate applies to you.

1. Begin by rebasing onto main: `git fetch origin --prune`, rebase the branch onto origin/main (the AGENTS §8 rebase dance — drop already-merged duplicate commits, resolve only real conflicts), push --force-with-lease if history was rewritten. Then review the FULL branch diff versus the post-rebase base (`git diff origin/main...HEAD`) against the approved plan .artifacts/plans/2026-12-22-fake-engine-settle-delete-habit-plan.md (§2/§3/§4/§6 normative) and AGENTS rules. Read the issue: gh issue view 2242 -R D4id4los/taskboard.

2. Functional focus — this chunk's specific traps: (a) the arm must be EXACTLY the two halves of plan §2 — tombstone flag flip + tombstoned_habits-only splice via RestoreRoster::derive_tombstones; reject clock/by stamps, ledger faces, a labels/journal-section rewrite, or a hand-rolled filter twin of the domain fold (that twin is the duplication the gate counts); (b) the diff must contain ZERO production bytes outside the two allowed test-side files (plan §6's exhaustive list) — no .slint byte, no named element, no golden/census/snapshot change (if any shows up, the PR is wrongly held and the plan violated); (c) h4_remove_s1/s2 and every other existing test must be byte-untouched — a weakened or reworded existing assert is a blocker; (d) the legs must pin the typed facts of §3 (row_count == 1; !get_habits_pause_open) with the precondition asserts intact — a leg asserting row names or label text violates the no-text-assertions law; (e) the commit body must quote the RED and GREEN evidence; the commit must be standalone-green on the post-rebase tree.

3. Code-quality mandate (verbatim): beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation (here: the fake must not grow an oracle — no grammar semantics beyond fixture continuity); (c) a single level of abstraction per function body: a function either orchestrates named operations or works in primitive data, never mixes. Findings are fixed on the branch like any other finding.

4. Re-run the gates yourself: the whole UI-crate suite `scripts/run-quality-gates.sh cargo nextest run -p taskboard-ui-slint --no-fail-fast` (background + polls; commit all landed work BEFORE any wait; if the lock is contended with no useful work left, report "gate deferred: lock held by <holder>" instead of blocking), plus `scripts/memory-gate.sh --preflight cargo fmt --all -- --check` and `scripts/memory-gate.sh --preflight cargo deny check`. Any failure is a finding. No coverage trio, no cargo mutants, never bare cargo, never --no-verify.

5. Dupscan stand-in, mandatory before the PR opens: `python3 -I -B /var/tmp/tbdisp-verify/dupscan.py "$PWD" origin/main 10; echo "exit=$?"` — pass iff exit 0 AND no `counted:` line reports more than 0 new lines; quote the exact lines.

6. Fix every finding on the branch (amend/reword into the chunk's commit — no duplicate-subject fixups; a plan correction is its own `docs(plan): ...` commit).

7. Ship — your scope ends at PR-open: push the branch, open the PR to main with gh. Title: `test(ui): the journeys' FakeEngine settle applies the DeleteHabit tombstone (#2242)`. Body: summary, the RED/GREEN evidence, `Closes #2242` as the ONLY close-linker; name #2256 "related, untouched by this PR" (never behind a close keyword). Merge class to state in the body: test-only, merges on green — no golden-ledger change, no keyboard-interaction claim. Do NOT watch CI — the dispatcher owns gh pr checks --watch, the mergeStateStatus CLEAN verification, teardown, and at-merge issue closures.

8. Backlog duty: comment new facts on #2256; file any new out-of-scope finding as a `backlog:` issue with the full label set (search first). Report the numbers.

9. Teardown is the DISPATCHER's (stage 3's scope ends at PR-open) — do not remove the worktree.

Report: verdict, findings (functional + mandate), what you fixed, PR URL, the push confirmation, the dupscan lines, issues filed/commented. Never merge; never touch main.
```

## 11. Completion bookkeeping

- This chunk closes #2242 at merge (`Closes #2242` in the PR body).
- #2256 stays OPEN (queued): this chunk fixes only the `DeleteHabit`
  arm's habits half; the restore/label arms' roster posture is that
  issue's work. The dispatch plan that picks up #2256 (or the chunk
  that lands PR #2254, if it re-stages its row-6 leg onto the real
  grammar) cites this plan's §2 for the fold spelling.
- Deliberately not dispatched here: the sibling branch's row-5/row-6
  census pins (PR #2254's own scope), the remaining habit verbs'
  settle arms (the fake's documented `other =>` posture — #2256
  carries the general posture), and any Undo-after-DeleteHabit ledger
  face (no journey needs it; a future chunk adds it).
