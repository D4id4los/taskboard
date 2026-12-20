# Non-Pause Habit Writes Stamp the Row's Author Slot — Implementation Plan (#2054)

- **Date:** 2026-12-20
- **Branch:** `fix/domain-habit-writes-stamp-author`
- **Worktree:**
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-domain-habit-writes-stamp-author`
- **Issues:** `#2054` (closes it at merge); boundaries with sibling PR
  `#2057` (the pause arm, not landed) and open question `#2056` (the
  pause-undo inverse posture) are recorded in §8.
- **Ruling:** none required — the direction (the planners come UP to
  the model) is settled by existing house law, not by this plan:
  the fold model's identity law states a model "whose devices write
  without their author would manufacture divergence the real writers
  cannot" (`crates/taskboard-domain/src/merge.rs:8191-8196`) — the
  model encodes the writer law the real planners must follow; PR #2057
  already stamps the pause arm on exactly that reasoning; and the
  issue's own candidate shape asks for the same stamp on the
  non-pause arms. The one description that could read as a contrary
  ruling — the Decision 46 (#2000) cascade note "no author slot"
  (`command.rs:2438`, `pipeline.rs:1628-1629`, cascade plan
  `.artifacts/plans/2026-12-19-board-delete-cascades-habits-plan.md`
  §"The exact semantics implemented") — is a DESCRIPTION of the
  then-current `DeleteHabit` grammar (which lacked the stamp), not an
  author-slot prohibition: the ruling's question was cascade COVERAGE
  (habits die with the board), its cascade deliberately mirrors
  "the `DeleteHabit` grammar verbatim", and the same cascade stamps
  the task-side `authors.deleted` slots (`command.rs:2418`, `:2425`,
  `:2433`) whenever the direct verb does. Once `DeleteHabit` stamps,
  "verbatim" means the cascade follows. Recorded in §2.6.
- **UX Journey Plan:** exempt — pure domain internals with no surface
  delta (`docs/ux_planning.org:39-40`: "Pure engine/storage/sync
  internals with no surface delta are exempt"). Grep-verified this
  session (§3, V4): the habit row's `by` slot has NO reader outside
  the fold duel, the wire/storage round-trips, and the sqlite persist
  column — no UI model, Slint binding, CLI verb, export, notification,
  or log shows it to a human. The only workspace hits for habit-row
  `by` outside `taskboard-domain` are the sqlite persist write
  (`crates/taskboard-storage-sqlite/src/repo.rs:3663`) and a storage
  round-trip pin (`crates/taskboard-storage-sqlite/tests/roundtrip.rs:3640`).
- **Worktree HEAD at planning:** `d95fba2e4` = `origin/main` tip (the
  line numbers below are re-located on THIS head; PR #2057 is NOT on
  it — §8 names every shared region so the dispatcher orders the
  merges).

---

## 1. Scope & Ruling

Exactly the #2054 defect: the habit fold's whole-row duel ranks rows
by `(effective_clock, by)` (`merge.rs:1568`), the fold model stamps
`habit.by = Some(by)` on EVERY modeled write (merge.rs:8196, blanket
ahead of the `Pause`/`Cancel`/`Edit` match), but the non-pause
habit-row planners never stamp `by` — they move contested clock legs
(title/target/order/deleted/...) while the row's duel-rank author
stays whatever an older write last set, including `None` from an
identity-less boot. Consequence: at an equal effective clock, two
devices' writes tie on the full tuple and BOTH keep local (the
identity-neutral tie) instead of deciding by the author leg; the row's
author is also stale about the last writer. Same class as #1964, edit
family.

The fix: ONE stamp line per real (post-guard) habit-row write in the
SEVEN planner writers of §2.2, the `plan_habit_restore` signature
gaining the `author` seam, one honest comment amendment in the
fold-time cascade's doc comment, and the per-arm planner tests of §5.
That is the entire chunk — `crates/taskboard-domain` only, no
`appdata.rs` edit at all (§3 V5), no `merge.rs` change (§2.5), no
`undo.rs` change (§2.4).

## 2. The fix shape — DECIDED

### 2.1 The stamp (the tracking planners' law and the model's law, habit-row grain)

Every real (post-no-op-guard) habit-row write stamps:

```rust
<row>.by = author.or(<stored>.by);
```

- `author` is `plan_command`'s parameter `author:
  Option<crate::ids::AuthorId>` (`command.rs:1510-1518`), plumbed from
  the engine actor's device identity
  (`crates/taskboard-state/src/actor.rs:291`, doc `:439-442`) — in
  scope at every arm already (the `PauseSeries` arm uses it at
  `command.rs:4502`).
- **Author-first, stored-preserving** — the #1964 decided posture
  (PR #2057, `updated.by = author.or(habit.by)` in the `PauseHabit`
  arm): with an identity the commanding device MUST win the slot (two
  devices writing at the same instant then carry distinct authors and
  the tuple duel decides); with NO identity (the identity-less boot)
  the stored slot survives — a write never erases a known author
  (`None` over `Some` would also WEAKEN the duel rank, `None < Some`,
  and contradict the codebase's identity posture: the emitter lane
  fallback is `habit.by.or(author)` precisely so a known author never
  degrades, `appdata.rs:3170`, `:3175`, `:3220`, doc `:3195`). The
  `Habit.by` doc's leniency line stays true: "`None` here means
  'author unknown', not 'authored by nobody'" (`habit.rs:739-745`).
- This is the tracking planners' moved-leg stamp law ("The moved legs
  stamp `(now, author)`; the untouched legs keep their stored stamps",
  `command.rs:3520-3534`, the AdjustTimeEntry idiom; generalized as
  C3-7) restated at habit-row grain: the habit
  row has ONE author slot — "F1's `by` leg, the stored duel rank"
  (`habit.rs:739-745`) — so a write that moves any contested leg
  stamps the row. No new helper, no second grammar, no `merge.rs`
  change.

### 2.2 Arm inventory — EVERY habit-row writer (V1, verified on HEAD)

`PersistenceAction::UpsertHabit` production emitters, complete:
`command.rs:2454` (cascade), `:3699` (CreateHabit), `:3835`
(UpdateHabit), `:3856` (MoveHabit), `:3907` (HabitReorder), `:4257`
(PauseHabit), `:4280` (DeleteHabit), `:4534` (ConvertSeriesToHabit),
`:4613` (ConvertHabitToSeries retirement), `:4670`
(RestoreHabitPause), `:5028` (`plan_habit_restore`), plus
`pipeline.rs:1653` (the fold-time cascade). The habit-log/time-entry
emitters (`UpsertHabitEvent`, `UpsertHabitTimeEntry`) are different
entities with their own stamp laws — not this class.

| Writer (arm) | No-op guard | Real write | `by` today | This chunk |
|---|---|---|---|---|
| `UpdateHabit` (`command.rs:3705-3845`; the model's `Edit`) | full-row value compare `:3818-3822` (zero-churn repeat) | clone `:3737`, per-leg clock stamps `:3738-3817`, emit `:3834-3837` | untouched (stale) | **STAMP** after the guard, ~`:3823`: `updated.by = author.or(stored.by);` + one comment line |
| `MoveHabit` (`:3846-3861`) | order equal `:3848-3850` | `:3851-3856` | untouched | **STAMP** after `updated.clocks.order = now;` (`:3853`): `updated.by = author.or(habit.by);` + one comment line |
| `HabitReorder` (`:3862-3914`) — NOT named in the issue text; same move class (per-row order renumber) | in-place gaps `:3883-3885`; the `row.order != order` filter `:3903` is the per-row guard | per changed row inside the closure `:3898-3910` | untouched | **STAMP** inside the closure after `updated.clocks.order = now;` (`:3906`): `updated.by = author.or(row.by);` + one comment line |
| `DeleteHabit` (`:4263-4285`) | already-deleted `:4267-4269` | `:4270-4272`, emit `:4280` | untouched | **STAMP** after `updated.clocks.deleted = now;` (`:4272`): `updated.by = author.or(habit.by);` + one comment line |
| `ConvertHabitToSeries` retirement (`:4610-4613`) — NOT named in the issue text; the delete-class tombstone of the conversion composite (`live_habit` typed refuse `:4541` is the guard; the composite is NotUndoable, `undo.rs:885-899`) | n/a (unconditional post-guard retirement) | `:4610-4613` | untouched | **STAMP** after `retired.clocks.deleted = now;` (`:4612`): `retired.by = author.or(habit.by);` + one comment line |
| `DeleteBoard` cascade (`:2443-2455`, Decision 46 #2000) — NOT named in the issue text; the delete-class tombstone of the board's live habits | the `is_live()` filter `:2447` | loop `:2450-2455` | untouched; the comment `:2436-2442` says "no author slot" | **STAMP** after `tombstoned.clocks.deleted = now;` (`:2453`): `tombstoned.by = author.or(tombstoned.by);`; UPDATE the comment parenthetical (`:2437-2439`) so "the DeleteHabit grammar verbatim" names the stamp (§2.6) |
| `plan_habit_restore` (`:5012-5033`; serves `RestoreHabit` `:4676` AND `RestoreHabitsBulk` `:4677-4681` through `plan_restore_bulk` `:4834-4862`) | already-live `:5020-5022` | `:5023-5025`, emit `:5028` | untouched | **STAMP + SIGNATURE**: add `author: Option<crate::ids::AuthorId>` to the signature (`:5012-5017`), `restored.by = author.or(stored.by);` after `:5025`, update BOTH call sites (`:4676`, `:4679`) to pass `author`, one doc-comment sentence (`:5005-5011`) |
| `PauseHabit` (`:4223-4262`) | `:4241-4243` | `:4249-4257` | untouched on THIS base | none — PR `#2057`'s landed fix (`updated.by = author.or(habit.by)` beside the triple writes); never re-edited here |
| `RestoreHabitPause` (`:4640-4675`) | n/a (synthesis verb) | the byte-exact triple restore | untouched | none — open question `#2056` owns this posture; untouched, not pre-empted (§2.4) |
| Minting arms `CreateHabit` (`:3692`), `ConvertSeriesToHabit` (`:4525`) | n/a | mint `by: author` | compliant | none |
| Fold-time `cascade_dead_board_habits` (`pipeline.rs:1635-1655`, Decision 46) | the `is_live()` filter `:1642` | `:1646-1653` | untouched | comment-only (§2.7) — cannot stamp: no commanding author exists at fold time |

### 2.3 Identity-less boot — DECIDED: author-first, stored-preserving (§2.1)

Identical rationale to PR #2057's §2.3 (the sibling round decided the
same fork for the pause arm): with an identity the stamp must win; on
an identity-less boot the stored slot survives. A plain
`<row>.by = author` is a WRONG fix — the §5 guard tests force the
`.or` shape exactly the way #1964's T3 does.

