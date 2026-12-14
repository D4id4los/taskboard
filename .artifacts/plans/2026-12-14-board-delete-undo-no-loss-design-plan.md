# [Design Plan — ACCEPTED] Board-delete undo with zero data loss (#1617, #1645)

- **Date**: 2026-12-14
- **Status**: **ACCEPTED — operator ruling 2026-12-14** ("I approve
  your board delete undo design as recommended", recorded on #1617 and
  #1645): every §6 decision is taken as recommended (A–F). The §7 chunk
  list is dispatchable.
- **Kind**: design-stage proposal — the recommended design, its
  behaviour per interleaving, cost, risks, rejected alternatives, and
  the decisions that are genuinely the operator's. No code. **The chunk
  list (§7) is written but not dispatchable until the §6 rulings
  land.**
- **Origin (normative)**: operator direction on #1617, 2026-12-14 —
  "I do not want to show the user what was lost, I want the system to
  not lose edits … no user data is lost, and the user has no need to be
  informed about it." Evidence base:
  `.artifacts/reports/2026-12-14-board-delete-undo-interleaving-report.md`
  (§ references below are that report's). Prior rounds: wave-1 design
  report 2026-11-28 (OD-1..OD-5), recovery plan 2026-11-29 (D1..D9),
  ADR 0004 (conflict policy), ADR 0020 (files substrate,
  current-state v1), ADR 0022 (author clocks).

## 1. The invariant, in one sentence

**Liveness is an ordinary per-field clock duel end-to-end**: the undo
stamps the restored rows' tombstone-clearing with a fresh clock exactly
like the child restore verbs already do (board row included), the
files-lane ingest duels `deleted` by clock instead of OR-ing it, the
restore's wire batch publishes the whole restored subtree immediately,
and the watermark guard accepts any still-tombstoned row at or above
the recorded stamp — so every peer, witness or not, converges live by
the ordinary fold, with no report.

The one-sentence law for reviewers: *an undelete carries a fresh
`(clock, author)` stamp and must be able to beat any older tombstone at
every layer it crosses — fold, ingest, and guard.*

## 2. The four changes (files and functions)

### C1 — The board restore re-stamps liveness (amends the D-3 law for the board row)

`crates/taskboard-domain/src/undo.rs`, `plan_undo`'s board pre-block
(:1355-1374): after cloning the verbatim `PreImage::Board` payload,
stamp `restored.clocks.deleted = now` and `restored.authors.deleted =
author` (the exact three lines the child restore verbs already run,
`command.rs:4286-4289` / `:4337-4339` / `:4426-4428`). Values stay
verbatim; only the tombstone-clearing slots are fresh — the same split
the children have had since chunk 2 landed. The wire then carries
`deleted:false@t2/by-Some(author)`, which beats every in-fold tombstone
of the episode (report §2 probe 1 inverted; the author slot additionally
wins any equal-clock duel against a witness's authorless re-assertion,
per the `None < Some` leg, `board_fold.rs:19`).

Effect: R2 and R3's board leg die — no device, A included, re-tombstones
the restored board, because there is no older-clock tombstone left to
win with.

**Law change, recorded**: this narrows the D-3 no-re-stamp law for the
BOARD row only (the recovery plan D2.3: "payload verbatim … pre
clocks"). The law's own rationale — "an un-tombstone, never a
re-creation, so there is nothing to occupy" — is untouched; what
changes is the recognition that a verbatim *clock* is not an
un-tombstone on the wire: it is a live row dressed in a dead clock, and
every LWW layer reads the clock. The children have re-stamped since
chunk 2; this makes the board consistent with its own subtree. Existing
journal entries benefit automatically (the stamp is minted at restore
time, not stored in the entry).

### C2 — The files-lane ingest duels `deleted` by clock (the OR fix)

`crates/taskboard-domain/src/reconcile.rs`: `merge_stack_pair`
(:301), `merge_label_pair` (:363), `merge_task_pair` (:470) gain an
ingest-vs-absorb distinction on the single `deleted` leg — e.g. a
`deleted_duel: DeletedDuel` parameter (`Absorb` keeps today's OR;
`Ingest` resolves `deleted` by `authored_remote_wins(bound.clocks.deleted,
bound.authors.deleted, local.clocks.deleted, local.authors.deleted)`,
ties keep local, and takes the winner's author slot), with the ingest
callers (`pipeline.rs:1961`, `:1971`, `:1980`) passing `Ingest` and the
duplicate-collapse callers (`reconcile.rs:218`, `merge.rs:2038`) keeping
`Absorb` unchanged. `merge_board_pair` needs nothing — its `deleted`
leg is already the clock duel (:340).

Effect: a strictly newer wire undelete resurrects a witness's
tombstoned rows, so S6's every ordering converges live (report §3.1
S6 table). The tie keeps the pinned delete-on-tie direction, matching
`authored_tombstone_wins`' "a tie never deletes" posture
(`merge.rs:152-161`) and the fold's strict-`>` fairness pin. The probe-5
equal-clock hazard cannot arise: the OR's clock-max was what manufactured
the `t2`-vs-`t2` tie; with the duel, a witness's re-assertion keeps its
older `t1` clock and loses to the restore's `t2` before any tiebreak.

**Consistency argument**: the wire fold already resolves `deleted` by
clock (P5) — today's ingest OR overrules the layer below it (the wire
says live, the engine keeps it dead). C2 removes that contradiction;
ADR 0004's R3/R5 already describe deletion as a clocked duel (Deck lane:
`merge.rs:2225-2237`, R5 :602-609), so the files ingest becomes the
same rule ADR 0004 states, rather than a new one. The `Absorb` leg
keeps the duplicate-collapse semantics the OR was designed for
(report §1.4).

### C3 — The restore's wire batch publishes the whole subtree

`crates/taskboard-sync-files-nextcloud/src/board_cycle.rs`, the chunk
emitter's dirty-set walk (:1146-1176): a group whose target is
`FlushBoardAppData(board)` on a files-owned board materializes the
board row **and every live stack / label / task of the board**
(the subtree walk the pushed-batch filter already derives at
`undo.rs:1496-1513`). The Deck lane's `FlushBoardAppData` is untouched
(it stays the sidecar flush, `push.rs:499-510`). Without C3, a
resurrecting peer sees the board come back **empty** until the
restoring device's next boot/16-chunk snapshot (report §1.3) — a
user-visible wrongness that no receipt would explain, and the reason C3
is load-bearing rather than cosmetic.

Effect: the fresh `false@t2` stamps of every restored child reach the
fold in the same cycle the board row does; convergence is bounded by
one sync cycle, not by the snapshot cadence.

### C4 — The watermark guard accepts at-or-above stamps

`crates/taskboard-domain/src/undo.rs`, the `DeletedBoard` guard walk
(:2286-2355): replace the four exact-equality checks (`!=` at :2289,
:2309, :2330, :2353) with: refuse iff the row is absent or **not
tombstoned** (nothing to undo — the repeat-undo refusal keeps its
shape), otherwise proceed; the recorded stamp becomes a lower bound,
not an equality demand (`clocks.deleted < recorded` is unreachable by
merge monotonicity — every tombstone merge maxes — and if a defensive
`<` is ever observed it still refuses). The same relaxation applies to
the shared `DeletedStack` walk (its own guard sites) so the composite
family stays uniform.

Effect: the two permanent-brick defects die —

- an in-window peer child-delete no longer refuses the undo forever
  (S4a): the undo proceeds and the later undo stamp reverses the peer's
  delete at the fold (the same outcome as S4b, instead of a permanent
  typed refusal with no recovery path);
- the Deck echo-advance no longer bricks the pushed-case undo (report
  §3.2): an echo-advanced stamp is ≥ the recorded one, which is now
  acceptable — and correct, because the echo is our own delete coming
  back, not a different delete.

What the guard still refuses (typed, transient, retryable): the row
absent (pruned), or the row live (already restored — the repeat-undo
case). Both are honest "nothing to undo here" states, not bricks.

## 3. Behaviour per interleaving after C1–C4

Same devices and vocabulary as report §3. "Undo wins"/"delete wins"
always means the strictly newer intent, by the ordinary LWW fold —
never a special case.

| Interleaving (report §3) | Files lane after the design | Deck pre-push | Deck post-push |
|---|---|---|---|
| S1 peer edits an existing task | M's edit wins its field duel and is **visible on every device** (board live everywhere: C1 kills the board's fold loss, C2/C1 kill the witness tombstones) — all three regimes R1/R2/R3 collapse into R1 | clean today; stays clean (M's write flows via the server) | A holds the only live copy; M's edit sits in M's tombstone row, recoverable there by `RestoreTask`; unchanged by this design (see OD-E) |
| S2 peer creates new stack/task/label | fresh rows fold live and are **visible everywhere** | clean; stays clean | M-local creation stays stranded on M (live row under tombstoned ancestors, op queued) — unchanged (OD-E) |
| S3 peer edits the board row | M's rename/colour wins its field duel everywhere; visible everywhere | clean; stays clean | M's rename lands in M's tombstone values; A's restored pre-image title is the only live copy |
| S4 peer deletes a task in-window | both sub-cases converge to the same rule: the **later** intent wins — before-the-undo (S4a) the undo's fresh stamp reverses the peer delete at the fold; after-the-undo (S4b) unchanged (already LWW-correct); no refusal, no brick | M's pushed card delete wins at A's next pull (R3 absence re-tombstones the restored task — correct: the peer's delete is real); unchanged | M's delete of a live-on-M row is local; A's copy keeps the task live (wire-silent) |
| S5 fresh device | adopts the fold: board + content **live** (the fold no longer carries the episode's tombstones once A's post-undo publish lands; even pre-publish, the fold's `true@t1` loses to the chunk's `false@t2` — C1 — and F's ingest resurrects — C2) | adopts the live server board | nothing to adopt (unbound restore) — unchanged (OD-E) |
| S6 witness (delete reached M before the undo) | M resurrects on its first post-undo ingest (C2: `false@t2` beats `true@t1`); M's re-assertion hazard is gone (the OR no longer maxes M's clock to t2); A never re-tombstones (C1) — **converges live everywhere in one cycle** (C3 bounds the window) | M never witnessed anything (delete never pushed) — clean | M stays tombstoned; M cannot be reached by A's restore (unbound posture) — unchanged (OD-E) |
| A-undo vs M-wants-it-deleted (genuine disagreement) | whichever intent is **strictly later** wins everywhere: M re-deletes after the undo → M's fresh tombstone beats the restore's stamp at the fold and the ingest duel → the board re-deletes normally (the forward verb's own cascade), including over A's restored content — no conflict UI, no receipt, exactly the LWW behaviour any normal board delete already has | same shape | A's restore is local; M's delete never sees it |

**Where the requirement cannot be met honestly**: the Deck post-push
column. After the delete push, the server board is gone and no wire
exists that could carry a resurrection to M or F; the undo is local-only
by OD-1's ruled posture. The design's zero-loss claim is therefore
exactly: **no loss, and no unreachable-on-any-device window, on the
files lane and the Deck pre-push lane; on the Deck post-push lane the
data is never lost but stays visible only on the restoring device until
#1618's recreate-and-push lands.** Narrowing the claim here is honest —
promising cross-device resurrection without a server board would be
false.

## 4. Cost

| Change | Size | Notes |
|---|---|---|
| C1 board re-stamp | S | ~4 lines in one block + test amendments |
| C2 ingest duel | S–M | one parameter + 3 leg rewrites + 2 caller updates + tests; the D-BF9 one-merger law is kept (a parameter, not a fork) |
| C3 subtree publish | S | one match arm's materialization in the chunk emitter + tests |
| C4 guard relaxation | S | 4 comparison sites (+ the `DeletedStack` twins) + tests |
| Docs | S | ADR 0004 amendment note (board tombstone defense + files ingest duel), ADR 0020 note (restore publishes the subtree), CHANGELOG |
| **Total** | **M** | domain-heavy, no schema/migration, no serde shape change, no new commands or errors |

Legacy journals: unaffected (C1 stamps at restore time; C4 reads
current rows; no entry shape changes). Snapshots (`s9/s31` family):
only if an assertion pins the board row's verbatim clocks — re-pin with
cause. The receipt variant `UndoneBoardRestored` is untouched.

## 5. Risks

1. **The `Absorb`/`Ingest` split (C2) is the precision risk**: passing
   `Ingest` where `Absorb` belongs would let an absorbed duplicate's
   undelete resurrect it (the crash-window collapse and the series-twin
   survivor merge keep OR). Mitigation: the two duplicate callers are
   pinned by their existing tests; new tests pin the split both ways.
2. **C4 admits undo-after-foreign-re-delete**: if a peer genuinely
   re-deleted the board before A's undo, the undo now proceeds (it used
   to refuse forever) and reverses the peer's delete by stamp. That is
   the ruled LWW answer (OD-A below), but it is a behaviour change from
   "typed refusal" to "silent reversal" — it must be a conscious ruling,
   not a side effect.
