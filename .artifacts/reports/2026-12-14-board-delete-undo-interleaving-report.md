# [Report] Board-delete undo vs. concurrent peer edits — the interleaving facts (#1617, #1645)

- **Date**: 2026-12-14
- **Kind**: design-round evidence report — steps 1–2 of the zero-data-loss
  design round the operator directed on #1617 (2026-12-14): pin the exact
  current behaviour per interleaving, then state plainly what (if
  anything) is lost. Companion design proposal (steps 3–4):
  `.artifacts/plans/2026-12-14-board-delete-undo-no-loss-design-plan.md`.
- **Method**: every claim below cites `file:line` read at worktree branch
  `feat/design-board-delete-undo-no-loss` (= `origin/main` @ `a9ca7622`).
  Seven throwaway probe tests (described in §5, deleted before commit)
  ran the REAL wire encoders, the REAL per-field fold, the REAL pull
  decode, and the REAL files-lane ingest pair merges through the
  interleavings — 7/7 pass, pinning each rendered conclusion. Nothing
  here repeats the issue texts or the dispatcher summary as fact.
- **Scope note**: this report covers `DeleteBoard` undo (the composite
  restore) versus peer writes under the deleted board. The same
  tombstone-fold mechanics govern `DeleteStack`/`RestoreTask`-class
  undos; where a law is shared, the report says so.

## 1. The mechanics, pinned

### 1.1 What the forward delete writes

`StateCommand::DeleteBoard` (`crates/taskboard-domain/src/command.rs:2219-2327`):
tombstones the board row — `deleted = true`, `clocks.deleted = now`,
`authors.deleted = author` (:2229-2234) — cascades the same fresh-stamped
tombstone over every live stack, task and label of the board (:2258-2279),
`FailOp`s every queued op addressing the board or its children
(:2291-2318), and enqueues exactly one wire intent,
`LocalOp::DeleteBoard(board_id)` (:2322).

### 1.2 What the undo restore writes — the asymmetry

The composite inverse (`InverseClass::DeletedBoard`,
`crates/taskboard-domain/src/undo.rs:2256-2359`) restores:

- **Children** (stacks, tasks, labels) through the existing restore
  verbs, which re-stamp the cleared tombstone with a **fresh** clock:
  `restored.deleted = false; restored.clocks.deleted = now`
  (`command.rs:4286-4289` task, `:4337-4339` stack, `:4426-4428`
  label). Values ride the verbatim pre-image (`RestoreTask { resurrect }`
  payload); only the tombstone-clearing stamp is new.
- **The board row itself** rides action-level, VERBATIM from the
  entry's `PreImage::Board` — "pre-delete values, pre clocks — the D-3
  no-re-stamp law" (`undo.rs:1341-1374`, quote at :1346-1348). So the
  restored board row carries `deleted = false` with the **pre-delete**
  `clocks.deleted` (e.g. the epoch, for a never-before-deleted board)
  and the pre-delete `authors.deleted` (default `None`). Binding kept
  pre-push, cleared post-push (:1368-1372, OD-1).

The all-or-nothing watermark guard (`undo.rs:2286-2355`) requires, for
the board and every pre-imaged child: the row exists, is still
tombstoned, and `clocks.deleted` **equals** the stamp recorded at delete
time — exact equality (`undo.rs:2289`, `:2309`, `:2330`, `:2353`). Any
divergence refuses the whole line,
`CommandError::TargetNoLongerInvertible { entity, field: Deleted }`,
zero actions.

The undo's wire legs (`undo.rs:1448-1540`): pre-push — retract the
delete op, cancel the inverse enqueues, re-queue exactly ONE
`FlushBoardAppData(board)` (:1468-1481); post-push — the board comes
back unbound, zero board-scoped ops, only the rules' document-lane
triggers survive (:1482-1539). Receipt: `UndoneBoardRestored { entry,
board, bound }` (:1544-1555).

### 1.3 What the wire carries (files lane)

Per-device chunk publishes materialize whole rows of the ops' dirty
entities (`crates/taskboard-sync-files-nextcloud/src/board_cycle.rs:1146-1176`):
the undo's single `FlushBoardAppData` op makes **only the board row**
dirty on the files lane — the restored children do not publish until the
device's next **snapshot** (boot or every 16 chunks;
`crates/taskboard-sync-files/src/board_gc.rs:32-46`). Snapshots carry
the owner's fold (their whole current view); "tombstones are forever" —
GC drops whole ops files below the published watermark, never tombstone
*fields*, which ride snapshots like any field
(`board_gc.rs:22-28`, proptest P9 `the_late_returner_adopts_the_peers_tombstone`).

