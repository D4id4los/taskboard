# [Plan] Board-delete undo, chunk 4 — the C1–C3 interleaving-table characterization (tests + docs)

- **Date**: 2026-12-14
- **Kind**: stage-1 implementation plan — the LAST chunk of the
  board-delete-undo dispatch. **A characterization chunk: it may land NO
  production change.** Tests + docs only.
- **Origin (normative)**:
  `.artifacts/plans/2026-12-14-board-delete-undo-no-loss-design-plan.md`
  §7 entry 4 (`test/sync-undo-interleaving-table`); evidence base:
  `.artifacts/reports/2026-12-14-board-delete-undo-interleaving-report.md`
  (§3 = the interleaving table S1–S6 + the disagreement row, §1.x = the
  probes, §5 = the design plan's risk list). Design §3's behaviour
  table is the oracle this chunk proves row by row at engine grain.
- **Status**: READY — all three code chunks are MERGED: C1+C4 (PR
  #1935), C2 (PR #1943), C3 (PR #1950; commit `1e45ed395` is this
  branch's base). Chunk 4 dispatches off the fetched `origin/main`.
- **Boundary (explicit non-goals)**: no production edit in ANY crate
  (a `git diff origin/main...HEAD -- crates/*/src --stat` that shows a
  non-test production line is a STOP-and-report for stage 2 and a
  residual-gap finding for the dispatcher, never a test "fix"); no
  schema/migration; no wire/serde change; no UI; no golden or snapshot
  change (none should exist — no production change); no UX journey plan
  (design §6 OD-F: no verb, badge, view or setting changes — the census
  needs no row). **Mutation testing: none** — no production line
  changes, so there are no mutants to kill. **Merge hold: none** — no
  migration, no wire change, no production code (the C3 wire
  classification in the chunk-3 plan §0 covered the only wire-adjacent
  change and it has already merged).

## 0. What "engine level" means here, and where the tests live

The dispatch contract: command → journal/undo → files-lane publish →
fold → ingest, over the real code at every stage. The only crate whose
dependency set reaches the whole chain is
`crates/taskboard-sync-files-nextcloud` (it already dev-depends on
`taskboard-domain` and `taskboard-sync-files`, both with
`test-support`). The chain, with every link read and public:

1. **Command → journal/undo** (domain, real): `plan_journaled_command`
   (`crates/taskboard-domain/src/undo.rs:159`, pub) +
   `apply_actions` (`crates/taskboard-domain/src/persistence.rs:598`,
   pub) — the exact pair the domain undo `Harness::exec_with_author`
   runs (`undo/tests.rs:94-123`), re-derived here on pub APIs. The
   undo's C1 stamp is minted inside `plan_undo`; the outbox and journal
   come back on the `PersistedState`.
2. **Publish** (transport, real): `run_board_lanes` over the
   `FakeFilesTransport` — the C3 landed tests already drive the whole
   drain through this entry (`board_cycle.rs:156`, tests at
   :3313-3530).
3. **Fold** (substrate, real): decode the recorded PUT body as
   `BoardChunk` (`board_chunk.rs:38`, pub) and run `fold_board`
   (`crates/taskboard-sync-files/src/board_fold.rs:88`, pub) over its
   entries — the same call the pull path makes
   (`board_cycle.rs:1489`).
4. **Decode** (substrate, real): `MaterializedEntity::to_board /
   to_stack / to_label / to_task` (`board_payload.rs:495/:437/:467/:375`,
   pub).
5. **Ingest** (domain, real): `apply_files_board_snapshot`
   (`crates/taskboard-domain/src/pipeline.rs:2693`, pub) into the
   peer's `AppState` — the SAME function the state engine actor calls
   on the real ingest path (`crates/taskboard-state/src/actor.rs:1292`
   calls `apply_files_board_snapshot_with_index`; the `_with_index`
   wrapper builds the index from `current`, pipeline.rs:2680-2692 —
   same semantics; the engine-thread routing itself is pinned by the
   taskboard-state suite and is NOT re-tested here, per AGENTS §5's
   lowest-layer rule).

**Home**: appended to `board_cycle.rs`'s existing `mod tests` (same
file as the C3 tests, so the private-entry and helper access stays).
Do NOT split a new test module file — the helpers below are `mod
tests`-local.

**Fixture vocabulary** (all already landed with chunk 3, all reused
verbatim — do not re-derive): `undo_world()` (`board_cycle.rs:4097`) —
a restored board + 2 stacks + 2 labels + 3 tasks, every row carrying
C1's fresh restore stamp (`restore_stamp()`, :4074), plus a foreign
board that must stay untouched; `queued_flush` (:4163); `ctx`/`ctx_for`
with the frozen clock (:1994); `run_board_lanes` (:156);
`last_ops_put` (:4220); `modeled_entities` (:4179); `deleted_write`
(:4194); `state_with` (:1978); `files_bound_board` (:1897).

**The two-device shape** every new test follows:

```text
A = undo_world() with an episode's tombstone chunk optionally
    pre-published (see per-test ordering), outbox = [queued_flush]
B = a peer PersistedState: either empty (fresh device S5), or seeded
    with the episode's tombstoned rows (witness S6), or seeded live
    with an in-window peer write (S1–S3)
1. optional pre-step: publish the delete-episode chunk into the fold
   (drive one drain with the tombstoned world the delete produced) —
   this is what makes an ordering "pre-GC"
2. run_board_lanes(A) → the undo chunk lands in the fake transport
3. fold: decode last_ops_put → BoardChunk → fold_board → decode rows
4. ingest: build a FilesBoardSnapshot from the folded rows (the exact
   construction the domain pipeline tests use — mirror the `snap`
   fixture of `run_files`, pipeline.rs:9230-9250) and call
   apply_files_board_snapshot on B's AppState
5. assert B's terminal rows (typed equality: deleted flag, clocks,
   values, author slots) and — where the row demands it — drive A's
   own ingest of the same fold and assert A's terminal rows
```

Determinism: the harness is channel-driven plus pure fold/ingest — no
sleeps, no wall-clock reads; every stamp comes from the injected
frozen clock or explicit `ts(..)` values; assertions are terminal
state only (never transient intermediates). The chunk-2/3 tests'
conventions apply unchanged: typed/structural assertions, no text
assertions, no quality ceilings, one behaviour per test at this layer
(the duel predicates, the guard, the chunk content, and the routing
facts are pinned at their own layers by chunks 1–3 — listed in §2 —
and are NOT re-asserted here; what is new at this layer is the
**ordering and composition** fact: which entry wins when the episode's
tombstone chunk and the undo chunk coexist in one fold, and which
ingest direction each device takes on it).

## 1. The rows — coverage table (report §3.1 + design §3)

| Report §3 row | Already pinned at the lowest layer by | New engine-level test here |
|---|---|---|
| S1 peer edits an existing task (R1/R2/R3 regimes) | the fold order law (P5 proptest, board_fold.rs:520-547); the board clock duel (reconcile.rs:340, pre-existing pins); C1 stamps (chunk-1 T1a/T1b amendments) | **E1** |
| S2 peer creates a new stack/task/label | probe 4's law is the fold's fresh-entity behaviour (no dedicated pin needed — nothing duels a fresh id); chunk-3 test 1 pins the subtree carries live children | **E2** |
| S3 peer edits the board row | fold per-field duel (P5); `merge_board_pair` per-field duel (pre-existing) | **E3** |
| S4a peer child-delete BEFORE the undo | the relaxed guard (chunk-1 N1 `undo_of_delete_board_proceeds_after_an_in_window_child_delete`, undo/tests.rs:4598) | **E4** (the fold/ingest half: the undo's fresh stamp reverses the peer's delete at the peer) |
| S4b peer child-delete AFTER the undo | chunk-2 reconcile test 3 (newer wire delete tombstones) + probe 2's law | covered by **E4**'s ordering twin (assert in the same test's second phase) |
| S5 fresh device | chunk-3 tests 1–2 (chunk content, liveness filter) | **E5** |
| S6 witness, pre-GC ordering | chunk-2 pipeline tests (`a_witness_ingest_resurrects_a_strictly_newer_wire_undelete` + tie + wire-also-deleted, pipeline.rs tests §3.3) | **E6a** (through the real publish → fold → ingest chain, tombstone chunk still in the fold) |
| S6 witness, post-GC ordering | same chunk-2 pins | **E6b** (fold carries only the undo chunk) |
| A-undo vs M-re-delete (disagreement, design §3 last row) | chunk-1 `undo_after_a_redo_proceeds_on_the_redos_own_stamps` (:4808) + pre-existing `redo_of_undone_delete_board_re_arms_the_confirm` (:4858); chunk-2 reconcile test 3 | **E7** |
| undo→redo→peer round trip (design §5 risk 5) | the two chunk-1 redo pins above (domain grain) | **E8** |

Not re-tested here (deliberately): the `DeletedDuel` split and tie
direction (chunk-2 reconcile tests 1–5 + `absorb_keeps_...` in
merge.rs), the flush group's op-conditional subtree walk (chunk-3 tests
1–6), the guard boundary (chunk-1 §5 boundary tests), the Deck-lane
pins (chunk-3 test 4 + the domain routing pins push.rs:1337/:1377).
This chunk adds no duplicate of any of them (AGENTS §5).

## 2. The tests (contractual names; all in `board_cycle.rs` `mod tests`)

Shared per-test rule: a failing new test is FIRST a residual-gap
candidate in the landed C1–C3 code — if the landed code genuinely does
not satisfy the row, stage 2 STOPS, keeps nothing "fixed", and reports
the mechanism (`file:line`) to the dispatcher (the dispatcher decides
whether it becomes a C5 chunk). A test is never weakened, skipped, or
`currently_pins_`-renamed in this chunk: the design is ACCEPTED and
merged — there is no "tolerate old behaviour" state left.

- **E1 `a_peer_task_edit_survives_the_undo_across_every_fold_ordering`**
  (S1, worst case = R2/R3: the episode's tombstone chunk is ALREADY in
  the fold when the undo chunk arrives). Seed B live with M's edited
  task title@t1.5 tombstoned-board world; publish the episode chunk;
  then publish A's undo chunk into the same fold; ingest the combined
  entries into B. Assert: B's board row live with C1's fresh stamp,
  B's task title = M's edit (the fold duel's winner), all other rows
  live. Also ingest the same fold into A and assert A's task shows
  M's title (S3's engine twin rides here for tasks). R1 (tombstone
  never in the fold) is E6b's shape — not a separate test.
- **E2 `a_peer_created_row_folds_live_under_the_restored_board`** (S2):
  B (fresh or witness) ingests a fold carrying the undo chunk AND a
  M-created task with a fresh id@t1.5. Assert: the new task live on B
  under the live board, A adopts it on its own ingest (drive A's
  ingest of the same fold).
- **E3 `a_peer_board_rename_beats_the_restored_pre_image_at_the_next_ingest`**
  (S3): fold = M's board title@t1.5 + A's restored title@t0-carried
  board row re-stamped@t2. Ingest into A (the blink case: A's local
  row holds the pre-image title after the undo). Assert TERMINAL
  state: after A's ingest the board title is M's — the transient
  blink before ingest is noted in a comment, never asserted.
- **E4 `an_in_window_peer_task_delete_is_reversed_by_the_undo_at_the_fold_and_ingest`**
  (S4a+b): fold = M's task tombstone true@t1.5 (published before the
  undo — S4a) + the undo chunk. Assert: the peer that had already
  folded M's delete ingests the undo chunk and the task comes back
  live@t2 (the later intent wins — S4a's reversal); the second phase
  reverses the order (undo chunk first, M's delete chunk second) and
  asserts M's delete wins (S4b — also the E7 disagreement law at task
  grain). Both phases in one test: they are one law (the strictly
  later intent wins) observed in two orders.
- **E5 `a_fresh_device_adopts_the_restored_board_fully_live_from_the_post_undo_fold`**
  (S5): B = empty device; ingest the undo chunk's fold alone. Assert:
  board + all seven children live on B (discovery adoption takes the
  fold as-is; C3's same-cycle subtree is what makes this one cycle).
- **E6a `a_witness_converges_live_in_one_cycle_with_the_tombstone_still_in_the_fold`**
  (S6 pre-GC): B = the witness (board + children tombstoned@t1); fold
  = episode tombstone chunk + undo chunk. Assert: B's board live@t2
  (`merge_board_pair` duel) AND children live@t2 (the `Ingest` duel) —
  the report §3.1 S6 row's first ordering, now converging instead of
  self-reverting. A's own ingest of the same fold: still live (no
  self-revert).
- **E6b `a_witness_converges_live_from_the_post_undo_fold_alone`** (S6
  post-GC): same B, fold = undo chunk only. Same assertions. Split
  from E6a because the composition fact differs (the fold carries one
  entry set vs two competing sets) — one behaviour per ordering.
- **E7 `a_later_peer_re_delete_beats_the_undo_everywhere`** (the
  disagreement row): fold = undo chunk + M's fresh re-delete of the
  board@t3 (t3 > t2). Assert: board tombstoned on B and on A after
  ingest (silent LWW, no receipt — assert the typed terminal state,
  not the absence of a message); A's restored content rows stand
  tombstoned-or-live per the re-delete's local cascade ABSENT on the
  peer — the peer's ingest carries no cascade, so on the peer the
  children stand live-under-tombstoned-board until a snapshot; the
  test drives one snapshot-shaped ingest (the full-board snapshot
  shape is exactly the undo chunk's shape — reuse it with the
  re-deleted world) and asserts the converged tombstoned terminal
  state on both devices.
- **E8 `the_undo_redo_round_trip_converges_the_peer_through_the_ordinary_laws`**
  (design §5 risk 5): A deletes (t1) → undo (t2) → publish (undo chunk
  in the fold) → redo via `StateCommand::Redo { consent:
  RedoConsent::Confirmed }` (the fresh-cascade path the chunk-1 redo
  test pins at :4886-4917; the confirm ceremony re-arms and the
  re-delete stamps fresh t3 clocks) → publish the redo's delete chunk
  → peer ingest. Assert terminal: board tombstoned on the peer with
  the t3 stamp; the redo's children re-tombstone on the peer at the
  snapshot-shaped ingest (the forward delete's wire is board-row-only
  on its own cycle — see §4's recorded observation); A's state
  matches the forward-deleted world. The pair-of-laws posture (delete
  fresh-stamps too) is thereby anchored end to end.

Nine tests. All `[tokio::test]` where they await the lane runner, plain
`#[test]` where the fixture is pure.

## 3. Docs (this chunk carries the whole dispatch's docs deliverable)

1. **CHANGELOG.md** — under `## [Unreleased]`, add a `### Fixed`
   section (the file currently opens Unreleased with a keybindings
   section; add Fixed alongside, keep-a-changelog style):

   > ### Fixed
   >
   > **Undoing a board delete no longer silently reverts at the next
   > sync (#1617, #1645).** The restored board and its content now
   > carry a fresh liveness stamp that wins against the tombstone the
   > delete left behind, so the board no longer vanishes again after
   > the undo; edits and new content made on other devices while the
   > delete was outstanding are kept and visible on every device; and
   > devices that had already witnessed the delete are restored on
   > their next sync, receiving the board together with its content in
   > the same sync cycle.

2. **docs/architecture.org** — ONE addition, in the crate list's item
   8 (`taskboard-sync-files-nextcloud`) paragraph, after the path
   ownership posture sentence: a sentence stating that the board-delete
   undo's flush group publishes the whole restored subtree in one
   create-once chunk (C3) and the files-lane ingest resolves the
   entity `deleted` flag by the `(clock, author)` duel (C2, ADR 0004's
   amendments 2026-12-14) — one line, citing ADR 0004. Do not grow it
   into a section.

3. **ADR 0020** (`docs/adr/0020-files-sync-substrate-path-ownership-current-state-v1.org`)
   — add the dated amendment note **deferred from chunk 3** (chunk-3
   plan §6: "ADR 0020's 'restore publishes the subtree' note is chunk
   4's docs sweep"): `* Amendment 2026-12-14 — the restore publishes
   the subtree (C3)` — a short paragraph: the undo flush group's chunk
   materializes the board row AND every live child of the board
   (liveness-filtered; pre-episode tombstones stay home), the wire
   record format is unchanged (record-COUNT change inside
   `BOARD_CHUNK_FORMAT` 1), a resurrecting peer folds board + content
   in one cycle instead of waiting for the snapshot cadence (design
   §2 C3, ruling OD-D; chunk-3 plan §0 holds the classification
   evidence). Same amendment-heading style ADR 0004 uses.

4. **ADR 0004 — verified complete, no edit.** Both amendments are on
   `main`: C1+C4 (read at `docs/adr/0004-sync-conflict-policy.org:327`,
   "the undo is the restore verb" — covers the fresh stamp, the guard
   lower-bound, and the silent-LWW posture) and C2 (read at :356, the
   files-lane ingest duel — covers `DeletedDuel`, the Absorb callers,
   the tie direction, and the clock-max retention). Chunk 4 adds
   nothing here.

5. **docs/ux-surface-census.org — no change.** No surface changes; the
   census's board-delete row (the F-7 armed-confirm grammar,
   ux-surface-census.org:214) describes the confirm strip, untouched
   by C1–C3 or this chunk.

## 4. Residual gaps — checked, none found; one recorded observation

Stage 1 verified the landed code against every §3.1 row's mechanism:

- C3's subtree walk is op-conditional with the per-row liveness filter
  (`board_cycle.rs:1101-1153` — flush detection keys on the group's
  ops, `!row.deleted` on each child).
- The ingest duel callers are split as planned (pipeline ingest =
  `Ingest`; duplicate-collapse + series-twin = `Absorb`), pinned by
  chunk-2's tests.
- The guard relaxations are in (`undo/tests.rs` N1–N6 green), the C1
  board re-stamp carries BOTH clock and author slots (chunk-1 §1.3).
- The S6 witness convergence, S4a reversal, and S5 one-cycle adoption
  mechanisms all compose: the fold's total order puts `false@t2`
  authored above every `true@t1` entry regardless of chunk arrival
  order, and both ingest directions (`merge_board_pair` pick, entity
  `Ingest` duel) then take the wire's live fact.

**Recorded observation (NOT a gap, NOT an operator question)**: the
redo — and every ordinary board delete — publishes only the board row
on its own delete cycle (the dirty walk is per-op dirty-set driven,
`board_cycle.rs:1229-1248`); the children's re-tombstones reach peers
at the snapshot cadence, so the redo row's peer convergence is bounded
by one extra snapshot-shaped cycle, exactly the forward-delete posture
that predates this design (design §5 risk 5 rules the delete path
needs no change; the fresh stamps — the load-bearing half of the
symmetry — ARE verified by E8). E8 pins the honest terminal state
including that cycle, so the test documents the cadence instead of
papering over it.

**Operator questions: none.** Every decision this chunk needed is
derived from the accepted design (§3's table, §5 risk 5) or from read
code (cited above).

## 5. Commits (branch `test/sync-undo-interleaving-table`, off fetched `origin/main`)

Every commit standalone (rebase-merge hygiene; hooks green; the
pre-commit hooks route clippy through `scripts/memory-gate.sh`
automatically; never `--no-verify`):

1. `test(sync-files-nextcloud): characterize the board-delete undo interleavings end to end (C1-C3)`
   — the nine §2 tests. No production diff (assert it: `git diff
   origin/main...HEAD --stat -- 'crates/*/src/*.rs'` shows only
   `board_cycle.rs`, and its non-test lines are untouched).
2. `docs: board-delete undo keeps peer edits and syncs the restored subtree (chunk 4)`
   — CHANGELOG, architecture.org line, ADR 0020 amendment note.

Green-commit posture (2026-12-13 ruling): if a characterization test
exposes a residual gap, nothing is committed past the failing test —
STOP and report instead. There is no red-run evidence path in this
chunk because there is no production change to justify one.

**Mutation testing: none** (no production lines change — state this in
the stage-2 report verbatim). **Merge hold: none** (no migration, no
wire change, no production code). The PR gets labels so it closes
#1617 and #1645 on merge (`Closes #1617`, `Closes #1645` in the body).

## 6. Stage prompts (paste-ready; the long-command discipline is binding)

**Shared execution model — binding verbatim for every stage below**:
a subagent is killed after ~600s without observable activity, so long
silent commands kill working agents. (1) The coverage trio never runs
inside a subagent: the gate is the pre-commit hooks (automatic) plus
`scripts/run-quality-gates.sh cargo nextest run --workspace`
(flock-safe, ~4–6 min; background + poll with useful work between
polls if needed); the dispatcher owns the full AGENTS §10 suite and
CI's Code Coverage check is the coverage oracle. (2) Any command
expected over ~5 minutes runs backgrounded, with useful work between
polls, and all landed work is committed BEFORE any wait. (3) Flock
deferral: when the gate lock is contended and no other useful work
remains, never block — commit all landed work, report "gate deferred:
lock held by <holder>", and end the stage. (4) Every cargo invocation
routes through `scripts/memory-gate.sh` (the gate auto-exports the
scheme-D `CARGO_TARGET_DIR` in an agent worktree) — there is NEVER a
bare `cargo` and NEVER the bare wrapper without the full-suite
command. (5) Stage 3's scope ends at PR-open: it does NOT watch CI;
the dispatcher owns `gh pr checks --watch`, teardown, and at-merge
issue closures. (6) Out-of-scope findings are reported to the
dispatcher and become `backlog:` GitHub issues per AGENTS §7's
standing authorization ("no push" governs git refs only, never
issues). (7) Kill all background pollers/waiters before finishing a
stage.

**Prompt 4.1 (planning)** — already executed; this document is its
deliverable. Dispatch starts at 4.2.

**Prompt 4.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 4 of the board-delete undo dispatch ("the C1–C3 interleaving-table characterization"), branch test/sync-undo-interleaving-table. Work ONLY in the worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-sync-undo-interleaving-table (already cut from fetched origin/main; do not re-create it).

1. Read AGENTS.md, then in this order: the design plan
   .artifacts/plans/2026-12-14-board-delete-undo-no-loss-design-plan.md §3 (the behaviour table — your oracle), §5 risk 5, §7 entry 4; the evidence report .artifacts/reports/2026-12-14-board-delete-undo-interleaving-report.md §3 (the row definitions); the stage-1 plan
   .artifacts/plans/2026-12-14-board-delete-undo-chunk4-interleaving-table-plan.md
   (this chunk's normative implementation spec — follow its §0/§1/§2/§3/§5 exactly); docs/testing_strategy.org §6 (clock discipline) and §9 (naming).
2. This is a CHARACTERIZATION chunk: NO production change may land. If any §2 test fails against the landed code, that is a residual-gap candidate: STOP, do not fix, do not weaken, do not commit past it — report the mechanism (file:line) to the dispatcher; the dispatcher decides whether it becomes a C5 chunk.
3. Write the nine §2 tests (contractual names) appended to board_cycle.rs's existing mod tests, reusing the landed chunk-3 helpers (undo_world, queued_flush, run_board_lanes, last_ops_put, modeled_entities, deleted_write, ctx/ctx_for, state_with, files_bound_board) and the §0 chain (plan_journaled_command + apply_actions → run_board_lanes → BoardChunk decode → fold_board → to_board/to_stack/to_label/to_task → FilesBoardSnapshot (mirror pipeline.rs run_files' snap fixture) → apply_files_board_snapshot). Deterministic by construction: no sleeps, injected/frozen clocks, terminal-state assertions only; typed/structural assertions; no text assertions; no quality ceilings.
4. Hard rules: SPDX header already present; #![forbid(unsafe_code)] holds; no new dependency; NO production edit anywhere (a non-test production diff vs origin/main is a STOP-and-report); no golden/snapshot change.
5. Commit per the plan's §5 (two commits, standalone, hooks green — the pre-commit hooks route clippy through scripts/memory-gate.sh automatically; NEVER --no-verify; green commits only). Mutation testing: NONE (no production lines change) — say so verbatim in your report.
6. Fast gate: scripts/run-quality-gates.sh cargo nextest run --workspace (backgrounded if contended; flock deferral per the shared model above). Every other cargo invocation routes through scripts/memory-gate.sh. NEVER the bare wrapper, NEVER the local coverage trio (CI's Code Coverage job is the oracle). Report per-gate results.
7. No push, no PR (stage 3 ships). Out-of-scope findings: report to the dispatcher AND open `backlog:` GitHub issues autonomously (AGENTS §7 standing authorization); list the numbers.
8. Kill all pollers/background waiters before finishing.

Report: per-gate results, test names added, the no-production-diff assertion output, any deviation from the stage-1 plan and why (a residual gap is a STOP, not a deviation).
```

**Prompt 4.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 4 of the board-delete undo dispatch (branch test/sync-undo-interleaving-table). The code-quality mandate applies: evaluate (a) test quality per AGENTS §5 — one behaviour per test at this layer, no duplicated lower-layer pins (cross-check §1's coverage table of the chunk-1/2/3 landed tests), typed/structural assertions only, no text assertions, no ceilings, deterministic by construction (no sleeps, frozen/injected clocks, terminal state only); (b) SRP — the crate-role boundaries of AGENTS §2 are the SRP line (this chunk must stay inside board_cycle.rs's test module + docs); (c) comment discipline (comments state constraints, not narration). Findings are fixed on the branch.

1. Read AGENTS.md, the design plan §3/§5 risk 5/§7 entry 4, the evidence report §3, the stage-1 plan (its §1 coverage table and §2 test list are the review contract), then review the full branch diff (git diff origin/main...HEAD) in /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-test-sync-undo-interleaving-table.
2. Functional focus — this chunk's specific traps:
   - ZERO production diff: the diff must show only board_cycle.rs test-module lines, CHANGELOG.md, docs/architecture.org, docs/adr/0020-*.org. Any production line is the finding of the review.
   - The tests must exercise the REAL chain (fold_board, the real codecs, apply_files_board_snapshot) — an inline reimplementation of a fold, duel, or decode inside a fixture is the inline-reimplementation anti-pattern (AGENTS §5) and a finding.
   - Honest orderings: E1/E6a must actually put the episode's tombstone chunk AND the undo chunk into one fold (pre-GC) — a test that quietly drops the tombstone chunk pins R1 twice and proves nothing about the ordering; check the fixture, not the name.
   - E7/E8 must assert the converged terminal state INCLUDING the snapshot-shaped second cycle on the peer (the recorded §4 observation), not stop at the first ingest and call it convergence.
   - Docs: the CHANGELOG entry is user-relevant and accurate (no loss claim scoped honestly — files lane + Deck pre-push; the Deck post-push boundary is OD-E/#1618 and must not be promised); the architecture.org addition is ONE sentence; ADR 0020's amendment matches chunk-3 plan §0's classification; ADR 0004 untouched (verified complete at :327/:356).
3. Begin by rebasing onto main: git fetch origin --prune, rebase onto origin/main (chunks 1–3 all landed; drop nothing — this branch never contained their commits), push --force-with-lease ONLY if the rebase rewrote history.
4. Re-run the fast gate yourself per the shared execution model above (scripts/run-quality-gates.sh cargo nextest run --workspace); any failure is a finding. Every other cargo via scripts/memory-gate.sh; never the bare wrapper; never the local coverage trio. Respect flock deferral.
5. Fix every issue directly on the branch (amend/reword — no duplicate-subject fixups; green commits only; never --no-verify).
6. Ship: push the branch, open the PR to main with gh. The PR body states: characterization chunk, no production change (with the diff-scope assertion), mutation testing none, merge hold none, and carries `Closes #1617` and `Closes #1645` so the merge closes both. Do NOT watch CI — the dispatcher owns gh pr checks --watch, the mergeStateStatus CLEAN verification, the worktree teardown, and at-merge issue closures. main is protected: never merge.
7. Out-of-scope findings: report to the dispatcher AND open `backlog:` GitHub issues autonomously (AGENTS §7); list numbers.
8. Kill all pollers/background waiters before finishing. Report the PR URL and stop.

Report: verdict, findings (functional + mandate), what you fixed, PR URL.
```

## 7. Completion bookkeeping

- At merge: the dispatch's chunk table gains its landed marker; the
  design's §7 list is complete; #1617 and #1645 close with the PR
  (stage 3's body carries the Closes lines).
- The Deck post-push boundary stays deliberately out (#1618's
  recreate-and-push owns it; OD-E). The mutation-lane admission
  question for the transport crates remains chunk-3 §6's finding
  (dispatcher-owned).