3. **C3 grows one chunk to O(subtree)** for the undo cycle: bounded,
   one-time, and exactly the shape a boot snapshot already publishes.
   A kiosk-scale board (hundreds of rows) is one chunk of the size the
   snapshot path already amortizes.
4. **The transient visibility window** (restore → first sync cycle) is
   not closed by any of this: until A's next cycle publishes, peers
   keep their pre-pull view. That is ordinary offline-first lag, not a
   loss window; C3 only bounds what happens *after* the publish.
5. **The redo path** (OD-3) re-runs the delete cascade with fresh
   clocks that beat the restore's stamps — re-delete propagates
   normally. The symmetric law (delete also carries fresh stamps) is
   already true; no change needed, but the tests must pin the
   undo→redo→sync→peer round trip so the pair of laws is anchored.

## 6. Decisions that are the operator's (each: recommendation + trade-off)

**OD-A — the disagreement rule (A undoes; M wants it deleted).**
Recommendation: silent LWW — the strictly later intent wins; either
user re-runs their intent and wins again. Trade-off: no conflict UI and
no receipt (the operator's direction forbids informing), so the loser
of the duel learns only by watching the board vanish or return. The
alternative — asking or locking — is a new user-visible capability and
would need a UX journey plan plus a conflict model; it is out of scope
by the operator's own framing.

**OD-B — amend the files-lane ingest deletion rule (C2).**
Recommendation: yes — the ingest should agree with the wire fold it
consumes (both are clock duels), and ADR 0004 already states deletion
as a duel on the Deck lane. Trade-off: the OR was shipped as part of
the files-lane conflict policy; this amends a landed rule (ADR 0004
note required) to close an internal contradiction. The alternative
(keep OR, re-stamp louder) cannot work: the OR ignores the clock
entirely, so no stamp can beat it.

**OD-C — relax the watermark guard (C4), accepting silent reversal of
an in-window peer delete (S4a).** Recommendation: yes — the refusal is
permanent, unretryable, and unrecoverable by the user (no
`RestoreBoard` verb), which is strictly worse than the reversal.
Trade-off: the guard's exact-equality was the all-or-nothing
divergence trap; relaxing it means the undo no longer refuses when the
subtree was touched — it reconciles by stamps instead. The typed
refusal survives for the honest cases (absent row, already-live row).

**OD-D — publish the restored subtree in the undo's own cycle (C3).**
Recommendation: yes — without it a resurrecting peer shows an empty
board for up to a snapshot cadence. Trade-off: one O(subtree) chunk per
undo; the flush op's Deck-lane meaning is untouched.

**OD-E — the Deck post-push boundary.** Recommendation: accept and
state it — cross-device resurrection there stays impossible until
#1618's recreate-and-push; the zero-loss claim is scoped to the files
lane + Deck pre-push (§3's honest narrowing). Trade-off: on that lane
a peer keeps seeing the board deleted while the data lives on A — the
OD-1 posture the operator already ruled; this design does not regress
it and does not pretend to fix it.

**OD-F — UX journey plan: not needed.** The design adds no verb, badge,
view, or setting; every surface (receipts, confirm strips, CLI refusals,
toast rows) stays byte-identical, and the deltas it makes (an undo that
used to self-revert now sticks; a refusal that used to be permanent now
reconciles) are restorations of the already-shipped capability's
intended behaviour, not new user-visible capabilities. Per AGENTS §7
the journey-plan trigger is new/changed user-visible capability —
engine/sync internals are exempt. Flagged for the operator only because
the *observable* behaviour of sync changes (boards stop vanishing);
if the operator disagrees, the journey plan is a small add-on after the
rulings.

## 7. Chunk list (after the §6 rulings; dispatch plan to follow)

1. `feat/undo-board-restore-restamp` (C1 + C4, domain): the re-stamp,
   the guard relaxation (both composite walks), test amendments (T1's
   whole-row-equality pin scoped to "values verbatim, stamps fresh"
   — a law change, not a weakening; T4's refusal test re-pinned to the
   new refusal cases), new tests: undo-after-in-window-child-delete
   proceeds; undo-after-echo-advance proceeds; repeat-undo and
   absent-row still refuse typed.
2. `feat/files-ingest-deleted-duel` (C2, domain): the `DeletedDuel`
   parameter, ingest callers flipped, duplicate callers pinned `Absorb`;
   the probe suite's inverted forms land as the pinned tests
   (resurrection propagates through a witness ingest; equal-clock tie
   keeps local-deleted); ADR 0004 amendment note.
3. `feat/files-undo-subtree-publish` (C3, transport): the
   `FlushBoardAppData` subtree materialization on the files emitter;
   test: the undo's chunk carries board + all live children; Deck-side
   pin: the same op still materializes sidecar-only.
4. `test/sync-undo-interleaving-table` (C1–C3 cross-lane
   characterization): the report §3 table's files-lane rows as
   engine-level tests (delete → undo → publish → fold → ingest per
   ordering), plus the undo→redo→peer round trip (§5 risk 5); docs
   (CHANGELOG, architecture line).
