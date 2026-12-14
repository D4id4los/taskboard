# [Plan] Board-delete undo, chunk 3 — the restore's wire batch publishes the whole subtree (C3)

- **Date**: 2026-12-14
- **Kind**: stage-1 implementation plan — TDD-first chunk plan for
  stage 2. No code in this commit.
- **Origin (normative)**:
  `.artifacts/plans/2026-12-14-board-delete-undo-no-loss-design-plan.md`
  — §2 change **C3** (the flush group's subtree materialization), §4
  cost row "C3 subtree publish", §5 risk 3 ("one chunk grows to
  O(subtree)"), §6 OD-D (the accepted ruling), §7 chunk-list entry 3
  (branch, scope, the Deck-side pin). Evidence base:
  `.artifacts/reports/2026-12-14-board-delete-undo-interleaving-report.md`
  (§1.3 the empty-board window, §3.1 S5/S6 convergence bounds).
- **Status**: READY — chunk 1 (C1 + C4) merged to `origin/main` as PR
  #1935; chunk 2 (C2, domain) is PR #1943 in CI. **C3 does not depend
  on C2's code** (see §1: this chunk touches only
  `crates/taskboard-sync-files-nextcloud`, C2 only
  `crates/taskboard-domain`; the two meet only in chunk 4's
  cross-lane tests), so this chunk plans and dispatches off the
  fetched `origin/main`. **Stage 3 rebases onto `origin/main` before
  opening the PR — after #1943 lands if it has by then** (the rebase
  is a no-op otherwise; there are no stacked descendants either way,
  but the PR body should note the C2 pairing).
- **Boundary (explicit non-goals)**: transport crate only
  (`crates/taskboard-sync-files-nextcloud`, one function's group walk:
  `drain_board`). No domain change (C2 owns `reconcile.rs`; the
  planning side is untouched — `plan_pushes` already routes a
  files-bound flush to a `PushTarget::Board` group, push.rs:501-510),
  no `plan_board_groups` change (push.rs:665), no
  `snapshot_duty` change (:1381), no wire-format/serde change
  (`board_payload.rs`, `board_chunk.rs` untouched), no GC/cadence
  change (`board_gc.rs` untouched), no UI, no new commands or error
  variants. No UX journey plan (design §6 OD-F; nothing user-visible
  changes — the wire gains records of an existing format).

## 0. Wire classification (the dispatcher's hold question, answered)

**NOT a wire-format change; it is a record-COUNT change inside an
existing-format batch. Chunk size alone is not a MERGE HOLD, but the
evidence below goes verbatim into the PR body.**

- **What goes on the wire**: a `BoardChunk` whose `entities:
  Vec<EntityEntry>` carries one `EntityEntry::Modeled(MaterializedEntity)`
  per row (`crates/taskboard-sync-files/src/board_payload.rs:149-152`,
  `board_chunk.rs:49`). C3 changes **which rows** the undo's flush
  group contributes — board + every live child instead of the board
  row alone. The per-record encoding (`MaterializedEntity::from_board/
  from_stack/from_label/from_task`, board_payload.rs:163/:249/:288/:323;
  the `FieldValue` envelope `{value, clock, by}`,
  board_payload.rs:102) is byte-identical for old and new records.
  `format_version: BOARD_CHUNK_FORMAT` stays `1`
  (`board_gc.rs:37`) — no version bump, no new keys, no renamed
  fields.
- **Effect on a peer running the OLD build**: it receives **more
  records of a format it already knows**. The pull side
  (`fold_peer_subtree`, board_cycle.rs:809) decodes each
  `EntityEntry` independently and the ingest already handles
  arbitrary entry sets (snapshots carry exactly this full-board shape
  every boot / 16 chunks — `snapshot_duty`, board_cycle.rs:1381-1395,
  `SNAPSHOT_EVERY_N_CHUNKS = 16`, board_gc.rs:33). An old peer folds a
  wide undo chunk exactly like it folds a snapshot today. **Confirmed
  compatible.** The only behaviour difference at an old peer: a
  resurrecting board arrives with its content in the same cycle
  instead of staying empty until the next snapshot — the improvement
  the design exists for (report §1.3).
