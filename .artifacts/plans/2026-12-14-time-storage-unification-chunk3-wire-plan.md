# [Plan] Time-storage unification — chunk 3: wire stamps + pause-span carriage and folds — Stage-1 Plan

- **Date**: 2026-12-15
- **Kind**: stage-1 chunk plan (three-stage dispatch, chunk 3) — the
  wire-format, fold, and planner-stamp slice of the accepted
  time-storage unification round. No code in this commit.
- **Branch**: `feat/wire-time-stamps-pause-span`, worktree
  `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-feat-wire-time-stamps-pause-span`,
  cut at `origin/main` `2c640f499`. **Chunk 1 is MERGED** (PR #1948,
  migration 0033 + the row shapes: `FieldStamp`, `PauseSpan`, the
  `effective_*` helpers — all on this base). **Chunk 2 is NOT merged**
  (in flight on `feat/engine-reopen-reflection-pause`, stage 2
  mid-run: three feat commits landed, not pushed). **The #1766
  habit-move chunk 3 is NOT merged** (stage-1 plan committed on
  `feat/sync-habit-move-wire`, stage 2 not started; branch not
  pushed). Every anchor below was read in this worktree at
  `2c640f499`.
- **Origin**: the parent plan
  `.artifacts/plans/2026-12-14-time-storage-unification-plan.md` §0
  decisions **D8's planner-stamp half, D12, D13, D20, D15, D16's
  chunk-3 row, D24** and §4 (this chunk's covers; RULED — nothing here
  re-opens a ruling); the compatibility window (parent §0, plain
  words); the UX journey plan
  `.artifacts/plans/2026-12-14-time-storage-unification-ux-plan.md`
  (the §1 invisibility ledger rows for #1521 and the wire keys; §8's
  fold/presentation-test row; R-5/R-6); the operator rulings on
  #1521/#1522/#1524 (2026-12-14: the timing bundle, lossy backfills,
  the span shape, the Q3 amendment, Q5 = A; 2026-12-15: PR #1948
  merge-approved); chunk 2's stage-1 plan
  `.artifacts/plans/2026-12-14-time-storage-unification-chunk2-engine-plan.md`
  (D-e2.5's chunk-3 boundary note, D-e6.4's legacy fallback, D-e16's
  boundary — read from the sibling worktree, READ-ONLY, branch not
  pushed); the #1766 habit-move chunk-3 plan
  `.artifacts/plans/2026-12-14-habit-board-move-chunk3-wire-plan.md`
  (W-1…W-10 — same source, READ-ONLY); ADR 0004 (the duel laws);
  AGENTS.md §5/§7/§10; `docs/testing_strategy.org` §6.1–6.2, §9, §13.
- **Status**: READY — every open question resolved below with a
  recorded decision (§2 C3-1…C3-12). **No operator question blocks
  stage 2** (§8): the design is fully ruled by the parent; two
  findings are recorded for the dispatcher/operator without blocking
  (the pre-existing stale merge.rs accept-list pin; the mixed-fleet
  recur-span strip), and one non-blocking operator FYI question is
  listed with a recommendation.

## 0. Verified anchors (all read in this worktree at `2c640f499`)

The parent §8 record was taken pre-chunk-1; chunk 1's landing moved
several anchors. These are the current numbers.

