# [Plan] Habit target-board reassign (#1766) — Implementation Plan

- **Date**: 2026-12-14
- **Kind**: implementation plan — five ordered, independently
  reviewable chunks (one branch/PR each) implementing the accepted
  UX journey plan for reassigning a habit's target board. No code in
  this commit.
- **Origin**: `.artifacts/plans/2026-12-14-habit-target-board-reassign-ux-plan.md`
  (stories US-1…US-4, journeys §4, wiring W-1…W-8, rulings R-1…R-4);
  issue #1766; the operator ruling of 2026-12-13 recorded there
  (command shape, sync design, UI posture, read-only label, merge
  hold).
- **Status**: READY — operator rulings 2026-12-14: Q-1 answered
  **add `--board`** (R-3 confirmed; chunk 5 is dispatchable) and Q-2
  answered **the UX journey plan is ACCEPTED** (recorded on issue
  #1766). Chunks 1–5 are dispatchable in the §1 order. **Merge holds**: chunk 2 (SQLite migration) and
  chunk 3 (wire format) are flagged per the operator's 2026-12-13
  ruling — their PRs are opened and handed to the operator, but the
  operator reviews and merges them personally; the dispatcher does
  not chase those merges past PR-green.

## 0. Design decisions (binding for every chunk)

These settle the "what the plans must settle" items. Each carries the
anchors verified at planning time (branch tip `ad913fa2`; every one
re-verified — none moved; see the deviations list at the end).

- **D1 — Command shape.** `HabitChanges.board: Option<BoardId>` on
  `UpdateHabit` (`crates/taskboard-domain/src/messages.rs:1090-1141`
  — the struct has no `board` today). **Plain single option**, NOT the
  `deserialize_double_option` twin used by `anchor_time`/`reminder`:
  a habit's board is reassigned, never cleared — there is no
  clear-vs-untouched ambiguity to encode (`None` = untouched,
  `Some(new)` = move). `#[serde(default, skip_serializing_if =
  "Option::is_none")]` per the struct's house style.
- **D2 — Planner semantics** (`crates/taskboard-domain/src/command.rs:3373-3461`,
  the `UpdateHabit` arm). When `changes.board = Some(to)`:
  1. Refuse typed *before any plan exists* (the R-6
     no-validate-and-forget law, the `ScheduledDaysOnDailyHabit`
     precedent at `:3379-3386`) when `to` is not a live board:
     new `CommandError::HabitBoardNotLive { habit, board }` (stage 2
     reuses an existing live-board refusal variant only if one already
     exists with exactly this meaning — record which in the plan-deviation
     report; do not overload a differently-meant variant).
  2. On change (`to != stored.board`): `updated.board = to`;
     `updated.clocks.board = now` (new slot, D3);
     `updated.order = append_order_after(live orders of the target
     board's habits, excluding this habit)`
     (`crates/taskboard-domain/src/habit.rs:818-820` — the ONE order
     mint, D-C13); `updated.clocks.order = now` (the order is
     contested content and must win its LWW duel on the wire);
     **flush BOTH boards**: `board_flush(stored.board, ids, now)` and
     `board_flush(to, ids, now)` — deduped to one flush when the
     board did not change (preserving the current single-flush shape
     at `:3461`).
  3. The unchanged-mask no-op law survives untouched: a mask naming
     only unchanged values (including `Some(stored.board)`) plans
     zero actions (`:3456-3461`).
  4. Atomicity: the board leg rides the same `UpdateHabit` batch as
     every other leg — one save, one journal entry, one undo step
     (operator ruling).
- **D3 — Clock slot.** `HabitClocks.board: DateTime<Utc>` with
  `#[serde(default = "epoch_clock")]`
  (`crates/taskboard-domain/src/habit.rs:437-479`; the
  `description`/`anchor_day`/`paused_until`/`scheduled_days`/
  `reminder` slots are the exact precedent, each with the documented
  decode-leniency comment: journals and wire rows written before this
  change carry no `board` stamp; the default is epoch
  (`habit.rs:482`), never-written, so they lose every board duel
  exactly alike).
- **D4 — Wire record.** New `HabitRecord::Moved { to: BoardId,
  clock: DateTime<Utc>, by: Option<AuthorId> }` variant
  (`crates/taskboard-domain/src/appdata.rs:983-1025` — `Live` carries
  no board today, the "no board rides the wire, D-H11" law, which
  this design supersedes deliberately). Emitted in the **source
  board's** `habits` section. Old readers demote the unknown variant
  to `Verbatim` (the existing posture documented at `:995-999`); the
  variant's payload fields are all required on the wire (no
  default-absent legs — the record has no history of partial shapes).
  `clock` is the `clocks.board` stamp that won; `by` is the mover.
