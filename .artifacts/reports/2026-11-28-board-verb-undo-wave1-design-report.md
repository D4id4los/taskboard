# [Design Report] Board-verb undo, wave 1 (#357 + #980)

- **Date**: 2026-11-28
- **Kind**: design round report — current-state map, wave-1 scope,
  per-verb invertibility and sync-interaction analysis, open operator
  decisions, size estimates, risks. Docs-only; no production code.
- **Origin**: operator ruling (dispatcher-recorded, 2026-11-28,
  recorded-stay triage): option (a) — schedule undo for board-level
  verbs, `DeleteBoard` recovery riding the same wave as the three
  mechanical inverses. Issues #357, #980; family ordering in #356's
  undo-v2 task-list comment. Prior rounds:
  `.artifacts/plans/2026-10-19-undo-architecture-design-plan.md`
  (§3.5 fenced the family as v1 out-of-scope),
  `.artifacts/plans/2026-10-26-undo-v1-implementation-design-plan.md`
  (§3 recorded the cheap first slice),
  `.artifacts/plans/2026-11-18-state-restore-family-plan.md`
  (D-3: `PreImage::ReminderRule` capture; N-B action-level resurrect
  precedent).
- **Status**: ACCEPTED by the operator, 2026-11-28 — rulings OD-1
  (a), OD-2 (a), OD-3 (**re-ask**: overrules this report's original
  no-re-arm recommendation), OD-4 (yes), OD-5 (confirmed); recorded
  in §4.
- **Code state**: all anchors verified by symbol against the worktree
  branch tip = `origin/main` @ `5f99788b` (2026-11-28). Line numbers
  below are from that tree; they move.

## 1. Current-state map

### 1.1 The ceremony fence

- `crates/taskboard-domain/src/undo.rs:635-648` — the classifier's
  board arm: `CreateBoard | BindBoard | RebindBoard | RenameBoard |
  SetBoardColor | SetBoardArchived | DeleteBoard | ResetBoard |
  UnbindBoard | ReconcileByTitle` →
  `UndoFacts::NotUndoable(NotUndoableReason::BoardCeremony)`.
- `crates/taskboard-domain/src/undo.rs:800-811` — the engine-routed
  arms (`Undo`/`Redo`/`UndoOnBoard`/…/`UpdateSettings`) reuse the same
  reason for totality; they are never journaled and are out of scope
  here.
- `crates/taskboard-domain/src/undo.rs:1702-1712` — the inverse-class
  lockstep match returns `Err(CommandError::TargetNotUndoable(
  NotUndoableReason::BoardCeremony))` for the same ten arms.
