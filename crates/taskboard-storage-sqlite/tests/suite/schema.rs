// SPDX-License-Identifier: MIT OR Apache-2.0
//! Lockstep assertion 2 (#244, D-F3): the migrated `tasks` schema
//! matches the domain's `TASK_FIELDS` manifest column-for-column, plus
//! the 0007 default-inheritance and corrupt-decode semantics.

use std::collections::{BTreeMap, BTreeSet};

use sqlx::{Row, SqlitePool};
use taskboard_domain::entities::{BoardClocks, Effort, TASK_FIELDS, Task, TaskClocks};
use taskboard_domain::ids::{StackId, TaskId};
use taskboard_domain::persistence::{
    DecodeReason, DecodeStage, PersistenceAction, RepositoryError, StateRepository,
};

use crate::common::FileDb;

async fn task_columns(db: &SqlitePool) -> BTreeSet<String> {
    let rows = sqlx::query("PRAGMA table_info(tasks)")
        .fetch_all(db)
        .await
        .expect("table_info");
    rows.iter()
        .map(|row| row.get::<String, _>("name"))
        .collect()
}

/// The one non-clock task column per manifest row that is not verbatim:
/// `order` is `sort_order`, `labels` is the link table (asserted
/// separately), `position` names both `stack` and `order`.
fn expected_value_columns() -> BTreeSet<String> {
    let mut cols = BTreeSet::new();
    for (_, fields, _) in TASK_FIELDS {
        for field in *fields {
            let column = match *field {
                "order" => "sort_order".to_string(),
                other => other.to_string(),
            };
            cols.insert(column);
        }
    }
    cols
}

#[tokio::test]
async fn tasks_schema_matches_the_task_fields_manifest() {
    let mut db = FileDb::new().await;
    let pool = SqlitePool::connect(&format!("sqlite://{}", db.path().display()))
        .await
        .expect("raw connection");

    let columns = task_columns(&pool).await;

    // The ck_* columns are exactly the manifest's clock set.
    let ck_columns: BTreeSet<String> = columns
        .iter()
        .filter(|c| c.starts_with("ck_"))
        .map(|c| c.strip_prefix("ck_").expect("prefix").to_string())
        .collect();
    let manifest_clocks: BTreeSet<String> = TASK_FIELDS
        .iter()
        .map(|(clock, _, _)| (*clock).to_string())
        .collect();
    // `ck_labels` is vestigial since 0012 (the membership map owns the
    // label clocks): NOT NULL without a DEFAULT keeps the column in every
    // INSERT, but it is never read again (ADR 0005: additive-only).
    let mut ck_columns = ck_columns;
    ck_columns.remove("labels");
    assert_eq!(ck_columns, manifest_clocks);

    // One value column per manifest task field (with the documented
    // `order` → `sort_order` mapping); `labels` rides the link table.
    let mut expected = expected_value_columns();
    expected.remove("labels");
    assert!(
        expected.is_subset(&columns),
        "missing value columns: {expected:?}"
    );

    // The label memberships ride `task_labels` with exactly
    // (task, label, state, ck_membership) — the OR-set columns (#129).
    let label_rows = sqlx::query("PRAGMA table_info(task_labels)")
        .fetch_all(&pool)
        .await
        .expect("table_info");
    let label_columns: BTreeSet<String> = label_rows
        .iter()
        .map(|row| row.get::<String, _>("name"))
        .collect();
    assert_eq!(
        label_columns,
        BTreeSet::from([
            "task".to_string(),
            "label".to_string(),
            "state".to_string(),
            "ck_membership".to_string(),
        ])
    );

    // The rule-clock column exists (D-S9's reserved slot); the codec
    // deliberately does not read or write it until the wiring chunk.
    let rule_rows = sqlx::query("PRAGMA table_info(reminder_rules)")
        .fetch_all(&pool)
        .await
        .expect("table_info");
    let rule_columns: BTreeSet<String> = rule_rows
        .iter()
        .map(|row| row.get::<String, _>("name"))
        .collect();
    assert!(rule_columns.contains("updated_at"));

    pool.close().await;
    db.close().await;
}

