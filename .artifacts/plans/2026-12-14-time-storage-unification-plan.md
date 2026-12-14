# [Plan] Time-storage unification — migration B (#1521, #1522, #1524) — Implementation Plan

- **Date**: 2026-12-14
- **Kind**: implementation plan — four ordered, independently
  reviewable chunks (one branch/PR each) implementing migration B of
  the time-storage unification round: every start/stop/done/when fact
  stored as timestamps. No code in this commit.
- **Origin**: the operator rulings of 2026-12-14 on #1521 / #1522 /
  #1524 (the bundle scope, quoted per decision below); the field
  inventory `.artifacts/reports/2026-12-14-persisted-time-field-inventory-report.md`
  (copied into this branch at the same path; PR #1927 was still open at
  planning time — if it merged first, the rebase brings the file in and
  this branch's copy is dropped in the rebase, never duplicated); the
  granularity audit F-4/F-5/F-7
  (`.artifacts/reports/2026-11-27-source-of-truth-granularity-audit.md`);
  ADR 0005 (migrations immutable; every change a new file); the UX
  journey plan `.artifacts/plans/2026-12-14-time-storage-unification-ux-plan.md`
  (US-1…US-4, journeys §4, wiring W-1…W-6, rulings R-1…R-7) with its
  mockup sheet `.artifacts/reports/2026-12-14-time-storage-unification-mockups.html`.
- **Status**: DRAFT-gated — the chunking is ready but dispatch waits
  on (a) the operator's acceptance of the UX journey plan and (b) the
  four mockup picks Q1–Q4 recorded as rulings (the plan text encodes
  the recommended pick of each; a different pick amends only the
  named story/journey rows and chunk 4's covers). **Merge holds**:
  chunk 1 (persisted-data migration) and chunk 3 (wire format) are
  flagged per the operator's standing ruling — their PRs are opened
  and handed to the operator, who reviews and merges them personally;
  the dispatcher does not chase those merges past PR-green.

## 0. Design decisions (binding for every chunk)

Anchors verified at planning time on this branch's tip `6def4d20c`
(every one read in this worktree; §9 records the ones that moved
relative to the inventory report, which audited `origin/main`
`a9ca7622`).

### Migration shape

- **D1 — One migration file, numbered after whatever A took.** The
  round lands exactly one new sqlx migration (operator ruling 4: two
  migrations total — A = #1766 `ck_board` + #140 renames, B = this
  timing work). Provisional name
  `crates/taskboard-storage-sqlite/migrations/0033_time_storage_unification.sql`.
  If A landed first as `0033`, chunk 1 renames the file to
  `0034_time_storage_unification.sql` and bumps the count literal to
  34; otherwise the literal becomes 33. Either way the literal at
  `crates/taskboard-storage-sqlite/src/connect.rs:211`
  (`assert_eq!(applied, 32, ...)`) gains the new value, and the
  comment above it names the new highest file. Renaming a
  not-yet-shipped migration on the branch is legal (ADR 0005
  immutability binds *shipped* files — released checksums; nothing
  here has shipped).
- **D2 — Exact column set of migration B** (all additive
  `ALTER TABLE … ADD COLUMN` unless noted; the SQLite spellings follow
  the 0023/0026/0028 columnar precedents — nullable `TEXT`, decode
  treats NULL as absent, no data rewrite in DDL):

  | Table | Column | Type | Backfill (in-migration) |
  |---|---|---|---|
  | `time_entries` | `ck_start`, `start_by`, `ck_end`, `end_by` | `TEXT` nullable | `ck_start = updated_at`, `ck_end = updated_at`, `start_by = au_by`, `end_by = au_by` (pure SQL `UPDATE`) |
  | `habit_time_entries` | `ck_start`, `start_by`, `ck_end`, `end_by` | `TEXT` nullable | same four `UPDATE`s from `updated_at` / `au_by` |
  | `habits` | `pause_from`, `pause_until` | `TEXT` nullable | **Rust remap** (D6): for rows with a stored `paused_until` date — `pause_from` = the pause write clock `ck_paused_until`, `pause_until` = end of that local day resolved on the migrating device's calendar; `paused_until` column stays populated (it remains the coverage law's input, D6) |
  | `reflection_entries` | `at` | `TEXT` nullable in DDL, never NULL post-backfill | `at = created_at` (pure SQL `UPDATE`); decode maps NULL → `Corrupted` |
  | `reminder_rules` | `at_rfc3339` (then **DROP** `at_epoch_seconds`) | `TEXT` | `UPDATE … SET at_rfc3339 = strftime('%Y-%m-%dT%H:%M:%SZ', at_epoch_seconds, 'unixepoch') WHERE at_epoch_seconds IS NOT NULL` — lossless, whole-second domain (`AtInstant`, `reminders.rs:197`) |

  Plus the **forced drops** in the same file:
  `reflection_entries.day`, `.window_start`, `.window_end` (`DROP
  COLUMN`; no index references them — 0022's table carries only the
  PK; SQLite ≥ 3.35 supports `DROP COLUMN`, and the bundled
  libsqlite3-sys is far newer). Dropping is the design, not a rename:
  the window becomes derived at read (D7), and keeping stored
  duplicates would mislead after any day-start/offset change. The
  `habits.paused_until` column is **kept** — it remains live (D6).
  The Rust remap step for the habits pause follows 0032's
  load-then-remap precedent (read its header, `migrations/0032_habit_events.sql`,
  and reuse its marker mechanism if it proves needed for
  idempotence; sqlx runs each migration once, in a transaction, so
  the default expectation is no marker — record the decision in the
  chunk-1 stage-1 plan).
- **D3 — Codecs and encoding policy.**
  1. All new instant columns are RFC-3339 `TEXT` via chrono
     `to_rfc3339()` — **one precision policy everywhere: the chrono
     default (`SecondsFormat::AutoSi`)**. The explicit
     `to_rfc3339_opts(SecondsFormat::Nanos, true)` writes at
     `repo.rs:1134` and `:1139` (`habit_event.at` / `.deleted_at`)
     drop their opts in chunk 1 — the only precision inconsistency the
     inventory found (Class D). Existing stored nanos strings
     still decode (chrono parses any fractional width); ordering is
     never by timestamp (ADR 0005), so mixed-width text at rest is
     harmless. Lossless.
  2. Stamp columns decode NULL → synthesized from the row's siblings
     (`updated_at`, `au_by`) — the 0026 "NULL ↔ absent are the same
     state" law; the migration backfills, so NULL is belt-only.
     The `by` legs are the bare lowercase-hyphenated UUID author form
     (the 0026 column convention).
  3. `reminder_rules` decode reads `at_rfc3339` through
     `AtInstant::whole_second` exactly as the wire path does
     (`appdata.rs:650-660`); a malformed value is `Corrupted`
     (strict decode — a whole-second value can always round-trip, so
     a malformed cell is real corruption). The upsert writes the text
     form; `repo.rs:3285-3305`'s kind/arm columns change accordingly,
     and `.sqlx/` is regenerated (`scripts/sqlx-prepare.sh`) in the
     same commit (ADR 0005's offline workflow).
  4. `reflection_entries.at` decodes strict: NULL → `Corrupted`
     (never produced post-migration; `created_at` is `NOT NULL`).

### The pause span (#1524)

- **D4 — Span shape: two instants alongside the kept through-date.**
  ```rust
  pub struct PauseSpan {
      /// The instant the pause was minted (engine `now` at the pause
      /// command). Inclusive start of the span.
      pub from: DateTime<Utc>,
      /// Exclusive end: the morning instant after the picked
      /// through-day, resolved **at mint time** on the minting
      /// device's calendar (`days.rs:19` `window_start` of day+1 with
      /// the device's `day_start_time` and offset — the one flooring
      /// definition). Operator ruling 5's "inclusive day → end of that
      /// local day".
      pub until: DateTime<Utc>,
  }
  ```
  `Habit` gains `#[serde(default, skip_serializing_if =
  "Option::is_none")] pub pause_span: Option<PauseSpan>`
  (after `paused_until`, `habit.rs:563`); `RecurRule` gains the same
  field (after `paused_until`, `recur.rs:679`). **`paused_until:
  Option<NaiveDate>` stays on both and remains the coverage law's
  input** — operator rulings 5+6 read together: the *stored fact*
  becomes a span (start + end instants, uniform with every other
  start/stop fact), while *which members/days do not exist* stays
  plain date-space through the through-date, exactly as today
  (DST-immune by construction — ruling 6's rationale, applied to
  ruling 5's mechanics). The two fields are one posture minted
  atomically by one write and arbitrated by one clock leg
  (`HabitClocks.paused_until`, `habit.rs:465` — unchanged; the fold
  adopts both fields together or neither, pinned by test). A `None`
  pause clears both (resume, `command.rs:3854-3859` posture). Deliberate
  leniency documented at the fields: a row carrying a span without a
  through-date, or vice versa (possible only from a foreign writer),
  decodes as-is and the projections consult the through-date alone —
  no validate-and-forget; the pair-mint law is pinned on the writers.
- **D5 — Pause coverage / DST / timezone law (the pin the dispatch
  asks for).** Members and windows "do not exist" iff their local
  date is on or before the stored inclusive `paused_until` —
  verbatim today's rules (`recur.rs:1041`, `habit.rs:974` walk arms;
  the streak walk's monotone-termination law at `habit.rs:919-930`
  untouched). **The span instants never feed coverage**; a device in
  another timezone, or a DST transition mid-pause, changes only the
  *reading* of the instants (display, future attribution), never
  membership — every device computes identical coverage from the
  stored date, which is the convergence property the anchor's
  date-space gives us. A *new* pause mints `from = now` and `until` =
  end-of-picked-day on the pausing device (chunk 3). Backfilled
  spans carry the approximations of D6. Degenerate decode (a span
  with `from >= until`) is documented leniency: the pair is stored
  as-is; no consumer exists that would misrank on it (coverage
  reads the through-date), and a read-side clamp is added only when
  a consumer lands.
- **D6 — Pause backfill (lossy, accepted; operator ruling 3).** For
  each `habits` row with a stored `paused_until` date D:
  `pause_from` = `ck_paused_until` (the pause write clock — exact
  when the pause was set once; the last set's instant for re-pauses),
  `pause_until` = the instant after local midnight of D+1 computed
  with the **migrating device's current system offset**
  (`chrono::Local`), assuming a midnight day-start. Worst cases,
  stated plainly: (i) the migrating device's day-start preference is
  not midnight — the resolved *instant* is off by that difference,
  but the projected *covered date* is identical (the projection only
  needs the date), so no coverage behaviour changes; (ii) DST or a
  timezone change between pause-set and migration shifts the resolved
  instant by the delta; (iii) a pause set on another device resolves
  on this device's calendar. All affect display/attribution only —
  never coverage (D5). `RecurRule` spans are **not backfilled at
  all**: the rule rides the `tasks.recur` JSON column, the migration
  does not rewrite it, and stored rules carry no span until their
  next pause write mints one (the through-date keeps them fully
  functional — zero data risk; the JSON column's immutability is
  cheaper than a JSON rewrite for a display-only fact). `PauseHabit`
  minted *before* chunk 3's planner change (mid-stack only) sets the
  through-date with `pause_span: None` — an accepted interim posture;
  nothing ships between chunks.

### Reflection (#1522)

- **D7 — The row stores the journaling instant; the window derives at
  read.** `ReflectionEntry` (`reflection.rs:291-311`) loses `day`,
  `window_start`, `window_end` and gains a plain
  `pub at: DateTime<Utc>` (the journaling instant; minted `= now`,
  never moved by edits — `UpdateReflection` bumps `updated_at` only,
  `command.rs:3955+`). A pure helper in
  `reflection.rs` — `entry_window(&ReflectionEntry, calendar) ->
  ReviewWindow` composing the single `review_window` flooring
  (`reflection.rs:632`) with the entry's cadence and the calendar
  date of `at` — is the ONE derivation; `reflection_stats.rs`
  membership (`:98-109`, the D-B2 rule keyed on stored
  `window_start`) re-keys on `entry.at` inside the derived window;
  the day-bucket walk (`:136-154`) buckets by `at`. The row-level doc
  contract "stored, never derived at read" (`reflection.rs:291-293`)
  is superseded by the operator's ruling 8 — the plan records that
  supersession: an entry's window now follows the *reading* device's
  calendar (day-start/offset), so a preference change re-derives
  history; the reviewed window is answered from the true journaling
  instant. The row contract's device-locality is unchanged (no wire
  section; `reflection.rs:5`). `RecordReflection`
  (`messages.rs` payload `{cadence, day, window, text, mood, energy,
  flags}`) loses the `day` and `window` legs (they were walk-supplied
  caller data, `command.rs:3891-3907`): the mint stamps `at = now`
  and nothing else; `CommandError::InvalidReviewWindow` loses its
  only producer (remove it if verify finds no other user — record
  which). Serde compatibility: old persisted payloads carry the
  removed legs — serde ignores unknown fields, so old journal rows
  decode on new builds; new payloads on old builds do not decode
  (downgrades unsupported, the standing posture). The **backfill
  `at = created_at` is exact, not approximate** — the inventory's
  hedge ("edited rows unrecoverable") is corrected: `created_at` is
  set once at mint (`command.rs:3943-3945`, "the `LogTime` R-14
  rule") and no mint path exists that backdates a reflection row, so
  every stored row's `created_at` *is* its journaling instant.
  (Commented on #1522.)

### Time-entry stamps (#1521)

- **D8 — Stamp shape: optional field stamps with sibling
  synthesis.** `tracking.rs` `TimeEntry` and `habit_time.rs`
  `HabitTimeEntry` each gain
  `#[serde(default, skip_serializing_if = "Option::is_none")]
  pub start_stamp: Option<FieldStamp>` / `pub end_stamp:
  Option<FieldStamp>` where `FieldStamp { clock: DateTime<Utc>,
  by: Option<AuthorId> }` (a plain struct — the clock-author pair,
  `FieldStamp` defined once in `tracking.rs` and reused by
  `habit_time.rs`). **A deliberate deviation from `TaskClocks`' epoch
  default precedent, reasoned**: an epoch default would rank a
  never-since-upgrade-written field at epoch, letting an *older*
  remote whole-row write outrank the local row's *newer* true stamp
  (`updated_at`) — one generation of mis-adoption. `None` +
  sibling synthesis (`updated_at`/`by`) ranks the field at the row's
  true last write instead. The synthesis is ONE exported helper per
  family (`effective_start_stamp()` / `effective_end_stamp()` on the
  rows) consumed by the fold, the planner, the wire decode, and the
  storage decode — no per-site re-derivations (the SonarCloud
  duplication watch, D15). Planners always write both stamps on
  every mutating plan (`LogTime`/start: both `(now, author)`;
  adjust: the moved leg `(now, author)`, the other unchanged;
  **reopen: `end = None` with a fresh `(now, author)`
  `end_stamp`** — the tombstone-per-field law, the audit F-4
  primitive). The row-level `updated_at` stays and is bumped by every
  writer; it is the legacy whole-row clock (D9 keeps it meaningful).
- **D9 — Reopen commands and the fence.** New
  `StateCommand::ReopenTimeEntry { id: TimeEntryId }` and
  `StateCommand::ReopenHabitTimeEntry { id: HabitTimeEntryId }`
  (the family pattern — `StartHabitTracking`/`StopHabitTracking` are
  separate verbs). Planner law (both): unknown id → the accepted
  no-op (the `DeleteTimeEntry` absent law, `command.rs:3321-3324`);
  already-open target → the typed no-op (the idempotent-repeat law);
  otherwise: apply the **close-all law** first (R-5/US-1/S4 — any
  open task or habit entry closes at the same `now`, the
  `StartTracking` posture at `command.rs:3011-3014`), then stamp
  `end = None` + fresh `end_stamp` + `updated_at = now`, journal
  `PreImage::TimeEntry` / a new `PreImage::HabitTimeEntry { id,
  before: Option<Box<HabitTimeEntry>> }` (the journal's additive
  serde law; the variant mirrors `PreImage::TimeEntry`,
  `journal.rs:161+`). New `CommandOutcome::EntryReopened { entry }`
  (+ the habit twin). **The close-end fence retires**: the
  `closes_open_entry` refusal at `undo.rs:778-786` becomes
  `journaled_pre_images` (the restored open row is now an expressible,
  foldable state — D23's structural reason is dead); the
  `StartTracking`/`StopTracking`/`StartHabitTracking`/
  `StopHabitTracking` refusals at `undo.rs:812-821` STAY
  `NotUndoableReason::TrackingSurface` with the doc re-worded (R-7:
  the surviving reason is the multi-row composite reopen + dismissal
  side effects, not structural impossibility — the #506
  one-inverse-command precedent). The variant name stays (serde
  stability, the C8 precedent). `AdjustTimeEntry`'s payload keeps
  "no way to clear an end" (`messages.rs:504-519`) — the reopen verb
  is the sanctioned resurrection; ADR 0017 gets a dated amendment
  note in chunk 2 (the D23 asymmetry is dead; the law that a
  *history edit* never clears an end stands).
- **D10 — Undo inverse classes touched.** `ReopenTimeEntry` /
  `ReopenHabitTimeEntry`: invertible via pre-image restore (new
  class rows; `PreImage::TimeEntry` exists, `undo.rs:428-440`'s
  resolution shape). Close-by-adjust: fence arm removed (D9).
  Start/stop: unchanged refusals, re-worded. Everything else in the
  journal's inverse table untouched (the audit §2 table stands
  except its F-4 row).
- **D11 — Journal/StateCommand changes enumerated.** (i) Two new
  command variants (D9). (ii) `RecordReflection` payload legs
  removed (D7 — decode-compatible both directions as recorded there).
  (iii) New `PreImage::HabitTimeEntry` variant (D9). (iv) New
  `CommandOutcome` variants (D9). (v) `PauseHabit`/`PauseSeries`
  payloads unchanged (dates stay the command currency; the planner
  mints the span — chunk 3). No journal *retention* or replay change.

### Wire and folds

- **D12 — Wire changes, default-absent law (chunk 3).**
  `TimeEntryRecord::Entry` (`appdata.rs:806-819`) and
  `HabitTimeRecord::Entry` (`appdata.rs:2603-2613`) each gain
  `start_stamp: Option<StampRecord>` / `end_stamp:
  Option<StampRecord>` (`StampRecord { clock: rfc3339, by:
  uuid|null }` — the manual map codec's additive-key law, the `kind`
  (D-2) and `by` precedents). New writers **always emit** both
  (synthesized from `updated_at`/`by` when the row carries `None` —
  the encode helper shares D8's synthesis). Decode: absent → `None`,
  and the fold synthesizes effective stamps via D8's helpers — an
  old document folds **exactly as today** (whole-row clock), one
  cycle of reduced precision, then convergence. **Unknown keys are
  never demoting**: the manual decodes read named keys only
  (`appdata.rs:1097-1137` posture), so an old reader ignores
  `start_stamp`/`end_stamp`/`pause_span` alike. The legacy row
  `clock` key stays and every writer maintains it (= `updated_at`) —
  an old reader folding a **reopened** entry adopts the open row by
  the newer clock and shows it running; **an old reader never
  re-closes a reopened entry** (it has no write path that would, and
  its own later stop is a legitimate newer write). The habit record
  gains `pause_span: Option<{from, until}>` default-absent beside
  the kept `paused_until` date key (`appdata.rs:1004-1006`,
  `:1099`, `:1201`) — old readers keep reading the date key and stay
  fully correct (D5); the `habits` fold (`merge.rs:1382-1478`)
  adopts both fields together under the existing `clocks.paused_until`
  duel leg (`:1401`, `:1427`, `:1449`). `RecurRule`'s span rides the
  rule JSON (a new key inside an existing JSON field — unknown-key
  tolerant serde on old builds; no `deny_unknown_fields` anywhere on
  the rule), preserved through the rule's whole-value fold by
  `clocks.recur`; **pause vs edit** across two new devices remains
  the habit/task row's whole-row keyed LWW exactly as today (the
  audit F-7 watch stands: the newer row wins wholesale and the
  loser's field change is dropped — the span does not change fold
  granularity; the typed pause-event family stays with F-1/#1519).
- **D13 — Per-field fold law and the two-device walks.** The fold
  duel (`fold_time_entries` `merge.rs:1182-1258`,
  `fold_habit_time_entries` `:1284+`) becomes per field: for each of
  `start` / `end`, duel `(effective remote stamp) vs (effective local
  stamp)` with the existing `(clock, by)` tuple law
  (`authored_doc_wins`, `:1211`); the winning side's value **and
  stamp** are adopted; `updated_at` becomes `max(local, remote)`
  (the legacy clock must keep ranking for old readers — pinned:
  `updated_at == max(stamp clocks)` after any fold). Walks:
  1. **start-adjust vs stop** — A adjusts start (`start_stamp =
     (t2,A)`), B stops (`end = t3, end_stamp = (t3,B)`, `t3 > t2`):
     end → B (newer), start → A (B's start stamp is older/synthesized)
     — both mutations survive; reverse clocks symmetric.
  2. **reopen vs stop** — A reopens (`end = None`, `end_stamp =
     (t2,A)`), B stops (`end = t3`, `end_stamp = (t3,B)`): newer
     stamp wins — `t3 > t2` ⇒ closed at t3; `t2 > t3` ⇒ running.
     Convergent both orders; an old-device stop is the same duel
     (its synthesized stamp = its row clock).
  3. **pause vs edit** — D12's whole-row law (documented loss, not a
     regression).
  The fold proptests pin: per-field convergence for new↔new pairs,
  old-format synthesis equivalence (a document with no stamps folds
  byte-identically to today's fold), and the `updated_at` max law.

### Compatibility window (plain words, for the operator)

Two devices both on this round's build: full per-field convergence;
reopen and pause spans understood everywhere. An **old-build device**
reading new documents: the new keys are ignored — it sees a reopened
entry as *open* (never re-closes it), a paused habit/series via the
kept through-date (fully correct), time entries via the kept row
clock (whole-row as today); nothing demotes anywhere. A **new-build
device** reading old documents: stamps synthesize from the row clock
(today's exact fold), the habit pause works via the through-date —
no loss. The one real cost: an **old writer's** whole-row write
carries its stale view of fields it did not touch, so a concurrent
new-device per-field change can be dropped for one fold generation —
the F-4 loss survives *across mixed versions*; only new↔new pairs
are per-field. The window ends when every device runs this round's
build; documents are exchanged pairwise, so there is no server-side
cut-off and no migration deadline.

### Backfill table

| Column(s) | Rule | Lossless? | Precise worst case for existing data |
|---|---|---|---|
| `time_entries` / `habit_time_entries` `ck_start`, `ck_end`, `start_by`, `end_by` | both stamps = `updated_at`, authors = `au_by` | No — but the only imprecision is per-field *attribution* for edits that were already concurrent (that loss happened pre-migration; the surviving value's stamp is right) | One fold generation ranks both fields at one clock; ties break deterministically (clock, then author); the next real per-field write outranks both |
| `habits.pause_from` | `ck_paused_until` (the pause write clock) | Approximate — exact when the pause was set once; the last set's instant for re-pauses | A re-paused row's span start names the final pause, not an earlier one (no earlier instant is stored anywhere) |
| `habits.pause_until` | end of local midnight after the stored through-date, migrating device's current offset | Approximate (no stored offset/day-start exists) | Day-start ≠ midnight shifts the instant by that difference; DST/timezone drift shifts it by the delta; another device's pause resolves here. Coverage never changes (D5) |
| `RecurRule` span | none — not backfilled | n/a | Stored series pauses carry no span until their next pause write; fully functional via the through-date |
| `reflection_entries.at` | `= created_at` | **Yes** (D7's correction: `created_at` is the journaling instant for every stored row) | None |
| `reminder_rules.at_rfc3339` | SQL `strftime` from epoch seconds | **Yes** (whole-second domain) | None |
| `habit_event.at` precision | write-path opts dropped; stored values untouched | **Yes** (chrono parses any fractional width) | None |

### Cross-cutting

- **D14 — Goldens: assert zero, with cause.** No committed golden
  changes in any chunk. Chunk 4's surfaces render nothing at rest
  (the reopen control renders only on closed rows and the
  `track-entries-1.0-1000.png` fixture has none; the pause badge's
  "since" half renders only on paused rows and no golden fixture
  pauses a habit — the mockup sheet's ledger, §5 there). Chunk 4
  asserts zero-cause in its plan and verifies via the existing
  golden cells staying green.
- **D15 — SonarCloud duplication risk and the shared-helper law.**
  The one new shape with copy temptation is the stamp synthesis +
  duel: `FieldStamp`, the `effective_*` helpers, and the per-field
  tuple-duel helper are defined ONCE in `taskboard-domain`
  (`tracking.rs` / `merge.rs`) and consumed by the storage codec, the
  wire codec, the folds, and the planners; the two entry families'
  folds stay separate functions (existing shape) but call the shared
  duel helper. The reflection window derivation is single-sourced in
  `reflection.rs` (`entry_window`). Stage 3 reviews any helper that
  appears twice with a diff tool; a second copy is a finding.
- **D16 — Mutation-accepted carries (never add an entry).** The
  accepted-survivor pins are line-numbered
  (`scripts/mutation-accepted.txt`); edits above a pin shift it and
  the shifted survivor fails the shard loudly. Per chunk, the pins
  that will shift (current line numbers at `6def4d20c`) — stage 3 of
  each chunk reports the shifted survivors for the operator's
  editorial re-pin; **no agent edits `mutation-accepted.txt`**:
  - Chunk 1: `tracking.rs` `:445`, `:454` (the stamps fields land
    above them); `habit.rs` `:3269` (the new field at ~`:563`);
    `recur.rs` `:874`, `:1079` (the new field at ~`:679`);
    `reflection.rs` has no pins. (`repo.rs`, `reflection_stats.rs`,
    `connect.rs` have no pins.)
  - Chunk 2: `command.rs` `:3648` (the reopen arms land near the
    tracking family at `:3267-3360`, above it); `command.rs` `:1279`,
    `:2381`, `:2395` stay put; `undo.rs` `:1394`, `:1518`, `:1536`,
    `:3684`, `:3697`, `:3844`, `:3845` shift (the fence edit at
    `:778-821`), `undo.rs` `:343` stays.
  - Chunk 3: `appdata.rs` `:2042` (the habit-record key at ~`:1006`);
    `merge.rs` `:2267` shifts (`:196` stays — the fold edits sit
    between); `command.rs` pause arms touch nothing new beyond the
    chunk-2 carry; `reminders.rs` pins (`:65`, `:228`, `:1069`,
    `:1638`) are untouched — **watch**: the chunk must not edit
    `reminders.rs` (the `AtInstant` type is unchanged).
  - Chunk 4: `presentation.rs` — all 63 pins risk shifting (earliest
    `:110`); `view_state.rs` and `models.rs` pins likewise. The
    largest carry of the round; if the UI edits can be ordered to
    land strictly below the lowest pinned line in a file they should
    be, but badge/row projections sit above them — the carry is
    unavoidable and is named for the operator up front.
- **D17 — Migration count and schema pins.** `connect.rs:211`'s
  literal becomes 33 (or 34, D1); a new upgrade test
  `migration_0033_upgrades_a_pre_time_storage_database` (name
  follows the file's number, the
  `migration_0022_upgrades_a_pre_reflection_database` shape at
  `connect.rs:261-300`: rewind below the migration, reopen, assert
  the folded defaults, write, round-trip a reopen) covering: the
  stamp backfill values, the habits pause remap (a stored date →
  both instants present, through-date preserved), the reflection
  `at = created_at` and the dropped columns' absence from the
  schema, the reminder conversion round-trip through
  `AtInstant`, and the idempotence substance (reopening records no
  new row). `tests/suite/schema.rs` pins the new column set;
  `tests/roundtrip.rs` strategies grow the new fields;
  `suite/reflection_storage.rs`, `suite/journal_storage.rs`,
  `suite/contract.rs`, `suite/corrupt_row_matrix.rs` update for the
  reshaped reflection row and the new columns (a corrupt new column
  joins the matrix); the proptest regression files gain any newly
  discovered cases.

## 0b. What is deliberately out of scope (the operator's rulings, restated so nobody re-derives the boundary)

F-1 / `habit_log` / `habit_day_log` (#1519/#1520); `RecurRule.anchor`,
`.bound`, weekday sets, `anchor_time`, `day_start_time` (rulings 1
and 6 — recurring wall-clock facts and date-space recurrence stay);
the #1766 `ck_board` + #140 renames (migration A, another round);
cosmetic renames beyond what the design forces; F-6's focus marker
(#1523, additive when a consumer exists); undo for start/stop
tracking (R-7); GUI surfaces for habit-entry management (R-1's
backlog issue); the `sync_metadata` naming debt (scheduled with #140).

## 1. Chunks & ordering

| Chunk | Origin slice | Branch | Covers | UX coverage | Merge hold | Size |
|---|---|---|---|---|---|---|
| 1 | D1–D3, D5's backfill half, D6 (backfill), D7's storage half, D8's struct half, D14–D17 | `feat/storage-time-shapes-migration-b` | `taskboard-storage-sqlite` (migration 0033/0034, codecs, `.sqlx` regen, connect/schema/roundtrip/suite tests) + `taskboard-domain` row shapes (`tracking.rs`, `habit_time.rs`, `reflection.rs`, `habit.rs`, `recur.rs`) with the minimal consumer patches that keep the workspace building (reflection stats/derivation + the interim reflection mint; folds, planners' semantics, wire records untouched). Non-goals: no new command, no wire-record change, no UI, no CLI | n/a — no surface delta (the UX plan §1 invisibility ledger) | **YES — persisted-data migration** | L |
| 2 | D7's command half, D8's planner law, D9–D11 | `feat/engine-reopen-and-reflection-at` | `taskboard-domain`: `ReopenTimeEntry` / `ReopenHabitTimeEntry` (planners, outcomes), `PreImage::HabitTimeEntry`, the close-end fence retirement + `TrackingSurface` re-wording, ADR 0017 amendment, `RecordReflection` payload reshape. Non-goals: no wire change, no storage change, no pause-span mint, no UI | US-4 (the undo/AC rows), US-1/S3's command contract | no | M |
| 3 | D4's mint half, D5's mint law, D8's planner stamps, D12–D13 | `feat/wire-time-stamps-pause-span` | `taskboard-domain`: the pause-span mint in `PauseHabit`/`PauseSeries`, the stamps + span on the wire records, the per-field folds, the fold proptests + two-device walks. Non-goals: no UI, no CLI, no migration change | US-1/S5's sync leg; the UX plan's §8 fold-test row | **YES — wire format** | L |
| 4 | UX plan US-1…US-4, W-1…W-6; R-1…R-7's census rows; D14 | `feat/ui-entry-reopen-pause-since` | `taskboard-ui-slint` (overlay control + seam + `ActionId::TaskTrackEntryReopen` + `seam_inventory.rs`, badge "since" leg, journeys, goldens-zero note, census slice) + `taskboard-app` (the `track reopen` CLI twin + CLI tests). Non-goals: no domain/storage/wire changes | US-1/S1–S6, US-2/S1–S2, US-3/S1–S3, US-4/S2 | no | M |

**Dependency graph**: 1 → {2, 3} (2 and 3 are order-independent of
each other — disjoint crates except disjoint `command.rs` regions;
both need 1's row shapes) → 4 (needs 2's commands and 3's span mint).
Chunk 1 must land (operator merge — hold) before 2/3 branch; 4 waits
for both. Default dispatch order: 1; then 2 and 3 (parallel, ≥3
minutes staggered per the resource law); then 4.

**Dispatch mechanics**: as prescribed by `docs/agent_dispatch.org`
and the house dispatch-plan shape (`.artifacts/templates/dispatch-plan.md`
§1) — one agent session per prompt, worktrees created per AGENTS §8
with `scripts/worktree-doctor.sh` first (from the project root
`/home/viktoria/nextcloud/viktoria/programming/taskboard` — the
anchor checkout; `/home/viktoria/src/taskboard` is STALE and must not
be used), worktrees created with `git worktree add -b <branch>
../taskboard-WT-<branch> origin/main` (never without `-b`, never on
`main`), branch names never reused after their PR lands (`<branch>-v2`
for resumes), stage 3's scope ending at PR-open, the dispatcher
owning CI watch, teardown and at-merge closures. **For chunks 1 and
3, "at-merge" work is the operator handoff only**: the PR description
names the merge hold and the operator merges personally.

**Code-quality mandate (stage 3, every chunk)**: beyond functional
review, evaluate (a) code quality: naming, comment discipline
(comments state constraints, not narration), idiomatic use of the
approved stack, no dead code or speculative generality, test quality
per AGENTS §5; (b) the Single Responsibility Principle: the
crate-role boundaries of AGENTS §2 are the SRP line — a boundary
violation is an SRP violation; (c) a single level of abstraction per
function body: a function either orchestrates named operations or
works in primitive data, never mixes. Findings are fixed on the
branch like any other finding.

**Commit structure (2026-12-13 operator ruling, binding for every
chunk)**: no deliberately red commits — tests and implementation land
together in green commits; where a test is written first and observed
red, the run evidence (command + failing assertion summary) goes in
the commit body of the green commit that lands it.

**Coverage law (2026-12-04 operator ruling, binding for every chunk)**:
nobody runs the coverage trio locally before a merge — CI's Code
Coverage job is the coverage oracle; a subagent's gate is the
pre-commit hooks plus
`scripts/run-quality-gates.sh cargo nextest run --workspace`, and a
local coverage run only repeats the suite at 12–15 minutes and
15–47G of disk per merge.

## 2. Chunk 1 — Storage + row shapes (`feat/storage-time-shapes-migration-b`) — MERGE HOLD

- **Covers**: §0 D1–D3, D5's backfill half, D6 (backfill), D7's
  storage half, D8's struct half, D14–D17. Files:
  `crates/taskboard-storage-sqlite/migrations/0033_time_storage_unification.sql`
  (renamed per D1 if A took 0033), `src/connect.rs` (count literal +
  upgrade test + the remap), `src/repo.rs` (codecs: stamp columns,
  reflection row, reminder instant, habit pause columns, precision
  opts), `tests/suite/schema.rs`, `tests/roundtrip.rs`,
  `tests/suite/{reflection_storage,journal_storage,contract,corrupt_row_matrix}.rs`,
  `.sqlx/`; `crates/taskboard-domain/src/tracking.rs`,
  `habit_time.rs` (the stamps + `FieldStamp` + the `effective_*`
  helpers), `reflection.rs` (the reshaped row + `entry_window`),
  `reflection_stats.rs` (the `at`-keyed membership/buckets),
  `habit.rs` + `recur.rs` (the inert `pause_span` fields).
  Interim patches that keep the workspace building and behaving:
  the `RecordReflection` mint sets `at = now` and ignores the
  `day`/`window` legs (chunk 2 removes the legs); the review
  view/stats callers derive windows via `entry_window`.
  Non-goals: no fold change (stamps stay unconsumed), no wire-record
  change, no new command, no planner semantic change, no UI, no CLI.
- **Acceptance**:
  - The migration applies on a copy of a pre-B database and the
    `connect.rs` upgrade test pins every backfill rule of §0's
    backfill table (values asserted as typed instants, never text).
  - `assert_eq!(applied, 33)` (or 34 per D1) and the comment names
    the new file; reopening records no new row (the idempotence
    substance).
  - `tests/suite/schema.rs` pins the exact new column set (D2) —
    no extras.
  - Round-trips: a `TimeEntry`/`HabitTimeEntry` with stamps round-trips
    byte-faithfully; with `None` stamps decodes synthesized and
    round-trips as synthesized; the reminder `AtInstant` round-trips
    through the text column; a `ReflectionEntry` round-trips with
    `at` and the derived window matches the pre-round stored window
    for the same calendar (the zero-drift pin); a habit with
    `pause_span` round-trips.
  - The precision unification: `habit_event` writes decode to the
    same instants as before (a round-trip test over existing-style
    nanos values), and the workspace has no remaining explicit
    `SecondsFormat::Nanos` stamp write (grep-clean, reviewed).
  - The reflection zero-drift pin: for entries generated by the
    existing proptest strategy, `entry_window(e, cal).start` equals
    the round's pre-change stored `window_start` (a
    characterization test run against fixtures built with the old
    mint arithmetic — the derivation reproduces the mint).
  - All existing tests green; the proptest regression files updated
    only with genuinely discovered cases.
- **Estimated diff**: ~350 storage + ~200 domain + ~400 test.

**Prompt 1.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 1 of the time-storage unification dispatch ("storage + row shapes, migration B", branch feat/storage-time-shapes-migration-b) in the taskboard repo at /home/viktoria/nextcloud/viktoria/programming/taskboard (the anchor checkout — /home/viktoria/src/taskboard is STALE, never use it).

1. Read AGENTS.md, then .artifacts/plans/2026-12-14-time-storage-unification-plan.md (§0 decisions D1-D3, D5's backfill half, D6, D7's storage half, D8's struct half, D14-D17, §0b, §2 — normative) and .artifacts/plans/2026-12-14-time-storage-unification-ux-plan.md §1 (the invisibility ledger), plus .artifacts/reports/2026-12-14-persisted-time-field-inventory-report.md (the field map) and docs/adr/0005-sqlite-local-persistence.org (immutable migrations; sqlx-prepare workflow).
2. Read the seams you extend: crates/taskboard-storage-sqlite/migrations/0032_habit_events.sql (the load-then-remap precedent — its header and marker mechanism), src/connect.rs:200-300 (the count literal at :211 and the migration_0022 upgrade-test shape), src/repo.rs (the time-entry/habit-time/reflection/habit/reminder codecs and the Nanos opts at :1134/:1139), tests/suite/schema.rs, tests/roundtrip.rs; and the domain rows: crates/taskboard-domain/src/tracking.rs:38-85, habit_time.rs:40-70, reflection.rs:291-311 + :632 (review_window), reflection_stats.rs:98-154, habit.rs:512-570, recur.rs:652-690. Tests you must not break: the whole storage suite and the domain roundtrips.
3. Run scripts/worktree-doctor.sh from the project root /home/viktoria/nextcloud/viktoria/programming/taskboard first (nonzero exit = a resource floor is breached: STOP and report instead of planning), then create the worktree with git worktree add -b feat/storage-time-shapes-migration-b ../taskboard-WT-feat-storage-time-shapes-migration-b origin/main (never without -b, never on main — AGENTS §8).
4. First check whether migration A (#1766 ck_board, planned as 0033) has landed on origin/main: if a migrations/0033_* file exists there, your migration file is 0034_time_storage_unification.sql and the count literal is 34; otherwise 0033/33 (plan §0 D1). Record which in your plan.
5. Write a detailed TDD-first plan at .artifacts/plans/<today>-time-storage-migration-b-plan.md resolving every open question with a recorded decision: the exact DDL statements and their order, the Rust remap's calendar rule and its marker decision (0032 precedent vs plain transaction), the codec function list, the interim reflection mint patch, the derivation helper's signature, and the full test catalogue (§2's acceptance list is the floor). Deviations need a recorded reason.
6. Commit it as: docs(plan): chunk-1 storage plan for the time-storage unification. Do not implement; do not push.
7. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization) — "no push" never means "no issues"; list the issue numbers in your report.

Report: plan path, the 0033-vs-0034 decision, decisions, risks, estimated diff size.
```

**Prompt 1.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 1 of the time-storage unification dispatch ("storage + row shapes, migration B", branch feat/storage-time-shapes-migration-b).

1. Read AGENTS.md, .artifacts/plans/2026-12-14-time-storage-unification-plan.md (§0, §2), and the stage-1 plan (.artifacts/plans/*time-storage-migration-b*-plan.md) in the worktree ../taskboard-WT-feat-storage-time-shapes-migration-b (branch feat/storage-time-shapes-migration-b). Recreate the worktree on that branch if missing (worktree-doctor.sh from /home/viktoria/nextcloud/viktoria/programming/taskboard first; <branch>-v2 if the branch landed — AGENTS §8).
2. Implement exactly per the approved plan, TDD, every commit standalone (rebase-merge hygiene). NO deliberately red commits (2026-12-13 operator ruling): tests and implementation land together in green commits; red-run evidence goes in the commit body. Hard rules: SPDX headers (MIT OR Apache-2.0), #![forbid(unsafe_code)] stays, no sleeps in tests, no text assertions (typed matches!/structural facts only), no quality ceilings, clock discipline for any stamp-dependent fixture (docs/testing_strategy.org §6.1-6.2 — anchor fixtures for relative oracles, freeze the render clock for committed artifacts).
3. Every cargo invocation routes through scripts/memory-gate.sh <command>; never bare cargo; never --no-verify on hooks. After touching queries/migrations run scripts/sqlx-prepare.sh and commit .sqlx/ with the change (ADR 0005). Your gate: the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace (background + poll with useful work between polls; if the gate lock is contended and no useful work remains, commit all landed work, report "gate deferred: lock held by <holder>", end the stage — the dispatcher runs the gate). The coverage trio never runs locally (2026-12-04 operator ruling: CI's Code Coverage job is the oracle).
4. Do NOT touch docs/ux-surface-census.org, scripts/mutation-accepted.txt, the wire records (appdata.rs), or the folds (merge.rs) — chunk boundaries are hard. If a build failure seems to force it, STOP and report instead of crossing the boundary.
5. No push, no PR — shipping is stage 3's task. Never push to or merge main.
6. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding (AGENTS §7 standing authorization); list the issue numbers in your report.

Report: per-gate results, the 0033-vs-0034 resolution, the test list with red-run evidence, any deviation from the plan and why.
```

**Prompt 1.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 1 of the time-storage unification dispatch (branch feat/storage-time-shapes-migration-b).

1. Read AGENTS.md, .artifacts/plans/2026-12-14-time-storage-unification-plan.md (§0, §2), and the stage-1 plan; then review the full branch diff (git diff origin/main...HEAD) in ../taskboard-WT-feat-storage-time-shapes-migration-b. Begin by rebasing onto origin/main (git fetch origin --prune; rebase; drop already-merged duplicates; push --force-with-lease only if history rewrote).
2. Functional focus (named traps from the origin): (a) the migration is ONE file with the exact column set of plan §0 D2 — no extras, no renames; if migration A took 0033, the file is 0034 and the literal 34; (b) every backfill rule of the backfill table is asserted by the upgrade test as typed values — never text — including the habits pause remap's midnight rule and the reflection at=created_at exactness; (c) NULL decode paths synthesize stamps from updated_at/au_by (never epoch — plan D8's reasoned deviation); (d) the reminder conversion is lossless (AtInstant round-trip) and .sqlx/ is committed; (e) the reflection derivation reproduces the pre-round stored windows (the zero-drift pin) and stats membership keys on at; (f) the interim mint ignores day/window without removing them (chunk 2 owns the payload); (g) no fold/wire/UI/CLI changes leaked in; (h) the precision opts are gone and nothing else changed about stamp encodings; (i) no test asserts text or pins wall-clock output.
3. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation; (c) a single level of abstraction per function body: a function either orchestrates named operations or works in primitive data, never mixes. Findings are fixed on the branch like any other finding.
4. Re-run the gate yourself (pre-commit hooks + scripts/run-quality-gates.sh cargo nextest run --workspace, long-command discipline: background + interleaved polls, commit before waiting, defer on a contended lock). Any failure is a finding.
5. Fix every issue directly on the branch (amend/reword — no duplicate-subject fixups).
6. Ship: push the branch, open the PR to main with gh, report the URL, and name the MERGE HOLD (persisted-data migration) in the PR body — the operator merges personally. Do NOT watch CI — the dispatcher owns gh pr checks. main is protected: never merge.
7. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding; list the issue numbers in your report. Report the shifted mutation-accepted pins (plan §0 D14's chunk-1 list) for the operator's editorial re-pin — never edit the file yourself.
8. Teardown: from the project root, git -C /home/viktoria/nextcloud/viktoria/programming/taskboard worktree remove --force ../taskboard-WT-feat-storage-time-shapes-migration-b (everything is pushed; confirm with git worktree list that the removed path was the intended one). A resuming round starts a fresh feat/storage-time-shapes-migration-b-v2.

Report: verdict, findings (functional + mandate), what you fixed, the shifted-pins list, PR URL, worktree-removed confirmation. Never merge; never touch main.
```

## 3. Chunk 2 — Engine: reopen + reflection command (`feat/engine-reopen-and-reflection-at`)

- **Covers**: §0 D7's command half, D8's planner law, D9–D11. Files:
  `crates/taskboard-domain/src/messages.rs` (the two commands; the
  `RecordReflection` payload reshape), `command.rs` (the reopen arms
  near the tracking family; the reflection mint/patch arms
  `:3891-4010`; the close-all reuse `:3011-3014`),
  `journal.rs` (`PreImage::HabitTimeEntry`), `undo.rs` (the fence
  arm `:778-786` → pre-images; the `:812-821` doc re-wording; the
  `TrackingSurface` variant doc `journal.rs:120`), `tracking.rs` /
  `habit_time.rs` (the reopen mint helpers if extracted),
  `docs/adr/0017-*.org` (the dated amendment note). Non-goals: no
  wire change, no storage change, no pause-span mint, no UI, no CLI,
  no fold change.
- **Acceptance**:
  - `reopen_time_entry_stamps_end_none_and_closes_the_runner`: exact
    `CommandPlan` — the runner closed at the same `now` (both
    families), the target's `end = None` + fresh `end_stamp` +
    `updated_at = now`, flush ops ride the touched rows (the
    StartTracking shape).
  - `reopen_time_entry_already_open_is_the_typed_noop` and
    `reopen_time_entry_unknown_id_is_the_accepted_noop`.
  - The habit twin mirrors both (`ReopenHabitTimeEntry`).
  - `undo_of_a_reopen_restores_the_closed_row_exactly`: pre-image
    restore with exact values AND stamps.
  - `undo_of_a_closing_adjust_restores_the_open_row`: the fence arm
    is gone — the classifier journals pre-images and the inverse
    applies them (the `us4_s3` domain test the UX plan nominates).
  - `start_stop_tracking_stay_refused_with_the_reworded_reason`: the
    refusal remains and its recorded reason is the re-worded doc's
    (typed match, no text).
  - `record_reflection_mints_at_and_no_window`: the reshaped payload
    plans exactly one upsert with `at = now`; the legs are gone from
    the enum; an old-shaped payload (with the legs present) still
    decodes (the serde-compat pin).
  - Journal round-trip: a journal containing the new commands and the
    new `PreImage::HabitTimeEntry` decodes; an old journal decodes
    unchanged.
  - **Mutation boundary**: run
    `scripts/mutants-gate.sh --file crates/taskboard-domain/src/command.rs --re 'reopen'`
    and the undo equivalent (the §13 pairing law: `--file` always
    with an unanchored `--re`); the no-op laws and the close-all
    reuse are the kill targets.
- **Estimated diff**: ~250 domain + ~300 test + the ADR note.

**Prompt 2.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 2 of the time-storage unification dispatch ("engine: reopen + reflection command", branch feat/engine-reopen-and-reflection-at) in the taskboard repo at /home/viktoria/nextcloud/viktoria/programming/taskboard (the anchor checkout — /home/viktoria/src/taskboard is STALE, never use it).

1. Read AGENTS.md, then .artifacts/plans/2026-12-14-time-storage-unification-plan.md (§0 D7's command half, D8, D9, D10, D11, §3 — normative) and .artifacts/plans/2026-12-14-time-storage-unification-ux-plan.md (US-4, §7, R-5, R-7).
2. Read the seams you extend: crates/taskboard-domain/src/messages.rs (the StateCommand enum around LogTime/AdjustTimeEntry at :480-520 and RecordReflection), src/command.rs:2986-3130 (StartTracking/StopTracking — the close-all posture to reuse), :3267-3340 (AdjustTimeEntry/DeleteTimeEntry — the no-op laws), :3891-4010 (the reflection arms), src/journal.rs:120-190 (PreImage), src/undo.rs:770-830 (the classifier arms), src/tracking.rs + src/habit_time.rs (the stamp helpers chunk 1 landed). Tests you must not break: the tracking/reflection command tests and the undo family tests.
3. Run scripts/worktree-doctor.sh from /home/viktoria/nextcloud/viktoria/programming/taskboard first (nonzero exit: STOP and report), then create the worktree with git worktree add -b feat/engine-reopen-and-reflection-at ../taskboard-WT-feat-engine-reopen-and-reflection-at origin/main (never without -b, never on main).
4. Verify the precondition: chunk 1 (feat/storage-time-shapes-migration-b) has landed — origin/main contains its migration and the stamp fields on the rows. If not, STOP and report instead of planning.
5. Write a detailed TDD-first plan at .artifacts/plans/<today>-engine-reopen-reflection-plan.md: the exact command payloads and outcomes, the close-all reuse shape, the no-op/refusal law per arm (plan §0 D9's allocation), the PreImage variant, the classifier changes, the InvalidReviewWindow disposition (record whether it has another user), the ADR 0017 amendment text, and the test catalogue (§3's acceptance list is the floor). Deviations need a recorded reason.
6. Commit it as: docs(plan): chunk-2 engine plan for reopen + reflection at. Do not implement; do not push.
7. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding; list the issue numbers in your report.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 2.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 2 of the time-storage unification dispatch ("engine: reopen + reflection command", branch feat/engine-reopen-and-reflection-at).

1. Read AGENTS.md, .artifacts/plans/2026-12-14-time-storage-unification-plan.md (§0, §3), .artifacts/plans/2026-12-14-time-storage-unification-ux-plan.md (US-4, §7), and the stage-1 plan (.artifacts/plans/*engine-reopen-reflection*-plan.md) in the worktree ../taskboard-WT-feat-engine-reopen-and-reflection-at (branch feat/engine-reopen-and-reflection-at). Recreate the worktree on that branch if missing (worktree-doctor.sh from /home/viktoria/nextcloud/viktoria/programming/taskboard first; <branch>-v2 if the branch landed).
2. Implement exactly per the approved plan, TDD, every commit standalone. NO deliberately red commits (2026-12-13 operator ruling): tests and implementation land together in green commits; red-run evidence goes in the commit body. Hard rules: SPDX headers, #![forbid(unsafe_code)], no sleeps in tests, no text assertions, no quality ceilings, clock discipline (docs/testing_strategy.org §6.1-6.2), typed matches! refusals.
3. Every cargo invocation routes through scripts/memory-gate.sh <command>; never bare cargo; never --no-verify. Your gate: the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace (long-command discipline: background + polls, commit before waiting, defer on a contended lock — report the holder). The coverage trio never runs locally (2026-12-04 operator ruling: CI is the oracle).
4. Run the scoped mutants shards via scripts/mutants-gate.sh per §3's mutation-boundary list (--file with an unanchored --re, the two-mode law: --preflight routing for the long shard); kill survivors with boundary tests; never edit scripts/mutation-accepted.txt.
5. Do NOT touch the wire records (appdata.rs), the folds (merge.rs), storage, UI, or the census — chunk boundaries are hard; STOP and report if a build seems to force it.
6. No push, no PR — shipping is stage 3's task. Never push to or merge main.
7. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding; list the issue numbers in your report.

Report: per-gate results, the test list with red-run evidence, mutants results, any deviation from the plan and why.
```

**Prompt 2.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 2 of the time-storage unification dispatch (branch feat/engine-reopen-and-reflection-at).

1. Read AGENTS.md, .artifacts/plans/2026-12-14-time-storage-unification-plan.md (§0, §3), the UX plan (US-4, §7, R-5, R-7), and the stage-1 plan; then review the full branch diff (git diff origin/main...HEAD) in ../taskboard-WT-feat-engine-reopen-and-reflection-at. Begin by rebasing onto origin/main (fetch --prune; rebase; drop merged duplicates; push --force-with-lease only if history rewrote).
2. Functional focus (named traps from the origin): (a) the close-all law precedes the reopen stamp and closes BOTH families at one now (US-1/S4, R-5); (b) unknown-id no-op vs typed refusal exactly per the stage-1 plan's recorded allocation — and the idempotent already-open no-op; (c) the reopen stamps end=None with a FRESH end_stamp (never reuses the old one) and bumps updated_at; (d) the journal carries PreImage::TimeEntry / the new PreImage::HabitTimeEntry and undo restores values AND stamps exactly; (e) the fence arm at undo.rs:778-786 is gone and start/stop refusals remain with the re-worded reason variant untouched (serde stability); (f) the reflection payload legs are removed, the mint stamps at=now, an old-shaped payload still decodes, and InvalidReviewWindow's disposition matches the stage-1 decision; (g) no wire/storage/UI/CLI changes leaked in; (h) no test asserts text or sleeps.
3. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation; (c) a single level of abstraction per function body: a function either orchestrates named operations or works in primitive data, never mixes. Findings are fixed on the branch like any other finding.
4. Re-run the gate yourself (pre-commit hooks + scripts/run-quality-gates.sh cargo nextest run --workspace, long-command discipline). Any failure is a finding.
5. Fix every issue directly on the branch (amend/reword — no duplicate-subject fixups).
6. Ship: push the branch, open the PR to main with gh, report the URL. Do NOT watch CI — the dispatcher owns gh pr checks. main is protected: never merge.
7. Backlog issues: open/comment on `backlog:` GitHub issues autonomously; list the issue numbers in your report. Report the shifted mutation-accepted pins (plan §0 D14's chunk-2 list) for the operator — never edit the file.
8. Teardown: from the project root, git -C /home/viktoria/nextcloud/viktoria/programming/taskboard worktree remove --force ../taskboard-WT-feat-engine-reopen-and-reflection-at (confirm via git worktree list). A resuming round starts feat/engine-reopen-and-reflection-at-v2.

Report: verdict, findings (functional + mandate), what you fixed, the shifted-pins list, PR URL, worktree-removed confirmation. Never merge; never touch main.
```

## 4. Chunk 3 — Pause span mint + wire + folds (`feat/wire-time-stamps-pause-span`) — MERGE HOLD

- **Covers**: §0 D4's mint half, D5's mint law, D8's planner stamps,
  D12–D13. Files: `crates/taskboard-domain/src/command.rs`
  (`PauseHabit` `:3839-3870` and `PauseSeries` `:4042-4065` arms —
  mint `pause_span` alongside the through-date, resolve `until` via
  the engine's `day` calendar; the tracking/habit-time planners grow
  the stamp writes: `LogTime` `:2920+`'s family, the start/stop/adjust
  arms), `habit.rs` / `recur.rs` (the mint helpers: end-of-picked-day
  resolution composing `days.rs:19`), `appdata.rs` (the wire keys:
  `TimeEntryRecord::Entry` `:806-819`, `HabitTimeRecord::Entry`
  `:2603-2613`, `HabitRecord::Live` `:1004-1006`/`:1099`/`:1201`;
  the encode `time_entries_for_lane` `:2530-2563` + the habit-time
  twin `:2780+`), `merge.rs` (the per-field folds `:1182-1258`,
  `:1284+` + the shared duel helper + the habits fold's
  span adoption `:1401/:1427/:1449`), `push.rs` if the lane plumbing
  needs the stamp passthrough. Non-goals: no migration change, no
  UI, no CLI, no new command.
- **Acceptance**:
  - `pause_habit_mints_the_span_end_of_day_on_the_minting_calendar`:
    exact plan — `pause_span = { from: now, until: <end of picked
    day> }`, through-date unchanged, one clock leg stamps both
    fields; a DST-transition fixture date resolves through the gap
    correctly (the calendar is data — `days.rs` is already
    transition-aware; pin it).
  - `pause_series_mints_the_span_too` and
    `resume_clears_span_and_through_date_together`.
  - The fold proptests (D13's walks): start-adjust vs stop, reopen
    vs stop (both clock orders each), pause vs edit — per-field
    convergence for new↔new; the old-format equivalence property (a
    stamp-less document folds identically to the pre-round fold —
    a characterization proptest against the old fold's semantics);
    the `updated_at == max(stamp clocks)` law.
  - `pause_vs_edit_whole_row_law_unchanged`: the documented loss
    pinned as today's behaviour (the winner is deterministic).
  - Wire decode: absent stamps → synthesized effective stamps; the
    habit record's legacy date key alone decodes to the through-date
    posture; both keys together decode consistently; unknown keys
    never demote (the existing Verbatim posture tests stay green).
  - Wire round-trips: a stamped row's document form round-trips;
    `taskboard-sync-files` proptest regressions and
    `taskboard-domain/proptest-regressions/appdata.txt` gain only
    genuinely discovered cases.
  - **Mutation boundary**:
    `scripts/mutants-gate.sh --file crates/taskboard-domain/src/merge.rs --re 'stamp|duel|pause'`
    plus the appdata encode/decode equivalent.
- **Estimated diff**: ~350 domain + ~450 test.

**Prompt 3.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 3 of the time-storage unification dispatch ("pause span mint + wire + folds", branch feat/wire-time-stamps-pause-span) in the taskboard repo at /home/viktoria/nextcloud/viktoria/programming/taskboard (the anchor checkout — /home/viktoria/src/taskboard is STALE, never use it).

1. Read AGENTS.md, then .artifacts/plans/2026-12-14-time-storage-unification-plan.md (§0 D4's mint half, D5, D8's planner stamps, D12, D13, the compatibility window, §4 — normative) and the UX plan (R-5, R-6, §8's fold-test row).
2. Read the seams you extend: crates/taskboard-domain/src/command.rs:3839-3870 (PauseHabit) and :4042-4065 (PauseSeries), the tracking planners at :2920-3360, src/habit.rs:915-990 (the streak walk — must stay untouched; it reads the through-date), src/recur.rs:1021-1045 + :2373 (the walk — must stay untouched), src/days.rs:19 (window_start — the resolution primitive), src/appdata.rs:806-819, :1004-1006, :1097-1137, :1201, :2530-2563, :2603-2613 (the wire records + encode), src/merge.rs:1182-1330, :1382-1500 (the folds). Tests you must not break: the fold tests, the wire round-trips, the recurrence/streak proptests (the coverage law is unchanged — they must stay green untouched).
3. Run scripts/worktree-doctor.sh from /home/viktoria/nextcloud/viktoria/programming/taskboard first (nonzero exit: STOP and report), then create the worktree with git worktree add -b feat/wire-time-stamps-pause-span ../taskboard-WT-feat-wire-time-stamps-pause-span origin/main (never without -b, never on main).
4. Verify the precondition: chunk 1 has landed (the pause_span fields and stamps exist on the rows). Chunk 2 landing is NOT required (disjoint); record whether it landed for the dispatch order.
5. Write a detailed TDD-first plan at .artifacts/plans/<today>-wire-stamps-pause-span-plan.md: the mint helper signatures (the calendar threading through the planner context), the exact wire key names and encode/decode shapes, the shared duel-helper design (plan §0 D15's single-source law), the fold adoption law for the habit span pair, and the full proptest catalogue (D13's walks are the floor). Deviations need a recorded reason.
6. Commit it as: docs(plan): chunk-3 wire + folds plan for stamps and pause spans. Do not implement; do not push.
7. Backlog issues: open/comment on `backlog:` GitHub issues autonomously; list the issue numbers in your report.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 3.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 3 of the time-storage unification dispatch ("pause span mint + wire + folds", branch feat/wire-time-stamps-pause-span).

1. Read AGENTS.md, .artifacts/plans/2026-12-14-time-storage-unification-plan.md (§0, §4), and the stage-1 plan (.artifacts/plans/*wire-stamps-pause-span*-plan.md) in the worktree ../taskboard-WT-feat-wire-time-stamps-pause-span (branch feat/wire-time-stamps-pause-span). Recreate the worktree on that branch if missing (worktree-doctor.sh from /home/viktoria/nextcloud/viktoria/programming/taskboard first; <branch>-v2 if the branch landed).
2. Implement exactly per the approved plan, TDD, every commit standalone. NO deliberately red commits (2026-12-13 operator ruling): tests and implementation land together in green commits; red-run evidence goes in the commit body. Hard rules: SPDX headers, #![forbid(unsafe_code)], no sleeps, no text assertions, no quality ceilings, clock discipline — the DST fixture dates come from the injected calendar, never the wall clock (docs/testing_strategy.org §6.1-6.2).
3. Every cargo invocation routes through scripts/memory-gate.sh <command>; never bare cargo; never --no-verify. Your gate: the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace (long-command discipline: background + polls, commit before waiting, defer on a contended lock — report the holder). The coverage trio never runs locally (2026-12-04 operator ruling: CI is the oracle).
4. Run the scoped mutants shards via scripts/mutants-gate.sh per §4's mutation-boundary list (--file with an unanchored --re; the two-mode law: --preflight for the long shard); kill survivors with boundary tests; never edit scripts/mutation-accepted.txt.
5. The recurrence/streak walks and their proptests MUST stay untouched and green (the coverage law is unchanged — plan §0 D5): if a test fails there, treat a bug in your change as equally likely as a bug in the test (AGENTS §5) and STOP if the law itself seems violated.
6. Do NOT touch storage, UI, CLI, the census, or the reopen/reflection command semantics (chunk 2's). Chunk boundaries are hard; STOP and report if a build seems to force it.
7. No push, no PR — shipping is stage 3's task. Never push to or merge main.
8. Backlog issues: open/comment on `backlog:` GitHub issues autonomously; list the issue numbers in your report.

Report: per-gate results, the test list with red-run evidence, mutants results, any deviation from the plan and why.
```

**Prompt 3.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 3 of the time-storage unification dispatch (branch feat/wire-time-stamps-pause-span).

1. Read AGENTS.md, .artifacts/plans/2026-12-14-time-storage-unification-plan.md (§0, §4), and the stage-1 plan; then review the full branch diff (git diff origin/main...HEAD) in ../taskboard-WT-feat-wire-time-stamps-pause-span. Begin by rebasing onto origin/main (fetch --prune; rebase; drop merged duplicates; push --force-with-lease only if history rewrote).
2. Functional focus (named traps from the origin): (a) the coverage law is untouched — the walks read the through-date only; any recurrence/streak test change is a finding; (b) the span mint resolves until = end-of-picked-day on the ENGINE calendar (days.rs:19) and both fields stamp under the ONE clock leg; resume clears both; (c) the per-field fold duels effective stamps (None synthesizes from updated_at/by — never epoch), adopt value AND stamp together, and updated_at lands at max(stamp clocks) (the legacy-clock law old readers depend on — plan D12); (d) an old-format document folds identically to the pre-round fold (the characterization proptest is the pin); (e) unknown wire keys never demote a row; the legacy paused_until date key still decodes alone; (f) the encode always emits stamps (synthesized when None) and the legacy clock stays meaningful; (g) no storage/UI/CLI/migration changes leaked in; (h) the shared duel helper exists once (plan D15) — a second copy is a finding; (i) no test asserts text, sleeps, or pins wall-clock output.
3. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation; (c) a single level of abstraction per function body: a function either orchestrates named operations or works in primitive data, never mixes. Findings are fixed on the branch like any other finding.
4. Re-run the gate yourself (pre-commit hooks + scripts/run-quality-gates.sh cargo nextest run --workspace, long-command discipline). Any failure is a finding.
5. Fix every issue directly on the branch (amend/reword — no duplicate-subject fixups).
6. Ship: push the branch, open the PR to main with gh, report the URL, and name the MERGE HOLD (wire format) in the PR body — the operator merges personally. Do NOT watch CI — the dispatcher owns gh pr checks. main is protected: never merge.
7. Backlog issues: open/comment on `backlog:` GitHub issues autonomously; list the issue numbers in your report. Report the shifted mutation-accepted pins (plan §0 D14's chunk-3 list) for the operator — never edit the file.
8. Teardown: from the project root, git -C /home/viktoria/nextcloud/viktoria/programming/taskboard worktree remove --force ../taskboard-WT-feat-wire-time-stamps-pause-span (confirm via git worktree list). A resuming round starts feat/wire-time-stamps-pause-span-v2.

Report: verdict, findings (functional + mandate), what you fixed, the shifted-pins list, PR URL, worktree-removed confirmation. Never merge; never touch main.
```

## 5. Chunk 4 — UI + CLI (`feat/ui-entry-reopen-pause-since`)

- **Covers**: the UX plan US-1…US-4, W-1…W-6, the census rows, D14.
  Files: `crates/taskboard-ui-slint/ui/compositions/track-entries.slint`
  (the closed-row Reopen control, W-1's `reopen-clicked` — the Q1-A
  posture; a different Q1 pick re-scopes this row per the UX plan's
  Status note), `src/adapter/seams/tracking.rs`
  (`on_track_entry_reopen_clicked`), `src/adapter/interpret.rs` /
  `actions.rs` (`ActionId::TaskTrackEntryReopen`, slug
  `task.track-entry-reopen`), `src/adapter/seam_inventory.rs` (the
  new callback row — the gate's INVENTORY-MISS law), `src/models.rs`
  + `src/presentation.rs` (the row affordance flag; the badge
  "since" leg reading the span), `src/router.rs` (the one-shot row
  target), `tests/journeys/track_entry_reopen_journeys.rs` (new),
  `tests/journeys/golden_visuals.rs` (zero-cause verification only),
  `docs/ux-surface-census.org` (the slice: `task.track_entry_reopen`
  new row; `habit.pause`, `task.recur_pause`, `task.track_entries_open`
  cells amended); `crates/taskboard-app/src/commands/track.rs` + the
  CLI tests (`track reopen <id>`, W-4). Non-goals: no domain/storage/
  wire changes; no new preset chord (the family is pointer-driven
  with walk stops); no habit-entry GUI surface (R-1).
- **Acceptance**:
  - The UX journey tests of the UX plan §8 exist with the exact
    nominated names; `scripts/ux-coverage.sh
    .artifacts/plans/2026-12-14-time-storage-unification-ux-plan.md
    --gate --root .` exits 0 (every MISSING from planning time now
    FOUND/BOUND).
  - US-1/S4's close-all observation is journey-pinned (the runner
    closes; one running timer remains).
  - The CLI tests: reopen routes by family; unknown id typed error.
  - Goldens: zero changed, with the D14 cause recorded in the chunk
    report (the golden cells stay green).
  - The census slice landed; the backlog issue for habit-entry
    surfaces referenced from `habit_time_entry.reopen`'s row.
  - Kiosk: the overlay refusal unchanged (a journey asserts the
    existing gate still refuses — no new kiosk code).
  - Stage 3 additionally carries the **UX completeness mandate**:
    re-run the gate; then execute the walkthrough protocol
    (docs/ux_planning.org §2.4) over every P1 story — the four
    questions per step with evidence, then the six-heuristic pass
    over the touched surfaces; BLOCKER/MAJOR findings fixed on the
    branch, MINOR findings become backlog issues.
- **Estimated diff**: ~250 UI + ~120 CLI + ~400 test/census.

**Prompt 4.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 4 of the time-storage unification dispatch ("UI + CLI: entry reopen + pause since", branch feat/ui-entry-reopen-pause-since) in the taskboard repo at /home/viktoria/nextcloud/viktoria/programming/taskboard (the anchor checkout — /home/viktoria/src/taskboard is STALE, never use it).

1. Read AGENTS.md, then .artifacts/plans/2026-12-14-time-storage-unification-ux-plan.md (ALL sections normative — US-1..US-4, §4 journeys, §6 wiring W-1..W-6, §7, §8, R-1..R-7) and .artifacts/plans/2026-12-14-time-storage-unification-plan.md (§5). Record the operator's Q1-Q4 picks from the issue/sheet; a non-recommended pick amends the named rows — record the amendments.
2. Read the seams you extend: crates/taskboard-ui-slint/ui/compositions/track-entries.slint (rows at :395-470, the delete control grammar), src/adapter/seams/tracking.rs (the overlay seams at :65-115, :443), src/actions.rs (the TaskTrackEntry* family at :534-546), src/adapter/seam_inventory.rs, src/models.rs + src/presentation.rs (the entries row fold and the pause badge derivation), src/router.rs (the one-shot target pattern), crates/taskboard-app/src/commands/track.rs (the CLI verbs + receipts). Tests you must not break: the overlay journeys, the kiosk gate tests, golden_visuals cells.
3. Run scripts/worktree-doctor.sh from /home/viktoria/nextcloud/viktoria/programming/taskboard first (nonzero exit: STOP and report), then create the worktree with git worktree add -b feat/ui-entry-reopen-pause-since ../taskboard-WT-feat-ui-entry-reopen-pause-since origin/main (never without -b, never on main).
4. Verify the preconditions: chunks 1-3 landed (the commands, the span mint, the stamps exist on main). If not, STOP and report.
5. Write a detailed TDD-first plan at .artifacts/plans/<today>-ui-entry-reopen-plan.md: the control's placement and states (closed rows only), the seam/callback/inventory rows, the row-id resolution via the pushed mirror (the delete grammar), the badge's since-leg derivation, the CLI receipt shape, the census diff, the journey catalogue (§8 of the UX plan is the floor — exact names), and the goldens-zero verification method. Deviations need a recorded reason.
6. Commit it as: docs(plan): chunk-4 UI/CLI plan for entry reopen + pause since. Do not implement; do not push.
7. Backlog issues: open/comment on `backlog:` GitHub issues autonomously; list the issue numbers in your report.

Report: plan path, the Q1-Q4 pick record, decisions, risks, estimated diff size.
```

**Prompt 4.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 4 of the time-storage unification dispatch ("UI + CLI: entry reopen + pause since", branch feat/ui-entry-reopen-pause-since).

1. Read AGENTS.md, the UX journey plan (all of it), the implementation plan (§5), and the stage-1 plan (.artifacts/plans/*ui-entry-reopen*-plan.md) in the worktree ../taskboard-WT-feat-ui-entry-reopen-pause-since (branch feat/ui-entry-reopen-pause-since). Recreate the worktree on that branch if missing (worktree-doctor.sh from /home/viktoria/nextcloud/viktoria/programming/taskboard first; <branch>-v2 if the branch landed).
2. Implement exactly the wiring inventory rows your chunk claims (UX plan §6), embed journey-step tokens in test names (us1_s1_... etc.), TDD, every commit standalone. NO deliberately red commits (2026-12-13 operator ruling): tests and implementation land together in green commits; red-run evidence goes in the commit body. Hard rules: no sleeps, no text assertions (typed model facts only), no quality ceilings, clock discipline (docs/testing_strategy.org §6.1-6.2), kiosk renders the affordance absent via the existing gate (no new kiosk code).
3. Every cargo invocation routes through scripts/memory-gate.sh <command>; never bare cargo; never --no-verify. Your gate: the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace (long-command discipline: background + polls, commit before waiting, defer on a contended lock — report the holder). The coverage trio never runs locally (2026-12-04 operator ruling: CI is the oracle).
4. Run scripts/ux-coverage.sh .artifacts/plans/2026-12-14-time-storage-unification-ux-plan.md --gate --root . before reporting done — MISSING on a claimed row is not done.
5. Bookkeeping this chunk owns: the census slice (docs/ux-surface-census.org) per the stage-1 plan. Do NOT touch scripts/mutation-accepted.txt.
6. No push, no PR — shipping is stage 3's task. Never push to or merge main.
7. Backlog issues: open/comment on `backlog:` GitHub issues autonomously; list the issue numbers in your report.

Report: per-gate results, the ux-coverage output summary, the test list with red-run evidence, any deviation from the plan and why.
```

**Prompt 4.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 4 of the time-storage unification dispatch (branch feat/ui-entry-reopen-pause-since).

1. Read AGENTS.md, the UX journey plan (all of it), the implementation plan (§5), and the stage-1 plan; then review the full branch diff (git diff origin/main...HEAD) in ../taskboard-WT-feat-ui-entry-reopen-pause-since. Begin by rebasing onto origin/main (fetch --prune; rebase; drop merged duplicates; push --force-with-lease only if history rewrote).
2. Functional focus (named traps from the origin): (a) the Reopen control renders ONLY on closed rows (open rows byte-identical to today — the golden-zero cause); (b) the row-id resolution follows the armed-delete grammar (the adapter holds the id; a refresh that drops the row disarms — the #1259 mirror law); (c) the seam is listed in seam_inventory.rs (the INVENTORY-MISS law); (d) the kiosk gate still refuses the overlay with zero new kiosk code; (e) the CLI resolves the id across both families and refuses unknown ids typed; (f) the badge's since-leg reads the SPAN's from instant (not created_at, not updated_at) and renders nothing new on unpaused rows; (g) the census rows match the UX plan §9's slice; (h) no domain/storage/wire changes leaked in; (i) every UX-plan §6 Test cell resolves (the gate exits 0).
3. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation; (c) a single level of abstraction per function body: a function either orchestrates named operations or works in primitive data, never mixes. Findings are fixed on the branch like any other finding.
4. UX completeness mandate: re-run scripts/ux-coverage.sh .artifacts/plans/2026-12-14-time-storage-unification-ux-plan.md --gate --root .; then execute the walkthrough protocol (docs/ux_planning.org §2.4) over every P1 story — the four questions per step with evidence, then the six-heuristic pass over the touched surfaces; BLOCKER/MAJOR findings are fixed on the branch, MINOR findings become backlog issues.
5. Re-run the gate yourself (pre-commit hooks + scripts/run-quality-gates.sh cargo nextest run --workspace, long-command discipline). Any failure is a finding.
6. Fix every issue directly on the branch (amend/reword — no duplicate-subject fixups).
7. Ship: push the branch, open the PR to main with gh, report the URL. Do NOT watch CI — the dispatcher owns gh pr checks. main is protected: never merge.
8. Backlog issues: open/comment on `backlog:` GitHub issues autonomously; list the issue numbers in your report. Report the shifted mutation-accepted pins (plan §0 D14's chunk-4 list — the largest carry) for the operator — never edit the file.
9. Teardown: from the project root, git -C /home/viktoria/nextcloud/viktoria/programming/taskboard worktree remove --force ../taskboard-WT-feat-ui-entry-reopen-pause-since (confirm via git worktree list). A resuming round starts feat/ui-entry-reopen-pause-since-v2.

Report: verdict, findings (functional + mandate + walkthrough), what you fixed, the shifted-pins list, PR URL, worktree-removed confirmation. Never merge; never touch main.
```

## 6. Completion bookkeeping

- **Issues at merge**: #1522 closes with chunk 1 (the reflection
  instant + derived window); #1521 closes with chunks 2+3 (stamps,
  reopen, fence); #1524 closes with chunk 3 (the span; the watch
  note about attribution stays as the F-7 tail). The dispatcher
  owns the at-merge closures (a stage-3 agent's scope ends at
  PR-open).
- **Backlog issues filed this round** (stage agents keep the list
  current): the habit-entry management-surface gap (R-1's home);
  anything else discovered goes per the standing authorization.
- **Deliberately not dispatched here**: §0b's list — F-1 with
  #1519/#1520, migration A with #1766, the focus marker with #1523,
  start/stop undo (R-7), habit-entry GUI surfaces (the new backlog
  issue).
- **What opens next**: once chunk 4 merges and the fleet upgrades,
  the compatibility window ends (§0's plain-words section); the F-1
  event-log round (#1519) remains the largest coarse-time debt and
  inherits the audit's design brief.

## 7. Operator decisions this plan needs (phrased for a non-reader)

1. **The reopen entry point (mockup Q1)** — recommendation **A**, a
   small Reopen control on the closed row itself in the entries
   overlay (the overlay's rows already carry their controls inline;
   a menu would be new grammar for this surface). Alternatives: B a
   new per-row context menu, C a button inside the edit form.
2. **The pause badge wording (mockup Q2)** — recommendation **A**,
   "paused since Dec 10 · through Dec 24" (the stored start becomes
   visible). Alternative: B keep the through-date-only wording.
3. **Whether the user can set a pause's start (mockup Q3)** —
   recommendation **A**, always "now", shown read-only. Alternative:
   B a second picker field (backdating).
4. **Reopening while another timer runs (mockup Q4)** —
   recommendation **A**, the running timer stops at the same moment
   and the reopened entry becomes the running timer (the same rule
   as starting a different task today). Alternative: B refuse until
   the user stops it.
5. **Dropping `reflection_entries.day` / `window_start` /
   `window_end`** — recommendation **drop all three** (D7): the
   window is derived from the journaling instant by the one
   existing flooring definition; keeping stored copies would
   silently disagree after any day-start/offset change. Keeping
   them would mean three columns that never update again.
6. **No other decision is needed**: the new column names follow the
   house conventions (`ck_*`/`*_by` per migrations 0023/0026;
   `pause_from`/`pause_until` instants beside the kept
   `paused_until`; `at` for the reflection instant; `at_rfc3339`
   replacing `at_epoch_seconds`), the migration numbering resolves
   mechanically (D1), and the compatibility behaviour is fully
   determined by the additive-key law (D12) — none of these is a
   taste call.

## 8. Anchor verification record

Re-verified in this worktree at `6def4d20c`; none of the plan's
load-bearing anchors moved relative to the cited lines above. The
inventory report's anchors were taken at `origin/main` `a9ca7622`
(three commits behind this branch's base); the deltas found and
absorbed: `HabitClocks` spans `habit.rs:437-479` (the report said
`:445-471` — the struct opening moved up); `fold_time_entries`
starts `merge.rs:1182` (unchanged); `TimeEntryRecord::Entry` fields
`appdata.rs:810-813` (unchanged); `HabitTimeRecord::Entry` fields
`appdata.rs:2605-2609` → `:2605-2609` confirmed via the enum at
`:2593`; the `HabitRecord` pause key `appdata.rs:1006` (unchanged);
`reflection_entries` columns at `repo.rs:291+`/`:994+`/`:1328`
(unchanged); `assert_eq!(applied, 32)` at `connect.rs:211`
(unchanged). Chunk stage-1 agents re-verify their own seam lists
against the then-current `origin/main` and record movements.
