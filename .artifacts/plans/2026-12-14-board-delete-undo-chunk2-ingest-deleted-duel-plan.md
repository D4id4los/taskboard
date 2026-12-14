# [Plan] Board-delete undo, chunk 2 — the files-lane ingest duels `deleted` by clock (C2)

- **Date**: 2026-12-14
- **Kind**: stage-1 implementation plan — TDD-first chunk plan for
  stage 2. No code in this commit.
- **Origin (normative)**:
  `.artifacts/plans/2026-12-14-board-delete-undo-no-loss-design-plan.md`
  — §2 change **C2** (the ingest-vs-absorb `deleted` leg), §4 cost row
  "C2 ingest duel", §5 risk 1 (the `Absorb`/`Ingest` split is the
  precision risk), §6 OD-B (the accepted ruling), §7 chunk-list entry 2
  (branch, scope, pinned tests, ADR note). The evidence base is
  `.artifacts/reports/2026-12-14-board-delete-undo-interleaving-report.md`
  (§1.4 what the OR was designed for, §3.1 S6, probe 5).
- **Status**: READY — chunk 1 (C1 + C4) merged to `origin/main` as PR
  #1935 (merge commit `fb0a41c8f`); chunk 2 is dispatchable off the
  fetched `origin/main`.
- **Boundary (explicit non-goals)**: domain crate only
  (`crates/taskboard-domain`) plus the one ADR doc note. No migration,
  no wire-format/serde change, no UI, no new commands or error
  variants, no `merge_board_pair` change (its `deleted` leg is already
  the clock duel — reconcile.rs:340), no transport changes (chunk 3
  owns `board_cycle.rs`). No UX journey plan in origin (design §6
  OD-F).

## 1. Current behaviour, recorded (file:line, all read in this worktree)

The three files-lane entity pair merges OR the `deleted` flag and
field-max the clock:

- `crates/taskboard-domain/src/reconcile.rs:283` `merge_stack_pair` —
  `deleted: local.deleted || bound.deleted` (:301); `clocks.deleted` is
  `lc.deleted.max(bc.deleted)` (:305); `authors` is
  `StackAuthors::default()` (:307).
- `reconcile.rs:354` `merge_label_pair` — OR at :363, max at :367,
  `LabelAuthors::default()` (:369).
- `reconcile.rs:390` `merge_task_pair` — OR at :470; `clocks.deleted`
  max at :556; `authors.deleted` picked by clock
  (`pick(&local.authors.deleted, &bound.authors.deleted, lc.deleted,
  bc.deleted)`, :536-541).

Callers today:

- **Ingest** (the files snapshot pair merges):
  `crates/taskboard-domain/src/pipeline.rs:1961` (`merge_stack_pair`),
  `:1971` (`merge_label_pair`), `:1980` (`merge_task_pair`) — all
  inside `apply_files_board_snapshot_with_index`
  (`pipeline.rs:1854`). This is the OR that overrules the wire fold
  (the wire says live, the engine keeps it dead) — the contradiction
  C2 removes.
- **Duplicate collapse** (keeps the OR, unchanged):
  `plan_reconcile`'s pair steps at `reconcile.rs:132` (stacks), `:169`
  (labels), `:218` (tasks); and the series-twin survivor merge
  `series_survivor_merge` at `crates/taskboard-domain/src/merge.rs:2038`
  (calls `merge_task_pair(survivor, doomed)`).
- `merge_board_pair` (`reconcile.rs:328`) already duels `deleted` by
  clock (:340) — nothing changes there; its files-lane caller
  `pipeline.rs:1914` is untouched.

Duel primitives available (do not re-implement):
`authored_remote_wins(remote_ts, remote_author, field_clock,
field_author)` — strict `>` on the `(clock, author)` tuple
(`merge.rs:125-132`); a full-tuple tie keeps local, matching
`authored_tombstone_wins`' "a tie never deletes" posture
(`merge.rs:152-161`). `AuthorId`'s `None < Some` leg makes an authored
restore beat an authorless re-assertion at equal clock.

## 2. The change

### 2.1 The `DeletedDuel` parameter (reconcile.rs)

Add near the top of `reconcile.rs`:

