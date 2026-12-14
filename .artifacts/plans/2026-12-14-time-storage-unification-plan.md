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
  (US-1…US-6, journeys §4, wiring W-1…W-8, rulings R-1…R-8;
  ACCEPTED as amended 2026-12-14) with its
  mockup sheet `.artifacts/reports/2026-12-14-time-storage-unification-mockups.html`
  (amended: the picker's start-control layouts, the ruled renders, Q5).
- **Status**: ACCEPTED-AS-AMENDED — the operator ruled 2026-12-14
  (recorded on #1522/#1524): Q1 = A, Q2 = A, Q4 = A, the reflection
  drops = yes, the UX journey plan accepted as amended; **Q3
  AMENDED** — the pause start is user-settable (not for backdating:
  "next week I am going on vacation"; the default start is always
  now). The scheduled pause is new design: §0 D18–D24 carry it, and
  D4/D5/D9/D12/D13 carry their amendment notes inline. **Merge
  holds**: chunk 1 (persisted-data migration) and chunk 3 (wire
  format) are flagged per the operator's standing ruling — their PRs
  are opened and handed to the operator, who reviews and merges them
  personally; the dispatcher does not chase those merges past
  PR-green.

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
  Option<NaiveDate>` stays on both but is demoted to the display /
  legacy-wire projection** (AMENDED by the operator's 2026-12-14 Q3
  ruling — see D18): the SPAN is the coverage oracle now, because a
  *scheduled* pause (a future start) must not excuse today's windows,
  which the date field cannot express. The through-date remains a
  first-class minted field — the human-picked through-day, frozen at
  mint/edit time — feeding the badge's "through" half and the legacy
  wire key old readers depend on; it is **derived by the engine from
  the span at every pause write** (the walker-local date of `until`
  per D18's boundary rule) so the two can never drift apart through
  the planner. The triple (span + through-date) is one posture minted
  atomically by one write and arbitrated by one clock leg
  (`HabitClocks.paused_until`, `habit.rs:465` — unchanged; the fold
  adopts all three together or none, pinned by test; D20). A `None`
  pause clears all three (resume/cancel, `command.rs:3854-3859`
  posture). Deliberate leniency documented at the fields: a row
  carrying a span without a through-date, or vice versa (possible
  only from a foreign writer), decodes as-is; the projections consult
  the span alone (the through-date is never authoritative) — no
  validate-and-forget; the triple-mint law is pinned on the writers.
- **D5 — AMENDED 2026-12-14 by the Q3 ruling; the coverage law is
  now span containment — D18 below is the normative form.** What
  survives unchanged from the original decision: the DST/timezone
  rule (the writing device resolves the instants once, at write
  time; they never re-resolve — D21), the backfill approximations of
  D6, and the degenerate-span leniency (a stored span with
  `from >= until` is stored as-is, covered nothing, projections
  render it inert; a read-side clamp joins only when a consumer
  lands). What the ruling superseded: the original "coverage reads
  the through-date; the span never feeds membership" — a *scheduled*
  pause (future start) made that law impossible, since a future-dated
  span must not excuse today's windows. The original "a new pause
  mints `from = now` and `until` = end-of-picked-day on the pausing
  device (chunk 3)" moved: the adapter resolves both instants and
  the command reshape lives in chunk 2 (D19).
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
  payloads RESHAPED (D19: the `until: Option<NaiveDate>` leg replaced
  by `pause: Option<PlannedPause>` — the adapter resolves the span's
  instants; the engine derives the through-date leg; old payloads
  decode with the leg ignored, pause-less, and their recorded
  `NotUndoable` refusal still applies — no journal remap). (vi) The
  pause commands' undo classification moves from
  `NotUndoableReason::HabitPolicy` to journaled pre-images (D19's
  undo law; the HabitPolicy fence keeps the convert composites).
  No journal *retention* or replay change.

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
  `:1099`, `:1201`) — old readers keep reading the date key (AMENDED
  note: a *scheduled* pause's legacy date is future, so an old build
  reads it as an active pause-through-date — the mixed-fleet window's
  known cost, self-healing at upgrade; D20); the `habits` fold
  (`merge.rs:1382-1478`) adopts the span + through-date triple
  together under the existing `clocks.paused_until` duel leg
  (`:1401`, `:1427`, `:1449`; the one-clock law, D20).
  `RecurRule`'s span rides the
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
     regression); **pause vs pause across devices** — D20's one-clock
     triple law: the newer write wins wholesale (extend vs cancel
     resolved by clock order, deterministic both ways — a proptest
     walk of its own).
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

### The scheduled pause (AMENDED 2026-12-14 — the operator's Q3 ruling)

- **D18 — The single predicate, and the reader inventory.** The
  engine asks one question — `habit_is_paused_at(row, t) =
  row.pause_span.is_some_and(|s| s.from <= t && t < s.until)` — and
  every consumer derives from that one half-open span. **Window and
  member consumers use the whole-window date projection of the same
  span**, because the grain law is recorded, not new (D-H5,
  `pause_covers_window` at `habit.rs:700-708`: "the pause excuses
  whole windows, never window fractions — a partially covered window
  is *not* paused"): a window of `kind` spanning local dates
  `[first, last]` is covered iff `[first, last] ⊆ [span_from_date,
  span_through_date]`, where `span_from_date` is the walker-local
  date containing `from` and `span_through_date` is the last local
  date whose day-interval intersects `[from, until)` — for the
  minted shape (`until` = the day-start instant after the picked
  through-day) that is exactly the picked through-day, so the
  inclusive semantics survive verbatim: "paused through Sunday"
  covers Sunday wholly and ends at Monday's day-start. **While
  `now < from` nothing is paused**: counts, streaks, quotas and
  nudges run normally; the covered-date set is empty until the start
  instant passes, and there is no background sweep — containment at
  `t` is a pure read (the `reminders.rs:1446` no-stored-arm-state
  posture preserved). Every reader that changes from a date
  comparison to span containment, with `file:line` at this branch's
  base:
  1. `habit.rs:700-708` — `pause_covers_window` itself (the
     predicate's home; signature `(kind, window, span, calendar)`);
  2. `habit.rs:975` — `streak`'s covered arm;
  3. `habit.rs:1419` — the quota/horizon walk's covered arm;
  4. `habit.rs:1473` — `best_streak`'s covered arm;
  5. `habit.rs:2247` — `hf1_reference_walk` (the proptest reference
     walk; mirrors the production law);
  6. `reminders.rs:1448` — the tracker-nudge eligibility gate
     (`until >= today` → containment at `now`: a *scheduled* pause
     keeps nudges firing until the start instant — "I still need
     nudges this week" — and they disarm automatically the moment
     the span begins; no sweep);
  7. `recur.rs:1021-1045` — `next_live_after` (the resume jump at
     `:1041` becomes "the first member date whose whole member-day
     is not contained, computed from the span");
  8. `recur.rs:2373-2374` — the mint walk's skip/jump (a member date
     inside `[span_from_date, span_through_date]` is not minted;
     members before a *scheduled* start mint normally);
  9. `command.rs:1649` — the completion live-member law (via
     `next_live_after`, same rewrite);
  10. `presentation.rs:8307` — the habit row's `paused` bit
      (`until >= today` → containment at `now`, plus the new
      *scheduled* posture when `now < from`, D22);
  11. `presentation.rs:2327-2338` — `recur_badge_label`'s
      `today <= pause` chip gate (same rewrite; the chip's wording
      gains the scheduled form, D22);
  12. `presentation.rs:1966/1991` — `RecurBadge.paused_until`'s
      model field (carries the span or the derived posture);
  13. `models.rs:1006-1016` — the habit paused badge label;
  14. `models.rs:1139-1142` — the row model's `paused_until` string;
  15. `models.rs:3095-3104` — the recur chip's `today <= pause`
      gate.
  The streak walk's monotone-termination law (`habit.rs:919-930`)
  survives: the covered set is a contiguous date range, so the
  descending walk still stops at its first covered window — with a
  scheduled pause, today is simply live like any unpaused day and
  the walk runs today's rules.
- **D19 — Pause commands: adapter-resolved span, one verb per
  family, no backdating.** `PauseHabit { habit, pause:
  Option<PlannedPause> }` and `PauseSeries { head, pause:
  Option<PlannedPause> }` with `PlannedPause { from: DateTime<Utc>,
  until: DateTime<Utc> }`. The **adapter resolves both instants**
  (the picker's local dates through the UI's calendar: `from` =
  day-start of the picked start date — default **today**, which the
  whole-window grain makes identical to "now"; `until` = day-start
  of the day after the picked through-date, the D4 resolution) —
  the same caller-supplies-instants law as `LogTime`/`AdjustTimeEntry`;
  the **engine derives the through-date leg** from the span at every
  write with its own calendar (the walker-local date rule of D18) so
  the legacy wire key and the badge's "through" half stay true.
  Validation, typed and ordered before the no-op check (the P-7
  law): `until > from` (`InvalidPauseSpan` — the `ClosedSpan`
  posture), `from`'s first covered date **not before today** on the
  engine's calendar (`PauseStartInThePast` — the operator's
  no-backdating ruling, date-granular: the default today passes,
  yesterday refuses). **Editing law**: one verb mints, edits and
  clears. A *scheduled* pause's start may move freely (any `from` ≥
  today — it never covered anything, so no stats effect). An *active*
  pause's start cannot be backdated (the same refusal); moving an
  active pause's start to today/future legitimately converts it into
  a scheduled one and instantly un-covers the windows the span had
  been covering — **stats are derived, never attributed** (all pause
  effects re-derive at read from the current span; the walks consult
  it live), so nothing historical is rewritten by an edit and a
  newly-covered or newly-uncovered window re-derives on the next
  read — the same derive-at-read behaviour editing the scalar has
  today, now stated as the law (this answers #1524's original
  attribution question under the containment model; the typed
  pause-event attribution family stays with F-1/#1519). The **end is
  extendable while active** (the vacation runs long): the same
  command with a later `until`; newly-inside windows re-derive as
  covered (misses dissolve, streaks heal). **Cancel vs resume are
  one leg**: `pause: None` clears the triple — for an active pause
  the copy reads "resume", for a scheduled one "cancel"; the stored
  effect is identical. The no-op law: a mask equal to the stored
  span plans zero actions. Serde: the `until: Option<NaiveDate>` leg
  is REPLACED by `pause` (`#[serde(default)]` — old payloads decode
  on new builds with the leg ignored and `pause = None`; a legacy
  journaled pause therefore restores pause-less, and its recorded
  `NotUndoable` reason still refuses undo on new builds — no journal
  remap; new payloads on old builds do not decode, the standing
  no-downgrade posture). `messages.rs:504-519`'s `AdjustTimeEntry`
  law is untouched by this.
- **D20 — Fold rule for the pause triple.** The triple mints
  atomically under **one** clock leg (`clocks.paused_until`) — never
  two: the fields only ever move together (every edit rewrites the
  whole span; no consumer edits a leg alone), so a second clock
  would rank fields that have no independent writers. The habits fold
  adopts span + through-date together under the existing
  `(clock, by)` duel at `merge.rs:1401/1427/1449`; the rule JSON
  carries both keys inside the one `recur` field folded by
  `clocks.recur`. **Extend-vs-cancel across two devices**: the newer
  write wins wholesale — A extends at t2, B cancels at t3 > t2 ⇒ the
  pause ends (B's clear stands); reversed clocks ⇒ A's extension
  stands; two concurrent edits ⇒ the newer span replaces the older
  whole. Deterministic, convergent, and the same keyed-leg LWW every
  habit field already rides; the audit's F-7 watch (whole-row loss
  versus *other* fields' edits) is unchanged by this round. **Old
  readers see a scheduled pause as an active one** (its legacy
  through-date is future — the date-key law excuses members from
  now), which is the mixed-fleet window's known cost, self-healing
  at upgrade; new builds contain correctly.
- **D21 — Timezone / DST, the one rule.** The picker renders local
  dates; the **writing device resolves both instants once, at write
  time, on its own calendar** (`days.rs:19` — day-start arithmetic
  is transition-aware, so a span written across a DST gap is exact);
  the instants are then frozen facts that never re-resolve. Another
  device converts the same instants for display and projects the
  span onto *its* calendar for the walks (D18) — the covered-date
  set can differ by a day only when two devices' offsets disagree
  around the boundary, the same convergence property every date-space
  consumer here already has. "End of Sunday" is resolved **where the
  pause is written** and does not move afterwards.
- **D22 — The scheduled badge (decided; shown on the sheet).** A
  scheduled pause renders a badge — a scheduled pause is a real
  commitment and recognition-over-recall demands it be visible
  before it fires (a future-only-in-storage pause would ambush the
  user). Wording distinguishes the postures: *active* =
  "paused since Dec 10 · through Dec 24" (ruled Q2-A), *scheduled* =
  "pauses Dec 20 · through Dec 27". Display-only; renders on kiosk
  (D-P13).
- **D23 — CLI: both pause verbs gain `--from <date>`, default
  today.** `habits pause <habit> --until <date> [--from <date>]`
  (`crates/taskboard-app/src/commands/habits.rs:154-158/258/350+`)
  and `repeat --pause <task> <date> [--from <date>]`
  (`repeat.rs:45-51/148-155`) resolve the same adapter-side span
  (today's default = the ruled default), validate through the same
  engine refusals, and the receipts grow the span fields
  (`HabitPauseReceipt` — device-local shape, free to change). The
  list phrases (`repeat.rs:415`, `habits.rs:1287`) render the
  scheduled/active wording per D22.
- **D24 — Backfill, migration, wire: unchanged — confirmed.** The
  amendment touches no column (D2's `pause_from`/`pause_until`
  instants + the kept `paused_until` already store exactly the
  user-settable span), no wire key (D12's `pause_span` default-absent
  beside the legacy date key), and no backfill rule (D6 verbatim:
  start = the pause write clock, end = midnight after the stored
  date; a backfilled span reads as an *active* pause whose pre-start
  windows are live — the containment model's one behaviour delta,
  already accepted with ruling 3). The scheduled pause adds no
  stored state: "scheduled" is `now < span.from`, a read, not a
  field.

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
| 1 | D1–D3, D6 (backfill), D7's storage half, D8's struct half, D14–D17, D24 | `feat/storage-time-shapes-migration-b` | `taskboard-storage-sqlite` (migration 0033/0034, codecs, `.sqlx` regen, connect/schema/roundtrip/suite tests) + `taskboard-domain` row shapes (`tracking.rs`, `habit_time.rs`, `reflection.rs`, `habit.rs`, `recur.rs`) with the minimal consumer patches that keep the workspace building (reflection stats/derivation + the interim reflection mint; folds, planners' semantics, wire records untouched). Non-goals: no new command, no wire-record change, no UI, no CLI | n/a — no surface delta (the UX plan §1 invisibility ledger) | **YES — persisted-data migration** | L |
| 2 | D7's command half, D8's planner law, D9–D11, D18–D19 (commands + containment readers), D20's undo law | `feat/engine-reopen-reflection-pause` | `taskboard-domain`: `ReopenTimeEntry` / `ReopenHabitTimeEntry`, `PreImage::HabitTimeEntry`, the close-end fence retirement + `TrackingSurface` re-wording, ADR 0017 amendment, `RecordReflection` payload reshape, **the pause command reshape** (`PlannedPause`, the validation laws, the engine's through-date derivation), **the containment rewrite of every D18 reader** (habit walks, nudge gate, recur walks, the live-member law) with their proptests, **the pause undo reclassification** (PreImage restore; the HabitPolicy fence loses the pause arm). Non-goals: no wire change, no storage change, no UI | US-3/S1–S6's command rows, US-4, US-5, US-6 | no | L |
| 3 | D8's planner stamps, D12–D13, D20 | `feat/wire-time-stamps-pause-span` | `taskboard-domain`: the stamps + span on the wire records (encode/decode), the per-field folds, the fold proptests + two-device walks (incl. the pause-triple adoption and the extend-vs-cancel walk). Non-goals: no UI, no CLI, no migration change, no command semantics (the pause mint is chunk 2's) | US-1/S5's sync leg; the UX plan's §8 fold-test row | **YES — wire format** | L |
| 4 | UX plan US-1…US-6, W-1…W-8; R-1…R-8's census rows; D14, D22's badge, D23's CLI | `feat/ui-entry-reopen-pause-since` | `taskboard-ui-slint` (overlay control + seam + `ActionId::TaskTrackEntryReopen` + `seam_inventory.rs`, the pause picker's start control, the scheduled/active badge legs, journeys, goldens-zero note, census slice) + `taskboard-app` (the `track reopen` twin, the pause verbs' `--from`, CLI tests). Non-goals: no domain/storage/wire changes | US-1/S1–S6, US-2/S1–S2, US-3/S1–S3, US-4/S2, US-5/S1–S5, US-6/S1–S4 | no | L |

**Dependency graph**: 1 → {2, 3} (2 and 3 are order-independent of
each other — 2 owns commands/readers, 3 owns wire records/folds;
disjoint files except disjoint `command.rs` regions; both need 1's
row shapes) → 4 (needs 2's commands and 3's wire keys). Chunk 1 must
land (operator merge — hold) before 2/3 branch; 4 waits for both.
Default dispatch order: 1; then 2 and 3 (parallel, ≥3 minutes
staggered per the resource law); then 4.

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

- **Covers**: §0 D1–D3, D6 (backfill; D24 confirms it unchanged), D7's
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

1. Read AGENTS.md, then .artifacts/plans/2026-12-14-time-storage-unification-plan.md (§0 decisions D1-D3, D6, D7's storage half, D8's struct half, D14-D17, D24, §0b, §2 — normative) and .artifacts/plans/2026-12-14-time-storage-unification-ux-plan.md §1 (the invisibility ledger), plus .artifacts/reports/2026-12-14-persisted-time-field-inventory-report.md (the field map) and docs/adr/0005-sqlite-local-persistence.org (immutable migrations; sqlx-prepare workflow).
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

## 3. Chunk 2 — Engine: reopen, reflection, and the scheduled pause (`feat/engine-reopen-reflection-pause`)

- **Covers**: §0 D7's command half, D8's planner law, D9–D11,
  D18–D19 (the pause commands and every containment reader), D20's
  undo law. Files: `crates/taskboard-domain/src/messages.rs` (the
  two reopen commands; the `RecordReflection` reshape; the
  `PauseHabit`/`PauseSeries` reshape to `PlannedPause`), `command.rs`
  (the reopen arms near the tracking family; the reflection arms
  `:3891-4010`; the close-all reuse `:3011-3014`; the pause arms
  `:3839-3870`/`:4042-4065` — validation, through-date derivation,
  no-op law; the live-member law `:1649`), `habit.rs` (the
  containment predicate + the four walk readers `:975/:1419/:1473/
  :2247`), `reminders.rs` (the nudge gate `:1448` — the ONLY
  reminders.rs touch, the gate body), `recur.rs` (`next_live_after`
  `:1021-1045`, the mint walk `:2373-2374`), `journal.rs`
  (`PreImage::HabitTimeEntry`), `undo.rs` (the fence arm `:778-786`
  → pre-images; the `:812-821` doc re-wording; the pause arms'
  reclassification out of `HabitPolicy`), `tracking.rs` /
  `habit_time.rs` (the reopen mint helpers if extracted),
  `docs/adr/0017-*.org` (the dated amendment note). Non-goals: no
  wire change, no storage change, no UI, no CLI, no fold change.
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
  - `pause_habit_mints_span_and_derived_through_date`: exact plan —
    the span stored verbatim, the through-date derived by the
    engine's calendar matching the picked day, one clock leg stamps
    the triple.
  - `pause_start_before_today_refused_typed` and
    `pause_end_before_start_refused_typed` and
    `pause_unchanged_span_is_the_noop`.
  - `pause_none_clears_the_triple` (cancel/resume) and the edit laws:
    `pause_extend_end_re_derives_coverage`,
    `pause_scheduled_start_moved_freely`,
    `pause_active_start_to_future_converts_to_scheduled`.
  - `undo_of_a_pause_restores_the_previous_posture`: pre-image
    restore of none/scheduled/active → the HabitPolicy arm is gone
    for pause verbs (typed match on the classification).
  - **The containment proptest family** (the D18 readers): a span
    strategy over dates/instant boundaries — whole-window grain
    (a window partially inside the span counts normally — the D-H5
    law pinned), the through-date boundary (until = day-start ⇒
    through = the previous day), scheduled-vs-active posture
    (`is_paused_at` over a probe grid), the nudge gate's
    disarm-while-active / arm-while-scheduled, the recur walk's
    skip/resume across scheduled and active spans, the streak walk's
    termination across a scheduled pause (today live ⇒ today's rules).
  - Journal round-trip: a journal containing the new commands and the
    new `PreImage::HabitTimeEntry` decodes; an old journal decodes
    unchanged; an old `PauseHabit { until }` payload decodes
    pause-less (D19's serde pin).
  - **Mutation boundary**: run
    `scripts/mutants-gate.sh --file crates/taskboard-domain/src/command.rs --re 'reopen|pause'`,
    the habit.rs predicate equivalent
    (`--file crates/taskboard-domain/src/habit.rs --re 'pause|contain'`),
    and the undo equivalent (the §13 pairing law: `--file` always
    with an unanchored `--re`); the no-op laws, the close-all reuse,
    and the containment boundaries are the kill targets.
- **Estimated diff**: ~450 domain + ~550 test + the ADR note.

**Prompt 2.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 2 of the time-storage unification dispatch ("engine: reopen, reflection, and the scheduled pause", branch feat/engine-reopen-reflection-pause) in the taskboard repo at /home/viktoria/nextcloud/viktoria/programming/taskboard (the anchor checkout — /home/viktoria/src/taskboard is STALE, never use it).

1. Read AGENTS.md, then .artifacts/plans/2026-12-14-time-storage-unification-plan.md (§0 D7's command half, D8, D9, D10, D11, D18-D24, §3 — normative) and .artifacts/plans/2026-12-14-time-storage-unification-ux-plan.md (US-3..US-6, §7, R-4..R-7).
2. Read the seams you extend: crates/taskboard-domain/src/messages.rs (the StateCommand enum around LogTime/AdjustTimeEntry at :480-520, RecordReflection, PauseHabit at :683, PauseSeries at :534), src/command.rs:2986-3130 (StartTracking/StopTracking — the close-all posture to reuse), :3267-3340 (AdjustTimeEntry/DeleteTimeEntry — the no-op laws), :3891-4010 (the reflection arms), :3839-3870 + :4042-4065 (the pause arms), :1649 (the live-member law), src/habit.rs:700-708 (pause_covers_window) + :975/:1419/:1473/:2247 (the walk readers), src/reminders.rs:1444-1452 (the nudge gate — the ONLY reminders.rs touch), src/recur.rs:1021-1045 + :2373-2374 (the walks), src/journal.rs:120-190 (PreImage), src/undo.rs:770-830 (the classifier arms), src/tracking.rs + src/habit_time.rs (the stamp helpers chunk 1 landed). Tests you must not break: the tracking/reflection command tests, the undo family tests, and the recurrence/streak proptests (their LAW changes only where D18 says — the whole-window grain is pinned, never weakened).
3. Run scripts/worktree-doctor.sh from /home/viktoria/nextcloud/viktoria/programming/taskboard first (nonzero exit: STOP and report), then create the worktree with git worktree add -b feat/engine-reopen-reflection-pause ../taskboard-WT-feat-engine-reopen-reflection-pause origin/main (never without -b, never on main).
4. Verify the precondition: chunk 1 (feat/storage-time-shapes-migration-b) has landed — origin/main contains its migration and the pause_span/stamp fields on the rows. If not, STOP and report instead of planning.
5. Write a detailed TDD-first plan at .artifacts/plans/<today>-engine-reopen-reflection-pause-plan.md: the exact command payloads and outcomes, the close-all reuse shape, the no-op/refusal law per arm (plan §0 D9/D19's allocation), the PreImage variants, the classifier changes (incl. the pause arms' move out of HabitPolicy), the containment predicate's exact signatures and where the day-calendar projection lives, the InvalidReviewWindow disposition (record whether it has another user), the ADR 0017 amendment text, and the test catalogue (§3's acceptance list is the floor — the containment proptest family especially). Deviations need a recorded reason.
6. Commit it as: docs(plan): chunk-2 engine plan for reopen, reflection, and the scheduled pause. Do not implement; do not push.
7. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding; list the issue numbers in your report.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 2.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 2 of the time-storage unification dispatch ("engine: reopen, reflection, and the scheduled pause", branch feat/engine-reopen-reflection-pause).

1. Read AGENTS.md, .artifacts/plans/2026-12-14-time-storage-unification-plan.md (§0, §3), .artifacts/plans/2026-12-14-time-storage-unification-ux-plan.md (US-3..US-6, §7), and the stage-1 plan (.artifacts/plans/*engine-reopen-reflection-pause*-plan.md) in the worktree ../taskboard-WT-feat-engine-reopen-reflection-pause (branch feat/engine-reopen-reflection-pause). Recreate the worktree on that branch if missing (worktree-doctor.sh from /home/viktoria/nextcloud/viktoria/programming/taskboard first; <branch>-v2 if the branch landed).
2. Implement exactly per the approved plan, TDD, every commit standalone. NO deliberately red commits (2026-12-13 operator ruling): tests and implementation land together in green commits; red-run evidence goes in the commit body. Hard rules: SPDX headers, #![forbid(unsafe_code)], no sleeps in tests, no text assertions, no quality ceilings, clock discipline (docs/testing_strategy.org §6.1-6.2) — the containment proptest fixtures come from the injected calendar and probe grid, never the wall clock; typed matches! refusals.
3. Every cargo invocation routes through scripts/memory-gate.sh <command>; never bare cargo; never --no-verify. Your gate: the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace (long-command discipline: background + polls, commit before waiting, defer on a contended lock — report the holder). The coverage trio never runs locally (2026-12-04 operator ruling: CI is the oracle).
4. Run the scoped mutants shards via scripts/mutants-gate.sh per §3's mutation-boundary list (--file with an unanchored --re, the two-mode law: --preflight routing for the long shard); kill survivors with boundary tests; never edit scripts/mutation-accepted.txt.
5. Do NOT touch the wire records (appdata.rs), the folds (merge.rs), storage, UI, or the census — chunk boundaries are hard; STOP and report if a build seems to force it.
6. No push, no PR — shipping is stage 3's task. Never push to or merge main.
7. Backlog issues: open/comment on `backlog:` GitHub issues autonomously for any out-of-scope finding; list the issue numbers in your report.

Report: per-gate results, the test list with red-run evidence, mutants results, any deviation from the plan and why.
```

**Prompt 2.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 2 of the time-storage unification dispatch (branch feat/engine-reopen-reflection-pause).

1. Read AGENTS.md, .artifacts/plans/2026-12-14-time-storage-unification-plan.md (§0, §3), the UX plan (US-3..US-6, §7, R-4..R-7), and the stage-1 plan; then review the full branch diff (git diff origin/main...HEAD) in ../taskboard-WT-feat-engine-reopen-reflection-pause. Begin by rebasing onto origin/main (fetch --prune; rebase; drop merged duplicates; push --force-with-lease only if history rewrote).
2. Functional focus (named traps from the origin): (a) the close-all law precedes the reopen stamp and closes BOTH families at one now (US-1/S4, R-5); (b) unknown-id no-op vs typed refusal exactly per the stage-1 plan's recorded allocation — and the idempotent already-open no-op; (c) the reopen stamps end=None with a FRESH end_stamp (never reuses the old one) and bumps updated_at; (d) the journal carries PreImage::TimeEntry / the new PreImage::HabitTimeEntry and undo restores values AND stamps exactly; (e) the fence arm at undo.rs:778-786 is gone and start/stop refusals remain with the re-worded reason variant untouched (serde stability); (f) the reflection payload legs are removed, the mint stamps at=now, an old-shaped payload still decodes, and InvalidReviewWindow's disposition matches the stage-1 decision; (g) the pause triple (span + derived through-date) mints under ONE clock leg, the engine derives the through-date (never the adapter), and the validation laws are ordered validate-then-no-op (P-7): until > from, from's first covered date not before today; (h) the containment predicate preserves the whole-window grain (D-H5) — a partially covered window counts normally — and the boundary rule (until at a day-start means the previous day is the through-date) is proptest-pinned at the DST-gap fixtures; (i) every D18 reader is rewritten (walks, nudge gate, recur walks, live-member law) and the scheduled posture keeps nudges armed and windows counting until the start instant; (j) the pause undo restores none/scheduled/active postures exactly via pre-images and the HabitPolicy fence keeps only the convert composites; (k) an old PauseHabit payload decodes pause-less and still refuses undo with its recorded reason; (l) no wire/storage/UI/CLI changes leaked in; (m) no test asserts text or sleeps.
3. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation; (c) a single level of abstraction per function body: a function either orchestrates named operations or works in primitive data, never mixes. Findings are fixed on the branch like any other finding.
4. Re-run the gate yourself (pre-commit hooks + scripts/run-quality-gates.sh cargo nextest run --workspace, long-command discipline). Any failure is a finding.
5. Fix every issue directly on the branch (amend/reword — no duplicate-subject fixups).
6. Ship: push the branch, open the PR to main with gh, report the URL. Do NOT watch CI — the dispatcher owns gh pr checks. main is protected: never merge.
7. Backlog issues: open/comment on `backlog:` GitHub issues autonomously; list the issue numbers in your report. Report the shifted mutation-accepted pins (plan §0 D14's chunk-2 list) for the operator — never edit the file.
8. Teardown: from the project root, git -C /home/viktoria/nextcloud/viktoria/programming/taskboard worktree remove --force ../taskboard-WT-feat-engine-reopen-reflection-pause (confirm via git worktree list). A resuming round starts feat/engine-reopen-reflection-pause-v2.

Report: verdict, findings (functional + mandate), what you fixed, the shifted-pins list, PR URL, worktree-removed confirmation. Never merge; never touch main.
```

## 4. Chunk 3 — Wire stamps + pause-span carriage and folds (`feat/wire-time-stamps-pause-span`) — MERGE HOLD

- **Covers**: §0 D8's planner stamps, D12–D13, D20 (the fold law).
  Files: `crates/taskboard-domain/src/command.rs` (the
  tracking/habit-time planners grow the stamp writes: `LogTime`
  `:2920+`'s family, the start/stop/adjust arms — and the pause arms
  ride chunk 2's spans here only insofar as the wire encode must
  serialize them), `appdata.rs` (the wire keys:
  `TimeEntryRecord::Entry` `:806-819`, `HabitTimeRecord::Entry`
  `:2603-2613`, `HabitRecord::Live` `:1004-1006`/`:1099`/`:1201`;
  the encode `time_entries_for_lane` `:2530-2563` + the habit-time
  twin `:2780+`), `merge.rs` (the per-field folds `:1182-1258`,
  `:1284+` + the shared duel helper + the habits fold's
  pause-triple adoption `:1401/:1427/:1449`), `push.rs` if the lane
  plumbing needs the stamp passthrough. Non-goals: no migration
  change, no UI, no CLI, no new command, no command semantics (the
  pause command reshape and the containment readers are chunk 2's).
- **Acceptance**:
  - The fold proptests (D13's walks): start-adjust vs stop, reopen
    vs stop (both clock orders each), pause vs edit, and the D20
    pause-vs-pause walk (extend vs cancel, both clock orders) —
    per-field convergence for new↔new; the old-format equivalence
    property (a stamp-less document folds identically to the
    pre-round fold — a characterization proptest against the old
    fold's semantics); the `updated_at == max(stamp clocks)` law.
  - `pause_triple_adopts_together_or_not_at_all`: the habits fold's
    span + through-date adoption under the one clock leg (a partial
    pair never lands; D20).
  - `pause_vs_edit_whole_row_law_unchanged`: the documented loss
    pinned as today's behaviour (the winner is deterministic).
  - Wire decode: absent stamps → synthesized effective stamps; the
    habit record's legacy date key alone decodes to the through-date
    posture; both keys together decode consistently; unknown keys
    never demote (the existing Verbatim posture tests stay green).
  - Wire round-trips: a stamped row's document form round-trips; a
    spanned habit/rule round-trips (the rule JSON's new key inside
    the existing field);
    `taskboard-sync-files` proptest regressions and
    `taskboard-domain/proptest-regressions/appdata.txt` gain only
    genuinely discovered cases.
  - **Mutation boundary**:
    `scripts/mutants-gate.sh --file crates/taskboard-domain/src/merge.rs --re 'stamp|duel|pause'`
    plus the appdata encode/decode equivalent.
- **Estimated diff**: ~300 domain + ~450 test.

**Prompt 3.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 3 of the time-storage unification dispatch ("wire stamps + pause-span carriage and folds", branch feat/wire-time-stamps-pause-span) in the taskboard repo at /home/viktoria/nextcloud/viktoria/programming/taskboard (the anchor checkout — /home/viktoria/src/taskboard is STALE, never use it).

1. Read AGENTS.md, then .artifacts/plans/2026-12-14-time-storage-unification-plan.md (§0 D8's planner stamps, D12, D13, D20, the compatibility window, §4 — normative) and the UX plan (R-5, R-6, §8's fold-test row).
2. Read the seams you extend: crates/taskboard-domain/src/command.rs (the tracking planners at :2920-3360 — the stamp writes; the pause arms are chunk 2's, do not touch their semantics), src/appdata.rs:806-819, :1004-1006, :1097-1137, :1201, :2530-2563, :2603-2613 (the wire records + encode), src/merge.rs:1182-1330, :1382-1500 (the folds), src/push.rs if the lane plumbing needs the passthrough. Tests you must not break: the fold tests, the wire round-trips, and chunk 2's containment proptests (already on main if chunk 2 landed first — their law is not yours to change).
3. Run scripts/worktree-doctor.sh from /home/viktoria/nextcloud/viktoria/programming/taskboard first (nonzero exit: STOP and report), then create the worktree with git worktree add -b feat/wire-time-stamps-pause-span ../taskboard-WT-feat-wire-time-stamps-pause-span origin/main (never without -b, never on main).
4. Verify the precondition: chunk 1 has landed (the pause_span fields and stamps exist on the rows). Chunk 2 landing is NOT required (disjoint; the wire carries whatever span state exists — a document without spans is the pre-chunk-2 normal); record whether it landed for the dispatch order.
5. Write a detailed TDD-first plan at .artifacts/plans/<today>-wire-stamps-pause-span-plan.md: the exact wire key names and encode/decode shapes, the shared duel-helper design (plan §0 D15's single-source law), the fold adoption law for the pause triple (one clock leg, all-or-none), and the full proptest catalogue (D13's walks + D20's extend-vs-cancel are the floor). Deviations need a recorded reason.
6. Commit it as: docs(plan): chunk-3 wire + folds plan for stamps and pause spans. Do not implement; do not push.
7. Backlog issues: open/comment on `backlog:` GitHub issues autonomously; list the issue numbers in your report.

Report: plan path, decisions, risks, estimated diff size.
```

**Prompt 3.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 3 of the time-storage unification dispatch ("wire stamps + pause-span carriage and folds", branch feat/wire-time-stamps-pause-span).

1. Read AGENTS.md, .artifacts/plans/2026-12-14-time-storage-unification-plan.md (§0, §4), and the stage-1 plan (.artifacts/plans/*wire-stamps-pause-span*-plan.md) in the worktree ../taskboard-WT-feat-wire-time-stamps-pause-span (branch feat/wire-time-stamps-pause-span). Recreate the worktree on that branch if missing (worktree-doctor.sh from /home/viktoria/nextcloud/viktoria/programming/taskboard first; <branch>-v2 if the branch landed).
2. Implement exactly per the approved plan, TDD, every commit standalone. NO deliberately red commits (2026-12-13 operator ruling): tests and implementation land together in green commits; red-run evidence goes in the commit body. Hard rules: SPDX headers, #![forbid(unsafe_code)], no sleeps, no text assertions, no quality ceilings, clock discipline — proptest fixtures come from injected calendars and bounded strategies, never the wall clock (docs/testing_strategy.org §6.1-6.2).
3. Every cargo invocation routes through scripts/memory-gate.sh <command>; never bare cargo; never --no-verify. Your gate: the pre-commit hooks plus scripts/run-quality-gates.sh cargo nextest run --workspace (long-command discipline: background + polls, commit before waiting, defer on a contended lock — report the holder). The coverage trio never runs locally (2026-12-04 operator ruling: CI is the oracle).
4. Run the scoped mutants shards via scripts/mutants-gate.sh per §4's mutation-boundary list (--file with an unanchored --re; the two-mode law: --preflight for the long shard); kill survivors with boundary tests; never edit scripts/mutation-accepted.txt.
5. The pause COMMAND semantics (validation, through-date derivation, undo classification) and the containment readers are chunk 2's — if a test there fails because of your change, treat a bug in your change as equally likely as a bug in the test (AGENTS §5) and STOP if a boundary seems crossed.
6. Do NOT touch storage, UI, CLI, the census, or the command semantics. Chunk boundaries are hard; STOP and report if a build seems to force it.
7. No push, no PR — shipping is stage 3's task. Never push to or merge main.
8. Backlog issues: open/comment on `backlog:` GitHub issues autonomously; list the issue numbers in your report.

Report: per-gate results, the test list with red-run evidence, mutants results, any deviation from the plan and why.
```

**Prompt 3.3 (review):**

```text
You are the stage-3 REVIEW agent for chunk 3 of the time-storage unification dispatch (branch feat/wire-time-stamps-pause-span).

1. Read AGENTS.md, .artifacts/plans/2026-12-14-time-storage-unification-plan.md (§0, §4), and the stage-1 plan; then review the full branch diff (git diff origin/main...HEAD) in ../taskboard-WT-feat-wire-time-stamps-pause-span. Begin by rebasing onto origin/main (fetch --prune; rebase; drop merged duplicates; push --force-with-lease only if history rewrote).
2. Functional focus (named traps from the origin): (a) the per-field fold duels effective stamps (None synthesizes from updated_at/by — never epoch), adopt value AND stamp together, and updated_at lands at max(stamp clocks) (the legacy-clock law old readers depend on — plan D12); (b) an old-format document folds identically to the pre-round fold (the characterization proptest is the pin); (c) the pause triple adopts all-or-none under the ONE clock leg and the extend-vs-cancel walk resolves deterministically by clock order (D20) — a partial pair landing is a finding; (d) unknown wire keys never demote a row; the legacy paused_until date key still decodes alone (an old document's scheduled pause reads as an active through-date — the documented mixed-fleet cost, not a bug); (e) the encode always emits stamps (synthesized when None) and the legacy clock stays meaningful; (f) no storage/UI/CLI/migration/command-semantics changes leaked in; (g) the shared duel helper exists once (plan D15) — a second copy is a finding; (h) no test asserts text, sleeps, or pins wall-clock output.
3. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — a boundary violation is an SRP violation; (c) a single level of abstraction per function body: a function either orchestrates named operations or works in primitive data, never mixes. Findings are fixed on the branch like any other finding.
4. Re-run the gate yourself (pre-commit hooks + scripts/run-quality-gates.sh cargo nextest run --workspace, long-command discipline). Any failure is a finding.
5. Fix every issue directly on the branch (amend/reword — no duplicate-subject fixups).
6. Ship: push the branch, open the PR to main with gh, report the URL, and name the MERGE HOLD (wire format) in the PR body — the operator merges personally. Do NOT watch CI — the dispatcher owns gh pr checks. main is protected: never merge.
7. Backlog issues: open/comment on `backlog:` GitHub issues autonomously; list the issue numbers in your report. Report the shifted mutation-accepted pins (plan §0 D14's chunk-3 list) for the operator — never edit the file.
8. Teardown: from the project root, git -C /home/viktoria/nextcloud/viktoria/programming/taskboard worktree remove --force ../taskboard-WT-feat-wire-time-stamps-pause-span (confirm via git worktree list). A resuming round starts feat/wire-time-stamps-pause-span-v2.

Report: verdict, findings (functional + mandate), what you fixed, the shifted-pins list, PR URL, worktree-removed confirmation. Never merge; never touch main.
```

## 5. Chunk 4 — UI + CLI (`feat/ui-entry-reopen-pause-since`)

- **Covers**: the UX plan US-1…US-6, W-1…W-8, the census rows, D14,
  D22 (the scheduled/active badge legs), D23 (the CLI `--from`).
  Files: `crates/taskboard-ui-slint/ui/compositions/track-entries.slint`
  (the closed-row Reopen control, W-1's `reopen-clicked` — the ruled
  Q1-A posture), the habits/recur pause editor compositions (the
  picker's start field, default today, per the ruled Q3 + the sheet's
  ruled picker layout), `src/adapter/seams/tracking.rs`
  (`on_track_entry_reopen_clicked`), the pause seams (the commit
  routes `PlannedPause` — the adapter resolves both instants through
  `days.rs` helpers with the UI calendar), `src/adapter/interpret.rs`
  / `actions.rs` (`ActionId::TaskTrackEntryReopen`, slug
  `task.track-entry-reopen`), `src/adapter/seam_inventory.rs` (the
  new callback row — the gate's INVENTORY-MISS law), `src/models.rs`
  + `src/presentation.rs` (the row affordance flag; the badge legs —
  active "since · through", scheduled "pauses … · through …" per
  D22; the containment gates at `presentation.rs:8307`/`:2327`/
  `models.rs:3095` ride chunk 2's predicate), `src/router.rs` (the
  one-shot row target; the picker draft's start field),
  `tests/journeys/track_entry_reopen_journeys.rs` (new) + the pause
  journeys, `tests/journeys/golden_visuals.rs` (zero-cause
  verification only), `docs/ux-surface-census.org` (the slice:
  `task.track_entry_reopen` new row; `habit.pause`,
  `task.recur_pause`, `task.track_entries_open` cells amended);
  `crates/taskboard-app/src/commands/track.rs` + `habits.rs` +
  `repeat.rs` (the `track reopen` twin, the pause verbs' `--from`,
  the receipts' span fields, CLI tests). Non-goals: no domain/storage/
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
  - The picker journeys: default start today (a commit without
    touching the start field plans `from` = today's day-start);
    setting a future start plans the scheduled span; a past start
    date is unpayable in the picker (the field refuses/clamps per
    the stage-1 plan's recorded choice) AND the engine's typed
    refusal is the backstop (the adapter surfaces it as the typed
    notice, never a text assertion); editing/cancelling per US-6.
  - The badge journeys: active vs scheduled wording legs assert
    typed model fields (the posture enum/flags), never label text.
  - The CLI tests: reopen routes by family; unknown id typed error;
    `--from` plans the scheduled span and defaults to today; the
    scheduled posture renders in the list phrases as typed fields.
  - Goldens: zero changed, with the D14 cause recorded in the chunk
    report (the golden cells stay green).
  - The census slice landed; the backlog issue for habit-entry
    surfaces referenced from `habit_time_entry.reopen`'s row.
  - Kiosk: the overlay refusal unchanged (a journey asserts the
    existing gate still refuses — no new kiosk code); the pause
    display renders on kiosk per D-P13.
  - Stage 3 additionally carries the **UX completeness mandate**:
    re-run the gate; then execute the walkthrough protocol
    (docs/ux_planning.org §2.4) over every P1 story — the four
    questions per step with evidence, then the six-heuristic pass
    over the touched surfaces; BLOCKER/MAJOR findings fixed on the
    branch, MINOR findings become backlog issues.
- **Estimated diff**: ~350 UI + ~180 CLI + ~500 test/census.

**Prompt 4.1 (planning):**

```text
You are the stage-1 PLANNING agent for chunk 4 of the time-storage unification dispatch ("UI + CLI: entry reopen + pause since", branch feat/ui-entry-reopen-pause-since) in the taskboard repo at /home/viktoria/nextcloud/viktoria/programming/taskboard (the anchor checkout — /home/viktoria/src/taskboard is STALE, never use it).

1. Read AGENTS.md, then .artifacts/plans/2026-12-14-time-storage-unification-ux-plan.md (ALL sections normative — US-1..US-6, §4 journeys, §6 wiring W-1..W-8, §7, §8, R-1..R-8; ACCEPTED as amended 2026-12-14) and .artifacts/plans/2026-12-14-time-storage-unification-plan.md (§0 D19/D22/D23, §5). The operator's picks are RULED: Q1 = A (the row control), Q2 = A (the span badge), Q3 = AMENDED (the start is user-settable, default today; a past start date is the engine's typed refusal — record the picker's prevention choice: refuse-the-commit vs clamp-the-field), Q4 = A (close the runner, then reopen).
2. Read the seams you extend: crates/taskboard-ui-slint/ui/compositions/track-entries.slint (rows at :395-470, the delete control grammar), the pause editor composition(s) (the inline pause editor over habit/recur rows — the picker draft, router.rs's pause_draft pattern), src/adapter/seams/tracking.rs (the overlay seams at :65-115, :443) and the habit pause seams, src/actions.rs (the TaskTrackEntry* family at :534-546), src/adapter/seam_inventory.rs, src/models.rs + src/presentation.rs (the entries row fold; the badge derivations at presentation.rs:8307, :2327-2338, models.rs:1006-1016, :3095-3104 — they ride chunk 2's predicate), src/router.rs (the one-shot target pattern; the picker draft's new start field), crates/taskboard-app/src/commands/track.rs + habits.rs:154-158/350+ + repeat.rs:45-51 (the CLI verbs + receipts). Tests you must not break: the overlay journeys, the habit family journeys (the picker's cancel/refusal laws), the kiosk gate tests, golden_visuals cells.
3. Run scripts/worktree-doctor.sh from /home/viktoria/nextcloud/viktoria/programming/taskboard first (nonzero exit: STOP and report), then create the worktree with git worktree add -b feat/ui-entry-reopen-pause-since ../taskboard-WT-feat-ui-entry-reopen-pause-since origin/main (never without -b, never on main).
4. Verify the preconditions: chunks 1-3 landed (the commands, the span fields, the wire keys exist on main). If not, STOP and report.
5. Write a detailed TDD-first plan at .artifacts/plans/<today>-ui-entry-reopen-plan.md: the reopen control's placement and states (closed rows only), the seam/callback/inventory rows, the row-id resolution via the pushed mirror (the delete grammar), the picker's start field (default today; the ruled layout; the past-date prevention choice and its journey), the adapter's span resolution (both instants through the days.rs helpers with the UI calendar), the badge's active/scheduled legs (typed posture fields per D22), the CLI's --from and the receipts' span fields, the census diff, the journey catalogue (§8 of the UX plan is the floor — exact names), and the goldens-zero verification method. Deviations need a recorded reason.
6. Commit it as: docs(plan): chunk-4 UI/CLI plan for entry reopen + pause since. Do not implement; do not push.
7. Backlog issues: open/comment on `backlog:` GitHub issues autonomously; list the issue numbers in your report.

Report: plan path, decisions (the picker prevention choice especially), risks, estimated diff size.
```

**Prompt 4.2 (implementation):**

```text
You are the stage-2 IMPLEMENTATION agent for chunk 4 of the time-storage unification dispatch ("UI + CLI: entry reopen + pause since", branch feat/ui-entry-reopen-pause-since).

1. Read AGENTS.md, the UX journey plan (all of it), the implementation plan (§0 D19/D22/D23, §5), and the stage-1 plan (.artifacts/plans/*ui-entry-reopen*-plan.md) in the worktree ../taskboard-WT-feat-ui-entry-reopen-pause-since (branch feat/ui-entry-reopen-pause-since). Recreate the worktree on that branch if missing (worktree-doctor.sh from /home/viktoria/nextcloud/viktoria/programming/taskboard first; <branch>-v2 if the branch landed).
2. Implement exactly the wiring inventory rows your chunk claims (UX plan §6), embed journey-step tokens in test names (us1_s1_... etc.), TDD, every commit standalone. NO deliberately red commits (2026-12-13 operator ruling): tests and implementation land together in green commits; red-run evidence goes in the commit body. Hard rules: no sleeps, no text assertions (typed model facts only), no quality ceilings, clock discipline (docs/testing_strategy.org §6.1-6.2) — the picker's default start comes from the engine's injected calendar path, never the wall clock; kiosk renders the affordance absent via the existing gate (no new kiosk code).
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

1. Read AGENTS.md, the UX journey plan (all of it), the implementation plan (§0 D19/D22/D23, §5), and the stage-1 plan; then review the full branch diff (git diff origin/main...HEAD) in ../taskboard-WT-feat-ui-entry-reopen-pause-since. Begin by rebasing onto origin/main (fetch --prune; rebase; drop merged duplicates; push --force-with-lease only if history rewrote).
2. Functional focus (named traps from the origin): (a) the Reopen control renders ONLY on closed rows (open rows byte-identical to today — the golden-zero cause); (b) the row-id resolution follows the armed-delete grammar (the adapter holds the id; a refresh that drops the row disarms — the #1259 mirror law); (c) the seam is listed in seam_inventory.rs (the INVENTORY-MISS law); (d) the kiosk gate still refuses the overlay with zero new kiosk code; (e) the CLI resolves the id across both families and refuses unknown ids typed; (f) the badge's active leg reads the SPAN's from instant and the scheduled leg shows while now < from (typed posture fields, D22) — nothing new renders on unpaused rows; (g) the picker's default start is TODAY (untouched start field plans today's day-start), a past start is prevented per the stage-1 plan's recorded choice AND backed by the engine's typed refusal surfaced as a notice (never text-asserted); (h) the adapter resolves BOTH span instants through the days.rs helpers with the UI calendar — never hands the engine a date; (i) the CLI's --from defaults to today and plans the scheduled span; the receipts/list phrases carry typed span fields; (j) the census rows match the UX plan §9's slice; (k) no domain/storage/wire changes leaked in; (l) every UX-plan §6 Test cell resolves (the gate exits 0).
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

## 7. Operator decisions — RULED 2026-12-14, recorded

1. **Q1 (reopen entry point)** — RULED **A**: a control on the closed
   entry's own row in the entries overlay.
2. **Q2 (badge wording)** — RULED **A**: "paused since … · through …".
3. **Q3 (the pause start)** — RULED **AMENDED**: the start is
   user-settable (for scheduling — "next week I am going on
   vacation" — not for backdating); the default is always now/today.
   The scheduled pause's design is D18–D24.
4. **Q4 (reopen vs a running timer)** — RULED **A**: the runner
   closes at the same instant; the reopened entry becomes the one
   running timer.
5. **Dropping `reflection_entries.day` / `window_start` /
   `window_end`** — RULED **yes** (D7 stands).
6. **The UX journey plan** — RULED **ACCEPTED as amended** (the
   amendment stamp lives in the UX plan's Status).
7. **Q5 — RULED A (operator, 2026-12-14, recorded on #1524)**: the
   pause picker's start-control layout is the second, always-visible
   date field "Starts" beside "Through"; the collapsed "Schedule for
   later" toggle (B) is rejected, and the default start stays "now".
   Nothing is open. The amended sheet showed two
   labelled alternatives (a second always-visible date field, the
   recommended one, versus a collapsed "Schedule for later" toggle)
   with a one-line trade-off each. Nothing else is open: the new
   column names follow the house conventions, the migration numbering
   resolves mechanically (D1), the compatibility behaviour is fully
   determined by the additive-key law (D12), and the scheduled-pause
   semantics/commands/folds are settled in D18–D24.

## 8. Anchor verification record

Amended 2026-12-14: the D18 reader inventory's anchors were read
fresh in this worktree at `5defa55d8` — `habit.rs:700-708`
(`pause_covers_window`), `:975`, `:1419`, `:1473`, `:2247` (the walk
readers), `reminders.rs:1448` (the nudge gate; its no-stored-state
doc at `:1444-1447`), `recur.rs:1021-1045` (`next_live_after`), and
the UI gates `presentation.rs:8307`, `:2327-2338` (`recur_badge_label`),
`:1966/1991` (`RecurBadge`), `models.rs:1006-1016`, `:1139-1142`,
`:3095-3104` — all as cited. The CLI verbs: `habits pause --until`
at `habits.rs:154-158` (routing `:258`, the steps `:350+`, receipt
`:365`), `repeat --pause/--resume` at `repeat.rs:45-51` (routing
`:148-155`, the list phrase `:415`).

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
