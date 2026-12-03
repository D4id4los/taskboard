# Batch 3c-a Implementation Plan: `RepositoryError::Rejected` (#139), `outbox.rs` Doc (#1384), and Files Habit-Time Lane (#1363)

- **Date:** 2026-12-03
- **Branch:** `refactor/domain-repo-error-rejected-and-outbox-doc`
- **Worktree:** `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-refactor-domain-repo-error-rejected-and-outbox-doc`
- **Issues:** `#139` (ruling 30b, confirmed Q41), `#1384` (ruling 32a), `#1363` (ruling 64a)
- **UX Journey Plan:** Not required — purely internal domain/storage/sync/documentation work with zero user-visible changes.

---

## 1. Scope & Operator Rulings

This batch bundles three small, independent internal items on a single branch:

1. **`#139` (ruling 30b, confirmed Q41):** Add `RepositoryError::Rejected` to distinguish write-time constraint/validation rejections from persisted-data `Corrupted` errors, update `taskboard-storage-sqlite::error::repo_error` to map SQLite constraint violations (`UniqueViolation`, `ForeignKeyViolation`, `NotNullViolation`, `CheckViolation`) to `RepositoryError::Rejected`, and document the semantic boundary in **ADR 0023** (`docs/adr/0023-repository-error-rejected-vs-corrupted.org`).
2. **`#1384` (ruling 32a):** Reconcile `PendingOp::owning_board` rustdoc in `crates/taskboard-domain/src/outbox.rs` (~lines 238–250) with the actual synthetic-completion posture implemented by `drain_orphans_only` in `crates/taskboard-sync-files-nextcloud/src/board_cycle.rs` (lines 1280–1324): wiped-board ref-deletes complete synthetically in the files zero-board drain rather than materializing wire deletes, with the recorded rationale.
3. **`#1363` (ruling 64a):** Wire `taskboard_domain::appdata::habit_time_entries_for` in `crates/taskboard-sync-files-nextcloud/src/board_cycle.rs` (`sections_document`, around line 1728) so the files connector emits the `habit-time-entries` section, and add a two-device round-trip test in `board_cycle.rs` proving habit time entries sync cleanly between devices over `FakeFilesTransport`.

---

## 2. Detailed Design

### 2.1 `#139`: `RepositoryError::Rejected` + ADR 0023

#### Semantic Boundary (ADR 0023)
Create `docs/adr/0023-repository-error-rejected-vs-corrupted.org` (matching the Org-mode format of `docs/adr/0022-*.org`):
- **`RepositoryError::Unavailable`**: Transient backend failure (IO, busy/locked, dropped actor channel, non-constraint `sqlx::Error::Database` such as syntax/RAISE aborts). Caller may retry.
- **`RepositoryError::Corrupted(CorruptionDetail)`**: Persisted data already on disk failed to decode or violated a read-time structural/schema invariant (`ColumnDecode`, `ColumnNotFound`, malformed UUID/clock/date, unknown enum variant, bad serde payload, out-of-range persisted value, broken journal chain). Not retryable; indicates on-disk damage or schema drift.
- **`RepositoryError::Rejected(CorruptionDetail)`** (or unit/typed variant — see below): Write-time constraint violation (`UniqueViolation`, `ForeignKeyViolation`, `NotNullViolation`, `CheckViolation`) where SQLite refused a caller's mutation batch without the stored database being damaged. Not retryable as-is; indicates a caller/batch invariant bug rather than on-disk corruption.

**Payload choice for `RepositoryError::Rejected`:**
- Define `Rejected(CorruptionDetail)` (or `#[error("repository rejected write: {0:?}")] Rejected(CorruptionDetail)`) with a helper `RepositoryError::rejected(detail: CorruptionDetail) -> Self`, carrying `CorruptionDetail::staged(DecodeStage::Invariant, DecodeReason::ConstraintViolation)` from `repo_error`.
- Keeping `CorruptionDetail` as the payload preserves typed diagnostics (`stage: Some(DecodeStage::Invariant)`, `reason: Some(DecodeReason::ConstraintViolation)`) without introducing stringly-typed errors, while keeping `taskboard-domain` pure Rust (`thiserror`, zero IO/UI/async).
- `RepositoryError::corruption_detail(&self)` continues to return `Some(*detail)` ONLY for `Self::Corrupted(detail)` and `None` for `Self::Unavailable | Self::Rejected(_)` (update its match arm).
- `RepositoryError::attached` continues to attach table/row legs on `Self::Corrupted` (and may leave `Self::Rejected` untouched or attach if ever called on write paths; keeping it `Corrupted`-only matches its doc "row-decode caller").
- Update `TaskRepository::apply` rustdoc in `crates/taskboard-domain/src/persistence.rs` to mention `RepositoryError::Rejected` alongside `Unavailable`.

