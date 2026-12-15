# [Plan] Chunk 3 — Wire + fold: `HabitRecord::Moved` (#1766)

- **Date**: 2026-12-14
- **Kind**: stage-1 implementation plan for chunk 3 of the #1766 habit
  target-board reassign dispatch (`feat/sync-habit-move-wire`,
  **MERGE HOLD — wire format**). Planning only; no code in this commit.
- **Origin**:
  `.artifacts/plans/2026-12-14-habit-target-board-reassign-plan.md`
  §0 D4–D6 (binding) and §0b (the convergence walk, normative — this
  plan re-derives it and records one discrepancy, §3/Q-1); §4 (this
  chunk; merge hold per the 2026-12-13 operator ruling); the UX plan's
  US-1/S5 (the sync fold leg). ADR 0004 supplies the duel laws.
- **Facts that moved since the parent plan text** (all verified on this
  branch, cut from `origin/main` at `2c4b6859e`): (a) chunk 1 merged
  via PR #1941 — `HabitClocks.board` exists
  (`crates/taskboard-domain/src/habit.rs:477-486`, serde-default epoch,
  `habit.rs:492` `epoch_clock`; the planner's move leg at
  `command.rs:3489-3507` stamps `clocks.board` AND `clocks.order`, and
  stamps **no `by`**); (b) chunk 2 merged via PR #1951 — migration
  `0034_habit_board_clock.sql` landed, `repo.rs` reads `ck_board`
  through the epoch COALESCE (`repo.rs:2232`) and writes it
  (`repo.rs:3601,3624`) — the epoch placeholder chunk 2's plan named is
  retired; (c) the port rename `TaskRepository` → `StateRepository` and
  the `sync_metadata` → `validators` rename landed with chunk 2; (d)
  chunk 1's EE-1 note deliberately left `effective_clock_of`
  (`merge.rs:1492-1504`), `HabitRecord`/`habits_for`/`union_habits`
  (`appdata.rs:983-1025`, `:2908-2942`, `:1965-1981`) and both
  emitters' D6 derivation for this chunk — §2 W-2 retires the EE-1
  deferral with a decision.
- **Status**: READY with one operator question (§8 Q-1). Q-1 concerns
  the *test phrasing* of §0b's title/order end-state lines, not the
  design: D4–D6 are implementable exactly as accepted, and board
  convergence closes in every ordering I walked. Stage 2 can dispatch
  on Q-1's recommendation (pin the delivered law) without waiting; the
  operator's answer decides only the proptest's title invariant and
  whether a per-leg fold redesign is ordered as a follow-up.

## 0. Scope and non-goals

`taskboard-domain` (codec + fold) plus the two sync actors' `Moved`
derivation. Exact files:

1. `crates/taskboard-domain/src/appdata.rs` — the `HabitRecord::Moved`
   variant, its codec arms, `competition_clock`/`by` arms, the pure
   derivation helper beside `habits_for`, doc amendments.
2. `crates/taskboard-domain/src/merge.rs` — `fold_habits` board-leg
   duel (D5.1), the `Moved` application arm (D5.2).
3. `crates/taskboard-sync-nextcloud/src/flush.rs` — the D6 overlay
   derivation gated on the fetched base document.
4. `crates/taskboard-sync-files-nextcloud/src/board_cycle.rs` — the D6
   derivation gated on the Lane-retained base-key set (W-6), plus the
   gate's refresh at pull.

**Non-goals** (re-stated so the boundary is not re-derived): no UI, no
CLI, no storage/migration (chunk 2's `ck_board` column already carries
the stamp), no `HabitRecord::Live` shape change beyond what
`HabitClocks.board` already rides, no `HabitChanges`/planner change
(chunk 1), no census row (chunk 4). **Compile-forced carriers: none**
— `HabitRecord` is matched exhaustively only inside `taskboard-domain`
(the fold at `merge.rs:1397`, the union guard at `appdata.rs:1969-1975`
— whose arms are shape-wildcards and need **no** code change, and the
two accessor matches at `appdata.rs:1035-1062`); the sync actors
consume `habits_for`/`union`/`fold_sections` outputs and never match
variants; the substrate's `fold_sections`
(`crates/taskboard-sync-files/src/board_fold.rs:219-234`) reuses
`appdata::union` verbatim.

## 1. Wire-format classification (the operator's hold note)

This is the answer the merge hold exists to surface. Everything below
is read from the codec on this branch.

