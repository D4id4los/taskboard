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
-- The backfills are whole-table by design; the tautological WHERE states
-- that intent (and satisfies SQLS-E10/plsql:DeleteOrUpdateWithoutWhereCheck).
UPDATE time_entries SET ck_start = updated_at, ck_end = updated_at,
                         start_by = au_by,     end_by = au_by
WHERE 1 = 1;

ALTER TABLE habit_time_entries  ADD COLUMN ck_start TEXT;
ALTER TABLE habit_time_entries  ADD COLUMN start_by TEXT;
ALTER TABLE habit_time_entries  ADD COLUMN ck_end   TEXT;
ALTER TABLE habit_time_entries  ADD COLUMN end_by   TEXT;
UPDATE habit_time_entries SET ck_start = updated_at, ck_end = updated_at,
                               start_by = au_by,     end_by = au_by
WHERE 1 = 1;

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
