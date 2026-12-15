-- 0034_habit_board_clock: the habit board LWW stamp (#1766 chunk 2,
-- parent D7) and the #140 validator-table rename, one ledger entry.
--
-- Additive-only per ADR 0005 (shipped migrations are immutable; this
-- file is new, no existing file edited):
--   * `ck_board` is nullable and read through the epoch COALESCE
--     exactly like `ck_scheduled_days`/`ck_reminder`
--     (0028_habit_skip_pause.sql:7-8 and 0029_habit_schedule_reminder.sql
--     are the shapes): a pre-0034 row's NULL decodes the epoch stamp
--     and loses every board duel alike — the read-side default IS the
--     backfill, so this file deliberately carries NO UPDATE statement
--     (a whole-table UPDATE would need the explicit `WHERE 1 = 1`
--     intent marker; 0033 is the precedent). A future backfill here
--     must follow that rule.
--   * the rename is a plain `ALTER TABLE … RENAME TO`: sqlite rewrites
--     no rows, and no index, trigger, view, or foreign key in this
--     ledger hangs off the table, so the pure name change is the one
--     ALTER that is natively lossless. It retires the
--     `sync_metadata`-vs-validator-types mismatch (#140); validator
--     KEYS are free-form TEXT and need no shape change.

ALTER TABLE habits ADD COLUMN ck_board TEXT;
ALTER TABLE sync_metadata RENAME TO validators;
