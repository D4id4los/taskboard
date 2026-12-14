# Persisted time-like field inventory — taskboard @ `origin/main` `a9ca7622`

- **Date**: 2026-12-14
- **Kind**: backward-looking inventory (read-only audit; no code change)
- **Origin**: operator ruling 2026-12-14 on #1521 / #1522 — the end
  state is that all timing-related information is stored as
  timestamps (instants), and the remaining coarse-time debts are
  settled together in one DB schema update. This report answers "are
  the reflection entries the last such debt?"
- **Method**: a read-only pass over `origin/main`; every anchor below
  was read in the source at that commit. No claim rests on issue text.

## 0. Migration mechanics

- Migrations are embedded at build (`sqlx::migrate!("./migrations")`,
  `crates/taskboard-storage-sqlite/src/connect.rs:16`) and applied at
  `open()` before any access.
- Immutability: ADR 0005 (`docs/adr/0005-sqlite-local-persistence.org`)
  — sqlx checksums applied files; never edit a shipped migration; every
  change is a new additive file.
- Highest migration on `origin/main`: `0032_habit_events.sql`.
- `connect.rs` tests assert the applied count as a literal
  (`assert_eq!(applied, 32, ...)`, `connect.rs:211`) and
  `tests/suite/schema.rs` pins the schema shape — both must be bumped
  by any new migration.
- Precedent for a "load-then-remap" migration (data mints in Rust, not
  SQL): migration 0032's `habit_event_migration` marker table
  (`migrations/0032_habit_events.sql:686-688`).