/// The 0034 column sets are pinned exactly (the stage-1 plan's
/// catalogue #3): the stamp pairs on the entry tables, the pause legs
/// on habits, the board stamp, the journaling instant replacing the
/// stored-window triple, the text at-instant replacing the epoch
/// column, and the renamed `validators` set — no extras, no leftovers
/// (the `paused_until`/`pause_until` near-name collision is deliberate
/// and ruled; this pin is the typo net). The name tracks the newest
/// migration exactly like `connect.rs`'s applied-count literal.
#[tokio::test]
#[allow(clippy::too_many_lines)] // six pinned column sets are the pin's substance
async fn migration_0034_column_sets_are_pinned() {
    // The table-name probe (the PRAGMA argument cannot bind; the
    // allowlist guard is the audit).
    async fn columns(pool: &SqlitePool, table: &str) -> BTreeSet<String> {
        // Audited: the table name is this test's own literal set (never
        // user data) — PRAGMA cannot bind its argument.
        assert!(
            table.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'),
            "table names are test literals"
        );
        let rows = sqlx::query(sqlx::AssertSqlSafe(format!("PRAGMA table_info({table})")))
            .fetch_all(pool)
            .await
            .expect("table_info");
        rows.iter()
            .map(|row| row.get::<String, _>("name"))
            .collect()
    }
    let mut db = FileDb::new().await;
    let pool = SqlitePool::connect(&format!("sqlite://{}", db.path().display()))
        .await
        .expect("raw connection");
    assert_eq!(
        columns(&pool, "time_entries").await,
        BTreeSet::from([
            "entry_id".into(),
            "task_id".into(),
            "task_title".into(),
            "start".into(),
            "end".into(),
            "created_at".into(),
            "updated_at".into(),
            "kind".into(),
            "au_by".into(),
            "ck_start".into(),
            "start_by".into(),
            "ck_end".into(),
            "end_by".into(),
        ]),
    );
    assert_eq!(
        columns(&pool, "habit_time_entries").await,
        BTreeSet::from([
            "entry_id".into(),
            "habit_id".into(),
            "habit_title".into(),
            "start".into(),
            "end".into(),
            "created_at".into(),
            "updated_at".into(),
            "au_by".into(),
            "ck_start".into(),
            "start_by".into(),
            "ck_end".into(),
            "end_by".into(),
        ]),
    );
    assert_eq!(
        columns(&pool, "habits").await,
        BTreeSet::from([
            "habit_id".into(),
            "board_id".into(),
            "title".into(),
            "description".into(),
            "target".into(),
            "sort_order".into(),
            "anchor_time".into(),
            "anchor_day".into(),
            "paused_until".into(),
            "scheduled_days".into(),
            "reminder".into(),
            "ck_title".into(),
            "ck_target".into(),
            "ck_order".into(),
            "ck_anchor_time".into(),
            "ck_description".into(),
            "ck_anchor_day".into(),
            "ck_paused_until".into(),
            "ck_scheduled_days".into(),
            "ck_reminder".into(),
            "ck_board".into(),
            "ck_deleted".into(),
            "deleted".into(),
            "continued_from".into(),
            "au_by".into(),
            "pause_from".into(),
            "pause_until".into(),
        ]),
    );
    assert_eq!(
        columns(&pool, "reflection_entries").await,
        BTreeSet::from([
            "entry_id".into(),
            "cadence".into(),
            "at".into(),
            "text".into(),
            "mood".into(),
            "energy".into(),
            "flags".into(),
            "extra_flags".into(),
            "created_at".into(),
            "updated_at".into(),
            "deleted".into(),
        ]),
    );
    assert_eq!(
        columns(&pool, "reminder_rules").await,
        BTreeSet::from([
            "rule_id".into(),
            "task_id".into(),
            "offset_seconds".into(),
            "kind".into(),
            "at_rfc3339".into(),
            "insistence".into(),
            "created_at".into(),
            "updated_at".into(),
            "au_by".into(),
        ]),
    );
    // The 0034 rename retires the `sync_metadata` mismatch (#140): the
    // validator set is exact, and the legacy name is gone from the
    // schema entirely.
    assert_eq!(
        columns(&pool, "validators").await,
        BTreeSet::from(["key".into(), "etag".into(), "last_modified".into()]),
    );
    let legacy_tables: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'sync_metadata'",
    )
    .fetch_one(&pool)
    .await
    .expect("sqlite_master probe");
    assert_eq!(legacy_tables.0, 0, "sync_metadata is renamed away");
    pool.close().await;
    db.close().await;
}