- **Chunk-size cap in the transport: there is none.** The drain
  materializes `entries` and publishes them as ONE create-once PUT per
  cycle (`drain_board` → `serde_json::to_vec(&chunk)` →
  `transport.put_create`, board_cycle.rs:1211-1229). The only
  representability refusals are `entries == 0` (never publishes,
  board_cycle.rs:1187 + the empty-chunk law,
  board_gc.rs:160-163) and u64 seq exhaustion
  (`next_chunk_range`, board_gc.rs:54-70 — a typed refusal beyond
  every realistic fleet lifetime). No entries-count cap, no body-size
  cap in the transport client. **What happens at the limit: nothing
  fails by size** — the PUT either succeeds (412 crash-window
  reconcile already handles the torn case, board_cycle.rs:1232-1260)
  or errors and the whole drain retries next cycle (ops stay queued;
  the existing `a_failing_put_reports_nothing` posture,
  board_cycle.rs:2137).
- **Per-record size math** (for the PR body): a modeled record is
  `kind` + `id` + a `fields` map with one `{value, clock(~25-31 B
  RFC3339), by}` object per pinned slot — board 4 slots
  (board_payload.rs:63), stack 3 (:68), label 3 (:72), task 13 (:72-86
  `TASK_FIELD_SLOTS`). Realistic per-record bodies: board ≈0.5–1 KB,
  stack/label ≈0.4–0.8 KB, task ≈1–3 KB (task titles/descriptions
  dominate). A kiosk-scale board (design §5 risk 3: "hundreds of
  rows" — say 20 stacks + 10 labels + 400 tasks) yields an undo
  chunk of ≈0.5–1.5 MB. The snapshot path already publishes this
  exact entity set as one `snapshot-<seq>.json` PUT every 16 chunks
  and at boot, so the transport and the Nextcloud WebDAV endpoint
  already carry bodies of this magnitude routinely; the undo chunk is
  one additional body of a size the lane amortizes today.
- **Frequency**: once per board-delete undo (OD-D: "one O(subtree)
  chunk per undo"), not per cycle — the flush op is reported Applied
  and drains from the outbox (see test 5), so there is no re-publish
  loop.

## 1. Current behaviour, recorded (file:line, all read in this worktree)

- The undo's board restore re-queues **exactly one**
  `LocalOp::FlushBoardAppData(board_id)` after the retraction blanket
  (`crates/taskboard-domain/src/undo.rs:1479-1487`) — C1's re-stamp
  already landed the fresh stamps on the rows; this op is the wire
  trigger. The pushed (unbound) case enqueues no flush and derives the
  subtree sets only for the retain-filter (undo.rs:1496-1513) — the
  derivation shape C3 reuses on the emitter side.
- Planning is already correct and untouched: a files-bound flush
  routes into the **board bucket** (`routes_to_files` →
  `board_ops.push`, push.rs:501-510), `plan_board_groups`
  (push.rs:665) emits a `PushTarget::Board(board)` group for it, and
  the D-BF10 pins already guarantee no `Document` group is ever
  produced for a files-owned board
  (`a_files_owned_boards_document_ops_route_into_the_entity_buckets`,
  push.rs:1337) while a Deck-owned board keeps the one coalesced
  sidecar flush group (`a_deck_owned_boards_document_ops_keep_the_flush_group`,
  push.rs:1377). Those two tests ARE the Deck-side pin the design's
  §7 entry 3 demands; chunk 3 does not weaken them, it verifies them
  still green (they live in the domain crate this chunk does not
  touch).
- **The gap C3 closes** is entirely in the emitter's dirty-set walk
  (`crates/taskboard-sync-files-nextcloud/src/board_cycle.rs`,
  `drain_board`, :1030): the group loop matches
  `PushTarget::Board(_) => dirty_board = true` (:1089) with no
  subtree contribution, and the materialization stage emits exactly
  one board entry for `dirty_board` (:1147-1149) plus the
  individually-dirtied stacks/labels/tasks (:1150-1164). So today a
  flush op's chunk carries the board row alone — a resurrecting peer
  folds a live EMPTY board until the next boot/16-chunk snapshot
  (report §1.3). The `PushTarget::Document` arm's honesty posture
  (a sidecar target on a files board stays queued, :1126-1135) is
  untouched by this chunk.
- Materialization order discipline already exists and is reused:
  board first, then stacks, labels, tasks (the `kind_rank`
  dependency order, push.rs:537-542, mirrored by the emitter's
  entry order :1147-1164). The subtree contribution must ride the
  same dirty sets, not a side channel, so ordering, row lookup
  (`persisted.*.get` — a wiped row materializes nothing, the orphan
  law at :1166-1205), and BTreeSet dedup against concurrently-dirtied
  ids all come for free.
- How the emitter knows a group is a flush: the group loop sees
  `PushGroup { primary: OpId, subsumed, target }`; `owned_ops`
  (:1043-1050) carries the `PendingOp`s. A flush group is one whose
  primary (or any subsumed op — `habit_flush_triggers_coalesce_...`
  shows flush ops coalesce, push.rs:1290) matches
  `LocalOp::FlushBoardAppData(id) == board`. `UpdateBoard` groups hit
  the same `PushTarget::Board` arm today and MUST stay
  board-row-only (test 3).

## 2. The change (one match arm in `drain_board`)

In `board_cycle.rs`, inside the group loop, replace the bare
`PushTarget::Board(_) => dirty_board = true` arm (:1089) with an arm
that (a) sets `dirty_board = true` as today, and (b) when the group's
ops include a `FlushBoardAppData` for this board (resolve `group.primary`
and `group.subsumed` against the `owned_ops` pending ops — build a
small `OpId -> &PendingOp` map before the loop, or scan `owned_ops`
per board group; stage 2 picks the cheaper spelling), derives the
undo's subtree exactly as the pushed-batch filter already does
(undo.rs:1496-1513):

- every stack with `stack.board == board`,
- every task whose `stacks.contains(&task.stack)` chain resolves into
  the board (tombstones keep the chain intact — the same comment the
  domain derivation carries),
- every label with `label.board == board`,

inserting each id into the existing `dirty_stacks` / `dirty_tasks` /
`dirty_labels` BTreeSets. The materialization stage (:1147-1164) then
emits the board + subtree entries in the established order with zero
further code. **Liveness filter**: the derivation walks `persisted`
rows and the rows this op exists to publish are the undo-restored,
live ones — but a child tombstoned BEFORE the board episode (deleted
pre-image row still in the tables) must NOT be materialized as a
live record by the flush: filter `!row.deleted` on the subtree walk
(the board row itself is carried by `dirty_board`'s existing
`persisted.boards.get` path, restored live by C1's stamp). This is
the "every live stack / label / task" of design §2 C3, and test 2
pins it.

Deliberately NOT done:

- No per-entry chunk splitting, no cap, no streaming: the design's
  ruling (OD-D, §5 risk 3) is that one O(subtree) chunk is bounded,
  one-time, and the shape the snapshot path already publishes. Adding
  a cap would be a new mechanism with a new failure mode (a split
  undo batch is no longer atomic at the fold) — rejected here; if the
  operator ever wants one, it is a separate ruled change (§7 Q2).
- No `snapshot_duty` or `chunks_since_snapshot` interaction: the
  flush chunk counts as one chunk like any other (it already does
  today at :1232/:1256).

## 3. Test plan (TDD; names are contractual)

All in `board_cycle.rs`'s existing `mod tests` (the harness —
`FakeFilesTransport`, `state_with`, `ctx_for`, `last_put_body`,
:1801-2047 — is network-free and already exercised by
`a_files_lane_drains_dirty_entities_into_a_create_once_chunk`,
:2048). Assertions are structural: decode the recorded PUT body as
`BoardChunk` and assert on `entities` kinds/ids/clock slots — never
on message text, never on counts of log lines.

1. `an_undo_flush_chunk_carries_the_board_and_every_live_child` —
   files-bound board with board + 2 stacks + 2 labels + 3 tasks, all
   outbox-clean except one `FlushBoardAppData(board)` op (the shape
   `plan_undo` mints, undo.rs:1486); one drain cycle; decode the
   chunk: entries include the board id and ALL seven child ids, each
   `EntityEntry::Modeled` with `deleted`-slot value `false` and the
   fresh clock (C1's stamp carried through). Board entry first (the
   kind-rank order pin).
2. `tombstoned_children_of_the_flush_are_not_materialized` — same
   fixture but one task tombstoned in the persisted tables before the
   flush (the pre-episode delete): the chunk carries the other six
   rows and NOT the tombstoned task's id.
3. `a_board_op_group_that_is_not_a_flush_materializes_the_board_row_only` —
   files-bound board, one `UpdateBoard` op (rename), NO flush, plus
   live children in the tables: the chunk carries the board entry
   alone (the dirty-set walk is flush-triggered, not board-triggered —
   pins that the arm's change is op-conditional, not target-only).
4. `the_deck_flush_document_target_stays_out_of_the_files_chunk` —
   Deck-bound board with a `FlushBoardAppData` op in the outbox: the
   files emitter for that subtree carries no entry for it (the
   sidecar flush is the Deck lane's, push.rs:501-510; the domain
   routing pins at push.rs:1337/:1377 stay the primary pin — this
   transport-level test pins the emitter end of the same law).
5. `a_second_drain_after_the_flush_publishes_nothing` — after the
   flush cycle's `publish_drain_report` (op Applied), run a second
   cycle with nothing else dirty: no PUT occurs and no drain report
   fires (no re-publish loop; the O(subtree) cost is paid once, OD-D).
6. `a_full_subtree_flush_chunk_stays_one_representable_chunk_at_scale`
   — the size/bounds test at the cap: a fixture board with a
   synthetic large subtree (build ~500 task rows in the fixture —
   the existing fixture helpers make this a loop, not 500 literals),
   one flush op, one drain: exactly ONE put_create is recorded, its
   decoded `BoardChunk` has `last_seq - first_seq + 1 ==
   entities.len()` (the gap-free `next_chunk_range` law,
   board_gc.rs:146-156, holds at O(subtree) size), and every
   materialized row round-trips. This is a floor/shape test, not a
   ceiling: it asserts the chunk stays representable and atomic, not
   that bodies stay under any byte limit (AGENTS §5: no quality
   ceilings; the transport has no cap — §0).

Amendment survey (stage 2 duty, before writing code): grep the crate's
tests for any existing pin that a flush op's chunk carries the board
row ALONE. This worktree's survey found none — no
`FlushBoardAppData` reference exists in
`crates/taskboard-sync-files-nextcloud/src/board_cycle.rs` outside
the emitter's own routing comments, and the drain tests (:2048-3050)
exercise task updates and ref-deletes. If stage 2 finds one, it is
amended with a recorded cause in a test comment (a law change per
design §2 C3, not a weakening) and named `..._currently_pins_...`
if it must tolerate the old shape temporarily — but the expectation
is none.

Test rules in force (AGENTS §5 / testing_strategy §9): handwritten
fakes only (`FakeFilesTransport`); no sleeps — these cycles are
driven by channels and the existing harness (poll a predicate with a
deadline if a report must arrive); no text assertions; one behaviour
per test at the lowest layer (the routing pins live in domain
push.rs and are NOT duplicated here); a newly failing test is a bug
candidate in production code first; never weaken a correct test.

## 4. Commits (branch `feat/files-undo-subtree-publish`, off fetched `origin/main`)

Every commit standalone (rebase-merge hygiene; hooks green; the
pre-commit hooks route clippy through `scripts/memory-gate.sh`
automatically; never `--no-verify`):

1. `test(sync-files-nextcloud): pin the undo flush chunk's subtree contract (C3)`
   — the §3 tests 1–6 written first against today's board-row-only
   behaviour, watched red for the right reason (tests 1, 6 red on
   missing entries; test 2 red on the tombstone; tests 3–5 plausibly
   green already — they are pins, and their green-ness IS the
   unchanged claim; report which were red in the commit body).
2. `feat(sync-files-nextcloud): the undo flush group publishes the whole subtree (C3)`
   — the §2 match-arm change; all six tests green.

Estimated diff: S (~25 lines production, ~250 lines tests) — matches
design §4's cost row ("one match arm's materialization + tests").

Mutation testing (bounded changed-lines pass, staged on commit 2):
`taskboard-sync-files-nextcloud` has **no lane row** in
`.github/workflows/mutation-testing.yml` (the SPECS matrix,
:205-217, covers domain/state/ui/app/sync-files/storage-sqlite; the
comment at :174-176 parks the two Nextcloud transport crates "until
they have network-free tests" — though `board_cycle.rs`'s tests ARE
network-free over `FakeFilesTransport`; that discrepancy is reported
to the dispatcher as out-of-scope, §6). Regardless, stage 2 runs ONE
bounded pass over the changed lines:

```sh
scripts/mutants-gate.sh --in-place --test-tool nextest \
  --test-workspace=false --file crates/taskboard-sync-files-nextcloud/src/board_cycle.rs \
  --re 'dirty_board|dirty_stacks|dirty_labels|dirty_tasks|FlushBoardAppData|subtree'
```

(unanchored `--re` paired with `--file` per testing_strategy §13 /
#1739; no `--jobs`; hard wall-clock budget 30 minutes — if the shard
is not done, record the timeout and move on; survivors are triaged
in the stage-2 report, not auto-fixed). Expected: ~10–20 mutants.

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
`CARGO_TARGET_DIR` in an agent worktree) — there is NEVER a bare
`cargo` and NEVER the bare wrapper without the full-suite command.
(5) Stage 3's scope ends at PR-open: it does NOT watch CI; the
dispatcher owns `gh pr checks --watch`, teardown, and at-merge issue
closures. (6) Out-of-scope findings are reported to the dispatcher
and become `backlog:` GitHub issues per AGENTS §7's standing
authorization ("no push" governs git refs only, never issues).
(7) Kill all background pollers/waiters before finishing a stage.

**Prompt 3.1 (planning)** — already executed; this document is its
deliverable. Dispatch starts at 3.2.

**Prompt 3.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 3 of the board-delete undo dispatch ("the restore's wire batch publishes the whole subtree", C3), branch feat/files-undo-subtree-publish. Work ONLY in the worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-feat-files-undo-subtree-publish (already cut from fetched origin/main; do not re-create it).

1. Read AGENTS.md, then in this order: the design plan
   .artifacts/plans/2026-12-14-board-delete-undo-no-loss-design-plan.md
   §2 C3, §4 (cost row), §5 risk 3, §6 OD-D, §7 entry 3; the stage-1
   plan .artifacts/plans/2026-12-14-board-delete-undo-chunk3-subtree-publish-plan.md
   (this chunk's normative implementation spec — follow its §0/§2/§3/§4
   exactly, including the wire classification for the PR body);
   docs/coding_guidelines.org §2.1; docs/testing_strategy.org §9 and §13.
2. TDD: run the §4 amendment survey first (grep for a board-row-alone
   flush pin; expected none — report the outcome either way), then
   write the §3 tests 1–6 against the current behaviour and watch
   them fail for the right reason (commit 1 per the plan's §4), then
   implement §2 exactly (commit 2). Tests 3–5 may be green already —
   they are pins; report which were red.
3. Hard rules: SPDX headers already present in the touched file
   (taskboard-sync-files-nextcloud is MIT OR Apache-2.0);
   #![forbid(unsafe_code)] holds; no new dependency; NO domain-crate
   or board_payload/board_gc edit (the §0 classification depends on
   the wire format staying byte-identical — a serde diff vs
   origin/main is a STOP-and-report); no snapshot_duty/GC change.
4. Commit per the plan's §4 (two commits, standalone, hooks green —
   the pre-commit hooks route clippy through scripts/memory-gate.sh
   automatically; NEVER --no-verify; green commits only, any red-run
   evidence goes in the commit body before it goes green).
5. Mutation pass: the §4 bounded changed-lines mutants shard through
   scripts/mutants-gate.sh (the ONLY sanctioned spelling), 30-minute
   hard budget, unanchored --re paired with --file, no --jobs;
   backgrounded, with all work committed BEFORE starting the wait.
   Triage survivors in the report; do not auto-fix.
6. Fast gate: scripts/run-quality-gates.sh cargo nextest run --workspace
   (backgrounded if contended; flock deferral per the shared model).
   Every other cargo invocation routes through scripts/memory-gate.sh.
   NEVER the bare wrapper, NEVER the local coverage trio (CI's Code
   Coverage job is the oracle). Report per-gate results.
7. No push, no PR (stage 3 ships). Out-of-scope findings: report to
   the dispatcher AND open `backlog:` GitHub issues autonomously
   (AGENTS §7 standing authorization); list the numbers.
8. Kill all pollers/background waiters before finishing.

Report: per-gate results, the amendment-survey outcome, the mutation
shard's survivors and triage, test names added, which tests were
watched red, any deviation from the stage-1 plan and why.
```

**Prompt 3.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 3 of the board-delete undo dispatch (branch feat/files-undo-subtree-publish). The code-quality mandate applies: evaluate (a) code quality — naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) SRP — the crate-role boundaries of AGENTS §2 are the SRP line (this chunk must stay inside taskboard-sync-files-nextcloud, one function's group walk); (c) a single level of abstraction per function body. Findings are fixed on the branch.

1. Read AGENTS.md, the design plan §2 C3 / §4 / §5 risk 3 / §6 OD-D /
   §7 entry 3, the stage-1 plan (including §0 — the wire
   classification that must go into the PR body), then review the
   full branch diff (git diff origin/main...HEAD) in
   /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-feat-files-undo-subtree-publish.
2. Functional focus — this chunk's specific traps:
   - The flush detection: verify the arm keys on the group's OPS
     (LocalOp::FlushBoardAppData) and not merely on
     PushTarget::Board — an UpdateBoard group must still
     materialize the board row alone (stage-1 test 3 is the pin;
     confirm it is honest, i.e. its fixture would catch an
     unconditional subtree walk).
   - The tombstone filter on the subtree walk: a pre-episode-deleted
     child must not ride the flush chunk (test 2), AND the
     board-row path must stay the existing persisted.boards.get one
     (a wiped board row materializes nothing — the orphan law).
   - No wire-format drift: the diff must not touch
     taskboard-sync-files (board_payload.rs, board_chunk.rs,
     board_gc.rs) or taskboard-domain. Confirm with the diff itself,
     not the stage-2 report.
   - No cap/split mechanism snuck in (§2's rejected alternative):
     one PUT per drain, atomic, next_chunk_range untouched.
   - Tests: structural assertions only (decoded BoardChunk entities),
     no text assertions, no ceilings; the second-drain pin (test 5)
     asserts no PUT and no report, not a sleep-then-check.
3. Rebase BEFORE opening the PR: git fetch origin --prune; rebase
   onto origin/main. If PR #1943 (chunk 2, feat/files-ingest-deleted-duel)
   has landed, this rebase picks it up — drop nothing (no stacked
   duplicates: this branch never contained C2's commits); resolve
   only real conflicts. Push with --force-with-lease ONLY if the
   rebase rewrote history (plain push otherwise; --force-with-lease
   is mandatory over plain --force).
4. Re-run the fast gate yourself per the shared execution model
   (scripts/run-quality-gates.sh cargo nextest run --workspace); any
   failure is a finding. Every other cargo via
   scripts/memory-gate.sh; never the bare wrapper; never the local
   coverage trio. Respect flock deferral.
5. Fix every issue directly on the branch (amend/reword — no
   duplicate-subject fixups; green commits only; never --no-verify).
6. Ship: push the branch, open the PR to main with gh. The PR body
   MUST carry the stage-1 plan's §0 verbatim (wire classification:
   record-count change inside BOARD_CHUNK_FORMAT=1, no format
   change, old-peer compatibility confirmed, no transport cap, the
   per-record size math and the ≈0.5–1.5 MB kiosk-scale estimate,
   once-per-undo frequency) plus the chunk-size evidence the
   dispatcher asked for. Do NOT watch CI — the dispatcher owns
   gh pr checks --watch, the mergeStateStatus CLEAN verification,
   the worktree teardown, and at-merge issue closures. main is
   protected: never merge.
7. Out-of-scope findings: report to the dispatcher AND open
   `backlog:` GitHub issues autonomously (AGENTS §7); list numbers.
8. Kill all pollers/background waiters before finishing. Report the
   PR URL and stop.

Report: verdict, findings (functional + mandate), what you fixed,
PR URL.
```

## 6. Completion bookkeeping

- CHANGELOG and the architecture line land with chunk 4 (the
  cross-lane characterization chunk, design §7 entry 4) — not here.
  No ADR note in this chunk: ADR 0020's "restore publishes the
  subtree" note is chunk 4's docs sweep (design §4 Docs row); if the
  dispatcher prefers it here, it is a one-commit addition.
- **Deliberately not dispatched here**: C2 (PR #1943), chunk 4's
  interleaving-table tests, the Deck post-push boundary (OD-E,
  #1618).
- **Out-of-scope finding, reported to the dispatcher (not
  issue-filed from stage 1 per the dispatch message)**:
  `taskboard-sync-files-nextcloud` has network-free tests
  (`FakeFilesTransport`, board_cycle.rs:1801-3050) but is still
  parked out of the mutation matrix per the #1589 comment
  (.github/workflows/mutation-testing.yml:174-176) whose premise
  ("until they have network-free tests") no longer matches the
  crate's reality. Candidate `backlog:` issue for the dispatcher or
  a later stage to file.
- At merge: design §7 entry 3's scope is done; the dispatch plan's
  chunk table gains its landed marker. Stage 3's rebase note (§
  Status) covers the #1943 ordering.

## 7. Open questions for the operator

1. **Mutation-lane admission for the transport crates** (§6
   finding). Recommendation: file a `backlog:` issue proposing a
   `sync-files-nextcloud` matrix row gated `measure` (the #1589
   pattern: first sweep measures, a triage wave flips the gate) —
   the crate demonstrably has the network-free tests the parking
   note demanded. Not blocking this chunk; the bounded pass in §4
   covers the changed lines either way.
2. **A chunk-size cap policy for the files lane, ever?** The
   transport has none and OD-D rules the O(subtree) undo chunk
   acceptable; a board beyond ~10k tasks would produce a
   multi-MB PUT and a kiosk on a slow uplink would feel it.
   Recommendation: no action now — record the threshold question
   for the day kiosk boards grow an order of magnitude; any cap is
   a new ruled mechanism (split batches are not fold-atomic), not a
   patch to this chunk.
3. None other. The design plan's §6 OD-D ruling is explicit and
   accepted; every decision this chunk needed (arm shape, liveness
   filter, no-cap posture, Deck-side pin via the existing domain
   tests) is derived from it or from read code.