#### Mapping in `crates/taskboard-storage-sqlite/src/error.rs`
In `repo_error(err: &sqlx::Error) -> RepositoryError`:
- `sqlx::Error::ColumnDecode { .. } | sqlx::Error::ColumnNotFound(_)` → `RepositoryError::corrupted(CorruptionDetail::staged(DecodeStage::Column, DecodeReason::MissingColumn))` (unchanged).
- `sqlx::Error::Database(db)` with `UniqueViolation | ForeignKeyViolation | NotNullViolation | CheckViolation` → `RepositoryError::rejected(CorruptionDetail::staged(DecodeStage::Invariant, DecodeReason::ConstraintViolation))`.
- All other `Database` kinds and all other `sqlx::Error` variants → `RepositoryError::Unavailable` (unchanged).

#### Exhaustive Match & Test Audit
Every match on `RepositoryError` in the workspace:
1. `crates/taskboard-domain/src/persistence.rs`:
   - `RepositoryError` enum definition, `rejected(...)` constructor, `corruption_detail(&self)` match arm (`Self::Unavailable | Self::Rejected(_) => None`), and unit test asserting `Rejected` returns `None` from `corruption_detail()`.
2. `crates/taskboard-storage-sqlite/src/error.rs`:
   - Update `repo_error` doc comment (three failure classes, citing ADR 0023) and `Database` match arm.
   - Update unit tests in `error.rs`:
     - `constraint_violations_map_to_rejected` (formerly `constraint_violations_map_to_corrupted`)
     - `every_constraint_kind_maps_to_the_rejected_verdict` (formerly `every_constraint_kind_maps_to_the_corrupted_verdict`, asserting `RepositoryError::Rejected(detail)` with `DecodeStage::Invariant` and `DecodeReason::ConstraintViolation`)
     - `column_decode_maps_to_corrupted_with_column_stage` (handle `RepositoryError::Rejected(_)` arm cleanly)
3. `crates/taskboard-storage-sqlite/src/repo.rs`:
   - Check lines ~4600 (`match err { RepositoryError::Corrupted(detail) => ..., RepositoryError::Unavailable => ... }`) — add `RepositoryError::Rejected(_)` arm in test/helper if exhaustive.
   - Check any tests in `crates/taskboard-storage-sqlite/src/repo.rs`, `tests/roundtrip.rs`, and `tests/suite/schema.rs` that intentionally trigger an FK/UNIQUE/CHECK/NOT NULL violation on `apply(...)` and expect `Corrupted` vs `Rejected`. Note: `schema.rs:261` (`effort_beyond_the_i64_fence_is_a_typed_corruption`) is an application-side `i64::try_from` check before SQLite, so it stays `Corrupted` unless it hits SQLite; Stage 2 will verify via `cargo nextest run -p taskboard-storage-sqlite`.
4. `crates/taskboard-state` / `crates/taskboard-app`:
   - Both wrap `RepositoryError` via `#[source]` / `ExecuteError::Storage(RepositoryError)` / `EngineStartupError::Load(RepositoryError)` without exhaustive matching on variants — no behavioral changes needed.

---

### 2.2 `#1384`: `PendingOp::owning_board` Rustdoc Reconciliation