### 2.4 Undo — DECIDED: zero `undo.rs` change; what becomes newly observable

The undo machinery is untouched. The capture is arm-agnostic and
whole-row: `pre_images` walks the plan's `UpsertHabit` actions and
clones the entire stored row into `PreImage::Habit` (`undo.rs:1180-1186`),
so `by` already rides every pre-image. Per-verb classification
(`undo.rs`): `DeleteHabit`/`RestoreHabit`/`RestoreHabitsBulk` journal
pre-images (`:689-706`), `MoveHabit`/`HabitReorder` journal
pre-images (`:777-788`), `UpdateHabit` journals pre-images — "the
ordinary `PreImage::Habit` row pre-image restores it exactly, same as
any other edit leg" (`:801-809`), `DeleteBoard` journals the whole
cascade subtree (`:742`; the habits leg `:2612-2639`).

Newly observable after this chunk (recorded here for stage 3; no test
pre-images these — they are consequences, not behaviours of this
chunk's code):

1. **Undo of an edit/move/delete restores the PRE-stamp `by`
   verbatim** — the whole-row pre-image carries it; an undone edit
   puts back the pre-edit author, byte-exact. Honest: undo restores
   recorded facts.
2. **A restore stamps fresh**: `RestoreHabit` re-stamps
   `clocks.deleted = now` today ("pre-tombstone values ride back
   verbatim with a fresh tombstone clock", `command.rs:5010`); after
   this chunk it stamps `by` with the same fresh-write law. The
   `DeletedBoard` undo synthesizes `RestoreHabit { id }` commands
   (`undo.rs:2637-2639`) — a user-commanded board-undo now re-stamps
   the restored habits' `by` with the undoing device's author (or
   preserves via `.or` on an identity-less boot). The `DeletedBoard`
   all-or-nothing guard compares ONLY `current.deleted` and
   `current.clocks.deleted` against the watermark (`undo.rs:2630-2636`)
   — `by` is invisible to it, so a stamped cascade cannot break the
   floor.
3. **`RestoreHabitPause` is NOT touched** — it stays the byte-exact
   triple restore (`undo.rs:2127-2139` law), and nothing here decides
   #2056 (whether the pause inverse should stamp/restore `by`). The
   scope boundary: #2056 owns the PAUSE inverse's posture; this chunk
   owns the liveness-restore planner, which the issue itself names.
   Any `undo.rs` diff in this chunk is a finding.

### 2.5 Fold duel — DECIDED: comparison untouched, ties that can occur now decide

The fold keeps its strict `>` tuple duel and its ADR 0004 tie-to-local
law verbatim (`merge.rs:1563-1568`; `docs/adr/0004-sync-conflict-policy.org`;
adoption lands `by` with the row, `merge.rs:1595-1596`). New winner
rule in one sentence: at an equal effective clock the row whose author
slot is GREATER now adopts on both devices (each device's write names
its own writer, so the tuple no longer ties); a FULL tie — same clock
AND same author, possible only between writes of the same device or
two identity-less devices — still keeps local, exactly as ADR 0004
documents. No `merge.rs` change.

### 2.6 The planner-side delete cascade follows the fixed grammar — DECIDED

The `DeleteBoard` cascade's "the DeleteHabit grammar verbatim per row
(deleted + the clock; no author slot...)" comment (`command.rs:2436-2442`)
describes the grammar AS #2000 FOUND it; Decision 46's ruling is about
cascade COVERAGE (the cascade plan §"The exact semantics implemented":
habits "die with the board and come back with its undo"), and the same
cascade already stamps the task-side `authors.deleted` slots whenever
the direct verb does (`command.rs:2418`, `:2425`, `:2433`). Once
`DeleteHabit` stamps, "verbatim" means the cascade stamps too — one
line, `author` in scope, and the comment parenthetical updated to name
the stamp so the two delete paths stay honestly described. The
Decision-46 undo guard needs nothing (§2.4 item 2).

### 2.7 The fold-time cascade cannot stamp — DECIDED: comment-only amendment

`SectionFolds::cascade_dead_board_habits` (`pipeline.rs:1635-1655`)
synthesizes tombstones at fold time from the merged board row's
`deleted` flag — a deterministic consequence of a REMOTE fact, not a
device write, and it has no commanding author in scope (its signature
takes `(board, now)` only, `:1635`). Stamping it would require a
design round (whose author would even be named?) — explicitly out.
But its doc comment (`:1626-1634`) says "the `DeleteHabit` grammar
verbatim (`deleted` + the one clock; no author slot; ...)", which goes
stale the moment the command-time grammar gains the stamp: stage 2
amends that ONE doc comment to record the deliberate divergence (the
fold-time sweep does not stamp — fold-time synthesis, no commanding
author; divergence from the command-time grammar is intentional).
Comment-only; `pipeline.rs` is `taskboard-domain`.

## 3. Verified premises — re-located on this worktree's HEAD (`d95fba2e4`)

| # | Claim | Anchor (verified this session) |
|---|---|---|
| V1 | `UpdateHabit` never stamps `by`; no-op guard precedes the emit | `command.rs:3705-3845` (no `by` assignment; guard `:3818-3822`; emit `:3834-3837`) |
| V1 | `MoveHabit` never stamps; guard precedes mutation | `command.rs:3846-3861` (guard `:3848-3850`; write `:3851-3856`) |
| V1 | `HabitReorder` never stamps (the issue text omits this writer) | `command.rs:3862-3914` (guard `:3883-3885`; per-row writes `:3898-3910`) |
| V1 | `DeleteHabit` never stamps; guard precedes mutation | `command.rs:4263-4285` (guard `:4267-4269`; write `:4270-4272`) |
| V1 | `plan_habit_restore` never stamps AND lacks the `author` seam; serves both restore verbs | `command.rs:5012-5033` (signature `:5012-5017` has no `author`), call sites `:4676`, `:4677-4681`, bulk fold `:4834-4862` |
| V1 | `ConvertHabitToSeries` retires the habit row unstamped (issue text omits) | `command.rs:4540-4613` (retirement `:4610-4613`; NotUndoable `undo.rs:885-899`) |
| V1 | The `DeleteBoard` cascade tombstones habits unstamped (issue text omits) | `command.rs:2443-2455`; task/stack/label siblings stamp `authors.deleted` `:2418`, `:2425`, `:2433`; comment `:2436-2442` |
| V1 | Complete emitter census — no other whole-row habit writer exists | grep `PersistenceAction::UpsertHabit` over production code: the 12 sites listed §2.2 (incl. `pipeline.rs:1653`) |
| V2 | The fold model stamps EVERY op (blanket, ahead of the match) — not scoped to pause | `merge.rs:8176-8216` (`habit.by = Some(by)` at `:8196`; op set `Pause`/`Cancel`/`Edit` `:8179-8187`; identity-law comment `:8191-8195`); strategy includes `Just(HabitOp::Edit)` `:8229-8232` |
| V2 | The proptest converges BECAUSE of the stamps; equal cross-device clocks are drawable | `proptest_habit_pause_triple_folds_converge` `merge.rs:8509-8564` (independently-stepped clocks `:8218-8244`) |
| V3 | Whole-row tuple duel, strict `>`, adoption lands `by` | `merge.rs:1563-1568`, `:1595-1596`; `AuthorId(Uuid)` newtype `ids.rs:342` (std `Option` ordering: `None < Some`) |
| V4 | No human-facing reader of the habit row's `by` anywhere | workspace grep `habit.by\|h.by\|row.by` outside domain: ONLY `crates/taskboard-storage-sqlite/src/repo.rs:3663` (persist column) + `tests/roundtrip.rs:3640` (round-trip pin); UI crate `.by` hits are `bytes()` calls; "creator/author" strings absent from UI + CLI commands; state suite has ZERO `.by` pins (grep empty) |
| V4 | Snapshot engines run authorless; every habit `by` pin in every `.snap` is `~` | `crates/taskboard-state/tests/snapshots.rs:71` region (literal `None`); grep `by: "` over `tests/snapshots/` → no hits |
| V5 | `DeleteHabit` writes a tombstone ROW (`deleted` + clock), not a separate document; the wire encode ALREADY carries `by` on all three record shapes | `command.rs:4270-4280`; `appdata.rs:3144-3181` (`habits_for`: Live `by: habit.by.or(author)` `:3170`, Tombstone `{ clock, by }` `:3173-3176`), Moved `:3217-3221`, posture doc `:3195` |
| V5 | No `appdata.rs` edit of any kind is needed (encode or decode) | the stamp changes the VALUE riding an existing key, not the format; the #1955 lane owns the decode arms — disjoint files from this chunk |
| V6 | Pre-image capture is arm-agnostic whole-row (`by` rides) | `undo.rs:1114+`, `UpsertHabit` arm `:1180-1186`; `journaled_pre_images` `:296-305` |
| V6 | Undo classifications: UpdateHabit/Move/HabitReorder/Delete/Restore/Bulk/DeleteBoard all journal pre-images | `undo.rs:689-706`, `:742`, `:777-788`, `:801-809` |
| V6 | `DeletedBoard` guard compares `deleted` + `clocks.deleted` only — `by` invisible | `undo.rs:2612-2639` |
| V6 | `ConvertHabitToSeries`/`ConvertSeriesToHabit` are NotUndoable | `undo.rs:885-899` (HabitPolicy fence) |
| V6 | `RestoreHabitPause` = byte-exact triple restore (#900) — untouched | `undo.rs:2127-2139`, `command.rs:4640-4675`, classification `undo.rs:912-919` |
| V7 | Harness: authorless `run`/`run_at`, author-carrying `run_as`, `stamp_author()` (0xC1) | `command.rs:5508-5522`, `:5524-5539`, `:12696-12698`, `:12702-12719` |
| V7 | Fixture mints `by: None`; seeding idiom | `command.rs:13789` (`habit_row`), `:13791-13796` (`habit_app`) |
| — | `plan_command`'s author param | `command.rs:1510-1518`; engine plumbing `crates/taskboard-state/src/actor.rs:291`, `:439-442` |
| — | The one existing `by` assert in command.rs tests survives | `delete_board_cascades_the_boards_live_habits` `command.rs:9668-9720`, `assert!(tombstoned.by.is_none())` `:9714` — the test runs AUTHORLESS (`run`, `:9682`) with `by: None` fixtures, so the `.or` stamp preserves `None`: green unmodified; its meaning shifts from "the grammar never writes by" to "an authorless cascade preserves the absent author" |
| — | Existing planner tests run authorless (stamps invisible to all of them) | `run`/`run_at` pass `None` (`:5508-5539`); the update/move/reorder/delete/convert suites all use them |
| — | Mutation accept-list pins (this base) | `scripts/mutation-accepted.txt:116-118` (1433 ×3), `:169-171` (2557, 2571, 4032), `:277-278` (1086 ×2), `:269` (`appdata.rs:2235:37`) |

## 4. Tasks — commits in order

1. **`docs(plan)`** — this file, before any code (committed by the
   planner).
2. **`fix(domain): non-pause habit writes stamp the row's author slot (#2054)`**
   — ONE atomic commit, `crates/taskboard-domain` only
   (`src/command.rs` + the one doc comment in `src/pipeline.rs`):
   - Seven stamp lines + one comment line each (§2.2's table), the
     `plan_habit_restore` signature/call-site changes, the
     `DeleteBoard` cascade comment parenthetical (`:2437-2439`), the
     `cascade_dead_board_habits` doc-comment amendment (`pipeline.rs:1626-1634`).
   - TDD red/green: the FOURTEEN new tests (§5) are written FIRST;
     the seven stamp tests run BEHAVIORALLY RED against the unmodified
     planners (targeted nextest via the memory gate, output recorded
     in the stage-2 report), the seven guard tests run GREEN (no
     touch = preserve). A guard test going RED under a candidate fix
     means the FIX is wrong (a plain `= author` stamp), not the test
     (AGENTS §5). The final `.or` shape turns all fourteen green. The
     red is demonstrated uncommitted; the commit carries the green
     final state only.
   - No `merge.rs`, no `appdata.rs`, no `undo.rs`, no `.slint`, no
     goldens, no new dependency, no snapshot acceptance.

No other commits. ADR 0004 unchanged; the Decision 46 cascade plan is
not rewritten (its "no `by` write" line described the implemented
shape of ITS round; this chunk's commit message records the grammar
change).

## 5. Named tests (exact)

All fourteen live in the `command.rs` tests module, inserted as ONE
contiguous block after `habit_reorder_stamps_and_flushes` (ends
`command.rs:14645`) and before the `proptest!` block that follows it
(`:14647`) — the planner layer, the lowest layer that can observe each
arm's planned row. Harness: `habit_app` (`:13791`), `run_as`
(`:12702-12719`), `stamp_author()` (0xC1, `:12696-12698`), and a
second inline author `AuthorId::from_uuid(Uuid::from_u128(0xC2))` for
the known-author fixtures (the #1964 T3 idiom). Typed outcomes only:
`Option<AuthorId>` equality on the planned `UpsertHabit` row plus the
moved clock leg — never text, never wall-clock.

Granularity ruling (V7): per-ARM pairs. "One behaviour, one test,
lowest layer" (AGENTS §5) names the LAYER per behaviour; the seven
arms are seven distinct production code paths, and a guard test
through one arm cannot pin another arm's stamp line (the sibling's T3
pinned exactly one arm the same way). Each pair: the stamp test
(RED-first) and the preserve guard (GREEN today, forces `.or`).

| Test | Arm / path | Asserts (typed) | RED reason |
|---|---|---|---|
| `update_habit_stamps_the_rows_by_slot_with_the_commanding_author` | `UpdateHabit`, title edit via `run_as(..., Some(stamp_author()))` | planned row `by == Some(stamp_author())` and `clocks.title == now()` | unmodified planner never touches `by` → stays the fixture's `None` |
| `an_identity_less_update_preserves_the_rows_known_author` | same arm, real title change via `run(..., None)`, row seeded `by: Some(0xC2)` | planned row KEEPS `Some(0xC2)` | GREEN today (no touch = preserve); a plain `= author` fix turns it RED |
| `move_habit_stamps_the_rows_by_slot_with_the_commanding_author` | `MoveHabit` via `run_as` | `by == Some(stamp_author())`, `clocks.order == now()` | same as row 1 |
| `an_identity_less_move_preserves_the_rows_known_author` | `MoveHabit` authorless, seeded `by: Some(0xC2)` | keeps `Some(0xC2)` | GREEN today |
| `habit_reorder_stamps_every_renumbered_rows_by_slot` | `HabitReorder` crossing two rows via `run_as` (`reorder_app(3)` fixture, def `:14431`, usage `:14607`) | BOTH upserted rows carry `Some(stamp_author())` (one behaviour: the batch stamps each row it renumbers) | same as row 1 |
| `an_identity_less_reorder_preserves_the_rows_known_authors` | authorless reorder, the two crossed rows seeded distinct known authors | each keeps its OWN author | GREEN today |
| `delete_habit_stamps_the_tombstones_by_slot_with_the_commanding_author` | `DeleteHabit` via `run_as` | tombstone row `by == Some(stamp_author())`, `deleted`, `clocks.deleted == now()` | same as row 1 |
| `an_identity_less_delete_preserves_the_rows_known_author` | authorless delete, seeded `by: Some(0xC2)` | tombstone keeps `Some(0xC2)` | GREEN today |
| `restore_habit_stamps_the_restored_rows_by_slot_with_the_commanding_author` | `RestoreHabit` (the `plan_habit_restore` helper — `RestoreHabitsBulk` folds the SAME helper, `:4834-4862`; no duplicate bulk test) via `run_as` on a tombstoned row | restored row `by == Some(stamp_author())`, live, `clocks.deleted == now()` | same as row 1 |
| `an_identity_less_restore_preserves_the_rows_known_author` | authorless restore, seeded `by: Some(0xC2)` | keeps `Some(0xC2)` | GREEN today |
| `converting_a_habit_to_a_series_stamps_the_retired_rows_by_slot` | `ConvertHabitToSeries` via `run_as` (the `convert_app`-style fixture pattern, `:19899`) | the `UpsertHabit` retirement action carries `by == Some(stamp_author())`, `deleted`, `clocks.deleted == now()` | same as row 1 |
| `an_identity_less_conversion_preserves_the_retired_rows_known_author` | authorless convert, seeded `by: Some(0xC2)` | retirement keeps `Some(0xC2)` | GREEN today |
| `delete_board_cascade_stamps_the_tombstoned_habits_by_slot` | `DeleteBoard` (two live habits on the doomed board) via `run_as` | BOTH cascade upserts carry `Some(stamp_author())`, `deleted`, `clocks.deleted == now()` (one behaviour: the cascade stamps each row it tombstones) | same as row 1 |
| `an_identity_less_board_cascade_preserves_the_rows_known_authors` | authorless `DeleteBoard`, the two habits seeded distinct known authors | each tombstone keeps its OWN author | GREEN today — and this is also the shape that keeps `delete_board_cascades_the_boards_live_habits` (`:9668`, assert `:9714`) green unmodified |

Explicitly NOT added (one behaviour / one test / lowest layer, AGENTS §5):

- No fold-level tie test: the duel with distinct authors at equal
  clocks is pinned by `proptest_habit_pause_triple_folds_converge`
  (`merge.rs:8509-8564`) and the tie-law units; the planner tests
  observe the stamps, the fold proptests observe the duel. The model
  has no Move/Delete ops to extend (§3 V2) — extending the model's op
  set is not this chunk (the law statement `:8191-8196` already
  covers every write).
- No `PauseHabit` test: PR #2057 owns that arm and its three tests.
- No `RestoreHabitPause` / undo test: #2056's open posture; the undo
  module is untouched (§2.4).
- No engine/suite/snapshot test: routing and published-state tests
  (`crates/taskboard-state/tests/suite/habits.rs`) carry zero `by`
  pins (grep empty); higher layers test routing only.

## 6. Goldens

None — no UI surface changes (no `.slint` file, no presentation code,
no PNG/manifest/geometry change). The snapshot suites spawn AUTHORLESS
engines (`snapshots.rs:71` region) and every habit row in every `.snap`
serializes `by: ~`, so the `.or` stamp keeps every snapshot
byte-identical. If any `.snap` drifts, STOP and report — do not accept
it.

## 7. Mutation pins

NOT edited by stage 2/3 (the dispatcher or a dedicated mutation chunk
renumbers; the 2026-12-16 ruling's lane discipline; `cargo mutants`
never runs in stage 2/3). Per-pin determination for the eight pins
(`scripts/mutation-accepted.txt`; numbers on THIS base):

| Pin | Insertions relative to it | Shifts? |
|---|---|---|
| `command.rs:1086:27`, `:1086:49` | ABOVE all insertions (earliest is the cascade at ~2453) | no |
| `command.rs:1433:37` ×2, `:1433:76` | ABOVE all insertions | no |
| `command.rs:2557:17`, `:2571:17` | BELOW the cascade hunk (~2453, +2 lines) only | yes, ~+2 each |
| `command.rs:4032:23` | BELOW cascade (+2), UpdateHabit (~3823, +2), MoveHabit (~3854, +2), HabitReorder (~3907, +2) — above DeleteHabit/convert/restore | yes, ~+8 |
| `appdata.rs:2235:37` | `appdata.rs` is NOT edited by this chunk | no |

The test-module block (§5) inserts at ~14645 — below every pin → no
shift. Insertion counts assume one comment line + one code line per
arm and are approximations for the renumberer; content-match against
main is the procedure (every pin's history line records exactly that).

## 8. Interplay notes

- **PR #2057 (`fix/domain-habit-pause-stamps-author`, NOT landed):**
  its `command.rs` hunks are `@@ -4245,13` (the `PauseHabit` arm:
  stamp line + doc sentence) and `@@ -12395,6 +12400` (its three tests
  appended in the pause-test block). This chunk's hunks: `:2443-2455`
  (cascade), `:3818-3823`, `:3848-3856`, `:3883-3914` (all ABOVE
  #2057's arm hunk), `:4263-4285` (BELOW it — ~6 lines past its
  context end; disjoint but the tightest pair), `:4610-4613`,
  `:5012-5033`, tests at ~14645. No textual overlap anywhere; a
  rebase shifts line numbers only. **Recommended merge order: land
  #2057 first** (it is already PR-open), then rebase this branch onto
  `origin/main` (drop the duplicate plan-era commits if the rebase
  dance applies). The reverse order also rebases cleanly.
- **#1955 lane (uncommitted, `appdata.rs` decode arms + a
  `board_fold.rs` fold test):** ZERO file overlap — this chunk never
  edits `appdata.rs` (V5: the tombstone encode already carries `by`,
  `appdata.rs:3173-3176`). Semantic sequencing note for the
  dispatcher: after this chunk, emitted `HabitRecord::Tombstone` rows
  carry a populated `by` value where authoring devices previously
  emitted `~`; the in-flight clockless-demote DECODE must stay
  indifferent to the `by` VALUE (it changes the demote's clock
  handling, not the author slot) — worth one look when that lane
  lands, but no hunk here touches it.
- **#2056 (open):** untouched and not pre-empted — `RestoreHabitPause`
  (`command.rs:4640-4675`) gets no edit, `undo.rs` gets no edit; the
  boundary is recorded in §2.4 item 3. What this chunk makes newly
  observable on the EDIT family's undo path is §2.4 items 1-2.
- **Wire/files bytes:** the emitted row's `by` rides
  `habit.by.or(author)` (`appdata.rs:3170`, `:3175`, `:3220`) — after
  the fix an authoring device's edits/moves/deletes/restores upload
  rows naming that device. The document changes because THE ROW
  CHANGED (an honest write), not because the format did: the `by` key
  already exists on all three `HabitRecord` shapes, the schema is
  untouched, old readers decode it today. No round-trip pin moves
  (`appdata.rs` wire tests emit authorless fixtures, `:9991-10034`
  region; `roundtrip.rs:3640` runs authorless engines).
- **CLI/UI:** every command mints unchanged (same verbs, same
  validation, same receipts) — `crates/taskboard-app/src/commands/habits.rs`
  and the UI actions are invisible to the diff.
- **Engine/state:** the actor passes its identity into `plan_command`
  for every command including synthesized undo inverses
  (`actor.rs:291`) — §2.4 item 2 is the only behavioural consequence;
  no suite test observes `by`.

## 9. Gates

Every cargo invocation via `scripts/memory-gate.sh`; the FULL suite
only as `scripts/run-quality-gates.sh cargo nextest run --workspace`
(warm ~4–6 min, background + poll); before the commit the pre-commit
hooks run automatically (never `--no-verify`). Handoff block:
`cargo fmt --all -- --check`, clippy `-D warnings`, full nextest,
`cargo test --doc --workspace`, `cargo deny check`. No coverage trio
locally (CI's Code Coverage job is the oracle); no `cargo mutants` run
(a `--list` listing stays allowed; none needed here).
`CARGO_TARGET_DIR` for this branch:
`/var/tmp/taskboard-target/fix-domain-habit-writes-stamp-author`.

## 10. Explicit non-goals

- The pause arm (`PauseHabit`) is PR #2057's, not this chunk's — no
  second stamp there, no conflict with its tests.
- `RestoreHabitPause` and every `undo.rs` classification/capture stay
  untouched; #2056 stays open and undecided.
- The fold-time cascade gets a doc-comment amendment ONLY (§2.7) — no
  stamp, no signature change, no design round opened here.
- The task-side grammar is untouched: `PauseSeries` and every
  `authors.<slot>` stamp keep their landed law (None-overwriting) —
  the habit row's `.or` shape is the whole-row duel-rank grammar.
- The fold duel, ADR 0004, the emitter lane fallback, and the wire
  schema are untouched. No `merge.rs` diff of any kind.
- The fold model's op set is not extended (no Move/Delete modeled ops
  added); its blanket stamp and its comment are already correct.
- No CLI, UI, storage, migration, or dependency change; no `.snap`
  acceptance; no golden change.

---

## Stage-2 prompt (paste-ready)

You are the stage-2 IMPLEMENTATION agent for ONE single-issue chunk in
the taskboard repo (D4id4los/taskboard): GitHub issue #2054 "backlog:
non-pause habit row writes (edit/move/delete/restore) never stamp the
by duel rank — the fold model stamps, the planners do not". Read
`.artifacts/templates/stage-digests/implementer.md` first and follow
it, then AGENTS.md. Your plan is
`.artifacts/plans/2026-12-20-habit-writes-stamp-author-plan.md` on your
branch — read it FIRST; it carries every file:line premise, the
decided fix shape, and the named tests. Implement it exactly; do not
redesign.

## Where you work (the dispatcher created it — never create, move, lock or delete it)

- Worktree path:
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-domain-habit-writes-stamp-author`
- Branch: `fix/domain-habit-writes-stamp-author` (off `origin/main` @
  `d95fba2e4`, or rebased onto a newer `origin/main` that already
  carries PR #2057 — the plan §8 disambiguates; line numbers shift
  with the rebase, re-locate them by content)
- Branch target dir (pre-warmed):
  `CARGO_TARGET_DIR=/var/tmp/taskboard-target/fix-domain-habit-writes-stamp-author`
  — export it explicitly on every cargo invocation.
- The main checkout `/home/viktoria/src/taskboard` is NOT yours: never
  touch it, never touch another worktree.

## DISCIPLINE

- A subagent is killed after ~600s without observable activity: no command may run silently for long. Anything expected over ~3 minutes runs with the Bash tool's `run_in_background`, polled with short checks and useful work between polls; no sleep-loop pollers. Commit all landed work BEFORE any wait.
- Every cargo invocation goes through `scripts/memory-gate.sh <command>` (full suites only through `scripts/run-quality-gates.sh cargo nextest run --workspace` — never the bare `scripts/run-quality-gates.sh`, whose no-argument mode appends the coverage trio); never a bare cargo command, never `--no-verify`. Set `CARGO_TARGET_DIR=/var/tmp/taskboard-target/<branch-slug>` explicitly (a slash in the branch name becomes `-`).
- Gate: the pre-commit hooks (automatic) plus `scripts/run-quality-gates.sh cargo nextest run --workspace` (flock-safe, ~4–6 min warm; background + poll). No coverage trio locally (`cargo llvm-cov …` is CI's oracle). Never run `cargo mutants` (a `--list` listing is allowed; no runs) — mutation testing is dedicated-chunk work only.
- Flock deferral (#879): when the gate lock is contended and no other useful work remains, never block — commit all landed work, report "gate deferred: lock held by <holder>", and end the stage; the dispatcher runs the gate.
- Work only inside the worktree named above, on its branch.
- Out-of-scope findings become `backlog:` GitHub issues in `D4id4los/taskboard` the moment they are found (search first: `gh issue list --repo D4id4los/taskboard --state open --search "<terms>"`; comment on the existing issue instead of duplicating). Every NEW issue gets, AT FILING TIME, the complete uniform label set (AGENTS.md §7): `backlog` + one or more category labels (`architecture`, `refactoring`, `testing`, `performance`, `ui`, `dx`, `ci`, `security`, `documentation`, `bug`, `enhancement`, `accessibility`, `storage`, `sync`, `reliability`, `observability`, `scaling`, `design`, `chore`) + exactly one of `p1`/`p2`/`p3` + exactly one of `effort:low`/`effort:medium`/`effort:high` + exactly one of `scope:existing`/`scope:new`; title prefixed `backlog:`; body a summary plus a permalink to the originating plan/report under `.artifacts/`. Use existing labels only; never act on another repository. Report the issue numbers.

## The work (plan §4 task 2 — ONE commit)

- TDD in the plan's order: write the FOURTEEN named tests of plan §5
  first (the seven stamp tests + the seven identity-less preserve
  guards, §5's table), show the seven stamp tests RED against the
  unmodified planners and the seven guards GREEN (targeted nextest via
  the memory gate, red/green output recorded in your report), then
  implement the seven stamps and turn all fourteen green. The commit
  carries the green final state only.
- The fix lives ENTIRELY in `crates/taskboard-domain`: the seven stamp
  lines with their comment lines and the `plan_habit_restore`
  signature/call-site changes in `src/command.rs` (plan §2.2's table
  has the exact local-variable spelling per arm), the `DeleteBoard`
  cascade comment parenthetical (`command.rs:2437-2439`), and the ONE
  doc-comment amendment in `src/pipeline.rs:1626-1634` (§2.7). Commit
  message: `fix(domain): non-pause habit writes stamp the row's author
  slot (#2054)` with a body explaining the author-first
  stored-preserving shape, the model-law direction, and the untouched
  fold law.

## This chunk's traps (the invariants that could silently break)

- **A write must NEVER erase a known author on an identity-less
  boot**: every stamp is `author.or(<stored>.by)` — author-first when
  the commanding device has an identity, stored-preserving when it
  does not. A plain `<row>.by = author` is a WRONG fix; a preserve
  guard failing under it means the FIX is wrong, not the test
  (AGENTS §5).
- **The stamp sits AFTER each arm's no-op guard** (plan §2.2's guard
  column): an identical repeat plans zero actions and zero author
  churn. For `HabitReorder` the stamp lives INSIDE the per-row closure
  so unchanged rows never upsert; for the two tombstone cascades the
  `is_live()` filter is the guard.
- **The tracking planners' law is reused, not re-invented** (moved
  legs stamp the writer; habit-row grain — `command.rs:3520-3534`,
  the C3-7 generalization). No new helper, no second grammar, no
  `merge.rs` change of any kind.
- **`RestoreHabitPause` and `undo.rs` are untouchable** (#2056 owns
  the pause-inverse posture): no stamp in `command.rs:4640-4675`, no
  `undo.rs` diff. If you believe either must change, STOP and report.
- **`PauseHabit` (`command.rs:4223-4262`) is PR #2057's** — if that PR
  has already landed on your rebased base, its stamp line is THERE;
  never edit it, never duplicate its tests.
- **The fold duel is untouched**: strict `>` tie-to-local
  (`merge.rs:1563-1568`, ADR 0004); the proptest model
  (`merge.rs:8176-8216`, `:8509-8564`) is untouched and stays green.
  Any `merge.rs` diff is a finding.
- **No wire/format change**: no `appdata.rs` diff of any kind (the
  encode already carries `by` on all three `HabitRecord` shapes,
  `appdata.rs:3170`, `:3175`, `:3220`). No `.snap` file may need
  acceptance — the snapshot engines run authorless
  (`snapshots.rs:71` region) and every habit `by` pin is `~`, so all
  snapshots stay byte-identical. If any snapshot drifts, STOP and
  report — do not accept it.
- **No `.slint`/golden change, no app-crate/CLI change, no new
  dependency.**
- **Do not weaken any test.** The existing planner suites
  (`update_habit_*`, `move_habit_mirrors_movetask_semantics`,
  `habit_reorder_*`, the delete/stranger tests, the convert tests,
  `delete_board_cascades_the_boards_live_habits` with its
  `tombstoned.by.is_none()` assert at `command.rs:9714`) stay green
  UNMODIFIED — they run authorless (`run`/`run_at`), so the `.or`
  stamps are no-ops on their fixtures. If one goes red, the fix is
  wrong (or the test runs an author you did not expect) — diagnose,
  never weaken.
- **Typed outcomes only**: `Option<AuthorId>` equality on the planned
  `UpsertHabit` row and moved-clock-leg equality — never
  message/status/log text, never wall-clock (AGENTS §5).
- Do NOT comment on or close #2054, do not push, do not open a PR —
  the dispatcher owns all of that.

## Handoff

Run the full gate (`scripts/run-quality-gates.sh cargo nextest run
--workspace`, background + poll), then `scripts/memory-gate.sh cargo
fmt --all -- --check`, clippy `-D warnings` (both via the memory
gate), `scripts/memory-gate.sh cargo test --doc --workspace`, and
`scripts/memory-gate.sh cargo deny check`. Commit all landed work
BEFORE any wait. If the gate lock is contended with no useful work
left: commit, report "gate deferred: lock held by <holder>", end the
stage. Report: the red/green evidence, the commit sha, the exact diff
(`git diff --stat origin/main..HEAD` minus the plan commit), gate
results, and any `backlog:` issue numbers.

---

## Stage-3 prompt (paste-ready)

You are the stage-3 REVIEW agent for ONE single-issue chunk in the
taskboard repo (D4id4los/taskboard): GitHub issue #2054 "backlog:
non-pause habit row writes (edit/move/delete/restore) never stamp the
by duel rank — the fold model stamps, the planners do not". Read
`.artifacts/templates/stage-digests/reviewer.md` first and follow it,
then AGENTS.md. The plan is
`.artifacts/plans/2026-12-20-habit-writes-stamp-author-plan.md` on the
branch — read it first; it carries the verified premises, the decided
fix shape (author-first stored-preserving `by` stamps in the SEVEN
non-pause habit-row writers), and the traps. Review the landed state
against the plan; do not redesign.

## Where you work (the dispatcher created it — never create, move, lock or delete it)

- Worktree path:
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-fix-domain-habit-writes-stamp-author`
- Branch: `fix/domain-habit-writes-stamp-author`
- Branch target dir (pre-warmed):
  `CARGO_TARGET_DIR=/var/tmp/taskboard-target/fix-domain-habit-writes-stamp-author`
  — export it explicitly on every cargo invocation.
- The main checkout `/home/viktoria/src/taskboard` is NOT yours: never
  touch it, never touch another worktree.

## DISCIPLINE

- A subagent is killed after ~600s without observable activity: no command may run silently for long. Anything expected over ~3 minutes runs with the Bash tool's `run_in_background`, polled with short checks and useful work between polls; no sleep-loop pollers. Commit all landed work BEFORE any wait.
- Every cargo invocation goes through `scripts/memory-gate.sh <command>` (full suites only through `scripts/run-quality-gates.sh cargo nextest run --workspace` — never the bare `scripts/run-quality-gates.sh`, whose no-argument mode appends the coverage trio); never a bare cargo command, never `--no-verify`. Set `CARGO_TARGET_DIR=/var/tmp/taskboard-target/<branch-slug>` explicitly (a slash in the branch name becomes `-`).
- Gate: the pre-commit hooks (automatic) plus `scripts/run-quality-gates.sh cargo nextest run --workspace` (flock-safe, ~4–6 min warm; background + poll). No coverage trio locally (`cargo llvm-cov …` is CI's oracle). Never run `cargo mutants` (a `--list` listing is allowed; no runs) — mutation testing is dedicated-chunk work only.
- Flock deferral (#879): when the gate lock is contended and no other useful work remains, never block — commit all landed work, report "gate deferred: lock held by <holder>", and end the stage; the dispatcher runs the gate.
- Work only inside the worktree named above, on its branch.
- Out-of-scope findings become `backlog:` GitHub issues in `D4id4los/taskboard` the moment they are found (search first: `gh issue list --repo D4id4los/taskboard --state open --search "<terms>"`; comment on the existing issue instead of duplicating). Every NEW issue gets, AT FILING TIME, the complete uniform label set (AGENTS.md §7): `backlog` + one or more category labels (`architecture`, `refactoring`, `testing`, `performance`, `ui`, `dx`, `ci`, `security`, `documentation`, `bug`, `enhancement`, `accessibility`, `storage`, `sync`, `reliability`, `observability`, `scaling`, `design`, `chore`) + exactly one of `p1`/`p2`/`p3` + exactly one of `effort:low`/`effort:medium`/`effort:high` + exactly one of `scope:existing`/`scope:new`; title prefixed `backlog:`; body a summary plus a permalink to the originating plan/report under `.artifacts/`. Use existing labels only; never act on another repository. Report the issue numbers.

## Review checklist (the traps — verify each in the landed diff)

- The fix lives ENTIRELY in `crates/taskboard-domain` (`src/command.rs`
  + the one doc comment in `src/pipeline.rs`, plus the plan doc
  commit): the SEVEN stamp lines with the exact per-arm spellings of
  plan §2.2, the `plan_habit_restore` signature + both call sites, the
  cascade comment parenthetical, the fold-time cascade doc-comment
  amendment, and the fourteen new tests. No `merge.rs`/`appdata.rs`/
  `undo.rs`/`.slint`/app-crate diff, no golden change, no new
  dependency, no snapshot accepted.
- The identity-less law: every stamp is `author.or(<stored>.by)` —
  verify the seven preserve guards seed a known author and assert it
  SURVIVES an authorless write (a plain `= author` stamp would fail
  them; their presence and shape are the non-lossy pins).
- Every stamp sits AFTER its arm's no-op guard (plan §2.2's guard
  column); no-op repeats plan zero actions and zero author churn; the
  reorder stamp is inside the per-row closure.
- `PauseHabit` is not re-edited (PR #2057's arm); `RestoreHabitPause`
  and all of `undo.rs` are untouched (#2056 open); the fold duel and
  the proptest model are untouched (`merge.rs:1563-1568`,
  `:8176-8216`, `:8509-8564`).
- The named tests are exactly the plan §5 fourteen, at the planner
  layer, with typed assertions (`Option<AuthorId>` + moved-clock-leg
  equality) — no text assertions, no weakened pin, no today's-behavior
  pin, no duplicated fold-level or engine-level re-test. The existing
  suites (`update_habit_*`, `move_habit_*`, `habit_reorder_*`, the
  delete/convert/delete-board tests incl. the `by.is_none()` assert at
  `command.rs:9714`) are green UNMODIFIED.
- The comment amendments are honest: the cascade comment names the
  stamp ("the DeleteHabit grammar verbatim" still true), the fold-time
  cascade doc comment records the deliberate non-stamp divergence.
- No snapshot drift: `git status` clean of `.snap` changes; the
  s-series snapshots byte-identical (authorless engines,
  `snapshots.rs:71` region).
- Re-run the gates yourself (plan §9 spellings) unless deferred per
  DISCIPLINE; verify `git diff --stat origin/main..HEAD` shows exactly
  the plan commit + the one fix commit.

## Handoff and STOP

Your scope ends at PR-open: `git push -u origin
fix/domain-habit-writes-stamp-author`, open the PR to `main` with
`gh` (title `fix(domain): non-pause habit writes stamp the row's
author slot (#2054)`, body = summary + test evidence + `Closes #2054`),
then STOP — do not watch checks, do not merge, do not comment on or
close issues, do not remove the worktree; the dispatcher owns all of
that.

Report: the review verdict per checklist item, gate results (or the
deferral line), the PR URL, and any `backlog:` issue numbers.