| Fact | Anchor |
|---|---|
| `authored_remote_wins` (the tuple duel, files-lane law) | `merge.rs:125-132` |
| `authored_doc_wins` (the sidecar fold's duel: strictly newer wins, tie keeps local, `Some(_) > None` rank) | `merge.rs:143-150` |
| `authored_tombstone_wins` | `merge.rs:154-161` |
| `max_ts` (the pin that stays put) | `merge.rs:195-197` |
| `fold_time_entries` | `merge.rs:1182-1258` — won arm `:1211-1220` (whole-row adopt + `updated_at = max` `:1218`), lost `:1221`, None/orphan `:1222-1238` (mints stamps `None` `:1233-1234`), Tombstone `:1241-1252`, `Verbatim`/`task: None` `:1253-1254` |
| `fold_habit_time_entries` | `merge.rs:1286-1357` — same shape (won `:1313-1321`, lost `:1322`, None `:1323-1338`, Tombstone `:1341-1352`, Verbatim `:1353`) |
| `fold_habits` | `merge.rs:1386-1483` — Live duel `:1424` (`(row_clock, *by) > (effective_clock(local), local.by)`), wholesale body `:1425-1440` (`paused_until` written `:1431`; **no `pause_span` write — the carriage gap this chunk closes**), lost `:1442`, None-arm import `:1443-1465` (**hardcodes `pause_span: None` `:1461`**), Tombstone `:1468-1477`, Verbatim `:1479` |
| `effective_clock` / `effective_clock_of` (the `clocks.paused_until` leg is already in the max chain) | `merge.rs:1488-1490` / `:1492-1504` (`:1500`) |
| The chunk-1 interim pins (this chunk amends both — §2 C3-4) | `a_wire_record_without_stamp_legs_never_wipes_local_stamps` `merge.rs:6274-6334`; `a_wire_record_without_span_legs_never_wipes_the_local_pause_span` `:6340+` |
| Existing fold tests that must stay green (mechanical field additions only) | `merge.rs:6997`, `:7672`, `:7706`, `:8435`, `:8484` |
| `FieldStamp` (chunk 1) | `tracking.rs:24-31` |
| `TimeEntry` stamps (chunk 1, inert) | `tracking.rs:92-99`; synthesis helpers `effective_start_stamp` `:109-114`, `effective_end_stamp` `:121-126` |
| `HabitTimeEntry` stamps + twins | `habit_time.rs:72-77`, `:91-96`, `:101-106` |
| `PauseSpan` (chunk 1; chrono `DateTime<Utc>` pair, serde derived) | `habit.rs:516-537` |
| `Habit.pause_span` (chunk 1, inert; serde default-absent) / legacy `paused_until` | `habit.rs:609` / `:595` |
| `HabitClocks.paused_until` — the ONE pause clock leg (epoch default) | `habit.rs:461-466`; `epoch_clock` `:491-493`; `::all` `:496-513` |
| `RecurRule.paused_until` / `pause_span` (boxed; serde default-absent; **no `deny_unknown_fields`** — the doc says so at `:686`) | `recur.rs:679` / `:699` |
| `TimeEntryRecord` enum | `appdata.rs:797-827` (`Entry` `:807-817`, Tombstone `:820-824`, Verbatim `:826`) |
| `TimeEntryRecord::deserialize_verbatim` — **the tolerant boundary: named-key reads over the whole map, unknown keys never read, never demoting** | `appdata.rs:844-900` (the `let`-tuple `:865-887`; Verbatim fallthrough `:899`); `kind` default-on-missing/present-but-unknown-Err posture `:908-915` |
| `TimeEntryRecord::Serialize` (the conditional `by` insert = the skip-on-None convention) | `appdata.rs:927-968` (`:949-953`) |
| `HabitRecord` enum | `appdata.rs:983-1027` (`Live` `:997-1016`; the `paused_until` wire key `:1004-1006`; Tombstone `:1020-1024`; Verbatim `:1026`) |
| `HabitRecord::deserialize_verbatim` (the additive default-absent reads: `paused_until` `:1099-1102`, `scheduled_days` `:1103-1106`, `reminder` `:1107-1110`; present-but-undecodable → the tuple leg fails → `Verbatim` `:1159`) | `appdata.rs:1067-1160` |
| `HabitRecord::Serialize` (additive-always: `paused_until` `:1201`; conditional `by` `:1208-1212`) | `appdata.rs:1173-1227` |
| `competition_clock` (effective clock; `clocks.paused_until` `:1045`) | `appdata.rs:1035-1053` |
| `union_habits` (Verbatim never displaced `:1970`) | `appdata.rs:1965-1981` |
| `decode_by` (reusable on any map — the nested stamp author leg) | `appdata.rs:326-336` |
| Emitters: `time_entries_for_lane` (the two lane closures `:2490`/`:2517`; row construction `:2548-2557`), `habit_time_entries_for` (`:2760-2792`; row `:2780-2788`), `habits_for` (`:2908-2942`; `paused_until` `:2925`), lane GC `:2572-2587` | `appdata.rs` |
| The recur rule's wire carriage: `ModeledValue::Recur` decode `:383`; the field encode `{v: rule_json, clock, by}` `:2221-2227` — **the span rides the rule's own serde JSON; no wire-code change** | `appdata.rs` |
| `close_all_open` / `close_all_open_habits` (**no `author` param today**) | `command.rs:785-802` / `:809-824` |
| `task_tracking_closes` (done/delete close path; callers `:1699`, `:1854`) | `command.rs:828-843` |
| `StartTracking` (mint stamps `None` `:3046-3047`) | `command.rs:3001-3098` |
| `StopTracking` (close-all reuse `:3113-3114`) | `command.rs:3099-3141` |
| `StartHabitTracking` (mint stamps `None` `:3182-3183`) | `command.rs:3142-3206` |
| `StopHabitTracking` (closure stamps `:3227-3236`) | `command.rs:3207-3253` |
| `LogTime` (mint stamps `None` `:3277-3278`) | `command.rs:3254-3287` |
| `AdjustTimeEntry` (mask law `:3305-3310`; apply `:3320-3324`) | `command.rs:3288-3332` |
| The pause arms (PRE-reshape `until: Option<NaiveDate>` — chunk 2's, untouched here) | `command.rs:3913`, `:4119` |
| `push.rs` — Deck push coalescer; imports entities only (`push.rs:22-25`); `PushTarget::Document` `:55-57` — **carries no record shapes; no change** | `push.rs:1-57` |
| `pipeline.rs` fold wrappers (signatures unchanged by this chunk) | `pipeline.rs:1523-1600`; call sites `:1018`/`:1024`/`:1032` |
| Snapshot scenario with tracking commands (the only snapshots that legitimately change) | `crates/taskboard-state/tests/snapshots.rs:1349-1374` (s36a/s36b); the entry rows in `snapshots/s36a_persisted_state.snap:129-138` |
| Compile-forced carriers OUTSIDE this chunk's files (test constructions) | `crates/taskboard-state/tests/snapshots.rs:3091` (`TimeEntryRecord::Entry`); `crates/taskboard-sync-files/src/board_fold.rs:251` (same) |
| Accept-list pins (current true coordinates, read at this tip) | `merge.rs` `!` of `apply_remote_soft_delete` at **`2273:23`** (fn `:2249`) — the accepted file still says `2267:23` (STALE, §6); `appdata.rs:2042:37` (correct); `command.rs:1294:37` ×3, `:2396:17`, `:2410:17`, `:3715:23`; `tracking.rs:538/:547`; `habit.rs:3355:61`; `recur.rs:104/:106`, `:895:38` ×2 |

## 1. Wire-format classification (the operator's hold note)

This is the answer the merge hold exists to surface. Everything is
read from the codec at `2c640f499`.

### 1a. Exactly what changes on the wire

Three record shapes grow additive keys; one field's *value* grows a
key without any wire-code change:

1. **`TimeEntryRecord::Entry`** (`appdata.rs:807-817`) gains
   `start_stamp: Option<StampRecord>` / `end_stamp: Option<StampRecord>`
   where `StampRecord { clock: rfc3339, by: uuid|null }` (the manual
   map codec's additive-key law; the `kind`/`by` precedents). New
   writers emit both legs ALWAYS (§2 C3-2); the keys are omitted when
   a leg is `None` (the skip-on-None `by` convention, `:949-953`) so a
   relayed old row re-serializes byte-identically (C3-2).
2. **`HabitTimeRecord::Entry`** (`appdata.rs:2600-2612`) gains the
   same two legs, same shape, same laws.
3. **`HabitRecord::Live`** (`appdata.rs:997-1016`) gains
   `pause_span: Option<{from, until}>` default-absent beside the kept
   `paused_until` date key (`:1004-1006`) — the `PauseSpan` serde pair
   (RFC-3339 strings). The Tombstone arm is untouched (a tombstone
   carries no pause data).
4. **`RecurRule.pause_span`** (`recur.rs:699`) rides the rule's own
   serde JSON inside the existing `tasks.recur` document field
   (`appdata.rs:2221-2227` wraps `{v: rule_json, clock, by}`) — **a new
   key inside an existing field's value, zero wire-code change**; the
   rule serde is default-absent and has no `deny_unknown_fields`
   (stated in the field's own doc, `recur.rs:686`).

Nothing else changes: no new record variant (the #1766 `Moved` shape
is a different round), no section rename, no key rename, the legacy
`clock` key (= `updated_at`) stays and every writer maintains it.

### 1b. What an OLD build does with each new key (proved from the decode)

**It ignores the key and still decodes the row as live — never a
`Verbatim` demote.** The decodes are hand-rolled named-key reads over
the row's whole JSON map: `TimeEntryRecord::deserialize_verbatim`
builds its `let`-tuple from `map.get("task")/.get("title")/.get("start")`
… only (`appdata.rs:865-887`), and `HabitRecord::deserialize_verbatim`
likewise reads `title`, `clocks`, `paused_until`, … by name
(`:1115-1143`). A map carrying extra unknown keys still satisfies every
required leg, so:

- a new-format **time-entry row** decodes `Entry` on an old build — it
  sees the new `start`/`end` values through the existing keys, folds
  the row by the legacy `(clock, by)` whole-row duel exactly as today;
  it sees a reopened entry as *open* (`end: null`) and never re-closes
  it (no write path stamps an end except a real later stop — the
  parent D12 law);
- a new-format **habit row** decodes `Live` — it keeps reading the
  `paused_until` date key (new writers keep emitting it, derived from
  the span by chunk 2's mint) and never learns the span exists. A
  *scheduled* pause's legacy date is future, so an old build reads it
  as an active pause-through-date — the documented D20 mixed-fleet
  cost, self-healing at upgrade;
- a spanned **recur rule** decodes with `pause_span` silently dropped
  at serde decode (unknown fields ignored, no `deny_unknown_fields`).

This is the additive-key posture, deliberately different from the
#1766 `HabitRecord::Moved` case (a new *variant* whose required
discriminator key routes an old reader to `Verbatim` — that plan's §1
distinguishes the two postures; this chunk adds keys on *existing*
shapes, so the demote path is never taken).

**The one structural caveat, pinned by test (§3 c5/c11)**: a *present
but undecodable* new key demotes the whole row to `Verbatim` with the
bytes preserved (the `anchor_time`/`scheduled_days` posture — the
tuple leg fails, `appdata.rs:1159`) — never a silent rewrite of the
bad leg. The tolerant boundary keeps its law: one malformed row
demotes, the document never fails, and `Verbatim` rows are never
ordered against and never displaced (`union_habits` guard,
`appdata.rs:1970`), so the fact survives old-build relays verbatim.

### 1c. Does a mixed fleet lose facts or merely delay them?

- **Time-entry stamps**: values ride the existing keys — nothing is
  lost, only *precision* is delayed. An old writer's whole-row write
  carries its stale view of fields it did not touch, so a concurrent
  new-device per-field change can be dropped for one fold generation
  (the F-4 loss survives across mixed versions — parent compatibility
  window verbatim); after the old build's row wins once, its write
  ranks the field and the next real write converges.
- **Habit pause spans**: an old build's newer whole-row write drops
  the span key but keeps the `paused_until` date (it decoded it), so
  coverage survives through the legacy date law on new builds — the
  span's *scheduled-ness* (not-excusing-yet) is the only casualty, the
  same known cost as §1b, self-healing at upgrade.
- **Recur spans** — the one real key-strip: an old build that
  *writes* a task (any `clocks.recur`-stamped RMW) re-emits the rule
  from its decoded struct, which dropped `pause_span` at serde decode,
  so its newer write replaces the spanned rule with a span-less one.
  The through-date keeps the series fully paused/functional (D6's
  promise), and the span returns on the next new-build pause write.
  One fold generation of loss, the same F-4 class, recorded — not a
  regression against the parent's ruled window.
- Nothing corrupts, nothing dead-letters, nothing error-logs; the
  window ends when every device runs this round's build, and documents
  are exchanged pairwise — no server-side cut-off and no migration
  deadline (parent §0).

### 1d. The compatibility window in plain words (for the PR body)

Two devices on this round's build: full per-field convergence for time
entries, pause spans understood everywhere. An old-build device
reading new documents ignores the new keys: it sees a reopened entry
as open (never re-closes it), a paused habit via the kept through-date
(a scheduled pause reads as an active one until it upgrades), time
entries via the kept row clock. A new-build device reading old
documents synthesizes stamps from the row clock (today's exact fold)
and pauses via the through-date. The known cost: an old writer's
whole-row write can drop a concurrent new-device per-field change for
one fold generation, and a spanned recur rule rewritten by an old
build loses its span key until the next new-build pause write. **This
PR changes the sync wire format (additive keys on three record shapes)
and is held for operator review before merge.**

## 2. Design decisions register (C3-1…C3-12, binding for stage 2)

### C3-1. The wire legs' shapes and decode posture

`StampRecord` is the wire form of `FieldStamp`:
`{ "clock": <rfc3339>, "by": <uuid>|null }` — a plain serde struct
defined once in `appdata.rs` (the wire vocabulary stays wire-local,
the `TimeEntryKind::text_form` precedent). Decode law per leg, the
`scheduled_days` posture verbatim:

- key absent or `null` → `Some(None)` (the leg is absent);
- key present and decodable → `Some(Some(stamp))` — the nested `by`
  decodes through the existing `decode_by` on the stamp's sub-map
  (`appdata.rs:326-336` is map-generic);
- key present but undecodable → the tuple leg fails → the row demotes
  `Verbatim(raw)` with the original bytes (`:899`/`:1159`) — never a
  silent rewrite.

`HabitRecord::Live`'s `pause_span` leg: absent/`null` → `Some(None)`;
present and decodable → `Some(Some(span))`; present but undecodable →
`Verbatim`. The `pause_span` key serializes ONLY when `Some`
(conditional insert, the `by` convention `:1208-1212`) — an unpaused
habit's wire form stays byte-identical to today's (the chunk-1 field
doc's promise at `habit.rs:596-608`).

### C3-2. The encode law: always emit, synthesize, never rewrite a relay

The emitters (`time_entries_for_lane` `:2548-2557`,
`habit_time_entries_for` `:2780-2788`) fill both stamp legs from the
row's own `effective_*` helpers (`tracking.rs:109-126`,
`habit_time.rs:91-106` — the D15 single-source law; a tiny
`StampRecord` conversion helper defined once in `appdata.rs`). A row
whose stored leg is `None` therefore emits its synthesized
`(updated_at, by)` rank — the parent D12 "new writers always emit
both". `habits_for` (`:2918-2932`) fills `pause_span:
habit.pause_span` beside the kept `paused_until: habit.paused_until`
(`:2925`). The SERIALIZER, unlike the emitters, skips `None` legs — so
a `Verbatim`-decoded old row relayed through the union
(decode → re-serialize) does not grow keys it never had (the
no-silent-rewrite law; pinned by §3 c6). `push.rs` needs no change
(its imports and `PushTarget` carry no record shapes, `push.rs:22-57` —
the flush overlay is built by the domain emitters the sync actors
call; verified `flush.rs:391/:431/:438`, `board_cycle.rs:1761/:1770/:1787`).
`pipeline.rs` needs no change (the fold wrappers `:1523-1600` pass
rows through; signatures unchanged).

### C3-3. The per-field fold law (uniform, one duel helper)

`fold_time_entries` and `fold_habit_time_entries` keep their
signatures and their `TrackingFoldChanges`/`HabitTimeFoldChanges`
outputs. For each `Entry` row with a local row present:

1. **Row-level fields** (`task`, `task_title`, `kind`, and the `by`
   slot) duel exactly as today: `authored_doc_wins(clock, by,
   updated_at, local.by)` (`merge.rs:143-150`; won → adopt, lost →
   keep — the documented whole-row granularity for the unstamped
   fields, unchanged).
2. **Per-field legs** (`start`/`end`, each with its stamp): duel the
   EFFECTIVE stamps — remote `(leg.stamp or (clock, by))` vs local
   `row.effective_start_stamp()`/`effective_end_stamp()` — under the
   same `authored_doc_wins` tuple law. The winner's **value AND
   stamp** are adopted together; the adopted stamp MATERIALIZES as
   `Some(FieldStamp)` even when it was synthesized from the row write
   (the stamp must rank the field's true last write; leaving `None`
   would re-rank the leg at the next unrelated `updated_at` bump).
   A lost leg keeps the local value and stamp untouched.
3. **`updated_at = max(local.updated_at, clock)`** in every arm that
   changed anything (the legacy clock must keep ranking for old
   readers). Pinned invariant: `updated_at == max(effective stamp
   clocks)` after any fold (§3 p3) — it holds because every planner
   write bumps `updated_at` to the moved leg's stamp (C3-7) and folds
   take maxes.
4. **Uniformity is the old-format equivalence**: a decoded row with
   absent legs synthesizes its effective stamps from `(clock, by)` —
   the very tuples today's whole-row duel uses — so an old document's
   per-field duels degenerate to the whole-row law bit-for-bit (same
   winners, same values); the only delta vs the pre-round fold is the
   materialized `Some` stamps, a field the pre-round fold always left
   `None`. Pinned by the characterization proptest (§3 p2), which
   folds stamp-less documents against a reference whole-row
   implementation in the test.
5. **Push discipline**: the upsert pushes when anything landed (a
   per-field win in a lost-row duel included — otherwise the merged
   field never persists; today's `Some(_) => {}` `:1221`/`:1322` arm
   narrows to "nothing changed").
6. The orphan-import arm (`:1222-1238`/`:1323-1338`) adopts the wire
   legs into the new row (`start_stamp: row.start_stamp` instead of
   the hardcoded `None`); Tombstone and `Verbatim` arms unchanged.

The duel helper is ONE function beside the folds
(`fn field_stamp_wins(remote: &FieldStamp, local: &FieldStamp) ->
bool`, the `authored_doc_wins` tuple applied to the pair), consumed by
both entry-family folds — a second copy is a stage-3 finding (D15).

### C3-4. The chunk-1 interim pins graduate (recorded amendment)

`a_wire_record_without_stamp_legs_never_wipes_local_stamps`
(`merge.rs:6274`) pinned "the wire has no legs" — a fact this chunk
retires. Its law graduates: **a leg the remote LOSES never wipes the
local stamp; a leg the remote WINS adopts the winner's stamp** (an
old-format winner's row write genuinely is the field's last write, so
materializing its rank is honest, not a wipe). The test is amended in
place and renamed
`a_stamp_leg_the_remote_loses_never_wipes_the_local_stamp`, plus one
new test pinning the won-leg materialization (§3 f7/f14) — extended,
not duplicated, with this reason recorded. The habit twin
(`:6340`) KEEPS its meaning (the pause span adopts only with the
row duel, so a lost row — span `Some` or `None` — never wipes the
local span) and gains the wire-leg variants (§3 f15).

### C3-5. The habit pause-span carriage and the triple law (D20)

`fold_habits` changes in exactly two places:

- **Wholesale arm** (`:1425-1440`): `local.pause_span = *pause_span;`
  lands beside `local.paused_until = *paused_until;` (`:1431`) — the
  triple (span + through-date) rides the row wholesale under the ONE
  `clocks.paused_until` clock leg already in the effective-clock chain
  (`:1500`); it adopts all-or-none by construction (both legs come
  from the same row), pinned by test (§3 f10). No second clock is
  added; `effective_clock_of` is untouched (the #1766 W-2 law keeps
  `board` out of the chain independently).
- **None arm** (`:1461`): `pause_span: *pause_span` replaces the
  hardcoded `None`.
- **The legacy-fallback agreement** (chunk 2's D-e6.4): the fold never
  normalizes span-vs-date — it copies both verbatim from the winning
  row, so a span-less row with a date (`paused_until: Some,
  pause_span: None` — every pre-chunk-3 writer and every old build)
  lands as-is and stays paused through the engine's date fallback;
  a span-carrying row whose span leg is absent never clears the local
  date unless the row duel was won (and then the row's own date
  replaces it). Pinned by §3 f11. **The rules fold needs nothing**:
  the recur rule folds whole-value under `clocks.recur` (the rule
  JSON's new key rides inside it); no `merge.rs` rule-fold change.

### C3-6. The recur span: carriage by serde, tests only

No production code change. The rule's `pause_span` (`recur.rs:699`)
serializes inside the rule JSON; the wire round-trips through
`ModeledValue::Recur` (`appdata.rs:383` decode, `:2221-2227` encode).
Tests pin: round-trip with/without the span; the serialized rule JSON
carries `pause_span` only when set; the rule serde ignores unknown
keys (the old-reader tolerance precondition — cited, as the behaviour
lives in the old binary; the `habit-move` plan's honest-pin approach).

### C3-7. The planner stamp writes (D8's chunk-3 half) and the author threading

Every mutating tracking plan writes the stamps of the legs it touched,
each as `FieldStamp { clock: now, by: author }`:

- `LogTime` (`:3264-3279`): `start_stamp` AND `end_stamp` =
  `(now, author)` (both legs minted by the one command).
- `StartTracking` (`:3036-3048`) / `StartHabitTracking` (`:3173-3184`):
  both stamps `(now, author)` on the minted open row (the end leg's
  stamp ranks the mint — a later reopen duel needs an inherited end
  rank older than the reopen's, which is exactly this value).
- `StopTracking` / `StopHabitTracking` / `close_all_open` /
  `close_all_open_habits` / `task_tracking_closes`: `end_stamp =
  (now, author)` beside the existing `end`/`updated_at` writes —
  **the close-all helpers gain an `author` parameter** (`:785-824`;
  five call sites `:1699`, `:1854`, `:3032-3033`, `:3113-3114`,
  `:3167` — `author` is in scope at every one, the `plan_command`
  signature).
- `AdjustTimeEntry` (`:3320-3324`): the moved leg(s) stamp
  `(now, author)`; the untouched legs keep their stored stamps (the
  mask law `:3305-3310` already excludes no-op churn). Start-only,
  end-only, and kind-only adjustments each leave the other leg's
  stamp verbatim.
- The other `TimeEntry`/`HabitTimeEntry` constructors are test-module
  fixtures only (verified: `focus.rs:360`, `calibration.rs:265`,
  `persistence.rs:1765`, `habit_time.rs:166` are `#[cfg(test)]`) — no
  production writer is missed. The reopen verbs are chunk 2's (its
  D-e2.5 explicitly hands these planners to this chunk and keeps its
  own mint's fresh `end_stamp` law consistent with it).

### C3-8. Dependency on chunk 2 — precise, and the dispatch order

**Every piece of this chunk is independent of chunk 2 at the compile
and semantics level.** Verified against chunk 2's landed plan (D-e16:
it touches NO function in `merge.rs`/`pipeline.rs`/`appdata.rs`/
`push.rs`):

- Wire records/encode/decode (`appdata.rs`): carries whatever span
  state exists — all `None` until chunk 2 mints spans; a document
  without spans is the pre-chunk-2 normal (parent prompt 3.1 step 4).
- Per-field folds + proptests (`merge.rs`): the reopen-vs-stop walk
  uses hand-built wire rows (`end: null` + `end_stamp`) — expressible
  on today's wire without chunk 2's commands; the pause-triple
  adoption needs only chunk 1's fields (landed).
- Planner stamp writes (`command.rs`): the EXISTING verbs only —
  chunk 2's reopen arms and pause reshape are disjoint functions.

The only coupling is textual, in `command.rs`: chunk 2's new reopen
arms call `close_all_open`/`close_all_open_habits`, whose signatures
this chunk extends with `author` (C3-7). Whichever lands second
rebases mechanically (chunk 2's own D-e2.5 anticipates "chunk 3
unifies the writers"; its landed feat commits already stamp a fresh
`end_stamp` in the reopen mint, consistent with this chunk's law).
**Recommended dispatch order: chunk 3 first or in parallel with
chunk 2's in-flight stage 2** (staggered ≥3 minutes, the resource
law) — chunk 3 is the MERGE HOLD chunk, so starting it earliest gives
the operator's wire-format review the most wall time, and chunk 2
rebasing over this chunk's landed stamp writes is the direction its
plan already names. Nothing in this chunk waits for chunk 2's landed
commands or payloads.

### C3-9. Interaction with the #1766 habit-move wire chunk (conflict surface)

The #1766 chunk 3 (branch `feat/sync-habit-move-wire`, **not pushed**;
plan read READ-ONLY from the sibling worktree) edits `HabitRecord`
(new `Moved` variant + codec arms + `competition_clock`/`by` arms),
`fold_habits` (the board-leg duel restructuring the wholesale arm:
pre-clone capture + clone + board duel + restore; a new `Moved`
application arm; the lost-arm board duel), `habits_for` (doc
amendment + the `moved_habit_records_for` helper beside it), and the
two sync actors' flush lanes. This chunk edits the SAME functions'
habit parts. **Guaranteed line-conflict surface** (both branches are
unpushed, so the rebase is mechanical, not semantic):

1. `HabitRecord` enum + `Serialize` + `deserialize_verbatim` — they
   add a variant and its arms; we add the `pause_span` leg and its
   named-key read. Compose: both are additive; their `Moved` arm and
   our `pause_span` read are different blocks.
2. `fold_habits` wholesale arm — their restructure wraps the clone
   with the board capture/restore; our `pause_span` line lives inside
   the clone block. **Composition law**: their restore touches only
   `clocks.board` (W-3's epoch-restore), never `paused_until`/`
   pause_span` — the two laws compose without interaction; the rebase
   places our line inside their clone block.
3. `habits_for` — they amend the doc and add a helper beside it; we
   add the `pause_span` leg to the `Live` construction (`:2925`
   neighbour). Trivial.
4. Accept-list pins — both chunks shift `merge.rs` `2273:23` (their
   plan says `2267:23`, itself stale, §6) and `appdata.rs:2042:37`;
   the second lander re-measures both (§6).

**Merge order recommendation: this chunk lands first, #1766's chunk 3
rebases over it.** Our additions are one-line additive legs in their
edited blocks; their wholesale-arm restructure is the larger rewrite,
so the smaller surface rebasing over the larger minimizes total rebase
work. Their stage 2 has not started (only the stage-1 plan + the Q-1
ruling commit on the branch), so the order is still free. No semantic
dependency exists in either direction (their `Moved` rows and our
span/stamp legs touch different fields and different clock legs).

### C3-10. Scope discipline (the hard boundaries)

Domain codec + folds + the emitters' carriage + the existing
planners' stamp writes. **Non-goals**: no UI, no CLI, no storage
crate (no schema, no codec, no `.sqlx/` regen), no migration, no new
command, no command semantics (the pause mint/validation/undo and the
containment readers are chunk 2's; the pause arms at `command.rs:3913`
/`:4119` are untouched), no `reminders.rs` (the `AtInstant` type is
unchanged — the parent's explicit warning), no census, no ADR. The
only sanctioned edits outside `taskboard-domain` are the two
compile-forced TEST constructions (`snapshots.rs:3091`,
`board_fold.rs:251` — mechanical `start_stamp: None, end_stamp: None`
additions, the chunk-1 D-c9/D-e15 carrier precedent). If a build
seems to force anything else, STOP and report.

### C3-11. Sonar duplication law

One duel helper (C3-3), one `StampRecord` conversion + one
`decode_stamp_record` pair (C3-1), defined once each; the two entry
families' folds stay separate functions calling the shared helper;
the two lane emitters share `time_entries_for_lane` as today. New-code
duplication ≤ 3%; stage 3 reviews any helper that appears twice with a
diff tool.

### C3-12. Mutation plan (bounded, changed-lines, ≤ 30 min total)

Two primary shards through the sanctioned wrapper (the §13 pairing
law: `--file` always with an unanchored identifier-word `--re`; no
`--jobs`; `--in-place --test-tool nextest --test-workspace=false`):

```sh
scripts/mutants-gate.sh -p taskboard-domain --in-place --test-tool nextest \
  --test-workspace=false --file crates/taskboard-domain/src/merge.rs \
  --re 'fold_time_entries|fold_habit_time_entries|fold_habits|field_stamp_wins|stamp'
scripts/mutants-gate.sh -p taskboard-domain --in-place --test-tool nextest \
  --test-workspace=false --file crates/taskboard-domain/src/appdata.rs \
  --re 'stamp|pause_span|deserialize_verbatim|time_entries_for|habit_time_entries_for|habits_for'
```

Kill targets: the duel tuple direction (strict `>` — a `>=` flip
silently flips ties), the materialization-on-win, the `updated_at`
max law, the orphan-arm leg adoption, the decode demote posture
(present-but-undecodable → `Verbatim`), the skip-on-None
serialization, the encode-always-emits synthesis, the pause-triple
wholesale adoption, the None-arm `*pause_span`. The command.rs
planner shard runs only if both shards finish inside the 30-minute
budget (the assignment writes are low-decision; the fold/codec
surface is the mutation-critical one) — record the decision either
way.

## 3. Test catalogue (TDD, contractual names; parent §4's acceptance list is the floor)

Every commit green (the 2026-12-13 ruling: where a test was written
first and observed red, the command + failing-assertion summary goes
into the green commit's body). No sleeps; typed `matches!`/structural
assertions only; no text assertions; no quality ceilings; clock
discipline — every fixture uses generated constant instants
(`ts(secs)` helpers, the existing fold-test pattern at
`merge.rs:6260-6268`), never the wall clock (`docs/testing_strategy.org`
§6.1–6.2).

Codec (`crates/taskboard-domain/src/appdata.rs` tests):

- c1 `stamped_time_entry_row_round_trips_with_author` — both legs
  set, authors set; exact key set `{task, title, start, end, created,
  clock, kind, start_stamp, end_stamp, by}` asserted structurally.
- c2 `stamped_time_entry_row_round_trips_without_author` — `by` legs
  (row and stamps) omitted on the wire, decode `None`.
- c3 `a_row_with_stamp_keys_still_decodes_entry_not_verbatim` — the
  old-reader structural pin: the new keys present + all required legs
  → `Entry` (cites the named-key decode `appdata.rs:844-900`); the
  demote never fires for unknown keys.
- c4 `absent_stamp_legs_decode_none` — an old-format row decodes with
  both legs `None`.
- c5 `an_undecodable_stamp_leg_demotes_the_row_verbatim_preserving_bytes`
  (a non-rfc3339 `start_stamp.clock`; also the unparseable nested
  `by` via `decode_by`'s Err leg).
- c6 `relaying_a_decoded_old_row_re_serializes_without_stamp_keys` —
  decode → serialize of a leg-less row emits no stamp keys (the
  no-silent-rewrite law).
- c7 `encode_always_emits_both_stamp_legs_synthesized_from_the_row_write`
  — `time_entries_for_lane` over a `None`-stamp row emits both legs
  `(updated_at, by)`; a stamped row emits its stored legs.
- c8 the habit-time twins: `habit_time_stamped_row_round_trips`,
  `habit_time_encode_always_emits_stamp_legs`,
  `an_undecodable_habit_time_stamp_leg_demotes_verbatim`.
- c9 `spanned_habit_row_round_trips` (+ the span-less row stays
  byte-identical to today's form).
- c10 `a_date_only_habit_row_decodes_span_none` — the old-reader
  tolerance twin on `HabitRecord::Live`.
- c11 `an_undecodable_span_demotes_the_row_verbatim`.
- c12 `habits_for_emits_pause_span_beside_the_kept_date` (and omits
  it when `None`).
- c13 `a_spanned_rule_round_trips_through_the_recur_field` +
  `the_rule_json_carries_pause_span_only_when_set` (the old-reader
  precondition: additive key, no `deny_unknown_fields` — `recur.rs:686`
  cited).

Fold (`crates/taskboard-domain/src/merge.rs` tests):

- f1 `fold_adopts_value_and_stamp_together_on_a_won_leg`.
- f2 `fold_a_lost_leg_keeps_the_local_value_and_stamp`.
- f3 `fold_start_adjust_vs_stop_both_mutations_survive` — D13 walk 1,
  new↔new with stored stamps: end → B, start → A.
- f4 `fold_start_adjust_vs_stop_converges_from_both_fold_orders`.
- f5 `fold_reopen_newer_than_stop_leaves_running` /
  `fold_stop_newer_than_reopen_leaves_closed` — D13 walk 2, hand-built
  wire rows (`end: null` + `end_stamp`; no chunk-2 dependency).
- f6 `fold_reopen_duel_converges_from_both_fold_orders`.
- f7 `fold_a_won_leg_from_a_leg_less_record_materializes_the_row_write_rank`.
- f8 `fold_updated_at_is_the_max_of_the_row_clock_and_local_stamps` —
  the legacy-clock law (old readers keep ranking).
- f9 `fold_habit_time_start_adjust_vs_stop_both_mutations_survive` —
  the family twin of f3 (the shared helper's algebra rides p1).
- f10 `fold_habits_pause_triple_adopts_together_or_not_at_all` —
  parent acceptance; a partial pair never lands.
- f11 `fold_habits_span_less_wire_row_keeps_a_date_paused_local_paused`
  — the D-e6.4 agreement law: a span-less row never un-pauses a
  date-paused local; the span adopts `None` only with a won row duel
  and the row's own date rides it.
- f12 `fold_habits_pause_vs_edit_whole_row_law_unchanged` — the
  documented loss pinned as today's deterministic winner.
- f13 `fold_habits_extend_vs_cancel_newer_write_wins_wholesale` (+
  the reverse-clock twin) — the D20 walk, convergent both orders.
- f14 amend `merge.rs:6274` per C3-4 (rename + the graduated law).
- f15 extend `merge.rs:6340` per C3-4 (the wire-leg variants: a lost
  row with `pause_span: Some` also never wipes; a won row adopts the
  triple wholesale).

Proptests (`merge.rs`; generated constants, bounded strategies,
`test_support::proptest_config`):

- p1 `proptest_time_entry_per_field_folds_converge` — two devices,
  random op sequences (mint / adjust-start / adjust-end / stop /
  end-clear), shuffled fold orders, two exchange rounds; invariant:
  equal `(start, start_stamp, end, end_stamp, updated_at, kind, by)`
  on both devices for every entry either knows.
- p2 `proptest_old_format_documents_fold_as_the_whole_row_law` — the
  characterization: stamp-less documents fold with the same winners
  and values as a reference whole-row implementation in the test
  (the `hf1_reference_walk` pattern), and converge across orders.
- p3 `proptest_updated_at_equals_the_max_effective_stamp_clock` —
  after any fold, on every row.
- p4 `proptest_habit_pause_triple_folds_converge` — extend/cancel/
  re-pause sequences, shuffled orders, triple + date + clock equality.
- p5 `proptest_habit_time_per_field_folds_converge` — the family twin
  of p1 (separate fold function, separate property).

Planner (`crates/taskboard-domain/src/command.rs` tests):

- g1 `log_time_mints_both_stamps`.
- g2 `adjust_time_entry_stamps_only_the_moved_leg` (start-only,
  end-only, kind-only arms).
- g3 `start_tracking_mints_both_stamps_and_the_close_all_stamps_ends`
  (the closed rows carry `end_stamp (now, author)`; the habit rows in
  the same close-all too).
- g4 `stop_tracking_stamps_the_closed_rows_ends`.
- g5 `start_habit_tracking_mints_both_stamps_and_the_close_all_stamps_ends`.
- g6 `stop_habit_tracking_stamps_the_end_leg`.
- g7 `done_and_delete_close_paths_stamp_the_ends` (`task_tracking_closes`
  at `:1699`/`:1854`).

Existing tests that legitimately change (cause each):

- Every test construction of `TimeEntryRecord::Entry` /
  `HabitTimeRecord::Entry` / `HabitRecord::Live` gains the new fields
  (`start_stamp: None, end_stamp: None` / `pause_span: None`) —
  mechanical compile carriers: `merge.rs` fold tests (`:6997`,
  `:7672`, `:8435`, `:8484`, the ~15 constructions in the test
  modules), `appdata.rs` codec tests, `snapshots.rs:3091`,
  `board_fold.rs:251`. Semantics green (None legs synthesize to
  today's tuples).
- `crates/taskboard-domain/src/command.rs` tracking-family tests and
  `crates/taskboard-state/tests/suite/tracking.rs` / `suite/undo.rs`:
  expected rows gain `Some(stamp)` where the planner now stamps
  (cause: C3-7's planner law; assertions stay typed/structural).
- f14/f15's amendments (C3-4's recorded reason).
- `taskboard-domain/proptest-regressions/` gains only genuinely
  discovered cases.

## 4. Merge-hold classification: **HELD — wire format**

This chunk adds keys to three wire record shapes and (via serde) one
key inside the recur rule's JSON value — the operator's standing
ruling holds chunk-3 PRs for personal review. The PR body states §1d's
plain-words paragraph (what changed on the wire, what an old build
does with each new key, the one-generation mixed-fleet costs, the
no-server-side-cut-off sentence) verbatim. The dispatcher hands off at
PR-green; the operator merges personally.

## 5. Snapshots (what legitimately moves, with cause)

Exactly two insta snapshots change, one cause:
`s36a_persisted_state.snap` and `s36b_persisted_state.snap` — the only
scenarios dispatching tracking commands (`snapshots.rs:1349-1374`).
Their persisted `tracking.entries` rows gain `start_stamp`/`end_stamp`
blocks (the dump carries rows verbatim, `s36a:129-138`; today the
`skip_serializing_if` None fields are absent). Cause: C3-7's planner
law. No scenario dispatches habit-time tracking or a pause (verified
by grep; chunk 2's survey concurs), and the fold/wire changes never
enter engine state — every other snapshot stays byte-identical. A
third snapshot shifting is a regression to diagnose, never a
re-baseline.

## 6. Accept-list pins that will shift (reported, never edited)

Current TRUE coordinates, read at `2c640f499` (stage 2/3 re-measure on
the final tree and read the source at each reported line):

| Pin (accepted file) | True coordinate today | Chunk-3 effect |
|---|---|---|
| `merge.rs:2267:23` (`apply_remote_soft_delete` `!`) | **`2273:23`** — the accepted entry is ALREADY STALE on main by 6 lines (the C2 ingest-duel commits `f068d305d`/`4693a9513` inserted above it without a carry — a pre-existing main finding for the dispatcher, not this chunk's) | **shifts** by this chunk's net inserted fold-region lines |
| `appdata.rs:2042:37` (`union_habit_events` `>`) | correct | **shifts** by the `TimeEntryRecord`/`HabitRecord` additive legs + codec arms (all above `:2042`; the `HabitTimeRecord` edits at `:2595+` sit below it and do not count) |
| `command.rs:1294:37` ×3, `:2396:17`, `:2410:17` | correct | **shift** by the close-all helper author-threading (`:785-824` sits above them — the parent D16's chunk-3 list missed this; recorded correction) |
| `command.rs:3715:23` | correct | **shifts** by the helper insertions AND the planner stamp writes at `:3036-3324` (two deltas above it) |
| `tracking.rs:538/:547`, `habit.rs:3355:61`, `recur.rs:104/:106/:895`, all `reminders.rs` and `pipeline.rs` pins | correct | **stay** (those files are untouched; `merge.rs:195-197` `max_ts` sits above every edit and stays) |

Chunk 2 (in flight) shifts `command.rs:3715` and the `undo.rs`/`habit.rs`/
`recur.rs:1100`/`reminders.rs:1638` set independently; #1766's chunk 3
shifts `merge.rs:2273` and `appdata.rs:2042` independently — the last
lander re-measures both. No agent edits `scripts/mutation-accepted.txt`;
the stage-3 report lists the shifted survivors for the operator's
editorial re-pin.

## 7. Risks

1. **The materialization decision** (C3-3.2) — leaving `None` on an
   adopted leg would mis-rank the field at the next unrelated
   `updated_at` bump (silent divergence). The f7/p3 pins are the net;
   stage 3 reviews the materialization first.
2. **The `updated_at == max(stamps)` invariant** — a fold arm that
   adopts a stamp newer than the row clock without bumping
   `updated_at` breaks the legacy ranking old readers depend on. p3 is
   the tripwire.
3. **The fallback agreement** (C3-5) — any span-None normalization in
   the fold would un-pause pre-chunk-3 series (silent, data-visible).
   f11 is the tripwire; stage 3 reviews the habit fold second.
4. **Rebase over chunk 2** — both branches edit `command.rs`; the
   rebase-dance law applies (AGENTS §8), `--force-with-lease`
   mandatory after any history rewrite.
5. **Rebase over #1766's chunk 3** — the composition law in C3-9.2;
   their wholesale-arm restructure is the trap (our span line must
   land inside their clone block, before their board restore).

## 8. Operator questions

None block stage 2. One non-blocking FYI with a recommendation:

- **Q-1 (FYI, the mixed-fleet recur-span strip)**: an old build that
  rewrites a task drops the new `pause_span` key inside the rule JSON
  (serde decode ignores unknown fields; its re-emit cannot restore
  them) — a spanned series pause downgrades to the through-date for
  one fold generation if the old build's write wins. This is the
  parent compatibility window's F-4 class stated concretely for the
  rule JSON; the through-date keeps the series fully functional and
  the span returns at the next new-build pause write. **Recommendation:
  accept** (no code can fix it without an old-build release; the PR
  body's hold note already says it in plain words). The alternative —
  pausing the merge until the fleet upgrades — defeats the additive
  window's design.

Two findings are recorded for the dispatcher (no operator action
required by this chunk): the pre-existing stale `merge.rs:2267:23`
accept-list entry (§6 — the Monday sweep's enforcement depends on the
operator's editorial re-pin); and the parent D16 chunk-3 list's missed
`command.rs` shifts (§6).

## 9. Anchor verification record

Every anchor in §0 was read in this worktree at `2c640f499` (branch
`feat/wire-time-stamps-pause-span`, freshly cut from `origin/main`):
the fold trio + duel helpers + the two interim pins (`merge.rs:143`,
`:125`, `:154`, `:1182-1357`, `:1386-1504`, `:6274`, `:6340`); the
codec records, decodes, serializes, union, emitters (`appdata.rs:326`,
`:797-968`, `:983-1227`, `:1965-1981`, `:2042`, `:2530-2792`,
`:2908-2942`, `:383`, `:2221-2227`); the rows (`tracking.rs:24-126`,
`habit_time.rs:40-106`, `habit.rs:437-615`, `recur.rs:670-700`); the
planners (`command.rs:785-843`, `:3001-3348`, `:1699`, `:1854`,
`:3913`, `:4119`); `push.rs:1-57`; `pipeline.rs:1018-1032`,
`:1523-1600`; the snapshot scenario (`snapshots.rs:1349-1374`,
`s36a:129-138`) and the two carrier constructions (`snapshots.rs:3091`,
`board_fold.rs:251`); the accept-list entries
(`scripts/mutation-accepted.txt:108-110`, `:129`, `:133`, `:161-163`,
`:171-175`, `:261`). Chunk 2's stage-1 plan and the #1766 chunk-3 plan
were read from their sibling worktrees (branches unpushed; both
READ-ONLY). The issue rulings (#1521 2026-12-14 design-round facts;
#1524 2026-12-14/15 span mechanics + Q3 + Q5 + the #1948
merge-approval; #1522 2026-12-14 scope rulings) were read via `gh`.

## Stage-2 prompt (implementation — paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for chunk 3 of the time-storage unification dispatch ("wire stamps + pause-span carriage and folds", branch feat/wire-time-stamps-pause-span). MERGE-HOLD CHUNK (wire format).

1. Read AGENTS.md, .artifacts/plans/2026-12-14-time-storage-unification-plan.md (§0 decisions D8's planner-stamp half, D12, D13, D20, D15, D24; §4; the compatibility window), .artifacts/plans/2026-12-14-time-storage-unification-ux-plan.md (§1 invisibility ledger, §8 fold-test row, R-5/R-6), and the stage-1 plan .artifacts/plans/2026-12-14-time-storage-unification-chunk3-wire-plan.md (ALL of it — its C3-1..C3-12 decisions, §1 wire classification, §3 test catalogue, C3-10's non-goals are binding) in the worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-feat-wire-time-stamps-pause-span (branch feat/wire-time-stamps-pause-span). Recreate the worktree on that branch if missing (scripts/worktree-doctor.sh from /home/viktoria/nextcloud/viktoria/programming/taskboard first — nonzero exit: STOP and report; <branch>-v2 if the branch landed — AGENTS §8). The anchor checkout /home/viktoria/src/taskboard is STALE — never use it.
2. Implement exactly per the stage-1 plan, TDD, every commit standalone (rebase-merge hygiene). NO deliberately red commits (2026-12-13 operator ruling): tests and implementation land together in green commits; where a test was written first and observed red, the command + failing-assertion summary goes in the green commit's body. Hard rules: SPDX headers (MIT OR Apache-2.0), #![forbid(unsafe_code)] stays, taskboard-domain stays pure (no network/UI/async — AGENTS §2), no sleeps in tests, no text assertions (typed matches!/structural facts only), no quality ceilings, clock discipline (docs/testing_strategy.org §6.1-6.2) — every fixture uses generated constant instants, never the wall clock; proptest for the fold convergence (AGENTS §5); one behavior, one test, lowest layer.
3. Every cargo invocation routes through scripts/memory-gate.sh <command> — never bare cargo, never --no-verify on a hook. Your gate: the pre-commit hooks (automatic) plus the full suite ONLY as scripts/run-quality-gates.sh cargo nextest run --workspace (long-command discipline: backgrounded with interleaved polls and useful work between polls; commit all landed work BEFORE any wait; if the gate lock is contended and no useful work remains, commit, report "gate deferred: lock held by <holder>", and end the stage — the dispatcher runs the gate). NEVER run the bare quality-gate wrapper and NEVER the coverage trio locally (2026-12-04 operator ruling: CI's Code Coverage job is the oracle).
4. Mutation: run the bounded shards exactly as stage-1 §C3-12 spells them (scripts/mutants-gate.sh, --in-place --test-tool nextest --test-workspace=false, --file always paired with an unanchored --re, no --jobs, ≤30 min total; the two-mode law — a long shard never holds the quality-gate lock). Kill survivors with boundary tests from §3's catalogue; NEVER edit scripts/mutation-accepted.txt — measure and report the shifted pins' new coordinates instead (read the source at the line you report; the merge.rs:2267:23 entry is already stale on main — the true coordinate is 2273:23 — and your report gives the final post-chunk numbers).
5. Chunk boundaries are hard (stage-1 C3-10): do NOT touch the pause command arms (command.rs:3913/:4119 — chunk 2's), reminders.rs, storage, UI, CLI, census, or any ADR. The only sanctioned edits outside taskboard-domain are the two compile-forced TEST constructions (crates/taskboard-state/tests/snapshots.rs:3091, crates/taskboard-sync-files/src/board_fold.rs:251 — mechanical stamp-field additions). If a build failure seems to force anything else, STOP and report instead of crossing the boundary.
6. Expected insta snapshots: exactly s36a_persisted_state.snap and s36b_persisted_state.snap change (stage-1 §5's cause) — any other snapshot shifting is a regression to diagnose, never a re-baseline.
7. No push, no PR — shipping is stage 3's task. Never push to or merge main. Kill every background poller/waiter you started before you finish; commit all landed work before any wait.
8. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization) — "no push" never means "no issues"; list the issue numbers in your report.

Report: per-gate results, the named-test list with red-run evidence where applicable, the mutants shard results, the shifted accept-list pins with their new coordinates, any deviation from the stage-1 plan and why.
```

## Stage-3 prompt (review — paste-ready)

```text
You are the stage-3 REVIEW agent for chunk 3 of the time-storage unification dispatch (branch feat/wire-time-stamps-pause-span). MERGE-HOLD CHUNK: the PR body must state plainly that this PR changes the sync wire format — additive stamp legs ({clock, by}) on TimeEntryRecord::Entry and HabitTimeRecord::Entry rows, an additive pause_span key on HabitRecord::Live rows beside the kept paused_until date, and a pause_span key inside the recur rule's existing JSON field — and is held for operator review before merge; it must also carry the compatibility-window paragraph (stage-1 plan §1d) verbatim: old builds ignore the new keys and never demote a row (the named-key decodes), they see a reopened entry as open and never re-close it, they read a scheduled pause as an active through-date, and the mixed-fleet costs are one fold generation (an old writer's whole-row write can drop a concurrent per-field change; an old build rewriting a task strips the rule's span key until the next new-build pause write).

1. Read AGENTS.md, .artifacts/plans/2026-12-14-time-storage-unification-plan.md (§0, §4), the UX plan (§1, §8, R-5/R-6), and the stage-1 plan .artifacts/plans/2026-12-14-time-storage-unification-chunk3-wire-plan.md; then review the full branch diff (git diff origin/main...HEAD) in /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-feat-wire-time-stamps-pause-span. Begin by rebasing onto origin/main (git fetch origin --prune; rebase onto origin/main dropping already-merged duplicates; push --force-with-lease only if history rewrote). If chunk 2 (feat/engine-reopen-reflection-pause) or the #1766 chunk (feat/sync-habit-move-wire) landed first, rebase over them per stage-1 §C3-8/C3-9's composition laws.
2. Functional focus (the invariants that could silently break): (a) the per-field duel duels EFFECTIVE stamps (None synthesizes from updated_at/by — never an epoch), adopts value AND stamp together, and MATERIALIZES the synthesized rank on a win (a None left behind would mis-rank at the next updated_at bump); (b) a leg the remote loses keeps the local value and stamp (the graduated C3-4 law — the amended merge.rs:6274 test must not have been weakened into a tautology); (c) an old-format document folds with the same winners and values as the whole-row law (the characterization proptest p2 is the pin); (d) updated_at lands at max(row clock, local stamps) after any fold — the legacy clock old readers rank by (p3); (e) the close-all helpers thread the author and every planner stamps exactly the legs it touched (LogTime both; adjust the moved leg; start both; the closes the end) — the pause arms at command.rs:3913/:4119 and the reopen verbs are chunk 2's and untouched; (f) the pause triple adopts wholesale all-or-none under the ONE clocks.paused_until leg, the None arm no longer hardcodes None, and a span-less wire row never un-pauses a date-paused local (f10/f11); extend-vs-cancel resolves deterministically by clock order both ways (f13); (g) the decode demotes a row on a present-but-undecodable new key (bytes preserved, never a silent rewrite) but NEVER on a mere unknown key; relaying a decoded old row re-serializes without the new keys; the encode always emits stamps (synthesized) and pause_span only when set; (h) the recur rule needs no wire-code change (the span rides the rule serde; the round-trip tests exist); (i) push.rs and pipeline.rs are untouched; the only out-of-domain edits are the two compile-forced test constructions; (j) exactly s36a/s36b snapshots changed, with stage-1 §5's cause; (k) no test asserts text, sleeps, or pins wall-clock output; (l) scripts/mutation-accepted.txt is untouched by the branch.
3. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — taskboard-domain stays pure, the wire vocabulary stays wire-local; a boundary violation is an SRP violation; (c) a single level of abstraction per function body: a function either orchestrates named operations or works in primitive data, never mixes; (d) duplication: the duel helper, the StampRecord conversion, and the stamp decode exist ONCE each (stage-1 C3-11) — a second copy is a finding; new-code duplication ≤ 3%.
4. Re-run the gate yourself: the pre-commit hooks plus the full suite ONLY as scripts/run-quality-gates.sh cargo nextest run --workspace (long-command discipline: backgrounded with interleaved polls, commit all landed work before any wait, defer on a contended lock reporting the holder). NEVER the bare wrapper; the coverage trio never runs locally (CI's Code Coverage job is the oracle). Every other cargo invocation routes through scripts/memory-gate.sh <command>; never bare cargo; never --no-verify. Any failure is a finding.
5. Fix every issue directly on the branch (amend/reword — no duplicate-subject fixups). Green commits only; red-run evidence in bodies where a test was observed red first.
6. Ship: push the branch, open the PR to main with gh — the body carries the MERGE HOLD (wire format) wording AND the compatibility-window paragraph from the header of this prompt — report the URL. Do NOT watch CI — the dispatcher owns gh pr checks. Your scope ENDS at PR-open. main is protected: never merge.
7. Kill every background poller/waiter you started before you finish; commit all landed work before any wait. Do NOT remove the worktree (the dispatcher owns teardown — AGENTS §7 dispatch discipline).
8. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding; list the issue numbers in your report. Report the shifted mutation-accepted pins (stage-1 §6's table, re-measured on the final tree — read the source at each line you report) for the operator's editorial re-pin — never edit the file yourself.

Report: verdict, findings (functional + mandate), what you fixed, the shifted-pins list with final coordinates, PR URL (merge-hold wording confirmed). Never merge; never touch main; never watch CI.
```
