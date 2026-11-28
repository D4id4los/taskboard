# [Plan] Chunk 2 — DeleteBoard recovery (`feat/board-delete-undo-recovery`)

- **Date**: 2026-11-29
- **Kind**: TDD-first implementation plan — reclassify `DeleteBoard`
  from `NotUndoable(BoardCeremony)` to the `journaled_pre_images` arm
  with the composite subtree-restore inverse, the pre-push op
  retraction + flush re-queue (OD-2), the post-push unbound posture
  with a typed receipt fact (OD-1), and the redo confirm re-arm (OD-3,
  as ruled).
- **Origin** (normative): design report
  `.artifacts/reports/2026-11-28-board-verb-undo-wave1-design-report.md`
  §1/§2.2/§3/§4 OD-1..OD-3; dispatch plan
  `.artifacts/plans/2026-11-28-board-verb-undo-wave1-dispatch-plan.md`
  §1/§3; precedents: state-restore-family plan D-3/D-5 (the #900
  verbatim rule-resurrect, action-level append), state-restore-stack
  plan D-3.2 (the `DeletedStack` composite), chunk-1 plan (conventions:
  three per-verb `InverseClass` rows; undo restores the pre-image
  VALUE, the handler stamps a fresh clock).
- **Non-goals** (dispatch §3): no remote resurrection (#1618), no new
  `PreImage` variant, no new `StateCommand`, no retention knob, no
  caption/UI changes (chunk 3), no change to the FORWARD ceremony's
  confirm.
- **Chunk 1 landed** (`origin/main` @ `a73a6298`, PR #1623): the three
  mechanical verbs are journal-invertible; this chunk owns the same
  two match arms again (merge-order aware).

## 1. Current state (verified by symbol, `origin/main` @ `a73a6298`)

- Classification, `crates/taskboard-domain/src/undo.rs` `record_entry`:
  `DeleteBoard` sits in the board-ceremony arm
  (`CreateBoard | BindBoard | RebindBoard | DeleteBoard | ResetBoard |
  UnbindBoard | ReconcileByTitle` → `NotUndoable(BoardCeremony)`).
  Lockstep `command_class`: same arm in the big refusal match.
- The forward handler (`command.rs` `StateCommand::DeleteBoard`):
  tombstones the board (binding kept, R9c), cascades tombstones over
  live stacks / their live tasks / the board's live labels, fires
  `task_rule_deletes` per task (`DeleteReminderRule` rows — captured
  as `PreImage::ReminderRule` by the arm-agnostic capture since
  #900), `FailOp`s every queued op addressing the board or its
  children, and enqueues exactly ONE wire intent:
  `LocalOp::DeleteBoard(board_id)`.
- The arm-agnostic capture (`journaled_pre_images`) already yields
  `PreImage::Board/Stack/Task/Label { before: Some(pre-row) }` for
  every cascade tombstone and `PreImage::ReminderRule` for every rule
  delete — **zero new capture code**. `watermark_of` already keys
  `EntityStamps::Board/Stack/Task/Label` from the same upserts —
  **zero new watermark code**.
- `plan_undo` (undo.rs ~1180-1345): synthesize → per-inverse
  catalogue planning → **5b the #900 rule-resurrect append (after the
  inverse batch — the tasks-restore-first ordering already holds)** →
  the D-U2 pushed-edit rule (`!entry.pushed`: drop ALL `EnqueueOp`
  actions, `FailOp` the entry's own ops) → the `MoveJournalHead`
  tail. Outcome: `CommandOutcome::Undone { entry }`.
- The restore verbs exist and are battle-tested: `RestoreStack { id }`
  / `RestoreTask { id, resurrect }` / `RestoreLabel { id }` — each
  with the three-case planner (pending delete op retraction / pushed
  re-POST enqueue / local resurrect). **There is no `RestoreBoard`
  verb** (board restore is not a user intent — see D3).
- Push side (`push_exec/execute.rs` `DeleteBoard` arm): Deck REST
  `DELETE /boards/<id>` against the binding; R9c — the push clears the
  board binding. No undelete exists server-side.
- The confirm ceremony lives **app-side only**
  (`crates/taskboard-app/src/commands/boards.rs` `destruct_on`:
  `read_scope` + `CommandError::ConfirmationRequired` without
  `--confirm`). The domain engine has no consent machinery; redo
  (`plan_redo` → `plan_redo_of_entry`) replans the stored forward
  intent directly with no gate.

## 2. Decisions (each: settled, with reason)

### D1 — Classification: `DeleteBoard` joins `journaled_pre_images`

Both exhaustive matches change in the **same commit** (the lockstep
law; no wildcards). `record_entry`: `DeleteBoard` moves out of the
ceremony arm into its own arm (with the design-§2.2 comment) mapping
to `journaled_pre_images(app, actions)` — the capture needs the
cascade's full subtree pre-state, which it gets mechanically. The
ceremony arm keeps the other six. `command_class`: `DeleteBoard` moves
out of the refusal arm to `Ok(InverseClass::DeletedBoard)` (D2). No
reason-enum change; `BoardCeremony` stays live.

*Re-pin note (deviation from the dispatch text, recorded)*: the
dispatch said the ceremony-fence test list "loses `DeleteBoard`" —
verified against `a73a6298`: **`DeleteBoard` is already absent from
`board_ceremony_commands_never_journal_pre_images`** (chunk 1 shrank
the list to `[UnbindBoard, ReconcileByTitle]`; the pre-chunk-1 list
never contained `DeleteBoard` either — the design §1.2 enumeration was
of classifier arms, not of that test's fixture). The re-pin work is
therefore: both fence tests (`board_ceremony_commands_never_journal_pre_images`,
`ceremony_and_surface_fences_hold`) pass **unchanged**, and the s9
snapshot family re-pins (D9).

### D2 — The composite inverse: `InverseClass::DeletedBoard`

The `DeletedStack` composite (D-3.2) generalized to board scale, one
new synthesis arm:

1. **All-or-nothing watermark check, zero actions on refusal** (the
   stage-3 trap (a)): the board row must exist, still be tombstoned,
   `clocks.deleted ==` the recorded `EntityStamps::Board` stamp; every
   pre-image stack / task / label likewise (presence + `deleted` +
   `clocks.deleted` stamp match, the `DeletedStack` walk verbatim).
   Any divergence → `CommandError::TargetNoLongerInvertible { entity,
   field: UndoField::Deleted }` — whole-line refuse, field-named.
   Rules are NOT watermark-checked (D19: rule rows carry no clock
   stamps; the resurrect's guard is the owning task's watermark).
2. **Synthesized inverses, in pre-image order**: N ×
   `RestoreStack { id }`, then N × `RestoreTask { id, resurrect:
   pre }`, then N × `RestoreLabel { id }` — existing verbs planned
   through the ordinary catalogue, exactly the `DeletedStack` shape.
   No `RestoreStack`-style occupancy guard applies (nothing was
   deleted *under* the board since; the watermark check is the
   atomicity). The board row itself is **not** a synthesized command
   (D3).
3. **Board restore rides action-level**, appended as the **first**
   action of the undo batch (before the inverse-planning loop's
   output): `PersistenceAction::UpsertBoard(restored)` where
   `restored` = the `PreImage::Board { before: Some(row) }` payload
   **verbatim** (the D-3 no-re-stamp law: pre-delete values, pre
   clocks, `deleted: false` — the restore is an un-tombstone, never a
   re-creation, so there is nothing to occupy). Precedent: the #900
   rule-resurrect is action-level because no surface verb exists;
   likewise no `RestoreBoard` verb exists and the design names none.
   Prepending first is load-bearing at apply: the stack/task/label
   restores' own planners do not consult the board, but the applied
   batch must never observably hold live children of a tombstoned
   board mid-batch.
4. **Binding posture** (OD-1): `!entry.pushed` → the pre-image binding
   is kept verbatim (the remote never heard the delete; R9c kept the
   binding). `entry.pushed` → `restored.remote = None` — the board
   comes back **unbound** (a local-only board; the remote board is
   gone server-side). Children keep their verbatim (stale) remote
   refs — they are inert under an unbound board (the push pipeline
   never materializes ops for an unbound board) and the existing
   bind ceremony wipes descendant refs on re-bind.
5. **Rule resurrects need no new code**: `plan_undo`'s 5b block fires
   for every `PreImage::ReminderRule { before: Some }` of any
   `PreImages` entry — skip-not-refuse idempotency and the verbatim
   payload included. Placement after the inverse batch means the task
   restores land first — the load-bearing #900 guard ordering (the
   resurrect's divergence guard is the owning task's watermark, and
   the task is live again by then). Verified, not modified.

### D3 — Why the board row is action-level, recorded

`RestoreStack`/`RestoreTask`/`RestoreLabel` exist as verbs because a
user-facing recovery surface exists for them; a board restore has no
surface verb and must not gain one in this wave ("no new
StateCommand"). The rule-resurrect precedent (restore-family D-3:
"resurrection is not a user intent, so it is not a StateCommand; it
rides the one journal entry whose facts recorded the deletes")
applies verbatim. The appended upsert sits inside the same
`MoveJournalHead`-guarded batch — one undo, one head move,
all-or-nothing at the apply layer.

### D4 — Push boundary (OD-2), inside `plan_undo`

The generic D-U2 retraction and the composite interact; the
DeleteBoard-specific post-processing runs **after** the existing
retraction block, keyed on `entry.command`:

- **Pre-push** (`!entry.pushed`): the existing retraction already (i)
  drops every `EnqueueOp` the restore verbs planned (their case-2
  re-POST enqueues — cancelled child ops stay cancelled, OD-2: they
  are subsumed by the flush, never resurrected) and (ii) `FailOp`s
  the entry's own ops — exactly the queued
  `LocalOp::DeleteBoard(board)`. The forward delete's `FailOp`s on
  the child ops are history; the undo never resurrects them. After
  the retraction, append **one** `enqueue(LocalOp::FlushBoardAppData(
  board))` — the OD-2 re-queue that repushes the restored subtree as
  one board-scoped batch. It is appended after the retraction block
  so the blanket enqueue-drop cannot eat it.
- **Post-push** (`entry.pushed`): no retraction runs (the entry's ops
  were delivered). The restore verbs' case-2 enqueues
  (`CreateStack`/`CreateTask`/`CreateLabel`, plus any
  `FlushBoardAppData`) ARE board-scoped remote ops pointing at a
  deleted remote board — the unbound posture must plan **zero** of
  them (stage-3 trap (c)). The batch is filtered: every `EnqueueOp`
  whose op is board-scoped (`UpdateBoard`/`DeleteBoard`/
  `FlushBoardAppData` naming the board; `CreateStack`/`RenameStack`/
  `MoveStack`/`DeleteStack`/`CreateLabel`/`UpdateLabel`/`DeleteLabel`
  naming the board's rows; `CreateTask`/`UpdateTask`/`MoveTask`/
  `DeleteTask`/`AssignLabel`/`UnassignLabel`/`UpdateAppData` — task
  ops keep **only** the `UpdateAppData` legs) is dropped;
  `UpdateAppData` triggers for the restored rules **survive** — the
  document lane is the rules' only remote leg and the resurrect's own
  pushed-entry law ("a pushed entry's flush restores the document")
  must keep holding. No flush is re-queued: an unbound board has no
  board-scoped push group until a re-bind.
- **Idempotency**: re-running the composite (undo-of-undo's redo path
  re-tombstones; a repeated undo refuses on the watermark once the
  rows are live) — no new semantics.

### D5 — The typed receipt fact (OD-1)

New serde-additive `CommandOutcome` variant:

```rust
UndoneBoardRestored { entry: JournalId, board: BoardId, bound: bool },
```

- `entry` = the undone journal entry (the `Undone { entry }` parity),
  `board` = the restored board, `bound` = `restored.remote.is_some()`
  — the typed unbound fact is `bound: false` (OD-1's "the receipt
  names this typed fact"). Chunk 3 renders it; the CLI undo receipt
  arm is updated mechanically (typed match arm, no copy change).
- `plan_undo` returns it **only** when the head's command is
  `DeleteBoard`; every other undo keeps `Undone { entry }`.
- `plan_undo_to`'s final-entry tracking (`if let
  CommandOutcome::Undone { entry } = plan.outcome`) gains the variant
  as an `|` pattern — the walk's receipt law (names the final entry)
  is preserved when a delete leg sits mid-walk.
- Serde: `CommandOutcome` is serde-pinned by the #993 round-trip +
  hand-written-literal tests; the new variant is additive (externally
  tagged, field keys as declared) and gets its own round-trip +
  literal pin rows in the same tests (the house additive pattern).
  No existing pin is weakened.

### D6 — Redo re-arm (OD-3, as ruled)

The engine-leg mechanics, entirely inside the domain:

- **Consent carrier**: the three engine-routed redo commands gain a
  consent flag — `Redo { consent: bool }`, `RedoOnBoard { board,
  consent: bool }`, `RedoTo { target, consent: bool }` (serde
  `#[serde(default)]` on the field). **Deviation recorded**: the
  dispatch says "no new StateCommand" — these are *amendments* to the
  three existing never-persisted engine-routed variants (an undo/redo
  command is never journaled as an entry, so the persisted-journal
  serde shape is untouched), not new commands. The alternative — a
  new variant — is exactly what the non-goal bans; a consent-less
  carrier does not exist, and OD-3 requires the confirm exit to
  re-plan the *stored* intent through `plan_redo_of_entry` so the
  redo branch is adopted (a fresh forward `DeleteBoard` would fork
  the line and leave the redo pointer unmoved, contradicting the
  ruling). All existing dispatch sites (router, CLI, tests — ~80
  mechanical sites) pass `consent: false`; chunk 3 wires the strip's
  confirm exit to `consent: true`.
- **The gate**: `plan_redo_of_entry` gains a `consent: bool`
  parameter. When the target's stored command is `DeleteBoard` and
  `!consent`, return a typed refusal BEFORE any planning:

  ```rust
  RedoConfirmationRequired { entry: JournalId, stacks: usize,
      tasks: usize, labels: usize, pending_ops: usize, bound: bool }
  ```

  (new `CommandError` variant — deviation recorded: the design's "no
  new error variant" sentence scopes the *undo guards*; OD-3's re-arm
  is a new consent gate and needs a typed carrier naming the strip's
  scope facts. The field set mirrors the app's `read_scope`/
  `ConfirmationRequired` facts minus the verb string — typed, no
  text.) The scope counts are computed from `app` + `outbox` with the
  same filters the forward ceremony's pre-count uses (live stacks of
  the board; live tasks in those stacks; the board's live labels;
  queued ops addressing the board or its children — the delete
  handler's own doomed-op match; `bound = board.remote.is_some()`).
- **Both exits**:
  - *Cancel* — nothing is dispatched: the refusal is a pure planning
    error, the head never moves, the redo entry stays on the stack
    (the pointer advances only on committed commands — the design
    §2.2 justification, verbatim). Repeatable: a later `Redo`
    re-arms again.
  - *Confirm* — `Redo { consent: true }`: `plan_redo_of_entry`
    replans the stored `DeleteBoard` through the ordinary catalogue
    (fresh tombstone clocks — the cascade re-runs exactly as the
    forward verb, D-U2), the enqueues flip the target `pushed`
    (existing law), `MoveJournalHead(Some(target.id))` adopts the
    redo branch — the pointer advances onto the original entry. The
    FORWARD ceremony's confirm is untouched (app-side gate on the
    forward verb, unchanged).
- `plan_redo_to` threads its own consent field into the walk; a
  delete entry mid-walk re-arms the same way (the picker is an offer
  surface, not a consent surface — OD-3's last paragraph).
- **Second-undo honesty**: after the confirm-redo, the entry's stored
  watermark carries the FIRST delete's stamps while the state carries
  the redo's fresh ones — a subsequent undo refuses
  `TargetNoLongerInvertible` (the existing redo-does-not-re-record
  law shared by every verb; not special-cased here).

### D7 — Watermark passthrough: no code

`watermark_of` already records `EntityStamps::Board/Stack/Task/Label`
from the cascade's own upsert rows; the classification move alone
wires the entry's watermark. The guard set is D2's walk.

### D8 — Legacy persisted entries: no migration

An old entry recorded as `NotUndoable(BoardCeremony)` for
`DeleteBoard` decodes unchanged and keeps refusing — undo target
resolution reads the entry's *stored* facts, not a fresh
classification (the chunk-1 D5 law verbatim). Pinned by a
hand-built-entry test (T6).

### D9 — Snapshot re-pin

`s9_persisted_state.snap` / `s9_published_tail.snap`
(`crates/taskboard-state/tests/snapshots/`) is the only snapshot
corpus whose scenario dispatches `DeleteBoard` (verified by grep:
`s9`'s scenario at `snapshots.rs:932`; the dispatch text's "s8/s32b"
was chunk 1's set — chunk 2's set is s9/s31, which s9's scenario
snaps together). The journal entry's `facts` field flips from
`NotUndoable(BoardCeremony)` to the `PreImages` shape. Re-pin with
`INSTA_UPDATE`-style regeneration for **only** the failing s9/s31
snap files, diff reviewed by hand (facts shape + nothing else). No
snapshot is deleted or renamed.

## 3. Exact code deltas (one commit each where noted)

### 3.1 Classification + lockstep (one commit, both matches in the same commit)

`crates/taskboard-domain/src/undo.rs`: move `DeleteBoard` out of the
ceremony arm into a `journaled_pre_images` arm (design-§2.2 comment);
`command_class`: `DeleteBoard` → `Ok(InverseClass::DeletedBoard)`; the
refusal arm keeps the other six ceremonies. `touched_board`: unchanged
(`DeleteBoard { board }` already tags `Some(board)`).

### 3.2 `InverseClass::DeletedBoard` + synthesis row + `plan_undo` composite legs (one commit)

- `InverseClass::DeletedBoard` variant with a doc comment (the
  catalogue's table style) beside `DeletedStack`.
- The synthesis arm (D2.1/D2.2): all-or-nothing watermark walk over
  board + stacks + tasks + labels, then the `RestoreStack`/`RestoreTask`
  /`RestoreLabel` inverse list in pre-image order.
- `plan_undo`: the board-restore pre-block (D2.3/D2.4 — first action),
  the pushed-batch enqueue filter (D4 post-push leg), the pre-push
  flush re-queue (D4 pre-push leg), and the receipt variant (D5) with
  the `plan_undo_to` `|` pattern.

### 3.3 The redo re-arm (one commit)

- `messages.rs`: `Redo { consent: bool }` / `RedoOnBoard { board,
  consent }` / `RedoTo { target, consent }` with `#[serde(default)]`.
- `command.rs`: `CommandError::RedoConfirmationRequired { .. }`
  (thiserror variant, typed payload).
- `undo.rs`: `plan_redo_of_entry` consent gate + the scope-fact
  counter; `plan_redo`/`plan_redo_to` thread consent; the
  engine-routed match arms in `plan_journaled_command` pass the field
  through; `command_label`/`command_payload` arms keep matching
  (`{ .. }` patterns).
- Mechanical `consent: false` sweep: `router.rs` (2), app
  `commands/tasks.rs` (1), domain tests (~30), state suite + snapshots
  (~12), ui-slint journeys (4) — constructor and pattern sites.

### 3.4 CLI receipt arm + compile fixes (same commit as 3.3 or 3.2 as compilation demands)

`crates/taskboard-app/src/commands/tasks.rs`: the undo receipt match
gains the `UndoneBoardRestored` arm (typed passthrough, no copy
change — chunk 3 owns captions). Any exhaustive `CommandOutcome`
match elsewhere gains the arm mechanically.

### 3.5 Commit order (each standalone, rebase-merge hygiene)

1. `test(undo): re-pin the delete-board ceremony fences for the recovery reclassification (#357)` —
   nothing to change in the fence tests (D1 deviation note); commit
   carries the s9/s31 snapshot re-pins? No — snapshots go red only
   with 3.1. Order: 3.1 (classification) + s9 snapshot re-pins + the
   new negative-guard tests that go red against the fence → green
   with the move (T4 refusal shape needs 3.2; split: commit 1 = 3.1 +
   snapshot re-pin + T6 legacy test (red→green within the commit —
   it is green the moment facts decode, i.e. immediately: the legacy
   test hand-builds old-shape facts and passes before AND after; it
   lands with 3.1 as the fence's new pin)). Commit 2 = 3.2 + T1/T2/T4
   red→green. Commit 3 = 3.3 + T3 red→green + the consent sweep.
   Commit 4 = T5 proptest + any leftover compile fixups folded into
   their owners. Final commit sequence verified standalone (`cargo
   nextest -p taskboard-domain` per commit through the memory gate).

## 4. TDD test catalogue (red→green per named test)

All in `crates/taskboard-domain/src/undo/tests.rs` unless noted.
Harness conventions: `Harness` (pure, ticking clock, `sync()` after
direct disk mutations), typed-outcome assertions only, no sleeps, no
text assertions. The `DeletedStack` composite tests are the shape
precedent; the pushed-entry tests flip `entry.pushed = true`
directly (undo/tests.rs:1919 precedent).

| # | Test | Asserts (typed) |
|---|---|---|
| T1 | `undo_of_delete_board_restores_subtree_pre_push` | board + 1 stack + 2 tasks + 1 label + 1 rule on a **bound** board; delete; undo → board/stacks/tasks/labels live with pre-delete values and pre clocks (the D-3 no-re-stamp law: whole-row equality vs the pre snapshot for every restored row), rule resurrected verbatim; board binding KEPT (`bound: true` receipt `UndoneBoardRestored`); outbox: the `DeleteBoard` op retracted (gone), exactly ONE `FlushBoardAppData(board)` queued, no `CreateTask`/`CreateStack`/`CreateLabel` op anywhere (OD-2: cancelled child ops stay cancelled) |
| T2 | `undo_of_pushed_delete_board_restores_unbound` | same seed, bound; delete; flip `entry.pushed = true` (the :1919 precedent) + fail the entry's op in the outbox fixture; undo → board `remote == None` (unbound), subtree live with pre values, receipt `bound: false`; batch has **zero** board-scoped `EnqueueOp`s (structurally: no op naming the board or its stacks/tasks/labels except `UpdateAppData` legs for the rules) — trap (c) pinned structurally |
| T3 | `redo_of_undone_delete_board_re_arms_the_confirm` | delete → undo; `Redo { consent: false }` → `Err(RedoConfirmationRequired { entry, stacks: 1, tasks: 2, labels: 1, pending_ops: 0, bound: true })`, board still live, head unmoved (the cancel exit: nothing dispatched, entry on the stack); `Redo { consent: true }` → board tombstoned again with a FRESH `clocks.deleted` (the cascade re-ran), receipt `Redone { entry }`, head == the delete entry (the pointer advanced / branch adopted) |
| T4 | `delete_board_undo_refuses_on_newer_foreign_board_write` | delete → direct `disk` mutation of the board's `clocks.deleted` → `sync()` → undo → `Err(TargetNoLongerInvertible { entity: JournalEntity::Board, field: UndoField::Deleted })`, state unchanged (whole-row asserts) |
| T5 | proptest `delete_board_undo_redo_round_trip_restores_the_subtree` | strategies: `n_stacks in 1..=3`, `n_tasks in 0..=4` (per-stack), `labels in 0..=2`, `bound in bool`; delete → undo → every restored row whole-row-equal to its pre snapshot + rule set equal + board equal → `Redo { consent: true }` → every row tombstoned with fresh stamps and values equal to the post-delete state's values (the refreshed tombstone clocks excluded — the P2 precedent's exclusion, sharpened) |
| T6 | `legacy_ceremony_entry_for_delete_board_still_refuses` | hand-build a `JournalEntry` for `DeleteBoard` with `facts: UndoFacts::NotUndoable(BoardCeremony)` appended to `h.journal` (+ `sync()`); undo → `Err(TargetNotUndoable(BoardCeremony))` — the no-migration law (D8); construction follows the chunk-1 T6 / `us3_legacy_row_preimage_still_undoes` hand-built-entry precedent |
| T7 | s9/s31 snapshot re-pin (D9) | `crates/taskboard-state/tests/snapshots.rs` s9 scenario re-snapshotted; hand-reviewed diff = the delete entry's facts shape only |
| T8 | `board_ceremony_commands_never_journal_pre_images` + `ceremony_and_surface_fences_hold` + `scoped_undo_on_a_not_undoable_head_still_names_the_reason` | pass **unchanged** (D1 deviation note) |
| T9 | ADR-0019 discriminator tests (`taskboard-app`) | pass unchanged (`BoardCeremony`'s `"board-ceremony"` kebab untouched) |
| T10 | `#993` outcome pin tests (`command.rs` test block) | extended additively: the new `UndoneBoardRestored` round-trip + hand-written-literal rows (D5) |
| T11 | `redo_refusal_scope_facts_match_the_forward_precount` | seed 1 stack / 2 tasks / 1 label + one queued doomed op on a bound board; delete → undo → `Redo` refusal's typed fields equal the forward ceremony's `read_scope` numbers (`pending_ops` counts the flush re-queue — assert the exact typed payload) |

Engine-leg coverage of the seam test name from the UX plan
(`us2_s5_redo_re_arms_the_ceremony`): T3 IS that engine leg (domain
level, exact-command assertions — the UX plan's own seam-test
sentence); the journey-token-named UI tests stay chunk 3.

## 5. Gates

- Targeted dev loop through `scripts/memory-gate.sh cargo nextest run
  -p taskboard-domain` (never bare cargo); state-suite checks through
  `scripts/memory-gate.sh cargo nextest run -p taskboard-state --test
  snapshots` for the re-pin.
- Fast gate at the end, background + poll:
  `scripts/run-quality-gates.sh cargo nextest run --workspace`;
  flock deferral per the long-command discipline (commit all landed
  work first, report "gate deferred: lock held by <holder>", end).
- Known foreign failure: `taskboard-app::cli_tasks
  cli_habits::h08_history_renders_the_grid_vocabulary_chronologically`
  (#1622) — if it is the ONLY failure, the fast gate is green.
- UX self-check: `scripts/ux-coverage.sh
  .artifacts/plans/2026-11-28-board-verb-undo-wave1-ux-journey-plan.md
  --gate` — chunk-3 journey tests stay MISSING (expected for this
  chunk); the engine seam rows are T3's.
- The dispatcher owns the full AGENTS §10 suite and coverage; never
  run `cargo llvm-cov` here.

## 6. Risks

- **The enqueue filter's precision** (D4 post-push): dropping too
  much would break the rule resurrect's document flush (the
  resurrect's own pushed law); dropping too little would leave a
  board-scoped remote op (trap (c)). T2 pins the structural shape
  both ways.
- **The consent-field sweep** touches ~80 mechanical sites across 12
  files — rebase-noise for chunk 3, mitigated by landing it as ONE
  standalone commit (3.3) with a clear subject.
- **`plan_undo_to` mid-walk delete legs**: the walk re-runs
  synthesis per entry; a delete entry whose subtree diverged refuses
  the whole walk mid-way (typed, existing walk-refusal semantics).
  Covered incidentally by T3's shape; a dedicated walk test is out of
  scope (the picker rides chunk 3's surfaces).
- **Second-undo-after-confirm-redo refuses** (D6 last bullet): shared
  existing law, pinned nowhere new — recorded here so stage 3 does
  not mistake it for a regression.