- **What bytes change on the wire**: one **new record shape** in each
  board section's `habits` map — a new `HabitRecord` enum variant
  (`appdata.rs:983-1027` is the enum; `Live`/`Tombstone`/`Verbatim`
  today), serialized as

  ```json
  { "moved_to": "<board-uuid>", "clock": "<rfc3339>", "by": "<author-uuid>" }
  ```

  with `by` omitted when `None` (the shared author-leg convention,
  `appdata.rs:1215-1223`'s Tombstone arm). It is **not** a new key on
  the existing `Live` shape and **not** a new `HabitRecord` field; it
  is a new variant of the hand-rolled wire enum. Separately — and
  already merged with chunk 1, not this chunk — every `Live` row's
  embedded `clocks` object gained the additive `board` key
  (`habit.rs:477-486`): old readers ignore unknown keys inside
  `HabitClocks` and lose nothing.
- **What an OLD build does when it receives the new shape**: it demotes
  the single row to `Verbatim` — **typed, silent, per-row
  preservation, never an error**. The old build's
  `HabitRecord` decode is the tolerant boundary
  (`appdata.rs:1064-1071`: "one malformed row demotes, the document
  never fails"): a `Moved` row has no `"deleted": true` (not a
  Tombstone) and no `"title"` (the `Live` tuple's first required leg,
  `appdata.rs:1129`) so the decode falls through to
  `Self::Verbatim(raw)`. Consequences, precisely:
  - the document does **not** fail to decode; no batch rejection, no
    dead-lettering, no transport error — the whole sections lane keeps
    folding around it;
  - the row is **preserved byte-exact and relayed**: `Verbatim` rows
    are "never ordered against and never displaced" in the union
    (`appdata.rs:1963-1970` — the `(Verbatim, _)` guard returns
    `None`, so an old build's own re-flush cannot overwrite the row),
    so the `Moved` fact survives old-build relays and re-decodes as
    `Moved` the moment the reader upgrades;
  - the old build's fold ignores the row (`merge.rs:1479`, the
    `Verbatim` arm) — it does not learn the move. The habit stays on
    the old board on that device until the build upgrades, and the old
    build keeps emitting the habit's stale `Live` row in the source
    section, which loses every duel against the new-build rows (its
    board stamp is the epoch default, `habit.rs:482-486`).
- **Does the additive-always law (parent D3) cover a new enum
  variant?** Not by itself. The additive law covers *new keys on
  existing shapes* (serialize-always, decode default-absent — the
  `description`/`paused_until`/`scheduled_days`/`reminder` precedents,
  `appdata.rs:984-1015`). A new *variant* is covered by the second,
  equally documented posture: the **Verbatim demote law** ("a shape
  this version does not model: preserved verbatim, never folded",
  `appdata.rs:1025-1026`; the shape-growth posture at `:993-999`). So
  the answer to "does an old reader fail the whole batch?" is **no —
  it demotes the one row and relays it**.
- **Operator-visible summary for the hold note**: merging this PR
  changes the sync wire format by adding one record shape. Devices on
  the previous build do not break: they demote the new rows to
  preserved-verbatim content, keep syncing everything else, and simply
  do not learn about board moves until they upgrade. Board moves do
  not propagate *to* old builds; nothing is lost, corrupted, or
  error-logged. When every device has upgraded, the moves converge
  (§3).

## 2. Design decisions (binding for stage 2)

- **W-1 — The `Moved` variant and its codec (parent D4)**. Add to
  `HabitRecord` (`appdata.rs:983`):

  ```rust
  /// `{ "moved_to": <board uuid>, "clock": rfc3339, "by": uuid|null }`
  /// — the source board's section says this habit left for `to` at
  /// `clock` (the `clocks.board` stamp that won). All payload legs
  /// are required on the wire except the optional author; a row
  /// missing or failing to decode any required leg demotes to
  /// `Verbatim` (the record has no partial-shape history, D4).
  Moved { to: crate::ids::BoardId, clock: DateTime<Utc>,
          by: Option<crate::ids::AuthorId> },
  ```

  Wire keys decided here: `moved_to` (the discriminator — no existing
  shape carries it), `clock` (the Tombstone arm's key, shared), `by`
  (the shared `decode_by` leg, `appdata.rs:326-336`: absent/null →
  `None`, unparseable → the caller demotes the row). Decode order in
  `deserialize_verbatim` (`appdata.rs:1067`): `deleted: true` →
  Tombstone; `"moved_to"` present → `Moved` attempt (both required
  legs must decode; any failure → `Verbatim(raw)` preserving the
  original value); else the `Live` tuple. Serialize arm mirrors the
  Tombstone arm's shape (`json!({"moved_to": .., "clock": ..})` plus
  the conditional `by` insert). Old readers demote by construction
  (§1). `BoardId` serializes as its UUID string like every id family.

- **W-2 — `board` never joins the row-competition clock (retires
  chunk-1's EE-1 deferral with a decision)**. `competition_clock`
  (`appdata.rs:1035-1053`) and `effective_clock_of`
  (`merge.rs:1492-1504`) keep their max chains **without**
  `clocks.board`; each gains a `Moved` arm returning `Some(clock)`
  / `None` respectively (`by()` gains the `Moved` arm too,
  `appdata.rs:1057-1062`). Rationale, recorded because EE-1 deferred
  exactly this: the move already stamps `clocks.order = now` beside
  `clocks.board = now` (`command.rs:3496-3506`), so a moved row's
  competition clock already carries the move's recency — adding
  `board` to the chain would change nothing for mover rows and would
  newly let an *adopted* board stamp (a peer that re-homed via the
  leg duel but carries pre-move content) outrank a third device's
  newer-content row, clobbering that content on adoption — a new
  loss class, forbidden. Both functions' doc comments state the law
  ("the board stamp duels per-leg, never in the row competition") and
  the stale "seven embedded clocks" counts are corrected while there
  (`appdata.rs:988,1031,1959` — HF4 grew the family; comment drift
  only).

- **W-3 — The fold's board-leg duel runs in BOTH arms of the `Live`
  arm (parent D5.1; the lost-arm duel is load-bearing)**. In
  `fold_habits` (`merge.rs:1398-1466`):
  - *Won arm* (wholesale adoption, `merge.rs:1424-1441`): capture the
    pre-clone `(local.clocks.board, local.by, local.board)`; perform
    the existing wholesale clone; then the board-leg duel
    `(row_clocks.board, row.by) > (pre-clone local.clocks.board,
    pre-clone local.by)` decides: won → `local.board = board` (the
    section's board — the row's placement claim) and `clocks.board`
    stays the clone's row value; lost → restore the pre-clone
    `local.clocks.board` (the clone would otherwise clobber a real
    stamp with the row's epoch default — the §0b property (a) hazard)
    and leave `local.board` untouched. Push the upsert as today.
  - *Lost arm* (`merge.rs:1442`, `Some(_) => {}` today): run the same
    duel against the standing local row; on a win set
    `local.board = board`, `local.clocks.board = row_clocks.board`,
    `local.by = row.by` (the unified triple write, W-3a) and **push
    the upsert** — a re-home must persist and re-emit even when no
    content leg adopted. **This arm is what makes convergence close**:
    with `mB > mA` (a foreign title edit newer than the move) an
    incoming target-board `Live` row loses the whole-row duel, and a
    peer's newer-content source row (`mC > mA`) displaces the `Moved`
    row in the merged section's union — without the lost-arm duel the
    device never learns the move and diverges permanently (the §0b
    ordering-2 walk implicitly requires this duel; this plan makes it
    explicit).
  - *None arm* (`merge.rs:1443-1465`): **unchanged** — wholesale
    adoption stamps `board = board` and adopts `clocks` as-is; a
    `Live` row's board stamp arrives in its clocks and is adopted
    verbatim, exactly as today.
  - **W-3a — one extracted helper.** Both arms (and W-4's application)
    write the same triple; extract
    `fn adopt_board_leg(local: &mut Habit, claim: BoardId, stamp:
    DateTime<Utc>, by: Option<AuthorId>) -> bool` beside the fold
    (returns whether the duel was won; the caller pushes the upsert).
    The `by` write follows the Tombstone arm's precedent
    (`merge.rs:1468-1477` sets `local.by = *by` on a liveness win)
    and D5.2's explicit text; D5.1's text did not name `by` — the
    unification is a recorded deviation with this reason: the board
    stamp's author and the moved row's author are the same fact (F1's
    by leg), and the duel's tiebreak state must not depend on *which*
    arm adopted.
  - **W-3b — the duel law cited.** The board leg follows ADR 0004's
    clocked-duel laws: the strict per-field LWW of the Decision
    section ("the remote value wins ⟺ strictly newer; ties keep
    local") in the `(clock, author)` tuple shape of the 2026-12-14
    C2 amendment (`authored_remote_wins` — "a strictly newer wire
    row wins, a tie keeps local"). `Moved` is the same law applied to
    the placement leg, not a new policy. The composite-intent note
    (ADR 0004's "position shares one clock") is approximated by D2.2's
    same-instant `clocks.board` + `clocks.order` stamps; on the wire
    the two legs travel in different records and duel independently —
    documented, accepted.

- **W-4 — The `Moved` application arm (parent D5.2)**. New match arm
  in `fold_habits` after Tombstone:

  ```rust
  HabitRecord::Moved { to, clock, by } => {
      // A move re-homes a live local habit iff the placement stamp
      // strictly wins (the W-3b tuple duel). Unknown habits import
      // nothing (no orphan materialization — the tombstone law's
      // symmetry, D-H6); a tombstoned local ignores the row (delete
      // dominates a concurrent move; a strictly newer `Live` row
      // still resurrects through the existing wholesale arm).
      if let Some(local) = habits.habits.get_mut(&id)
          && local.is_live()
          && adopt_board_leg(local, *to, *clock, *by)
      {
          changes.upserts.push(local.clone());
      }
  }
  ```

  **No target-liveness validation**: a `Moved` row whose `to` is
  locally absent, archived, or deleted still re-homes the habit. The
  sender's planner validated at command time (`command.rs:3416-3426`);
  the local board row may be stale or arrive later, and refusing the
  adoption would strand the habit on the old board on exactly the
  devices whose board row is stale — divergence, not safety. This
  matches the existing `None` arm, which has never validated the
  section's board (`merge.rs:1443-1465`). The move-racing-target-delete
  case resolves as: the habit sits on a dead board locally until the
  board row resolves (including the ADR 0004 2026-12-14 restore verb
  — the board may come back); UI visibility of dead-board habits is
  pre-existing behaviour, not this chunk's surface.

- **W-5 — The Deck-lane derivation (parent D6)**. In
  `crates/taskboard-sync-nextcloud/src/flush.rs`, after
  `let overlay_habits = habits_for(...)` (`flush.rs:438`), insert the
  derived rows: for every live habit `h` with `h.board != ctx.board`
  and `h.clocks.board > epoch`, if the base document's habits section
  carries any row for `h.id` (`base.sections.habits` — the fetched
  evidence at `flush.rs:271-292`; an `Absent`/rebuild base carries
  nothing and emits nothing), insert
  `HabitRecord::Moved { to: h.board, clock: h.clocks.board, by:
  h.by.or(ctx.author) }` under `h.id`. The `.or(author)` fallback
  mirrors `habits_for`'s identity posture (`appdata.rs:2931`) — a
  recorded deviation from D6's literal `h.by`, same reason (the
  emitter-side author law for identity-less rows). Union law then
  gives the row LWW against any older row for the same key
  (`appdata.rs:1965-1981`; equal clocks resolve to the overlay, the
  D-T11 flavor).

- **W-6 — The files-lane derivation and its gate (a recorded
  deviation from D6's literal text)**. The parent says "the same rule
  against the folded merged document (`board_cycle.rs:799`)". The
  merged document exists **only at pull time** — the publish side
  (`sections_document`, `board_cycle.rs:1742-1800`, called from the
  chunk publish at `:1274-1286` and the snapshot publish at
  `:1490-1508`) projects pure local state and never sees peers'
  documents. The equivalent carrier: the per-board `Lane`
  (`board_cycle.rs:85-112`) gains
  `moved_base_keys: BTreeSet<String>` — the union of habit keys seen
  in every pulled `habits` section for this board, accumulated
  (never shrunk) at `pull_board` right after
  `pulled.sections = fold_sections(&section_docs).merged`
  (`board_cycle.rs:799`). The derivation in `sections_document` gates
  on that set. Recorded reasons: (a) the accumulated set is exactly
  the parent's bound — a key enters it only because some peer's
  X-section once carried a row for that habit, so the derived set
  stays `O(habits ever on X)`; (b) accumulation (not replacement) is
  required because a pull folds only etag-changed peers
  (`board_cycle.rs:774-779`) — a pull whose fetched payloads carry no
  habits section must not erase the gate; (c) the fold-first law
  (`board_cycle.rs:22`, publish-after-first-pull) guarantees the gate
  is populated before the first publish.

- **W-7 — The pure derivation helper lives in the domain** (the SRP
  line, AGENTS §2): `pub fn moved_habit_records_for(habits:
  &BTreeMap<HabitId, Habit>, board: BoardId, base_resident:
  &BTreeSet<String>, author: Option<AuthorId>) ->
  BTreeMap<String, HabitRecord>` in `appdata.rs` beside `habits_for`
  (the filter: live ∧ `habit.board != board` ∧ `clocks.board > epoch`
  ∧ `base_resident.contains(id-key)`). Both actors call it and insert
  into their overlay/section maps; neither re-implements the
  predicate. The emitter invariant this relies on: a `Live` row always
  sits in the section matching its board claim (both emitters project
  by `habit.board`), so a `Live` row and a derived `Moved` row for the
  same habit never collide in one overlay.

- **W-8 — Doc amendments riding the same edits**: the `HabitRecord`
  header comment's D-H11 sentence (`appdata.rs:970-975`) gains the
  supersession note (the `Moved` variant carries the target board
  deliberately — parent D4 supersedes "no board rides the wire" for
  the move fact; `Live` rows still carry none);
  `habits_for`'s "Foreign-board habits never emit" (`appdata.rs:2906`)
  gains the derived-`Moved` exception; `union_habits`' competition
  sentence (`appdata.rs:1958-1964`) gains the `Moved` clause. No
  docs/ or ADR file owns D-H11 (verified: the law lives in code
  comments and the habit-sync-tails design plan), so no ADR amendment
  is needed — the parent plan §0 D4 is the supersession record.

- **W-9 — Explicitly unchanged** (so nobody "fixes" them):
  `union_habits` needs **no code change** (its arms are
  shape-wildcards; `Moved` participates through
  `competition_clock`); `effective_clock_of` gains no field (W-2);
  `pipeline.rs` needs no change (its `fold_habits` wrapper at
  `pipeline.rs:1544-1558` and call sites `:1024`/`:2038` pass rows
  through); the Tombstone and `Verbatim` fold arms are untouched;
  storage, UI, CLI untouched.

- **W-10 — Snapshot expectation: zero insta snapshots change.** The
  engine command path is untouched (fold_habits is sync-lane only);
  every pre-existing habit fixture carries an epoch board stamp, and
  the epoch stamp is inert in both new duels (W-3/W-4) — the same
  property D5.1 pins. A snapshot shifting is a regression to diagnose,
  never a re-baseline (the chunk-4 golden law's spirit). UI goldens
  are out of scope by definition (no UI change).

## 3. The §0b re-derivation — what closes, what the walk overstates

The parent's §0b walk is normative, so this plan re-derived all three
orderings against the actual fold law (whole-row LWW on the effective
clock, `merge.rs:1424` — plus the W-3 board-leg duels). Result:

- **Board convergence closes in every ordering, no data loss for the
  move itself.** The mechanism is dual: the `Moved` row (duel
  `(mA, A) > (epoch, _)`) re-homes devices whose source-section fold
  sees it, and the target section's `Live` row carrying
  `clocks.board = mA` re-homes devices through the **lost-arm** leg
  duel (W-3) when their own newer content wins the whole-row duel.
  Fresh devices adopt the source section's stale row transiently
  (order 3) and re-home within one pass; a peer's newer-content row
  (`mC > mA`) may displace the `Moved` row in a merged section's
  union, and the target row + lost-arm duel still re-homes everyone.
  The epoch default keeps every pre-chunk-1 row losing every board
  duel (D3), so pre-change rows fold byte-identically to today.
- **The walk's title/order lines overstate the delivered law.** Step 1
  ("title duel … → title adopts mB") and step 4 ("order duel … → B
  adopts A's appended order") describe **per-leg** duels for title and
  order. The delivered fold (and D5.1 as written) duels only the
  board leg; content legs follow the existing whole-row LWW. No
  single `mB`-vs-`mA` relation satisfies both lines under whole-row:
  with `mB > mA` the title adopts (step 1 ✓) but B's stale order
  value propagates instead of A's appended order (step 4's order line
  ✗); with `mB < mA` B's title edit is clobbered by A's wholesale row
  (step 1 ✗) while the appended order survives (step 4 ✓). This is
  not a new loss class — it is the documented whole-row granularity
  family (a newer reorder clobbers a concurrent title edit today,
  exactly the same way); the board move joins that family. Full
  per-leg duels would deliver the walk's lines but would change
  pre-change fold behaviour for every habit field — directly
  violating D5.1's own pinned property ("pre-change rows
  re-behaving identically"). §8 Q-1 asks the operator to confirm the
  reading this plan implements (pin the delivered law; the walk's
  title/order lines become the per-leg aspiration, same family as
  ADR 0004's documented "field-level merge refinement" residue).
- **The two properties §0b pins for tests are both deliverable and
  pinned** (§4): (a) an epoch board stamp never overwrites a real one
  (the won-arm restore in W-3); (b) the re-emission section choice
  follows `local.board` **after** the fold pass (the upsert's board
  drives the flush's `habits_for`, `appdata.rs:2913-2915`).

## 4. Test catalogue (TDD, contractual names — the parent §4 list is the floor)

Codec (`crates/taskboard-domain/src/appdata.rs` test module):

- `moved_record_round_trips` — `Moved { to, clock, by: Some(_) }`
  serializes to exactly `{moved_to, clock, by}` and decodes equal.
- `moved_record_round_trips_without_author` — `by: None` omits the
  `by` key on the wire and decodes `None`.
- `moved_row_carries_no_old_reader_discriminator_keys` — the
  serialized `Moved` JSON has neither a `deleted` nor a `title` key:
  the structural facts that route an old build's
  `deserialize_verbatim` to `Verbatim` (the parent's
  `old_reader_demotes_moved_row_verbatim`, mapped to what the new tree
  can pin honestly — the demote itself lives in the old binary; the
  test pins its two preconditions and cites `appdata.rs:1064-1071`).
- `malformed_moved_row_demotes_verbatim_preserving_bytes` — a present
  but undecodable `moved_to` (not a UUID) or a missing `clock`
  decodes `Verbatim` with the original value preserved (the tolerant
  boundary law; also covers the unparseable-`by` demote via
  `decode_by`'s Err leg).
- `moved_row_union_lww_displaces_stale_source_row` — in
  `union_habits`: a newer `Moved` displaces an older stale `Live`
  row for the same key, an older `Moved` loses to a newer `Live` row,
  and a `Verbatim` row is never displaced by a `Moved` (the parent's
  `moved_duel_union_keeps_newest` plus the relay-preservation guard).
  This is the `competition_clock` `Moved` arm's lowest-layer owner.

Fold (`crates/taskboard-domain/src/merge.rs` test module):

- `fold_adopts_board_when_row_board_clock_wins` — D5.1 won-arm: whole
  row won + board leg won → board, stamp, and author adopt together.
- `fold_epoch_board_stamp_never_adopted_over_real_stamp` — §0b
  property (a): the row wins the whole-row duel with an epoch board
  stamp → the local stamp and board survive the clone's restore.
- `fold_board_leg_adopts_when_whole_row_loses` — the lost-arm duel
  (W-3, the convergence load-bearer): newer local content, epoch
  local stamp, row with a real stamp and older content → re-home +
  stamp + upsert, **without** adopting the row's content.
- `fold_equal_board_stamp_is_noop` — the strict duel: equal `(clock,
  by)` keeps local (both arms).
- `fold_epoch_board_stamps_are_inert` — an all-epoch fixture folds to
  exactly the pre-chunk-3 outcomes (D5.1's pinned property; not a
  "today's behaviour" pin — it is the migration-safety property the
  parent demands).
- `fold_moved_row_rehomes_live_habit_and_reemits` — D5.2: sets
  board/stamp/author and pushes the upsert.
- `fold_moved_row_for_unknown_habit_imports_nothing` — no orphan.
- `fold_moved_row_for_tombstoned_habit_imports_nothing` — the
  liveness gate; delete dominates a concurrent move.
- `fold_moved_row_older_than_local_board_stamp_is_noop` — a peer's
  re-derived `Moved` arriving after local adoption (equal or older
  stamp) is a no-op — this is also the mover's own `Moved` self-fold.
- `fold_moved_to_locally_dead_board_adopts_unconditionally` — W-4's
  no-validation law (target archived/deleted/unknown locally).
- `reemission_section_follows_post_fold_board` — §0b property (b):
  after a `Moved` fold, `habits_for(state, source)` excludes the
  habit and `habits_for(state, target)` includes it (the pure
  domain-level owner of the flush-side fact).

Convergence (same module; two-device walks over two sections, clocks
as generated constants — no wall clock, §6.1):

- `convergence_a_moves_b_edits_title_b1_first` — §0b ordering 1 with
  the walk's step-1-consistent relation (`mB > mA`): asserts board
  B2 + stamp `mA` on both devices, B's title on both, **order
  equality across devices** (the delivered whole-row outcome — not
  the walk's "A's appended order" line; the deviation comment cites
  §3/Q-1), and the re-emission section choice.
- `convergence_b2_section_first` — §0b ordering 2: B folds the target
  section first and re-homes through the **lost-arm** leg duel; the
  later `Moved` is a no-op.
- `convergence_fresh_device_b1_then_b2` — §0b ordering 3: the
  transient wrong-board adoption resolves within one pass.
- `convergence_title_edit_older_than_move_loses_content_leg` — the
  `mB < mA` relation pins the documented whole-row granularity class
  (B's title clobbered, A's appended order survives) so the family is
  explicit rather than accidental.
- `proptest_fold_habits_board_adoption_converges` — randomized two-
  device fixtures (1–2 habits, boards B1/B2, per-device monotone op
  sequences of Move/TitleEdit, shuffled section fold orders, two
  exchange rounds so post-fold re-emissions fold). Invariant: both
  devices end with equal `board`, `title`, `order`, `clocks.board`,
  `deleted`, and `by` for every habit either device knew;
  `clocks.board` equals the max minted move stamp; every habit known
  pre-exchange is representable post-exchange (no fact rows lost).
  Generator through `test_support::proptest_config(256)`. **Note for
  stage 2**: the title invariant is "converged equal on both
  devices", not "equals the max title stamp" — Q-1 decides whether
  the stronger per-leg phrasing is ordered.

Emitters:

- Deck lane (`flush.rs` tests, the `:921` module's harness):
  `source_section_emits_moved_for_base_resident_moved_habit` (base
  carries the habit's row in the source section, local habit on the
  target with a real stamp → the overlay gains the `Moved` row);
  `no_moved_emitted_without_base_row` (the D6 bound — an `Absent`
  base or a base section lacking the habit emits nothing).
- Files lane (`board_cycle.rs` tests, the `:1849` module — the
  `sections_document` harness at `:2027` is the pattern):
  `files_lane_publishes_moved_row_from_retained_gate`;
  `files_lane_gate_accumulates_across_pulls` (the W-6(b) monotone
  law: a pull with no habits section never shrinks the gate);
  `no_moved_emitted_without_base_row` (the gate lacking the key).

Ownership notes (one behavior, one test, lowest layer — AGENTS §5):
the parent's `live_row_clocks_board_rides_the_wire` and
`habit_clocks_board_default_absent_epoch` are **chunk 1's** — landed
at `habit.rs:1638-1664` (default-absent decode + serialize-always) —
and are not duplicated here; the record-level Live decode has no
board-specific logic (it passes `clocks` through serde), so no
record-level duplicate is added.

## 5. Mutation plan (bounded, changed-lines)

`taskboard-domain` is mutation-tested (the `domain-behavioural` /
`domain-data` shard families, testing_strategy §13). Stage 2 runs two
scoped shards through the sanctioned wrapper, ≤ 30 min total, the
dispatch-mandated flags, no `--jobs`:

```sh
scripts/mutants-gate.sh -p taskboard-domain --in-place --test-tool nextest \
  --test-workspace=false --file crates/taskboard-domain/src/merge.rs \
  --re 'fold_habits'
scripts/mutants-gate.sh -p taskboard-domain --in-place --test-tool nextest \
  --test-workspace=false --file crates/taskboard-domain/src/appdata.rs \
  --re 'competition_clock|deserialize_verbatim|moved_habit_records_for|serialize'
```

The `--re` patterns are real identifier words as they appear in mutant
names, unanchored (the §13 caveats: `$`-anchored patterns miss
`FnValue` mutants; bare `--re` without `--file` widens to unrelated
struct-field mutants). Survivors get boundary tests from §4's
catalogue — the expected new decision points are the duel tuple
directions (both arms), the epoch-inert restore, the `Moved`
liveness/unknown gates, and the derivation's membership predicate.

**Accept-list pins that will shift** (reported, never edited — the
dispatch ruling for this chunk; the carry is the dispatcher's, and
must land before the next Monday full sweep or the two surviving
mutants below will fail it as off-list):

- `crates/taskboard-domain/src/merge.rs:2267:23` (the
  `apply_remote_soft_delete` `delete !` pin, log-only class b, issue
  #1607) — every fold-region insertion (W-3/W-4) lands above it; the
  new coordinate is the old line + the net inserted lines.
- `crates/taskboard-domain/src/appdata.rs:2042:37` (the
  `union_habit_events` `replace > with >=` pin, equivalent class c,
  issue #1606) — the `Moved` variant + codec arms (W-1/W-2) land above
  it; the derivation helper sits **below** it and does not count.
- No `pipeline.rs` pin shifts (W-9: the file is untouched), and
  `merge.rs:196:10` / `habit.rs:3355:61` sit above the edited regions
  and do not shift.

Stage 2 measures and reports the exact new coordinates in its report
(read the source at the reported line before claiming it — the
chunk-1 carry's stage-3 correction precedent is on record).

## 6. Snapshots, carriers, bookkeeping

- **Snapshots**: zero expected (W-10). No engine command path, no UI,
  no storage change; all existing habit fixtures carry epoch board
  stamps and the epoch stamp is inert in both new duels.
- **Compile-forced carriers**: none (§0). The variant is matched
  exhaustively only where this chunk already edits.
- **Bookkeeping**: none — chunk 4 owns the census; no ADR (W-8); no
  backlog entry closes from this chunk.
- **Clock discipline**: every new test uses generated constants for
  stamps (the proptest strategy and the convergence fixtures) — no
  fixture or assertion reads a wall clock (§6.1/6.2; the fold takes
  stamps as data by construction).

## 7. Anchor verification record

Every anchor re-verified on this worktree at `2c4b6859e`: `HabitRecord`
`appdata.rs:983-1027` (Live `:997-1016`, Tombstone `:1020-1024`,
Verbatim `:1026`, the demote posture `:993-999` and `:1064-1071`), the
serialize arms `:1173-1227` (Tombstone `:1215-1223`),
`competition_clock` `:1030-1053`, `by` `:1055-1062`, `decode_by`
`:326-336`, `union` `:1711`, `union_habits` `:1965-1981` (Verbatim
guard `:1970`), `habits_for` `:2901-2942` (`.or(author)` `:2931`);
`fold_habits` `merge.rs:1386-1483` (won arm `:1424-1441`, lost arm
`:1442`, None arm `:1443-1465`, Tombstone `:1468-1477`, Verbatim
`:1479`), `effective_clock_of` `:1492-1504`; pipeline wrapper
`pipeline.rs:1544-1558`, call sites `:1024`/`:2038`; Deck flush
`flush.rs:271-292` (base), `:438` (overlay_habits), `:505` (union);
files lane `board_cycle.rs:85-112` (Lane), `:799` (fold_sections
merge), `:1274-1286`/`:1490-1508` (the two publish sites),
`sections_document` `:1742-1800` (`habits_for` at `:1769-1770`),
substrate `fold_sections` `board_fold.rs:219-234`; planner move leg
`command.rs:3489-3507` (no `by` stamp), refusal `:3416-3426`;
`HabitClocks.board` `habit.rs:477-486`, `epoch_clock` `:492`, chunk-1's
serde tests `:1638-1664`; migration 0034 + `ck_board` reads
`repo.rs:2232,3601,3624`. The parent's `appdata.rs:983-1025` /
`merge.rs:1382-1478` / `flush.rs:431-449` / `board_cycle.rs:1686-1744`
anchors all shifted by the merged chunks 1–2; the coordinates above
are the current ones. `scripts/mutation-accepted.txt` pins read at
lines 255/261 (the two that shift) and the chunk-1 carry note at the
header.

## 8. Operator questions

- **Q-1 (the §0b discrepancy; non-blocking for dispatch on the
  recommendation)**: the accepted walk's title/order end-state lines
  describe per-leg field duels; the accepted D5.1 delivers a
  board-leg-only extension and pins "pre-change rows re-behaving
  identically", which per-leg title/order duels would violate. This
  plan implements D5.1 literally (board-leg-only) and pins the
  delivered invariants: board converges everywhere (proved for all
  three orderings, §3); content converges on the whole-row winner's
  row (a documented loss class that pre-exists this feature). The
  walk's "title adopts mB" / "order adopts A's appended order" lines
  hold only under a per-leg fold redesign. **Recommendation**:
  accept the board-leg-only law, annotate §0b's title/order lines as
  the per-leg aspiration (ADR 0004's "field-level merge refinement"
  family), and keep this chunk's proptest invariant at "converged
  equal". The alternative (order a per-leg habit fold as a separate
  chunk with its own convergence walk) is a behaviour change for
  every existing habit field and should not ride the wire-format PR.
- **Q-2 (non-blocking, recorded for the hold note)**: a moved habit
  whose target board is locally dead (the W-4 race) sits invisible to
  board-scoped UI until the board row resolves — pre-existing
  behaviour for unknown-board adoptions, made reachable by this
  feature. No code change proposed; the operator may want a backlog
  row for a dead-board-habits surface audit after chunks 4–5 land.

## 9. Stage-2 ruling note (2026-12-15, dispatcher)

**Q-1 is ruled on this plan's RECOMMENDATION** (the §0b discrepancy,
recorded §3/§8 Q-1): the delivered law is **board-leg-only** — only
`clocks.board` duels for the board (W-2/W-3); `board` never joins
`competition_clock`/`effective_clock_of`; content legs keep the
existing whole-row LWW; §0b's title/order end-state lines stand as the
per-leg aspiration (ADR 0004's documented field-level-merge-refinement
family), and this chunk's proptest invariant stays "converged equal"
state across devices. A per-leg habit-fold redesign is NOT ridden into
this chunk. The UX-coverage pairing is unchanged: `reemission_section_follows_post_fold_board`
remains the test-stage self-check anchor for the sync fold leg
(US-1/S5), and stage 3 re-runs `scripts/ux-coverage.sh
.artifacts/plans/2026-12-14-habit-target-board-reassign-ux-plan.md
--gate` per the dispatch discipline. Additionally, a proptest/convergence
design consequence is recorded for stage 2: the pre-exchange habit
fixtures carry a **shared author** (`by`, the synced pre-partition
row's author) — the precondition that makes the `by` leg of the
converged state well-defined under the delivered duel law.

## Stage-2 prompt (implementation — paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for chunk 3 of the #1766 habit board reassign dispatch ("wire + fold", branch feat/sync-habit-move-wire). MERGE-HOLD CHUNK (wire format).

1. Read AGENTS.md, .artifacts/plans/2026-12-14-habit-target-board-reassign-plan.md (§0 D4-D6, §0b, §4), and the stage-1 plan (.artifacts/plans/2026-12-14-habit-board-move-chunk3-wire-plan.md — W-1..W-10 are binding; §3 records the §0b discrepancy and Q-1's recommendation you implement) in the worktree ../taskboard-WT-feat-sync-habit-move-wire (branch feat/sync-habit-move-wire). Recreate the worktree on that branch if missing (worktree-doctor.sh first from the main checkout; <branch>-v2 if the branch landed — AGENTS §8).
2. Implement exactly per the approved plan, TDD, every commit standalone (rebase-merge hygiene). NO deliberately red commits (2026-12-13 operator ruling): tests and implementation land together in green commits; red-run evidence (command + failing assertion summary) goes in the commit body. Hard rules: taskboard-domain stays pure (no network/UI/async — AGENTS §2); network IO stays in the sync actor crates; the wire decode is the tolerant boundary (a malformed Moved row demotes Verbatim, never a document failure, never a silent rewrite); SPDX header (MIT OR Apache-2.0), #![forbid(unsafe_code)] stays; no sleeps in tests; no text assertions (typed matches! and structural facts only); no quality ceilings; clock discipline (stamps are generated constants — never a wall read); proptest for the fold convergence (AGENTS §5); one behavior, one test, lowest layer.
3. Every cargo invocation routes through scripts/memory-gate.sh <command> — never bare cargo, never --no-verify on hooks. The full suite runs ONLY as: scripts/run-quality-gates.sh cargo nextest run --workspace (background + poll with useful work between polls; flock deferral: when the lock is contended and no useful work remains, commit all landed work, report "gate deferred: lock held by <holder>", end the stage — the dispatcher runs the gate). The coverage trio NEVER runs locally (CI's Code Coverage job is the oracle; NEVER the bare wrapper).
4. Mutation: run the two bounded shards exactly as the stage-1 plan §5 spells them (scripts/mutants-gate.sh, --in-place --test-tool nextest --test-workspace=false, --file + unanchored --re, no --jobs, ≤30 min total); fix survivors with boundary tests. NEVER edit scripts/mutation-accepted.txt — measure and report the shifted coordinates of the merge.rs:2267:23 and appdata.rs:2042:37 pins (read the source at the line you report).
5. Bookkeeping: none — chunk 4 owns the census; no ADR. Expected snapshots: zero (W-10) — a snapshot shifting is a regression to diagnose, never a re-baseline.
6. No push, no PR — shipping is stage 3's task. Never push to or merge main. No pollers survive your stage: kill every background poll/watch before you finish.
7. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization) — "no push" never means "no issues"; list the issue numbers in your report.

Report: per-gate results, the test list with red-run evidence, the proptest result, the shifted accept-list pins with their new coordinates, any deviation from the plan and why.
```

## Stage-3 prompt (review — paste-ready)

```text
You are the stage-3 REVIEW agent for chunk 3 of the #1766 habit board reassign dispatch (branch feat/sync-habit-move-wire). MERGE-HOLD CHUNK: the PR description must state plainly that this PR changes the sync wire format — it adds the HabitRecord::Moved record shape ({moved_to, clock, by}) to the board sections' habits maps — and is held for operator review before merge; devices on the previous build demote Moved rows to preserved-verbatim content (typed, per-row, no batch failure, no dead-lettering) and simply do not learn about board moves until they upgrade — say that in the PR body too.

1. Read AGENTS.md, .artifacts/plans/2026-12-14-habit-target-board-reassign-plan.md (§0 D4-D6, §0b, §4), and the stage-1 plan (.artifacts/plans/2026-12-14-habit-board-move-chunk3-wire-plan.md); review the full branch diff (git diff main...HEAD) in ../taskboard-WT-feat-sync-habit-move-wire. Begin by rebasing onto main (git fetch origin --prune; rebase onto origin/main; drop already-merged duplicates; push --force-with-lease only if history rewrote).
2. Functional focus (the invariants that could silently break): (a) the strict duel direction — equal (clock, by) stamps never adopt, in BOTH arms (a tie-flip silently resurrects old boards); (b) epoch board stamps never beat real stamps — including the won-arm restore after the wholesale clone (the clone clobbering clocks.board with the row's epoch default is the trap); (c) the LOST-arm board-leg duel exists and pushes the upsert — without it a device whose newer content wins the whole-row duel never re-homes (the convergence load-bearer; test fold_board_leg_adopts_when_whole_row_loses must not have been weakened); (d) union_habits still cannot delete — Moved rows LWW via competition_clock, Verbatim rows never displaced; (e) the D6 base-membership gate bounds section growth on BOTH lanes and the files-lane gate accumulates, never shrinks; (f) events/time entries stay board-agnostic (no accidental board filter introduced); (g) the re-emission section choice follows local.board AFTER the fold pass; (h) the fold never validates the target board's local liveness (W-4 — a validation attempt is a divergence bug); (i) no test asserts text; no fixed sleeps; the proptest is present and shrinks on failure; (j) scripts/mutation-accepted.txt is untouched by the branch.
3. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — taskboard-domain stays pure, network IO stays in the sync actor crates; a boundary violation is an SRP violation; (c) a single level of abstraction per function body: a function either orchestrates named operations or works in primitive data, never mixes (the adopt_board_leg helper shape from W-3a is the expected resolution in fold_habits).
4. Re-run the gate yourself: the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace (long-command discipline: background + poll; flock deferral — commit all landed work, report "gate deferred: lock held by <holder>", end the stage). Every other cargo via scripts/memory-gate.sh; never bare cargo; never --no-verify; the coverage trio NEVER runs locally.
5. Fix every issue directly on the branch (amend/reword — no duplicate-subject fixups). Green commits only; red-run evidence in bodies where a test was observed red first.
6. Ship: push the branch, open the PR to main with gh — the body carries the MERGE HOLD (wire format) wording AND the old-reader behaviour sentence from the header of this prompt — report the URL. Do NOT watch CI — the dispatcher owns gh pr checks. Stage 3's scope ENDS at PR-open. Never merge; never touch main. No pollers survive your stage: kill every background poll/watch before you finish.
7. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization); list the issue numbers in your report.

Report: verdict, findings (functional + mandate), what you fixed, PR URL (merge-hold wording confirmed), any remaining deviation. Never merge; never touch main.
```
