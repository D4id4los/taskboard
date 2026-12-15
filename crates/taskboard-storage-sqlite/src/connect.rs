// SPDX-License-Identifier: MIT OR Apache-2.0
//! Connection setup: pragmas, pool shape, and boot-time migrations.

use std::path::Path;
use std::time::Duration;

use sqlx::SqlitePool;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous};

use crate::error::OpenError;
use crate::repo::SqliteStateRepository;

/// Embedded migrations; [`open`]/[`open_memory`] apply them before the
/// repository is usable, so production boots need neither `sqlx-cli` nor
/// access to the migration sources (plan decision 5).
static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!("./migrations");

/// The connection recipe every database gets (plan decision 4): WAL,
/// `synchronous=NORMAL`, FK enforcement, a busy timeout. sqlx logs every
/// statement at debug level by default, which makes a bug-report log
/// localize the failing SQL.
fn apply_pragmas(options: SqliteConnectOptions) -> SqliteConnectOptions {
    options
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal)
        .synchronous(SqliteSynchronous::Normal)
        .foreign_keys(true)
        .busy_timeout(Duration::from_secs(5))
}

/// The single-connection pool shape (plan decision 4): the storage actor is
/// the only writer, so one connection eliminates the `SQLITE_BUSY` class —
/// and for `:memory:` databases it is *required*, because such a database
/// lives per connection.
fn pool_options(memory: bool) -> SqlitePoolOptions {
    let options = SqlitePoolOptions::new().max_connections(1);
    if memory {
        options
            .min_connections(1)
            .idle_timeout(None)
            .max_lifetime(None)
    } else {
        options
    }
}

async fn open_with(
    options: SqliteConnectOptions,
    memory: bool,
    default_connector: taskboard_domain::ConnectorId,
) -> Result<SqliteStateRepository, OpenError> {
    let pool: SqlitePool = pool_options(memory)
        .connect_with(options)
        .await
        .map_err(OpenError::Connect)?;
    MIGRATOR.run(&pool).await.map_err(OpenError::Migrate)?;
    tracing::info!(
        migrations_embedded = MIGRATOR.iter().count(),
        "sqlite database opened; schema ensured"
    );
    let (diagnostics_tx, diagnostics_rx) = tokio::sync::watch::channel(None);
    Ok(SqliteStateRepository {
        pool,
        default_connector,
        diagnostics: std::sync::Arc::new(diagnostics_tx),
        diagnostics_rx: std::sync::Arc::new(std::sync::Mutex::new(diagnostics_rx)),
    })
}

/// Owner-only modes for the database file and its `-wal`/`-shm`
/// siblings (F12-01; ADR 0012 — OS object permissions are the whole v1
/// auth story). sqlx owns the create (`create_if_missing`), so the
/// tighten happens post-open, on the same synchronous path; a missing
/// sibling is skipped (sqlite creates them at its own discretion) and
/// any other failure warns without being fatal — the ipc socket's
/// `harden` stance (kiosk boot resilience).
#[cfg(unix)]
fn harden_sibling_modes(db: &Path) {
    use std::os::unix::fs::PermissionsExt;

    let mut paths = vec![db.to_owned()];
    for suffix in ["-wal", "-shm"] {
        let mut name = db.as_os_str().to_owned();
        name.push(suffix);
        paths.push(std::path::PathBuf::from(name));
    }
    for path in paths {
        let mut perms = match std::fs::metadata(&path) {
            Ok(meta) => meta.permissions(),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => continue,
            Err(err) => {
                tracing::warn!(
                    path = %path.display(),
                    error = %err,
                    "could not stat database file for mode tighten"
                );
                continue;
            }
        };
        perms.set_mode(0o600);
        if let Err(err) = std::fs::set_permissions(&path, perms) {
            tracing::warn!(
                path = %path.display(),
                error = %err,
                "could not tighten database file mode to owner-only"
            );
        }
    }
}

/// Non-unix platforms fall back to their platform-default ACL story
/// (no ACL work — documented non-goal).
#[cfg(not(unix))]
fn harden_sibling_modes(db: &Path) {
    let _ = db;
}

/// Opens (creating if absent) the database at `path`, applies pending
/// migrations, and returns the repository. `default_connector` is the
/// config-derived tag every board upsert writes into the binding — the
/// single resolution home for the decode rule (NULL = this default,
/// resolved at read; no boot-time backfill).
///
/// The path is handed to sqlite as a filename (never interpolated into a
/// connection URL), so `%`, `?`, and non-UTF-8 path components survive.
///
/// # Errors
///
/// [`OpenError::Connect`] when the file cannot be opened;
/// [`OpenError::Migrate`] when applying pending migrations fails.
pub async fn open(
    path: impl AsRef<Path>,
    default_connector: taskboard_domain::ConnectorId,
) -> Result<SqliteStateRepository, OpenError> {
    let path = path.as_ref();
    tracing::debug!(path = %path.display(), "opening sqlite database");
    let repo = open_with(
        apply_pragmas(SqliteConnectOptions::new()).filename(path),
        false,
        default_connector,
    )
    .await?;
    harden_sibling_modes(path);
    Ok(repo)
}