The wire encoding maps `deleted` with exactly `clocks.deleted` /
`authors.deleted` per entity
(`crates/taskboard-sync-files/src/board_payload.rs:226-231` task,
`:268-272` stack, `:303-307` label, `:344-348` board).

The per-field fold is the total order `(rank, clock, author, content)`
per `(kind, id)` field — tombstones compete exactly like any other
field: a later delete beats an older edit, **a later edit beats an older
tombstone** (`crates/taskboard-sync-files/src/board_fold.rs:13-22`,
`merge_entity` :118-153, `field_order` :175-183, proptest P5
:520-547). The pull decodes each fold winner back to one domain row and
hands it to the engine
(`board_cycle.rs:1577-1635`, `pipeline.rs:1854-2073`).

### 1.4 How the engine ingests the fold (files lane)

Board: `merge_board_pair(local, wire)` — per-field newer-clock-wins,
**including `deleted`**
(`crates/taskboard-domain/src/reconcile.rs:328-350`, `deleted` leg at
:340). A wire tombstone newer than the local row re-tombstones a live
local row; a wire undelete strictly newer than the local tombstone
would resurrect it.

Children: `merge_stack_pair` (:283-310), `merge_label_pair`
(:354-372), `merge_task_pair` (:390-...) — `deleted: local.deleted ||
bound.deleted` (:301, :363, :470). **Either side deleted stays
deleted.** A wire undelete can never resurrect a locally tombstoned
row through these merges; the merged clock still maxes
(:305). The OR exists for the pair-merges' OTHER callers — the
crash-window duplicate collapse (`reconcile.rs:218`) and the series-twin
survivor merge (`merge.rs:2038`), where "either deleted → deleted" is
the intended absorption semantics — and is reused verbatim by the files
ingest (the D-BF9 reuse law).

The freshly restored children (`deleted: false` @ fresh `t2`) therefore
win **at the fold** (their fresh stamp beats the `t1` cascade tombstone)
but a device that already tombstoned a child locally keeps it tombstoned
at **ingest**.

### 1.5 The Deck lane

- Push-side delete echo (R9c): `adopt_board_after_delete_push`
  advances the local board's `clocks.deleted` to
  `max(local, echo.last_modified)` and clears the binding
  (`crates/taskboard-domain/src/merge.rs:2617-2643`; ingest site
  `pipeline.rs:2379-2388`). Deck does not advance `lastModified` on a
  soft delete (tier-2 verified, noted at
  `crates/taskboard-sync-nextcloud/src/actor.rs:1379-1384`), so the
  echo stamp is the board's last server-side write — a peer write that
  landed server-side between our local delete stamp and the push makes
  it strictly newer.
- Pull-side: a bound board that answers 404/403 synthesizes a tombstone
  stamped *now* (`actor.rs:1399-1418`); a locally tombstoned board is
  never resurrected by pulled live content ("no restore verb exists" —
  the ADR 0004 law, written before the undo landed:
  `docs/adr/0004-sync-conflict-policy.org` "Tombstone defense";
  `merge.rs:2549-2562`). Tasks resurrect from a strictly newer remote
  write (R5, `merge.rs:602-609`); stacks/labels via
  `soft_delete_verdict` (`merge.rs:2225-2237`).
- Observed remote absence tombstones local rows (R3) with the #130
  carve-out: a live task with unsynced work whose *stack* still exists
  remotely resurrects unbound with a fresh `CreateTask`
  (`pipeline.rs:1188-1258`).
- A push 404 on an existing entity is `RemoteMissing` → the local row
  is tombstoned (R9e, `pipeline.rs:2429-2482`); on a create it is
  `Rejected { LocalData }` → the op **stays queued** forever (creates
  never dead-letter on `LocalData`,
  `pipeline.rs:2502-2521`).
- M's write paths against a tombstoned parent refuse with typed errors:
  `live_board_of` → `CommandError::BoardDeleted`
  (`command.rs:648-656`, refusal at :651); tombstoned stack →
  `StackDeleted` (:682). **After M folds the delete it can no longer
  create or edit content in B; before folding it can, freely.**
