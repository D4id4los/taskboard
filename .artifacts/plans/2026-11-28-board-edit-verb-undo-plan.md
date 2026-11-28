# [Plan] Chunk 1 — mechanical board-edit verb inverses (`feat/board-edit-verb-undo`)

- **Date**: 2026-11-28
- **Kind**: TDD-first implementation plan — reclassify `RenameBoard`,
  `SetBoardColor`, `SetBoardArchived` from
  `NotUndoable(BoardCeremony)` to the `journaled_pre_images` arm with
  three same-verb inverse-synthesis rows and watermark passthrough.
- **Origin** (normative): design report
  `.artifacts/reports/2026-11-28-board-verb-undo-wave1-design-report.md`
  §1/§2.1/§3; dispatch plan
  `.artifacts/plans/2026-11-28-board-verb-undo-wave1-dispatch-plan.md`
  §1/§2; UX journey plan
  `.artifacts/plans/2026-11-28-board-verb-undo-wave1-ux-journey-plan.md`
  (US-1, W-3/W-4 — no wiring change lands here; the toast rows are
  already generic `UndoView` output).
- **Non-goals** (dispatch §2): no `DeleteBoard`, no captions/UI, no
  CLI changes, no reason-enum change (`BoardCeremony` stays live for
  the six remaining fenced verbs).

## 1. Current state (verified by symbol, `origin/main` @ `4551381d`)

- Classification, `crates/taskboard-domain/src/undo.rs`
  `record_entry`: `RenameBoard | SetBoardColor | SetBoardArchived`
  sit in the board arm mapping to
  `UndoFacts::NotUndoable(NotUndoableReason::BoardCeremony)`.
- Lockstep, same file `command_class`: the same three verbs sit in
  the big `Err(CommandError::TargetNotUndoable(BoardCeremony))` arm.
- The arm-agnostic capture (`journaled_pre_images`) already yields
  `PreImage::Board { id, before }` for every
  `PersistenceAction::UpsertBoard` row, and `watermark_of` already
  records `EntityStamps::Board(board.clocks)` — the machinery wave 1
  reuses needs **zero** new capture/watermark code.
- The handlers (`crates/taskboard-domain/src/command.rs`, board-edit
  arms): single-field stamp (`clocks.<field>`/`authors.<field>`) +
  one `UpsertBoard` + one `enqueue(LocalOp::UpdateBoard)`; accepted
  no-op when unchanged (plans zero actions → nothing journaled —
  consistent with the existing capture).
- Redo re-plans the stored verb verbatim through `plan_command`
  (`plan_redo_of_entry`) — works mechanically for these three once
  classified.

## 2. Decisions (each: settled, with reason)

- **D1 — three `InverseClass` variants, not one combined.**
  `RenameBoard`, `SetBoardColor`, `SetBoardArchived` become three
  distinct classes; each synthesis row checks exactly its own field
  clock (the D7 checked-scope law) and synthesizes its own same-verb
  inverse. One shared "BoardEdit" class would need a per-verb field
  switch inside the row — a table hiding inside a row. Three rows
  mirror the `RenameStack`/`MoveStack` precedent verbatim.
- **D2 — inverse shape**: same verb, pre-image value:
  - `RenameBoard { board: pre.id, title: pre.title.clone() }`
  - `SetBoardColor { board: pre.id, color: pre.color.clone() }`
  - `SetBoardArchived { board: pre.id, archived: pre.archived }`
  The inverse re-plans through the normal handler, so it stamps a
  **fresh** field clock (the D-U2 new-edit law) — the pre-image's
  *value* is restored verbatim, never its clock. The design's "the
  inverse carries the pre-image's own clocks" phrase refers to the
  watermark check input (the recorded stamp), which the passthrough
  already provides.
- **D3 — watermark check placement**: inside each synthesis row,
  before the inverse is returned (exactly the `RenameStack` row
  shape): the entity must exist, the watermark must carry
  `EntityStamps::Board`, and `current.clocks.<field> ==
  recorded.<field>`; else
  `CommandError::TargetNoLongerInvertible { entity, field }` with
  `UndoField::Title` / `UndoField::Color` / `UndoField::Archived`
  respectively (all three `UndoField` variants exist).
- **D4 — watermark passthrough**: no code. `watermark_of` already
  keys `JournalEntity::Board` from the `UpsertBoard` action; the
  classification move alone wires it.