```rust
/// How a pair merge resolves the `deleted` leg.
///
/// `Absorb` is the duplicate-collapse rule: either side's tombstone
/// survives (the OR the crash-window collapse and the series-twin
/// survivor merge were designed for — design plan §1.4, report §1.4).
///
/// `Ingest` is the files-lane wire rule: the incoming row's
/// `deleted` fact duels the local row's by the `(clock, author)`
/// tuple (`authored_remote_wins`); a strictly newer undelete
/// resurrects, a tie keeps local. This makes the ingest agree with
/// the wire fold it consumes (both clock duels) and with ADR 0004's
/// deletion rule (OD-B).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DeletedDuel {
    Absorb,
    Ingest,
}
```

`merge_stack_pair`, `merge_label_pair`, `merge_task_pair` each gain a
final parameter `deleted_duel: DeletedDuel` (a parameter, not a fork —
the D-BF9 one-merger law, design §4). The `deleted` leg becomes:

```rust
deleted: match deleted_duel {
    DeletedDuel::Absorb => local.deleted || bound.deleted,
    DeletedDuel::Ingest => if crate::merge::authored_remote_wins(
        bc.deleted, bound.authors.deleted,
        lc.deleted, local.authors.deleted,
    ) { bound.deleted } else { local.deleted },
},
```

with two recorded details:

- `clocks.deleted` stays the field-wise max in **both** modes
  (merge monotonicity is untouched; the proptests already pin it).
- The author slot follows the duel winner in `Ingest` mode: for the
  task pair, `authors.deleted` is picked by the duel outcome (winner's
  author; a tie keeps local's), replacing the plain clock pick at
  :536-541 when `Ingest`. For stacks and labels this is a no-op
  today — `merge_stack_pair`/`merge_label_pair` set `authors` to
  `::default()` (:307/:369); keep that as-is (widening author slots
  to stacks/labels is out of scope; nothing reads them on this leg).
  In `Absorb` mode nothing changes anywhere.

### 2.2 Caller updates

- `pipeline.rs:1961`, `:1971`, `:1980` pass `DeletedDuel::Ingest`.
- `reconcile.rs:132`, `:169`, `:218` (duplicate collapse) and
  `merge.rs:2038` (`series_survivor_merge`) pass
  `DeletedDuel::Absorb` — semantics byte-identical to today.
- `merge_board_pair` gains no parameter.

`DeletedDuel` is `pub(crate)`: both call sites live in the domain
crate; no external API surface is added.

### 2.3 Doc note (ADR 0004)

`docs/adr/0004-sync-conflict-policy.org` gains a short amendment
section (dated 2026-12-14, citing design plan §2/C2 and ruling OD-B):
the files-lane ingest's `deleted` leg is now a clock duel (the same
rule this ADR states for the Deck lane), while the duplicate-collapse
collapse paths keep the OR; consequence — a witness device converges a
remote undelete live instead of holding the tombstone (report §3.1
S6). No status change to the ADR beyond the amendment note.

## 3. Test plan (TDD; names are contractual)

### 3.1 Amended tests (mechanical, not a weakening)

Every existing direct call site of the three functions gains the
`DeletedDuel::Absorb` argument with zero assertion changes — the
semantics of those tests are unchanged:

- `reconcile.rs` unit tests: `stack_pair_fields_resolve_by_the_newer_order_clock`
  (:1190), `stack_pair_merge_is_deleted_when_either_side_is` (:1218),
  `label_pair_merge_is_deleted_when_either_side_is` (:1233),
  `the_pair_merge_folds_the_two_membership_maps` (:904),
  `task_merge_newer_clock_wins_per_field` (:955),
  `task_pair_local_newer_clocks_win_every_field` (:1261),
  `task_pair_field_ties_go_to_the_bound_row_including_position` (:1337),
  `task_pair_merge_is_deleted_when_either_side_is` (:1383).
- `reconcile.rs` proptests: `task_merge_newer_clock_wins_and_clocks_are_fieldwise_max`
  (:1682), `stack_label_merges_keep_fieldwise_max_clocks` (:1698).
- Any other in-crate call site the compiler flags.

These pin the **Absorb** half of the split: the duplicate-collapse
semantics survive the parameterization exactly as they were (design §5
risk 1's mitigation — the duplicate callers stay pinned by their
existing tests).