In `crates/taskboard-domain/src/outbox.rs` (lines 238–250):
- Update the rustdoc on `PendingOp::owning_board` to remove the inaccurate claim that the orphan lane universally "materializes ref-deletes (`DeleteRemoteCard` / `DeleteRemoteStack`) from the remote ref alone".
- State the actual normative posture:
  - When the owning entity row (including a board row, #1150) has been wiped locally, `owning_board` returns `None`, routing the op to the orphan lane.
  - Row-targeting groups (`UpdateBoard`, `DeleteBoard`, `FlushBoardAppData`) complete synthetically (`MaterializedOp::Noop`, nothing sent) and drain.
  - For ref-deletes (`DeleteRemoteCard` / `DeleteRemoteStack`), the Deck connector's orphan drain materializes wire deletes from the remote ref alone, whereas the files connector's zero-board orphan drain (`drain_orphans_only`) completes them synthetically with no wire deletion (a wiped local board row has no board subtree to relay a tombstone into, so accounting and draining avoids stranding the op forever). Every terminal outcome drains the op.

---

### 2.3 `#1363`: Files Connector Habit-Time Lane + Two-Device Round-Trip Test

In `crates/taskboard-sync-files-nextcloud/src/board_cycle.rs` (`sections_document`, lines 1684–1730):
1. Compute `habit_time_entries` right after `break_rules`:
   ```rust
   let habit_time_entries = taskboard_domain::appdata::habit_time_entries_for(
       &persisted.habits.time_log,
       &persisted.habits.habits,
       board,
       now,
       Some(author),
   );
   ```
2. Replace `habit_time_entries: None,` (line 1728) and its stale D-6 comment with:
   ```rust
   habit_time_entries: if habit_time_entries.is_empty() {
       None
   } else {
       Some(habit_time_entries)
   },
   ```
3. Update the doc comment on `the_files_sections_emit_habit_events_and_never_the_legacy_log` (line 1906) if it still mentions the `#1363` `None` boundary.
4. Add a two-device round-trip test in `crates/taskboard-sync-files-nextcloud/src/board_cycle.rs` (`mod tests`):
   - Share one `Arc<FakeFilesTransport>` between Device A (`DeviceId` A) and Device B (`DeviceId` B).
   - Seed Device A's `PersistedState` with a files-bound board, a `Habit` on that board, and an in-window `HabitTimeEntry` in `state.habits.time_log`.
   - Seed Device B's `PersistedState` with the same files-bound board (and no habit time entries).
   - Run `run_cycle` on Device A so it publishes the board chunk + `AppDataDocument` containing `habit_time_entries`.
   - Run `run_cycle` on Device B and inspect the `SyncReport::Completed` sent to Device B's engine channel: assert that `appdata.sections.habit_time_entries` is `Some(entries)` containing the exact `HabitTimeEntryId` key with matching `habit`, `title`, `start`, `end`, and `by: Some(author_a)`.

---

## 3. Affected Files & `scripts/mutation-accepted.txt` Impact

### Files to Create
- `docs/adr/0023-repository-error-rejected-vs-corrupted.org`

### Files to Modify
- `crates/taskboard-domain/src/persistence.rs` (`RepositoryError::Rejected`, `rejected()`, `corruption_detail()`, `TaskRepository::apply` doc, unit test)
- `crates/taskboard-domain/src/outbox.rs` (`PendingOp::owning_board` rustdoc)
- `crates/taskboard-storage-sqlite/src/error.rs` (`repo_error` mapping + unit tests)
- `crates/taskboard-storage-sqlite/src/repo.rs` (exhaustive match arm in tests if needed)
- `crates/taskboard-sync-files-nextcloud/src/board_cycle.rs` (`sections_document` wiring + two-device habit-time round-trip test)

### `scripts/mutation-accepted.txt` Impact
- **Zero impact.** Verified via `grep`: `scripts/mutation-accepted.txt` contains no entries referencing `persistence.rs`, `outbox.rs`, `error.rs`, or `board_cycle.rs`.

---

## 4. Verification Plan (Stage 2)

All `cargo` invocations MUST route through `scripts/memory-gate.sh` (never run `cargo llvm-cov` inside a subagent):
1. `scripts/memory-gate.sh cargo nextest run -p taskboard-domain -p taskboard-storage-sqlite -p taskboard-sync-files-nextcloud`
2. `scripts/memory-gate.sh cargo test --doc -p taskboard-domain -p taskboard-storage-sqlite -p taskboard-sync-files-nextcloud`
3. `scripts/memory-gate.sh cargo clippy --workspace --all-targets -- -D warnings`
4. `scripts/memory-gate.sh cargo fmt --all -- --check`
5. Pre-commit hooks pass on every commit (never `--no-verify`).