- `crates/taskboard-domain/src/journal.rs:108-110` —
  `NotUndoableReason::BoardCeremony`: "Board ceremonies are their own
  defense (#357)".
- The D-6 fence law (state-restore-stack round): board ceremonies keep
  their `ConfirmationRequired` / pre-count confirmations; undo was
  never added. That defense stays — wave 1 adds undo *behind* the
  confirmations, it does not remove them.

### 1.2 What is journaled today

Ceremony commands **are journaled** — the wrapper appends
`RecordJournal` last for every planned command — but with
`NotUndoable(BoardCeremony)` facts and therefore no pre-images and no
inverse. Proof: `crates/taskboard-domain/src/undo/tests.rs:3607`
(`board_ceremony_commands_never_journal_pre_images`) asserts exactly
this for RenameBoard/SetBoardColor/SetBoardArchived/UnbindBoard/
ReconcileByTitle.

Each entry also carries the `board` tag
(`undo.rs:866-883`, `touched_board`: every board verb maps to
`Some(board)`), so per-board undo scoping (#355's `UndoOnBoard`) can
already see board-verb entries — reclassification alone makes them
undoable in the per-board line too, no tag work needed.

### 1.3 Pre-image capture (the machinery wave 1 reuses)

- The **arm-agnostic capture** (`journaled_pre_images`,
  `undo.rs:591` onward) walks the plan's `PersistenceAction` batch
  verbatim: every `Upsert*` row yields a `PreImage::<Entity> { id,
  before }` (before = the pre-command row; `before: None` = create).
  The cascade tombstones of `DeleteBoard` are ordinary `UpsertBoard`/
  `UpsertStack`/`UpsertTask`/`UpsertLabel` rows
  (`crates/taskboard-domain/src/command.rs:2121-2199`), so reclassifying
  `DeleteBoard` to the capture arm records the full subtree pre-state
  mechanically.
- `PreImage::Board`, `Stack`, `Task`, `Label` all exist
  (`journal.rs:220-232`); `PreImage::ReminderRule` exists
  (`journal.rs:238-249`) and the #900/N-B capture appends rule
  pre-images for the `task_rule_deletes` cascade — per #980's stage-2
  confirmation comment, `DeleteBoard` *already gains* the
  `PreImage::ReminderRule` capture mechanically today; the images are
  dead weight only because the verb journals no consultable facts.
- The **rule resurrect** precedent: the #900 verbatim rule-resurrect
  is planned action-level (rules carry no clock stamps, D19; the
  resurrect's divergence guard is the owning task's watermark), used
  today by undo of `RemoveReminderRule`/`ClearReminderRules` and by
  the `DeleteTask`/`DeleteStack` restores. `DeleteBoard`'s undo
  reuses it verbatim — one resurrect per captured rule.

### 1.4 Undo stack lifecycle & retention

- Bounded journal: `JOURNAL_CAP = 1000` entries,
  `JOURNAL_AGE_FLOOR = 90 days` (oldest-first leaf-pruning),
  `UNDO_RECENT_WINDOW = 10` (`journal.rs:38-45`). Pruning is graceful
  (`NothingToUndo`), no correctness cliff — but a `DeleteBoard` whose
  entry ages out is permanently unrecoverable. Retention bounds are
  the recovery window, stated in §5.
- Undo/redo is a symmetric journal line: undo synthesizes inverse
  commands from the entry's own facts and plans them *outside* the
  journal (one undo is never journaled); redo replays from the
  abandoned branch. The `UndoView` projection feeds the UI toast rows
  and the branch picker (#353); CLI verbs `undo`/`redo` exist with
  typed `--json` refusals (ADR 0019 kebab discriminators,
  `taskboard-app/src/commands/mod.rs:892`: `"board-ceremony"`).

### 1.5 The confirmations (defense-in-depth, unchanged)

All four dangerous verbs arm typed confirm strips before committing
(`crates/taskboard-ui-slint/src/actions.rs:1562-1612`: BoardDelete
repeat/Confirm; BoardArchive, BoardReset, BoardReconcile with their
consent letters and pre-counts). Wave 1 keeps every confirmation;
undo is the *second* line of defense.

## 2. Wave-1 scope: per-verb invertibility analysis

### 2.1 Slice 1 — the three mechanical same-verb inverses (in scope)

| Verb | Journaled today | Wave-1 change | Inverse | Sync emission |
|---|---|---|---|---|
| `RenameBoard` | `NotUndoable(BoardCeremony)`, no facts | classify → `PreImages` (arm-agnostic capture yields `PreImage::Board { before: Some(board) }`) | same verb, `title = before.title` | `LocalOp::UpdateBoard` — ordinary conditional push; idempotent |
| `SetBoardColor` | same | same | same verb, `color = before.color` | same |
| `SetBoardArchived` | same | same | same verb, `archived = before.archived` | same |

Properties, all verified in the handlers
(`crates/taskboard-domain/src/command.rs:2067-2120`):

- Same-verb inverses: the handler is a single-field stamp
  (`clocks.<field>`, `authors.<field>`) + one `UpdateBoard` op. The
  inverse is literally the same command with the pre-image value.
- No-op if unchanged: undoing an undo replays to the same value —
  idempotent by construction.
- Watermark: the inverse carries the pre-image's own clocks, so the
  standard watermark check (a newer third-party edit on the same
  field refuses the restore — the D7 rule) applies unchanged; boards
  need no new watermark machinery (`UndoWatermark` already keys per
  entity, `journal.rs:252-262`).
- Conflict cases (Nextcloud Deck lane): the push is the ordinary
  conditional `UpdateBoard` PUT — 412/409 surface as the existing
  typed push outcomes, no new conflict class. Files-sync lane: the
  undo is an ordinary entity row with newer clocks; the fold's
  `(rank, clock, author)` winner decides exactly as for any board
  edit — no special tombstone interplay (nothing was deleted).
- **Serde note**: old persisted journal entries that recorded
  `NotUndoable(BoardCeremony)` for these verbs decode unchanged and
  keep refusing (the `RestoreClass`/`HabitSurface` retirement
  precedent — never migrate, never weaken a legacy refusal).

Classification churn: shrink the board arm at `undo.rs:635-648` and
the lockstep arm at `undo.rs:1702-1712`; `BoardCeremony` stays a live
variant (six verbs still fence), so the reason enum and the ADR 0019
kebab discriminator `"board-ceremony"` are untouched.

### 2.2 Slice 2 — `DeleteBoard` recovery (in scope, the #980 leg)

**What the forward verb does today**
(`crates/taskboard-domain/src/command.rs:2121-2214`): tombstones the
board (binding kept, `R9c` — the push clears it), cascades tombstones
over the board's live stacks, tasks and labels, fires
`task_rule_deletes` per task, `FailOp`s every queued op addressing the
board or its children, and enqueues exactly one wire intent:
`LocalOp::DeleteBoard(board_id)`.

**The remote side cannot be restored — said plainly.** The push
executes a Deck REST `DELETE /boards/<id>`
(`crates/taskboard-sync-nextcloud/src/push_exec/execute.rs:129-145`)
against the board's binding. The taskboard API surface has no
undelete; once the push has run, the remote board, its stacks and
cards are gone server-side (Deck's own web trash, if enabled, is an
out-of-band user procedure, not our recovery path). Wave 1's
`DeleteBoard` undo is therefore a **local-restore-plus-resync**
design: the local subtree (board, stacks, tasks, labels, reminder
rules) is resurrected verbatim from the entry's pre-images; the
remote leg depends on where the delete push was when undo ran:

| State at undo time | Remote leg | Local leg |
|---|---|---|
| Entry not yet `pushed` (delete op still queued) | **Nothing to undo remotely** — retract the queued `DeleteBoard` op; the remote board never heard about the delete | full local restore from pre-images; re-queue one `FlushBoardAppData(board)` to repush the restored content as a board-scoped batch (the cancelled child ops stay cancelled — they are subsumed by the flush; decision OD-2) |
| Entry `pushed` (binding cleared by `R9c`, remote board deleted) | **irrecoverable** — no remote restore attempted | full local restore from pre-images; the board comes back **unbound** (a local-only board). The receipt names this typed fact. Re-binding is the user's existing bind ceremony, out of undo's scope |

Why allow the pushed case at all (OD-1): the offline-first posture is
the project's core (kiosk machines go days without a push); the
delete-then-pushed case is precisely the catastrophe undo exists for.
A pre-push-only restriction would gut the feature exactly where it
matters. Consequence: an undo after the push produces an unbound
board — honest, typed, and safe (no phantom remote writes: a
restored-but-unbound board plans no remote ops until the user binds
it).

**Files-sync lane interaction** (why no substrate work is needed):
tombstones are ordinary `deleted` fields riding snapshots and chunks
("tombstones are forever" — `board_gc.rs` module doc: GC removes only
whole ops files at/below a published snapshot watermark, never
tombstone rows). The undo's restored rows are ordinary entity rows
with newer clocks; every peer folds them back live by the normal
`(rank, clock, author)` winner rule, and the authoring device
re-publishes its whole current view (current-state v1), so the
resurrection propagates without new lane machinery. Idempotence holds
by fold construction.

**Idempotency & conflict summary per leg**: Deck lane — pre-push undo
cancels the wire intent (nothing sent); post-push undo queues nothing
(unbound board). Files lane — the undo is ordinary upsert traffic;
re-running the undo (undo-of-undo/redo) re-tombstones the subtree
with fresh clocks, exactly the forward verb's own shape (the redo
passes through the re-armed confirm — OD-3, as ruled).

**Guards** (all existing machinery):

- Watermark check over the board entity: a third-party write newer
  than the delete on the board row refuses with the typed
  watermark refusal (D7 rule, unchanged).
- Refuse-if-occupied analogue: the pre-images are verbatim rows with
  stable ids, so there is nothing to occupy — a restore is
  un-tombstoning, never re-creation (the D-3 no-fresh-id law). The
  only new refusal needed is the pre-existing
  `NothingToUndo`/watermark family; no new error variant.
- Rule resurrects ride the #900 action-level append, guarded by the
  owning tasks' watermarks (D19/D-3 law) — the tasks are restored
  first in the same batch, so the guard's owner exists.

**Redo symmetry (as ruled, OD-3)**: redo of an undone `DeleteBoard`
**re-arms the `BoardDelete` confirm strip** before the cascade
re-runs (fresh tombstone clocks) — the operator overruled the original
no-re-arm recommendation: a destructive re-delete gets the same
informed consent as the first delete, and the journal line is not
consent enough for a second one. Both exits are specified:

- **Confirm** → the delete cascade re-runs exactly as the forward
  verb does; the redo branch is adopted (the redo pointer advances).
- **Cancel** → nothing is dispatched or deleted; the redo entry
  **stays on the redo stack** (the pointer does not move).
  Justification: the undo/redo pointer advances only when a command
  commits — a dismissed ceremony commits nothing, so consuming the
  entry on cancel would silently destroy a retry the user explicitly
  invoked, and would make stack state depend on a UI dismissal rather
  than a committed fact. The lingering entry is inert (any later redo
  attempt re-arms the ceremony again) and ages out with normal
  retention.

### 2.3 Stays fenced (out of wave 1, with reasons)

| Verb | Why out |
|---|---|
| `CreateBoard` | inverse is a delete — a *different stored fact* than create-absence in the Deck lane (remote board creation cannot be retracted), and the #356 deleted-entity law (the tombstone-vs-absence lossiness) applies; low user pain (an accidental empty board is deletable by the now-undoable `DeleteBoard`) |
| `BindBoard`/`RebindBoard` | binding identity is a ceremony surface with remote-side consequences (overlay, appdata flush, reconcile windows); inverse is another ceremony, not a mechanical row. Revisit only with usage pain |
| `ResetBoard` | self-healing by design: a bound board re-materializes on the next pull (`actions.rs:1606`); the verb *is* the recovery path, undo adds nothing |
| `UnbindBoard` | cheap to redo by hand (re-bind ceremony); inverse touches binding identity like Bind/Rebind |
| `ReconcileByTitle` | merge semantics across duplicate remote boards are not invertible from pre-images without recording full merge provenance; survivors keep local ids by design; the pre-count preview is the defense |

`BoardCeremony` remains the live reason for these six; the enum, the
serde compat rule, and the UI `FlowTag::BoardCeremony` rows are
unchanged in shape, only the two match arms shrink.

## 3. Retention, failure modes, risks

- **Retention window is the recovery window**: 1000 entries / 90 days
  leaf-pruning. A board delete whose entry is pruned is
  unrecoverable; the receipt surfaces `NothingToUndo`. Accepted
  (existing v1 law); the consent letter for BoardDelete may state the
  undoability fact (OD-4).
- **Cross-device interplay**: while offline, another device may
  re-create content under a board we deleted (it still sees the
  pre-delete state until it folds our tombstone). Restoring verbatim
  pre-images can lose that interleaved foreign content for the
  affected rows (the fold winner decides per row; our restore carries
  the *pre-delete* clocks for entity rows, which **lose** to any
  newer foreign write — safe, but silent). Mitigation: restore rows
  carry pre-image clocks verbatim (the D-3 no-re-stamp law), so
  concurrent foreign edits win honestly; the receipt cannot enumerate
  what a peer overwrote. Risk accepted at M; a full provenance
  audit is out of scope (backlog candidate).
- **Pushed-delete timing race**: undo of a `pushed` entry whose
  delete op is *in flight* (sent, outcome unknown). The existing
  push-outcome machinery resolves this the same way it resolves any
  offline/online race: the restore is local-first, the unbound-board
  posture makes remote divergence unrepresentable (nothing to push to
  until a re-bind). No new race class.
- **Journal-size bump**: `DeleteBoard` entries grow from ~1 row to
  O(subtree) pre-images. Bounds: JOURNAL_CAP=1000 entries; a large
  board (hundreds of tasks + rules) makes a few entries
  proportionally heavier in the sqlite payload column. Accepted;
  measured risk S.
- **Undo of undo (redo) re-arms the confirm** — recorded law (OD-3,
  as ruled): the redo of an undone `DeleteBoard` shows the
  `BoardDelete` ceremony again; confirm re-deletes, cancel leaves the
  redo entry on the stack with no state change (§2.2).

## 4. Operator decisions (each: options, recommendation, consequences)

**OD-1 — `DeleteBoard` undo scope: pre-push only vs. always-local.**
Options: (a) undo both pre- and post-push; post-push restores the
board locally as *unbound* (recommended); (b) undo refused once the
entry is `pushed`. **Ruled: (a) — confirmed, 2026-11-28.**
Offline-first is the project posture; (b) guts the feature where it
matters. Consequences of (a): a restored board is local-only until
the user re-binds; the remote Deck board is never resurrected by us;
receipts name the typed fact.

**OD-2 — pre-push undo's cancelled child ops: re-queue flush vs.
per-op resurrection.** Options: (a) cancelled child ops stay
cancelled; undo re-queues one `FlushBoardAppData(board)` (recommended);
(b) resurrect each `FailOp`'d op individually. **Ruled: (a) —
confirmed, 2026-11-28.** Subsumption is the flush op's existing job;
(b) duplicates the outbox-replay machinery the #356 restore-planner
is building. Consequence: (a) costs one batch push instead of N op
pushes.

**OD-3 — redo of an undone `DeleteBoard`: re-deletes without
re-arming the confirm?** Original options: (a) yes — the journal line
is the informed consent (the report's original recommendation,
symmetric-rule precedent); (b) redo of delete-class entries re-arms
the ceremony. **Ruled: (b) — the confirmation is RE-ASKED. This
OVERRULES the report's recommendation:** a destructive re-delete gets
the same informed consent as the first delete. Design consequence:
the redo re-arms the `BoardDelete` strip; confirm → the cascade
re-runs and the redo pointer advances; cancel → nothing is
dispatched and the redo entry stays on the stack (pointer unmoved —
the pointer advances only on committed commands; see §2.2 for the
full justification). The undo toast/branch picker remains the
surface that *offers* the redo; the strip is the consent surface for
it.

**OD-4 — consent-letter copy changes for the newly undoable verbs.**
Options: (a) update BoardDelete/BoardArchive captions to state
undoability-within-retention and (for delete) the remote
non-restoration fact (recommended); (b) leave captions unchanged.
**Ruled: (a) — confirmed, 2026-11-28.** The captions are typed-fact
carriers (r1 erratum law); "not undoable" becomes false copy.
Consequence: small UI copy diff, rides the surfaces chunk. The
captions state the remote-non-restoration fact as final for wave 1;
a possible future recreate-and-push-into follow-up is tracked
separately (#1618) and is not promised by the copy.

**OD-5 — confirm the wave-1 boundary: slice 1 (three mechanical
verbs) + slice 2 (DeleteBoard), `CreateBoard`/`Bind`/`Rebind`/
`Reset`/`Unbind`/`Reconcile` stay fenced.** **Ruled: confirmed,
2026-11-28** — each fenced verb keeps its recorded §2.3 reason;
`CreateBoard`'s exclusion is the one judgement call (its inverse is
a tombstone push into the Deck lane — the remote board *would*
actually be deletable, but the #356 tombstone-vs-absence law and the
deleted-entity family ordering defer it to the restore-planner
wave). Consequence: `CreateBoard` undo may arrive with the #356
multi-entity restore planner, not before.

## 5. Size estimates

| Slice | Contents | Size |
|---|---|---|
| Domain slice 1 | classification arms (2 matches), inverse-synthesis rows ×3, watermark passthrough, tests | **S** |
| Domain slice 2 | `DeleteBoard` → `PreImages`, composite inverse (board + N stacks + N tasks + N labels + N rule-resurrects + flush re-queue / no-op), guard wiring, tests | **M** |
| Surfaces | captions (OD-4), toast coverage is already generic (`UndoView`-driven), CLI receipts already typed; docs (CHANGELOG, `docs/architecture.org` line) | **S** |
| **Wave total** | two implementation chunks + one surfaces chunk (dispatch plan §1) | **M overall** |

## 6. Risks

1. The composite inverse for `DeleteBoard` is the first
   board-scale synthesis batch — all-or-nothing under the existing
   watermark must hold for 1 + N + N + N + rules rows; the
   `DeletedStack` composite (D-3.2) is the precedent to copy, but the
   entity count is larger. Mitigation: reuse the batch planner, add a
   proptest round-trip (delete → undo → state equal → redo → state
   equal), mirroring the existing inverse round-trip property.
2. Legacy persisted journals: entries recorded under
   `NotUndoable(BoardCeremony)` must keep refusing after the
   reclassification (per-entry facts are immutable — they decode as
   recorded; the risk is only a test that assumes fresh
   classification, named in the dispatch plan's re-pin list).
3. Rule resurrects under a restored board whose tasks are also being
   restored in the same batch: ordering (tasks first, then rules) is
   load-bearing for the #900 divergence guard. Named as chunk 2's
   stage-2 trap.

## 7. Explicitly out of scope

- `CreateBoard`/`BindBoard`/`RebindBoard`/`ResetBoard`/
  `UnbindBoard`/`ReconcileByTitle` undo (§2.3).
- The #356 restore-planner family (RestoreStack + cascaded tasks),
  the branch-picker UI (#353), per-board line scoping (#355) —
  wave-1 board entries ride the existing machinery for free.
- Remote Deck-side trash/undelete integration (does not exist in our
  approved API surface).
- Recreating a new server-side Deck board and pushing the restored
  content into it after a pushed delete — out of wave 1 by operator
  follow-up ruling, 2026-11-28; tracked as issue #1618.
- Any retention-config knob (`history.*`).
