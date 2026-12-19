# Board-delete cascades cover habits — issue #2000, Decision 46 (compressed chunk plan)

Date: 2026-12-19. Owner: stage-2 implementer (compressed per
`docs/agent_dispatch.org` §7 — plan committed first, then the tasks;
a reviewer follows). Issue: #2000. Ruling: Decision 46 = option a
(operator, 2026-12-19, FINAL; Decision 45 put the issue into this
wave): *a habit is removed WITH its board and comes back if the board
is restored by undo* — habits follow the board's existing delete
cascade, the same way the board's stacks, tasks and labels do. No
orphan-habits surface, no re-home. Worktree:
`/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-board-delete-cascades-habits`,
branch `fix/board-delete-cascades-habits` (at `origin/main` `bc474a9d5`).

## The read: what the code does today (verified on this worktree)

- **Command-time cascade** — the `StateCommand::DeleteBoard` arm
  (`crates/taskboard-domain/src/command.rs:2338-2446`) tombstones the
  board row, then live stacks, their live tasks (with the D-c
  reminder-rule cascade per task), and the board's live labels — each
  with the grammar `deleted = true; clocks.deleted = now` (the board
  row additionally `authors.deleted = author`; habits have no authors
  slot — see below). It cancels every queued op addressing the board
  or its doomed children and enqueues exactly one
  `LocalOp::DeleteBoard`. **No habits leg.**
- **`DeleteHabit` grammar** — `command.rs:4206-4228`: tombstones the
  row with `deleted = true; clocks.deleted = now` and nothing else
  (no `by` write — habits have no `authors.deleted` slot; the `by`
  duel slot is untouched), **never touches the log or the event map**
  ("history outlives the tracker"), persists via
  `PersistenceAction::UpsertHabit` and roams the wire through the
  board flush (`D-H9`: `board_flush(habit.board, ...)`). There are no
  habit-specific `LocalOp` variants — pending habit work rides
  `FlushBoardAppData(board)`, which the DeleteBoard outbox sweep
  already cancels for the doomed board.
- **Undo** — `DeleteBoard` journals the arm-agnostic pre-image capture
  (`undo.rs:728` → `journaled_pre_images`), and `undo.rs::pre_images`
  (lines 1165-1171) already maps `PersistenceAction::UpsertHabit` →
  `PreImage::Habit`; `watermark_of` (1233-1236) already maps it →
  `EntityStamps::Habit`. So once the cascade emits `UpsertHabit`
  actions, **the capture is free**. The `InverseClass::DeletedBoard`
  composite walk (`undo.rs:2495-2598`) checks board + stacks + tasks +
  labels tombstoned at-or-above the recorded stamps (all-or-nothing)
  and synthesizes `RestoreStack`/`RestoreTask`/`RestoreLabel` inverses;
  the board row rides `plan_undo` action-level. **No habits leg** in
  the walk.