### 3.2 New tests — the `Ingest`/`Absorb` split pinned both ways

In `reconcile.rs` `mod tests` (one behaviour per test, typed/structural
assertions, no text assertions):

1. `an_ingest_duel_lets_a_strictly_newer_wire_undelete_resurrect_the_pair`
   — local row tombstoned (`deleted=true`, `clocks.deleted=t1`,
   authored), bound row live (`deleted=false`, `clocks.deleted=t2`):
   under `Ingest` the merge is live and the clocks max to `t2`. One
   fixture per entity class (stack, label, task) — three tests, or one
   test per entity kept as three named tests to keep one-behavior-one-test.
2. `an_ingest_duel_keeps_local_deleted_on_an_equal_clock_tie` —
   same fixture with `t2 == t1` (and authored-vs-authorless authors to
   exercise the tuple): under `Ingest` the row stays tombstoned (the
   pinned tie direction, matching `authored_tombstone_wins`).
3. `an_ingest_duel_lets_a_strictly_newer_wire_delete_tombstone_the_pair`
   — local live at `t1`, bound deleted at `t2`: `Ingest` tombstones
   (the duel is symmetric, not undelete-only).
4. `absorb_and_ingest_disagree_on_the_same_fixture` — the identical
   (local tombstoned older / bound live newer) fixture run under both
   modes: `Absorb` keeps it deleted, `Ingest` resurrects it. This is
   the design §5 risk-1 pin: passing `Ingest` where `Absorb` belongs
   would resurrect absorbed duplicates; passing `Absorb` at ingest
   would brick witness convergence. Asserts both outcomes from one
   fixture.
5. `absorb_keeps_the_undelete_absorbed_even_when_strictly_newer` — the
   series-twin shape at the pair level: doomed live row with a newer
   undelete clock merged via `series_survivor_merge` keeps the
   survivor tombstoned (pins `merge.rs:2038` stays `Absorb`; add the
   test next to the existing series tests in `merge.rs` if the
   fixture is cheaper there).

### 3.3 New tests — the witness-ingest probes (design §7 entry 2)

In `pipeline.rs`'s test module, in the existing files-lane section
(the `run_files` harness at :9209-9219 makes these short):

6. `a_witness_ingest_resurrects_a_strictly_newer_wire_undelete` — the
   S6 inverted probe: local task (and one stack and one label fixture)
   tombstoned at `t1`; the snapshot carries the same ids live with
   `deleted=false` at `t2 > t1`; after
   `apply_files_board_snapshot` the rows are live in the returned
   state. Assert terminal state, not fold events.
7. `a_witness_ingest_keeps_a_tombstone_on_an_equal_clock_tie` — the
   same fixture at `t2 == t1`: rows stay tombstoned.
8. `a_witness_ingest_never_resurrects_a_row_the_wire_also_tombstoned` —
   snapshot row deleted at `t2 > t1`: stays/becomes tombstoned
   (guards against an accidental "Ingest only ever undeletes"
   implementation).

Before writing these, stage 2 surveys every existing
`apply_files_board_snapshot`-path test whose fixture relies on the OR
(a tombstoned local child row surviving a live wire row): any such pin
is amended to `Ingest` semantics with a recorded cause in the test
comment — the survey's outcome is reported; if none exist, say so in
the stage-2 report. (Survey in this worktree found no child-row pin:
the files-lane tombstone tests at pipeline.rs:9292 and :9455 exercise
the board row's intent shield and the Deck push path respectively,
both untouched by C2.)

### 3.4 Test rules in force (AGENTS §5 / testing_strategy §9)

No sleeps (these are pure functions — trivially deterministic); no
text assertions; no quality ceilings; one behaviour per test at the
lowest layer (the pair-level pins live in `reconcile.rs`; the
pipeline-level pins live in `pipeline.rs` only for the caller-wiring
fact, not as duplicated unit tests); a newly failing test is a bug
candidate in production code first.

## 4. Commits (branch `feat/files-ingest-deleted-duel`, off fetched `origin/main`)

Every commit standalone (rebase-merge hygiene; hooks green):

1. `feat(domain): duel the files-lane ingest deleted leg by clock (C2)`
   — `DeletedDuel`, the three signatures, the caller flips (pipeline
   `Ingest`; reconcile + `series_survivor_merge` `Absorb`), the §3.1
   mechanical amendments.
