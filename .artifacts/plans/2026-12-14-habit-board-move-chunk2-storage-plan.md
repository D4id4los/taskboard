# [Plan] Chunk 2 — Storage: habit board clock + the #140 renames (#1766)

- **Date**: 2026-12-15
- **Kind**: stage-1 implementation plan for chunk 2 of the #1766 habit
  target-board reassign dispatch (`feat/storage-habit-ck-board`,
  **MERGE HOLD**). Storage plus the minimum mechanical carriers of the
  two bundled #140 renames. Planning only; no code in this commit.
- **Origin**:
  `.artifacts/plans/2026-12-14-habit-target-board-reassign-plan.md`
  §0 D7 (binding) and §3 (this chunk; merge hold per the 2026-12-13
  operator ruling); issue #140 with the operator ruling of 2026-12-14
  recorded there ("bundle it now" — both renames ride this chunk's
  migration PR; the new table and port names are proposed in this plan
  for sign-off).
- **Facts that moved since the parent plan text** (all verified on this
  branch): (a) migration `0033_time_storage_unification.sql` landed via
  PR #1948 — the parent plan's "0033" becomes **0034**, and the
  applied-count literal in `connect.rs` is now 33 → becomes 34;
  (b) chunk 1 merged via PR #1941 — `HabitClocks.board` exists
  (`habit.rs:485-486`, serde-default epoch; `HabitClocks::all` stamps
  it, `habit.rs:512`) and storage carries the epoch placeholder
  (`repo.rs:1004-1008`) with the named debt test
  (`roundtrip.rs:3700`), which this chunk retires.
- **Status**: READY. Every anchor below re-verified on this worktree at
  `1ccf26625` (the commit the branch was cut from). See the anchor
  verification record at the end.

## 0. Scope and non-goals

`taskboard-storage-sqlite` plus the mechanical carriers the renames
force:

