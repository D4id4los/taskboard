# Chunk 1 plan — board-delete undo: C1 board restore re-stamp + C4 watermark guard relaxation

- **Date**: 2026-12-14
- **Status**: stage-1 plan for chunk 1 of the board-delete-undo dispatch
  (three-stage protocol). Branch `feat/undo-board-restore-restamp`, off
  `origin/main` @ `3f42725b6`. Stage 1 only — no code was changed and no
  cargo command was run.
- **Chunk**: design plan §7 item 1 = **C1 + C4**, `taskboard-domain` only.
  Origin documents (read, cited by path — they land on `main` via PR
  #1929 and this branch picks them up at its stage-3 rebase):
  - Design plan (ACCEPTED, operator ruling 2026-12-14, all §6 decisions
    as recommended):
    `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-feat-design-board-delete-undo-no-loss/.artifacts/plans/2026-12-14-board-delete-undo-no-loss-design-plan.md`
    (§2 C1, §2 C4, §3, §4, §5, §7 item 1 are this chunk's scope).
  - Evidence report:
    `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-feat-design-board-delete-undo-no-loss/.artifacts/reports/2026-12-14-board-delete-undo-interleaving-report.md`
  - Operator rulings: #1617 and #1645 comments, 2026-12-14 ("I approve
    your board delete undo design as recommended"). Prior rounds cited by
    the design: wave-1 design report 2026-11-28, recovery plan
    `.artifacts/plans/2026-11-29-board-delete-undo-recovery-plan.md`
    (D-3/D2.3), ADR 0004.
- **No UX journey plan** (operator decision OD-F: no verb, badge, view or
  setting changes; receipts byte-identical). **No schema, wire, serde, or
  `StateCommand` change** — asserted in §8 with the verification below.

## 1. Edit sites (anchors re-verified on `3f42725b6`)

All anchors were re-read on this worktree. The design plan's anchors are
accurate except one semantic mis-statement (§1.3 below).

### 1.1 C1 — the board restore re-stamps (`crates/taskboard-domain/src/undo.rs`)

`plan_undo`'s `DeletedBoard` board pre-block, `undo.rs:1341-1374`:

- The verbatim comment is at `undo.rs:1346-1348` ("pre-delete values,
  pre clocks — the D-3 no-re-stamp law; an un-tombstone, never a
  re-creation, so there is nothing to occupy") — this comment states the
  OLD law and must be amended to state the narrowed law (verbatim
  **values**, fresh liveness **stamps**; rationale: a verbatim clock is
  a live row dressed in a dead clock, and every LWW layer reads the
  clock).
- The restore itself: `undo.rs:1368-1373` — inside
  `if let Some((_, restored_row)) = deleted_board.as_ref() {`, after
  `let mut restored = restored_row.clone();` and after the
  `if entry.pushed { restored.remote = None; }` binding posture
  (OD-1, unchanged), insert:
  `restored.clocks.deleted = now;` and `restored.authors.deleted = author;`
  (the two minted values `plan_undo` already carries; the pattern the
  child restore verbs run, `command.rs:4287-4288` task,
  `:4337-4338` stack, `:4426-4427` label — see §1.3).
- Nothing else in `plan_undo` changes: the wire legs
  (`undo.rs:1475`, `:1482`) and the receipt
  (`undo.rs:1544-1555`, `UndoneBoardRestored { entry, board, bound }`)
  are untouched. Existing journal entries benefit automatically — the
  stamp is minted at restore time, never stored in the entry.

### 1.2 C4 — the watermark guard relaxation (`undo.rs`, both composite walks)

Six exact-equality sites, each a single-line in-place change
(`!=` → `<`, see §3) plus a minimal comment touch-up; **line counts are
kept identical** so the mutation-accepted entries below do not shift:

- `InverseClass::DeletedBoard` walk (`undo.rs:2256-2359`):
  board row `undo.rs:2289`; stack member `undo.rs:2309`; task member
  `undo.rs:2330`; label member `undo.rs:2353`.
- `InverseClass::DeletedStack` walk (`undo.rs:2198-2254`):
  stack row `undo.rs:2223`; task member `undo.rs:2246`.

The design plan's ":2289, :2309, :2330, :2353" and ":2286-2355" are
exact on `3f42725b6`. The `DeletedStack` twins (:2223, :2246) are the
design's "its own guard sites".

### 1.3 Precedent verification — a design-plan inaccuracy

The design plan calls the child restore verbs' re-stamp "the exact three
lines the child restore verbs already run, `command.rs:4286-4289`". The
verbs actually run **two** lines — `restored.deleted = false;
restored.clocks.deleted = now;` — and do **not** re-stamp
`authors.deleted` (verified at `command.rs:4285-4289`, `:4336-4339`,
`:4425-4428`; the forward deletes DO stamp authors at
`command.rs:2233`, `:2262`, `:2269`, `:2277`, `:1830`, `:1938`, `:2049`).
Consequences, folded into the design:

- C1 for the BOARD row stamps **both** `clocks.deleted = now` and
  `authors.deleted = author`. The author stamp is load-bearing for the
  board: a never-before-deleted board's pre-image carries
  `authors.deleted = None`, and the fold's author leg is
  `None < Some` (`crates/taskboard-sync-files/src/board_fold.rs:19`),
  so a fresh Some(author) additionally wins any equal-clock duel against
  a witness's authorless re-assertion (design plan §2 C1, report probe 5).
- The CHILDREN are **not** changed in this chunk (their verbs stay the
  two-line re-stamp). This is safe without a child author stamp: a child
  tombstone's stale `authors.deleted` is still `Some(...)`, so the
  `None < Some` leg already protects a restored child at an equal clock.
  Chunk 1 does not touch `command.rs` production code.

### 1.4 Docs

- ADR 0004 (`docs/adr/0004-sync-conflict-policy.org`), the "Tombstone
  defense" paragraph (~line 189: "the tombstone never clears without an
  explicit restore verb (none exists)") and the Echo paragraph: add a
  dated amendment note — the undo IS the restore verb (composite,
  `InverseClass::DeletedBoard`); its restore carries a fresh
  `(clock, author)` stamp that beats older tombstones, and the undo's
  own watermark guard admits any still-tombstoned row at-or-above the
  recorded stamp (silent LWW reconciliation per ruling OD-C/OD-A).
  Cite this plan + the design plan. The historical recovery plan
  (`2026-11-29-board-delete-undo-recovery-plan.md` D-3) is NOT edited —
  accepted plans are historical records; the ADR note is the living
  supersession record.
- No `docs/architecture.org` or CHANGELOG line in this chunk — those are
  chunk 4's docs deliverable (design plan §7 item 4).

### 1.5 Not touched

`command.rs` (production code), `journal.rs` (the
`UndoWatermark`/`EntityStamps` shape at `journal.rs:257`/`:303` is
unchanged — the recorded stamp stays what the forward delete minted; C4
only changes how the guard *compares* it), any other crate, outbox,
receipt enum, `StateCommand` enum, wire codecs.

## 2. Exact semantics — decision table

The undo entry records (unchanged): `PreImage::Board` + child pre-images
(values, verbatim) and a watermark of `EntityStamps::*` holding the
`clocks.deleted` the forward delete minted per row. All stamping happens
at restore time from the injected `Clock` (`now`) and the acting actor
(`author`).

| Aspect | C1 + C4 semantics |
|---|---|
| Board row `deleted` | `false` (verbatim pre-image; unchanged) |
| Board row values (title, colour, archived, remote-binding except OD-1's pushed→unbound) | verbatim pre-image (unchanged) |
| Board row `clocks.deleted` | **fresh** `now` from the injected clock (C1) |
| Board row `authors.deleted` | **fresh** acting `author` (C1; see §1.3) |
| Board row binding | unchanged: kept pre-push, `None` post-push (OD-1, `undo.rs:1370-1372`) |
| Child rows (stacks, tasks, labels) | unchanged behaviour: already re-stamp `clocks.deleted = now` via their verbs; values verbatim; `authors.deleted` rides stale-Some (§1.3 — not changed) |
| Rule rows | unchanged: verbatim resurrect, no stamps (D19) |
| Journal entry / inverse | unchanged: no new recorded fields; watermark shape unchanged; legacy entries benefit automatically (C1 mints at restore time) |
| Guard: row absent | refuse typed `TargetNoLongerInvertible { entity, field: Deleted }` (unchanged shape) |
| Guard: row live again | refuse typed, same variant (repeat-undo; or someone else restored it) |
| Guard: row tombstoned, stamp == recorded | **proceed** (was: proceed — unchanged) |
| Guard: row tombstoned, stamp > recorded (echo-advance, in-window peer delete) | **proceed** (was: refuse forever) — the undo's fresh stamp reverses the newer tombstone by LWW (rulings OD-A/OD-C) |
| Guard: row tombstoned, stamp < recorded (defensive; unreachable by merge monotonicity — every tombstone merge maxes) | refuse typed (kept as a defensive leg) |
| Applied to | all six sites: board + stack + task + label in the `DeletedBoard` walk; stack + task in the `DeletedStack` walk |
| Redo after a re-stamped restore | unchanged code path: `plan_redo_to` re-runs the delete cascade with fresh clocks that beat the restore's stamps; propagates normally (design §5 risk 5 — no change, pinned by the existing `redo_of_undone_delete_board_re_arms_the_confirm`) |
| Second undo of the same entry, immediately (row live) | refuses typed (unchanged; new test pins it) |
| Undo → redo → undo again | **newly proceeds**: the redo's fresh tombstone stamp is ≥ the recorded watermark, and the row is still tombstoned — under the old exact-equality law this refused permanently; the new law reconciles by stamp. Pinned by a new test (§5, N6) |

## 3. The guard change, precisely

Each of the six sites currently reads:

```rust
if !current.deleted || current.clocks.deleted != clocks.deleted {
    return Err(refuse(entity, UndoField::Deleted));
}
```

New (single line, same line count):

```rust
if !current.deleted || current.clocks.deleted < clocks.deleted {
    return Err(refuse(entity, UndoField::Deleted));
}
```

with the walk's header comment amended: the recorded stamp is a lower
bound, not an equality demand — refuse iff the row is absent, **live
again**, or (defensively, unreachable by tombstone-merge monotonicity)
tombstoned on a strictly *older* stamp than recorded; any
at-or-above tombstone is the same liveness episode possibly
echo-advanced or peer-deleted-later, and the undo's fresh stamp
reconciles it by LWW.

**Safety argument** (two sentences): an undo can only overwrite a row
that is *still tombstoned*, because the relaxed guard refuses every
non-tombstoned row exactly as before — the predicate it relaxes is
only the stamp comparison between two tombstones. Since restore is the
only path from tombstone to live, a live pre-imaged row can only mean
"already restored" (repeat undo / a concurrent restore), which is the
honest typed refusal; and a still-tombstoned row's stamp can only have
advanced (engine tombstone writes and both lanes' merges only max
`clocks.deleted` — report §1.4, `merge.rs:2637`), so at-or-above admits
exactly "our own episode's tombstone, possibly echo-advanced
(`adopt_board_after_delete_push`, `merge.rs:2617-2643`) or superseded by
a later peer delete", both of which the ruled LWW answer (OD-A/OD-C)
says the undo's fresh stamp reverses. A row that is live "for a
different reason" cannot exist: ids are freshly minted (no id reuse →
no create can occupy a pre-imaged row), and no verb except restore
clears a tombstone (ADR 0004 tombstone defense).

## 4. Existing tests asserting the OLD law — law changes, not weakenings

All in `crates/taskboard-domain/src/undo/tests.rs` (8674 lines on
`3f42725b6`):

1. **T1a — `undo_of_delete_board_restores_subtree_pre_push`**
   (`tests.rs:4034`): asserts `assert_eq!(h.disk.boards[&board],
   pre_board)` (~:4089, "whole-row equality with the pre rows, the D-3
   no-re-stamp law"). Change: scope the board assertion to "values
   verbatim, stamps fresh" — the exact shape the stack/task/label
   assertions in the SAME test already use (`expected_stack.deleted =
   false; expected_stack.clocks.deleted = <actual>;` plus
   `assert_ne!` on the clock). Reason it is a law change: the operator
   ruled C1 (design plan §2 C1, law change recorded there; the D-3 law
   itself narrows for the board row only). The test keeps every other
   assertion (outbox, receipt, rule verbatim, children) — nothing is
   deleted, one assertion is re-derived from the new law.
2. **T1b — `undo_of_pushed_delete_board_restores_unbound`**
   (`tests.rs:4153`): asserts `board_row` (pre_board with
   `remote: None`) whole-row equality (~:4219). Same amendment as T1a
   (values verbatim + `remote: None` + fresh stamps). Also the home of
   the stray `PROBE-BATCH` `eprintln!` (`tests.rs:4191-4196`, backlog
   **#1930**) — chunk 1 removes it in passing since the test is already
   being edited (out-of-scope-but-free; reported in #1930).
3. **T4 — `delete_board_undo_refuses_on_newer_foreign_board_write`**
   (`tests.rs:4248`): moves the board's `clocks.deleted` forward
   (`ts(h.now + 9_999)`) and asserts typed refusal + unchanged
   state + unchanged journal. Under C4 this scenario PROCEEDS (ruling
   OD-C: silent LWW reversal; risk §5.2 makes it a conscious ruling).
   Re-pin: rename to
   `undo_of_delete_board_reverses_a_newer_foreign_board_stamp`
   and assert the undo now applies: board row live again with fresh
   stamps, subtree restored, receipt `UndoneBoardRestored`. This is a
   law change authorized by operator ruling, not a weakening — the old
   assertion pinned the divergence-trap law the operator explicitly
   replaced.
4. **Unchanged and still correct** (verified against the new predicate):
   `undo_of_a_deleted_board_refuses_when_a_child_stacks_tombstone_does_not_stand`
   (`tests.rs:7648`), `..._child_tasks_...` (`:7671`),
   `..._child_labels_...` (`:7695`) — they make a child row LIVE, which
   the new guard still refuses typed; `legacy_ceremony_entry_for_delete_board_still_refuses`
   (`:3985`) — facts-based refusal, untouched by C4;
   `board_edit_undo_refuses_on_newer_foreign_board_write` (`:3898`) —
   the edit-class watermark (different fields), untouched.

## 5. New tests (lowest layer — beside the code, `undo/tests.rs`)

Named per `docs/testing_strategy.org` §9 conventions; each new pure
predicate change is covered at its boundary (§7):

- **N1 `undo_of_delete_board_proceeds_after_an_in_window_child_delete`**
  (report S4a): delete board; advance ONE task's `clocks.deleted` past
  the recorded stamp (the harness's direct-disk pattern, as T4 does);
  undo now proceeds — the later undo stamp reverses the peer delete at
  the fold; assert subtree live + typed-no-refusal.
- **N2 `pushed_undo_of_delete_board_proceeds_after_an_echo_advanced_stamp`**
  (report §3.2 echo defect): the T1b seed + simulate the echo advance
  the way `adopt_board_after_delete_push` would (board `clocks.deleted`
  moved past the recorded stamp, binding cleared, `pushed = true`);
  undo proceeds, restores unbound.
- **N3 `undo_of_delete_board_refuses_when_the_board_is_already_live`**
  (repeat-undo): delete → undo → undo again; second undo typed
  `TargetNoLongerInvertible { Board, Deleted }`, zero actions.
- **N4 `undo_of_delete_board_refuses_when_the_board_row_is_absent`**:
  remove the board row from `h.disk.boards` post-delete; typed refusal.
- **N5 `undo_of_a_deleted_stack_proceeds_after_an_in_window_task_delete`**
  — the `DeletedStack` twin of N1, pinning the relaxed walk at stack
  grain (one test; the stack-row/task-member legs share the predicate).
- **N6 `undo_after_a_redo_proceeds_on_the_redos_own_stamps`** — the
  §2 "undo → redo → undo" consequence: under the new law the second
  undo proceeds (redo's fresh stamp ≥ watermark, row still
  tombstoned). Pins the pair-of-laws posture (design §5 risk 5) at
  domain grain; the full undo→redo→sync→peer round trip stays in chunk
  4 as the design assigned it.
- **Boundary micro-tests for the guard predicate** (may be one
  table-driven test or three): at-stamp proceeds (already pinned by
  T1a), above-stamp proceeds (N1/N2), just-below-stamp refuses typed
  (the defensive leg — construct by *lowering* a child's
  `clocks.deleted` below the recorded stamp on disk), live refuses
  (N3 + the three existing child-live tests), absent refuses (N4).

**Which report probes this chunk flips** (probes lived only in the
design round's throwaway file; their inverted forms land as pinned tests
in chunks 2/3/4 per design §7):

| Probe (report §2) | Chunk 1 (C1+C4) |
|---|---|
| 1 `restored_board_loses_the_fold_to_its_own_tombstone` | **flips** — C1's fresh `false@t2` beats `true@t1` at the fold |
| 6 `files_ingest_re_tombstones_a_restored_board` | **flips** — the local restored row is now `false@t2`, so `merge_board_pair` keeps it live (probe inputs change with C1; the merge itself is untouched) |
| 2 `restored_children_win_the_fold` | already green, stays green |
| 3, 4 (peer edit / fresh rows survive) | already green, orthogonal |
| 7 `files_ingest_pair_merge_keeps_seen_deletes` | waits for **chunk 2 (C2)** — the ingest OR is untouched here; until then a witness keeps its children tombstoned (the #1645 asymmetry) |
| 5 `equal_clock_duel_content_tiebreak_prefers_the_tombstone` | the fold result is unchanged as written, but the hazard is only *manufacturable* via probe 7's OR clock-max — practically disarmed by chunk 2; chunk 1's board author stamp additionally covers the authorless-leg case for the board row |

So: chunk 1 alone kills the restoring device's self-revert (probes 1/6)
and both permanent-refusal bricks (S4a, echo-advance); full witness
convergence waits for C2 (chunk 2) and the publish window for C3
(chunk 3).

## 6. `scripts/mutation-accepted.txt` — accepted-line risk

Accepted entries in the touched file (`undo.rs`), with current lines:

| Line | Entry | Risk |
|---|---|---|
| `:343:63` | habit match guard (`journaled_habit_event_images`) | none — above all edits |
| `:1394:13` | `plan_undo` event-inverse match arm delete | **shifts DOWN** by the lines C1 adds (≈ +7: 2 code + ~5 comment) — stage 2 renumbers editorially |
| `:1518:72`, `:1536:84` | `plan_undo` outbox retain `!=`→`==` equivalents | **shift DOWN** by the same delta (they are past the C1 insert at :1368-1373) |
| `:3684:9`, `:3697:27` (×2), `:3844:15`, `:3845:18` (×2) | walk/redo planner equivalents | **shift DOWN** only if the guard-block comment edits add lines — keep every guard comment edit line-count-neutral (in-place reword, no added lines) so these do NOT move; if stage 2 must add a line, renumber all six by the delta |

`command.rs` entries (`:1279`, `:2381`, `:2395`, `:3648`) are unaffected
(no production edit there). **Direction summary**: stage 2 adds ~7 lines
inside `plan_undo` before line 1394 → entries at 1394, 1518, 1536
renumber +7 (approx — exact delta measured at edit time); the six guard
edits are single-token replacements with line-count-neutral comment
rewords, intended to shift nothing. Stage 2 renumbers; never adds or
drops an entry (the `!=`→`<` guard change does not retire any accepted
entry — none of the six sites has an accepted entry).

## 7. Mutation coverage (domain crate is mutation-tested in CI)

Every changed/new pure predicate is boundary-killed:

- `<` vs `>=`/`==`/`<=` mutants at each of the six guard sites: killed by
  the at-stamp pin (T1a/T1b, pre-existing) + above-stamp proceeds
  (N1/N2/N5) + just-below refuses (§5 boundary test) + live refuses
  (N3 + three existing child-live tests) + absent refuses (N4). One
  full boundary set at board grain; the child/stack sites share the
  predicate — one below-stamp case at task grain suffices for the
  member legs (AGENTS §5: one behavior, one test, lowest layer).
- The C1 insert (`clocks.deleted = now` / `authors.deleted = author`):
  mutants that delete a line or substitute the minted value are killed
  by T1a/T1b's new "stamps fresh" assertions (`assert_ne!` vs pre,
  equality with the harness's observed `now`/`author`).
- No new accepted entries: every mutant above is expected killed; if a
  survivor appears, stage 2 documents it as an equivalence candidate in
  the PR body — acceptance is the reviewer's call, never silent.

## 8. Commit structure, gates, invariants

- **No deliberately red commits** (2026-12-13 operator ruling): stage 2
  lands one or two green commits with red-run evidence in the body —
  i.e. the body cites the interleaving behaviours (S4a refusal /
  echo-advance refusal) observed on `main` and the new passing tests,
  without ever committing a failing tree.
- Suggested: commit 1 `feat(domain): re-stamp the board restore's
  liveness in the DeleteBoard undo (C1)` — C1 + T1a/T1b amendments + the
  `PROBE-BATCH` removal (#1930); commit 2 `feat(domain): admit
  at-or-above stamps in the composite undo watermark guards (C4)` —
  six guard sites + T4 re-pin + N1–N6. Both build and pass hooks alone.
- **Invariants asserted** (stage 2 states them in the PR body): no
  schema/migration (`crates/taskboard-storage-sqlite` untouched); no
  wire/serde shape change (`board_payload.rs` codecs untouched; the
  `UndoWatermark` serde at `journal.rs:259-268` untouched); no
  `StateCommand` variant added or changed; receipt enum untouched;
  `taskboard-domain` stays network/UI/runtime-free.
- Gate discipline (restated verbatim for stage 2): every agent-launched
  `cargo` invocation routes through `scripts/memory-gate.sh <command>`;
  the full quality-gate block runs via `scripts/run-quality-gates.sh`
  (never invoke `scripts/run-quality-gates.sh` without a command
  argument); never `--no-verify` on commits; no local coverage trio —
  CI's Code Coverage job is the oracle (operator ruling 2026-12-04).

## 9. SonarCloud duplication risk

`undo/tests.rs` is 8674 lines of closely-shaped journey tests; the new
N1/N2/N5 will structurally resemble the existing delete-undo journeys
(repeated seed → delete → tamper → undo → assert blocks). Mitigations
for stage 2: reuse the existing `Harness`/`seeded_stack`/`bind_board`
fixtures rather than copying their bodies; keep each new test's
assertion block distinct (different tamper site and different asserted
terminal state); if Sonar flags a block, extract a small local helper
for the "advance a row's deleted stamp on disk" tamper (used by T4's
re-pin, N1, N2, N5, and the below-stamp boundary test) — one helper,
five callers, no duplicated blocks. Acceptable floor: the existing file
already carries similar-shape pairs; do not refactor unrelated tests.

## 10. Out-of-scope findings

- **#1930** (opened): stray debug `eprintln!("PROBE-BATCH: …")` in
  `undo_of_pushed_delete_board_restores_unbound`
  (`undo/tests.rs:4191-4196` on `main`). Chunk 1 removes it in passing
  while editing that test; the issue records the finding.

## 11. Stage-2 prompt (paste-ready)

> Work only in worktree
> `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-feat-undo-board-restore-restamp`
> on branch `feat/undo-board-restore-restamp`. Implement chunk 1 of the
> board-delete-undo dispatch exactly as planned in
> `.artifacts/plans/2026-12-14-board-delete-undo-chunk1-restamp-guard-plan.md`
> (commit it on this branch — it carries the authoritative anchors,
> decision table, test list, and mutation-accepted renumbering plan).
> Scope: `crates/taskboard-domain` only — C1 (board restore re-stamp,
> `undo.rs:1368-1373`, both clock and author slots per plan §1.3) and C4
> (six guard sites `undo.rs:2289, :2309, :2330, :2353, :2223, :2246`,
> `!=` → `<` with line-count-neutral comment rewords) + the ADR 0004
> amendment note (plan §1.4) + test amendments T1a/T1b/T4 and new tests
> N1–N6 plus the below-stamp boundary test (plan §§4–5), including the
> `PROBE-BATCH` eprintln removal (#1930). Renumber
> `scripts/mutation-accepted.txt` entries editorially per plan §6; never
> add or drop an entry. Gate discipline: every cargo invocation via
> `scripts/memory-gate.sh <command>`; the full gate block via
> `scripts/run-quality-gates.sh`; never `scripts/run-quality-gates.sh`
> without a command argument; never `--no-verify`; no local coverage
> trio (CI's Code Coverage job is the oracle). No deliberately red
> commits — one or two green commits, red-run evidence in the bodies
> (plan §8). No push, no PR — hand off at green gates; the dispatcher
> owns the PR. Report: commit SHAs, gate output summary, the exact
> mutation-accepted renumber delta, and any anchor drift.