- **D5 — Fold law** (`crates/taskboard-domain/src/merge.rs:1382-1478`,
  `fold_habits`; the section's `board` parameter is the fold's board
  context):
  1. **Live-row board adoption**: the wholesale-adoption arm
     (`:1425-1441`) currently clones every field except `board` and
     stamps `board` only when `local` is `None`. Change: the adoption
     duel extends to the board leg — adopt `local.board = board`
     (the section's board) and `local.clocks.board = row.clocks.board`
     iff `(row.clocks.board, row.by) > (local.clocks.board,
     local.by)` (the tuple-duel tie-break shape at `:1436`). The
     epoch default (D3) keeps never-moved rows losing to any real
     stamp, so pre-change rows re-behaving identically is a pinned
     property.
  2. **Moved-row application**: for a `Moved { to, clock, by }` row
     under habit key `id` in board X's section: if `local` is live
     and `(clock, by) > (local.clocks.board, local.by)`, set
     `local.board = to`, `local.clocks.board = clock`, `local.by = by`
     (per F1's `by` leg), and push the upsert — the re-emission that
     re-homes the row into the new board's section on this device.
     A `Moved` row for a habit the device does not hold imports
     nothing (no orphan materialization — tombstone-law symmetry).
  3. **Decode default-absent law**: `HabitClocks.board` default epoch
     (D3) covers old `Live` rows; a `Moved` variant never decodes
     partially (D4).
- **D6 — Emission rule** (both writers). The source section's
  `Moved` rows are derived, never stored:
  - Deck sidecar (`crates/taskboard-sync-nextcloud/src/flush.rs:431-449`):
    the overlay for board X is `habits_for(&habits, X, author)`
    (`crates/taskboard-domain/src/appdata.rs:2908-2942`) unioned over
    the base document (`flush.rs:2-11`, `:271`). Add: for every live
    habit `h` with `h.board != X` and `h.clocks.board > epoch`, if the
    base document's X section carries any row for `h.id` (a stale
    `Live` row or an older `Moved`), emit `Moved { to: h.board,
    clock: h.clocks.board, by: h.by }` under `h.id`. Union law gives
    the row LWW against any older `Moved`.
  - Files-sync (`crates/taskboard-sync-files-nextcloud/src/board_cycle.rs:1686-1744`):
    the same rule against the folded merged document (`:799`).
  - A board whose base carries no row for the habit emits nothing —
    a device that never saw the habit on X learns nothing from X, and
    correctly adopts from the target board's `Live` row via D5.1.
  - **Bound**: the derived set is `O(habits ever on X)`, not
    `O(habits × boards)` — the base-document membership gate is what
    keeps sections from bloating.
- **D7 — Storage.** Migration
  `0033_habit_board_clock.sql` (0032 is the current highest):
  `ALTER TABLE habits ADD COLUMN ck_board TEXT;` — nullable, read
  through the epoch COALESCE exactly like `ck_paused_until`/
  `ck_scheduled_days` (`migrations/0029_habit_schedule_reminder.sql:7-10`
  is the shape; `0028_habit_skip_pause.sql:7-8` the twin), so pre-move
  rows lose every clock race exactly alike. `board_id` itself exists
  since 0017 (`migrations/0017_habit_trackers.sql:14`) and
  `UpsertHabit` already writes it
  (`crates/taskboard-storage-sqlite/src/repo.rs:2989-3023`,
  `board_id = excluded.board_id`) — only the clock column and its
  encode/decode join are new.
- **D8 — Undo.** `PreImage::Habit { id, before: Option<Box<Habit>> }`
  (`crates/taskboard-domain/src/journal.rs:178-181`) already
  snapshots the whole row — board and pre-move order ride for free;
  no new `PreImage` variant. The undo guard gains `UndoField::Board`
  with the `ck_board` watermark check (`check(UndoField::Board,
  |clocks| clocks.board)`) beside the existing per-field checks in
  `InverseClass::UpdateHabit` (`crates/taskboard-domain/src/undo.rs:3066-3125`,
  the `UndoField::Title` shape at `:3099`); the synthesized
  `HabitChanges` gains the `board` leg (`pre.board != current.board`
  → `changes.board = Some(pre.board)`). `journal_board` already tags
  `UpdateHabit` with the **pre-command** board
  (`undo.rs:945-1034`, the `UpdateHabit { habit, .. }` arm at
  `:1023`) — keep it: the tag is best-effort touch metadata (the
  `JournalEntry.board` doc at `journal.rs:71-73`), not undo truth;
  a two-board change tagging the source board is the recorded
  decision (D-U4's per-board note stays deferred to v2).
- **D9 — UI staging** (`crates/taskboard-ui-slint/src/router.rs:759-825`,
  `HabitEditDraft`). New field `board: Option<BoardId>` — `None` =
  untouched (initialized `None` in `from_habit`; the current board is
  display data read fresh from state, never cached in the draft).
  `changes(&stored)` maps `board` into `HabitChanges.board` only when
  `Some`. `can_save` is unaffected (a board pick alone is a valid
  changeset).
- **D10 — UI row** (`ui/views/task-view.slint` habit-body,
  `:586-996`; the #1314 anatomy at
  `ui/compositions/habits.slint:324-343`). One row: `RoleText`
  caption "Board" + shared `Dropdown`. New
  `DropdownConsumer::habit-edit-board`
  (`ui/widgets/dropdown.slint:73-89`). Projection
  `push_habit_edit_board` in `src/adapter/refresh.rs` (the
  `push_habit_create_board` twin at `:1258-1293`, reusing
  `presentation::target_board_options`,
  `src/presentation.rs:9509-9541`):
  - multi-board desktop: dropdown mounted
    (`picker_visible` law), options = live boards, current selection
    = the staged pick or the habit's current board; a pick stages
    into the draft (W-1 seam `on_habit_edit_board_picked`) and
    dispatches nothing.
  - single-board desktop, or a habit on an archived board with the
    dropdown unmountable: the same row renders the current board's
    name read-only (`field-enabled: false`) — the operator's
    "read-only label on kiosk AND single-board" ruling is served by
    ONE anatomy, no platform branch. Kiosk needs nothing extra: the
    editor is unmountable there today
    (`src/adapter/interpret.rs:747`), census D7 — R-2.
  - **Archived current board**: the label shows the archived board's
    name (read from `AppState` including archived rows) even though
    the dropdown lists live boards only; until the user picks a live
    board, save dispatches no board leg (D9's `None` = untouched).
  - **Stale-pick reconciliation at save** (the #1314 law,
    `seams/habit.rs:649-696`): if the staged board is no longer live
    when save fires, drop the staged pick (draft back to `None`) and
    save the remaining edits — the board leg silently withdraws; the
    planner's typed refusal (D2.1) is the backstop, not the UX.
- **D11 — CLI** (R-3, pending Q-1). `habits update` gains
  `--board <board>` (`crates/taskboard-app/src/commands/habits.rs:115-141`,
  the `Update` change mask; selector resolution follows the
  `board: Option<BoardId>` selector pattern at `:86-98`) routing into
  `HabitChanges.board`; a non-live board surfaces the D2.1 typed
  refusal. Census: new `habit.board_edit` row (Board/Today/Review/
  Settings/Capture cells per R-1; TaskDetail cell per US-1; CLI cell
  E) — landed by chunk 4, CLI cell amended by chunk 5.
- **D12 — Sync ordering constraint.** Chunks 1–2 (local move, local
  persistence) land before chunk 3. Cross-device move propagation is
  incomplete until chunk 3 lands; the release notes/PR descriptions
  say so. No fleet-visible behaviour changes at any intermediate
  landing: pre-chunk-3, a moved habit simply does not propagate its
  new board to other devices (the pre-change wire law, D-H11, still
  holds on the wire until D4/D5 land).

## 0b. Convergence argument (pinned, normative for chunk 3)

Two devices, A and B, both offline. Habit H lives on board B1. Device
A moves H to B2 at time `mA` (stamps `clocks.board = mA`,
`clocks.order = mA`, appends `order` per D2.2). Device B edits H's
title at time `mB > mA_title` (stamps `clocks.title = mB`) while H is
still on B1 per B's knowledge. Then both sync.

What each puts on the wire:

- A's B1 section: `Moved { to: B2, clock: mA, by: A }` (D6 — the base
  B1 doc carries H's old `Live` row, so the gate passes).
- A's B2 section: H's `Live` row (`board = B2` implicitly via the
  section), `clocks.board = mA`, `clocks.order = mA`, title stamp
  pre-move.
- B's B1 section: H's `Live` row, `clocks.board = epoch` (B never
  wrote a board stamp), `clocks.title = mB`.

Ordering 1 — each device folds the other's B1 section first:

1. A folds B's B1 `Live` row (D5.1): board duel
   `(epoch, B) vs (mA, A)` → A's `mA` wins, `board` stays B2.
   Title duel `(mB, B) > (A_title, A)` → title adopts `mB`; A's
   `clocks.title = mB`. Upsert re-emitted — in **B2's** section (A's
   local `board = B2` decides the section), so B's title edit
   propagates from B2 going forward.
2. A folds its own B1 `Moved`: duel `(mA, A) vs (mA, A)` — not
   strictly greater → no-op. Correct (A is the mover).
3. B folds A's B1 `Moved` (D5.2): `(mA, A) > (epoch, B)` → B sets
   `board = B2`, `clocks.board = mA`, upsert re-emitted in B2's
   section on B.
4. B folds A's B2 `Live` row (D5.1): board duel `(mA, A) > (mA, B
   just adopted)` — equal, not greater → no-op (already B2). Title
   duel: A's row title stamp < `mB` → B keeps its newer title.
   Order duel `(mA, A) > (epoch, B)` → B adopts A's appended order.

Ordering 2 — each device folds the other's B2/target section first:
A folds B's B1 `Live` row (B2-first is A folding B's only section —
B's B1 is the only place B emitted H; identical duels to 1 above). B
folds A's B2 `Live` row before A's B1 `Moved`: board duel
`(mA, A) > (epoch, B)` → B re-homes to B2; then B's own B1 section
fold of its own stale row is local. The `Moved` arrives later:
`(mA, A) vs (mA, B)` → no-op. Same end state.

Ordering 3 — a fresh device C folds B1 fully, then B2: C adopts H
from B1's stale `Live` row (`local = None` → wholesale adoption with
`board = B1`, title `mB`), then folds B2's `Live` row: board duel
`(mA, A) > (epoch, C)` → re-homes to B2, adopts order; title duel
`mB > A_title` → keeps `mB`. B1's stale `Live` row and A's `Moved`
duel: the stale row loses to the already-adopted `mA` board stamp.
Transient wrong-board intermediate (C briefly shows H on B1) resolves
within one fold pass — the same transient every append-only union
document exhibits for tombstones; not a new class.

**End state on every device, every ordering**: `H.board = B2`,
`H.title = mB's title`, `H.order = A's appended order`, events and
time entries intact (they fold board-agnostically —
`merge.rs:1284-1353` the event adopt law, `:1520-1585` the time-entry
fold; neither reads `habit.board`), both boards' sections flushed on
the re-homing device (the fold's upsert list drives the flush, D5.2).
No ordering loses data or strands the habit: **the design closes**.

The two properties chunk 3 must pin as tests: (a) the duel
direction — an epoch board stamp NEVER overwrites a real one (the
ordering-1 step 1 duel); (b) the re-emission section choice follows
`local.board` AFTER the fold pass, so B's post-move title edit emits
under B2, not B1.

## 1. Chunks & ordering

| Chunk | Origin slice | Branch | Covers | UX coverage | Merge hold | Size |
|---|---|---|---|---|---|---|
| 1 | UX plan §7 command delta; this plan D1–D3, D8 | `feat/domain-habit-board-move` | `taskboard-domain`: `HabitClocks.board`, `HabitChanges.board`, the `UpdateHabit` arm (refusal, dual stamp, append order, both-board flush), undo watermark + inverse synthesis. Explicit non-goals: no migration, no wire change, no UI, no CLI | US-4/S1 (domain half), US-1/S4 (command contract) | no | M |
| 2 | D7 | `feat/storage-habit-ck-board` | `taskboard-storage-sqlite`: migration 0033, encode/decode of `ck_board`, round-trip. Non-goals: no behaviour change beyond the column | n/a — no surface delta | **YES — persisted-data migration** | S |
| 3 | D4–D6, §0b | `feat/sync-habit-move-wire` | `taskboard-domain`: `HabitRecord::Moved`, codec, `fold_habits` board adoption + `Moved` application, fold proptest, convergence tests; both emitters' `Moved` derivation. Non-goals: no UI, no storage | US-1/S5 (the sync fold leg) | **YES — wire format** | L |
| 4 | UX plan US-1…US-4, W-1…W-5, W-7, W-8; D9, D10, D11's census row | `feat/ui-habit-board-edit-row` | `taskboard-ui-slint`: draft field, form row, consumer variant, projection, read-only postures, journeys, goldens, census `habit.board_edit` row. Non-goals: no CLI flag, no domain changes | US-1/S1–S4, US-2/S1–S2, US-3/S1–S2, US-4/S2 | no | M |
| 5 | R-3, D11's CLI half | `feat/cli-habit-update-board` | `taskboard-app`: `--board` flag + routing + CLI test + census CLI cell amendment. Non-goals: nothing else in the habits verb family | US-3/S3 | no (gated on Q-1) | S |

**Dependency graph**: 1 → {2, 3, 4, 5}. Chunk 2 and 3 are
order-independent of each other (disjoint crates; both need 1's clock
slot). 4 needs 1 (the command contract); 5 needs 1. Default dispatch
order: 1, then 2 and 3 in parallel, then 4 and 5 in parallel. 4 and 5
touch the same census file — land 4 first, rebase 5.

**Dispatch mechanics and shared execution model**: as prescribed by
`docs/agent_dispatch.org` and the house dispatch-plan shape
(`.artifacts/templates/dispatch-plan.md` §1) — one agent session per
prompt, worktrees created per AGENTS §8 with `worktree-doctor.sh`
first, the long-command discipline restated verbatim in every stage
prompt below, stage 3's scope ending at PR-open, the dispatcher
owning CI watch, teardown and at-merge closures. **For chunks 2 and
3, "at-merge" work is the operator handoff only**: the PR
description names the merge hold and the operator merges personally.

**Code-quality mandate (stage 3, every chunk)**: beyond functional
review, evaluate (a) code quality: naming, comment discipline
(comments state constraints, not narration), idiomatic use of the
approved stack, no dead code or speculative generality, test quality
per AGENTS §5; (b) the Single Responsibility Principle: the
crate-role boundaries of AGENTS §2 are the SRP line — a boundary
violation is an SRP violation; (c) a single level of abstraction per
function body: a function either orchestrates named operations or
works in primitive data, never mixes. Findings are fixed on the
branch like any other finding.

**Commit structure (2026-12-13 operator ruling, binding for every
chunk)**: no deliberately red commits — tests and implementation land
together in green commits; where a test is written first and observed
red, the run evidence (command + failing assertion summary) goes in
the commit body of the green commit that lands it.

## 2. Chunk 1 — Domain core (`feat/domain-habit-board-move`)

- **Covers**: this plan §0 D1–D3, D8; UX plan §7 (the command delta).
  Files: `crates/taskboard-domain/src/habit.rs` (clock slot),
  `messages.rs` (`HabitChanges.board`), `command.rs` (the arm, the
  error variant), `undo.rs` (`UndoField::Board`, watermark, inverse
  synthesis), `journal.rs` (no change expected — the snapshot already
  carries board/order; verify and record).
  Non-goals: no migration, no wire change, no UI, no CLI, no
  emitters.
- **Acceptance**:
  - `update_habit_board_change_stamps_both_clocks_and_flushes_both_boards`:
    exact `CommandPlan` assertion — two `board_flush` actions, source
    and target, plus the `UpsertHabit`; appended order equals
    `append_order_after` over the target board's live orders
    excluding the habit; `clocks.board` and `clocks.order` both `now`.
  - `update_habit_board_refused_typed_when_target_not_live`: archived
    and unknown targets both refuse `matches!(err,
    CommandError::HabitBoardNotLive { .. })`, nothing planned.
  - `update_habit_same_board_plans_zero_actions`: `Some(stored.board)`
    is a no-op (the unchanged-mask law extends to the board leg).
  - `update_habit_board_atomic_with_field_edits`: board + title in one
    mask → one plan, one journal entry, `PreImage::Habit` snapshot
    carries pre-board and pre-order.
  - `undo_of_a_move_restores_board_and_order`: full undo round trip;
    the watermark check fires (`UndoField::Board`) when the board
    clock advanced since the entry; the inverse's synthesized
    `HabitChanges` carries the board leg.
  - `habit_clocks_board_decodes_default_absent_epoch`: a
    pre-change `HabitClocks` payload (no `board` key) decodes with
    the epoch stamp (the D3 leniency).
  - **Mutation boundary** (`taskboard-domain` is mutation-tested):
    the new pure decision points needing boundary tests are the
    board-leg duel comparison helper (if extracted) and the
    append-order-over-target-board computation (max over an iterator
    that must EXCLUDE the moved habit — an off-by-inclusion mutant
    must be caught by the exact-plan test above). Run scoped
    `scripts/mutants-gate.sh --file crates/taskboard-domain/src/command.rs
    --re 'board'` + the undo file equivalent per the §13 pairing law.
- **Estimated diff**: ~150 lines domain + ~200 test.

**Prompt 1.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 1 of the #1766 habit target-board reassign dispatch ("domain core", branch feat/domain-habit-board-move) in the taskboard repo at /home/viktoria/src/taskboard.

1. Read AGENTS.md, then .artifacts/plans/2026-12-14-habit-target-board-reassign-ux-plan.md (§7 normative) and .artifacts/plans/2026-12-14-habit-target-board-reassign-plan.md (§0 decisions D1-D3, D8, and §0b normative; §2 is your chunk) in the worktree.
2. Read the seams you extend: crates/taskboard-domain/src/messages.rs:1090-1141 (HabitChanges), src/command.rs:3373-3461 (the UpdateHabit arm), src/habit.rs:437-482 (HabitClocks + epoch_clock) and :818-820 (append_order_after), src/undo.rs:3066-3125 (InverseClass::UpdateHabit) and :945-1034 (journal_board), src/journal.rs:178-181 (PreImage::Habit). Tests you must not break: the exact-plan UpdateHabit tests in crates/taskboard-domain (cargo nextest list -p taskboard-domain via scripts/memory-gate.sh if needed) and the undo family tests.
3. Run scripts/worktree-doctor.sh from the project root /home/viktoria/src/taskboard first (nonzero exit = a resource floor is breached: STOP and report instead of planning), then create the worktree with git worktree add -b feat/domain-habit-board-move ../taskboard-WT-feat-domain-habit-board-move origin/main (never without -b, never on main — AGENTS §8).
4. Write a detailed TDD-first plan at .artifacts/plans/<today>-habit-board-move-domain-plan.md resolving every open question with a recorded decision: the exact HabitChanges.board serde shape (D1: plain single option), the refusal variant name and where it sits in CommandError, the duel comparison shape if you extract one, the test catalogue (the acceptance list of dispatch-plan §2 is the floor). Deviations need a recorded reason.
5. Commit it as: docs(plan): chunk-1 domain plan for #1766 habit board move. Do not implement; do not push.
6. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization) — "no push" never means "no issues"; list the issue numbers in your report.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 1.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 1 of the #1766 habit board reassign dispatch ("domain core", branch feat/domain-habit-board-move).

1. Read AGENTS.md, .artifacts/plans/2026-12-14-habit-target-board-reassign-ux-plan.md (§7), .artifacts/plans/2026-12-14-habit-target-board-reassign-plan.md (§0, §0b, §2), and the stage-1 plan (.artifacts/plans/*habit-board-move-domain*-plan.md) in the worktree ../taskboard-WT-feat-domain-habit-board-move (branch feat/domain-habit-board-move). Recreate the worktree on that branch if missing (worktree-doctor.sh first; <branch>-v2 if the branch landed — AGENTS §8).
2. Implement exactly per the approved plan, TDD, every commit standalone (rebase-merge hygiene). NO deliberately red commits (2026-12-13 operator ruling): tests and implementation land together in green commits; red-run evidence goes in the commit body. Hard rules: SPDX header (MIT OR Apache-2.0), #![forbid(unsafe_code)] stays, no sleeps in tests, no text assertions (typed matches! only), no quality ceilings, clock discipline for any stamp-dependent fixture (docs/testing_strategy.org §6.1-6.2).
3. Every cargo invocation routes through scripts/memory-gate.sh <command>; never bare cargo; never --no-verify on hooks. Your gate: the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace (background + poll with useful work between polls if needed; if the lock is contended and no useful work remains, commit all landed work, report "gate deferred: lock held by <holder>", end the stage — the dispatcher runs the gate). The coverage trio never runs locally (CI is the oracle).
4. Run the scoped mutants shard via scripts/mutants-gate.sh per dispatch-plan §2's mutation-boundary list; fix surviving mutants with boundary tests (two-mode law: --preflight routing for the long shard).
5. Bookkeeping: none — chunk 4 lands the census; do NOT touch docs/ux-surface-census.org in this chunk.
6. No push, no PR — shipping is stage 3's task. Never push to or merge main.
7. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization) — "no push" never means "no issues"; list the issue numbers in your report.

Report: per-gate results, the test list with red-run evidence, any deviation from the plan and why.
```

**Prompt 1.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 1 of the #1766 habit board reassign dispatch (branch feat/domain-habit-board-move).

1. Read AGENTS.md, .artifacts/plans/2026-12-14-habit-target-board-reassign-ux-plan.md (§7), .artifacts/plans/2026-12-14-habit-target-board-reassign-plan.md (§0, §0b, §2), and the stage-1 plan; then review the full branch diff (git diff main...HEAD) in ../taskboard-WT-feat-domain-habit-board-move. Begin by rebasing onto main (git fetch origin --prune; rebase onto origin/main; drop already-merged duplicates; push --force-with-lease only if history rewrote).
2. Functional focus (named traps from the origin): (a) the unchanged-mask no-op law must survive the board leg — Some(stored.board) plans ZERO actions (no clock churn onto the wire); (b) both board_flush actions present and ordered source-then-target on a real move, deduped to one when unchanged; (c) the appended order excludes the moved habit's own order from the max; (d) clocks.order stamped WITH clocks.board (a move that skips the order stamp loses its LWW duel silently); (e) the refusal fires before any plan exists; (f) the undo watermark checks clocks.board and the inverse synthesizes the board leg; (g) no test asserts text; no fixed sleeps.
3. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation; (c) a single level of abstraction per function body: a function either orchestrates named operations or works in primitive data, never mixes. Findings are fixed on the branch like any other finding.
4. Re-run the gate yourself (pre-commit hooks + scripts/run-quality-gates.sh cargo nextest run --workspace, long-command discipline); any failure is a finding.
5. Fix every issue directly on the branch (amend/reword — no duplicate-subject fixups).
6. Ship: push the branch, open the PR to main with gh, report the URL. Do NOT watch CI — the dispatcher owns gh pr checks. main is protected: never merge; the user merges on GitHub.
7. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization); list the issue numbers in your report.
8. Teardown: from the project root, git -C /home/viktoria/src/taskboard worktree remove --force ../taskboard-WT-feat-domain-habit-board-move (everything is pushed; confirm with git worktree list that the removed path was the intended one). A resuming round starts a fresh feat/domain-habit-board-move-v2.