1. Migration **0034** (`0034_habit_board_clock.sql`): the `ck_board`
   clock column (parent D7) **and** the `sync_metadata` → `validators`
   table rename (#140) — one ledger entry, one file (D1).
2. The habits read/write seams for `ck_board` (encode/decode/upsert).
3. The rename's query + test + doc carriers, and the rewind-grammar
   teaching the rename forces (D4).
4. The port rename `TaskRepository` → **`StateRepository`** (proposed,
   D5) rippling through the domain trait, the contract helpers, the
   fake, the storage impl (struct renamed to match), the state crate's
   engine, and taskboard-app wiring.

**Non-goals** (unchanged from the dispatch plan §3, restated so the
boundary is not re-derived): no behaviour change beyond the column and
the two renames; no sync, no wire change, no UI, no CLI, no emitters;
the `#[allow(clippy::large_enum_variant)]` on the UI `DispatchOutcome`
is #1944 (the time-storage round's chunk 2) — do NOT touch it; no
`HabitRecord`/fold work (chunk 3); no census row (chunk 4). The
validator KEY grammar (free-form TEXT) needs no migration (issue #140's
audit fact; `codec.rs:470-474` cited there) — no key changes here.

## 1. Stage-1 decisions (binding for stage 2)

**D1 — Migration number and file.** The plan text's 0033 is taken:
`migrations/0033_time_storage_unification.sql` exists (PR #1948), so
this chunk ships **`migrations/0034_habit_board_clock.sql`** with
exactly two schema statements:

```sql
ALTER TABLE habits ADD COLUMN ck_board TEXT;
ALTER TABLE sync_metadata RENAME TO validators;
```

The file comment states: additive-only per ADR 0005 (new file, no
existing migration edited — `docs/adr/0005` "immutable once shipped");
the column is nullable and read through the epoch COALESCE exactly like
`ck_scheduled_days`/`ck_reminder` (`0028_habit_skip_pause.sql:7-8`,
`0029_habit_schedule_reminder.sql` are the shapes); the rename retires
the #140 name mismatch.

**D2 — No SQL backfill; the read-side default IS the backfill.** The
dispatch asks what the backfill writes: **nothing runs in SQL.** A
pre-0034 row's `ck_board` is NULL, and the load SELECT COALESCEs NULL
to the epoch text (`repo.rs` load SELECT, beside the
`ck_scheduled_days`/`ck_reminder` COALESCEs at `repo.rs:2227-2228`).
This is lossless by construction: NULL means "never written", and the
domain's semantic for never-written is exactly the epoch stamp
(`habit.rs:482` `epoch_clock`, the D3 leniency) that loses every board
duel — `COALESCE(ck_board, epoch)` ≡ backfilling the epoch into every
row then reading it directly, without materializing 33 versions of a
constant. Consequence: the migration carries **no UPDATE statement**,
so the whole-table-UPDATE `WHERE` discipline (Sonar
`DeleteOrUpdateWithoutWhereCheck`, hit by PR #1948) does not fire; the
file comment says so explicitly, citing 0033's `WHERE 1 = 1` precedent,
so a future editor adding a backfill knows the rule.

**D3 — The table rename is a plain `ALTER TABLE … RENAME TO`, not
copy-table-and-rename.** ADR 0005's "copy-table-and-rename" guidance
targets sqlite's limited ALTER; a pure name change is the one case
modern sqlite does natively and safely: rows are never rewritten, and
indexes/triggers/views follow the rename automatically. Verified: the
table is born in `0001_init.sql:96` (plain `CREATE TABLE sync_metadata`
— no IF NOT EXISTS), and the crate's migrations create **no** index,
trigger, or view on it, and nothing `REFERENCES sync_metadata` (grep
over `migrations/`: the only `CREATE INDEX` statements are
`tasks_by_stack` in 0001 and `idx_habit_event_habit_at` in 0032) — so
there is no follow-object to reason about at all. Three write/read
sites move: load `repo.rs:2077`, upsert `repo.rs:3841`, the
`ClearBoardContent` delete `repo.rs:4217`; one test corrupts the table
by name (`corrupt_row_matrix.rs:507`); doc comments name it
(`repo.rs:205-208` — the ValidatorRow doc that literally records the
mismatch and retires with it; `codec.rs:370,377`;
`persistence.rs:363,1004`).

**D4 — The rewind grammar learns the table-rename inverse (the way
0033 taught DROP COLUMN).** Today `parse_statement` classifies *any*
`ALTER TABLE … RENAME` as `Unstrippable` (`rewind.rs:211-213`). Left
that way, every upgrade fixture rewinding below 34 (all twelve call
sites: targets 33, 32, 21, 16, 15, 14, 8, 5×2, 4, 3, 2, 1) would need a
hand ExtraStrip renaming `validators` back to `sync_metadata` — the
#877 failure mode the derived-strip design exists to prevent. Teach the
grammar instead, in the same commit as the migration:

- New invertible class `Parsed::RenameTable { from, to }` matching
  `ALTER TABLE <from> RENAME TO <to>` (tokens 3 = RENAME, 4 = TO);
  derived inverse `ALTER TABLE {to} RENAME TO {from}` emitted by
  `mechanical_strips` in ledger order. Any other RENAME shape —
  `ALTER TABLE t RENAME COLUMN c TO n` and a bare RENAME without TO —
  stays `Parsed::Unstrippable` (recognized-benign, never a guess).
- **The 0006 interplay is the trap.** 0006 ends
  `ALTER TABLE sync_status_new RENAME TO sync_status`
  (`0006_multi_board_sync_status.sql`, plain `CREATE TABLE
  sync_status_new` at line 20 — no IF NOT EXISTS). Once the rename
  derives its inverse, the pre-0006 fixtures' strips end with the
  rebuilt table renamed BACK to `sync_status_new`, so
  `LEGACY_SYNC_STATUS_SINGLETON`'s first ExtraStrip —
  `DROP TABLE IF EXISTS sync_status` (`rewind.rs:54-57`) — misses it
  and the replayed 0006 `CREATE TABLE sync_status_new` fails on an
  existing table. The constant's first strip becomes
  `DROP TABLE IF EXISTS sync_status_new` (the rename inverse's
  residual; `IF EXISTS` keeps it a no-op for any future ledger where
  the inverse did not run), with its `why` updated.
- **Canary pin shift**: `rewind_table_covers_the_ledger`
  (`rewind.rs:422-484`) pins the unstrippable carriers exactly;
  0006's count drops `(6, 3)` → `(6, 2)` because its rename becomes
  invertible; 0034 adds **no** carrier (ADD COLUMN and RENAME TO are
  both invertible now); `(33, 8)` and the rest stand. One planned,
  cited edit. The classification tests move the
  `sync_status_new RENAME TO sync_status` case from
  `classifies_unstrippable_shapes` (`rewind.rs:350-352`) to
  `parses_the_invertible_shapes` (`rewind.rs:312-339`) and gain the
  `RENAME COLUMN` unstrippable case — the AGENTS §5 "never weaken"
  law is satisfied by relocation + a stricter new pin, recorded here
  as the reason.
- A fixture rewinding below 0034 now needs **zero** ExtraStrips for
  this migration: the derived strips restore `sync_metadata` before the
  replay, exactly the module's "adding a migration needs zero fixture
  edits" law (`rewind.rs:14-27`).

**D5 — The two proposed names (operator questions Q-1/Q-2; the plan is
executable with them as the default).**

- Table: **`validators`**. The entire surrounding vocabulary already
  says validator: `ValidatorKey`, `SyncValidators`,
  `PersistenceAction::UpsertValidators` (`persistence.rs:453`), the
  domain map `PersistedState.validators` (`persistence.rs:292`), and
  the storage row struct is literally named `ValidatorRow`
  (`repo.rs:209`). Rejected: `sync_validators` (keeps the `sync_`
  prefix the issue names as the mismatch's cause; the domain home is
  `state.validators`, not `state.sync_validators`), `validator_bundles`
  ("bundle" is prose, never a type).
- Port: **`StateRepository`** (from the dispatch's
  `StateRepository`/`PersistedStateRepository` pair). The port persists
  the whole `PersistedState` (`persistence.rs:29-57` — `load()` and
  `apply(Vec<PersistenceAction>)`), and "state" is the established
  sibling vocabulary (`SyncStateReader`, `persistence.rs:258`). 
  `PersistedStateRepository` is exact but heavy for the most-imported
  port name in the workspace. Rejected: keeping `TaskRepository`
  (the issue's whole point), `PersistenceRepository` (stutters on
  `PersistenceAction`).
- Mechanical carriers that follow the port name (all pure renames, no
  signature changes): the trait (`persistence.rs:29`), the re-export
  (`persistence.rs` via `domain lib.rs:154`), the contract helpers
  `assert_task_repository_contract_async`/`assert_task_repository_contract`
  → `assert_state_repository_contract*` (`test_support/contract.rs:31,514`),
  the fake's impl (`test_support/memory.rs:84`; the struct name
  `InMemoryRepository` is already neutral — no change), the storage
  impl and its concrete struct `SqliteTaskRepository` →
  `SqliteStateRepository` (`repo.rs` def/impl, `connect.rs:62,134,158`,
  `lib.rs:90`, `actor.rs:19,84`, `test_support.rs`, plus the test/bench
 /example files that name it), the state crate's `Arc<dyn
  TaskRepository>` sites (`state/src/actor.rs` — twelve; `lib.rs:14-15`
  docs), and taskboard-app (`bootstrap.rs:69,1514,3241,3283,3317` — the
  `FencedRepository` test impl included; `focus.rs` five `Arc<dyn …>`
  bindings; `ui.rs`, `test_support.rs`; tests `it_docker.rs`,
  `cli/cli_verbs.rs`, `core/repl.rs`, `core/bootstrap.rs`,
  `state/tests/proptest.rs` + the state suite files that name it).
  Doc comments that name the old trait (`domain lib.rs:14`,
  `test_support/mod.rs:3`, `state lib.rs:14-15`, `port.rs` module doc)
  update in the same commit.

**D6 — Old-build compatibility (the factual base for the hold note).**
A database migrated by THIS build cannot be opened by any older build:
sqlx-core 0.9.0's `validate_applied_migrations`
(`migrator.rs:359-378`) fails the open with
`MigrateError::VersionMissing(34)` for any applied version above the
binary's embedded ledger, and the crate's migrator
(`connect.rs:16`, `sqlx::migrate!("./migrations")`) does not opt into
`ignore_missing`. The failure is typed and early:
`OpenError::Migrate` (`error.rs:13-14`) → `BootError::Storage`
(`bootstrap.rs:331`) at boot, before any data is read. Two
consequences the hold note must state plainly:

1. **The rename adds no new compatibility class.** Every shipped
   migration since 0002 already refuses older binaries at open; a
   pre-0034 build cannot open a 0034 database whether or not a rename
   rode it. `ADD COLUMN` is invisible to old SELECTs, and the rename
   is invisible to old binaries because they never get past the
   ledger check. There is no mixed-fleet silent-misread path.
2. **Downgrade is one-way until re-upgraded**: a device that ran this
   build and then downgrades against the same database file refuses to
   boot (typed open error); the data is intact and the previous boot
   resumes by re-running the new build. That is the whole operator
   exposure.

**D7 — Mutation plan (taskboard-storage-sqlite is a `measure` lane).**
One bounded changed-lines pass, ≤ 30 minutes total, through
`scripts/mutants-gate.sh` with `--in-place --test-tool nextest
--test-workspace=false`, **no** `--jobs`, and every `--file` paired
with an unanchored `--re` (the §13 pairing law): two shards —

```sh
scripts/mutants-gate.sh -p taskboard-storage-sqlite --in-place \
  --test-tool nextest --test-workspace=false \
  --file crates/taskboard-storage-sqlite/src/rewind.rs --re 'rename'
scripts/mutants-gate.sh -p taskboard-storage-sqlite --in-place \
  --test-tool nextest --test-workspace=false \
  --file crates/taskboard-storage-sqlite/src/repo.rs --re 'ck_board'
```

New decision points and their boundary tests: the classifier's rename
arm (mutants flip the RENAME/TO token checks — caught by the
classification tests) and the inverse format (a from/to swap mutant —
caught by the new derivation pin, §3); the decode fallback epoch text
(a mutated constant — caught by the upgrade test's raw-row epoch
assertion and the round-trip). Surviving mutants are fixed with
boundary tests, never accepted here.

## 2. Edit sites (every one, forced by 0034 or the renames)

### `crates/taskboard-storage-sqlite/migrations/0034_habit_board_clock.sql` (new)

The two statements of D1 with the D2/D3 comment block. Nothing else —
no data statements.

### `crates/taskboard-storage-sqlite/src/repo.rs`

- `HabitRow` (`:840-870`): gain `ck_board: Option<String>`.
- `decode_habit` (`:984-1010`): the board clock decodes
  `row.ck_board.as_deref().unwrap_or("1970-01-01T00:00:00+00:00")`,
  replacing the compile carrier at `:1004-1008` (the twin shape of
  `ck_scheduled_days`/`ck_reminder` at `:994-1003`).
- Load SELECT (`:2216-2236`): add
  `COALESCE(ck_board, '1970-01-01T00:00:00+00:00') AS ck_board`
  beside the existing COALESCEs; `sync_metadata` → `validators` in the
  validator SELECT (`:2075-2081`).
- Habit upsert (`:3588-3645`): `ck_board` in the column list, the
  `excluded` join, and the bind (the `clocks.board` stamp; RFC 3339
  TEXT like every `ck_*`).
- Validator write/delete (`:3841`, `:4217`): table renamed.
- `ValidatorRow` doc (`:205-208`): rewritten — the recorded-mismatch
  note retires; the struct keeps its (already correct) name.
- The concrete struct rename `SqliteTaskRepository` →
  `SqliteStateRepository` (def + impl + doc).

### `crates/taskboard-storage-sqlite/src/connect.rs`

- `reopening_applies_no_new_migrations` (`:203-214`): the literal 33 →
  **34** and the comment's newest-migration note (0033 → 0034).
- `migration_0033_upgrades_a_pre_time_storage_database`
  (`:340-698`): both `assert_eq!(applied, 33)` (`:661`, `:695`) → 34;
  the test rewinds to 32 and now replays 0033 **and** 0034 — its raw
  habit INSERT names only pre-0033 columns, so the replayed 0034 adds
  `ck_board` NULL and nothing it asserts moves; add one line to its
  doc noting the replay spans both migrations.
- `migration_0017_upgrades_a_pre_habit_database` (`:700-791`): the
  chunk-1 debt pin (`:779-785`, the expected-clone epoch override)
  retires to full byte-equality
  (`assert_eq!(state.habits.habits[&habit.id], habit)` — the fixture
  carries `HabitClocks::all(ts(100))`, board included); comment
  updated.
- Struct name in the two `open` signatures/docs.

### `crates/taskboard-storage-sqlite/src/rewind.rs`

The D4 work: `Parsed::RenameTable`, `parse_statement`'s two rename
arms, `mechanical_strips`' inverse emission, the
`LEGACY_SYNC_STATUS_SINGLETON` first-strip amendment (`:54-57`), the
canary pin `(6, 3)` → `(6, 2)` + comment (`:467-483`), the
classification-test relocation, and the new derivation pin (§3).
`rewind_to` itself is untouched.

### `crates/taskboard-storage-sqlite/tests/suite/schema.rs`

`migration_0033_column_sets_are_pinned` (`:115-243`) → renamed
`migration_0034_column_sets_are_pinned` (recorded reason: the name
tracks the newest migration exactly like `connect.rs`'s count literal);
the habits set (`:180-210`) gains `ck_board`; new exact pins: the
`validators` set (`key`, `etag`, `last_modified`) and a
`sqlite_master` probe asserting `sync_metadata` is gone.

### `crates/taskboard-storage-sqlite/tests/roundtrip.rs`

- The placeholder helper `with_epoch_board_placeholder` (`:33-41`)
  **deleted**; all three call sites (`:3361`, `:3366`, `:3792`) assert
  full-row equality directly. Forced: the fixtures build habits with
  `HabitClocks::all(ts(stamp))` (board = ts(500)/ts(1000), verified at
  `:3243-3258`, `:3296`, `:3484`), so the epoch-expecting assertions
  go red the moment the column round-trips — the retirement is the
  column's own forced consequence, not a rewrite.
- The debt test (`:3690-3795`) renamed
  `pre_0027_habit_rows_decode_with_additive_defaults_and_the_board_stamp_round_trips`;
  it keeps the raw pre-0027 row's epoch-decode assertions (the
  additive-default law) and strengthens the post-field leg to
  byte-equal including a **non-epoch** board stamp. Nothing weakened.
- The two chunk-1 compile-carrier fixture comments (`:1875-1877`,
  `:2150-2152`) reworded to the plain statement (the column is real;
  `board: ts(0)` stays as the fixture's chosen stamp where the test's
  oracle does not read it).
- New tests per §3.

### `crates/taskboard-storage-sqlite/tests/suite/corrupt_row_matrix.rs`

`:507` the corrupting UPDATE names `validators` (the typed assertion
`PersistedTable::Validators` is unchanged).

### `crates/taskboard-storage-sqlite/src/codec.rs`

Doc comments `:370-377`: "the stored `sync_metadata.key` form" →
"the stored `validators.key` form".

### `crates/taskboard-domain` (the port rename carriers)

`persistence.rs:29` trait + doc; `lib.rs:14` doc, `lib.rs:154`
re-export; `test_support/mod.rs:3` doc;
`test_support/contract.rs:31,514` helper renames;
`test_support/memory.rs:84` impl; `persistence.rs:363` (`text_form`
doc) and `:1004` (test doc) sync-metadata mentions. No behaviour.

### `crates/taskboard-state` + `crates/taskboard-app` (the port rename carriers)

`state/src/actor.rs` twelve `Arc<dyn TaskRepository>`/import sites;
`state/src/lib.rs:14-15` docs; `app/src/bootstrap.rs:69,1514` + the
`FencedRepository` impl (`:3241,3283,3317`); `app/src/focus.rs` five
bindings; `app/src/ui.rs`, `app/src/test_support.rs`;
app tests `it_docker.rs`, `cli/cli_verbs.rs`, `core/repl.rs`,
`core/bootstrap.rs`; state tests `proptest.rs` and the suite files
that name the trait (`engine.rs`, `undo.rs`, `settings.rs`,
`reminders.rs`, `reminders_deadline.rs`, `journal_degraded.rs`,
`manifest_routing.rs`, `sqlite_smoke.rs`,
`tests/common/mod.rs`). All mechanical; `cargo clippy --workspace`
plus the suite is the net.

### `.sqlx/` (committed with the change — ADR 0005 offline law)

Exactly three cached queries name `sync_metadata` (the SELECT, the
INSERT … ON CONFLICT, the ClearBoardContent DELETE). After the query
edits AND the migration file land, run
`scripts/sqlx-prepare.sh` **under the memory gate** and commit
`.sqlx/` in the same commit as the queries that changed it; CI compiles
with `SQLX_OFFLINE=true` and runs `cargo sqlx prepare --check`.

## 3. Test catalogue (TDD; dispatch §3's acceptance list is the floor)

Layer rule: one behaviour, one test, lowest layer. Existing tests that
keep passing unchanged are the rename's behavioural proof (the
validator round-trip and contract suites now run over the renamed
table through the renamed port) — they are listed as guards, not
duplicated.

| Test (final name) | Layer | Pins |
|---|---|---|
| `habit_ck_board_round_trips` | `tests/roundtrip.rs` | a habit upserted with an anchored board stamp (`timestamp_opt`, single-read capture §6.1) reloads byte-equal through a close/reopen; the exact stamp survives |
| `upsert_habit_writes_ck_board` | `tests/roundtrip.rs` | apply `UpsertHabit` with a stamped board clock, raw `SELECT ck_board` read-back decodes to the instant (the write-path column join, lowest layer) |
| `migration_0034_upgrades_a_pre_board_clock_database` | `src/connect.rs` | rewind to 33 (no ExtraStrips — the grammar's proof), raw pre-0034 habit INSERT + a seeded `sync_metadata` validator row, then `open()`: the habit's board stamp decodes the epoch; the validator row reads through the port (row count preserved); `pragma_table_info` pins the habits set incl. `ck_board`; `sqlite_master` has `validators`, no `sync_metadata`; `applied == 34`; the reopen records no new row |
| `derivation_inverts_a_table_rename` | `src/rewind.rs` tests | `mechanical_strips(33)` equals exactly `["ALTER TABLE habits DROP COLUMN ck_board", "ALTER TABLE validators RENAME TO sync_metadata"]` newest-first — the inverse text and order pinned |
| `parses_the_invertible_shapes` (extended) | `src/rewind.rs` tests | `ALTER TABLE a RENAME TO b` → `RenameTable` |
| `classifies_unstrippable_shapes` (relocated case) | `src/rewind.rs` tests | `ALTER TABLE t RENAME COLUMN c TO n` and a bare RENAME → `Unstrippable`; the 0006 statement moves to the invertible test |
| `rewind_table_covers_the_ledger` (pin edit) | `src/rewind.rs` tests | `(6, 3)` → `(6, 2)`; 0034 absent from the carrier list |
| `migration_0034_column_sets_are_pinned` | `tests/suite/schema.rs` | the §2 schema.rs edits |
| `pre_0027_habit_rows_decode_with_additive_defaults_and_the_board_stamp_round_trips` | `tests/roundtrip.rs` | the retired debt test, strengthened |
| `entity_abort_validator_row_names_the_table_without_a_row_key` (guard) | `tests/suite/corrupt_row_matrix.rs` | keeps passing over the renamed table — typed `Validators` detail unchanged |
| `validators` round-trip + contract suites (guards) | `tests/roundtrip.rs`, `tests/suite/contract.rs`, domain contract | keep passing unchanged through the renamed table and renamed port |

Red-run evidence: every new/renamed test is written against the final
behaviour and lands green with its observed red run recorded in the
commit body (the 2026-12-13 operator ruling — no deliberately red
commits).

## 4. `scripts/mutation-accepted.txt` impact (report, never edit)

One pin's coordinates shift: line 265,
`crates/taskboard-storage-sqlite/src/rewind.rs:245:31: replace > with >= in mechanical_strips`
— the D4 edits sit at/above `mechanical_strips`, moving line 245.
Stage 2 must **never edit the file**; the shifted pin (old and new
coordinates) goes into the stage report and the dispatcher carries it.
No other storage pin exists in the file (checked: the 2026-12-15
section holds exactly one `taskboard-storage-sqlite` entry).

## 5. Commit structure (every commit standalone green; rebase-merge hygiene)

1. **`feat(storage): 0034 wires the habit board clock and renames sync_metadata to validators`**
   — the migration file, every repo.rs seam, connect.rs counts + the
   upgrade test, the rewind grammar + tests + pin, the schema pin,
   `corrupt_row_matrix.rs`, the codec/persistence doc mentions, the
   forced round-trip adaptations (helper deletion + retirement test),
   and the regenerated `.sqlx/`. These cannot be split: any subset is
   red (the queries must follow the rename in the same commit; the
   placeholder assertions go red with the column).
2. **`refactor(domain,state,app,storage): rename the persistence port TaskRepository to StateRepository (#140)`**
   — the pure mechanical rename of D5, one coherent sweep, no
   behaviour. Standalone green on top of commit 1.
3. (only if anything survives commit 1's forced sweep) **`test(storage): ...`**
   for pure test hygiene leftovers — no duplicate-subject fixups;
   amend instead.

Commit bodies carry: the red-run evidence (§3), the shifted
mutation pin (§4), and the operator-question status ("names per the
stage-1 plan's proposal; the merge is held for sign-off either way").

## 6. Operator questions (the merge hold carries the answers)

**Q-1 — table name**: `validators`? Recommendation: **yes** (D5's
rationale; the type vocabulary and the existing `ValidatorRow` name
already say it). Fallbacks if overruled: `sync_validators`, or keep
`sync_metadata` and retire only the port (the ruling bundled both —
overruling one name does not reopen the bundling).

**Q-2 — port name**: `StateRepository`? Recommendation: **yes**
(shortest name that says what the port persists — the whole
`PersistedState` — and matches the `SyncStateReader` sibling).
Fallbacks: `PersistedStateRepository` (exact, heavy); keeping
`TaskRepository` (rejected by the issue itself). The concrete struct
`SqliteStateRepository` and the contract-helper names follow the
ruling mechanically (not a separate question).

Neither question blocks dispatch: the plan is executable with the
proposed names, and the PR is held for the operator's sign-off on
exactly these two names plus the migration itself.

## 7. Stage-2 prompt (paste-ready)

```text
You are the stage-2 IMPLEMENTATION agent for chunk 2 of the #1766 habit board reassign dispatch ("storage + the #140 renames", branch feat/storage-habit-ck-board). This chunk carries a MERGE HOLD (persisted-data migration 0034 + table rename) — you implement; shipping is stage 3's task.

LONG-COMMAND DISCIPLINE (binding, verbatim): every cargo invocation routes through scripts/memory-gate.sh <command>; never bare cargo; never --no-verify on hooks. The full suite runs ONLY as scripts/run-quality-gates.sh cargo nextest run --workspace (background + short polls with useful work between polls; commit all landed work BEFORE any wait; if the lock is contended and no useful work remains, report "gate deferred: lock held by <holder>" and end the stage — the dispatcher runs the gate). The coverage trio NEVER runs locally — CI's Code Coverage job is the oracle; never the bare wrapper. Any command expected over ~5 minutes runs backgrounded; no sleep-loop pollers — kill every poller/waiter you started before finishing. A subagent is killed after ~600s without observable activity: commit early, commit often.

1. Read AGENTS.md, docs/adr/0005 (migration immutability), .artifacts/plans/2026-12-14-habit-target-board-reassign-plan.md (§0 D7, §3), issue #140 (gh issue view 140 --repo D4id4los/taskboard), and the stage-1 plan .artifacts/plans/2026-12-14-habit-board-move-chunk2-storage-plan.md — its §1 decisions and §2 edit-site list are binding — in the worktree /home/viktoria/nextcloud/viktoria/programming/taskboard-WT-feat-storage-habit-ck-board (branch feat/storage-habit-ck-board). Recreate the worktree on that branch if missing (scripts/worktree-doctor.sh from /home/viktoria/src/taskboard first; nonzero exit: STOP and report).

2. Implement exactly per the approved plan, TDD, every commit standalone (rebase-merge hygiene; subjects per the plan §5). NO deliberately red commits: tests and implementation land together in green commits; each red run observed before landing is recorded (command + failing assertion summary) in the green commit's body. Hard rules: additive-only migration (new file 0034, never edit an existing migration), nullable ck_board read through the epoch COALESCE (never NOT NULL DEFAULT on ALTER for a clock), no UPDATE in the migration (D2 — the COALESCE IS the backfill), the rewind grammar teaching + LEGACY_SYNC_STATUS_SINGLETON amendment + canary pin (6,3)->(6,2) land in the migration commit (plan D4), SPDX header MIT OR Apache-2.0, #![forbid(unsafe_code)] stays, no sleeps in tests, no text assertions (typed matches!/structural facts only), no quality ceilings. The port rename (plan D5) is a separate pure-mechanical commit.

3. After the query edits: run scripts/memory-gate.sh scripts/sqlx-prepare.sh and commit the regenerated .sqlx/ IN THE SAME COMMIT as the queries that changed it (ADR 0005 offline law; CI runs cargo sqlx prepare --check with SQLX_OFFLINE=true). Exactly three cached queries name sync_metadata today; they and any ck_board-touched query regenerate.

4. Mutation pass per plan §7/D7: the two bounded shards through scripts/mutants-gate.sh (--in-place --test-tool nextest --test-workspace=false, --file paired with unanchored --re, NO --jobs, <= 30 min total). Fix survivors with boundary tests. NEVER edit scripts/mutation-accepted.txt — report the shifted pin (rewind.rs:245:31 mechanical_strips, old and new coordinates) in your final report; the dispatcher carries it.

5. Your gate: the pre-commit hooks (automatic; their clippy step already routes through the memory gate) plus scripts/run-quality-gates.sh cargo nextest run --workspace per the discipline above. cargo fmt --all -- --check and clippy --workspace --all-targets -- -D warnings must pass (route through scripts/memory-gate.sh if run standalone). Do NOT run cargo test --doc / cargo deny / the coverage trio locally — the dispatcher and CI own those.

6. Bookkeeping: none in this chunk (chunk 4 owns the census; do NOT touch docs/ux-surface-census.org). Do not open or comment on GitHub issues — report out-of-scope findings to the dispatcher instead (this chunk's standing authorization is superseded by the dispatch instruction).

7. No push, no PR. Never push to or merge main. Kill every poller/waiter you started before finishing; commit all landed work before any wait.

Report: per-gate results, the test list with red-run evidence, the shifted mutation pin coordinates, any deviation from the plan and why.
```

## 8. Stage-3 prompt (paste-ready)

```text
You are the stage-3 REVIEW agent for chunk 2 of the #1766 habit board reassign dispatch (branch feat/storage-habit-ck-board). MERGE-HOLD CHUNK: the PR description must state plainly that this PR carries a persisted-data SQLite migration (0034: an ALTER TABLE ADD COLUMN ck_board on habits + the #140 table rename sync_metadata -> validators) and is held for operator review before merge — including that a database migrated by this build refuses to open on any older build (sqlx VersionMissing at open, the pre-existing stance of every migration) and that downgrade against the same file is one-way until re-upgraded. Open the PR, report the URL, and stop — the dispatcher owns CI watch, teardown, and at-merge issue closures; your scope ENDS at PR-open.

LONG-COMMAND DISCIPLINE (binding, verbatim): every cargo invocation routes through scripts/memory-gate.sh <command>; never bare cargo; never --no-verify. The full suite runs ONLY as scripts/run-quality-gates.sh cargo nextest run --workspace (background + short polls; flock deferral: commit all landed work, report "gate deferred: lock held by <holder>", end the stage). The coverage trio NEVER runs locally — CI is the oracle; never the bare wrapper. Kill every poller/waiter you started before finishing.

1. Begin by rebasing onto main: git fetch origin --prune; rebase the branch onto origin/main (AGENTS §8 rebase dance: drop already-merged duplicate commits; resolve only real conflicts); push --force-with-lease only if history rewrote. Then read AGENTS.md, docs/adr/0005, the parent plan §0 D7/§3, issue #140, and the stage-1 plan; review the full branch diff (git diff main...HEAD).

2. Functional focus (the invariants that could silently break): (a) the migration is new-file additive — no existing migration edited (checksums), exactly ADD COLUMN + RENAME, no UPDATE/data rewrite, no table rebuild; (b) the read path COALESces NULL ck_board to the epoch so pre-migration rows lose every board clock race exactly alike (an asymmetric default is a silent LWW corruption); (c) the write path persists the stamp on UpsertHabit and the load SELECT carries the COALESCE (a write without the read join would decode every reload to epoch); (d) the rewind grammar: RenameTable inverts with from/to exactly (a swap silently rewinds wrong), RENAME COLUMN stays Unstrippable, LEGACY_SYNC_STATUS_SINGLETON drops sync_status_new (the 0006 replay would otherwise fail on an existing table), the canary pin (6,2) is a planned cited edit and 0034 needs zero fixture ExtraStrips; (e) every upgrade fixture still passes WITHOUT new ExtraStrips (the module's zero-fixture-edit law); (f) the rename's query sites are exactly the load/upsert/delete trio + the corrupt-row matrix test, and .sqlx/ is committed in the same commit; (g) the port rename is pure mechanics — no signature or behaviour change anywhere; (h) the placeholder retirement strengthens: the debt test's epoch assertions remain (raw row) and the round-trip legs are byte-equal including a non-epoch board stamp — nothing weakened; (i) no test asserts text; the round-trip stamps are anchored instants (clock discipline §6.1-6.2).

3. Code-quality mandate: beyond functional review, evaluate (a) code quality: naming, comment discipline (comments state constraints, not narration), idiomatic use of the approved stack, no dead code or speculative generality, test quality per AGENTS §5; (b) the Single Responsibility Principle: the crate-role boundaries of AGENTS §2 are the SRP line — network IO stays out of the substrate, domain stays pure; (c) a single level of abstraction per function body. Findings are fixed on the branch like any other finding.

4. Re-run the gate yourself (hooks + scripts/run-quality-gates.sh cargo nextest run --workspace per the discipline); any failure is a finding.

5. Fix every issue directly on the branch (amend/reword — no duplicate-subject fixups). Never edit scripts/mutation-accepted.txt; carry the shifted-pin report into the PR description's fine print.

6. Ship: push the branch, open the PR to main with gh with the merge-hold wording above (plus the Q-1/Q-2 name proposals for sign-off), report the URL. Do NOT watch CI. Never merge; never touch main.

7. Teardown is the dispatcher's (worktree removal + CI watch + at-merge closures) — you only confirm the worktree path in your report; do not remove it.
```

## 9. Risks

- **The 0006 pre-existing-fixture trap** (D4) is the one place a
  mechanical rename silently reds twelve tests at once — the amended
  `LEGACY_SYNC_STATUS_SINGLETON` strip and the `(6, 2)` pin land in
  the migration commit, and the full suite is the net.
- **sqlx offline drift**: an un-regenerated `.sqlx/` fails CI's
  `prepare --check`, not local runs — the same-commit rule in §5 is
  the guard.
- **The port rename's blast radius** is wide but shallow (~30 files,
  all name-only); `cargo clippy --workspace --all-targets` plus the
  suite catches every site; no public-API consumer exists outside the
  workspace.
- **Estimated diff**: migration + repo seams ~80 lines; rewind grammar
  ~60; tests ~250; the rename ripple ~150 mechanical lines across
  domain/state/app.

## 10. Anchor verification record

Re-verified on this worktree at `1ccf26625` (branch cut point):
`HabitClocks.board` `habit.rs:485-486` + `epoch_clock:482-484` +
`all():500-516` ✓; storage placeholder `repo.rs:1004-1008`, load
COALESCE grammar `:2216-2236`, upsert `:3588-3645`, validator
read/write/delete `:2075-2081`/`:3841`/`:4217`, `ValidatorRow`
doc `:205-208` ✓; `SqliteTaskRepository` sites (repo/connect/lib:90/
actor:19,84/test_support) ✓; `connect.rs` counts `:211`, `:661`,
`:695` and the 0017 debt pin `:779-785` ✓; rewind grammar
`:126-146,170-223,240-270`, `LEGACY_SYNC_STATUS_SINGLETON:53-71`,
classification tests `:312-397`, canary `:422-484` (the `(33, 8)`
pin at `:478`) ✓; 0006 `CREATE TABLE sync_status_new` plain, rename
last ✓; 0001 `sync_metadata:96`, no index/trigger/view/FK on it ✓;
schema pin `tests/suite/schema.rs:115-243` ✓; placeholder helper
`roundtrip.rs:33-41` + call sites `:3361,:3366,:3792` + debt test
`:3690-3795` + forced fixtures (`:3243` HabitClocks::all,
`:3296/:3484` stamp 500) ✓; corrupt matrix `:507` ✓; codec docs
`:370-377` ✓; domain trait/contract/fake `persistence.rs:29,363,453`,
`lib.rs:14,154`, `contract.rs:31,514`, `memory.rs:84` ✓; state/app
ripple (`state/actor.rs` twelve, `app/bootstrap.rs:69,1514,3241`,
`app/focus.rs` five) ✓; `.sqlx/` three sync_metadata caches ✓;
sqlx-core 0.9.0 `migrator.rs:359-378` VersionMissing law ✓;
`error.rs:13-14`, `bootstrap.rs:331` ✓; mutation accept-list single
storage pin at `scripts/mutation-accepted.txt:265` ✓. Parent-plan
anchors D7 (0017/0028/0029 shapes, `board_id` since 0017) unchanged.
Two facts the dispatch message named that moved: migration number
(0033 taken → 0034) and the applied-count literal (33 → 34) — both
carried as D1.