2. `test(domain): pin the ingest-vs-absorb deleted duel split (C2)`
   — §3.2 tests 1–5 and §3.3 tests 6–8 (TDD: these were written first
   and watched red against commit 0's behaviour where feasible; they
   land green on this commit).
3. `docs(adr): note the files-lane ingest deleted duel in ADR 0004 (C2)`
   — the §2.3 amendment.

Estimated diff: S–M (~30 lines production, ~200 lines tests, ~15 lines
ADR) — matches design §4's cost row.

## 5. Stage prompts (paste-ready; the long-command discipline is binding)

**Shared execution model — binding verbatim for every stage below**:
a subagent is killed after ~600s without observable activity, so long
silent commands kill working agents. (1) The coverage trio never runs
inside a subagent: the gate is the pre-commit hooks (automatic) plus
`scripts/run-quality-gates.sh cargo nextest run --workspace` (flock-safe,
~4–6 min; background + poll with useful work between polls if needed);
the dispatcher owns the full AGENTS §10 suite and CI's Code Coverage
check is the coverage oracle. (2) Any command expected over ~5 minutes
runs backgrounded, with useful work between polls, and all landed work
is committed BEFORE any wait. (3) Flock deferral: when the gate lock is
contended and no other useful work remains, never block — commit all
landed work, report "gate deferred: lock held by <holder>", and end the
stage. (4) Every cargo invocation routes through
`scripts/memory-gate.sh` (the gate auto-exports the scheme-D
`CARGO_TARGET_DIR` in an agent worktree). (5) Stage 3's scope ends at
PR-open: it does NOT watch CI; the dispatcher owns `gh pr checks
--watch`, teardown, and at-merge issue closures. (6) Out-of-scope
findings become `backlog:` GitHub issues immediately, without asking
(AGENTS §7 standing authorization — "no push" governs git refs only,
never issues).

**Prompt 2.1 (planning)** — already executed; this document is its
deliverable. Dispatch starts at 2.2.

**Prompt 2.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 2 of the board-delete undo dispatch ("the files-lane ingest deleted duel", C2), branch feat/files-ingest-deleted-duel.

1. Read AGENTS.md, then in this order: the design plan
   .artifacts/plans/2026-12-14-board-delete-undo-no-loss-design-plan.md
   §2 C2, §4 (cost row), §5 risk 1, §6 OD-B, §7 entry 2; the stage-1
   plan .artifacts/plans/2026-12-14-board-delete-undo-chunk2-ingest-deleted-duel-plan.md
   (this chunk's normative implementation spec — follow its §2/§3/§4
   exactly); docs/coding_guidelines.org §2.1; docs/testing_strategy.org §9.
2. Create the worktree (scripts/worktree-doctor.sh from
   /home/viktoria/src/taskboard first — nonzero exit: STOP and report),
   then:
   git worktree add -b feat/files-ingest-deleted-duel ../taskboard-WT-feat-files-ingest-deleted-duel origin/main
   (explicit fetched start point; never on main; AGENTS §8). Branch
   target dir may be warm from chunk 1 — check with a first
   incremental build before assuming cold.
3. TDD: write the §3.2/§3.3 tests first against the current OR
   behaviour and watch the duel tests fail for the right reason (the
   resurrection/tie probes), then implement §2 exactly. The §3.1
   amendments are mechanical `DeletedDuel::Absorb` insertions — zero
   assertion changes; if any of those tests fails after the insertion,
   STOP and treat it as a bug candidate, not a test to weaken.
4. Hard rules: SPDX header already present in the touched files
   (taskboard-domain is MIT OR Apache-2.0); #![forbid(unsafe_code)]
   holds; no new dependency; DeletedDuel stays pub(crate); no serde
   shape change; no UI; do not touch merge_board_pair or
   board_cycle.rs (chunk 3's).
5. Commit per the plan's §4 (three commits, standalone, hooks green —
   the pre-commit hooks route clippy through scripts/memory-gate.sh
   automatically; never --no-verify).
6. Fast gate: scripts/run-quality-gates.sh cargo nextest run --workspace
   (backgrounded if contended; flock deferral per the shared model
   above). Report per-gate results.