Report: verdict, findings (functional + mandate), what you fixed, PR URL, worktree-removed confirmation. Never merge; never touch main.
```

## 3. Chunk 2 — Storage (`feat/storage-habit-ck-board`) — MERGE HOLD

- **Covers**: D7. Files: `crates/taskboard-storage-sqlite/migrations/0033_habit_board_clock.sql`,
  `src/repo.rs` (encode/decode of `ck_board` in the habits row read
  and `UpsertHabit`), the migration-list constant wherever the house
  registers migrations. Non-goals: no behaviour change beyond the
  column; no sync; no UI.
- **Acceptance**:
  - `habit_ck_board_round_trips`: persist a habit with a stamped
    board clock, reload, the stamp survives exactly (single-read
    capture law for the instant).
  - `habit_ck_board_pre_migration_rows_read_epoch`: a row written by
    the pre-change encode path (fixture built without the column)
    loads with the epoch stamp — the 0029 COALESCE shape.
  - `upsert_habit_writes_ck_board`: the write path persists the
    stamp (the exact `repo.rs:2989-3023` join).
  - Migration idempotence/apply test per the house migration-test
    pattern (whatever 0029/0031 carry — stage 1 names it).
- **Estimated diff**: ~40 lines + tests.

**Prompt 2.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 2 of the #1766 habit board reassign dispatch ("storage", branch feat/storage-habit-ck-board) in the taskboard repo at /home/viktoria/src/taskboard.

PRECONDITION: verify chunk 1 landed before starting — git log origin/main --oneline -- crates/taskboard-domain/src/habit.rs shows the HabitClocks.board slot; if it does not hold, STOP and report instead of planning.

1. Read AGENTS.md, .artifacts/plans/2026-12-14-habit-target-board-reassign-plan.md (§0 D3+D7 normative, §3 your chunk), and the chunk-1 stage-1 plan if present.
2. Read the seams: crates/taskboard-storage-sqlite/migrations/0028_habit_skip_pause.sql:7-8 and 0029_habit_schedule_reminder.sql (the ALTER + COALESCE shapes), src/repo.rs:2989-3023 (UpsertHabit) and the habits-row decode (~:592-726, the ck_* COALESCE reads), plus the latest migration tests you must not break.
3. Run scripts/worktree-doctor.sh from /home/viktoria/src/taskboard first (nonzero exit: STOP and report), then git worktree add -b feat/storage-habit-ck-board ../taskboard-WT-feat-storage-habit-ck-board origin/main (never without -b, never on main).
4. Write a detailed TDD-first plan at .artifacts/plans/<today>-habit-ck-board-storage-plan.md: the migration file's exact SQL and comment, the encode/decode seams, the test catalogue (dispatch-plan §3's acceptance list is the floor). Every open question resolved with a recorded decision.
5. Commit it as: docs(plan): chunk-2 storage plan for #1766 ck_board. Do not implement; do not push.
6. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization); list the issue numbers in your report.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 2.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 2 of the #1766 habit board reassign dispatch ("storage", branch feat/storage-habit-ck-board).

1. Read AGENTS.md, .artifacts/plans/2026-12-14-habit-target-board-reassign-plan.md (§0 D3/D7, §3), and the stage-1 plan (.artifacts/plans/*habit-ck-board-storage*-plan.md) in the worktree ../taskboard-WT-feat-storage-habit-ck-board (branch feat/storage-habit-ck-board). Recreate the worktree on that branch if missing (worktree-doctor.sh first; <branch>-v2 if landed).
2. Implement exactly per the approved plan, TDD, every commit standalone. NO deliberately red commits — tests and implementation land together in green commits with red-run evidence in the commit body. Hard rules: additive-only migration (ADR 0005), nullable ck_ column read through the epoch COALESCE (never NOT NULL DEFAULT on ALTER for a clock), SPDX header, forbid(unsafe_code), no sleeps, no text assertions.
3. Every cargo invocation routes through scripts/memory-gate.sh <command>; never bare cargo; never --no-verify. Your gate: pre-commit hooks + scripts/run-quality-gates.sh cargo nextest run --workspace (background + poll; flock deferral per the long-command discipline: commit all landed work, report "gate deferred: lock held by <holder>", end the stage). The coverage trio never runs locally.
4. Bookkeeping: none (chunk 4 owns the census).
5. No push, no PR — shipping is stage 3's task. Never push to or merge main.
6. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization); list the issue numbers in your report.

Report: per-gate results, red-run evidence, any deviation from the plan and why.
```