/// In-memory variant for tests. The database is per-connection, so the pool
/// pins its single connection open; WAL is a harmless no-op on `:memory:`.
///
/// # Errors
///
/// [`OpenError::Connect`] if the pool cannot be created;
/// [`OpenError::Migrate`] if the embedded migrations fail.
pub async fn open_memory(
    default_connector: taskboard_domain::ConnectorId,
) -> Result<SqliteStateRepository, OpenError> {
    let parsed: SqliteConnectOptions = "sqlite::memory:".parse().map_err(OpenError::Connect)?;
    open_with(apply_pragmas(parsed), true, default_connector).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use taskboard_domain::ConnectorId;

    /// The fixed default connector the tests open repositories with
    /// (bootstrap derives the same value; see C5 of the chunk plan).
    pub(super) fn test_connector() -> ConnectorId {
        ConnectorId::from("nextcloud")
    }

    use taskboard_domain::ids::BoardId;
    use taskboard_domain::outbox::LocalOp;
    use taskboard_domain::persistence::{PersistedState, StateRepository};

    use crate::rewind::{LEGACY_SYNC_STATUS_SINGLETON, rewind_to};

    /// A fresh database loads a default-shaped state (derived
    /// `pending_ops` = 0).
    #[tokio::test]
    async fn fresh_database_loads_default_state() {
        let repo = open_memory(test_connector()).await.expect("open");
        let loaded = repo.load().await.expect("load");
        assert_eq!(loaded, PersistedState::default());
    }

    /// Opening the same file twice applies zero new migrations (idempotence).
    #[tokio::test]
    async fn reopening_applies_no_new_migrations() {
        let file = tempfile::Builder::new().suffix(".db").tempfile().unwrap();
        let first = open(file.path(), test_connector())
            .await
            .expect("first open");
        first.close().await;

        let second = open(file.path(), test_connector())
            .await
            .expect("second open");
        second.load().await.expect("load");
        let raw = SqlitePool::connect(&format!("sqlite://{}", file.path().display()))
            .await
            .expect("raw connect");
        let applied: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM _sqlx_migrations")
            .fetch_one(&raw)
            .await
            .expect("migration bookkeeping");
        // The shipped-migration count (one literal per shipped file —
        // 0034 is the habit board clock + the #140 validators rename;
        // the assertion's substance is idempotence: reopening records
        // no new row).
        assert_eq!(applied, 34, "each shipped migration recorded exactly once");
        raw.close().await;
        second.close().await;
    }

    /// The roaming settings home (DR-9 D-BF3) persists and hydrates:
    /// an upsert round-trips through a reopen faithfully (value, name,
    /// clock), and a replayed identical upsert is a no-op (the fold's
    /// idempotence shows up here as a same-row rewrite).
    #[tokio::test]
    async fn roaming_settings_roundtrip_through_a_reopen() {
        let file = tempfile::Builder::new().suffix(".db").tempfile().unwrap();
        let repo = open(file.path(), test_connector()).await.expect("open");
        let clock = chrono::TimeZone::timestamp_opt(&chrono::Utc, 1_800_000_000, 0).unwrap();
        let value = taskboard_domain::RoamingSettingValue::DayStartTime(
            chrono::NaiveTime::from_hms_opt(5, 30, 0).unwrap(),
        );
        let row = taskboard_domain::RoamingSettingRow { value, clock };
        repo.apply(vec![
            taskboard_domain::PersistenceAction::UpsertRoamingSetting(
                "day_start_time".to_owned(),
                row.clone(),
            ),
        ])
        .await
        .expect("apply");
        repo.close().await;

        let reopened = open(file.path(), test_connector()).await.expect("reopen");
        let state = reopened.load().await.expect("load");
        assert_eq!(state.roaming.0["day_start_time"], row);

        // The replay: same key, same row — the table keeps exactly one
        // row (the primary key), the load is unchanged.
        reopened
            .apply(vec![
                taskboard_domain::PersistenceAction::UpsertRoamingSetting(
                    "day_start_time".to_owned(),
                    row.clone(),
                ),
            ])
            .await
            .expect("replayed apply");
        let state = reopened.load().await.expect("reload");
        assert_eq!(state.roaming.0.len(), 1);
        assert_eq!(state.roaming.0["day_start_time"], row);
        reopened.close().await;
    }

    /// A pre-0022 database (no `reflection_entries` table) upgrades
    /// cleanly: the migration re-applies as one plain `CREATE TABLE`,
    /// `load()` folds the empty table into the default `ReflectionState`
    /// (the upgrade pin — the empty line then accepts writes, tombstones
    /// and parked unknown flags included, and a round-trip through a
    /// reopen is faithful).
    #[tokio::test]
    async fn migration_0022_upgrades_a_pre_reflection_database() {
        let file = tempfile::Builder::new().suffix(".db").tempfile().unwrap();
        let raw = SqlitePool::connect(&format!("sqlite://{}?mode=rwc", file.path().display()))
            .await
            .expect("raw connect");
        // Simulate a pre-0022 database: run the shipped migrations,
        // then rewind the ledger below 0022 — the derived strips drop
        // the 0022 artifact and every later migration's objects, and
        // the reopening open() replays 0022.. in order.
        sqlx::migrate!("./migrations")
            .run(&raw)
            .await
            .expect("migrate");
        rewind_to(&raw, 21, crate::rewind::REMINDER_EPOCH_COLUMN_RESTORE)
            .await
            .expect("rewind");
        raw.close().await;

        let repo = open(file.path(), test_connector())
            .await
            .expect("migrating open");
        let state = repo.load().await.expect("load");
        assert_eq!(
            state.reflection,
            taskboard_domain::ReflectionState::default(),
            "an upgraded database folds into the default reflection state"
        );
        // The empty line accepts writes and the batch round-trips —
        // a live row and a tombstone, one carrying a parked unknown
        // flag name (the decode seam's tolerance is storage-native).
        let stamp = chrono::TimeZone::timestamp_opt(&chrono::Utc, 100, 0).unwrap();
        let live = taskboard_domain::ReflectionEntry {
            id: taskboard_domain::ids::ReflectionId::from(uuid::Uuid::from_u128(1)),
            cadence: taskboard_domain::reflection::ReviewCadence::Week,
            at: stamp,
            text: "the week closed loud".to_owned(),
            attributes: taskboard_domain::ReflectionAttributes {
                mood: taskboard_domain::reflection::Rating::try_new(3).ok(),
                energy: None,
                flags: std::collections::BTreeSet::from([
                    taskboard_domain::reflection::HealthFlag::Migraine,
                ]),
                extra_flags: std::collections::BTreeSet::from(["newer-flag".to_owned()]),
            },
            created_at: stamp,
            updated_at: stamp,
            deleted: false,
        };
        let gone = taskboard_domain::ReflectionEntry {
            id: taskboard_domain::ids::ReflectionId::from(uuid::Uuid::from_u128(2)),
            cadence: taskboard_domain::reflection::ReviewCadence::Day,
            at: stamp,
            text: String::new(),
            attributes: taskboard_domain::ReflectionAttributes::default(),
            created_at: stamp,
            updated_at: stamp,
            deleted: true,
        };
        repo.apply(vec![
            taskboard_domain::PersistenceAction::UpsertReflectionEntry(live.clone()),
            taskboard_domain::PersistenceAction::UpsertReflectionEntry(gone.clone()),
        ])
        .await
        .expect("apply on the upgraded line");
        repo.close().await;

        let reopened = open(file.path(), test_connector()).await.expect("reopen");
        let state = reopened.load().await.expect("load");
        assert_eq!(state.reflection.entries[&live.id], live);
        assert_eq!(state.reflection.entries[&gone.id], gone);
        reopened.close().await;
    }

    /// A pre-B database (the 0032-era schema) upgrades cleanly through
    /// 0033 (the time-storage unification, the stage-1 plan §2's
    /// upgrade-test catalogue): the migration applies over raw-inserted
    /// pre-B rows, every backfill rule of the parent plan's backfill
    /// table decodes as TYPED values (instants/authors/kinds, never
    /// text), the four dropped columns are absent from the schema, and
    /// the idempotence substance holds (a second reopen records no new
    /// migration row and the pause remap re-runs as a no-op over a
    /// mutated `paused_until` — the guard, not a marker).
    ///
    /// The rewind targets 32, so the replayed upgrade spans BOTH
    /// migrations above it — 0033's column set and 0034's additive
    /// board clock + rename; the raw habit INSERT names only pre-0033
    /// columns, so nothing this test asserts moves (the `ck_board` NULL
    /// decodes the epoch, off this test's oracle).
    ///
    /// Clock discipline: every fixture instant is anchored
    /// (`timestamp_opt`); the pause remap's through-instant oracle is
    /// the same device offset the load path reads (a single-read
    /// capture, §6.1) — the offset-INJECTED calendar law (constructed
    /// offsets, the DST case) is pinned by the remap unit tests beside
    /// the 0032 fixtures, at the layer that can inject it.
    #[tokio::test]
    #[allow(clippy::too_many_lines)] // the upgrade fixture IS the backfill table's proof
    async fn migration_0033_upgrades_a_pre_time_storage_database() {
        let file = tempfile::Builder::new().suffix(".db").tempfile().unwrap();
        let raw = SqlitePool::connect(&format!("sqlite://{}?mode=rwc", file.path().display()))
            .await
            .expect("raw connect");
        // Simulate a pre-B database: run the shipped migrations, then
        // rewind below 0033 — the derived strips drop 0033's added
        // columns and the fixture ExtraStrips restore the four dropped
        // columns schema-only (D-c3.3), so the raw pre-B INSERTs find
        // the columns they name.
        sqlx::migrate!("./migrations")
            .run(&raw)
            .await
            .expect("migrate");
        rewind_to(&raw, 32, crate::rewind::TIME_STORAGE_DROPPED_COLUMNS)
            .await
            .expect("rewind");

        // The parent chain (reminder_rules.task_id is the family's one
        // FK).
        sqlx::query(
            "INSERT INTO boards (id, title, color, archived, deleted) \
             VALUES ('00000000-0000-0000-0000-00000000b0a5', 'b', '0000ff', 0, 0)",
        )
        .execute(&raw)
        .await
        .expect("board");
        sqlx::query(
            "INSERT INTO stacks (id, board, title, sort_order, archived, deleted, ck_title, ck_sort_order, ck_deleted) \
             VALUES ('00000000-0000-0000-0000-0000000fee05', '00000000-0000-0000-0000-00000000b0a5', 's', 1, 0, 0, \
                     '1970-01-01T00:00:00+00:00', '1970-01-01T00:00:00+00:00', '1970-01-01T00:00:00+00:00')",
        )
        .execute(&raw)
        .await
        .expect("stack");
        sqlx::query(
            "INSERT INTO tasks (id, stack, title, description, sort_order, archived, deleted, ck_title, ck_description, ck_duedate, ck_done, ck_position, ck_labels, ck_archived, ck_deleted) \
             VALUES ('00000000-0000-0000-0000-00000000defa', '00000000-0000-0000-0000-0000000fee05', 't', '', 0, 0, 0, \
                     '1970-01-01T00:00:00+00:00', '1970-01-01T00:00:00+00:00', '1970-01-01T00:00:00+00:00', \
                     '1970-01-01T00:00:00+00:00', '1970-01-01T00:00:00+00:00', '1970-01-01T00:00:00+00:00', \
                     '1970-01-01T00:00:00+00:00', '1970-01-01T00:00:00+00:00')",
        )
        .execute(&raw)
        .await
        .expect("task");

        // A closed time entry whose stamps backfill from
        // (updated_at, au_by).
        sqlx::query(
            "INSERT INTO time_entries (entry_id, task_id, task_title, start, end, created_at, updated_at, kind, au_by) \
             VALUES ('00000000-0000-0000-0000-00000000e501', '00000000-0000-0000-0000-00000000defa', 't', \
                     '2026-11-05T08:00:00+00:00', '2026-11-05T09:30:00+00:00', \
                     '2026-11-05T08:00:00+00:00', '2026-11-05T10:00:00+00:00', 'work', \
                     '00000000-0000-0000-0000-0000000000a9')",
        )
        .execute(&raw)
        .await
        .expect("time entry");

        // A paused habit (a stored through-date + its pause write
        // clock).
        let target = serde_json::to_string(&taskboard_domain::HabitTarget::PerDay(
            taskboard_domain::habit::NonZeroCount::new(3).expect("non-zero"),
        ))
        .expect("target serializes");
        sqlx::query(
            "INSERT INTO habits (habit_id, board_id, title, target, sort_order, ck_title, ck_target, ck_order, ck_anchor_time, ck_deleted, deleted, paused_until, ck_paused_until) \
             VALUES ('00000000-0000-0000-0000-00000000ea01', '00000000-0000-0000-0000-00000000b0a5', 'h', ?, 0, \
                     '2026-11-10T09:00:00+00:00', '2026-11-10T09:00:00+00:00', '2026-11-10T09:00:00+00:00', \
                     '2026-11-10T09:00:00+00:00', '2026-11-10T09:00:00+00:00', 0, \
                     '2026-11-15', '2026-11-10T09:00:00+00:00')",
        )
        .bind(&target)
        .execute(&raw)
        .await
        .expect("habit");

        // A habit-time entry (the stamp backfill's twin).
        sqlx::query(
            "INSERT INTO habit_time_entries (entry_id, habit_id, habit_title, start, end, created_at, updated_at, au_by) \
             VALUES ('00000000-0000-0000-0000-00000000eb01', '00000000-0000-0000-0000-00000000ea01', 'h', \
                     '2026-11-06T06:00:00+00:00', '2026-11-06T06:45:00+00:00', \
                     '2026-11-06T06:00:00+00:00', '2026-11-06T07:00:00+00:00', \
                     '00000000-0000-0000-0000-0000000000a9')",
        )
        .execute(&raw)
        .await
        .expect("habit time entry");

        // A reflection row in the pre-B grammar (stored day/window
        // legs); the backfill sets `at = created_at` exactly (parent
        // D7) and the drops remove the legs.
        sqlx::query(
            "INSERT INTO reflection_entries (entry_id, day, cadence, window_start, window_end, text, mood, energy, flags, extra_flags, created_at, updated_at, deleted) \
             VALUES ('00000000-0000-0000-0000-00000000ef01', '2026-11-04', 'week', \
                     '2026-11-02T00:00:00+00:00', '2026-11-09T00:00:00+00:00', 'closed', 3, NULL, '[]', '[]', \
                     '2026-11-05T18:30:00+00:00', '2026-11-05T18:30:00+00:00', 0)",
        )
        .execute(&raw)
        .await
        .expect("reflection entry");

        // The reminder rules: an `at` rule (epoch seconds) and a
        // due-offset one; the conversion is lossless through
        // `AtInstant::whole_second` (the whole-second domain).
        sqlx::query(
            "INSERT INTO reminder_rules (rule_id, task_id, offset_seconds, kind, at_epoch_seconds, insistence, created_at, updated_at) \
             VALUES ('00000000-0000-0000-0000-0000000000a1', '00000000-0000-0000-0000-00000000defa', 0, 'at', \
                     1793836800, 'normal', '2026-11-01T00:00:00+00:00', '2026-11-01T00:00:00+00:00')",
        )
        .execute(&raw)
        .await
        .expect("at rule");
        sqlx::query(
            "INSERT INTO reminder_rules (rule_id, task_id, offset_seconds, kind, at_epoch_seconds, insistence, created_at, updated_at) \
             VALUES ('00000000-0000-0000-0000-0000000000a2', '00000000-0000-0000-0000-00000000defa', -600, 'due_offset', \
                     NULL, 'normal', '2026-11-01T00:00:00+00:00', '2026-11-01T00:00:00+00:00')",
        )
        .execute(&raw)
        .await
        .expect("due-offset rule");
        raw.close().await;

        // The migrating open: 0033 applies and the pause remap runs
        // inside the load transaction.
        let repo = open(file.path(), test_connector())
            .await
            .expect("migrating open");
        let state = repo.load().await.expect("load");

        // The stamp backfill: both legs rank at the row's true last
        // write, as typed values (never text).
        let author = taskboard_domain::ids::AuthorId::from_uuid(
            uuid::Uuid::parse_str("00000000-0000-0000-0000-0000000000a9").expect("author"),
        );
        let updated_at = chrono::DateTime::parse_from_rfc3339("2026-11-05T10:00:00+00:00")
            .expect("fixture instant")
            .with_timezone(&chrono::Utc);
        let entry = state
            .tracking
            .entries
            .get(&taskboard_domain::TimeEntryId::from(
                uuid::Uuid::parse_str("00000000-0000-0000-0000-00000000e501").expect("id"),
            ))
            .expect("the entry loads");
        let expected_stamp = taskboard_domain::tracking::FieldStamp {
            clock: updated_at,
            by: Some(author),
        };
        assert_eq!(
            entry.effective_start_stamp(),
            expected_stamp,
            "the start leg backfills from (updated_at, au_by)"
        );
        assert_eq!(
            entry.effective_end_stamp(),
            expected_stamp,
            "the end leg backfills from (updated_at, au_by)"
        );
        // The habit-time twin: same backfill law.
        let habit_time = state
            .habits
            .time_log
            .get(&taskboard_domain::ids::HabitTimeEntryId::from(
                uuid::Uuid::parse_str("00000000-0000-0000-0000-00000000eb01").expect("id"),
            ))
            .expect("the habit-time entry loads");
        let habit_time_updated = chrono::DateTime::parse_from_rfc3339("2026-11-06T07:00:00+00:00")
            .expect("fixture instant")
            .with_timezone(&chrono::Utc);
        assert_eq!(
            habit_time.effective_start_stamp(),
            taskboard_domain::tracking::FieldStamp {
                clock: habit_time_updated,
                by: Some(author),
            },
            "the habit-time legs backfill identically"
        );
        assert_eq!(
            habit_time.effective_end_stamp(),
            habit_time.effective_start_stamp()
        );

        // The pause remap: `pause_from` = the pause write clock
        // (exact); `pause_until` = the day-start after the picked
        // through-day on the reading device's calendar (D6). The
        // through-date itself stays live.
        let habit = state
            .habits
            .habits
            .get(&taskboard_domain::HabitId::from(
                uuid::Uuid::parse_str("00000000-0000-0000-0000-00000000ea01").expect("habit"),
            ))
            .expect("the habit loads");
        let pause_from = chrono::DateTime::parse_from_rfc3339("2026-11-10T09:00:00+00:00")
            .expect("fixture instant")
            .with_timezone(&chrono::Utc);
        let span = habit
            .pause_span
            .as_ref()
            .expect("the remap stamps both legs");
        assert_eq!(span.from, pause_from, "pause_from is the pause write clock");
        assert_eq!(
            habit.paused_until,
            Some(chrono::NaiveDate::from_ymd_opt(2026, 11, 15).expect("through-date")),
            "the through-date stays live (D6)"
        );
        // The through-instant oracle: the same device offset the load
        // path resolved (single-read capture, §6.1).
        let device_offset = *chrono::Local::now().offset();
        let expected_until = taskboard_domain::days::window_start(
            chrono::NaiveDate::from_ymd_opt(2026, 11, 16).expect("day+1"),
            chrono::NaiveTime::MIN,
            device_offset,
        );
        assert_eq!(
            span.until, expected_until,
            "pause_until is the midnight day-start after the through-date on the device calendar"
        );

        // The reflection row: `at` == created_at (exact, parent D7) and
        // the derived window equals the fixture's stored window (zero
        // drift on the UTC-midnight calendar the fixture used).
        let reflection = state
            .reflection
            .entries
            .get(&taskboard_domain::ReflectionId::from(
                uuid::Uuid::parse_str("00000000-0000-0000-0000-00000000ef01").expect("reflection"),
            ))
            .expect("the reflection entry loads");
        let created_at = chrono::DateTime::parse_from_rfc3339("2026-11-05T18:30:00+00:00")
            .expect("fixture instant")
            .with_timezone(&chrono::Utc);
        assert_eq!(reflection.at, created_at, "at == created_at (exact)");
        let utc_calendar = taskboard_domain::DayCalendar {
            day_start_time: chrono::NaiveTime::MIN,
            offset: chrono::FixedOffset::east_opt(0).expect("utc"),
        };
        let derived = taskboard_domain::entry_window(reflection, utc_calendar);
        assert_eq!(
            derived.start(),
            chrono::DateTime::parse_from_rfc3339("2026-11-02T00:00:00+00:00")
                .expect("fixture window start")
                .with_timezone(&chrono::Utc),
            "the derived window reproduces the pre-round stored window"
        );

        // The reminder rules: the `at` rule round-trips through
        // `AtInstant` (lossless, whole-second domain); the due-offset
        // one decodes through the offset mint.
        let reminders = &state.reminders.rules;
        let at_rule = reminders
            .get(&taskboard_domain::ReminderRuleId::from(
                uuid::Uuid::parse_str("00000000-0000-0000-0000-0000000000a1").expect("rule"),
            ))
            .expect("the at rule loads");
        assert!(
            matches!(at_rule.kind, taskboard_domain::ReminderKind::At(_)),
            "the at rule decodes to the At arm"
        );
        if let taskboard_domain::ReminderKind::At(instant) = &at_rule.kind {
            // 1793836800 = 2026-11-05T00:00:00Z.
            assert_eq!(
                instant.as_datetime(),
                chrono::DateTime::parse_from_rfc3339("2026-11-05T00:00:00+00:00")
                    .expect("fixture instant")
                    .with_timezone(&chrono::Utc),
                "the epoch seconds convert losslessly"
            );
        }
        let offset_rule = reminders
            .get(&taskboard_domain::ReminderRuleId::from(
                uuid::Uuid::parse_str("00000000-0000-0000-0000-0000000000a2").expect("rule"),
            ))
            .expect("the due-offset rule loads");
        assert!(matches!(
            offset_rule.kind,
            taskboard_domain::ReminderKind::DueOffset(_)
        ));

        // The dropped columns are absent from the schema.
        let raw = SqlitePool::connect(&format!("sqlite://{}", file.path().display()))
            .await
            .expect("raw connect");
        for (table, column) in [
            ("reflection_entries", "day"),
            ("reflection_entries", "window_start"),
            ("reflection_entries", "window_end"),
            ("reminder_rules", "at_epoch_seconds"),
        ] {
            let exists: (i64,) =
                sqlx::query_as("SELECT COUNT(*) FROM pragma_table_info(?) WHERE name = ?")
                    .bind(table)
                    .bind(column)
                    .fetch_one(&raw)
                    .await
                    .expect("table_info");
            assert_eq!(exists.0, 0, "{table}.{column} is dropped");
        }
        let applied: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM _sqlx_migrations")
            .fetch_one(&raw)
            .await
            .expect("migration bookkeeping");
        assert_eq!(applied, 34, "the ledger is recorded exactly once");

        // The idempotence substance: a second reopen records no new
        // row, and the remap re-runs as a no-op over a MUTATED
        // `paused_until` — proving the guard (pause_from IS NULL), not
        // a marker.
        sqlx::query("UPDATE habits SET paused_until = '2026-12-24' WHERE habit_id = '00000000-0000-0000-0000-00000000ea01'")
            .execute(&raw)
            .await
            .expect("mutate the through-date");
        raw.close().await;
        repo.close().await;

        let reopened = open(file.path(), test_connector()).await.expect("reopen");
        let state = reopened.load().await.expect("reload");
        let habit = state
            .habits
            .habits
            .get(&taskboard_domain::HabitId::from(
                uuid::Uuid::parse_str("00000000-0000-0000-0000-00000000ea01").expect("habit"),
            ))
            .expect("the habit loads");
        assert_eq!(
            habit.pause_span.as_ref().expect("the span persists").from,
            pause_from,
            "the remap guard skips the stamped row: pause_from is untouched"
        );
        let raw = SqlitePool::connect(&format!("sqlite://{}", file.path().display()))
            .await
            .expect("raw connect");
        let applied: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM _sqlx_migrations")
            .fetch_one(&raw)
            .await
            .expect("migration bookkeeping");
        assert_eq!(applied, 34, "the reopen records no new migration row");
        raw.close().await;
        reopened.close().await;
    }

    /// A pre-0034 database (no `ck_board`, the table still named
    /// `sync_metadata`) upgrades cleanly through 0034 with ZERO hand
    /// [`ExtraStrip`]s — the derived strips drop the added column and
    /// rename `validators` back to `sync_metadata` before the replay
    /// (the rewind grammar's rename inverse; the module's
    /// zero-fixture-edit law). A raw pre-0034 habit INSERT lands with
    /// `ck_board` NULL, which the read path decodes to the epoch stamp
    /// (the COALESCE IS the backfill — the migration runs no data
    /// statement), and the validator row seeded before the rewind keeps
    /// its values through the rename and reads through the port.
    #[tokio::test]
    async fn migration_0034_upgrades_a_pre_board_clock_database() {
        let file = tempfile::Builder::new().suffix(".db").tempfile().unwrap();
        let repo = open(file.path(), test_connector()).await.expect("open");
        // The validator row rides the rename both ways (a plain RENAME
        // never rewrites rows).
        repo.apply(vec![taskboard_domain::PersistenceAction::UpsertValidators(
            taskboard_domain::persistence::ValidatorKey::Boards,
            taskboard_domain::persistence::SyncValidators {
                etag: Some("W/\"v34\"".to_owned()),
                last_modified: Some("Thu, 01 Jan 2026 00:00:00 GMT".to_owned()),
            },
        )])
        .await
        .expect("seed validator");
        repo.close().await;

        let raw = SqlitePool::connect(&format!("sqlite://{}?mode=rwc", file.path().display()))
            .await
            .expect("raw connect");
        rewind_to(&raw, 33, &[]).await.expect("rewind");
        // A raw pre-0034-shape habit INSERT: the column set the
        // 0033-era writer knew.
        sqlx::query(
            "INSERT INTO habits (habit_id, board_id, title, target, sort_order, anchor_time, \
             ck_title, ck_target, ck_order, ck_anchor_time, ck_deleted, deleted) \
             VALUES ('00000000-0000-0000-0000-00000000ec01', '00000000-0000-0000-0000-000000000047', \
                     'h', '{\"PerDay\": 3}', 0, NULL, \
                     '2026-12-01T09:00:00+00:00', '2026-12-01T09:00:00+00:00', \
                     '2026-12-01T09:00:00+00:00', '2026-12-01T09:00:00+00:00', \
                     '2026-12-01T09:00:00+00:00', 0)",
        )
        .execute(&raw)
        .await
        .expect("pre-0034 habit");
        raw.close().await;

        // The migrating open: 0034 replays over the restored schema.
        let repo = open(file.path(), test_connector())
            .await
            .expect("migrating open");
        let state = repo.load().await.expect("load");

        // The board stamp decodes the epoch: NULL means never written,
        // and the read-side COALESCE is the whole backfill (no UPDATE
        // in the migration — every pre-0034 row loses every board duel
        // alike).
        let habit = state
            .habits
            .habits
            .get(&taskboard_domain::HabitId::from(
                uuid::Uuid::parse_str("00000000-0000-0000-0000-00000000ec01").expect("habit"),
            ))
            .expect("the habit loads");
        assert_eq!(
            habit.clocks.board,
            chrono::TimeZone::timestamp_opt(&chrono::Utc, 0, 0).unwrap(),
            "a never-written board stamp decodes the epoch"
        );
        // The validator row survives the rename and reads through the
        // port unchanged.
        assert_eq!(
            state
                .validators
                .get(&taskboard_domain::persistence::ValidatorKey::Boards),
            Some(&taskboard_domain::persistence::SyncValidators {
                etag: Some("W/\"v34\"".to_owned()),
                last_modified: Some("Thu, 01 Jan 2026 00:00:00 GMT".to_owned()),
            }),
            "the seeded validator row keeps its values through the table rename"
        );

        // The upgraded schema carries the column, the renamed table,
        // and no legacy name (the exact habits column set is pinned in
        // the schema suite — one exact-set pin, one layer).
        let raw = SqlitePool::connect(&format!("sqlite://{}", file.path().display()))
            .await
            .expect("raw connect");
        let ck_board_present: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM pragma_table_info('habits') WHERE name = 'ck_board'",
        )
        .fetch_one(&raw)
        .await
        .expect("habits table_info");
        assert_eq!(ck_board_present.0, 1, "the habits table carries ck_board");
        let validators_tables: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'validators'",
        )
        .fetch_one(&raw)
        .await
        .expect("sqlite_master probe");
        assert_eq!(validators_tables.0, 1, "the table is named validators");
        let legacy_tables: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'sync_metadata'",
        )
        .fetch_one(&raw)
        .await
        .expect("sqlite_master probe");
        assert_eq!(legacy_tables.0, 0, "sync_metadata is gone");
        let applied: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM _sqlx_migrations")
            .fetch_one(&raw)
            .await
            .expect("migration bookkeeping");
        assert_eq!(applied, 34, "0034 is recorded exactly once");
        raw.close().await;
        repo.close().await;

        // The idempotence substance: a second reopen records no new row.
        let reopened = open(file.path(), test_connector()).await.expect("reopen");
        reopened.load().await.expect("reload");
        let raw = SqlitePool::connect(&format!("sqlite://{}", file.path().display()))
            .await
            .expect("raw connect");
        let applied: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM _sqlx_migrations")
            .fetch_one(&raw)
            .await
            .expect("migration bookkeeping");
        assert_eq!(applied, 34, "the reopen records no new migration row");
        raw.close().await;
        reopened.close().await;
    }

    /// A pre-0017 database (no `habits`/`habit_log` tables) upgrades
    /// cleanly: the migration re-applies as two plain `CREATE TABLE`s,
    /// `load()` folds the empty tables into the default `HabitState`
    /// (the upgrade pin — the empty line then accepts writes and a
    /// round-trip through a reopen is faithful).
    #[tokio::test]
    async fn migration_0017_upgrades_a_pre_habit_database() {
        let file = tempfile::Builder::new().suffix(".db").tempfile().unwrap();
        let raw = SqlitePool::connect(&format!("sqlite://{}?mode=rwc", file.path().display()))
            .await
            .expect("raw connect");
        // Simulate a pre-0017 database: run the shipped migrations,
        // then rewind the ledger below 0017 — the derived strips drop
        // the 0017 tables and every later migration's objects (0026's
        // au_by columns included), and the reopening open() replays
        // 0017.. in order.
        sqlx::migrate!("./migrations")
            .run(&raw)
            .await
            .expect("migrate");
        rewind_to(&raw, 16, &[]).await.expect("rewind");
        raw.close().await;

        let repo = open(file.path(), test_connector())
            .await
            .expect("migrating open");
        let state = repo.load().await.expect("load");
        assert_eq!(
            state.habits,
            taskboard_domain::HabitState::default(),
            "an upgraded database folds into the default habit state"
        );
        // The empty line accepts writes and the batch round-trips.
        let habit = taskboard_domain::Habit {
            id: taskboard_domain::ids::HabitId::from(uuid::Uuid::from_u128(1)),
            board: taskboard_domain::BoardId::from(uuid::Uuid::from_u128(2)),
            title: "water".to_owned(),
            description: String::new(),
            target: taskboard_domain::HabitTarget::PerDay(
                taskboard_domain::NonZeroCount::new(3).unwrap(),
            ),
            order: 0,
            anchor_time: Some(chrono::NaiveTime::from_hms_opt(7, 30, 0).unwrap()),
            anchor_day: None,
            scheduled_days: None,
            reminder: None,
            clocks: taskboard_domain::HabitClocks::all(
                chrono::TimeZone::timestamp_opt(&chrono::Utc, 100, 0).unwrap(),
            ),
            continued_from: Some(taskboard_domain::ids::SeriesId::from(
                uuid::Uuid::from_u128(3),
            )),
            deleted: false,
            by: None,

            paused_until: None,
            pause_span: None,
        };
        // The write-back leg rides the EVENT lane (the chunk-5 C5
        // re-key: the legacy log tables have no writer).
        let event = taskboard_domain::habit_event::HabitEvent {
            id: taskboard_domain::habit_event::HabitEventId::from(uuid::Uuid::from_u128(9)),
            habit: habit.id,
            kind: taskboard_domain::habit_event::HabitEventKind::Completion,
            at: chrono::TimeZone::timestamp_opt(&chrono::Utc, 200, 0).unwrap(),
            by: None,
            deleted: None,
        };
        repo.apply(vec![
            taskboard_domain::PersistenceAction::UpsertHabit(habit.clone()),
            taskboard_domain::PersistenceAction::UpsertHabitEvent(event),
        ])
        .await
        .expect("apply on the upgraded line");
        repo.close().await;

        let reopened = open(file.path(), test_connector()).await.expect("reopen");
        let state = reopened.load().await.expect("load");
        // The whole row round-trips byte-equal — the board stamp
        // included (0034's column; the fixture carries
        // `HabitClocks::all(ts(100))`).
        assert_eq!(state.habits.habits[&habit.id], habit);
        assert_eq!(
            state.habits.events[&event.id], event,
            "the event round-trips"
        );
        reopened.close().await;
    }

    /// A pre-0002 database (no `ck_title`) upgrades cleanly: the epoch
    /// default keeps the never-locally-written semantics and the row
    /// decodes into the clocked entity.
    #[tokio::test]
    async fn migration_0002_upgrades_a_pre_clock_database() {
        let file = tempfile::Builder::new().suffix(".db").tempfile().unwrap();
        let raw = SqlitePool::connect(&format!("sqlite://{}?mode=rwc", file.path().display()))
            .await
            .expect("raw connect");
        // Simulate a 0001-era database: run the shipped migrations, then
        // rewind the ledger to 0001 — the derived strips drop the 0002
        // column and every later migration's objects; the legacy
        // sync_status singleton is restored by hand (0006's rename
        // rebuild is not mechanically strippable).
        sqlx::migrate!("./migrations")
            .run(&raw)
            .await
            .expect("migrate");
        rewind_to(&raw, 1, LEGACY_SYNC_STATUS_SINGLETON)
            .await
            .expect("rewind");
        let _ = sqlx::query(
            "INSERT INTO boards (id, remote_board_id, title, color, archived, deleted, remote_seen) \
             VALUES ('00000000-0000-0000-0000-00000000000b', 42, 'board', '00ff00', 0, 0, NULL)",
        )
        .execute(&raw)
        .await
        .expect("seed row");
        raw.close().await;

        let repo = open(file.path(), test_connector())
            .await
            .expect("migrating open");
        let state = repo.load().await.expect("load");
        let board = state.boards.values().next().expect("board row");
        assert_eq!(board.title, "board");
        assert_eq!(
            board.clocks.title,
            taskboard_domain::BoardClocks::epoch(),
            "the epoch default means never-locally-written"
        );
        repo.close().await;
    }

    /// A pre-0005 database (no board edit-verb clocks, `rename_board`
    /// outbox tags) upgrades cleanly: the epoch defaults keep the
    /// never-locally-written merge semantics, and the legacy tag is
    /// backfilled to `update_board` so the row decodes.
    #[tokio::test]
    async fn migration_0005_upgrades_a_pre_edit_verb_database() {
        let board_uuid = uuid::Uuid::from_u128(0xb1);
        let file = tempfile::Builder::new().suffix(".db").tempfile().unwrap();
        let raw = SqlitePool::connect(&format!("sqlite://{}?mode=rwc", file.path().display()))
            .await
            .expect("raw connect");
        // Simulate a 0004-era database: run the shipped migrations, then
        // rewind the ledger to 0004 — the derived strips drop the 0005
        // clock columns and every later migration's objects, the legacy
        // sync_status singleton is restored by hand (0006's rename
        // rebuild is not mechanically strippable), and the reopening
        // open() replays 0005.. in order (the tag rename included — the
        // fixture seeds the legacy tag after the rewind).
        sqlx::migrate!("./migrations")
            .run(&raw)
            .await
            .expect("migrate");
        rewind_to(&raw, 4, LEGACY_SYNC_STATUS_SINGLETON)
            .await
            .expect("rewind");
        let _ = sqlx::query(
            "INSERT INTO boards (id, remote_board_id, title, color, archived, deleted, ck_title, remote_seen) \
             VALUES (?, 42, 'board', '00ff00', 0, 0, '0001-01-01T00:00:00+00:00', NULL)",
        )
        .bind(board_uuid.to_string())
        .execute(&raw)
        .await
        .expect("seed row");
        let _ = sqlx::query(
            "INSERT INTO outbox (op_id, op_kind, board_id, queued_at) \
             VALUES ('0197c0ff-eeee-7ccc-8ddd-0000000000b1', 'rename_board', ?, '2026-01-01T00:00:00+00:00')",
        )
        .bind(board_uuid.to_string())
        .execute(&raw)
        .await
        .expect("seed outbox row");
        raw.close().await;

        let repo = open(file.path(), test_connector())
            .await
            .expect("migrating open");
        let state = repo.load().await.expect("load");
        let board = &state.boards[&taskboard_domain::BoardId::from(board_uuid)];
        assert_eq!(
            board.clocks.color,
            taskboard_domain::BoardClocks::epoch(),
            "the epoch default means never-locally-written"
        );
        assert_eq!(
            board.clocks.archived,
            taskboard_domain::BoardClocks::epoch()
        );
        assert_eq!(board.clocks.deleted, taskboard_domain::BoardClocks::epoch());
        assert!(
            state.outbox.iter().any(|o| o.op
                == taskboard_domain::LocalOp::UpdateBoard(taskboard_domain::BoardId::from(
                    board_uuid
                ))),
            "the backfilled rename_board row decodes as update_board"
        );
        repo.close().await;
    }

    // -- 0006: the per-board sync_status rebuild + the binding connector
    //    tag (F16-22 / connect-flow §4.5). Same construction recipe as the
    //    0005 pin: shipped migrations, then a ledger rewind so the
    //    reopening open() replays the real upgrade path.

    /// Builds a pre-0006 database: rewinds the ledger to 0005 (the
    /// derived strips drop the `connector` column and the per-board
    /// `sync_status` rebuild; the legacy singleton comes back with its
    /// seed row).
    async fn pre_0006_database() -> (tempfile::TempDir, std::path::PathBuf) {
        let dir = tempfile::tempdir().expect("tempdir");
        let db = dir.path().join("legacy.db");
        let raw = SqlitePool::connect(&format!("sqlite://{}?mode=rwc", db.display()))
            .await
            .expect("raw connect");
        sqlx::migrate!("./migrations")
            .run(&raw)
            .await
            .expect("migrate");
        // Rewind to the pre-0006 world: the derived strips drop the
        // connector column and every later migration's object; the
        // legacy singleton is restored by hand (0006's rename rebuild
        // is not mechanically strippable). The reopening open() replays
        // 0006.. in order against the legacy shapes.
        rewind_to(&raw, 5, LEGACY_SYNC_STATUS_SINGLETON)
            .await
            .expect("rewind");
        raw.close().await;
        (dir, db)
    }

    /// C10-1 + C10-2: the legacy singleton's status backfills the one
    /// bound live board's row; the legacy table shape is gone.
    #[tokio::test]
    async fn migration_0006_backfills_the_bound_boards_row_and_drops_the_singleton() {
        let (_dir, db) = pre_0006_database().await;
        let board_uuid = uuid::Uuid::from_u128(0xc1);
        let raw = SqlitePool::connect(&format!("sqlite://{}", db.display()))
            .await
            .expect("raw connect");
        sqlx::query(
            "INSERT INTO boards (id, remote_board_id, title, color, archived, deleted, ck_title, remote_seen) \
             VALUES (?, 42, 'board', '00ff00', 0, 0, '2026-01-01T00:00:00+00:00', NULL)",
        )
        .bind(board_uuid.to_string())
        .execute(&raw)
        .await
        .expect("seed bound board");
        sqlx::query(
            "UPDATE sync_status SET phase = 'offline', \
             last_success = '2026-01-01T00:00:00+00:00' WHERE id = 1",
        )
        .execute(&raw)
        .await
        .expect("seed singleton");
        raw.close().await;

        let repo = open(&db, test_connector()).await.expect("migrating open");
        let state = repo.load().await.expect("load");
        let row = state
            .sync
            .get(taskboard_domain::BoardId::from(board_uuid))
            .expect("the bound board's row backfilled");
        assert_eq!(
            row.phase,
            taskboard_domain::SyncPhase::Offline,
            "the singleton's phase backfills the board's row"
        );
        assert_eq!(
            row.last_success,
            chrono::DateTime::parse_from_rfc3339("2026-01-01T00:00:00+00:00")
                .ok()
                .map(chrono::DateTime::<chrono::Utc>::from),
            "the singleton's last_success backfills with it"
        );
        assert_eq!(
            state.sync.iter().count(),
            1,
            "the stored map holds exactly the backfilled row"
        );

        // C10-2: the legacy singleton shape is structurally gone.
        let raw = SqlitePool::connect(&format!("sqlite://{}", db.display()))
            .await
            .expect("raw connect");
        let columns: Vec<String> =
            sqlx::query_scalar("SELECT name FROM pragma_table_info('sync_status')")
                .fetch_all(&raw)
                .await
                .expect("table info");
        assert!(
            !columns.iter().any(|c| c == "id"),
            "the legacy singleton id column is gone"
        );
        assert!(
            columns.iter().any(|c| c == "board"),
            "the per-board key is present"
        );
        raw.close().await;
        repo.close().await;
    }

    /// C10-3: a board-less singleton (standalone installs) is dropped —
    /// `open` + `load` succeed with an empty stored map.
    #[tokio::test]
    async fn migration_0006_drops_a_board_less_singleton() {
        let (_dir, db) = pre_0006_database().await;
        let raw = SqlitePool::connect(&format!("sqlite://{}", db.display()))
            .await
            .expect("raw connect");
        sqlx::query("UPDATE sync_status SET phase = 'failed', last_error = 'network'")
            .execute(&raw)
            .await
            .expect("singleton content no board can claim");
        raw.close().await;

        let repo = open(&db, test_connector()).await.expect("migrating open");
        let state = repo.load().await.expect("load");
        assert_eq!(
            state.sync.iter().count(),
            0,
            "the board-less singleton's content is dropped"
        );
        repo.close().await;
    }

    /// C10-4: the legacy NULL tag is a read-only relic; the first board
    /// upsert re-tags the binding with the repo's default connector
    /// (the DF-4 write rule, pinned end-to-end).
    #[tokio::test]
    async fn migration_0006_leaves_the_null_tag_and_upserts_write_the_default() {
        let (_dir, db) = pre_0006_database().await;
        let board_uuid = uuid::Uuid::from_u128(0xc2);
        let raw = SqlitePool::connect(&format!("sqlite://{}", db.display()))
            .await
            .expect("raw connect");
        sqlx::query(
            "INSERT INTO boards (id, remote_board_id, title, color, archived, deleted, ck_title, remote_seen) \
             VALUES (?, 42, 'board', '00ff00', 0, 0, '2026-01-01T00:00:00+00:00', NULL)",
        )
        .bind(board_uuid.to_string())
        .execute(&raw)
        .await
        .expect("seed bound board");
        raw.close().await;

        let repo = open(&db, test_connector()).await.expect("migrating open");
        let connector_column = || async {
            let raw = SqlitePool::connect(&format!("sqlite://{}", db.display()))
                .await
                .expect("raw connect");
            let tag: Option<String> =
                sqlx::query_scalar("SELECT connector FROM boards WHERE id = ?")
                    .bind(board_uuid.to_string())
                    .fetch_one(&raw)
                    .await
                    .expect("board row");
            raw.close().await;
            tag
        };
        assert_eq!(
            connector_column().await,
            None,
            "the migrated NULL tag is a read-only relic (no boot-time backfill)"
        );

        let board = taskboard_domain::Board {
            id: taskboard_domain::BoardId::from(board_uuid),
            remote: taskboard_domain::test_support::test_binding(
                taskboard_domain::RemoteBoardId::deck(42),
            ),
            title: "board".into(),
            color: taskboard_domain::Color::new("00ff00"),
            archived: false,
            deleted: false,
            clocks: taskboard_domain::BoardClocks {
                title: taskboard_domain::BoardClocks::epoch(),
                color: taskboard_domain::BoardClocks::epoch(),
                archived: taskboard_domain::BoardClocks::epoch(),
                deleted: taskboard_domain::BoardClocks::epoch(),
            },
            authors: taskboard_domain::entities::BoardAuthors::default(),
            remote_seen: None,
        };
        repo.apply(vec![taskboard_domain::PersistenceAction::UpsertBoard(
            board,
        )])
        .await
        .expect("apply");
        assert_eq!(
            connector_column().await.as_deref(),
            Some(test_connector().as_str()),
            "the upsert re-tags the binding with the repo's default connector"
        );
        repo.close().await;
    }

    /// D-3: a non-NULL tag naming a connector nobody configured decodes
    /// as-is — no codec-level existence validation; the owning actor
    /// simply never finds the board (its set filter misses). The chunk-4
    /// world cannot mint such a row (one name exists), so the fixture
    /// writes it raw.
    #[tokio::test]
    async fn a_non_null_foreign_tag_decodes_as_is() {
        let dir = tempfile::tempdir().expect("tempdir");
        let db = dir.path().join("foreign.db");
        open(&db, test_connector())
            .await
            .expect("migrating open")
            .close()
            .await;
        let raw = SqlitePool::connect(&format!("sqlite://{}", db.display()))
            .await
            .expect("raw connect");
        sqlx::query(
            "INSERT INTO boards (id, remote_board_id, connector, title, color, archived, deleted, ck_title, remote_seen) \
             VALUES (?, 42, 'work', 'board', '00ff00', 0, 0, '2026-01-01T00:00:00+00:00', NULL)",
        )
        .bind(uuid::Uuid::from_u128(0xd3).to_string())
        .execute(&raw)
        .await
        .expect("seed foreign-tagged board");
        raw.close().await;

        let repo = open(&db, test_connector()).await.expect("open");
        let state = repo.load().await.expect("load");
        let board = state
            .boards
            .get(&taskboard_domain::BoardId::from(uuid::Uuid::from_u128(
                0xd3,
            )))
            .expect("the foreign-tagged board loads");
        assert_eq!(
            board.remote,
            Some(taskboard_domain::RemoteBoardBinding {
                connector: taskboard_domain::ConnectorId::from("work"),
                board: taskboard_domain::RemoteBoardId::deck(42),
            }),
            "the row's tag decodes as-is, never rewritten to the default"
        );
        repo.close().await;
    }

    /// DF-4's flip, with the distinguishing case the default-tag fixtures
    /// cannot express: the binding's tag is the write source — a board
    /// bound to a non-default tag stores *that* tag, and the round trip
    /// returns it (an implementation writing the default unconditionally
    /// would fail both reads).
    #[tokio::test]
    async fn upserts_write_the_binding_s_tag_and_it_round_trips() {
        let repo = open_memory(test_connector()).await.expect("open");
        let board = taskboard_domain::Board {
            id: taskboard_domain::BoardId::from(uuid::Uuid::from_u128(0xd4)),
            remote: Some(taskboard_domain::RemoteBoardBinding {
                connector: taskboard_domain::ConnectorId::from("work"),
                board: taskboard_domain::RemoteBoardId::deck(42),
            }),
            title: "board".into(),
            color: taskboard_domain::Color::new("00ff00"),
            archived: false,
            deleted: false,
            clocks: taskboard_domain::BoardClocks {
                title: taskboard_domain::BoardClocks::epoch(),
                color: taskboard_domain::BoardClocks::epoch(),
                archived: taskboard_domain::BoardClocks::epoch(),
                deleted: taskboard_domain::BoardClocks::epoch(),
            },
            authors: taskboard_domain::entities::BoardAuthors::default(),
            remote_seen: None,
        };
        repo.apply(vec![taskboard_domain::PersistenceAction::UpsertBoard(
            board.clone(),
        )])
        .await
        .expect("apply");

        let state = repo.load().await.expect("load");
        assert_eq!(
            state.boards[&board.id].remote, board.remote,
            "the stored binding round-trips with its own tag"
        );
        repo.close().await;
    }

    /// C10-5: a fresh install loads the empty map — the old
    /// `Corrupted`-on-missing-singleton path is dead.
    #[tokio::test]
    async fn a_fresh_database_loads_an_empty_sync_map() {
        let repo = open_memory(test_connector()).await.expect("open");
        let loaded = repo.load().await.expect("load");
        assert_eq!(loaded.sync, taskboard_domain::SyncStates::new());
        repo.close().await;
    }

    type LegacyRow = (
        &'static str,
        &'static str,
        Option<uuid::Uuid>,
        Option<uuid::Uuid>,
        Option<uuid::Uuid>,
    );

    /// A pre-0003 database (no outbox `board_id`) upgrades cleanly: the
    /// legacy `rename_board` wire shape (the board id riding `stack_id`)
    /// is backfilled into the board column and `stack_id` is cleared,
    /// while unrelated op rows keep their columns untouched. The 0005
    /// tag rename lands on top, so the row decodes (and is stored) as
    /// `update_board`.
    #[tokio::test]
    #[allow(clippy::too_many_lines)] // the era simulation needs its strips
    async fn migration_0003_backfills_legacy_rename_board_rows() {
        let board_uuid = uuid::Uuid::from_u128(0xa1);
        let stack_uuid = uuid::Uuid::from_u128(0xa2);
        let task_uuid = uuid::Uuid::from_u128(0xa3);
        let file = tempfile::Builder::new().suffix(".db").tempfile().unwrap();
        let raw = SqlitePool::connect(&format!("sqlite://{}?mode=rwc", file.path().display()))
            .await
            .expect("raw connect");
        // Simulate a 0002-era database: run the shipped migrations, then
        // rewind the ledger to 0002 — the derived strips drop the 0003
        // column and every later migration's objects (0005's columns
        // included), the legacy sync_status singleton is restored by
        // hand (0006's rename rebuild is not mechanically strippable),
        // and the reopening open() replays the real 0003 → 0005
        // upgrade path.
        sqlx::migrate!("./migrations")
            .run(&raw)
            .await
            .expect("migrate");
        rewind_to(&raw, 2, LEGACY_SYNC_STATUS_SINGLETON)
            .await
            .expect("rewind");
        // Legacy shape: the board id rides `stack_id` under the
        // `rename_board` tag; control rows use their ordinary columns.
        let legacy_rows: [LegacyRow; 3] = [
            (
                "0197c0ff-eeee-7ccc-8ddd-0000000000a1",
                "rename_board",
                None,
                Some(board_uuid),
                None,
            ),
            (
                "0197c0ff-eeee-7ccc-8ddd-0000000000a2",
                "rename_stack",
                None,
                Some(stack_uuid),
                None,
            ),
            (
                "0197c0ff-eeee-7ccc-8ddd-0000000000a3",
                "create_task",
                Some(task_uuid),
                None,
                None,
            ),
        ];
        for (op_id, kind, task, stack, label) in legacy_rows {
            let _ = sqlx::query(
                "INSERT INTO outbox (op_id, op_kind, task_id, stack_id, label_id, queued_at) \
                 VALUES (?, ?, ?, ?, ?, '2026-01-01T00:00:00+00:00')",
            )
            .bind(op_id)
            .bind(kind)
            .bind(task.map(|u| u.to_string()))
            .bind(stack.map(|u| u.to_string()))
            .bind(label.map(|u| u.to_string()))
            .execute(&raw)
            .await
            .expect("seed outbox row");
        }
        raw.close().await;

        let repo = open(file.path(), test_connector())
            .await
            .expect("migrating open");
        let state = repo.load().await.expect("load");
        assert!(
            state
                .outbox
                .iter()
                .any(|o| o.op == LocalOp::UpdateBoard(BoardId::from(board_uuid))),
            "the backfilled rename_board row must still decode to its op"
        );
        repo.close().await;

        let raw = SqlitePool::connect(&format!("sqlite://{}", file.path().display()))
            .await
            .expect("raw connect");
        let (board_id, stack_id): (Option<String>, Option<String>) =
            sqlx::query_as("SELECT board_id, stack_id FROM outbox WHERE op_kind = 'update_board'")
                .fetch_one(&raw)
                .await
                .expect("update_board row");
        assert_eq!(board_id.as_deref(), Some(board_uuid.to_string().as_str()));
        assert_eq!(stack_id, None, "the legacy stack_id copy must be cleared");
        let (board_id, stack_id): (Option<String>, Option<String>) =
            sqlx::query_as("SELECT board_id, stack_id FROM outbox WHERE op_kind = 'rename_stack'")
                .fetch_one(&raw)
                .await
                .expect("rename_stack row");
        assert_eq!(board_id, None);
        assert_eq!(stack_id.as_deref(), Some(stack_uuid.to_string().as_str()));
        let (task_id, board_id): (Option<String>, Option<String>) =
            sqlx::query_as("SELECT task_id, board_id FROM outbox WHERE op_kind = 'create_task'")
                .fetch_one(&raw)
                .await
                .expect("create_task row");
        assert_eq!(task_id.as_deref(), Some(task_uuid.to_string().as_str()));
        assert_eq!(board_id, None);
        raw.close().await;
    }

    /// A pre-0004 database (no reminder tables) upgrades cleanly: the four
    /// tables re-apply on a seeded 0003-era board/stack/task, and `load()`
    /// returns the intact entities with a default-shaped `reminders`
    /// section (an empty reminder dataset is exactly the hydrated shape).
    #[tokio::test]
    #[allow(clippy::too_many_lines)] // the seeded upgrade scenario IS the fixture
    async fn migration_0004_upgrades_a_pre_0004_database() {
        let file = tempfile::Builder::new().suffix(".db").tempfile().unwrap();
        let raw = SqlitePool::connect(&format!("sqlite://{}?mode=rwc", file.path().display()))
            .await
            .expect("raw connect");
        // Simulate a 0003-era database: run the shipped migrations, then
        // rewind the ledger to 0003 — the derived strips drop the 0004
        // tables and every later migration's objects (the 0007/0013
        // ALTER targets, the 0020 kind columns, 0026's au_by columns
        // included), the legacy sync_status singleton is restored by
        // hand (0006's rename rebuild is not mechanically strippable),
        // and the reopening open() replays 0004.. in order — exactly
        // the real pre-0004 upgrade path, no hand-maintained ride-along
        // list.
        sqlx::migrate!("./migrations")
            .run(&raw)
            .await
            .expect("migrate");
        rewind_to(&raw, 3, LEGACY_SYNC_STATUS_SINGLETON)
            .await
            .expect("rewind");
        // Seed the pre-existing entities the upgrade must not disturb
        // (FK order: board → stack → task; clocks are the NOT NULL texts).
        sqlx::query(
            "INSERT INTO boards (id, remote_board_id, title, color, archived, deleted, ck_title, remote_seen) \
             VALUES ('00000000-0000-0000-0000-00000000000b', NULL, 'board', '00ff00', 0, 0, '2026-01-01T00:00:00+00:00', NULL)",
        )
        .execute(&raw)
        .await
        .expect("seed board");
        sqlx::query(
            "INSERT INTO stacks (id, board, remote_board_id, remote_stack_id, title, sort_order, archived, deleted, ck_title, ck_sort_order, ck_deleted, remote_seen) \
             VALUES ('00000000-0000-0000-0000-00000000000c', '00000000-0000-0000-0000-00000000000b', NULL, NULL, 'stack', 0, 0, 0, '2026-01-01T00:00:00+00:00', '2026-01-01T00:00:00+00:00', '2026-01-01T00:00:00+00:00', NULL)",
        )
        .execute(&raw)
        .await
        .expect("seed stack");
        sqlx::query(
            "INSERT INTO tasks (id, stack, remote_board_id, remote_stack_id, remote_card_id, title, description, duedate, done, sort_order, archived, deleted, ck_title, ck_description, ck_duedate, ck_done, ck_position, ck_labels, ck_archived, ck_deleted, remote_seen) \
             VALUES ('00000000-0000-0000-0000-00000000000d', '00000000-0000-0000-0000-00000000000c', NULL, NULL, NULL, 'task', '', NULL, NULL, 0, 0, 0, '2026-01-01T00:00:00+00:00', '2026-01-01T00:00:00+00:00', '2026-01-01T00:00:00+00:00', '2026-01-01T00:00:00+00:00', '2026-01-01T00:00:00+00:00', '2026-01-01T00:00:00+00:00', '2026-01-01T00:00:00+00:00', '2026-01-01T00:00:00+00:00', NULL)",
        )
        .execute(&raw)
        .await
        .expect("seed task");
        raw.close().await;

        let repo = open(file.path(), test_connector())
            .await
            .expect("migrating open");
        let state = repo.load().await.expect("load");
        assert_eq!(state.tasks.len(), 1, "the seeded task survives");
        assert_eq!(
            state.reminders,
            taskboard_domain::reminders::ReminderState::default(),
            "a pre-0004 dataset hydrates as the empty reminder section"
        );
        repo.close().await;
    }

    /// The 0009 upgrade backfill (design D-10): every pre-round
    /// `reminder_deliveries` row becomes a `reminder_dismissals` row
    /// one-for-one with `dismissed_at = delivered_at` — old behavior
    /// ≡ everything already dismissed, so no already-fired occurrence
    /// resurfaces as an active in-app notification after upgrade.
    #[tokio::test]
    #[allow(clippy::too_many_lines)] // the fixture IS the scope proof
    async fn migration_0009_backfills_dismissals_from_deliveries() {
        let file = tempfile::Builder::new().suffix(".db").tempfile().unwrap();
        let raw = SqlitePool::connect(&format!("sqlite://{}?mode=rwc", file.path().display()))
            .await
            .expect("raw connect");
        // Simulate a pre-0009 database: run the shipped migrations,
        // rewind the ledger below 0009 (the derived strips drop the
        // dismissals table and every later migration's objects), then
        // seed the delivery rows the backfill must convert.
        sqlx::migrate!("./migrations")
            .run(&raw)
            .await
            .expect("migrate");
        rewind_to(&raw, 8, &[]).await.expect("rewind");
        for (reminder, occurrence) in [
            (
                "rule:00000000-0000-0000-0000-0000000000aa",
                "2026-01-01T00:00:00+00:00",
            ),
            (
                "default:00000000-0000-0000-0000-0000000000bb",
                "2026-01-02T00:00:00+00:00",
            ),
            (
                "alarm:00000000-0000-0000-0000-0000000000cc",
                "2026-01-03T00:00:00+00:00",
            ),
        ] {
            sqlx::query("INSERT INTO reminder_deliveries (reminder, occurrence, delivered_at) VALUES (?, ?, ?)")
                .bind(reminder)
                .bind(occurrence)
                .bind(occurrence)
                .execute(&raw)
                .await
                .expect("seed delivery");
        }
        raw.close().await;

        // The migrating open re-runs 0009 (table + backfill); `load`
        // hydrates the reminder section with the converted rows.
        let repo = open(file.path(), test_connector())
            .await
            .expect("migrating open");
        let state = repo.load().await.expect("load");
        let dismissals: Vec<_> = state
            .reminders
            .dismissals
            .iter()
            .map(|d| {
                (
                    crate::codec::reminder_ref_to_text(d.reminder),
                    d.occurrence.to_rfc3339(),
                    d.dismissed_at.to_rfc3339(),
                )
            })
            .collect();
        assert_eq!(dismissals.len(), 3, "one dismissal per delivery row");
        for (reminder, occurrence) in [
            (
                "rule:00000000-0000-0000-0000-0000000000aa",
                "2026-01-01T00:00:00+00:00",
            ),
            (
                "default:00000000-0000-0000-0000-0000000000bb",
                "2026-01-02T00:00:00+00:00",
            ),
            (
                "alarm:00000000-0000-0000-0000-0000000000cc",
                "2026-01-03T00:00:00+00:00",
            ),
        ] {
            assert!(
                dismissals
                    .iter()
                    .any(|(r, o, d)| r == reminder && o == occurrence && d == occurrence),
                "the delivery for {reminder} must backfill to a dismissal stamped at delivery time"
            );
        }
        // A replayed apply keeps the first-write-wins shape (the SQL
        // parity): a dismissal re-record is a no-op.
        repo.apply(vec![
            taskboard_domain::PersistenceAction::RecordReminderDismissal(
                taskboard_domain::ReminderDismissal {
                    reminder: taskboard_domain::ReminderRef::Rule(
                        taskboard_domain::ReminderRuleId::from(uuid::Uuid::from_u128(0xaa)),
                    ),
                    occurrence: chrono::DateTime::parse_from_rfc3339("2026-01-01T00:00:00+00:00")
                        .unwrap()
                        .with_timezone(&chrono::Utc),
                    dismissed_at: chrono::DateTime::parse_from_rfc3339("2027-01-01T00:00:00+00:00")
                        .unwrap()
                        .with_timezone(&chrono::Utc),
                },
            ),
        ])
        .await
        .expect("apply");
        let state = repo.load().await.expect("reload");
        assert_eq!(
            state.reminders.dismissals.len(),
            3,
            "the replayed dismissal must not replace the backfilled row"
        );
        repo.close().await;
    }

    /// The durability pragmas are actually in force: `journal_mode` is WAL.
    #[tokio::test]
    async fn journal_mode_is_wal() {
        let file = tempfile::Builder::new().suffix(".db").tempfile().unwrap();
        let repo = open(file.path(), test_connector()).await.expect("open");
        let mode: String = sqlx::query_scalar("PRAGMA journal_mode")
            .fetch_one(&repo.pool)
            .await
            .expect("pragma");
        assert_eq!(mode, "wal");
        repo.close().await;
    }

    // -- owner-only file modes (F12-01) --------------------------------------

    /// Asserts the mode bits recorded in the metadata view (never the
    /// access-as-another-user view, which root would defeat).
    #[cfg(unix)]
    fn owner_mode_is(path: &std::path::Path) -> bool {
        use std::os::unix::fs::PermissionsExt;
        std::fs::metadata(path)
            .expect("file exists")
            .permissions()
            .mode()
            & 0o777
            == 0o600
    }

    /// F12-01 (#297): a database created by `open` is owner read/write
    /// only — OS permissions are the whole auth story (ADR 0012).
    #[cfg(unix)]
    #[tokio::test]
    async fn a_fresh_database_file_is_owner_read_write_only() {
        let dir = tempfile::tempdir().expect("tempdir");
        let db = dir.path().join("fresh.db");

        let repo = open(&db, test_connector()).await.expect("open");
        drop(repo);

        assert!(owner_mode_is(&db), "the fresh database must be 0600");
    }

    /// F12-01 (#297): the `-wal`/`-shm` siblings carry board content
    /// too while the pool holds the connection; they must be owner-only
    /// as well.
    #[cfg(unix)]
    #[tokio::test]
    async fn wal_and_shm_siblings_are_owner_only_while_the_database_is_open() {
        let dir = tempfile::tempdir().expect("tempdir");
        let db = dir.path().join("fresh.db");

        let repo = open(&db, test_connector()).await.expect("open");
        let _ = repo.load().await.expect("load");

        let wal = dir.path().join("fresh.db-wal");
        let shm = dir.path().join("fresh.db-shm");
        assert!(wal.exists(), "wal exists while the pool connection lives");
        assert!(shm.exists(), "shm exists while the pool connection lives");
        assert!(owner_mode_is(&wal), "the wal sibling must be 0600");
        assert!(owner_mode_is(&shm), "the shm sibling must be 0600");
    }

    /// F12-01 (#297): opening tightens a pre-existing world-readable
    /// database (upgrade self-heal).
    #[cfg(unix)]
    #[tokio::test]
    async fn opening_tightens_a_preexisting_world_readable_database() {
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::tempdir().expect("tempdir");
        let db = dir.path().join("loose.db");
        std::fs::File::create(&db).expect("pre-create empty db");
        let mut perms = std::fs::metadata(&db).expect("meta").permissions();
        perms.set_mode(0o644);
        std::fs::set_permissions(&db, perms).expect("loosen");
        assert!(!owner_mode_is(&db), "fixture must start permissive");

        let repo = open(&db, test_connector()).await.expect("open");
        drop(repo);

        assert!(owner_mode_is(&db), "opening must tighten to 0600");
    }

    /// The pool holds exactly one connection (kiosk single-writer stance).
    #[tokio::test]
    async fn pool_is_single_connection() {
        let repo = open_memory(test_connector()).await.expect("open");
        assert_eq!(repo.pool.size(), 1);
    }

    /// A live board entity with a deterministic id (ids burned from one
    /// shared counter so the fixture boards can never collide).
    fn board(id: BoardId, title: &str) -> taskboard_domain::Board {
        taskboard_domain::Board {
            id,
            remote: None,
            title: title.into(),
            color: taskboard_domain::Color::new("0000ff"),
            archived: false,
            deleted: false,
            clocks: taskboard_domain::BoardClocks {
                title: taskboard_domain::BoardClocks::epoch(),
                color: taskboard_domain::BoardClocks::epoch(),
                archived: taskboard_domain::BoardClocks::epoch(),
                deleted: taskboard_domain::BoardClocks::epoch(),
            },
            authors: taskboard_domain::entities::BoardAuthors::default(),
            remote_seen: None,
        }
    }

    /// F5-02 (#241): concurrent operations share one `:memory:` dataset —
    /// the single-connection pool stance. A held connection pins the
    /// seeded database; a non-pinning pool would be forced to open fresh
    /// (empty) `:memory:` databases for the probes, and no probe can then
    /// ever observe base + its own marker together. The size poll fires
    /// only in that mutant world; expiry is the pinned world's normal
    /// path (bounded, not a fixed sleep).
    #[tokio::test]
    async fn concurrent_operations_share_one_memory_dataset() {
        use std::collections::BTreeSet;
        use std::sync::Arc;
        use std::time::Duration;

        use taskboard_domain::idgen::IdGenerator as _;
        use taskboard_domain::persistence::PersistenceAction;
        use taskboard_domain::test_support::CountingIds;

        let repo = Arc::new(open_memory(test_connector()).await.expect("open"));
        let ids = CountingIds::new();
        let base = board(ids.new_board_id(), "base");
        let base_id = base.id;
        repo.apply(vec![PersistenceAction::UpsertBoard(base)])
            .await
            .expect("base seeded");
        assert_eq!(
            repo.load().await.expect("load").boards.len(),
            1,
            "sanity: the base board is loaded back"
        );
        assert_eq!(repo.pool.size(), 1, "sanity: exactly one connection");

        // Holder: pins the seeded connection for the whole probe phase.
        let held = repo.pool.acquire().await.expect("acquire");

        let markers: Vec<taskboard_domain::Board> = (1..=4)
            .map(|n| board(ids.new_board_id(), &format!("marker {n}")))
            .collect();
        let marker_ids: BTreeSet<BoardId> = markers.iter().map(|b| b.id).collect();
        let mut probes = Vec::new();
        for marker in markers {
            let repo = Arc::clone(&repo);
            let marker_id = marker.id;
            probes.push(tokio::spawn(async move {
                repo.apply(vec![PersistenceAction::UpsertBoard(marker)])
                    .await
                    .expect("marker applied");
                let loaded = repo.load().await.expect("load");
                loaded.boards.contains_key(&base_id) && loaded.boards.contains_key(&marker_id)
            }));
        }

        // Fires only if extra connections were opened (the mutant world).
        let _ = tokio::time::timeout(Duration::from_secs(2), async {
            while repo.pool.size() <= 1 {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        })
        .await;
        drop(held); // release: queued probes proceed serially

        for probe in probes {
            let saw_base_and_marker = tokio::time::timeout(Duration::from_secs(60), probe)
                .await
                .expect("probe joins within the deadline")
                .expect("probe task survives");
            assert!(
                saw_base_and_marker,
                "every operation must observe the one shared dataset"
            );
        }

        let terminal = repo.load().await.expect("final load");
        let expected: BTreeSet<BoardId> = marker_ids
            .into_iter()
            .chain(std::iter::once(base_id))
            .collect();
        assert_eq!(
            terminal
                .boards
                .keys()
                .copied()
                .collect::<BTreeSet<BoardId>>(),
            expected,
            "the terminal dataset holds the base and every marker exactly once"
        );
    }

    /// A pre-0015 database (no `time_entries` table) upgrades cleanly:
    /// the migration re-applies as a plain `CREATE TABLE`, the column
    /// set is exactly D-T9's seven with `entry_id` the primary key, and
    /// `load()` folds the empty table into the default `TrackingState`.
    #[tokio::test]
    async fn migration_0015_upgrades_a_pre_tracking_database() {
        let file = tempfile::Builder::new().suffix(".db").tempfile().unwrap();
        let raw = SqlitePool::connect(&format!("sqlite://{}?mode=rwc", file.path().display()))
            .await
            .expect("raw connect");
        // Simulate a pre-0015 database: run the shipped migrations,
        // then rewind the ledger below 0015 — the derived strips drop
        // the 0015 table and every later migration's objects (0018's
        // kind column, 0021's board column, 0026's au_by columns
        // included), and the reopening open() replays 0015.. in order.
        sqlx::migrate!("./migrations")
            .run(&raw)
            .await
            .expect("migrate");
        rewind_to(&raw, 14, &[]).await.expect("rewind");
        raw.close().await;

        let repo = open(file.path(), test_connector())
            .await
            .expect("migrating open");
        let raw = sqlx::sqlite::SqliteConnectOptions::new().filename(file.path());
        let pool = sqlx::SqlitePool::connect_with(raw).await.expect("raw pool");
        let columns: Vec<(String, String, i64)> = sqlx::query_as(
            "SELECT name, type, pk FROM pragma_table_info('time_entries') ORDER BY cid",
        )
        .fetch_all(&pool)
        .await
        .expect("table info");
        pool.close().await;
        assert_eq!(
            columns,
            vec![
                ("entry_id".to_owned(), "TEXT".to_owned(), 1),
                ("task_id".to_owned(), "TEXT".to_owned(), 0),
                ("task_title".to_owned(), "TEXT".to_owned(), 0),
                ("start".to_owned(), "TEXT".to_owned(), 0),
                ("end".to_owned(), "TEXT".to_owned(), 0),
                ("created_at".to_owned(), "TEXT".to_owned(), 0),
                ("updated_at".to_owned(), "TEXT".to_owned(), 0),
                ("kind".to_owned(), "TEXT".to_owned(), 0),
                ("au_by".to_owned(), "TEXT".to_owned(), 0),
                // 0033's per-field stamp columns (the time-storage
                // unification — a planned, cited pin edit; the
                // assertion's substance above is unchanged).
                ("ck_start".to_owned(), "TEXT".to_owned(), 0),
                ("start_by".to_owned(), "TEXT".to_owned(), 0),
                ("ck_end".to_owned(), "TEXT".to_owned(), 0),
                ("end_by".to_owned(), "TEXT".to_owned(), 0),
            ],
            "D-T9's seven columns plus the 0018 kind tail and 0026's au_by, entry_id the primary key"
        );
        let state = repo.load().await.expect("load");
        assert_eq!(
            state.tracking,
            taskboard_domain::TrackingState::default(),
            "an empty table folds into the default tracking state"
        );
        repo.close().await;
    }

    /// A pre-0016 database (no `command_journal` tables) upgrades
    /// cleanly: the migration re-applies as two plain `CREATE TABLE`s
    /// plus the head metadata row, and `load()` folds the empty tables
    /// into the default `JournalState` (the upgrade pin — the empty
    /// line then accepts writes).
    #[tokio::test]
    async fn migration_0016_upgrades_a_pre_journal_database() {
        let file = tempfile::Builder::new().suffix(".db").tempfile().unwrap();
        let raw = SqlitePool::connect(&format!("sqlite://{}?mode=rwc", file.path().display()))
            .await
            .expect("raw connect");
        // Simulate a pre-0016 database: run the shipped migrations, then
        // rewind the ledger below 0016 — the derived strips drop the
        // 0016 tables and every later migration's objects, and the
        // reopening open() replays 0016.. in order.
        sqlx::migrate!("./migrations")
            .run(&raw)
            .await
            .expect("migrate");
        rewind_to(&raw, 15, &[]).await.expect("rewind");
        raw.close().await;

        let repo = open(file.path(), test_connector())
            .await
            .expect("migrating open");
        let raw = sqlx::sqlite::SqliteConnectOptions::new().filename(file.path());
        let pool = sqlx::SqlitePool::connect_with(raw).await.expect("raw pool");
        let head_rows: Vec<(Option<String>,)> =
            sqlx::query_as("SELECT id FROM command_journal_head")
                .fetch_all(&pool)
                .await
                .expect("head table");
        let journal_rows: i64 = sqlx::query_scalar("SELECT count(*) FROM command_journal")
            .fetch_one(&pool)
            .await
            .expect("journal table");
        pool.close().await;
        assert_eq!(head_rows.len(), 1, "exactly one head metadata row");
        assert!(head_rows[0].0.is_none(), "the upgraded head is NULL");
        assert_eq!(journal_rows, 0, "the upgraded journal is empty");
        let state = repo.load().await.expect("load");
        assert_eq!(
            state.journal,
            taskboard_domain::JournalState::default(),
            "the empty tables fold into the default journal state"
        );
        repo.close().await;
    }
}
