// SPDX-License-Identifier: MIT OR Apache-2.0
//! #![doc(hidden)] migration-rewind test support (#877).
//!
//! Migration-upgrade fixtures simulate an old database by running the
//! shipped migrations, stripping the effects of every migration above a
//! target version, and deleting those `_sqlx_migrations` rows so the
//! next [`crate::open`] replays the real upgrade path. Before this
//! module every fixture hand-wrote its strip block — each new migration
//! forced edits to every fixture rewinding past it (the #877 failure
//! mode: the collision surfaces only as a full-suite failure, far from
//! the migration that caused it).
//!
//! [`rewind_to`] derives the mechanical strips **from the migration
//! ledger itself** (`MIGRATOR.iter()`): every `CREATE TABLE` becomes a
//! `DROP TABLE IF EXISTS`, every `ALTER TABLE … ADD COLUMN` becomes an
//! `ALTER TABLE … DROP COLUMN`, every plain `ALTER TABLE … RENAME TO`
//! becomes the name-swap inverse, applied newest-first. Effects the
//! grammar cannot invert (data backfills, column renames) are the
//! caller's [`ExtraStrip`]s. Adding a migration therefore needs
//! **zero fixture edits**: its objects land in the derived strips
//! automatically, and the `rewind_table_covers_the_ledger` canary
//! fails loudly if a statement shape falls outside the grammar.
//!
//! Corollary law: a new migration must keep its schema-touching
//! statements in the recognized shapes (`CREATE TABLE [IF NOT EXISTS]
//! <name>`, `ALTER TABLE <t> ADD [COLUMN] <c>`) or teach the grammar in
//! the same commit — the canary makes any violation a `nextest`
//! failure, not a distant fixture collision.

use sqlx::SqlitePool;
use thiserror::Error;

/// The same embedded ledger the runtime opens with; test-only, so the
/// duplicate `migrate!` invocation costs nothing at runtime.
static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!("./migrations");

/// One non-derivable rewind step: a SQL statement the ledger grammar
/// cannot invert (a data backfill, a table rename rebuild), supplied by
/// the fixture that rewinds past the migration carrying it.
#[derive(Debug, Clone)]
pub struct ExtraStrip {
    /// The statement, executed verbatim after the derived strips.
    pub sql: &'static str,
    /// Why the step exists (which migration's effect it inverts).
    pub why: &'static str,
}

/// The 0006 rename rebuild (`CREATE TABLE sync_status_new … RENAME TO
/// sync_status`) puts a per-board-shaped table under the 0001
/// singleton's name. The rename itself inverts mechanically (the
/// derived strip renames the rebuilt table BACK to `sync_status_new`),
/// but a rewind to a target below 0006 still needs the 0001 singleton
/// itself so the replayed 0006 backfill (`… JOIN sync_status ON
/// s.id = 1`) finds the shape it was written against: these steps drop
/// the rename inverse's residual and restore the legacy singleton.
pub const LEGACY_SYNC_STATUS_SINGLETON: &[ExtraStrip] = &[
    ExtraStrip {
        sql: "DROP TABLE IF EXISTS sync_status_new",
        why: "the rename inverse's residual — the derived strips renamed \
              0006's rebuilt table back to `sync_status_new` (IF EXISTS \
              keeps this a no-op for a ledger where the inverse did not run)",
    },
    ExtraStrip {
        sql: "CREATE TABLE sync_status (\
              id INTEGER PRIMARY KEY CHECK (id = 1), \
              phase TEXT NOT NULL, \
              last_error TEXT NULL, \
              last_success TEXT NULL\
              )",
        why: "the 0001 legacy singleton shape",
    },
    ExtraStrip {
        sql: "INSERT INTO sync_status (id, phase) VALUES (1, 'idle')",
        why: "the 0001 seed row",
    },
];