**Prompt 2.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 2 of the #1766 habit board reassign dispatch (branch feat/storage-habit-ck-board). MERGE-HOLD CHUNK: the PR description must state plainly that this PR carries a persisted-data SQLite migration (0033) and is held for operator review before merge — open the PR, report the URL, and stop; the dispatcher owns CI watch.

1. Read AGENTS.md, .artifacts/plans/2026-12-14-habit-target-board-reassign-plan.md (§0 D3/D7, §3), and the stage-1 plan; review the full branch diff (git diff main...HEAD) after rebasing onto main (fetch --prune, rebase, drop merged duplicates, push --force-with-lease only if rewritten).
2. Functional focus: (a) the migration is purely additive — one ALTER ADD COLUMN, no data rewrite, no table rebuild; (b) the read path COALESCEs to epoch so pre-migration rows lose clock races exactly alike (an asymmetric default is a silent LWW corruption); (c) the write path persists the stamp on UpsertHabit; (d) the round-trip test anchors its stamp deterministically (clock discipline §6.1-6.2); (e) no test asserts text.
3. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line; (c) a single level of abstraction per function body.
4. Re-run the gate yourself (hooks + scripts/run-quality-gates.sh cargo nextest run --workspace); any failure is a finding.
5. Fix every issue on the branch (amend/reword).
6. Ship: push, open the PR to main with gh (merge-hold wording in the body), report the URL. Do NOT watch CI — dispatcher owns it. Never merge; never touch main.
7. Backlog issues: open/comment on `backlog:` GitHub issues autonomously (AGENTS §7); list the numbers.
8. Teardown: from the project root, git -C /home/viktoria/src/taskboard worktree remove --force ../taskboard-WT-feat-storage-habit-ck-board; confirm with git worktree list.