**Numbering note (dispatcher):** the #1766 chunk 2 plan also names its
migration `0033` (`ck_board`, plus the #140 renames). Whichever lands
first takes the number; the other renumbers. See §7.

## 1. Findings of the granularity audit beyond F-4 / F-5

Source: `.artifacts/reports/2026-11-27-source-of-truth-granularity-audit.md`.

| # | Finding | Issue | Status on `origin/main` |
|---|---|---|---|
| F-1 | habit window-count rows aggregate days away + a day-overlay twin structure | #1519 (p1) / #1520 | **In flight, not done**: migration 0032 added `habit_event` + a one-shot remap, but `habit_log` / `habit_day_log` still exist and remain "the stats oracle" (0030 header, R-2) |
| F-2 | the skip mark rides the aggregate row's single LWW clock | #1520 | unfixed; rides F-1 |
| F-3 | absent-window correction inverse refused (D24 / D25) | #1520 | unfixed; dissolves with F-1 |
| F-4 | `TimeEntry` folds whole-row LWW over the span endpoints | #1521 | unfixed |
| F-5 | reflection window frozen at mint; the journaling instant is inexpressible | #1522 | unfixed |
| F-6 | no focus-mode marker on time entries | #1523 | issue only; additive later, no consumer yet |
| F-7 | habit pause stored as a scalar date deadline, no window attribution | #1524 | watch-list, explicitly deferred |

Anti-examples the audit says NOT to touch: task per-field `Clocks`
(`entities.rs`), reminder deliveries / dismissals (set-union rows),
derived `sync.pending_ops`, engine memory state, roaming-settings rows.

## 2. Inventory

### Class A — instants already

RFC-3339 `TEXT` via chrono `to_rfc3339()` (variable fractional digits;
never used in `ORDER BY` — `0001_init.sql:7-9`); domain
`DateTime<Utc>`; wire serde as an RFC-3339 string.

| Column (migration) | Rust field | Wire |
|---|---|---|
| `boards` / `stacks` / `labels` / `tasks` `.ck_*` (0001, 0002, 0005, 0007, 0010, 0012, 0019, 0020) | `BoardClocks` / `TaskClocks` `DateTime<Utc>` (`entities.rs:417-422`, `habit.rs:445-471`) | same JSON |
| `boards` / `stacks` / `labels` / `tasks` `.remote_seen` (0001) | `Option<DateTime<Utc>>` (`repo.rs:102`) | — (device-local merge stamp) |
| `outbox.queued_at` (0001) | `DateTime<Utc>` (`repo.rs:202`) | — |
| `sync_status.last_success` (0001 / 0006) | `Option<DateTime<Utc>>` | — |
| `sync_metadata.last_modified` (0001) | `DateTime<Utc>` of `ValidatorBundle` (`remote.rs:37`) — naming debt: the table name predates the domain's `ValidatorKey` (`repo.rs:205-206`) | — |
| `reminder_rules.created_at` / `.updated_at` (0004 / 0007) | `DateTime<Utc>` (`appdata.rs:491-492`) | RFC-3339 JSON |
| `reminder_deliveries.delivered_at` (0004) | `ReminderDelivery` occurrence / delivered `DateTime<Utc>` (`reminders.rs:554`) | map key `"<rule>|<rfc3339>"` (`appdata.rs:1644`) |
| `reminder_snoozes.rescheduled_to` (0004) | `DateTime<Utc>` | same |
| `reminder_dismissals.dismissed_at`, `.occurrence` (0009) | `DateTime<Utc>` (`reminders.rs:581`, `appdata.rs:738`) | key `rule|rfc3339` / `break:rule|rfc3339` (`appdata.rs:1683`) |
| `adhoc_alarms.fire_at`, `.created_at` (0008) | `DateTime<Utc>` | alarms text-form; no sidecar section (0008 header) |
| `time_entries.start` / `.end` / `.created_at` / `.updated_at` (0015) | `tracking.rs:49-56` | `TimeEntryRecord::Entry` (`appdata.rs:810-813`) |
| `break_rules.created_at` (0018) | `DateTime<Utc>` | `appdata.rs:1498-1499` |
| `command_journal.created_at` (0016) | `journal.rs:75` | device-local; rides the payload JSON |
| `habits.ck_*` (0017, 0027, 0028, 0029) | `HabitClocks` (`habit.rs:445-471`) | same JSON |
| `habit_log.clock` (0017) | `DateTime<Utc>` (`appdata.rs:1241`) | same |
| `habit_day_log.clock` (0030) | `DateTime<Utc>` | device-local, no lane |
| `habit_time_entries.start` / `.end` / `.created_at` / `.updated_at` (0031) | `habit_time.rs:52-59` | `appdata.rs:2605-2609` |
| `habit_event.at`, `.deleted_at` (0032) | `DateTime<Utc>` — written with `to_rfc3339_opts(SecondsFormat::Nanos, true)` (`repo.rs:1134`) while everything else uses the default `to_rfc3339()` — a precision inconsistency | — |
| `roaming_settings.clock` (0024) | `DateTime<Utc>` (`appdata.rs:2413`) | JSON |
| `reflection_entries.window_start` / `window_end` / `created_at` / `updated_at` (0022) | `reflection.rs:291-311` | none yet (device-local, roaming-ready) |

### Class D — an instant encoded differently

- **`reminder_rules.at_epoch_seconds INTEGER`** (0020; `repo.rs:229`,
  `791-793`) — the only persisted instant stored as epoch **seconds**;
  domain type `AtInstant(DateTime<Utc>)`, a whole-second newtype
  (`reminders.rs:197`); the wire sidecar already carries it as an
  RFC-3339 JSON `DateTime` under `at` (`appdata.rs:650`). Fix: migrate
  the column to RFC-3339 `TEXT`. SQLite migration only; wire already
  fine; **backfill lossless** (whole-second values round-trip exactly).
- Deck transport carries `last_modified: i64` epoch
  (`taskboard-sync-nextcloud/src/actor.rs:239`) but persists RFC-3339
  `TEXT` — transport-only, not a store divergence.
- `habit_event.at` nanosecond precision vs default precision elsewhere
  (see the class A table) — unify in the same change.

### Class B — coarse: date-only or a period bucket

| Field | Rust type | Stored format | What it means / what breaks | Fix needs |
|---|---|---|---|---|
| `habit_log.window_start` (0017) | `WindowStart(NaiveDate)` (`habit.rs:403`) | `TEXT "YYYY-MM-DD"` (`repo.rs:1222`) | **F-1**: week/month rows aggregate which-day away; attribution is frozen at log time; the LWW fold drops concurrent increments. Here a day is a truncation of instants that occurred, not the true fact. The wire `habit-log` section map key also carries the date (`appdata.rs:1238`). | migration + wire change; backfill **lossy** (synthesized events ride the row clock — 0032 Ruling A1; the true instants of week/month rows are unrecoverable) |
| `habit_day_log.day` (0030) | `NaiveDate` (`repo.rs:1008`) | `TEXT "YYYY-MM-DD"` | The F-1 "day twin": a second structure bolted on because the window row cannot answer day attribution. | retires with F-1; migration; device-local (no wire); no backfill |
| `reflection_entries.day` (0022) | `NaiveDate` | ISO date `TEXT` (`repo.rs:1328`) | A derived label of `window_start`; not an independent fact. | optional: derive instead of store; lossless |
| `reflection_entries.window_start` / `window_end` (0022) | `DateTime<Utc>` whose **value is the period floor frozen at mint** (`reflection.rs:291-301`) | RFC-3339 `TEXT` | **F-5 (#1522)**: the stored instants are bucket starts; the true journaling instant is inexpressible; the "reviewed" instant is wrong by up to a month. | migration only (no wire section exists yet); backfill `at = created_at` is a good approximation and lossless for never-edited rows, but an entry edited later has no recoverable original instant — it was never stored |
| `habits.paused_until` (0028) | `Option<NaiveDate>` (`habit.rs:563`) — "inclusive pause-through local date" | ISO date `TEXT`; wire `NaiveDate` (`appdata.rs:1006`) | **F-7 watch** (#1524). A day is close to the true fact ("paused through Sunday"). Naming debt: the column reads exclusive, the doc says inclusive. | promoting to an instant needs migration + wire, and a lossless backfill is **not possible** without a stored offset; recommended: keep the date, resolve at read |
| `tasks.recur` → `RecurRule.anchor: NaiveDate`, `.paused_until: Option<NaiveDate>` (`recur.rs:657`, `679`; column 0010) | `NaiveDate` inside serde JSON | JSON `TEXT` | Recurrence facts: the date IS the fact (a series anchored on a calendar day; ADR 0018 day-boundary roll). | no |
| `habit_event.window` (0032) | `Option<NaiveDate>` (`codec.rs:180`) | `TEXT "YYYY-MM-DD"` | Skip-intent provenance: which window the skip names. The date is the fact. | no |

### Class C — local wall-clock time, no offset

| Field | Rust type | Stored format | Assessment |
|---|---|---|---|
| `habits.anchor_time` (0017) | `Option<chrono::NaiveTime>` (`habit.rs:540`) | `TEXT "HH:MM:SS"` (`repo.rs:901`); wire `"HH:MM:SS"` (`appdata.rs:985`, `1002`) | The nudge resolves it against each device's `DayCalendar` at fire time, so the armed instant differs per device and offset change. Semantically a **recurring local time-of-day** — a wall-clock fact; a naive form may be its true nature. Promoting it needs migration + wire and cannot be backfilled losslessly (offset unknown). |
| `[preferences] day_start_time` (config file, not the DB) | `String` parsed to a local time (`crates/taskboard-app/src/config.rs:704-716`; consumed `days.rs:54`) | `"HH:MM:SS"` in `taskboard.toml` | Device-local day-boundary preference — a wall-clock fact by design (D-F6); the offset comes from the system. |

### Class E — not points in time (out of scope; listed for completeness)

- Durations: `tasks.effort INTEGER` seconds (0007);
  `reminder_rules.offset_seconds` (0004); `break_rules.threshold_seconds`
  (0018); `WorkThreshold` / `TimeDelta` (`tracking.rs:287`);
  `ReminderOffset` (`appdata.rs:633`).
- Recurrence: `RecurRule` family — `EveryDays`, `EveryWeeks`,
  `WeekdaySet`, `DayOfMonth`, `NthWeek`, `OccurrenceCount`, `RecurBound`
  (`recur.rs:116-652`).
- `habits.scheduled_days` (bit-flag JSON, 0029); `habits.anchor_day`
  (`Weekday | MonthDay`, `habit.rs:122`, 0027); `HabitTarget` quotas (0017).
- Settings knobs: `TickSecs`, `DueSoonDays`, `UpcomingDays`,
  `ReviewWindowDays`, `SnoozeMinutes`, `SnoozeSpans`,
  `AlarmSnoozeMinutes`, `TimerPresets` (`settings.rs:104-629`;
  `roaming_settings.value`); `taskboard.toml` `poll_interval_secs`,
  `http_*_timeout_secs`, `shutdown_timeout_secs`, `refresh_secs`.

## 3. Naming debts (name says one thing, content another)

1. `sync_metadata` table / `last_modified` column — stores the domain
   `ValidatorBundle`; the name predates `ValidatorKey` (`repo.rs:205-206`).
2. `habit_log.window_start` — "start" suggests an instant; the content is
   a date string. Same for the wire map key.
3. `habits.paused_until` and `RecurRule.paused_until` — "until" suggests
   an exclusive instant; the doc says an inclusive local date.
4. `reflection_entries.day` — a derived label, not an independent fact.
5. `tasks.duedate` — named "date", content is a full `DateTime<Utc>`
   instant.
6. `reminder_dismissals.occurrence` — an RFC-3339 instant riding a
   non-time-named column that is half of the primary key string.

## 4. Tests a bundled change must update

- `crates/taskboard-storage-sqlite/tests/roundtrip.rs` (the per-entity
  round-trip proptest; 33 time-related matches).
- `tests/suite/schema.rs` (schema-shape pin), `suite/reflection_storage.rs`,
  `suite/journal_storage.rs`, `suite/contract.rs`, `suite/corrupt_row_matrix.rs`.
- `src/connect.rs` tests: the literal `assert_eq!(applied, 32)` migration
  count and the per-migration upgrade tests (e.g.
  `migration_0022_upgrades_a_pre_reflection_database`, `connect.rs:267`) —
  a new migration needs its own upgrade test plus the count bump.
- Wire round-trips: the `taskboard-sync-files` proptest regressions
  (`board_fold.txt`, `document.txt`, `fold.txt`) and
  `taskboard-domain/proptest-regressions/appdata.txt`.

## 5. Verdict table

| Field | Migration / domain anchor | Rust type | Stored format | Class | Migration | Wire | Backfill |
|---|---|---|---|---|---|---|---|
| `reminder_rules.at_epoch_seconds` | 0020 / `AtInstant` (`reminders.rs:197`) | `DateTime<Utc>` newtype | INTEGER epoch seconds (the only one) | **D** | yes | no (wire already RFC-3339) | lossless |
| `habit_log.window_start` | 0017 / `WindowStart` (`habit.rs:403`) | `NaiveDate` | `YYYY-MM-DD`; wire key same | **B** (truncation) — F-1 | yes | yes | **lossy** |
| `habit_day_log.day` | 0030 | `NaiveDate` | `YYYY-MM-DD` | **B** (twin) — F-1 residue | yes (retire) | n/a | n/a |
| `reflection_entries.window_start` / `window_end` | 0022 / `reflection.rs:291` | `DateTime<Utc>` holding a bucket start | RFC-3339 | **B** (truncation) — F-5 | yes (add `at`) | no section yet | approx (`created_at`); edited rows unrecoverable |
| `reflection_entries.day` | 0022 | `NaiveDate` | ISO date | **B** (derived label) | optional | n/a | lossless |
| `habits.paused_until` | 0028 / `habit.rs:563` | `Option<NaiveDate>` | ISO date | **B** — F-7 watch | only if promoted | yes if promoted | **not lossless** |
| `habits.anchor_time` | 0017 / `habit.rs:540` | `Option<NaiveTime>` | `HH:MM:SS` | **C** (recurring local time) | if promoted | yes | **not lossless** |
| `habit_event.at` precision | 0032 / `repo.rs:1134` | `DateTime<Utc>` | RFC-3339 nanos vs default elsewhere | A (mixed precision) | no | no | n/a |
| `tasks.recur` (`anchor`, `paused_until`) | 0010 / `recur.rs:657`, `679` | `NaiveDate` in JSON | JSON | **E** (recurrence) | no | — | — |
| `habit_event.window` | 0032 / `codec.rs:180` | `Option<NaiveDate>` | `YYYY-MM-DD` | **E** (skip provenance) | no | — | — |
| `[preferences] day_start_time` | `config.rs:704`, `days.rs:54` | `String` → local time | `HH:MM:SS` in toml | **C** (by design) | no DB | no | n/a |
| all `ck_*` clocks, `queued_at`, `*_at`, `fire_at`, `start`, `end`, `delivered_at`, `dismissed_at`, `rescheduled_to`, `last_success`, `last_modified` | 0001–0032 | `DateTime<Utc>` | RFC-3339 `TEXT` | **A** | no | no | — |
| durations, weekday sets, anchors, quotas, intervals | various | integers / newtypes | INTEGER / JSON | **E** | no | — | — |

## 6. Bundled change vs optional polish

**Candidates for the single schema update:**

1. **F-5 (#1522)** — `reflection_entries` gains `at` (RFC-3339); the
   window is derived at read; backfill `at = created_at`. No wire
   section exists, so this is cheap now.
2. **F-4 (#1521)** — `time_entries` and `habit_time_entries` gain
   per-endpoint `start_stamp` / `end_stamp`; backfill both from
   `updated_at` (one cycle of reduced fold precision — lossy for edits
   already concurrent); reopening becomes expressible.
3. **Class D** — `reminder_rules.at_epoch_seconds` to RFC-3339 `TEXT`
   (lossless), and one stamp precision for `habit_event.at`.
4. **F-1 completion** — retire `habit_log` / `habit_day_log` in favour of
   `habit_event` (the stats-oracle flip, R-2). The largest item; its
   wire change (`habit-log` section) can ride the same format bump; the
   backfill is synthesis-at-row-clock (lossy; already ruled A1 on #1549).

**Optional polish:**

- `reflection_entries.day` → derived.
- `habits.paused_until` → instant (F-7 defers; a date may be the true
  fact).
- `habits.anchor_time` / `day_start_time` → offset-enriched (arguably
  correct as local wall-clock facts).
- Naming debts — renames need table rebuilds; `sync_metadata` is
  already scheduled with #140.

## 7. Answer to the operator's question, and the open points

F-4 and F-5 are **not** the last coarse-time debts. The remaining ones
are: the lone epoch-seconds instant (`reminder_rules.at_epoch_seconds`);
the habit aggregate rows (`habit_log.window_start` and their
`habit_day_log` twin — F-1, started by 0032 but the tables still stand);
the mixed stamp precision on `habit_event.at`; the inclusive-date
`paused_until`; the derived `reflection_entries.day`; and the local
wall-clock values `anchor_time` and `day_start_time`. Everything else
in the database is already an RFC-3339 instant.

Open points for the design stage (not settled by this report):

- O-1 Whether F-1 completion belongs in this bundle or stays with
  #1519 / #1520.
- O-2 Which class B / C fields are *truncations of instants* (convert)
  versus *wall-clock facts that are not a single instant* (a recurring
  09:00 local time, a "paused through Sunday" date, a recurrence anchor
  day): the latter cannot be converted to one timestamp without losing
  meaning, and no lossless backfill exists.
- O-3 Acceptance of the two lossy backfills (reflection `at` for edited
  rows; time-entry stamps from `updated_at`).
- O-4 One migration for everything, or one for #1766 + #140 and one for
  the timing work.