- The UI renders boards from `live_boards` — `!b.deleted && !b.archived`
  (`crates/taskboard-domain/src/order.rs:134-140`; consumed at
  `crates/taskboard-ui-slint/src/models.rs:1324` and :1158). A
  tombstoned board renders nowhere, so **live rows under a tombstoned
  board are unreachable in the UI but fully present in state** (the
  restore verbs can still see and resurrect them; nothing GCs them).

## 2. The probe evidence

Seven throwaway tests in
`crates/taskboard-sync-files/tests/probe_delete_undo_interleavings.rs`
(deleted from the tree before this round's commit; each assertion below
is the test's literal assertion, run against the real
`MaterializedEntity::from_*` encoders, `fold_board`, `to_board`/`to_task`
decode, and `merge_board_pair`/`merge_task_pair`), with A deleting at
`t1 = 2000`, undoing at `t2 = 3000`, pre-delete stamps at `t0 = 1000`,
a peer write at `t1.5 = 2500`:

| # | Probe | Outcome (7/7 pass) |
|---|---|---|
| 1 | `restored_board_loses_the_fold_to_its_own_tombstone` — fold A's own `deleted:true@t1` chunk against A's restored verbatim `deleted:false@t0`, both input orders | **The tombstone wins the fold**: the wire says the board is deleted on every device — including A itself at its next pull |
| 2 | `restored_children_win_the_fold` — child tombstone `true@t1` vs restored `false@t2` | The child's fresh restore stamp wins: children fold **live** |
| 3 | `peer_edit_of_task_survives_the_restore_at_the_fold` — restored title@t0 vs peer title@t1.5 | **The peer's edit wins the duel** — nothing displaces it |
| 4 | `peer_new_rows_survive_as_fresh_entities` — M's new task (fresh id) folded alongside A's restored view | Fresh rows fold live everywhere; nothing ever tombstoned them |
| 5 | `equal_clock_duel_content_tiebreak_prefers_the_tombstone` — restore `false@t2/by-None` vs a witness's re-asserted `true@t2/by-None` | At an equal `(clock, author)` the canonical-bytes content leg decides, and `b"true" > b"false"`: **the tombstone wins the tie deterministically** |
| 6 | `files_ingest_re_tombstones_a_restored_board` — `merge_board_pair(local live false@t0, wire true@t1)` | **A's own next files pull re-tombstones its restored board** |
| 7 | `files_ingest_pair_merge_keeps_seen_deletes` — `merge_task_pair(local true@t1, wire false@t2)` | OR-merge: **a device that witnessed the delete never resurrects the child**, and its clock maxes to `t2` (feeding probe 5's tie) |

## 3. The interleavings, end state per device

Devices: **A** deletes B at `t1`, undoes at `t2`; **M** is a peer
offline across `[t1, t_sync_M]`; **F** a fresh device that never had B.
"Present" = row in state; "live" = rendered by the UI; "unreachable" =
live (or present) in state but not rendered because an ancestor is
tombstoned; "tombstoned" = soft-deleted row, kept forever, recoverable
by restore verbs; nothing in any interleaving below drops a row from
state or destroys a value at the merge level.

### 3.1 Files lane (board bound via files-sync)

**S1 — M edits an existing task of B in-window.** M's title@t1.5 wins
the fold (probe 3); the restored board row loses to A's own tombstone
(probe 1). Three regimes by sync ordering:

| Regime | Condition | A | M | F |
|---|---|---|---|---|
| R1 clean | M's first pull lands **after** A's post-undo snapshot+GC removed the tombstone chunk from the fold | board live, task shows M's edit — visible | board live, M's edit visible | adopts the fold: live, visible |
| R2 asymmetric | M pulls **before** A's post-undo snapshot+GC (the tombstone chunk is still in the fold) | board live (its own row), M's edit visible | board re-tombstoned@t1 (`merge_board_pair` pick), M's edit **live under a tombstoned board — unreachable on M**; after A's GC the fold says live@t0, which is *older* than M's tombstone@t1, so **M keeps the tombstone forever** | same as M if it pulls pre-GC; live if post-GC |
| R3 self-revert | any device republished the tombstone into a snapshot (a peer that synced in-window and later booted; F in-window) | **A's own next pull re-tombstones the board** (probe 6): the undo silently reverts on the restoring device itself | board tombstoned, content unreachable | adopts tombstoned; content unreachable |

In R2/R3 the board converges tombstoned on every device while its
content rows stand live in state everywhere (probe 2) — the whole
episode's data is present and visible **nowhere**.

**S2 — M creates a new stack / task / label in B in-window.** Fresh
ids: never tombstoned by anyone; fold live on all devices, all
orderings (probe 4). Reachability tracks the board row exactly as S1's
R1/R2/R3. On A the new content is adopted and visible under the locally
live board in every regime. Not dropped, never clobbered.

**S3 — M edits the board row itself (rename/colour) in-window.** M's
title@t1.5 beats the restored verbatim title@t0 per-field at the fold;
the `deleted` field duel is S1's. Same three regimes; additionally a
local blink on A: the undo overwrites A's already-folded M-rename with
the pre-image title@t0 until the next fold/ingest restores M's value.
Present everywhere, visible only where the board is live.

**S4 — M deletes a task of B in-window.** Two sub-cases:

- (a) M's tombstone reaches A **before** the undo: A's local task row
  now has `clocks.deleted = t1.5` ≠ the recorded watermark `t1`, so the
  composite guard refuses
  (`undo.rs:2330`: exact-equality) → **the whole undo is refused,
  permanently** — the stamp never matches again. With no `RestoreBoard`
  verb existing, the user has **no path at all** to recover the board
  UI-side. Typed refusal (not silent), but a permanent one.
- (b) M's tombstone reaches A **after** the undo: the restored child's
  fresh `false@t2` beats M's `true@t1.5` at the fold — **M's delete is
  silently reversed** by the later undo (LWW-honest: the undo is the
  later write). Task live everywhere under S1's board-row regimes.

**S5 — F, a fresh device, never had B.** F adopts the fold as it finds
it (discovery adoption takes the fold's board row as-is,
`pipeline.rs:1920-1948`): tombstoned board + live children (R2/R3) or a
fully live board (R1). F's outcome equals the fold's; same
reachability. On the Deck lane: pre-push — F adopts the live board from
the server (clean); post-push — there is nothing to adopt (the server
board is gone; A's copy is unbound and wire-silent) — F never sees B at
all.

**S6 — A's delete reached M before the undo (M witnessed the delete).**
M folds A's tombstone chunk: board and children tombstone on M (ingest
OR for children, pick for the board); M's UI loses B; M's further
writes refuse typed (`BoardDeleted`/`StackDeleted`) — M cannot add
content after witnessing. A undoes: local restore (board verbatim
false@t0, children false@t2); A publishes one chunk carrying **only the
board row** (the flush-op's dirty set,
`board_cycle.rs:1146-1176`). Then, for every sync ordering:

| Ordering | M after its next pull | A after its next pull |
|---|---|---|
| M pulls while the tombstone chunks are still in the fold (pre-GC) | children: wire `false@t2` vs local `true@t1` → **OR keeps them tombstoned** (probe 7), clock maxes to t2; board: pick keeps `true@t1` | board: M's re-published `true@t1` (or A's own chunk, probe 1) wins the fold → **re-tombstoned** (probe 6) |
| M pulls after A's post-undo snapshot+GC (fold says live: board `false@t0`, children `false@t2`) | children: OR vs local `true@t1` → **still tombstoned**, clock maxes to t2; board: pick — wire `false@t0` is *older* than local `true@t1` → **still tombstoned** | children: M's re-published `true@t2` ties A's `false@t2` at `(clock, author)` → **content tiebreak prefers the tombstone** (probe 5) → A re-tombstones the children; board per probe 1/6 → **re-tombstoned** |