#[tokio::test]
async fn insert_without_the_family_columns_inherits_epoch_defaults() {
    let mut db = FileDb::new().await;
    let pool = SqlitePool::connect(&format!("sqlite://{}", db.path().display()))
        .await
        .expect("raw connection");
    // A raw pre-family INSERT (the 0006-and-older writer shape): the
    // epoch defaults must make every remote stamp win, bit-for-bit.
    // Board and stack parents first — the raw path bypasses the repo's
    // referential assembly on purpose.
    db.repo()
        .apply(vec![
            PersistenceAction::UpsertBoard(board()),
            PersistenceAction::UpsertStack(stack()),
        ])
        .await
        .expect("parents");
    sqlx::query(
        r"INSERT INTO tasks (id, stack, title, description, sort_order, archived, deleted,
                             ck_title, ck_description, ck_duedate, ck_done, ck_position,
                             ck_labels, ck_archived, ck_deleted)
           VALUES ('00000000-0000-0000-0000-00000000beef', '00000000-0000-0000-0000-00000000feed',
                   't', 'd', 1, 0, 0,
                   '0001-01-01T00:00:00+00:00', '0001-01-01T00:00:00+00:00',
                   '0001-01-01T00:00:00+00:00', '0001-01-01T00:00:00+00:00',
                   '0001-01-01T00:00:00+00:00', '0001-01-01T00:00:00+00:00',
                   '0001-01-01T00:00:00+00:00', '0001-01-01T00:00:00+00:00')",
    )
    .execute(&pool)
    .await
    .expect("raw insert");
    pool.close().await;

    let state = db.repo().load().await.expect("load");
    let task = state
        .tasks
        .values()
        .find(|t| t.title == "t")
        .expect("task loaded");
    assert_eq!(task.scheduled, None);
    assert_eq!(task.effort, None);
    assert_eq!(task.importance, None);
    assert_eq!(task.urgency, None);
    assert_eq!(task.recur, None);
    assert_eq!(task.clocks.scheduled, BoardClocks::epoch());
    assert_eq!(task.clocks.effort, BoardClocks::epoch());
    assert_eq!(task.clocks.importance, BoardClocks::epoch());
    assert_eq!(task.clocks.urgency, BoardClocks::epoch());
    assert_eq!(task.clocks.recur, BoardClocks::epoch());
    db.close().await;
}

fn sample_rule() -> taskboard_domain::recur::RecurRule {
    taskboard_domain::recur::RecurRule {
        series: taskboard_domain::SeriesId::from_uuid(uuid::Uuid::from_u128(0x5e)),
        anchor: chrono::NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
        pattern: taskboard_domain::recur::RecurPattern::Daily {
            every: taskboard_domain::recur::EveryDays::new(2).unwrap(),
        },
        bound: taskboard_domain::recur::RecurBound::None,
        continued_from: None,
        paused_until: None,
        pause_span: None,
    }
}

fn board() -> taskboard_domain::entities::Board {
    taskboard_domain::entities::Board {
        id: taskboard_domain::ids::BoardId::from(uuid::Uuid::from_u128(0xb0a5)),
        remote: None,
        title: "b".into(),
        color: taskboard_domain::entities::Color::new("0000ff"),
        archived: false,
        deleted: false,
        clocks: taskboard_domain::entities::BoardClocks {
            title: BoardClocks::epoch(),
            color: BoardClocks::epoch(),
            archived: BoardClocks::epoch(),
            deleted: BoardClocks::epoch(),
        },
        authors: taskboard_domain::entities::BoardAuthors::default(),
        remote_seen: None,
    }
}

fn stack() -> taskboard_domain::entities::Stack {
    taskboard_domain::entities::Stack {
        id: StackId::from(uuid::Uuid::from_u128(0xfeed)),
        remote: None,
        board: taskboard_domain::ids::BoardId::from(uuid::Uuid::from_u128(0xb0a5)),
        title: "s".into(),
        order: 1,
        archived: false,
        deleted: false,
        clocks: taskboard_domain::entities::StackClocks {
            title: BoardClocks::epoch(),
            order: BoardClocks::epoch(),
            deleted: BoardClocks::epoch(),
        },
        authors: taskboard_domain::entities::StackAuthors::default(),
        remote_seen: None,
    }
}

/// One epoch-clocked task under a seeded stack id; tests overwrite the
/// field under test.
fn minimal_task() -> Task {
    Task {
        id: TaskId::from(uuid::Uuid::from_u128(1)),
        remote: None,
        title: "t".into(),
        description: String::new(),
        duedate: None,
        scheduled: None,
        done: None,
        stack: StackId::from(uuid::Uuid::from_u128(0xfeed)),
        order: 0,
        label_memberships: BTreeMap::new(),
        effort: None,
        importance: None,
        urgency: None,
        recur: None,
        kind: taskboard_domain::entities::TaskKind::Standard,

        archived: false,
        deleted: false,
        clocks: TaskClocks {
            title: BoardClocks::epoch(),
            description: BoardClocks::epoch(),
            duedate: BoardClocks::epoch(),
            scheduled: BoardClocks::epoch(),
            done: BoardClocks::epoch(),
            position: BoardClocks::epoch(),
            effort: BoardClocks::epoch(),
            importance: BoardClocks::epoch(),
            urgency: BoardClocks::epoch(),
            recur: BoardClocks::epoch(),
            kind: BoardClocks::epoch(),

            archived: BoardClocks::epoch(),
            deleted: BoardClocks::epoch(),
        },
        authors: taskboard_domain::entities::TaskAuthors::default(),
        remote_seen: None,
        remote_baseline: None,
    }
}