Report: verdict, findings, fixes, PR URL (with merge-hold wording confirmed), worktree-removed confirmation. Never merge; never touch main.
```

## 4. Chunk 3 — Wire + fold (`feat/sync-habit-move-wire`) — MERGE HOLD

- **Covers**: D4–D6, §0b. Files: `crates/taskboard-domain/src/appdata.rs`
  (the `Moved` variant + codec), `src/merge.rs` (`fold_habits` D5.1/
  D5.2), `crates/taskboard-sync-nextcloud/src/flush.rs` (D6 overlay),
  `crates/taskboard-sync-files-nextcloud/src/board_cycle.rs` (D6).
  Non-goals: no storage, no UI, no CLI, no `HabitRecord::Live` shape
  change beyond what `HabitClocks.board` already rides.
- **Acceptance** (the lowest layer per behaviour):
  - Codec: `moved_record_round_trips`, `old_reader_demotes_moved_row_verbatim`
    (the demote posture at `appdata.rs:995-999`), `live_row_clocks_board_rides_the_wire`
    (the D3 default rides `HabitClocks`), `habit_clocks_board_default_absent_epoch`
    (if not landed in chunk 1 — exactly one owner, decide in chunk 3's
    stage-1 plan and record).
  - Fold: `fold_adopts_board_when_row_board_clock_wins` (D5.1),
    `fold_epoch_board_stamp_never_adopted_over_real_stamp` (the §0b
    property (a)), `fold_moved_row_rehomes_live_habit_and_reemits` (D5.2),
    `fold_moved_row_for_unknown_habit_imports_nothing`,
    `fold_equal_board_stamp_is_noop` (the strict-duel law).
  - **Proptest** (AGENTS §5): `proptest_fold_habits_board_adoption_converges`
    — randomized two-device fixtures (random move/title-edit
    interleavings and section orderings) asserting the §0b end state
    invariant: board equals the latest winning board stamp, title the
    winning title stamp, no fact rows lost.
  - Emitters: `source_section_emits_moved_for_base_resident_moved_habit`,
    `no_moved_emitted_without_base_row` (the D6 bound),
    `moved_duel_union_keeps_newest` (union LWW over an older Moved).
  - The §0b two-device walk pinned as named tests (ordering 1 and 2
    at least): `convergence_a_moves_b_edits_title_b1_first` /
    `convergence_b2_section_first`.
  - **Mutation boundary**: the duel comparison (tuple `(clock, by)`)
    and the base-membership gate in the D6 derivation are the new
    pure decision points; scoped mutants shard per the §13 pairing
    law (`--file` + unanchored `--re`).
- **Estimated diff**: ~250 domain + ~120 emitters + ~350 tests.

**Prompt 3.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 3 of the #1766 habit board reassign dispatch ("wire + fold", branch feat/sync-habit-move-wire) in the taskboard repo at /home/viktoria/src/taskboard.

PRECONDITION: verify chunk 1 landed (HabitClocks.board on origin/main). Chunk 2's merge is NOT a precondition (disjoint crate), but note its status.

1. Read AGENTS.md, .artifacts/plans/2026-12-14-habit-target-board-reassign-ux-plan.md (US-1/S5), .artifacts/plans/2026-12-14-habit-target-board-reassign-plan.md (§0 D4-D6, §0b NORMATIVE — the convergence walk is binding, §4 your chunk).
2. Read the seams: crates/taskboard-domain/src/appdata.rs:983-1025 (HabitRecord + the demote posture), :2908-2942 (habits_for), :1965-1981 (union_habits cannot delete), src/merge.rs:1382-1478 (fold_habits) and :1284-1353 + :1520-1585 (events/time entries board-agnostic), crates/taskboard-sync-nextcloud/src/flush.rs:271+ and :431-449 (base + overlay assembly), crates/taskboard-sync-files-nextcloud/src/board_cycle.rs:799 and :1686-1744. Tests you must not break: the fold family tests and both emitters' tests.
3. Run scripts/worktree-doctor.sh from /home/viktoria/src/taskboard first (nonzero exit: STOP and report), then git worktree add -b feat/sync-habit-move-wire ../taskboard-WT-feat-sync-habit-move-wire origin/main (never without -b, never on main).
4. Write a detailed TDD-first plan at .artifacts/plans/<today>-habit-move-wire-fold-plan.md: the Moved variant's exact serde shape and codec tests, the fold adoption's duel expression (extracted helper or inline — decide and record), the D6 derivation's exact base-membership predicate per emitter, the proptest's generator strategy, and the test catalogue (dispatch-plan §4's acceptance list is the floor). Every open question resolved with a recorded decision; if your re-derivation of §0b finds a gap, STOP and name it as an operator question instead of papering over it.
5. Commit it as: docs(plan): chunk-3 wire+fold plan for #1766 habit move. Do not implement; do not push.
6. Backlog issues: open/comment on `backlog:` GitHub issues autonomously (AGENTS §7); list the numbers.

Report: plan path, decisions, risks (especially any §0b gap), estimated diff size.
```