**Every ordering converges to the same place: the undo fully
self-reverts on all devices** — board and children tombstoned
everywhere, all content present and unreachable. The verbatim board
clock guarantees A's own tombstone outlives the restore at the fold;
the ingest OR guarantees a witness never resurrects; the OR's clock-max
plus the content tiebreak guarantee the witness's re-assertion beats
even the children's fresh stamps.

### 3.2 Deck lane

**Pre-push undo** (the delete op never reached the server): the server
still holds the live board; M never observes a delete at all. M's
in-window writes push to the live board normally and reach A by pull
LWW (M's edits win their field duels against the verbatim pre-images).
No loss, no unreachability — this case is clean. One pre-existing
residue (OD-2, accepted at wave 1, not new): local-only edits made
before the delete whose ops the forward delete cancelled restore
**locally** inside the pre-images but ride no entity op afterwards (the
re-queued `FlushBoardAppData` is sidecar-only on the Deck lane,
`push.rs:499-510` + `execute.rs:71-75` — document groups defer to the
sidecar flush, which unions app-data keys only), so peers see the older
values until some future edit of the same row enqueues an op.

**Post-push undo** (the server board is deleted server-side,
irrecoverable — OD-1's accepted premise): M's pull synthesizes the
board tombstone (`actor.rs:1399-1418`) and R3 cascades tombstones over
M's subtree; the #130 carve-out cannot fire (its stacks are gone
remotely too). M's in-window content: edits survive as values inside
M's tombstone rows (present, hidden); M's never-pushed creations stay
**live rows under tombstoned ancestors** — unreachable on M — with
their `CreateTask` ops stranded-queued forever
(`pipeline.rs:2502-2521`). A's undo restores everything locally but
**unbound** and pushes nothing — M never learns the board was restored;
A holds the only live copy (visible on A only).
**Echo-fragility defect**: the pushed-case undo normally works (the
echo stamp is ≤ our delete stamp), but if any peer write landed
server-side between our local delete stamp and the server's delete — or
under clock skew — `adopt_board_after_delete_push` advances
`clocks.deleted` past the recorded watermark (`merge.rs:2637`) and the
guard's exact equality (`undo.rs:2289`) **refuses the pushed-case undo
permanently**, with no user recovery path.

## 4. Step 2 — what is actually lost today, plainly

**No user data is ever dropped from state.** Every row survives every
interleaving on every device — as a live row or as a forever-kept
tombstone; the fold and both lanes' merges never discard rows, and
every peer value wins or keeps its duel honestly (probes 2-4). The
original issues' framing — "restoring verbatim pre-images can lose
interleaved foreign content … the fold winner decides per row; our
restore carries the pre-delete clocks, which lose" (#1617), "safe (no
clobber) but silent" (#1645) — is **inverted in the part that matters**:

1. **Foreign edits never lose.** M's in-window edits of existing rows
   and M's new rows win their duels or arrive as fresh entities (probes
   3, 4) and converge onto A. What loses is the **restore's own
   liveness**, not the peers' content.