/// The 0033 forced-drop restores (the time-storage unification's
/// D-c3.3): schema-only `ADD COLUMN`s putting the dropped columns back
/// under their original types, so a replayed 0033 finds the columns
/// its UPDATE backfills read. Needed only when the rewinding target
/// sits BETWEEN a dropped column's birth and 0033 — below a table's
/// birth the replayed creator re-adds the columns itself, so the
/// strips must NOT run there (an `ALTER TABLE` over a dropped table
/// would fail the rewind). Strip-time value loss is invisible to a
/// fixture that inserts its pre-B rows *after* the rewind (the strips
/// restore shape, never data).
///
/// - [`TIME_STORAGE_DROPPED_COLUMNS`]: targets in `22..=32`
///   (`reflection_entries` exists since 0022, `reminder_rules`' epoch
///   column since 0020).
/// - [`REMINDER_EPOCH_COLUMN_RESTORE`]: targets in `20..=21`
///   (`reminder_rules` exists, `reflection_entries` does not).
pub const TIME_STORAGE_DROPPED_COLUMNS: &[ExtraStrip] = &[
    ExtraStrip {
        sql: "ALTER TABLE reflection_entries ADD COLUMN day TEXT",
        why: "0033 dropped the window label (the derived-window law)",
    },
    ExtraStrip {
        sql: "ALTER TABLE reflection_entries ADD COLUMN window_start TEXT",
        why: "0033 dropped the stored window opening",
    },
    ExtraStrip {
        sql: "ALTER TABLE reflection_entries ADD COLUMN window_end TEXT",
        why: "0033 dropped the stored window closing",
    },
    ExtraStrip {
        sql: "ALTER TABLE reminder_rules ADD COLUMN at_epoch_seconds INTEGER",
        why: "0033 dropped the epoch form of the at-instant",
    },
];

/// The single-column variant for targets `20..=21` (see the module
/// doc on [`TIME_STORAGE_DROPPED_COLUMNS`]).
pub const REMINDER_EPOCH_COLUMN_RESTORE: &[ExtraStrip] = &[ExtraStrip {
    sql: "ALTER TABLE reminder_rules ADD COLUMN at_epoch_seconds INTEGER",
    why: "0033 dropped the epoch form of the at-instant",
}];

/// Everything [`rewind_to`] can fail with. Derived and extra strips and
/// the ledger delete all run on the caller's pool; a failure leaves the
/// fixture database unusable by construction (the caller's `expect` is
/// the intended handling).
#[derive(Debug, Error)]
pub enum RewindError {
    /// A strip or the ledger delete failed against the database.
    #[error(transparent)]
    Sql(#[from] sqlx::Error),
}

/// One classified statement of the ledger grammar.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Parsed {
    /// `CREATE TABLE [IF NOT EXISTS] <name> …` — inverted by a
    /// `DROP TABLE IF EXISTS`.
    CreateTable { table: String },
    /// `ALTER TABLE <t> ADD [COLUMN] <c> …` — inverted by an
    /// `ALTER TABLE <t> DROP COLUMN`.
    AddColumn { table: String, column: String },
    /// `ALTER TABLE <t> DROP [COLUMN] <c>` — recognized but NOT
    /// invertible (the dropped data cannot be restored by a strip);
    /// the derivation consumes it structurally to suppress dead
    /// ADD inverses, and the canary counts it unstrippable (the
    /// rewinding fixture restores the column via an [`ExtraStrip`]).
    DropColumn { table: String, column: String },
    /// `ALTER TABLE <from> RENAME TO <to>` — inverted by the plain
    /// name-swap (`ALTER TABLE <to> RENAME TO <from>`): sqlite
    /// rewrites no rows and follower objects follow automatically, so
    /// the pure name change is the one ALTER the derivation undoes
    /// losslessly (0034's carrier; 0006's rename inverts the same
    /// way).
    RenameTable { from: String, to: String },
    /// A statement the grammar recognizes but cannot invert (data
    /// backfills, column renames): skipped by the derivation, reported
    /// by the ledger canary so rewinding fixtures know to supply an
    /// [`ExtraStrip`].
    Unstrippable,
}