**Prompt 3.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 3 of the #1766 habit board reassign dispatch ("wire + fold", branch feat/sync-habit-move-wire).

1. Read AGENTS.md, .artifacts/plans/2026-12-14-habit-target-board-reassign-plan.md (§0 D4-D6, §0b normative, §4), and the stage-1 plan (.artifacts/plans/*habit-move-wire-fold*-plan.md) in the worktree ../taskboard-WT-feat-sync-habit-move-wire (branch feat/sync-habit-move-wire). Recreate the worktree if missing (worktree-doctor.sh first; <branch>-v2 if landed).
2. Implement exactly per the approved plan, TDD, every commit standalone. NO deliberately red commits — green commits with red-run evidence in the body. Hard rules: additive wire law (serialize always for Moved's payload, decode strictly — a partially-shaped Moved demotes Verbatim, never a silent rewrite), both crates taskboard-sync-* keep network IO in the actor crates only, taskboard-domain stays pure (no network/UI/async — AGENTS §2), SPDX headers, forbid(unsafe_code), no sleeps, no text assertions, proptest for the fold per AGENTS §5.
3. Every cargo invocation routes through scripts/memory-gate.sh <command>; never bare cargo; never --no-verify. Gate: hooks + scripts/run-quality-gates.sh cargo nextest run --workspace (background + poll; flock deferral: commit all landed work, report "gate deferred: lock held by <holder>", end the stage). Coverage trio never runs locally.
4. Run the scoped mutants shard via scripts/mutants-gate.sh over the new duel/membership decision points (dispatch-plan §4 mutation list); fix survivors with boundary tests.
5. Bookkeeping: none in this chunk.
6. No push, no PR. Never push to or merge main.
7. Backlog issues: open/comment on `backlog:` GitHub issues autonomously (AGENTS §7); list the numbers.

Report: per-gate results, proptest + convergence results, red-run evidence, deviations.
```

**Prompt 3.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 3 of the #1766 habit board reassign dispatch (branch feat/sync-habit-move-wire). MERGE-HOLD CHUNK: the PR description must state plainly that this PR changes the sync wire format (HabitRecord::Moved; HabitClocks.board on Live rows) and is held for operator review before merge; devices on the previous build demote Moved rows to Verbatim and lose board moves (documented, benign) — say that in the PR body too.

1. Read AGENTS.md, .artifacts/plans/2026-12-14-habit-target-board-reassign-plan.md (§0 D4-D6, §0b NORMATIVE, §4), and the stage-1 plan; review the full branch diff after rebasing onto main (fetch --prune, rebase, drop merged duplicates, push --force-with-lease only if rewritten).
2. Functional focus (the invariants that could silently break): (a) the strict duel direction — equal stamps never adopt (a tie-flip silently resurrects old boards); (b) epoch board stamps never beat real stamps (the D3 leniency is the whole migration story); (c) union_habits still cannot delete — Moved rows LWW, never remove; (d) the D6 base-membership gate bounds section growth; (e) events/time entries stay board-agnostic (no accidental board filter introduced); (f) the re-emission section choice follows local.board AFTER the fold pass (the §0b property (b)); (g) no test asserts text; proptest present and shrinking on failure.
3. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the SRP line: taskboard-domain stays pure, network IO stays in the sync actor crates (AGENTS §2); (c) a single level of abstraction per function body.
4. Re-run the gate yourself (hooks + scripts/run-quality-gates.sh cargo nextest run --workspace); any failure is a finding.
5. Fix every issue on the branch (amend/reword).
6. Ship: push, open the PR to main with gh (merge-hold + old-reader behaviour in the body), report the URL. Do NOT watch CI. Never merge; never touch main.
7. Backlog issues: open/comment on `backlog:` GitHub issues autonomously (AGENTS §7); list the numbers.
8. Teardown: from the project root, git -C /home/viktoria/src/taskboard worktree remove --force ../taskboard-WT-feat-sync-habit-move-wire; confirm with git worktree list.

Report: verdict, findings, fixes, PR URL (merge-hold wording confirmed), worktree-removed confirmation. Never merge; never touch main.
```

## 5. Chunk 4 — UI (`feat/ui-habit-board-edit-row`)

- **Covers**: UX plan US-1…US-4 (journey steps per §4), W-1…W-5,
  W-7, W-8; D9, D10; D11's census row. Files:
  `ui/views/task-view.slint` (the Board row in habit-body),
  `ui/widgets/dropdown.slint` (the consumer variant),
  `src/adapter/seams/habit.rs` (`on_habit_edit_board_picked`; the
  save-gate stale-pick reconciliation), `src/adapter/refresh.rs`
  (`push_habit_edit_board`), `src/router.rs` (`HabitEditDraft.board`),
  `src/seam_inventory.rs` (register the new callback — an unlisted
  callback is an INVENTORY-MISS), `docs/ux-surface-census.org`
  (the `habit.board_edit` row). Non-goals: no CLI flag (chunk 5), no
  domain changes, no new ActionId.
- **Acceptance**:
  - The eleven journey tests of UX plan §8 exist and pass
    (`habit_board_reassign_journeys.rs`), each embedding its step
    token; `scripts/ux-coverage.sh
    .artifacts/plans/2026-12-14-habit-target-board-reassign-ux-plan.md
    --gate --root .` exits 0 (MISSING→FOUND on every row).
  - The typed presentation assertions (options list, selected index,
    visibility flag, read-only flag) — never label text.
  - **Golden impact** (name + cause, per AGENTS §5): every
    `crates/taskboard-ui-slint/tests/goldens/task-view-*` fixture
    whose scene mounts the habit editor re-baselines — cause: the new
    Board row adds a form row to `habit-body` (height shift at all
    scale/zoom variants). Expected set: `task-view-{0.5,1.0,1.5,2.0}-*`,
    `task-view-3.0-*`, `task-view-light-1.0-1000`,
    `task-view-focus-cell-1.0-900` — stage 2 verifies per-golden
    which fixtures actually mount the habit editor and re-baselines
    exactly those, stating the cause per golden in the PR;
    `today-habits-*` and `habit-history-*` must NOT change (the
    create form and the history dialog are untouched — a change there
    is a regression, not a re-baseline).
  - Kiosk gate: no kiosk journey claims a dispatch; the D7 posture
    unregressed (`us1_s1`-style kiosk editor refusal test if one
    exists — extend, never weaken).
- **Estimated diff**: ~200 slint/adapter + ~300 tests.
- **LANDED (2026-12-15)**: chunk 4 implemented on
  `feat/ui-habit-board-edit-row` — zero goldens re-baselined (the
  "expected set" above is RETIRED by the stage-1 plan §4 verification:
  no golden fixture mounts the habit editor, so every `task-view-*`
  PNG must stay byte-identical, and does); the MERGE HOLD rides the
  operator's review of the scratch before/after renders at
  `/var/tmp/habit-board-ui-review/compare/` (never committed; #1961
  tracks pinning goldens later if the operator wants corpus
  coverage).

**Prompt 4.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 4 of the #1766 habit board reassign dispatch ("UI", branch feat/ui-habit-board-edit-row) in the taskboard repo at /home/viktoria/src/taskboard.

PRECONDITION: verify chunk 1 landed (HabitChanges.board on origin/main).

1. Read AGENTS.md, then .artifacts/plans/2026-12-14-habit-target-board-reassign-ux-plan.md (NORMATIVE for you: §2 matrix, §3 stories, §4 journeys, §6 wiring W-1..W-5/W-7/W-8, §8 verification) and .artifacts/plans/2026-12-14-habit-target-board-reassign-plan.md (§0 D9-D11, §5 your chunk).
2. Read the seams you extend: ui/views/task-view.slint:586-996 (habit-body form), ui/compositions/habits.slint:324-343 (the #1314 anatomy to mirror), ui/widgets/dropdown.slint:73-89 (DropdownConsumer), src/adapter/refresh.rs:1258-1293 (push_habit_create_board, your twin), src/presentation.rs:9509-9541 (target_board_options), src/adapter/seams/habit.rs:236-268 and :649-696 (the pick + save seams), src/router.rs:759-825 (HabitEditDraft), src/seam_inventory.rs, and the goldens fixtures that mount the habit editor (crates/taskboard-ui-slint/tests/goldens/ task-view-*). Tests you must not break: habits_journey.rs us5_*, the #1780 cancel journeys, the kiosk editor refusal tests.
3. Run scripts/worktree-doctor.sh from /home/viktoria/src/taskboard first (nonzero exit: STOP and report), then git worktree add -b feat/ui-habit-board-edit-row ../taskboard-WT-feat-ui-habit-board-edit-row origin/main (never without -b, never on main).
4. Write a detailed TDD-first plan at .artifacts/plans/<today>-habit-board-edit-row-ui-plan.md: the draft field shape, the row's slint anatomy (mirroring #1314 exactly — no new visual treatment; if your research shows a genuinely new visual treatment is needed, STOP and raise the mockup question instead of inventing one), the projection's option/label/visibility rules per D10, the stale-pick reconciliation, the census row's full cell text, and the journey test catalogue (UX plan §8's eleven names are binding). Every open question resolved with a recorded decision.
5. Commit it as: docs(plan): chunk-4 UI plan for #1766 habit board row. Do not implement; do not push.
6. Backlog issues: open/comment on `backlog:` GitHub issues autonomously (AGENTS §7); list the numbers.

Report: plan path, decisions, the verified golden set, risks, estimated diff size.
```

**Prompt 4.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 4 of the #1766 habit board reassign dispatch ("UI", branch feat/ui-habit-board-edit-row).

1. Read AGENTS.md, .artifacts/plans/2026-12-14-habit-target-board-reassign-ux-plan.md (§2-§6, §8 normative), .artifacts/plans/2026-12-14-habit-target-board-reassign-plan.md (§0 D9-D11, §5), and the stage-1 plan (.artifacts/plans/*habit-board-edit-row-ui*-plan.md) in the worktree ../taskboard-WT-feat-ui-habit-board-edit-row (branch feat/ui-habit-board-edit-row). Recreate the worktree if missing (worktree-doctor.sh first; <branch>-v2 if landed).
2. Implement exactly the wiring inventory rows this chunk claims (W-1..W-5, W-7, W-8), TDD, every commit standalone. NO deliberately red commits — green commits with red-run evidence in the body. Journey tests embed their step-ID tokens in snake_case exactly as the UX plan §8 names them. Hard rules: AGPL-3.0-only SPDX header (UI crate), presentation logic only — no business logic or state mutation in the UI layer (AGENTS §1), no text assertions, no sleeps, deterministic-by-construction tests.
3. Re-baseline exactly the goldens whose fixtures mount the habit editor (cause per golden in the PR); today-habits-* and habit-history-* must stay byte-identical — a change there is a regression to diagnose, never a re-baseline.
4. Run scripts/ux-coverage.sh .artifacts/plans/2026-12-14-habit-target-board-reassign-ux-plan.md --gate --root . and make it exit 0 (MISSING on a claimed row is not done).
5. Every cargo invocation routes through scripts/memory-gate.sh <command>; never bare cargo; never --no-verify. Gate: hooks + scripts/run-quality-gates.sh cargo nextest run --workspace (background + poll; flock deferral: commit all landed work, report "gate deferred: lock held by <holder>", end the stage). Coverage trio never runs locally.
6. Bookkeeping this chunk owns: the docs/ux-surface-census.org habit.board_edit row (TaskDetail cell per US-1; Board/Today/Review/Settings/Capture per R-1; CLI cell marked pending chunk 5).
7. No push, no PR. Never push to or merge main.
8. Backlog issues: open/comment on `backlog:` GitHub issues autonomously (AGENTS §7); list the numbers.

Report: per-gate results, ux-coverage exit, the re-baselined golden list with causes, deviations.
```

**Prompt 4.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 4 of the #1766 habit board reassign dispatch (branch feat/ui-habit-board-edit-row).

1. Read AGENTS.md, .artifacts/plans/2026-12-14-habit-target-board-reassign-ux-plan.md (§2-§6, §8), .artifacts/plans/2026-12-14-habit-target-board-reassign-plan.md (§0 D9-D11, §5), and the stage-1 plan; review the full branch diff after rebasing onto main (fetch --prune, rebase, drop merged duplicates, push --force-with-lease only if rewritten). You carry the UX completeness mandate: re-run scripts/ux-coverage.sh <plan> --gate --root .; then execute the walkthrough protocol (docs/ux_planning.org) over every P1 story (US-1..US-4) — the four walkthrough questions per step with evidence, then the six-heuristic pass over the touched surfaces; BLOCKER/MAJOR findings are fixed on the branch, MINOR findings become backlog issues.
2. Functional focus: (a) the save gate dispatches ONE UpdateHabit whose board leg is sparse when untouched (no board churn on a title-only save); (b) the stale-pick reconciliation drops the pick and still saves other edits (the #1314 law); (c) the archived-current-board label reads from state including archived rows and the dropdown lists live boards only; (d) the read-only posture is one anatomy, no kiosk branch (R-2); (c) no weakened test — the kiosk editor refusal and #1780 cancel journeys must pass unmodified; (e) goldens: only habit-editor-mounting task-view fixtures re-baselined, with causes; (f) no text assertions in new tests.
3. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the SRP line: presentation logic only in taskboard-ui-slint (AGENTS §2); (c) a single level of abstraction per function body.
4. Re-run the gate yourself (hooks + scripts/run-quality-gates.sh cargo nextest run --workspace); any failure is a finding.
5. Fix every issue on the branch (amend/reword).
6. Ship: push, open the PR to main with gh, report the URL. Do NOT watch CI — the dispatcher owns it. Never merge; never touch main.
7. Backlog issues: open/comment on `backlog:` GitHub issues autonomously (AGENTS §7); list the numbers.
8. Teardown: from the project root, git -C /home/viktoria/src/taskboard worktree remove --force ../taskboard-WT-feat-ui-habit-board-edit-row; confirm with git worktree list.

Report: verdict, walkthrough findings, fixes, PR URL, worktree-removed confirmation. Never merge; never touch main.
```

## 6. Chunk 5 — CLI (`feat/cli-habit-update-board`) — gated on Q-1

- **Covers**: R-3, D11's CLI half; census CLI cell amendment. Files:
  `crates/taskboard-app/src/cli.rs` (the `--board` arg on
  `HabitsCmd::Update`), `src/commands/habits.rs` (routing into
  `HabitChanges.board`), `docs/ux-surface-census.org` (CLI cell). If
  Q-1 answers "deliberate gap": this chunk collapses to the census
  amendment only (a `docs/` PR recording the gap with the ruling as
  authority).
- **Acceptance**:
  - `us3_s3_cli_update_board_routes_the_change` (the UX plan §6 W-6
    nomination): `habits update <habit> --board <board>` routes
    `UpdateHabit` with the board leg; a non-live board surfaces the
    typed refusal; `--board` composes with other flags in one mask
    (the atomic-save law).
  - Selector resolution per the house board-selector pattern
    (`commands/habits.rs:86-98`): exact uuid or exact title among
    live boards.
- **Estimated diff**: ~30 lines + tests.

**Prompts 5.1/5.2/5.3**: the chunk-2 pattern with chunk-5 names and
paths (branch `feat/cli-habit-update-board`, worktree
`../taskboard-WT-feat-cli-habit-update-board`, plans
`.artifacts/plans/<today>-habit-update-board-cli-plan.md`), the
precondition being chunk 1 landed AND Q-1 answered "add"; stage 3
opens the PR (no merge hold) and reports. Same long-command
discipline, backlog authorization, and code-quality mandate verbatim
from the shared execution model; stage 3 of the gap variant reviews
the census wording against R-3's recorded ruling instead of code.

## 7. Completion bookkeeping

- Census: chunk 4 lands `habit.board_edit` (GUI cells); chunk 5
  amends the CLI cell. No backlog entries close automatically; #1766
  closes at the last chunk's merge (dispatcher, at-merge closure).
- **Deliberately not dispatched here**: drag/inline board moves on
  habit cards (non-goal, UX plan §1); per-board journal tags v2
  (`journal.rs:71-73`'s D-U4 note — existing backlog); the legacy
  `habit-log` shim retirement (#1571).
- **Follow-ups once all chunks merge**: the operator merges chunks 2
  and 3 personally (merge hold); release notes mention that pre-3
  devices do not propagate board moves (old readers demote `Moved`
  to `Verbatim` — benign, documented in the chunk-3 PR body).

## 8. Operator questions remaining before implementation can start

**ANSWERED 2026-12-14 (operator):** Q-1 = add `--board`; Q-2 = the UX
journey plan is accepted. Nothing remains open; the questions below
are kept as the record of what was asked.

- **Q-1** (blocks chunk 5 only): confirm R-3 — add `--board` to
  `habits update`, or record a deliberate CLI gap? The plan
  recommends **adding** it (the engine field exists either way; the
  CLI is the automation surface; cost is one clap arg + routing).
- **Q-2** (non-blocking; answer at acceptance): the UX journey plan
  is DRAFT — operator acceptance of the plan (stories, journeys,
  R-1…R-4) is what lets dispatch begin; the 2026-12-13 ruling covers
  the posture, but the plan's specific step/test naming needs the
  acceptance stamp per the ux-planning law.
- No design gaps were found: the §0b convergence walk closes for
  every sync ordering tried (three orderings walked; no data loss, no
  stranded habit). The known costs, recorded as accepted properties
  rather than gaps: (a) the source board's section retains a stale
  `Live` row for the moved habit forever (union cannot delete —
  `appdata.rs:1965-1981`); it loses every duel to the `Moved`/target
  clocks and is inert; (b) a fresh device shows a transient
  wrong-board intermediate within one fold pass (ordering 3), the
  same transient class as tombstone adoption.

## 9. Anchor verification record

Every anchor in the dispatch message re-verified at `ad913fa2`; none
moved materially. Precision notes (cited exactly): `Habit.board` at
`habit.rs:517`, `order` at `:533`, `clocks` field at `:589` ✓;
`HabitState` at `:721-741` ✓; `append_order_after` at `:818-820` ✓;
`HabitChanges` at `messages.rs:1090-1141` (ends with
`continued_from`, no `board`) ✓; `MoveHabit`/`HabitReorder` at
`:592-612` ✓; `UpdateHabit` arm `command.rs:3373-3461` (single
`board_flush` at `:3461`) ✓; `habits_for` `appdata.rs:2908-2942` ✓;
`HabitRecord` `:983-1025` ✓; `union_habits` `:1965-1981` ✓;
`fold_habits` `merge.rs:1382-1478` ✓; events/time folds
`:1284-1353`/`:1520-1585` ✓; emitters `flush.rs:431-449` and
`board_cycle.rs:1686-1744` ✓; migrations `0017:12-26` (no
`ck_board`), `0031`/`0032` keyed by habit only, `repo.rs:2989-3023`
✓; `journal.rs:51,72,132-141` and `PreImage::Habit` at `:178-181`
(the dispatch said `:51,72,132-141` — the variant body is at
`:178-181`, an addition, not a move); `undo.rs:945-1034` (the
`UpdateHabit`/`MoveHabit` tag arm at `:1023-1024`) and
`:3066-3125` ✓; UI anchors all hold (`habits.slint:324-343`,
`dropdown.slint:73-89`, `refresh.rs:1258-1293`,
`seams/habit.rs:236-268`/`:649-696`, `task-view.slint:229-337`/
`:586-996`, `router.rs:759-825`) ✓. Two anchors the dispatch did not
list but the plans rely on: the kiosk `HabitEdit` refusal at
`adapter/interpret.rs:747` and `presentation::target_board_options`
at `presentation.rs:9509`.