- **D5 — legacy persisted entries**: never migrated (the
  `RestoreClass`/`HabitSurface` retirement law). An old entry that
  recorded `NotUndoable(BoardCeremony)` for these verbs decodes
  unchanged and keeps refusing — undo target resolution reads the
  entry's *stored* facts (`if let UndoFacts::NotUndoable(reason) =
  target.facts`), not a fresh classification. Pinned by a
  hand-built-entry test (see T6).
- **D6 — re-pins, never weakenings**:
  - `board_ceremony_commands_never_journal_pre_images`
    (`crates/taskboard-domain/src/undo/tests.rs`): drop
    `RenameBoard`/`SetBoardColor`/`SetBoardArchived` from the
    ceremony list; `UnbindBoard` and `ReconcileByTitle` keep their
    assertions verbatim. (The dispatch text's "remaining six" counts
    the fenced classifier verbs; the test itself constructs five,
    three of which leave. The two remaining assertions stay
    byte-identical.)
  - `scoped_undo_on_a_not_undoable_head_still_names_the_reason`:
    fixture verb swaps `RenameBoard` → `ResetBoard`; assertion shape
    unchanged. The fixture gains a task before the reset so
    `ResetBoard` plans a real (non-empty) ceremony batch and
    journals the head — an empty-board reset is an accepted no-op
    and would journal nothing.
  - ADR-0019 discriminator tests
    (`crates/taskboard-app/src/commands/mod.rs`,
    `the_not_undoable_reason_kinds_are_the_adr_0019_discriminators`,
    `the_detail_carrying_variants_keep_their_detail`): must pass
    **unchanged** — `BoardCeremony` stays a live variant and its
    `"board-ceremony"` kebab discriminator is untouched.
- **D7 — no wildcard in either exhaustive match**; both matches
  change in the **same commit** (the lockstep law).

## 3. Exact code deltas (one commit each where noted)

### 3.1 Classification + lockstep (one commit, both matches)

`crates/taskboard-domain/src/undo.rs`:

- `record_entry`: move the three verbs out of the board-ceremony arm
  into a new arm appended to the journaled-pre-images side, with the
  design-§2.1 comment (single-field stamp; the arm-agnostic capture
  yields `PreImage::Board`; same-verb inverse). The ceremony arm
  keeps `CreateBoard | BindBoard | RebindBoard | DeleteBoard |
  ResetBoard | UnbindBoard | ReconcileByTitle`.
- `command_class`: move the three verbs out of the big refusal arm
  into three rows
  (`Ok(InverseClass::RenameBoard)` / `::SetBoardColor` /
  `::SetBoardArchived`); the refusal arm keeps the other seven
  fenced verbs plus the engine-routed arms verbatim.

### 3.2 `InverseClass` variants + synthesis rows (one commit)

- Add three variants with one-line doc comments (the catalogue's
  table style) near the `RenameStack`/`MoveStack` rows.
- Add three synthesis arms in `synthesize_undo`, each a verbatim
  shape-copy of the `InverseClass::RenameStack` row with:
  - the pre-image lookup over `PreImage::Board { before: Some }`,
  - the entity `JournalEntity::Board(pre.id)`,
  - the stamp match `EntityStamps::Board(clocks)`,
  - the single field-clock comparison per D3,
  - the same-verb inverse per D2.
- `UndoWatermark`/`journal.rs`: **no change** (D4).

## 4. TDD test catalogue (red→green per test)

All in `crates/taskboard-domain/src/undo/tests.rs` unless noted.
Harness conventions: `Harness` (pure, stepping clock), typed-outcome
assertions only, no sleeps, no text assertions.

| # | Test | Asserts (typed) |
|---|---|---|
| T1 | `undo_of_rename_board_restores_title_and_clocks` | rename → undo → board title equals pre-value; the field clock re-stamped fresh (≠ the verb's stamp, the D-U2 law) while every other board field/clock byte-equal to pre-state |
| T2 | `undo_of_set_board_color_restores_color` | recolor → undo → color equals pre-value; other clocks untouched |
| T3 | `undo_of_set_board_archived_restores_flag` | archive → undo → `archived == false`; other clocks untouched |
| T4 | `board_edit_undo_refuses_on_newer_foreign_write` | rename → direct third-party `disk` mutation of the board's `clocks.title` → `sync()` → undo → `Err(TargetNoLongerInvertible { entity: JournalEntity::Board, field: UndoField::Title })`, state unchanged. (One per field would duplicate the row shape; the title row exercises the shared shape — the other two rows' checks are the same three lines over different fields, covered by T2/T3's happy paths and the row-by-row code review.) |
| T5 | `board_edit_undo_redo_round_trip_restores_the_edit` | rename → undo (pre-value) → redo (the edit back, fresh clock) → title equals the edited value; outcome `Redone` |
| T6 | `legacy_ceremony_entry_for_a_board_edit_still_refuses` | hand-build a `JournalEntry` for `RenameBoard` with `facts: UndoFacts::NotUndoable(BoardCeremony)` appended to `h.journal` (+ `sync()`), undo → `Err(TargetNotUndoable(BoardCeremony))` — the no-migration law (D5) |
| T7 | re-pin `board_ceremony_commands_never_journal_pre_images` | ceremony list shrunk to `UnbindBoard`/`ReconcileByTitle`; assertions verbatim |
| T8 | re-pin `scoped_undo_on_a_not_undoable_head_still_names_the_reason` | fixture `ResetBoard` (after seeding a task); assertion unchanged |
| T9 | ADR-0019 discriminator tests (app crate) | pass unchanged (no edit) |

Commit order (each standalone): re-pins T7/T8 + classification/lockstep
(3.1) together — the re-pins go red against the old fence and green
with the move; then synthesis rows (3.2) with T1–T6 red→green; T9
runs in the fast gate untouched.

## 5. Gates

- Targeted dev loop through `scripts/memory-gate.sh cargo nextest run
  -p taskboard-domain` (never bare cargo).
- Fast gate at the end, background + poll:
  `scripts/run-quality-gates.sh cargo nextest run --workspace`;
  flock deferral per the long-command discipline (commit first,
  report the holder).
- UX self-check: `scripts/ux-coverage.sh
  .artifacts/plans/2026-11-28-board-verb-undo-wave1-ux-journey-plan.md
  --gate` — W-3/W-4 journey tests land in chunk 3; MISSING rows there
  are expected for this chunk (dispatch §1 coverage column).
- The dispatcher owns the full AGENTS §10 suite and coverage.

## 6. Risks

- The legacy-compat test (T6) depends on `UndoView`/head resolution
  tolerating a hand-built entry — construction follows the
  pre-#1520 legacy-entry test's precedent (`us3_legacy_row_preimage_still_undoes`),
  which hand-builds entries the same way.
- `ResetBoard` fixture (T8) must actually journal (seed a task first);
  an empty-board reset no-ops and would leave no head to check.
- Redo of a board edit crosses the push boundary (the inverse/redo
  enqueues `UpdateBoard` → `MarkJournalPushed` flip) — existing
  generic machinery, exercised by T5 incidentally.
