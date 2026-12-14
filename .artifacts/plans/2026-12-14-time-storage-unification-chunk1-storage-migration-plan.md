# [Plan] Time-storage unification — chunk 1: storage + row shapes (migration B) — Stage-1 Plan

- **Date**: 2026-12-14
- **Kind**: stage-1 chunk plan (three-stage dispatch, chunk 1) — the
  storage-side migration of the accepted time-storage unification
  round. No code in this commit.
- **Origin**: `.artifacts/plans/2026-12-14-time-storage-unification-plan.md`
  §0 decisions **D1–D3, D6, D7's storage half, D8's struct half, D14–D17,
  D24** and §2 (chunk 1's covers; normative and RULED — nothing here
  re-opens them); the UX journey plan §1 invisibility ledger (chunk 1
  is exempt from the UX framework); the field inventory
  `.artifacts/reports/2026-12-14-persisted-time-field-inventory-report.md`;
  ADR 0005 (migrations immutable; every change a new file); the
  post-plan operator ruling recorded on issue #1524 (2026-12-14): the
  pause picker's start control is **Option A** (an always-visible
  "Starts" date field beside "Through"; the collapsed schedule-toggle
  B is rejected).
- **Status**: READY — every open question resolved below with a
  recorded decision (§D1–D19). **No operator questions remain** (§8):
  the ruled Q5 layout lands in chunk 4 and constrains this chunk only
  through §7's neutrality note.

## 0. Verified anchors (all read in this worktree at `4c14a241d`)

Every claim below carries a `file:line` read at this branch's base.
The parent plan's anchor record (its §8) was taken at `6def4d20c`;
the delta to `4c14a241d` is docs-only (the ruling-record commit) —
none of the anchors below moved.