7. No push, no PR (stage 3 ships). Backlog issues: open/comment on
   `backlog:` GitHub issues autonomously for any out-of-scope finding
   (AGENTS §7 standing authorization); list the numbers in your report.

Report: per-gate results, the files-lane OR-pin survey outcome (§3.3),
test names added, any deviation from the stage-1 plan and why.
```

**Prompt 2.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 2 of the board-delete undo dispatch (branch feat/files-ingest-deleted-duel). The code-quality mandate applies: evaluate (a) code quality — naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) SRP — the crate-role boundaries of AGENTS §2 are the SRP line (this chunk must stay inside taskboard-domain + the one ADR note); (c) a single level of abstraction per function body. Findings are fixed on the branch.

1. Read AGENTS.md, the design plan §2 C2 / §5 risk 1 / §6 OD-B / §7
   entry 2, the stage-1 plan, then review the full branch diff
   (git diff origin/main...HEAD) in ../taskboard-WT-feat-files-ingest-deleted-duel
   (recreate with git worktree add ../taskboard-WT-feat-files-ingest-deleted-duel feat/files-ingest-deleted-duel if missing).
2. Functional focus — this chunk's specific traps:
   - The Absorb/Ingest split (design §5 risk 1, the precision risk):
     verify by reading the call sites that pipeline.rs's three ingest
     calls pass Ingest and that plan_reconcile's three pair steps AND
     merge.rs's series_survivor_merge pass Absorb — a single swapped
     argument resurrects absorbed duplicates or bricks witness
     convergence with no test noticing unless the both-ways pin (§3.2
     test 4) exists and is honest.
   - clocks.deleted must stay the field-wise max in both modes (the
     proptests pin it — confirm they still pass unchanged with Absorb
     and are not weakened).
   - merge_board_pair and keep_board_intent untouched; no serde/
     persistence shape change (a PersistenceAction or entity field
     diff vs origin/main beyond the enum + signatures is a finding).
   - The tie direction: equal clock keeps local deleted — confirm the
     test asserts structural facts, not message text.
   - The §3.1 amendments must show zero assertion deltas (review the
     diff hunks of those tests for assertion-only changes).
3. Begin by rebasing onto main: git fetch origin --prune, rebase onto
   origin/main (chunk 1 landed as fb0a41c8f — drop nothing; there are
   no stacked descendants), push --force-with-lease only if the rebase
   rewrote history.
4. Re-run the fast gate yourself per the shared execution model above
   (scripts/run-quality-gates.sh cargo nextest run --workspace); any
   failure is a finding. Respect flock deferral.
5. Fix every issue directly on the branch (amend/reword — no
   duplicate-subject fixups).
6. Ship: push the branch, open the PR to main with gh, report the URL.
   Do NOT watch CI — the dispatcher owns gh pr checks --watch, the
   mergeStateStatus CLEAN verification, teardown, and at-merge issue
   closures. main is protected: never merge.
7. Backlog issues autonomously (AGENTS §7); list the numbers.
8. Do not remove the worktree yourself beyond your own session's
   hygiene rules if the dispatcher owns teardown — report the PR URL
   and stop.

Report: verdict, findings (functional + mandate), what you fixed, PR
URL.
```

## 6. Completion bookkeeping

- ADR 0004 amendment lands in this chunk (commit 3). CHANGELOG and the
  architecture line land with chunk 4 (the cross-lane
  characterization chunk, design §7 entry 4) — not here.
- **Deliberately not dispatched here**: C3 (the subtree publish,
  `feat/files-undo-subtree-publish`, chunk 3 — transport crate),
  chunk 4's interleaving table tests, and the Deck post-push boundary
  (OD-E, #1618's recreate-and-push owns it).
- At merge: design §7 entry 2's scope is done; the dispatch plan's
  chunk table gains its landed marker.

## 7. Open questions for the operator

None. The design plan's §6 OD-B ruling is explicit and accepted; every
decision this chunk needed (parameter shape, caller split, tie
direction, ADR note) is derived from it or from read code. One
recorded non-question: the design's "takes the winner's author slot"
is a no-op for stacks/labels today because their pair merges default
the author slots (reconcile.rs:307/:369) — this plan keeps that as-is
rather than widening the author slots, because nothing reads them on
this leg and widening is out of the chunk's boundary.