- **Fold-time cascade** — `pipeline.rs::cascade_board`
  (`pipeline.rs:2587-2644`, the R6 law) takes `&mut stacks/tasks/
  labels` + `now` + the outbox, tombstones every entity of the dead
  board at `now` (the receiver's clock — the existing grammar; the
  habit leg mirrors it) and drains queued ops via `attributed_board`.
  **Exactly one call site**: `apply_sync_report_with_index`
  (`pipeline.rs:567-579`, the Deck arm), gated on the *merged* board
  row's `deleted` flag. **The files arm
  (`apply_files_board_snapshot_with_index`, `pipeline.rs:1854-2095)
  calls no cascade at all** — on that lane child deaths arrive as
  per-row tombstone payloads folded through the `merge_*_pair` duels
  and the habits section's `Tombstone` arm
  (`merge.rs::fold_habits`, 1645-1655).
- **The habit fold** — `merge.rs::fold_habits` (1535-1671): a `Moved`
  row re-homes a live local habit onto the document's board
  unconditionally (the W-4 law, 1527-1533; pinned by
  `fold_moved_to_locally_dead_board_adopts_unconditionally`); a `Live`
  row adopts wholesale and can resurrect a locally-deleted habit.
  Untouched by this chunk — **no liveness validation enters the fold**
  (a different, rejected design).
- **Where habit state and habit persistence actions flow on the fold
  path** — `pipeline.rs::SectionFolds` (1432-1669): habit folds lazily
  clone `current.habits` into `folded_habits` and queue
  `PersistenceAction::UpsertHabit` rows into `habit_actions`
  (`extend_batch`, 1652-1658); `assemble_state` picks
  `folded.habits.unwrap_or_else(|| current.habits.clone())`
  (1718-1721) and re-derives the restore roster from the resulting
  habit map (1723).
- **Presentation** — `today_habit_rows`
  (`presentation.rs:9116-9137`) aggregates over
  `order.rs::live_boards` (the `!deleted && !archived` filter, 134-140);
  `resolve_board` (`crates/taskboard-app/src/commands/mod.rs:1129+`)
  refuses deleted boards. A stranded habit renders nowhere and is
  CLI-unreachable today; after the fix it is a tombstone — **still
  nowhere**. No UI row change.
- **Consent facts** — the OD-3 redo consent strip's scope facts
  (`delete_redo_scope_facts`, `undo.rs:81-134`) and the typed refusal
  `CommandError::RedoConfirmationRequired` (`command.rs:270-284`)
  count stacks/tasks/labels/pending/bound only. No UI surface consumes
  the typed fields exhaustively (the CLI names the tag; the strip
  captions are fixed copy in `presentation.rs:600-619`).

## The exact semantics implemented (Decision 46)

A board's **live habits** (`habit.board == board && habit.is_live()`)
die with the board and come back with its undo. Per habit the
**`DeleteHabit` grammar verbatim**: `deleted = true`,
`clocks.deleted = now`; **no `by` write, no log/event changes**
(history outlives the tracker), persisted as
`PersistenceAction::UpsertHabit`. Sync: the tombstone rides the board
flush exactly like every `DeleteHabit` (D-H9; no new wire grammar, no
new `LocalOp`, no schema change — the expected "existing habit-delete
grammar suffices" holds, so **no operator question is stopped on**).

1. **Command time** (`command.rs`, `DeleteBoard` arm): after the
   labels loop, collect the board's live habits and tombstone each per
   the grammar, pushing `UpsertHabit` per row. Nothing else changes:
   the outbox sweep already cancels the board's `FlushBoardAppData`
   ops, and the single `LocalOp::DeleteBoard` wire intent stays the
   one intent. The journal captures the habit pre-images for free
   (arm-agnostic `UpsertHabit` walk).
2. **Undo** (`undo.rs`, `InverseClass::DeletedBoard`): a fourth
   pre-image loop, after the labels loop, mirroring the labels leg
   exactly — every `PreImage::Habit { id, before: Some }` must still
   stand tombstoned at-or-above the recorded `EntityStamps::Habit`
   `deleted` stamp (all-or-nothing: any divergence refuses the whole
   line with zero actions), and synthesizes `StateCommand::RestoreHabit
   { id }` (the `RestoreLabel { id }` precedent: restore-current-row +
   fresh liveness stamp; the restore's own `board_flush` enqueue is
   dropped by the pushed-path board-op retain / subsumed by the
   unpushed path's single OD-2 re-queue, like every child restore).
3. **Fold time** — the habits sweep runs **after the apply's habit
   folds**, at both ingestion arms, gated on the *merged* board row's
   `deleted` flag:
   - a new `SectionFolds::cascade_dead_board_habits(board, now)`
     method: lazily initializes `folded_habits` from `current.habits`
     (the fold machinery's own pattern), tombstones every live habit
     under the dead board per the grammar, queues `UpsertHabit` into
     `habit_actions`.
   - Deck arm: called right after the §5b sidecar fold block, gated on
     `board_deleted` (computed at §2 from the merged row).
   - Files arm: called right after the §4 section-fold block, gated on
     the merged board row's `deleted` flag (computed after §2's
     `merge_board_pair` / discovery adoption).
   - **Deliberate deviation from the dispatch prompt's proposed
     mechanism** (recorded here for the reviewer): the habits leg does
     not go inside `cascade_board`'s body. `cascade_board` runs at §2,
     *before* the section folds exist, and habit state + habit
     persistence actions flow through `SectionFolds` — a §2 mutation of
     a raw habits map would be clobbered by the fold's lazy
     `current.habits` baseline or lost by `assemble_state`'s
     `unwrap_or` fallback. And the files arm never calls
     `cascade_board` at all (no such cascade exists on that lane —
     child deaths ride per-row tombstones), so a complete fix needs the
     files arm reached regardless. The uniform post-fold sweep at both
     arms gives the strongest ordering guarantee (below) with one
     mechanism. `cascade_board`'s doc comment gains a pointer to the
     habits leg at the shared call-site applies. Its stacks/tasks/
     labels/op-drain body is untouched.
4. **Ordering fact** (the prompt's question, answered): the sweep runs
   **after the habit fold within the same apply** (option 1). A `Moved`
   habit adopted onto the locally-dead board by the very snapshot that
   resolves the board dead is tombstoned by the same apply — no
   next-report dependency. On the Deck lane the post-fold placement is
   additionally safe against re-adoption because a dead board's
   sidecar ceremony returns `AppDataEvidence::Absent`
   (`sync-nextcloud/src/actor.rs:1188-1196`), so no habit rows fold in
   the dead apply at all; on the files lane the snapshot carries both
   the board row and the sections in one payload, so the post-fold
   placement is what makes the same-apply cleanup real. The W-4 fold
   law stays byte-for-byte intact (no target-liveness validation
   enters `fold_habits`).
5. **Consent honesty** (small typed companion): the OD-3 redo
   re-delete strip's scope facts gain a `habits` count —
   `delete_redo_scope_facts` counts the board's live habits, and
   `CommandError::RedoConfirmationRequired` carries `habits: usize`
   (typed facts, no caption copy change — see operator questions).

**Not changed, deliberately**: the W-4 fold law; `resolve_board`'s
deleted-board refusal (the CLI refusal posture is unchanged — the
habit is gone, not reachable); `today_habit_rows`/`live_boards` (no
visible row before, none after); `RestoreHabit`/`RestoreHabitsBulk`
verbs; the habit event/time-entry maps (history outlives the tracker);
`cascade_board`'s stacks/tasks/labels/op machinery.

## Tasks (self-standing commits in compile order)

Each commit builds on its own, passes fmt + clippy + hooks, and keeps
the suite green. TDD per task: the named test first, red for the right
reason, then the code.

1. **`fix(domain): the DeleteBoard cascade tombstones the board's
   live habits`** — command.rs cascade leg + the consent scope facts
   (`undo.rs::delete_redo_scope_facts`, `command.rs::
   RedoConfirmationRequired { habits }`) — the consent facts ride here
   because they mirror the forward sweep's scope.
   - Test `delete_board_cascades_the_boards_live_habits` (command.rs
     tests): fixture with a live habit and a foreign-board habit on
     the board; assert per-habit `UpsertHabit` tombstones with
     `clocks.deleted == now`, the foreign habit untouched, the log and
     event map untouched, `by` untouched, and the one `DeleteBoard`
     wire intent unchanged.
   - Test `delete_redo_scope_facts_counts_the_boards_live_habits`
     (undo tests): the typed refusal carries the habit count.
2. **`fix(domain): the board-delete undo restores the cascaded
   habits`** — undo.rs `DeletedBoard` habits loop.
   - Test `delete_board_undo_restores_the_cascaded_habits` (undo
     tests, `Harness`): board + habit via `habit_fixture`; delete;
     assert the habit tombstoned; undo; assert the habit live again
     (title/target/order at pre values, liveness stamp fresh) — and
     redo re-tombstones it (the composite round-trip law).
   - Guard test: a habit edited after the delete (its `clocks.deleted`
     diverged below the watermark) refuses the whole undo with zero
     actions (the all-or-nothing floor law, mirroring the label leg's
     test at `undo/tests.rs:10058`).
3. **`fix(domain): the fold-time board cascade covers habits`** —
   pipeline.rs sweep method + both arm call sites.
   - Test `board_tombstone_cascades_habits` (pipeline tests, Deck
     arm): dead-board snapshot + Absent evidence over a state holding
     a live habit under the board → habit tombstoned at the apply's
     `now`, an `UpsertHabit` action in the batch, the habit absent
     from the restore roster's live set.
   - Test `a_files_snapshot_with_a_deleted_board_row_cleans_adopted_habits`
     (pipeline tests, files arm — the ordering fact of §4): snapshot
     with `board_row` deleted (newer stamp) + `sections.habits`
     carrying a `Moved` row re-homing a live local habit onto the dead
     board → the fold adopts (W-4, unchanged) and the same apply leaves
     the habit tombstoned. Red first: today the habit ends the apply
     live under the dead board.
4. **`docs: Decision 46 retires the vanished-board window; changelog`**
   — census update + CHANGELOG (below). No code.

## Docs & inventory

- `docs/ux-surface-census.org` — the "Habit vanished-board window
  ruling" block (§ ~711): Decision 46 (2026-12-19, #2000) supersedes
  the persisting-window posture — a re-homed habit under a
  subsequently deleted board no longer persists as a live row; both
  cascades tombstone it (cite the command arm + the fold sweep), and
  the undo restores it with the board. The resurrection exit path and
  the editor's empty-label trace stay as recorded (the window between
  a move and a later delete on *other* devices still shows the
  invisible-until-fold posture — that transient is the W-4 design, not
  the strand). The `habit.board_edit` cell NOTE (§ ~615) is adjusted:
  the vanished-board window note now records Decision 46's cascade
  (the one-sync-cycle wording stays for the live-board case, the
  deleted-board case closes).
- `CHANGELOG.md` `[Unreleased]` → `### Fixed`: habits are now deleted
  with their board (the board-delete cascade previously left re-homed
  habits stranded as invisible live rows under the dead board); a
  board delete restored by undo brings its habits back.
- No architecture/stacking doc edits found enumerating the cascade
  children beyond the census (checked `docs/architecture.org` —
  generic wording only).

## Goldens

**Zero golden changes expected and none will be re-baselined.** The
stranded habit rendered nowhere before (`today_habit_rows` over
`live_boards`) and is a tombstone after; the consent strip's caption
copy is unchanged. If any golden moves, the cause is stated at the
pixel level or the change is reverted.

## Mutation-accepted ledger (report-only; the file is never edited)

The pins expected to shift (old line = current `origin/main` state):
`command.rs` 1079, 1396, 2500, 2514, 3975 (above/below the
`RedoConfirmationRequired` field insert at ~283 and the cascade insert
at ~2377); `pipeline.rs` 1099, 1113, 1224, 1247, 1318 (after the Deck
sweep call ~1049), 1792, 2467 (after the sweep method ~1613 and the
files-arm call ~2055); `undo.rs` 343 (after the scope-facts insert
~98), 1457, 1581, 1599 (after the `RedoConfirmationRequired`
construction insert ~1715), 4045, 4058 ×2, 4221, 4222 ×2 (after the
`DeletedBoard` habits loop ~2596). Exact old→new numbers are measured
from the landed diff and reported verbatim; every shifted entry keeps
its equivalence rationale (numbers-only shifts).

## Operator questions (numbered, none blocking this chunk)

1. The armed board-delete strip's caption enumerates "stacks, tasks,
   and labels" (`presentation.rs::board_delete_caption`) — with the
   ruled semantics the enumeration is incomplete (habits die too).
   Caption copy is user-visible and goldens must not move in this
   chunk, so the wording fix is deferred to the operator's ruling.
2. The redo consent strip renders the typed counts; it gains the
   `habits` count in the domain but no surface renders it yet. Render
   it in the strip copy when question 1 is ruled (one wording pass
   covers both).

## Out of scope

Nothing else discovered during the read. The files-lane residual
(move chunk arriving after the whole delete episode, when the deleting
device never knew the habit) is closed by the files-arm sweep's
post-fold placement in this chunk — no backlog item needed.