2. **The real defect is self-reversion, not clobbering.** On the files
   lane the undo's effect silently disappears: the verbatim board row's
   pre-delete clock loses to A's own tombstone at the fold (probe 1)
   and `merge_board_pair` re-tombstones A's own restored board at A's
   next pull (probe 6) — the undo un-happens on the restoring device
   itself. #1645's asymmetry note ("the restored board row can keep
   standing tombstoned on peers while its children resurrect") is
   correct but understated: in the witness case the children
   re-tombstone too (probe 7 + probe 5's content tiebreak), so the
   entire subtree self-reverts everywhere, and even in the best case a
   peer that folded the delete keeps its board tombstoned forever
   because the restore offers no newer undelete stamp to beat it.
3. **The loss is reachability, and it is silent.** Board tombstoned ⇒
   `live_boards` hides it (`order.rs:134-140`) ⇒ every live child row
   under it is unreachable in the UI on that device while fully present
   in state. The user sees the board they just undeleted vanish again
   at the next sync (R3), or see it live on one device and gone on the
   rest (R2), with no error, receipt, or signal — precisely the
   "no need to be informed" failure surface the operator's direction
   names: the system loses the *undo*, even though it never loses the
   *data*.
4. **Two permanent-refusal defects brick the undo itself** (typed
   errors, no recovery path, no `RestoreBoard` verb exists):
   - an in-window peer delete of any child row reaching A before the
     undo advances that row's `clocks.deleted` past the recorded stamp →
     exact-equality guard refuses forever (S4a, `undo.rs:2330`);
   - a Deck delete-push echo whose `last_modified` exceeds the local
     delete stamp (peer server-side write in the push window, or clock
     skew) advances the board's stamp the same way (§3.2).
5. **Deck post-push remains genuinely cross-device-unrecoverable**
   (OD-1's ruled unbound posture; #1618 tracks recreate-and-push): M's
   rows stay tombstoned and M's stranded creations unreachable —
   present on M, visible nowhere but A.

So the honest statement for the operator: **the data is safe; the undo
is not.** The design problem is not "enumerate what was lost" — nothing
is lost — it is "make the undo's liveness win the fold everywhere and
let undeletes propagate through the ingest", which is exactly what the
companion plan designs.
