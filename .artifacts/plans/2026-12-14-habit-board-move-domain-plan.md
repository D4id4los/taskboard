# [Plan] Chunk 1 — Domain core: habit board move (#1766)

- **Date**: 2026-12-14
- **Kind**: stage-1 implementation plan for chunk 1 of the #1766 habit
  target-board reassign dispatch (`feat/domain-habit-board-move`).
  Domain planning only; no code in this commit.
- **Origin**:
  `.artifacts/plans/2026-12-14-habit-target-board-reassign-plan.md`
  (§0 D1–D3, D8 binding; §0b normative context; §2 is this chunk) and
  `.artifacts/plans/2026-12-14-habit-target-board-reassign-ux-plan.md`
  §7 (the command delta; US-4/S1 domain half, US-1/S4 command
  contract).
- **Status**: READY. Every anchor below was re-verified on this
  worktree at `6def4d20c` (= `origin/main` tip the branch was cut
  from; the dispatch plan verified at `ad913fa2` — see "Anchor
  verification record" at the end). Worktree already exists at
  `../taskboard-WT-feat-domain-habit-board-move`; per dispatch, no
  worktree creation and no doctor sweep this round.

## 0. Scope and non-goals

`taskboard-domain` only: the `HabitClocks.board` clock slot; the
`HabitChanges.board` change-mask leg; the `UpdateHabit` planner arm
(typed refusal, dual clock stamping, target-board append order,
both-board flush); the undo watermark + inverse synthesis for the
board leg.

**Non-goals (unchanged from the dispatch plan)**: no SQLite migration
(chunk 2), no `HabitRecord` wire change or fold change (chunk 3), no
UI, no CLI feature work, no emitters, no census row.

**Named compile carriers (deviation, recorded decision CC-1):** the
"domain only" boundary cannot hold *byte-for-byte* because the new
struct fields break exhaustive struct literals in other crates, and
the workspace gate (`cargo nextest run --workspace`) compiles every
crate. Exactly four sites, all mechanical, none behavioural:

| File | Why it breaks | Mechanical fix |
|---|---|---|
| `crates/taskboard-storage-sqlite/src/repo.rs:933` | exhaustive `HabitClocks { … }` literal in the habits decode | add `board: <epoch>` with a comment naming chunk 2's 0033 column as the real wiring |
| `crates/taskboard-storage-sqlite/tests/roundtrip.rs:1805` | same, in the round-trip fixture | add `board: <epoch>` |
| `crates/taskboard-app/src/commands/habits.rs:763` | exhaustive `HabitChanges { … }` literal in the CLI update mask | add `board: None` |
| `crates/taskboard-state/tests/suite/habits.rs:494` | exhaustive `HabitChanges { … }` literal in the suite | add `board: None` |

These carriers write epoch/`None` — the untouched default. No encode
path, no migration, no CLI flag: chunk 2 and chunk 5 keep their
scopes. Verified: no other exhaustive `HabitClocks`/`HabitChanges`
literal exists in the workspace (scripted scan over
`crates/**/*.rs`).

## 1. Edit sites (every one, with the forced-vs-deferred ruling)

All anchors read on this worktree, branch tip `6def4d20c`.

### `crates/taskboard-domain/src/habit.rs`

1. **`HabitClocks` struct, `:437-479`.** New slot
   `pub board: DateTime<Utc>` with
   `#[serde(default = "epoch_clock")]`, placed after `reminder`
   (`:476`) and before `deleted` (`:478`), doc comment in the house
   shape: board-placement write clock, contested content; deliberate
   decode leniency — journals and wire rows written before this
   change carry no `board` stamp; the default is the epoch
   (`epoch_clock`, `:482-484`), never-written, so they lose every
   board duel exactly alike (D3 verbatim; the `description`/`reminder`
   slots at `:446-476` are the exact precedent).
   - Forced now: yes. `HabitClocks` is `Copy + Eq` (`:436`); a
     `DateTime<Utc>` member preserves both.
   - Wire safety: `HabitClocks` derives plain `Deserialize` (no
     `deny_unknown_fields` anywhere on the struct), so *old readers*
     ignore the new `"board"` key; *old payloads* decode `board` to
     the epoch via the serde default. Default-absent on decode in
     both directions; never-moved rows emit `board: epoch`, which
     loses every duel. No fleet-visible behaviour before chunk 3
     (D12's law holds).
2. **`HabitClocks::all`, `:490-504`.** Add `board: now` — a newborn
   row's placement stamp shares its creation instant, same as every
   other minted slot. Forced now (a non-exhaustive const fn body
   fails to compile).
3. **No other change in `habit.rs`.** `Habit.board` (`:517`) and
   `Habit.order` (`:533`) already exist; `append_order_after`
   (`:818-820`) is reused, not edited; `HabitState` (`:721-741`)
   needs nothing (whole-row snapshots ride the field for free).

### `crates/taskboard-domain/src/messages.rs`

4. **`HabitChanges`, `:1090-1152`.** New leg
   `pub board: Option<BoardId>` after `continued_from` (`:1151`),
   `#[serde(default, skip_serializing_if = "Option::is_none")]`
   (D1: **plain single option** — a board is reassigned, never
   cleared; `None` = untouched, `Some(to)` = move). Doc comment
   states the D1 rationale and that the planner refuses a non-live
   target typed. `deserialize_double_option` is deliberately NOT
   used (the `anchor_time`/`reminder`/`continued_from` twins are
   clear-capable; the board leg is not).
   - Forced now: yes (D1). Wire safety: old journals and wire rows
     decode `board: None` via the default; new payloads omit the key
     when `None` (skip-serializing), so old readers see no new key at
     all on the change-mask type. Zero wire hazard.
5. `messages.rs:1538` test helper uses `..HabitChanges::default()`
   — compiles unchanged; the leg gets its own serde test (T-8).

### `crates/taskboard-domain/src/command.rs`

6. **`CommandError`, `:70-…`.** New variant after
   `ScheduledDaysOnDailyHabit` (`:206`, the closest
   habit-refusal precedent):

   ```rust
   /// The `UpdateHabit.board` target is not a live board (absent,
   /// tombstoned, or archived): a habit is placed on a live board
   /// only (D2.1 — refused typed before any plan exists; the UI
   /// offers live boards only, the CLI surfaces this variant).
   #[error("habit board target is not a live board")]
   HabitBoardNotLive {
       /// The habit being moved.
       habit: HabitId,
       /// The refused target board.
       board: BoardId,
   },
   ```

   Decision **EC-1** (named, per D2's "reuse only an exact-meaning
   variant" clause): **no existing variant carries this meaning** —
   `UnknownBoard`/`BoardDeleted` (`:86`, `:96`) name absence and
   tombstone for *board-addressed* verbs, and the planner's
   `live_board_of` (`:648-655`) **deliberately accepts archived
   boards** ("Archived boards stay commandable — the lookup checks
   `deleted` only"). A move ONTO an archived board is a different
   question from commanding an archived board, and the acceptance
   list wants one variant for unknown+deleted+archived. So the arm
   uses its own guard (not `live_board_of`):

   ```rust
   if let Some(to) = changes.board {
       match app.boards.get(&to) {
           Some(b) if !b.deleted && !b.archived => {}
           _ => return Err(CommandError::HabitBoardNotLive { habit: *id, board: to }),
       }
   }
   ```

   placed immediately after the `ScheduledDaysOnDailyHabit` gate
   (`:3385`) and **before any plan mutation** (the R-6
   no-validate-and-forget law, `:3379-3386` precedent). Verify the
   archived flag's exact name/field on `entities::Board` at
   implementation time (`SetBoardArchived { board, archived }` at
   `:2201` implies a boolean board field; stage 2 cites it).

7. **`UpdateHabit` arm, `:3373-3461`.** After the per-field `if let`
   chain (each field's shape at `:3390-3447`), insert the board leg
   **before** the `updated == *stored` no-op check (`:3456`):

   ```rust
   if let Some(to) = changes.board
       && updated.board != to
   {
       // A placement is contested content on BOTH legs: the board
       // stamp wins the placement duel on the wire, and the order
       // stamp wins the order duel (the appended order is fresh
       // contested content — a move that skips the order stamp
       // loses its LWW duel silently).
       updated.board = to;
       updated.clocks.board = now;
       updated.order = crate::habit::append_order_after(
           app.habits
               .habits
               .values()
               .filter(|h| h.is_live() && h.board == to && h.id != *id)
               .map(|h| h.order),
       );
       updated.clocks.order = now;
   }
   ```

   - The `h.id != *id` exclusion is D2.2's "excluding this habit"
     (the `CreateHabit` append shape at `:3338-3344` is the filter
     precedent, minus the exclusion a move needs).
   - **Flush law (D2.2)**: the terminal `Ok(CommandPlan { actions: … })`
     at `:3458-3464` gains the second flush when the board moved:

     ```rust
     let mut actions = vec![PersistenceAction::UpsertHabit(updated)];
     actions.push(board_flush(stored.board, ids, now));
     if stored.board != updated.board {
         actions.push(board_flush(updated.board, ids, now));
     }
     ```

     preserving the current single-flush shape on a non-move
     (`:3461`); on a real move the order is **source-then-target**
     (pinned by T-1's exact assertion).
   - The unchanged-mask no-op law survives untouched (D2.3):
     `Some(stored.board)` leaves `updated == *stored` → `no_op()`
     (`:3456-3460`, `no_op` at `:4709`). `board_flush` (`:851-853`)
     is reused verbatim.
   - **Not changed**: `MoveHabit`/`HabitReorder` arms (`:3470+`) —
     a same-board reorder stays a `MoveHabit` concern; the move mint
     (`append_order_after` over the target board) belongs to the
     board leg only.
8. **Planner test literals** at `command.rs:12258` (exhaustive
   `HabitChanges { … }` — mechanical `board: None`; the neighbours
   at `:12304+` use `..default()` and compile unchanged). The
   existing tests `update_habit_stamps_only_the_named_fields`
   (`:12248`), `update_habit_stamps_the_description_and_anchor_day_clocks`
   (`:12295`), `update_habit_unchanged_only_mask_is_a_noop_and_clears_explicitly`
   (`:12379`) must pass unmodified — they are the unchanged-mask and
   stamp-discipline regression fence.

### `crates/taskboard-domain/src/undo.rs`

9. **`InverseClass::UpdateHabit`, `:3066-3125`.** Three insertions:
   a. The synthesized changes gain the board leg, after the
      `anchor_time` leg (`:3099-3103`) and beside it:
      ```rust
      if pre.board != current.board {
          check(UndoField::Board, |clocks| clocks.board)?;
          changes.board = Some(pre.board);
      }
      ```
      (the `pre.board != current.board` guard mirrors the title leg's
      shape at `:3096-3102`; the `check` closure at `:3088-3094` is
      reused verbatim).
   b. `UndoField::Board` — the enum lives in **`journal.rs:340-385`**
      (the dispatch's "undo.rs UndoField" pointer resolves there),
      new variant after `HabitEvents` (`:384`) with a doc comment
      naming `HabitClocks.board` as its clock. Decode-only concerns:
      `UndoField` derives `Serialize/Deserialize` (`:339`) — old
      journal entries never wrote `Board`; nothing to default.
   c. No `journal.rs` `PreImage` change: `PreImage::Habit`
      (`journal.rs:178-181`) snapshots the whole `Box<Habit>` —
      pre-board and pre-order ride for free. **Verified, recorded
      (the dispatch plan's "no change expected" holds).** The
      watermark capture likewise rides free:
      `EntityStamps::Habit(habit.clocks)` (`undo.rs:1187`) snapshots
      the whole clocks struct, so a pre-chunk-1 entry's watermark
      decodes with `board: epoch` and the new `check` leg compares
      epoch-vs-epoch (pass) or epoch-vs-real (refuse) — both honest.
10. **`journal_board`, `:1023`** (`UpdateHabit` arm of the
    board-tagging match, `:940-1034`): **no edit**. It reads
    `app.habits.habits.get(habit)` at plan time = the pre-command
    (source) board; D8 keeps a two-board move tagging the source.
    The `JournalEntry.board` doc (`journal.rs:71-73`) already calls
    the tag best-effort touch metadata.
11. **undo.rs test literals** (`src/undo/tests.rs:706,718`) use
    `..Default::default()` — compile unchanged.

### Forced-now vs deferred — the enumeration ruling (EE-1)

- **Forced now (chunk 1)**: `HabitClocks` slot + `::all` (1,2);
  `HabitChanges.board` (4); `CommandError::HabitBoardNotLive` + the
  arm (6,7); the undo board leg + `UndoField::Board` (9); the four
  compile carriers (§0 CC-1); the serde leniency tests (T-7/T-8).
- **Deferred to chunk 3, named so nobody "fixes" them early**:
  - `merge.rs:1487-1500` `effective_clock_of` — the row-level LWW
    max over clock fields. **`board` deliberately does NOT join
    it in chunk 1**: it feeds wire-row ordering (`fold_habits`
    row duels); adding a board stamp to row ordering is a
    wire-behaviour change that belongs with D5's duel design and
    §0b's convergence walk, not before.
  - `appdata.rs` `HabitRecord`/`habits_for`/`union_habits`
    (`:983-1025`, `:2908-2942`, `:1965-1981`) — untouched; `Live`
    rows already serialize the whole `HabitClocks`, so `board`
    rides passively with the D3 default; the `Moved` variant is
    chunk 3's D4.
  - `crates/taskboard-sync-nextcloud/src/flush.rs:431-449` and
    `crates/taskboard-sync-files-nextcloud/src/board_cycle.rs:1686-1744`
    — the D6 derivation is chunk 3.
- **Storage intermediate-state honesty (recorded, benign)**: until
  chunk 2 lands, a moved habit reloads with `board` persisted
  (column exists since 0017; `UpsertHabit` writes it) but
  `clocks.board` reset to the epoch placeholder (CC-1's decode).
  Consequence: the local move survives restart; only the *stamp* is
  lost, which matters only for wire duels — and nothing consumes a
  board stamp on the wire before chunk 3 (D12). The undo watermark
  stays correct (both sides epoch after reload). No migration is
  snuck into chunk 1.

## 2. Command contract — decision table (DC-1)

| # | `changes.board` | Target board state | Habit state | Result |
|---|---|---|---|---|
| 1 | `None` | — | any | Untouched leg; no board stamp, no order change, single source flush (or `no_op()` if the whole mask is unchanged). |
| 2 | `Some(to)` | `to` absent from `app.boards` | any live | `Err(HabitBoardNotLive { habit, board })` before any plan exists (T-2). |
| 3 | `Some(to)` | `to.deleted` | any live | Same refusal (T-2). |
| 4 | `Some(to)` | `to` archived (not deleted) | any live | Same refusal (T-2). EC-1: unlike `live_board_of`'s commandability law, *placement onto* an archived board is refused — the UI lists live boards only (D10) and a habit on an archived board cannot receive company. |
| 5 | `Some(stored.board)` | live | any | No-op: `updated == stored` → zero actions, no clock churn (T-3; the unchanged-mask law extends to the board leg). |
| 6 | `Some(to)`, `to != stored.board` | live | any live | Move: `board = to`, `clocks.board = now`, `order = append_order_after(target live orders excluding the habit)`, `clocks.order = now`, flush source then target (T-1). |
| 7 | board leg + other legs (title, target, …) | live | any | One plan, one `UpsertHabit`, both flushes if moved, one journal entry, one undo step — atomicity is structural (the arm returns a single plan; T-4). |
| 8 | kiosk | — | — | Not an engine concept: the planner has no kiosk input and adds no refusal; the kiosk posture lives in the UI (D10: the editor is unmountable there today). No engine test. |
| 9 | move of a paused habit | live | `paused_until = Some(d)` | Allowed; the pause is date-based display/walk data, not placement: pause rides, both stamps apply (T-9). |
| 10 | move of a converted habit | live | `continued_from = Some(_)` | Allowed; the seam is conversion data, orthogonal to placement; rides untouched (T-10). |
| 11 | move of a habit with open tracking / time entries | live | — | Allowed; habit time entries fold board-agnostically (`merge.rs:1520-1585` reads no `habit.board`). No dedicated engine test (the property is chunk 3's fold law, already pinned there); the engine does nothing special. |
| 12 | `Some(to)` where `to` is live but the habit is tombstoned | — | `deleted` | Unreachable: `live_habit` (`:705`) refuses `UnknownHabit`-shaped dead rows before the mask is read. No new test (existing gate). |

Refusal naming: the dispatch's acceptance pins
`matches!(err, CommandError::HabitBoardNotLive { .. })` for both
archived and unknown targets — EC-1's single variant satisfies it.

## 3. Undo semantics (DC-2)

One `UpdateHabit` → one journal entry → one undo step. The entry
carries: `PreImage::Habit` whole-row snapshot (board + order + every
other field) and the `EntityStamps::Habit` watermark (whole clocks,
board stamp included).

- **Happy path (US-4/S2)**: undo synthesizes
  `UpdateHabit { board: Some(pre.board) }` plus the other changed
  legs; the planner re-runs the full DC-1 contract for the inverse —
  so the restore also stamps `clocks.board`/`clocks.order` and
  flushes both boards (target-first-now-source; the flush pair is
  symmetric, T-5 pins the restored board and order exactly).
  A board change between the move and the undo (a *second* move)
  advances `clocks.board` → the `check(UndoField::Board, …)`
  watermark fires `TargetNoLongerInvertible` (T-6).
- **Source board deleted between move and undo**: the inverse's
  synthesized `UpdateHabit` hits the DC-1 row-2/3/4 guard →
  `Err(HabitBoardNotLive)`; nothing applies (the planner errors
  before building any action). Decision: **no special casing** — the
  undo surfaces the typed refusal, same grammar as any refused
  command (T-7). This is honest: restoring onto a dead board would
  forge placement.
- **Target board deleted between move and undo**: the inverse moves
  back to the source board; the (dead) target is never addressed by
  the inverse mask, so the undo **succeeds**. The dead board's
  `board_flush` is not emitted for it — the flush pair is
  source(pre)+target(current), and at undo time the habit's current
  board IS the dead target, so its flush goes to a tombstoned board.
  Decision: allowed, deliberately — `board_flush` is a
  `FlushBoardAppData` op on a board id; tombstoned boards still hold
  section documents and the sync layers tolerate flushing them (the
  `SetBoardArchived`/`DeleteBoard` arms flush them the same way,
  `:2201+`, `:2478`). Pinned observationally by T-5 running against
  a deleted-target fixture variant? No — one behaviour one test, lowest
  layer: the dead-target flush tolerance is the `DeleteBoard` arm's
  existing contract; T-5 stays on live boards and a comment at the
  flush site names the dead-target case.
- **Habit tombstoned between move and undo**: existing
  `current.deleted` guard shape (the `InverseClass::MoveHabit`
  precedent at `:3137-3140`) — the UpdateHabit inverse's
  `app.habits.habits.get` + refusal path (`:3079-3082`) already
  refuses; no change, no new test.
- **Redo**: the redo of the undo is another `UpdateHabit` (the
  forward move's changeset is in the journal's redo leg); it
  re-hits the DC-1 contract. Nothing new.

## 4. Test catalogue (TDD order; the dispatch acceptance list is the floor)

House rules honoured throughout: typed assertions only
(`matches!`/structural), no text, no sleeps, clock discipline — the
stamps come from the planner's `now` input, so fixtures pass explicit
instants (`ts(100)`-style helpers already in the test modules) and
assert equality against those instants (single-read capture; no wall
clock anywhere).

Domain unit tests live beside the code (the command.rs test module
`~:12240+`; undo tests in `src/undo/tests.rs`; serde tests in
`habit.rs`'s test module — the legacy decode precedent at
`habit.rs:1573`).

TDD order (each step: red run observed, then green with the
implementation step, evidence in the commit body):

1. **T-8** `habit_clocks_board_decodes_default_absent_epoch`
   (`habit.rs` tests): a pre-change `HabitClocks` JSON payload
   without a `board` key decodes with `board == epoch`; a stamped
   payload round-trips. Red first (field does not exist), then the
   struct edit (edit sites 1-2) — this is the first green commit's
   foundation.
2. **T-8b** `habit_changes_board_is_plain_single_option_serde`
   (`messages.rs` tests, the `:1531` test's shape): absent → `None`,
   `{"board":"<uuid>"}` → `Some`, round-trip skips the key when
   `None`. Red first, then edit site 4 + the four compile carriers.
3. **T-2** `update_habit_board_refused_typed_when_target_not_live`
   (`command.rs` tests): three sub-cases — unknown id, deleted
   board, archived board — all `matches!(err,
   CommandError::HabitBoardNotLive { .. })`, and the assertion that
   NOTHING was planned is structural: the call returns `Err` (no
   plan exists to inspect). Red first (unknown variant), then edit
   sites 6+7's guard.
4. **T-1** `update_habit_board_change_stamps_both_clocks_and_flushes_both_boards`
   (exact-plan assertion): two live boards B1/B2, habit H on B1 with
   a sibling on each board; plan the move; assert the actions vector
   literally — `UpsertHabit` first, `board_flush(B1)` second,
   `board_flush(B2)` third (source-then-target order pinned);
   `updated.board == B2`; `updated.clocks.board == now`;
   `updated.clocks.order == now`; `updated.order ==
   append_order_after(sibling_B2.order)` — and the off-by-inclusion
   trap: H's own pre-move order is NOT the max input (give H the
   greatest order on B2's side by pre-seeding, or assert H's new
   order = sibling_B2.order + 1 with H's old order above it —
   fixture: H.order = 50 pre-move on B1, sibling on B2 order = 7 →
   new order must be 8, not 51). Red first, then the board leg +
   flush pair.
5. **T-3** `update_habit_same_board_plans_zero_actions`:
   `Some(stored.board)` → `plan.actions.is_empty()` (the `no_op`
   shape) and no clock changed. Red first only if the guard is
   missing; lands with step 4's commit.
6. **T-9** `update_habit_board_move_on_paused_habit_stamps_and_keeps_pause`
   (DC-1 row 9). Lands with step 4.
7. **T-10** `update_habit_board_move_rides_the_conversion_seam`
   (DC-1 row 10): `continued_from` unchanged, stamps applied. Lands
   with step 4.
8. **T-4** `update_habit_board_atomic_with_field_edits`: board +
   title in one mask → one plan, one journal entry,
   `PreImage::Habit` snapshot carries pre-board B1 and pre-order.
   Asserted at the journal-capture layer (`journaled_pre_images`,
   the `undo.rs:790-802` arm) — the lowest layer that owns the
   entry. Red first, lands with the undo commit.
9. **T-5** `undo_of_a_move_restores_board_and_order` (`undo/tests.rs`):
   full round trip — move, undo, habit back on B1 at the pre-move
   order, `clocks.board` re-stamped by the inverse's own planner run;
   the synthesized changeset's board leg inspected directly via the
   inverse planner (`changes.board == Some(pre.board)`).
10. **T-6** `undo_board_watermark_fires_when_board_clock_advanced`:
    after the move, a second `UpdateHabit` touching the board again
    → the first entry's undo refuses
    `matches!(err, CommandError::TargetNoLongerInvertible { field: UndoField::Board, .. })`.
11. **T-7** `undo_of_a_move_refuses_typed_when_source_board_deleted`
    (DC-2): move H B1→B2, delete B1, undo → `HabitBoardNotLive`,
    nothing applied.
12. **T-11** proptest
    `proptest_board_move_append_order_matches_fresh_append`
    (`command.rs` test module, `proptest` per AGENTS §5): random
    boards/habits/orders/interleaved reorders; property — after
    moving H to board B, `H.order` equals the order a fresh
    `CreateHabit` on B would mint at the same state (the append
    equivalence property). Kills the exclusion/`max`/`+1` mutants
    generically. Runs through the public planner (no internal
    seams).
13. **T-12** `move_then_undo_across_a_renumber_keeps_undo_exact`?
    No — cut. `MoveHabit` renumbering is the same-board reorder
    arm's law, already tested there; one behaviour one test lowest
    layer.

Not written (named so they are not "missing"): no snapshot test
(engine-level `AppState` snapshots add nothing the exact-plan
assertions lack — the plan vector IS the state delta); no kiosk test
(DC-1 row 8); no storage round-trip test (chunk 2 owns it — the
carriers only compile).

### Mutation boundary (taskboard-domain is mutation-tested)

New/changed pure decision points and the boundary test killing each:

| Decision point | Mutant class | Killed by |
|---|---|---|
| `h.id != *id` exclusion in the append filter | `!=`→`==` (off-by-inclusion) | T-1's exact order (8 vs 51) + T-11 |
| `append_order_after` over the filtered iterator | `max`→`min`, `+1`→`-1`, `map_or` arm flip | T-1 (exact value) + T-11 |
| `updated.board != to` change guard | `!=`→`==` | T-1 + T-3 (both directions) |
| `stored.board != updated.board` flush dedup guard | `!=`→`==`, deletion | T-1 (two flushes) + T-3 (one flush/no-op) |
| The `HabitBoardNotLive` guard arms (absent/deleted/archived) | arm deletion, condition flips | T-2 (three sub-cases) |
| `clocks.board = now` / `clocks.order = now` stamps | deletion, swap | T-1 (both asserted) — a skipped order stamp is exactly the silent-LWW-loss trap the review prompt names |
| `pre.board != current.board` inverse-synthesis guard | `!=`→`==` | T-5 (restores) + T-6-adjacent no-move undo test? — covered by T-5's round trip and the existing title-only undo tests (a false-true mutant would add `board: Some(_)` to every undo → the existing `update_habit_stamps_only_the_named_fields`-shaped undo tests in `undo/tests.rs` fail) |
| `check(UndoField::Board, \|c\| c.board)` getter | getter swap (`c.order` etc.) | T-6 (only the board clock advanced) |
| `HabitClocks::all`'s `board: now` | value mutation | T-8 round-trip + T-1 (`clocks.board == now`) |

Scoped mutants shard (stage 2, per the §13 pairing law — `--file`
with unanchored `--re`):

```
scripts/mutants-gate.sh --file crates/taskboard-domain/src/command.rs --re 'board'
scripts/mutants-gate.sh --file crates/taskboard-domain/src/undo.rs --re 'Board|board'
scripts/mutants-gate.sh --file crates/taskboard-domain/src/habit.rs --re 'board'
```

## 5. `scripts/mutation-accepted.txt` impact (DC-3 — operator carry)

Matching is byte-exact on `file:line:col: mutation` (verified:
`scripts/mutation-accepted-check.sh` compares survivor lines against
the list; the header says stale entries are reported informationally
and renumbering is editorial). Chunk 1 inserts lines BEFORE several
accepted entries, so they WILL report stale/moved after this chunk:

| Accepted entry | Why it shifts | Direction |
|---|---|---|
| `habit.rs:3269` (`nudge_day` guard) | the `board` slot (+doc) and `::all` line insert above it | +6 lines (stage 2 reports the exact count from its diff) |
| `command.rs:1279`, `command.rs:2381`, `command.rs:2395` | the new `CommandError::HabitBoardNotLive` variant inserts above them (variant block ~9 lines) | +N variant lines |
| `command.rs:3648` | variant insert **and** the arm's board leg + flush-pair insert above it | +N variant + +M arm lines |
| `undo.rs:3684`, `:3697` (×2), `:3844`, `:3845` (×2) | the inverse's board leg (~6 lines) inserts above them (all sit after `InverseClass::UpdateHabit` at `:3066-3125`) | +leg lines |

Unaffected: `merge.rs:196/2267`, `appdata.rs:2042` (chunk 1 touches
neither file), `undo.rs:343/1394/1518/1536` (all above `:3066`),
`journal.rs`/`messages.rs` (no entries).

**Rule for stage 2 (binding)**: never add, delete, or reword an
entry; `scripts/mutation-accepted.txt` is not edited in this chunk.
Stage 2 reports the exact post-diff line number of each of the 11
shifted entries (computable from the final diff) as an operator
carry; the operator renumbers editorially before the next full
mutants sweep. The scoped shards in §4 run against the shifted
files regardless — the checker reports the moved entries
informationally, which is expected mid-carry and must not be treated
as a failure.

## 6. UX journey plan impact (DC-4)

None. Chunk 1 is engine-internal: it implements the domain half of
UX plan §7's `UpdateHabit` delta (US-4/S1's dispatch, US-1/S4's
contract) but adds no user-visible verb, badge, view, or setting by
itself — the surfaces land in chunks 4/5. No census row (chunk 4),
no `ux-coverage.sh --gate` run for this plan (no journey row is
claimed by it), no goldens. The dispatch plan's chunk-1 row agrees
("US-4/S1 domain half, US-1/S4 command contract").

## 7. Commit structure (DC-5)

One or two commits, per the 2026-12-13 no-deliberately-red ruling:

1. `feat(domain): habit board move — clock slot, change leg, planner, undo` —
   everything (edits 1-9 + carriers + all tests), if the whole chunk
   lands as one green commit (preferred: the pieces are one
   behaviour).
2. Permissible split, only if stage 2 wants the serde foundation
   separately: `feat(domain): habit clocks board slot and changes leg`
   (edits 1-4 + carriers + T-8/T-8b, green) then the planner/undo
   commit (edits 6-9 + T-1..T-7, T-11, green). Both commits stand
   alone (compile + hooks + nextest -p taskboard-domain).

Red-run evidence (command + failing assertion summary) goes in the
body of the green commit that lands each test. Subject format
`<type>(<module>): …`; no `--no-verify`.

## 8. Risks

- **Archived-board field name** on `entities::Board` — verify at
  implementation time (`SetBoardArchived` at `command.rs:2201`
  implies it exists); if it turns out to be a status enum, the guard
  adapts, the refusal variant does not change.
- **The dead-target `board_flush` at undo** (§3) relies on the
  `DeleteBoard` arm's existing flush-a-tombstoned-board tolerance;
  stage 2 verifies by reading the flush consumer, and if it turns
  out NOT tolerated, the fix is skipping the dead board's flush in
  the inverse only — a named decision then, not a surprise.
- **`updated == *stored` equality now includes `clocks.board`** — a
  habit whose only change is `Some(to)` with `to == stored.board`
  stays a no-op (correct); a `Some(to)` different-board always
  escapes the equality (board field changed). No trap, but the
  review prompt's trap (a) checks exactly this.
- **Cross-crate carriers** (§0) touch `taskboard-app`'s CLI file;
  chunk 5 rebases on this branch's landing normally (the carrier is
  `board: None`, which chunk 5 replaces with the real `--board`
  routing).

## 9. Anchor verification record (re-verified at `6def4d20c`)

Dispatch-plan §2/§0 anchors — all hold at the cited lines:
`HabitClocks` `habit.rs:437-479`, `epoch_clock` `:482-484`,
`HabitClocks::all` `:490-504`, `Habit.board` `:517`, `Habit.order`
`:533`, `HabitState` `:721-741`, `append_order_after` `:818-820`;
`HabitChanges` `messages.rs:1090-1152` (ends with `continued_from`
at `:1151`, no `board`); `UpdateHabit` arm `command.rs:3373-3461`
(single `board_flush` at `:3461`, the no-op return `:3456-3460`);
`ScheduledDaysOnDailyHabit` gate `:3379-3386`, variant `:206`;
`live_board_of` `:648-655` (archived-commandable law verbatim);
`live_habit` `:705`; `board_flush` `:851-853`; `no_op` `:4709`;
`CreateHabit` append `:3338-3344`; planner tests `:12248/:12295/:12379`;
`InverseClass::UpdateHabit` `undo.rs:3066-3125` (the dispatch's
`:3066-3125` exact), `journal_board` `UpdateHabit` tag `:1023`
(match `:940-1034`), `EntityStamps::Habit` capture `:1187`,
`PauseHabit` NotUndoable fence `:846-860`, classifier `:1906`;
`PreImage::Habit` `journal.rs:178-181`, `UndoField`
`journal.rs:340-385` (the dispatch plan's §0 anchor record already
noted the variant-body addition; `UndoField` sits at `:340`, not in
undo.rs — this plan's §1.9b cites the true site);
`effective_clock_of` `merge.rs:1487-1500`; `repo.rs:933`;
`roundtrip.rs:1805`; `commands/habits.rs:763`;
`taskboard-state/tests/suite/habits.rs:494`; undo test literals
`src/undo/tests.rs:706/718` (update-syntax, compile-safe);
`messages.rs:1538` (update-syntax, compile-safe).

Moved since `ad913fa2`: **none materially** — `6def4d20c` only
recorded acceptance rulings in the two plan docs; every code anchor
lands on the same line as the dispatch plan's verification record.

## 10. Template deviation (recorded)

`.artifacts/templates/plan.md` does not exist in this worktree or in
the project root (only `dispatch-plan.md`, `mockup-sheet.html`,
`ux-journey-plan.md`, `stage-digests/`, `reviews/`). This plan
follows the house plan shape of the sibling
`2026-12-14-habit-target-board-reassign-plan.md` (header block,
decision sections, test catalogue, anchor record). Not a content
gap; a stale template pointer in the dispatch prompt.