#[tokio::test]
async fn effort_beyond_the_i64_fence_is_a_typed_corruption() {
    let mut db = FileDb::new().await;
    let mut task = minimal_task();
    task.effort = Some(Effort::new(u64::MAX));
    let err = db
        .repo()
        .apply(vec![PersistenceAction::UpsertTask(task)])
        .await
        .expect_err("overflow rejected");
    assert!(matches!(err, RepositoryError::Corrupted(_)));
    db.close().await;
}

#[tokio::test]
async fn unknown_level_text_in_the_db_is_a_typed_corruption() {
    let mut db = FileDb::new().await;
    let mut task = minimal_task();
    task.importance = Some(taskboard_domain::entities::Importance::Normal);
    seed(&mut db, task).await;
    let pool = SqlitePool::connect(&format!("sqlite://{}", db.path().display()))
        .await
        .expect("raw connection");
    sqlx::query("UPDATE tasks SET importance = 'apocalyptic', urgency = NULL WHERE id = ?1")
        .bind(uuid_of_first_task(&pool).await)
        .execute(&pool)
        .await
        .expect("corrupting update");
    pool.close().await;

    let err = db.repo().load().await.expect_err("corrupt decode");
    assert!(matches!(err, RepositoryError::Corrupted(_)));
    db.close().await;
}

#[tokio::test]
async fn corrupt_recur_json_in_the_db_is_a_typed_corruption() {
    let mut db = FileDb::new().await;
    let mut task = minimal_task();
    task.recur = Some(sample_rule());
    seed(&mut db, task).await;
    let pool = SqlitePool::connect(&format!("sqlite://{}", db.path().display()))
        .await
        .expect("raw connection");
    sqlx::query("UPDATE tasks SET recur = '{\"every\": 0}' WHERE id = ?1")
        .bind(uuid_of_first_task(&pool).await)
        .execute(&pool)
        .await
        .expect("corrupting update");
    pool.close().await;

    let err = db.repo().load().await.expect_err("corrupt decode");
    assert!(matches!(err, RepositoryError::Corrupted(_)));
    db.close().await;
}

#[tokio::test]
async fn negative_effort_text_in_the_db_is_a_typed_corruption() {
    let mut db = FileDb::new().await;
    let mut task = minimal_task();
    task.effort = Some(Effort::new(900));
    seed(&mut db, task).await;
    let pool = SqlitePool::connect(&format!("sqlite://{}", db.path().display()))
        .await
        .expect("raw connection");
    sqlx::query("UPDATE tasks SET effort = -5 WHERE id = ?1")
        .bind(uuid_of_first_task(&pool).await)
        .execute(&pool)
        .await
        .expect("corrupting update");
    pool.close().await;

    let err = db.repo().load().await.expect_err("corrupt decode");
    assert!(matches!(err, RepositoryError::Corrupted(_)));
    db.close().await;
}

#[tokio::test]
async fn foreign_key_violation_on_apply_is_typed_rejected() {
    let mut db = FileDb::new().await;
    // Inserting a stack without its parent board violates the FK constraint:
    // SQLite refuses the batch as Rejected (not Corrupted), leaving the
    // persisted database intact (ADR 0023).
    let err = db
        .repo()
        .apply(vec![PersistenceAction::UpsertStack(stack())])
        .await
        .expect_err("missing parent board violates FK");
    match err {
        RepositoryError::Rejected(detail) => {
            assert_eq!(detail.stage, Some(DecodeStage::Invariant));
            assert_eq!(detail.reason, Some(DecodeReason::ConstraintViolation));
        }
        other => panic!("expected RepositoryError::Rejected, got {other:?}"),
    }
    assert!(
        db.repo().load().await.is_ok(),
        "database stays intact after rejected write"
    );
    db.close().await;
}

/// Seeds the parent board + stack, then the task under test.
async fn seed(db: &mut FileDb, task: Task) {
    db.repo()
        .apply(vec![
            PersistenceAction::UpsertBoard(board()),
            PersistenceAction::UpsertStack(stack()),
            PersistenceAction::UpsertTask(task),
        ])
        .await
        .expect("seed");
}

async fn uuid_of_first_task(pool: &SqlitePool) -> String {
    let row = sqlx::query("SELECT id FROM tasks ORDER BY id LIMIT 1")
        .fetch_one(pool)
        .await
        .expect("seeded task");
    row.get::<String, _>("id")
}