| Fact | Anchor |
|---|---|
| Highest shipped migration on this branch | `crates/taskboard-storage-sqlite/migrations/0032_habit_events.sql` (0033 absent — migration A/#1766 has **not** landed) |
| Applied-migration count literal | `crates/taskboard-storage-sqlite/src/connect.rs:211` — `assert_eq!(applied, 32, ...)`; comment names 0032 |
| Upgrade-test shape | `connect.rs:266-300` (`migration_0022_upgrades_a_pre_reflection_database`; `rewind_to(&raw, 21, &[])`), `src/rewind.rs:197` (`rewind_to`) |
| Rewind grammar + canary law | `src/rewind.rs:13-27` (derived strips; *a new migration must keep schema-touching statements in the recognized shapes or teach the grammar in the same commit*), `parse_statement` `:122-159`, canary `rewind_table_covers_the_ledger` `:314-360` (pins the exact unstrippable-carrier list) |
| No `DROP COLUMN` in any shipped migration | grep over `migrations/*.sql` — empty; 0033 is the first carrier |
| `time_entries` DDL (no stamp columns; `au_by` from 0026) | `migrations/0015_time_tracking.sql`, `migrations/0026_sidecar_author_columns.sql:17` |
| `habit_time_entries` DDL | `migrations/0031_habit_time_entries.sql` |
| `habits.paused_until` / `ck_paused_until` columns | `migrations/0028_habit_skip_pause.sql:7-8` |
| `reflection_entries` DDL (`day`/`window_start`/`window_end` NOT NULL, no indexes) | `migrations/0022_reflection_entries.sql` |
| `reminder_rules.at_epoch_seconds` | `migrations/0020_reminder_rule_kind.sql:15`; `kind` `:14`; no index on the column |
| Storage row structs | `src/repo.rs:260-270` (`TimeEntryRow`), `:294-308` (`ReflectionEntryRow`), `:830-857` (`HabitRow`), reminder row at `:223-229` |
| Reminder decode (kind/arm integrity law) | `src/repo.rs:763-823` (`decode_reminder_rule`); wire twin `appdata.rs:645-660` |
| Habit decode (paused_until, clocks) | `src/repo.rs:884-984` (`decode_habit`); SELECT with COALESCE `:1676-1695` |
| Load SELECTs | `src/repo.rs:1661-1757` (time entries `:1661`, habits `:1676`, habit-time `:1729`, reflection `:1748`) |
| Upserts | time entry `:2913-2936`, habit `:2992-3044`, reflection `:3066-3090`, reminder rule `:3285-3310` |
| Nanos precision writes | `src/repo.rs:1134`, `:1139` (habit_event `at`/`deleted_at` columns — the only production stamp writes with explicit opts) |
| 0032 load-then-remap precedent | `src/repo.rs:1192-1289` (`remap_habit_events_if_needed`; marker table `habit_event_migration`, `migrations/0032_habit_events.sql:35-37`) |
| Domain rows | `tracking.rs:38-64` (`TimeEntry`), `habit_time.rs:40-70` (`HabitTimeEntry`), `reflection.rs:291-323` (`ReflectionEntry`; stored-window contract `:291-293`), `habit.rs:512+` (`Habit`; `paused_until` field + leniency doc `:551-562`), `recur.rs:652-690` (`RecurRule`; `paused_until` `:679`), `HabitClocks` `habit.rs:437-479` |
| `review_window` flooring | `reflection.rs:632-657`; `days.rs:19` (`window_start(date, day_start_time, offset)`), `DayCalendar` `days.rs:212-218`, `calendar_date` `days.rs:232` |
| Reflection stats membership/buckets | `reflection_stats.rs:97-119` (`window_ratings`, keyed on stored `window_start`), `:122-155` (`daily_rating_series`) |
| Reflection mint (interim patch site) | `command.rs:3891-3946` (`RecordReflection` arm; `ReviewWindow::try_new` → `CommandError::InvalidReviewWindow`; clocks `created_at/updated_at = now` at `:3943-3945`); payload `messages.rs:701+` |
| Build-breaking consumers of the removed reflection fields | `reflection_stats.rs:109, 171-172, 431`; `reflection.rs:748` (the review-walk dedupe gate); `command.rs:13922-13924` (test); **CLI**: `crates/taskboard-app/src/commands/track.rs:735-738, 1202-1203, 1242-1243`, `commands/reflection.rs:370-371, 421-430, 606-607`. No UI consumer (grep over `taskboard-ui-slint/src`: empty) |
| `AtInstant` (whole-second mint) | `reminders.rs:187-210` (`AtInstant::whole_second`, `:197`) |
| Test seams | `tests/suite/schema.rs` (tasks pin; PRAGMA-based), `tests/roundtrip.rs` (3451 lines; proptest strategies + `rewind_to` import), `tests/suite/{reflection_storage,journal_storage,contract,corrupt_row_matrix}.rs` |
| sqlx offline workflow | `scripts/sqlx-prepare.sh` (exists); `.sqlx/` regen required — the habits SELECT, reflection SELECT/INSERT, reminder SELECT/INSERT and time-entry SELECT/INSERT all change |
| Bundled SQLite | `libsqlite3-sys 0.37.0` (Cargo.lock:3818) — far newer than 3.35; `DROP COLUMN` available |
| serde posture | no `deny_unknown_fields` on any of the five row types (grep); new optional fields ride `#[serde(default, skip_serializing_if = "Option::is_none")]` (the `TimeEntry.by` shape, `tracking.rs:60-64`) |
| Mutation pins at risk (D16, chunk-1 list) | `tracking.rs:445, 454`; `habit.rs:3269`; `recur.rs:874, 1079` — stage 3 reports shifts; nobody edits `scripts/mutation-accepted.txt` |

## 1. Decisions register

Numbered, each with its reason. The parent plan's D1–D3/D6/D7/D8/D24
are restated here only where this plan adds mechanics.

### D-c1. Migration number: **0033**, literal 33 (verified, not assumed)

`migrations/` on this branch ends at `0032_habit_events.sql`; the
held migration A (#1766, `ck_board` + the #140 table/type renames)
has not started anywhere on `origin/main`. This chunk lands
`migrations/0033_time_storage_unification.sql` and bumps
`connect.rs:211` to `assert_eq!(applied, 33, ...)` with the comment
naming the new highest file.

**If migration A lands on `origin/main` as `0033` before stage 2
starts** (the renumber step, parent D1): rename this chunk's file to
`0034_time_storage_unification.sql` (content byte-identical) and
change, in the same commit: the `connect.rs` literal to 34 + its
comment; the upgrade test's name to
`migration_0034_upgrades_a_pre_time_storage_database` and its rewind
target to 33; the rewind canary's pinned unstrippable list entry
`(33, 4)` → `(34, 4)`; the schema-pin test's comments. Legal because
ADR 0005 immutability binds *shipped* migrations (released
checksums); nothing here has shipped. Stage 2 verifies which world
it is in as its first step (`ls migrations/ | tail`) and records the
resolution in its report.

### D-c2. The exact migration DDL (parent D2 verbatim; statement order fixed)

```sql
-- 0033_time_storage_unification: migration B of the time-storage
-- unification round (#1521/#1522/#1524; plan §0 D2/D3/D6/D24).
-- Additive columns + the ruled forced drops (ADR 0005 — new file).
-- Stamps: per-field (clock, by) pairs alongside the kept whole-row
-- `updated_at`/`au_by`; backfill ranks both fields at the row's true
-- last write (lossless for surviving values). Habits: the pause span
-- instants; the legacy `paused_until` DATE column stays live — the
-- instant legs are filled by the load-time Rust remap (D6), not by
-- SQL (the migrating device's calendar is not available to SQL).
ALTER TABLE time_entries        ADD COLUMN ck_start TEXT;
ALTER TABLE time_entries        ADD COLUMN start_by TEXT;
ALTER TABLE time_entries        ADD COLUMN ck_end   TEXT;
ALTER TABLE time_entries        ADD COLUMN end_by   TEXT;
UPDATE time_entries SET ck_start = updated_at, ck_end = updated_at,
                         start_by = au_by,     end_by = au_by;

ALTER TABLE habit_time_entries  ADD COLUMN ck_start TEXT;
ALTER TABLE habit_time_entries  ADD COLUMN start_by TEXT;
ALTER TABLE habit_time_entries  ADD COLUMN ck_end   TEXT;
ALTER TABLE habit_time_entries  ADD COLUMN end_by   TEXT;
UPDATE habit_time_entries SET ck_start = updated_at, ck_end = updated_at,
                               start_by = au_by,     end_by = au_by;

ALTER TABLE habits              ADD COLUMN pause_from TEXT;
ALTER TABLE habits              ADD COLUMN pause_until TEXT;
-- pause_from/pause_until are written by remap_habit_pause_spans
-- (repo.rs, load-time, D6) — no SQL backfill is possible.

ALTER TABLE reflection_entries  ADD COLUMN at TEXT;
UPDATE reflection_entries SET at = created_at;   -- exact (parent D7)
ALTER TABLE reflection_entries  DROP COLUMN day;
ALTER TABLE reflection_entries  DROP COLUMN window_start;
ALTER TABLE reflection_entries  DROP COLUMN window_end;

ALTER TABLE reminder_rules      ADD COLUMN at_rfc3339 TEXT;
UPDATE reminder_rules
       SET at_rfc3339 = strftime('%Y-%m-%dT%H:%M:%SZ', at_epoch_seconds, 'unixepoch')
       WHERE at_epoch_seconds IS NOT NULL;       -- lossless (whole-second domain)
ALTER TABLE reminder_rules      DROP COLUMN at_epoch_seconds;
```

Notes:
- Column names are the ruled D2 set verbatim (`ck_start`/`start_by`/
  `ck_end`/`end_by` — the *values* follow the 0026 author convention;
  the names are as ruled). The `habits` near-name collision
  (`paused_until` legacy date vs the new `pause_until` instant) is
  deliberate and ruled — stage 2 must not "fix" either name.
- All adds are nullable `TEXT`, decode treats NULL as absent, no data
  rewrite in DDL — the 0023/0026/0028 columnar precedents.
- `reflection_entries.at` is nullable in DDL but never NULL after the
  backfill (`created_at` is NOT NULL, `0022`); decode maps NULL →
  `Corrupted` (strict, parent D3.4).
- No index on any dropped column (verified: `0022` carries only the
  PK; `0004`/`0020` create no reminder indexes) — `DROP COLUMN` is
  mechanical. `libsqlite3-sys 0.37.0` bundles SQLite ≫ 3.35.
- **D24 confirmed**: the amendment (scheduled pause, Q5-Option-A)
  changes none of this — `pause_from` is a real stored instant
  written from whatever the adapter resolves; nothing in the storage
  shape assumes a start of "now".

### D-c3. The rewind grammar must be taught in the same commit (new finding)

`rewind.rs`'s corollary law (`rewind.rs:23-27`) requires every
migration statement to classify: `CREATE TABLE`/`ADD COLUMN` invert
into derived strips; recognized-but-unstrippable shapes (UPDATE,
INSERT, DELETE, CREATE INDEX, DROP, RENAME) are skipped with an
`ExtraStrip` named by the rewinding fixture. `ALTER TABLE … DROP
COLUMN` **classifies `None` today** — the canary
`rewind_table_covers_the_ledger` (`rewind.rs:314-360`) fails loudly
at migration 33. No shipped migration has ever carried a DROP COLUMN
(grep empty) — 0033 is the first.

Decision:
1. Extend `parse_statement` (`rewind.rs:122-159`) with the
   `ALTER TABLE <t> DROP [COLUMN] <c>` shape → `Parsed::Unstrippable`
   (recognized, non-invertible — the dropped column's data cannot be
   restored by a strip).
2. Update the canary's pinned `unstrippable` vector with the new
   carrier entry `(33, 4)` (four DROP COLUMN statements).
3. The 0033 upgrade fixture supplies `ExtraStrip`s restoring the four
   dropped columns *schema-only* (`ALTER TABLE reflection_entries ADD
   COLUMN day TEXT; … window_start TEXT; … window_end TEXT; ALTER
   TABLE reminder_rules ADD COLUMN at_epoch_seconds INTEGER`) so the
   replayed 0033 finds the columns its backfills read. The fixture
   inserts its pre-B rows *after* the rewind, so the strip-time value
   loss is invisible (D-c18).

### D-c4. The habits pause remap: load-time Rust, **no marker table** (recorded per parent D2)

0032's remap needed the `habit_event_migration` marker because its
output is a *synthesis* from legacy rows that are never cleaned
(`repo.rs:1160-1179`: "the legacy rows themselves are never mutated
or deleted") — without the marker every load would re-synthesize.
The 0033 remap's output lives **on the same row it reads** (an UPDATE
of `habits`), so "already stamped" is expressible in the data itself:

- Guard: the pass selects rows `WHERE pause_from IS NULL AND
  paused_until IS NOT NULL`, computes both instants, and writes both
  legs in one UPDATE per row. After the first run the guard selects
  nothing; a post-upgrade pause write populates `pause_from`, so the
  pass never overwrites it. Re-running over the same database is a
  byte-identical no-op — idempotent by construction, **no marker
  table**, the parent D2 "default expectation is no marker" upheld.
- Call site: the load transaction, mirroring
  `remap_habit_events_if_needed`'s shape (`repo.rs:1192`): the raw
  habit rows are read first, the remap computes and UPDATEs, and its
  return value (a `habit_id → (from, until)` map, `None`-free — an
  empty map means "nothing to do") feeds `decode_habit` so no
  re-SELECT is needed.
- Fallback leniency: a row with `paused_until` set but raw
  `ck_paused_until` NULL (no house writer can produce it — the upsert
  binds the clock unconditionally, `repo.rs:3044` — but a foreign
  writer could) mints `pause_from` from the row's `updated_at`, never
  from the epoch (the COALESCE at `repo.rs:1685` would mint 1970 —
  D8's reasoned epoch-deviation applied to the remap). Documented at
  the remap site.
- Calendar rule (parent D6 verbatim): `pause_until` =
  `days::window_start(paused_until + 1 day, 00:00:00, offset)` —
  midnight day-start assumed, `offset` = the migrating device's
  current `chrono::Local` offset resolved once inside the pass.
  This is the ruled D6 migration-time resolution: the site carries an
  explicit comment naming the clock-discipline exception
  (coding_guidelines §2.2's "one sanctioned wall read" law does not
  cover a timezone-offset *resolution* for a one-time, guarded
  backfill — the operator ruled this approximation, lossy accepted).
  `pause_from` = the raw `ck_paused_until` text (exact, parent D6).
- The computed spans are exact for single-set pauses and approximate
  for re-pauses/DST drift/foreign-device pauses — parent D6's worst
  cases, accepted by ruling 3; coverage never changes (parent D5/D18).

### D-c5. Domain row shapes (parent D4/D8 struct halves)

- **`FieldStamp`** — defined once in `tracking.rs` (parent D15's
  single-source law), plain struct, `pub clock: DateTime<Utc>`,
  `pub by: Option<AuthorId>`. Not a newtype: it is a data pair, not an
  invariant (the A1 ladder's "enums-with-data + typed collections
  suffice" posture; the invariant — a real instant — lives in the
  `DateTime` itself).
- **`TimeEntry`** (`tracking.rs:38`) gains
  `#[serde(default, skip_serializing_if = "Option::is_none")] pub
  start_stamp: Option<FieldStamp>` / `pub end_stamp: Option<FieldStamp>`
  after `by`. **`HabitTimeEntry`** (`habit_time.rs:40`) gains the same
  two, importing `FieldStamp` from `tracking`.
- **Synthesis helpers** (parent D8): `effective_start_stamp()` /
  `effective_end_stamp()` on both rows — `Some` stamps pass through;
  `None` synthesizes `(row.updated_at, row.by)`. One exported helper
  per family; the storage decode, the round-trip tests, and (later
  chunks) the fold/planner/wire all consume these — no per-site
  re-derivation.
- **`PauseSpan`** — plain struct `pub from: DateTime<Utc>` /
  `pub until: DateTime<Utc>` (parent D4 verbatim), defined in
  `habit.rs` next to the pause posture, imported by `recur.rs`.
  **`Habit`** gains `#[serde(default, skip_serializing_if =
  "Option::is_none")] pub pause_span: Option<PauseSpan>` after
  `paused_until` (`habit.rs:563`); **`RecurRule`** gains the same
  after `paused_until` (`recur.rs:679`). `RecurRule`'s span needs no
  storage work — it rides the `tasks.recur` JSON column through
  serde default (unknown-key tolerant on old builds; D6's no-JSON-
  rewrite law).
- Both new fields are **inert in chunk 1**: no planner writes them,
  no consumer reads them (the struct halves only). Chunk 2 owns the
  planner writes; chunk 3 the wire/fold.

### D-c6. `ReflectionEntry` reshape (parent D7 storage half)

- The struct (`reflection.rs:291`) loses `day`, `window_start`,
  `window_end` and gains `pub at: DateTime<Utc>` (the journaling
  instant). The `:291-293` "stored, never derived at read" contract
  doc is replaced by the supersession note (operator ruling 8 via the
  parent plan): the window derives at read from `at` on the reading
  device's calendar.
- **`entry_window(&ReflectionEntry, DayCalendar) -> ReviewWindow`** —
  pure helper in `reflection.rs`, composing `review_window(e.cadence,
  calendar.calendar_date(e.at), calendar)` (`reflection.rs:632`,
  `days.rs:232`). The ONE derivation; stats and callers consume it,
  never re-floor.

### D-c7. Interim mint patch (parent §2's "interim reflection mint")

`command.rs:3891-3946` — the `RecordReflection` arm keeps the payload
legs (`day`, `window`) until chunk 2 removes them, and keeps the
`ReviewWindow::try_new` validation (the typed
`InvalidReviewWindow` rejection stays live one more chunk — chunk 2
removes legs + variant together). The minted entry drops the
day/window field construction (the fields no longer exist) and stamps
`at = now` (the planner's `now`, which is also `created_at`/`updated_at`
— `command.rs:3943-3945` unchanged). `UpdateReflection` is untouched
(bumps `updated_at` only; `at` never moves — parent D7).

### D-c8. Storage codecs (parent D3 mechanics, per family)

- **Time-entry stamps**: `TimeEntryRow` (`repo.rs:260`) gains
  `ck_start: Option<String>, start_by: Option<String>, ck_end:
  Option<String>, end_by: Option<String>`; the SELECT (`:1661-1670`)
  and the upsert (`:2913-2936`) carry the four columns. Decode: NULL
  clock leg → `None` field; present clock → strict `decode::clock`,
  `by` via `decode::author` (NULL = author unknown, the 0026 law —
  the legs are independent; no pair-integrity rule applies to stamps).
  Encode: bind the domain fields verbatim, `None` → NULL — **no
  synthesis on write** (honest storage; synthesis is the read law,
  parent D3.2's "NULL ↔ absent" belt). The habit-time twin
  (`:3130-3160`, tuple row `:1719-1735`) mirrors both.
- **Habit pause span**: `HabitRow` gains `pause_from: Option<String>,
  pause_until: Option<String>`; SELECT (`:1676-1695`) and upsert
  (`:2992-3044`) updated, **no COALESCE** (NULL = unset, not epoch).
  Decode (decision): both NULL → `None`; both present →
  `Some(PauseSpan)` with strict clock decodes; **exactly one present →
  `Corrupted(ConstraintViolation)`** — the reminder kind/arm integrity
  law (`repo.rs:766-781`) applied to an intra-row pair with no
  legitimate single-leg writer. This is *not* in tension with parent
  D4's documented leniency, which governs span-vs-through-date
  (different columns: `pause_from`/`pause_until` vs the kept legacy
  `paused_until`); that cross-field leniency decodes as-is on both
  sides.
- **Reflection**: `ReflectionEntryRow` (`repo.rs:294-308`) loses the
  three fields, gains `at: Option<String>`; SELECT (`:1748-1757`) and
  upsert (`:3066-3090`) updated; decode maps NULL → `Corrupted`
  (strict; parent D3.4) and the text through `decode::clock` — no
  synthesis (none is defined for reflections; parent D3.2 names only
  the stamp columns).
- **Reminder rules**: the row struct's `at_epoch_seconds: Option<i64>`
  becomes `at_rfc3339: Option<String>`; the SELECT (`repo.rs:1556`),
  decode (`:763-823`) and upsert (`:3285-3310`) change:
  - decode arm `At`: the text is required (`NULL` when `kind='at'` →
    `MissingColumn`), parsed as RFC 3339 (`MalformedClock` on garbage)
    and minted through `AtInstant::whole_second` exactly as the wire
    path does (`appdata.rs:650-660`) — a sub-second text is
    `OutOfRange` corruption (whole-second can always round-trip, so a
    bad cell is real corruption; parent D3.3);
  - decode arm `DueOffset`: a stray non-NULL `at_rfc3339` is
    `ConstraintViolation` (the current epoch stray check mirrored);
  - encode: `At` writes `at.as_datetime().to_rfc3339()` + NULL
    epoch-column-slot (the column is gone; the `offset_seconds`
    placeholder law unchanged); `DueOffset` writes NULL text.
- **Precision unification (parent D3.1)**: `repo.rs:1134` and `:1139`
  drop `to_rfc3339_opts(SecondsFormat::Nanos, true)` → plain
  `to_rfc3339()` (chrono default `AutoSi`). Classification of the
  other two Nanos sites (verified, so nobody "fixes" them):
  `habit_event.rs:140` is the **legacy-id v5 hash input** (a
  determinism contract — changing it mints different event ids; not a
  stamp write, never changes); `appdata.rs:7227` is a **test-helper
  string formatter** inside `mod habit_events_codec_tests`
  (`appdata.rs:7187`, `#[cfg(test)]`). The grep-clean acceptance is
  scoped to production stamp writes: after this chunk, grep
  `SecondsFormat::Nanos` finds only those two classified sites.
- **`.sqlx/` regen**: `scripts/sqlx-prepare.sh` after the query
  changes, committed with them (ADR 0005's offline workflow) — five
  compile-checked sites move.

### D-c9. Consumer patches (the verified build-breaking set — recorded scope deviation)

Removing `ReflectionEntry`'s three fields breaks more than the parent
§2 covers-line names ("reflection stats/derivation + the interim
reflection mint"): the **CLI** consumes the fields directly. Verified
consumers, all patched mechanically in chunk 1 (derive at read; no
behaviour change beyond D7's re-keyed membership law):

- `reflection_stats.rs` — `window_ratings`' filter keys on
  `entry.at` inside the queried window (`:109`); `daily_rating_series`
  buckets by `at` (`:136-154` via the helper); `:171-172`'s
  sort key and `:431`'s test filter follow.
- `reflection.rs:748` — the review-walk dedupe gate
  (`entry.day == window.day()`) becomes
  `calendar.calendar_date(entry.at) == window.day()`.
- `command.rs:13922-13924` (domain test) — asserts the reshaped mint.
- CLI `track.rs:735-738, 1202-1203, 1242-1243` and
  `commands/reflection.rs:370-371, 421-430, 606-607` — the listing
  filters/rows/sorts and receipt columns derive the window via
  `entry_window(e, calendar)` (the handler's already-resolved
  calendar; clock discipline holds — no new clock reads). The receipt
  structs are device-local shapes (the D23 posture) and may change
  freely.
- **Reason recorded**: these are the "minimal consumer patches that
  keep the workspace building" the parent §2 mandates — the parent's
  parenthetical simply did not enumerate the CLI sites (verified
  build-breaking; the alternative — keeping dead fields one more
  chunk — contradicts D7's field removal and the no-dead-code rule).
  No CLI *verb* changes; the chunk's "no CLI" non-goal means no new
  CLI surface, and this patch adds none.

### D-c10. Serde compatibility (parent D7/D11 posture)

New optional fields ride `#[serde(default, skip_serializing_if =
"Option::is_none")]` — old payloads (journal pre-images, receipt JSON,
wire records that embed the rows) decode with the fields `None`. Old
*reflection* payloads carrying `day`/`window_start`/`window_end` keys
decode on new builds (serde ignores unknown keys — no
`deny_unknown_fields` on the type, verified). New payloads on old
builds do not decode (the standing no-downgrade posture). No journal
remap.

### D-c11. Q5-Option-A neutrality (the post-plan ruling, recorded on #1524)

The picker layout ruling lands in chunk 4. Its only storage-side
consequence is a negative one, already true of the ruled shapes:
**nothing in chunk 1 may assume a pause starts at "now"** —
`pause_from` is a first-class stored instant (D-c2/D-c4), the
backfilled spans read as *active* pauses whose pre-start windows are
live (parent D24's one behaviour delta, accepted with ruling 3), and
a future-dated `pause_from` decodes, round-trips and stores without
any special case. No chunk-1 test may assert `from == now`-shaped
values except where the fixture itself mints it that way.

### D-c12. Goldens (parent D14): zero, with cause

No committed golden changes: chunk 1 touches no UI file, no render
path, and no fixture under `crates/taskboard-ui-slint/tests/goldens/`.
The chunk-3 PR diff must contain zero `goldens/` paths; there is
nothing to re-baseline and no zero-cause note to write beyond this
paragraph (chunk 4 owns the golden-cell verification).

## 2. Test catalogue (TDD; the parent §2 acceptance list is the floor)

Named tests; every commit green (the 2026-12-13 ruling: no
deliberately red commits — where a test is written first and observed
red, the command + failing-assertion summary goes into the green
commit's body). No sleeps; typed `matches!`/structural assertions
only; clock discipline — every fixture uses anchored instants
(`Utc.timestamp_opt`), never the wall clock; the remap test's
calendar inputs are constructed offsets, not `Local` readings.

Storage (`crates/taskboard-storage-sqlite`):

1. `rewind.rs` — extend `parses_the_invertible_shapes` with the DROP
   COLUMN classification; update `rewind_table_covers_the_ledger`'s
   pinned carrier list with `(33, 4)`.
2. `connect.rs` — bump `reopening_applies_no_new_migrations`' literal
   to 33 + comment; new
   `migration_0033_upgrades_a_pre_time_storage_database`:
   full-migrate → `rewind_to(32, &EXTRA_STRIPS)` (D-c3) → raw-INSERT
   pre-B rows (a task + time entry; a habit with `paused_until`,
   `ck_paused_until`, `au_by`, `updated_at`; a habit-time entry; a
   reflection row with `day`/`window_start`/`window_end`/`created_at`;
   a `kind='at'` reminder rule with epoch seconds and a `due_offset`
   one) → reopen (0033 applies; the remap runs) → assert **typed
   values**: the stamps equal `(updated_at, au_by)` as
   `DateTime`/`AuthorId` (via the effective helpers, never text
   compare); the pause span equals `(ck_paused_until, window_start of
   day+1 at the constructed offset)`; the reflection entry carries
   `at == created_at` and the derived window equals the fixture's
   constructed window (zero-drift, D-c13); the reminder decodes to
   `ReminderKind::At(AtInstant)` / `DueOffset`; `PRAGMA table_info`
   shows the dropped columns absent and `SELECT COUNT(*) FROM
   _sqlx_migrations` records 33; a second reopen records no new row
   (the idempotence substance) and the remap re-runs as a no-op
   (`pause_from` unchanged after a second load with a mutated
   `paused_until` — proving the guard, not the marker).
3. `tests/suite/schema.rs` — `migration_0033_column_sets_are_pinned`:
   PRAGMA column sets for `time_entries`, `habit_time_entries`,
   `habits`, `reflection_entries`, `reminder_rules` equal exactly the
   D-c2 sets (no extras, no leftovers).
4. `tests/roundtrip.rs` — grow the row strategies with the new fields
   (stamps `Some`/`None`, spans, reflection `at`):
   `time_entry_stamps_round_trip_byte_faithfully`;
   `time_entry_without_stamps_decodes_synthesized_and_redecodes_stable`
   (decode → None, effective == `(updated_at, by)`, re-encode keeps
   NULLs, second decode identical);
   `habit_time_entry_stamps_round_trip` (twin);
   `habit_pause_span_round_trips`;
   `reminder_at_instant_round_trips_through_the_text_column`;
   `habit_event_precision_round_trips_existing_nanos_values` (a
   stored-style nanos text decodes to the same instants after the
   opts drop);
   the reflection round-trip asserts `at` + derived window.
5. `tests/suite/corrupt_row_matrix.rs` — join the new columns:
   malformed `ck_start` clock → `Corrupted` with typed
   `CorruptionDetail`; malformed `at_rfc3339` → `Corrupted`;
   `kind='at'` with NULL `at_rfc3339` → `Corrupted`; `kind='due_offset'`
   with non-NULL `at_rfc3339` → `Corrupted`; NULL reflection `at` →
   `Corrupted`; half-populated pause pair → `Corrupted`.
6. `tests/suite/{reflection_storage,journal_storage,contract}.rs` —
   mechanical fixture updates for the reshaped row (the suite builds
   `ReflectionEntry` literals).
7. Remap unit coverage lives in the `repo.rs` test module beside the
   0032 remap tests (`:3880+` shape): the NULL-`ck_paused_until`
   fallback, the no-marker idempotence guard, the midnight rule at a
   non-UTC offset (a constructed `FixedOffset`), and a span whose
   through-date crosses a constructed DST gap via
   `days::window_start`'s transition-aware arithmetic.

Domain (`crates/taskboard-domain`):

8. `entry_window` unit tests + proptest: for any cadence/date/
   calendar, `entry_window(e, cal)` equals `review_window(cadence,
   calendar_date(at), cal)`.
9. **The zero-drift characterization pin**
   (`derived_window_reproduces_the_old_mint_arithmetic`): entries
   built with the *old* mint arithmetic (day = calendar-date of the
   recording instant, window = `review_window` of that day — the
   `command.rs:3918-3925` shape) have `entry_window(e, cal)` equal to
   the constructed window, proptest-wide. Honest scope note (recorded
   for the reviewer): the identity holds for rows whose recording
   happened inside the recorded window — the walk's only posture; a
   hypothetical foreign row recorded outside its window re-derives by
   the D7 law, which is the ruled semantics, not drift.
10. `effective_start_stamp`/`effective_end_stamp` synthesis tests
    (Some passthrough; None → `(updated_at, by)`; the habit twin).
11. `record_reflection_mints_at_and_not_the_window_legs`: the interim
    mint plans exactly one upsert with `at == now`; the payload legs
    still decode (serde-compat pin: an old-shaped payload with
    `day`/`window` keys decodes).
12. Row serde pins: old JSON without the new keys decodes; new keys
    are skipped by `skip_serializing_if` when `None` (byte-shape
    stability of unpause/unstamped rows).

## 3. Non-goals (hard boundaries; STOP and report if a build seems to force one)

No new `StateCommand`; no `messages.rs` change (the payload legs stay);
no wire-record change (`appdata.rs` untouched — its test helper stays);
no fold change (`merge.rs` untouched; stamps stay unconsumed); no
planner semantic change beyond D-c7's interim mint; no UI; no new CLI
verb; no `docs/ux-surface-census.org` edit; no
`scripts/mutation-accepted.txt` edit (stage 3 only reports shifts);
no UX journey work (the §1 invisibility ledger exempts every item of
this chunk); the coverage trio never runs locally (CI's Code Coverage
job is the oracle).

## 4. Estimated diff

~350 storage (migration, codecs, remap, rewind grammar) + ~200 domain
(structs, helpers, stats, interim mint) + ~70 CLI consumer patch +
~400 test. The CLI patch is the recorded deviation (D-c9).

## 5. Risks

1. **`.sqlx/` staleness** — five compile-checked query sites move;
   forgetting the regen breaks CI's offline mode, not local builds.
   The regen is part of the codec commit (D-c8).
2. **The rewind canary pin** — `(33, 4)` must land in the same commit
   as the migration or `rewind_table_covers_the_ledger` fails the
   suite (that failure *is* the designed tripwire).
3. **The `paused_until`/`pause_until` name collision** — SQL typos
   here are silent; the schema-pin test (catalogue #3) is the net.
4. **Rebase onto migration A** — D-c1's renumber step is mechanical
   but touches five coordinated spots; the checklist is in D-c1.
5. **The remap's `Local` offset read** — the first in the crate; the
   site comment must name the D6 ruling or a reviewer will flag the
   clock-discipline violation it would otherwise be.

## 6. Stage-2 / Stage-3 prompt index

The prompts below supersede the parent plan's Prompt 1.2/1.3 for this
chunk (this plan's path replaces the parent's
`*time-storage-migration-b*-plan.md` glob, which does not match this
file's ruled name). Teardown note: the parent's Prompt 1.3 item 8
assigns worktree teardown to stage 3 — that contradicts the standing
law (AGENTS §7 sub-agent dispatch discipline: the dispatcher owns CI
watch, teardown and at-merge closures; a stage-3 agent's scope ends
at PR-open) and the parent plan's own §1 dispatch-mechanics; the
stage-3 prompt below follows the standing law.

## 7. Paste-ready Stage-2 prompt (implementation)

```text
You are the stage-2 IMPLEMENTATION agent for chunk 1 of the time-storage unification dispatch ("storage + row shapes, migration B", branch feat/storage-time-shapes-migration-b).

1. Read AGENTS.md, .artifacts/plans/2026-12-14-time-storage-unification-plan.md (§0 decisions D1-D3, D6, D7's storage half, D8's struct half, D14-D17, D24; §2), and the stage-1 plan .artifacts/plans/2026-12-14-time-storage-unification-chunk1-storage-migration-plan.md (ALL of it — its D-c1..D-c12 decisions, §2 test catalogue, §3 non-goals are binding) in the worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-feat-storage-time-shapes-migration-b (branch feat/storage-time-shapes-migration-b). Recreate the worktree on that branch if missing (scripts/worktree-doctor.sh from /home/viktoria/nextcloud/viktoria/programming/taskboard first — nonzero exit: STOP and report; <branch>-v2 if the branch landed — AGENTS §8). The anchor checkout /home/viktoria/src/taskboard is STALE — never use it.
2. First fact: `ls crates/taskboard-storage-sqlite/migrations/ | tail` — if a 0033 file from migration A exists on origin/main, apply the stage-1 plan's D-c1 renumber step (0034/34, rewind target 33, canary pin (34,4), upgrade-test name) and say so in your report; otherwise 0033/33.
3. Implement exactly per the stage-1 plan, TDD, every commit standalone (rebase-merge hygiene). NO deliberately red commits (2026-12-13 operator ruling): tests and implementation land together in green commits; where a test was written first and observed red, the command + failing-assertion summary goes in the green commit's body. Hard rules: SPDX headers (MIT OR Apache-2.0), #![forbid(unsafe_code)] stays, no sleeps in tests, no text assertions (typed matches!/structural facts only), no quality ceilings, clock discipline — fixtures use anchored instants, the remap test's offsets are constructed FixedOffsets, never the wall clock (docs/testing_strategy.org §6.1-6.2).
4. Every cargo invocation routes through scripts/memory-gate.sh <command> — never bare cargo, never --no-verify on a hook. After touching queries/migrations run scripts/sqlx-prepare.sh and commit .sqlx/ with the change (ADR 0005). Your gate: the pre-commit hooks (automatic) plus scripts/run-quality-gates.sh cargo nextest run --workspace (long-command discipline: backgrounded with interleaved polls and useful work between polls; commit all landed work BEFORE any wait; if the gate lock is contended and no useful work remains, commit, report "gate deferred: lock held by <holder>", and end the stage — the dispatcher runs the gate). The coverage trio never runs locally (2026-12-04 operator ruling: CI's Code Coverage job is the oracle).
5. Chunk boundaries are hard: do NOT touch appdata.rs, merge.rs, messages.rs, docs/ux-surface-census.org, scripts/mutation-accepted.txt, anything under taskboard-ui-slint. The CLI consumer patch of stage-1 plan D-c9 (track.rs / commands/reflection.rs derive-at-read swaps only) is the ONE sanctioned taskboard-app touch. If a build failure seems to force anything else, STOP and report instead of crossing the boundary.
6. No push, no PR — shipping is stage 3's task. Never push to or merge main.
7. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization) — "no push" never means "no issues"; list the issue numbers in your report.

Report: per-gate results, the 0033-vs-0034 resolution, the named-test list with red-run evidence where applicable, the .sqlx regen confirmation, any deviation from the stage-1 plan and why.
```

## 8. Paste-ready Stage-3 prompt (review)

```text
You are the stage-3 REVIEW agent for chunk 1 of the time-storage unification dispatch ("storage + row shapes, migration B", branch feat/storage-time-shapes-migration-b).

1. Read AGENTS.md, .artifacts/plans/2026-12-14-time-storage-unification-plan.md (§0, §2), and the stage-1 plan .artifacts/plans/2026-12-14-time-storage-unification-chunk1-storage-migration-plan.md; then review the full branch diff (git diff origin/main...HEAD) in /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-feat-storage-time-shapes-migration-b. Begin by rebasing onto origin/main (git fetch origin --prune; rebase onto origin/main dropping already-merged duplicates; push --force-with-lease only if history rewrote). Re-verify the migration numbering per stage-1 plan D-c1 if migration A landed while this branch was in flight.
2. Functional focus (named traps from the origin): (a) the migration is ONE file with exactly the stage-1 plan D-c2 statement list — no extra columns, no renames, the four DROP COLUMNs present, the reminder strftime backfill verbatim; (b) every backfill rule of the parent plan's backfill table is asserted by migration_0033_upgrades_a_pre_time_storage_database as TYPED values (DateTime/AuthorId/AtInstant), never text comparison — including the remap's midnight rule at a constructed non-UTC offset and reflection at == created_at exactness; (c) the habits pause remap is load-time Rust with NO marker table, guarded by pause_from IS NULL AND paused_until IS NOT NULL — prove the guard with the mutated-paused_until second-load assertion (a marker table is a finding; parent D2's default expectation); (d) NULL stamp columns decode to None (never epoch — parent D8's reasoned deviation) and synthesis happens only through the exported effective_* helpers; (e) a half-populated pause pair is Corrupted (stage-1 D-c5 decision) while span-vs-through-date mismatch decodes leniently (parent D4) — the two laws are about different column pairs, do not conflate them; (f) the reminder conversion is lossless through AtInstant::whole_second and .sqlx/ is committed in the codec commit; (g) the reflection derivation reproduces the pre-round stored windows (the zero-drift characterization pin, proptest-wide) and stats membership keys on entry.at; (h) the interim mint stamps at = now, ignores the day/window legs WITHOUT removing them from messages.rs (chunk 2 owns the payload), and keeps the try_new validation; (i) the precision opts are gone from repo.rs and ONLY there — habit_event.rs's legacy-id Nanos is a determinism contract that must NOT have changed, appdata.rs's helper is a test fixture; (j) the rewind grammar teaches DROP COLUMN in the same commit with the (33,4) canary pin and the fixture ExtraStrips; (k) the CLI patch is exactly stage-1 D-c9's derive-at-read swaps — no verb, receipt-shape rewrite beyond the columns, or new surface; (l) no fold/wire/UI/messages/census/mutation-accepted changes leaked in; (m) no test asserts text, sleeps, or pins wall-clock output — the remap test's offsets are constructed, not Local reads.
3. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation; (c) a single level of abstraction per function body: a function either orchestrates named operations or works in primitive data, never mixes. Findings are fixed on the branch like any other finding.
4. Re-run the gate yourself (pre-commit hooks + scripts/run-quality-gates.sh cargo nextest run --workspace — long-command discipline: backgrounded with interleaved polls, commit all landed work before any wait, defer on a contended lock reporting the holder). Any failure is a finding.
5. Fix every issue directly on the branch (amend/reword — no duplicate-subject fixups).
6. Ship: push the branch, open the PR to main with gh, report the URL, and name the MERGE HOLD (persisted-data migration — the operator reviews and merges personally) in the PR body. Your scope ENDS at PR-open: do NOT watch CI (the dispatcher owns gh pr checks) and do NOT remove the worktree (the dispatcher owns teardown — AGENTS §7 dispatch discipline; expected teardown: git -C /home/viktoria/nextcloud/viktoria/programming/taskboard worktree remove --force ../taskboard-WT-feat-storage-time-shapes-migration-b). main is protected: never merge.
7. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding; list the issue numbers in your report. Report the shifted mutation-accepted pins (parent plan §0 D16's chunk-1 list: tracking.rs :445/:454, habit.rs :3269, recur.rs :874/:1079) for the operator's editorial re-pin — never edit the file yourself.

Report: verdict, findings (functional + mandate), what you fixed, the shifted-pins list, PR URL. Never merge; never touch main; never watch CI.
```

## 9. Operator questions

None. Every decision above resolves from the ruled parent plan
(§0 D1–D3, D6, D7, D8, D14–D17, D24), the #1524 post-plan ruling
(Q5 = Option A, storage-neutral per D-c11), or verified code facts.
The one genuine scope delta — the CLI consumer patch (D-c9) — is
mandated by the parent §2's own "minimal consumer patches that keep
the workspace building" clause and changes no CLI behaviour beyond
the ruled D7 re-keying; it is recorded, not asked.

## 10. Stage-2 amendments (2026-12-14, recorded during implementation)

Corrections discovered while implementing; the §D-c1..D-c12 decisions
above stand except where a paragraph below amends it. Nothing here
re-opens a ruled parent decision.

1. **The "No UI consumer" anchor (§0, D-c9's verification) was wrong.**
   The stage-1 grep missed `\.day` reads on domain `ReflectionEntry` in
   `taskboard-ui-slint`: `src/presentation.rs` `review_done_day`
   (production) and `src/models.rs` `rows_of_past_entries` (the
   ledger's day label, production) both consumed the removed `day`
   field, plus seven test-fixture construction sites. The dispatcher
   sanctioned the derive-at-read swaps (the D-c9 mechanism, no new UI
   surface): `review_done_day` compares
   `calendar.calendar_date(entry.at) == latest_closed`; the ledger label
   derives via `entry_window(row, calendar)` with the refresh's
   calendar; the fixtures mint `at` instants with the zero-drift
   posture. `taskboard-sync-files/src/journal.rs` and
   `taskboard-sync-files-nextcloud/src/actor.rs` test fixtures
   additionally needed the mechanical reshape (outside the §D-c9 set;
   also sanctioned).

2. **D-c4's fallback named a nonexistent column.** The habits table has
   no `updated_at` (0017's DDL carries per-field `ck_*` clocks only).
   The implemented NULL-`ck_paused_until` fallback mints `pause_from`
   at the row's newest written per-field clock (decoded Rust-side,
   maxed, epoch-valued columns skipped) — never the epoch, per D-c4's
   own invariant. Documented at the remap site (repo.rs).

3. **D-c3's canary pin arithmetic.** The plan pinned `(33, 4)` (the
   four DROP COLUMNs); the canary's ledger-wide count includes the four
   UPDATE backfills of the same file, so the pin is `(33, 8)`. The
   column-restoring ExtraStrips are also window-scoped (a rewind below
   a table's birth must not run the restore — the replayed creator
   re-adds the column itself): full set for targets `22..=32`, the
   reminder-only strip for `20..=21` (`rewind.rs`).

4. **The rewind grammar learned the ledger's drops.** 0033's DROP
   COLUMNs make the historical ADD inverses dead (a second DROP COLUMN
   would fail the rewind): `mechanical_strips` collects the segment's
   DropColumn pairs and suppresses their ADD inverses. The `Parsed`
   grammar grew the structured `DropColumn` variant (recognized,
   counted unstrippable, non-invertible).

5. **Commit structure.** The stage-1 plan's commit flow assumed the
   domain struct halves (FieldStamp/PauseSpan) landing before the
   migration commit. The storage codecs bridge them (the decode
   constructs the domain rows; the migration changes the schema the
   codecs read), so the struct halves, the migration, the codecs, and
   every compile-forced consumer patch are ONE atomic green commit —
   the stage-1 plan's own migration-commit atomicity (D-c3's "same
   commit" law) forced it. Commit C (the precision opts) landed
   separately.