/// Strip line comments (no migration string literal contains `--`, the
/// grammar's documented conservatism), split on `;`, drop empties.
fn statements(sql: &str) -> Vec<String> {
    let comment_free: String = sql
        .lines()
        .map(|line| match line.find("--") {
            Some(idx) => &line[..idx],
            None => line,
        })
        .collect::<Vec<_>>()
        .join("\n");
    comment_free
        .split(';')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Classify one statement. Anything outside the two invertible shapes
/// and the known benign keywords is `None` — the canary's loud failure,
/// never a silent guess.
fn parse_statement(statement: &str) -> Option<Parsed> {
    let tokens: Vec<&str> = statement.split_whitespace().collect();
    let upper: Vec<String> = tokens.iter().map(|t| t.to_ascii_uppercase()).collect();
    let head = |names: &[&str]| {
        upper.len() >= names.len() && upper.iter().zip(names).all(|(token, name)| token == name)
    };
    if head(&["CREATE", "TABLE"]) {
        let name = upper
            .iter()
            .skip(2)
            .position(|t| t != "IF" && t != "NOT" && t != "EXISTS")
            .map(|offset| unquote(tokens[offset + 2]));
        return name.map(|table| Parsed::CreateTable { table });
    }
    if head(&["ALTER", "TABLE"]) && upper.get(3).map(String::as_str) == Some("ADD") {
        let column_index = if upper.get(4).map(String::as_str) == Some("COLUMN") {
            5
        } else {
            4
        };
        return upper.get(column_index).map(|_| Parsed::AddColumn {
            table: unquote(tokens[2]),
            column: unquote(tokens[column_index]),
        });
    }
    if head(&["ALTER", "TABLE"]) && upper.get(3).map(String::as_str) == Some("DROP") {
        // A `DROP [COLUMN]` discards data no derived strip can restore
        // (0033 is the first carrier — the time-storage unification):
        // recognized for the derivation's bookkeeping, unstrippable for
        // the fixture (which names an [`ExtraStrip`] restoring the
        // column schema-only).
        let column_index = if upper.get(4).map(String::as_str) == Some("COLUMN") {
            5
        } else {
            4
        };
        return upper.get(column_index).map(|_| Parsed::DropColumn {
            table: unquote(tokens[2]),
            column: unquote(tokens[column_index]),
        });
    }
    if head(&["ALTER", "TABLE"])
        && upper.get(3).map(String::as_str) == Some("RENAME")
        && upper.get(4).map(String::as_str) == Some("TO")
        && upper.len() >= 6
    {
        return Some(Parsed::RenameTable {
            from: unquote(tokens[2]),
            to: unquote(tokens[5]),
        });
    }
    if head(&["ALTER", "TABLE"]) && upper.iter().any(|t| t == "RENAME") {
        // Every other RENAME shape — `RENAME COLUMN c TO n`, a bare
        // target-less RENAME — stays unstrippable (recognized-benign,
        // never a guess).
        return Some(Parsed::Unstrippable);
    }
    if head(&["CREATE", "INDEX"])
        || head(&["UPDATE"])
        || head(&["INSERT"])
        || head(&["DELETE"])
        || head(&["DROP"])
    {
        return Some(Parsed::Unstrippable);
    }
    None
}

/// The ledger spells identifiers bare (project convention: no quoted or
/// bracketed identifiers); a quoted name arriving here is a grammar
/// violation the canary surfaces.
fn unquote(name: &str) -> String {
    name.trim_matches(|c| c == '"' || c == '`' || c == '[' || c == ']')
        .to_owned()
}

/// The derived strip statements for every migration above `target`,
/// newest first. Recognized-but-unstrippable statements are skipped —
/// their fixtures carry [`ExtraStrip`]s. A column the ledger itself
/// drops above the target (the drop-column era, 0033 onward) loses its
/// ADD inverse: the drop already removed it from the fixture database,
/// and a second `DROP COLUMN` would fail the rewind — the grammar
/// reads the ledger's whole segment, not statement-by-statement.
fn mechanical_strips(target: i64) -> Vec<String> {
    // The (table, column) pairs the ledger segment above `target`
    // drops; their ADD inverses are dead.
    let dropped: std::collections::HashSet<(String, String)> = MIGRATOR
        .iter()
        .filter(|m| m.version > target)
        .flat_map(|m| statements(m.sql.as_ref()))
        .filter_map(|statement| match parse_statement(&statement) {
            Some(Parsed::DropColumn { table, column }) => Some((table, column)),
            _ => None,
        })
        .collect();
    let mut strips = Vec::new();
    for migration in MIGRATOR.iter().filter(|m| m.version > target).rev() {
        for statement in statements(migration.sql.as_ref()) {
            match parse_statement(&statement) {
                Some(Parsed::CreateTable { table }) => {
                    strips.push(format!("DROP TABLE IF EXISTS {table}"));
                }
                Some(Parsed::AddColumn { table, column }) => {
                    if dropped.contains(&(table.clone(), column.clone())) {
                        continue;
                    }
                    strips.push(format!("ALTER TABLE {table} DROP COLUMN {column}"));
                }
                Some(Parsed::RenameTable { from, to }) => {
                    strips.push(format!("ALTER TABLE {to} RENAME TO {from}"));
                }
                Some(Parsed::DropColumn { .. } | Parsed::Unstrippable) | None => {}
            }
        }
    }
    strips
}

/// Rewinds the pool's database to the state a `target`-era database
/// would have been in: every migration above `target` is stripped
/// (derived from the ledger, applied newest-first) and its
/// `_sqlx_migrations` row deleted, so the next `MIGRATOR.run` replays
/// everything above `target` in order against the stripped schema.
/// Non-derivable effects ride `extra`, executed after the derived
/// strips, in slice order.
pub async fn rewind_to(
    pool: &SqlitePool,
    target: i64,
    extra: &[ExtraStrip],
) -> Result<(), RewindError> {
    for statement in mechanical_strips(target) {
        // Audited: every statement is derived from the crate's own
        // embedded migration ledger — a `DROP TABLE IF EXISTS` or an
        // `ALTER TABLE … DROP COLUMN` over a migration-owned object;
        // no user data in reach.
        sqlx::query(sqlx::AssertSqlSafe(statement))
            .execute(pool)
            .await?;
    }
    for step in extra {
        sqlx::query(sqlx::AssertSqlSafe(step.sql))
            .execute(pool)
            .await?;
    }
    sqlx::query("DELETE FROM _sqlx_migrations WHERE version > ?")
        .bind(target)
        .execute(pool)
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The grammar classifies the invertible shapes (both spellings of
    /// `ADD COLUMN`, the `IF NOT EXISTS` table form, the plain
    /// `RENAME TO` — 0006's rename and 0034's —, comment clutter).
    #[test]
    fn parses_the_invertible_shapes() {
        assert_eq!(
            parse_statement("CREATE TABLE boards (id TEXT PRIMARY KEY NOT NULL)"),
            Some(Parsed::CreateTable {
                table: "boards".to_owned()
            })
        );
        assert_eq!(
            parse_statement("CREATE TABLE IF NOT EXISTS habits (habit_id TEXT NOT NULL)"),
            Some(Parsed::CreateTable {
                table: "habits".to_owned()
            })
        );
        assert_eq!(
            parse_statement("ALTER TABLE boards ADD COLUMN ck_title TEXT NOT NULL DEFAULT 'x'"),
            Some(Parsed::AddColumn {
                table: "boards".to_owned(),
                column: "ck_title".to_owned()
            })
        );
        assert_eq!(
            parse_statement("ALTER TABLE task_labels\n    ADD COLUMN ck_membership TEXT NOT NULL"),
            Some(Parsed::AddColumn {
                table: "task_labels".to_owned(),
                column: "ck_membership".to_owned()
            })
        );
        // The plain table rename is invertible from/to (relocated from
        // `classifies_unstrippable_shapes` when 0034 taught the
        // grammar the name-swap inverse; AGENTS §5's never-weaken law
        // — relocation plus a stricter pin).
        assert_eq!(
            parse_statement("ALTER TABLE sync_status_new RENAME TO sync_status"),
            Some(Parsed::RenameTable {
                from: "sync_status_new".to_owned(),
                to: "sync_status".to_owned(),
            })
        );
        assert_eq!(
            parse_statement("ALTER TABLE sync_metadata RENAME TO validators"),
            Some(Parsed::RenameTable {
                from: "sync_metadata".to_owned(),
                to: "validators".to_owned(),
            })
        );
    }

    /// The known benign shapes classify unstrippable, never
    /// unrecognized: data backfills, plain drops, and every RENAME
    /// shape that is not the invertible plain `RENAME TO` (the column
    /// rename and the bare target-less form — recognized-benign, never
    /// a guess) — including the `ALTER TABLE … DROP [COLUMN]` shape
    /// 0033 introduced (the grammar recognizes it so rewinding fixtures
    /// know to supply the column-restoring [`ExtraStrip`]s; a derived
    /// strip cannot restore dropped data).
    #[test]
    fn classifies_unstrippable_shapes() {
        assert_eq!(
            parse_statement("ALTER TABLE tasks RENAME COLUMN title TO heading"),
            Some(Parsed::Unstrippable)
        );
        assert_eq!(
            parse_statement("ALTER TABLE tasks RENAME"),
            Some(Parsed::Unstrippable)
        );
        assert_eq!(
            parse_statement("ALTER TABLE reflection_entries DROP COLUMN day"),
            Some(Parsed::DropColumn {
                table: "reflection_entries".to_owned(),
                column: "day".to_owned(),
            })
        );
        assert_eq!(
            parse_statement("ALTER TABLE reminder_rules      DROP COLUMN at_epoch_seconds"),
            Some(Parsed::DropColumn {
                table: "reminder_rules".to_owned(),
                column: "at_epoch_seconds".to_owned(),
            })
        );
        assert_eq!(
            parse_statement(
                "UPDATE outbox SET op_kind = 'update_board' WHERE op_kind = 'rename_board'"
            ),
            Some(Parsed::Unstrippable)
        );
        assert_eq!(
            parse_statement("INSERT INTO sync_status_new (board) SELECT id FROM boards"),
            Some(Parsed::Unstrippable)
        );
        assert_eq!(
            parse_statement("DROP TABLE sync_status"),
            Some(Parsed::Unstrippable)
        );
    }

    /// Statements outside the grammar are `None` — the canary's loud
    /// signal, never a silent guess. The ALTER TABLE fall-through is
    /// pinned too: a shape that is neither ADD COLUMN, DROP COLUMN,
    /// nor RENAME must reach the grammar's end and classify `None`
    /// (an unknown ALTER variant must trip the canary loudly, not
    /// masquerade as a recognized unstrippable).
    #[test]
    fn foreign_shapes_do_not_parse() {
        assert_eq!(parse_statement("VACUUM"), None);
        assert_eq!(parse_statement("PRAGMA journal_mode = wal"), None);
        assert_eq!(
            parse_statement("ALTER TABLE boards ALTER COLUMN color SET DEFAULT '0000ff'"),
            None
        );
    }

    /// Comments and statement splits behave: a commented-out statement
    /// is not a statement.
    #[test]
    fn comments_are_stripped_before_splitting() {
        assert_eq!(statements("-- only a comment\n"), Vec::<String>::new());
        assert_eq!(
            statements(
                "ALTER TABLE t ADD COLUMN a TEXT; -- trailing\nALTER TABLE t ADD COLUMN b TEXT;"
            ),
            vec![
                "ALTER TABLE t ADD COLUMN a TEXT".to_owned(),
                "ALTER TABLE t ADD COLUMN b TEXT".to_owned(),
            ]
        );
    }

    /// The standing canary (D-877-d): every statement of every ledger
    /// migration must classify — an unclassifiable shape fails here,
    /// at the migration that introduced it, instead of surfacing as a
    /// distant fixture collision at full-suite time (the #877 failure
    /// mode). A migration carrying unstrippable statements is legal but
    /// must be one a rewinding fixture can name an [`ExtraStrip`] for.
    #[test]
    fn rewind_table_covers_the_ledger() {
        let mut unstrippable: Vec<(i64, usize)> = Vec::new();
        for migration in MIGRATOR.iter() {
            let ledger_statements = statements(migration.sql.as_ref());
            let unclassified: Vec<&str> = ledger_statements
                .iter()
                .map(String::as_str)
                .filter(|s| parse_statement(s).is_none())
                .collect();
            assert!(
                unclassified.is_empty(),
                "migration {:06}_{} carries statements outside the rewind grammar \
                 ({}): teach the grammar in this commit or list the fixture \
                 ExtraStrip it needs",
                migration.version,
                migration.description,
                unclassified.join(" ; "),
            );
            let count = ledger_statements
                .iter()
                .filter(|s| {
                    matches!(
                        parse_statement(s),
                        Some(Parsed::Unstrippable | Parsed::DropColumn { .. })
                    )
                })
                .count();
            if count > 0 {
                unstrippable.push((migration.version, count));
            }
        }
        // The known unstrippable carriers, pinned so a grammar widening
        // that silently stops flagging them is visible: 0001's seed
        // row, 0003/0005/0009/0021's data backfills, 0016's head row,
        // 0032's habit-event index (the stage-1 plan's D-RW — a
        // planned, cited edit; the CREATE INDEX classifies Unstrippable
        // and rewinding fixtures need no ExtraStrip for it, the derived
        // DROP TABLEs take the index with its table), 0033's eight
        // (four UPDATE backfills + the four forced DROP COLUMNs of the
        // time-storage unification's D-c3 — a planned, cited edit; the
        // stage-1 plan's `(33, 4)` named the drops only, the canary's
        // ledger-wide count includes the backfills; a fixture rewinding
        // past 33 restores the dropped columns schema-only via
        // [`TIME_STORAGE_DROPPED_COLUMNS`], the stage-1 plan D-c3.3).
        // 0006's count dropped `(6, 3)` → `(6, 2)` when 0034 taught the
        // grammar the plain-rename inverse (its RENAME stopped being
        // unstrippable; the CREATE + INSERT..SELECT pair stays) — a
        // planned, cited edit; 0034 itself adds NO carrier (ADD COLUMN
        // and RENAME TO are both invertible now).
        assert_eq!(
            unstrippable,
            vec![
                (1, 2),
                (3, 1),
                (5, 1),
                (6, 2),
                (9, 1),
                (16, 1),
                (21, 1),
                (32, 1),
                (33, 8)
            ],
            "the ledger's unstrippable-statement carriers changed; every \
             fixture rewinding past these versions needs its ExtraStrip \
             list re-checked"
        );
    }

    /// The derived strips invert a table rename (0034's pair — the
    /// module's "adding a migration needs zero fixture edits" law):
    /// the list for a target just below 0034 is exactly the ADD
    /// inverse and the name-swap, newest-first. The name-swap text is
    /// pinned verbatim — a from/to swap would silently rewind wrong
    /// (the rebuilt names would collide with the replayed CREATE).
    #[test]
    fn derivation_inverts_a_table_rename() {
        assert_eq!(
            mechanical_strips(33),
            vec![
                "ALTER TABLE habits DROP COLUMN ck_board".to_owned(),
                "ALTER TABLE validators RENAME TO sync_metadata".to_owned(),
            ],
        );
    }

    /// The derived-strip cascade for a pre-0015 target pin: 0015's
    /// table, 0018's kind column on it, and 0021's board column on the
    /// 0018 table all derive from the ledger, newest first.
    #[test]
    fn derivation_produces_the_0015_0018_0021_cascade() {
        let strips = mechanical_strips(14);
        let find = |needle: &str| {
            strips
                .iter()
                .position(|s| s == needle)
                .unwrap_or_else(|| panic!("{needle} missing from the derived strips"))
        };
        let table = find("DROP TABLE IF EXISTS time_entries");
        let kind = find("ALTER TABLE time_entries DROP COLUMN kind");
        let board = find("ALTER TABLE break_rules DROP COLUMN board_id");
        assert!(
            table > kind && kind > board,
            "newest-first ordering violated: table@{table}, kind@{kind}, board@{board}"
        );
    }
}
