# Stage-1 Plan: Runtime Observability Scale-Watch Metrics (`#131`, `#135`, `#138`)

- **Date:** 2026-12-13
- **Kind:** Stage-1 implementation plan (three-stage dispatch protocol)
- **Branch:** `feat/observability-scale-watch-metrics`
- **Worktree:** `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-feat-observability-scale-watch-metrics` (branched off `origin/main` @ `9c52dc5d`)
- **Issues:** `#131` (Incremental `RemoteIndex` maintenance), `#135` (Tombstone purge mechanism), `#138` (Outbox compaction/coalescing at rest)
- **Originating Operator Ruling (2026-12-02, M4a Q50a/Q51a/Q52a, recorded verbatim on `#131`, `#135`, `#138`):**
  > Approved to move to `under-watch` **after** landing runtime observability instrumentation (threshold-warn timing / DB-bloat diagnostics / push-burst metrics) so the watch condition is actively measured in production rather than blind. Scheduled in an instrumentation PR first.
- **UX Journey Plan:** Not required — pure observability/diagnostics internals (zero user-visible verbs, badges, views, settings, schema, wire format, or `StateCommand` changes).
- **Goldens Affected:** None (0 goldens).
- **Status:** READY for Stage 2.

---

## 1. Current Reality & Verified Codebase Inventory

All `file:line` citations below were verified directly at `origin/main` (`9c52dc5d`).

### 1.1 Existing Tracing & Span-Test Precedent (`#1533`)
- `crates/taskboard-domain/Cargo.toml:17-19` already depends on `tracing.workspace = true` (pure-macro observability; no subscriber, no I/O, no runtime) and `tracing-subscriber` as an optional dependency under `test-support` (`Cargo.toml:26,33`).
- `crates/taskboard-domain/src/test_support/tracing_recorder.rs:22-105` defines the shared `TracingRecorder` layer (`SpanRecord`, `EventRecord = BTreeMap<String, String>`) used across `taskboard-state/tests/suite/persist_span.rs`, `taskboard-sync-nextcloud/tests/suite/span_wiremock.rs`, and `taskboard-sync-files-nextcloud/tests/suite/span_wiremock.rs` to assert spans and structured event fields without ever matching log message prose.
- Currently `TracingRecorder` records event fields (`on_event`, `tracing_recorder.rs:100-104`) without capturing `tracing::Level`, and `crates/taskboard-domain/src/test_support/mod.rs:30-31` gates `tracing_recorder` behind `#[cfg(feature = "test-support")]` (whereas `proptest` is in both `[dev-dependencies]` and `test-support`).
- Elapsed-ms conversion across the workspace uses `u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX)` (`crates/taskboard-state/src/actor.rs:1028,1038`; `crates/taskboard-sync-nextcloud/src/actor.rs:920`; `crates/taskboard-sync-nextcloud/src/client.rs:1701`).

### 1.2 `#131` — `RemoteIndex` Rebuild Sites
- `RemoteIndex` is defined in `crates/taskboard-domain/src/remote.rs:244-287` with public maps `task_by_ref`, `stack_by_ref`, `label_by_ref`, built via `RemoteIndex::from_bindings` (`remote.rs:257-267`) and `RemoteIndex::from_state` (`remote.rs:271-286`).
- Every production rebuild in the workspace happens at exactly **four** sites:
  1. `crates/taskboard-domain/src/pipeline.rs:491` — `apply_sync_report` (sole production caller: `crates/taskboard-state/src/actor.rs:1188`, `ingest_sync_report`, `RemoteBoardSnapshot::Deck` arm).
  2. `crates/taskboard-domain/src/pipeline.rs:1880` — `apply_files_board_snapshot` (sole production caller: `crates/taskboard-state/src/actor.rs:1250`, `ingest_sync_report`, `RemoteBoardSnapshot::Files` arm).
  3. `crates/taskboard-domain/src/pipeline.rs:2131` — `apply_push_report` (sole production caller: `crates/taskboard-state/src/actor.rs:1352`, `ingest_sync_report`, `SyncReport::Failed` with non-empty `pushes` arm).
  4. `crates/taskboard-sync-nextcloud/src/actor.rs:591-604` — `run_cycle` push phase (`RemoteIndex::from_bindings(...)` when `!board_ops.is_empty()`).
- **Purity constraint (`AGENTS.md` §2; `crates/taskboard-domain/src/lib.rs:4-12`):** `taskboard-domain` must never read wall-clock or monotonic time (`std::time::Instant` does not appear anywhere in `crates/taskboard-domain/src/`). Timing MUST happen at the actor boundaries (`taskboard-state` and `taskboard-sync-nextcloud`).

### 1.3 `#135` — Boot Hydration & Persisted Tombstone Inventory
- `SqliteRepository::load_inner` (`crates/taskboard-storage-sqlite/src/repo.rs:1436-1750`) loads all rows (both `deleted = 0` and `deleted = 1`) into `PersistedState` (`crates/taskboard-domain/src/persistence.rs:279-312`) in one read transaction.
- `spawn_state_engine_with_user_data` (`crates/taskboard-state/src/actor.rs:327-379`) is the sole runtime hydration site (`repo.load().await` at `:341`), already holds `clock: Arc<dyn Clock>` (`:330`), and already logs hydration counts at `:371-378` right before `EngineCore::from_persisted(persisted)` (`:379`). (`crates/taskboard-app/src/bootstrap.rs:1458` also calls `repo.load()` solely for the pre-spawn orphaned-connector-binding check immediately prior to spawning the engine; emitting in `spawn_state_engine_with_user_data` avoids duplicate boot logs and covers every engine boot regardless of repository backend.)
- Exact tombstonable entity tables inside `PersistedState`:
  1. `boards: BTreeMap<BoardId, Board>` — `deleted: bool` (`entities.rs:736`), tombstone timestamp `clocks.deleted` (`entities.rs:443`).
  2. `stacks: BTreeMap<StackId, Stack>` — `deleted: bool` (`entities.rs:762`), tombstone timestamp `clocks.deleted` (`entities.rs:459`).
  3. `tasks: BTreeMap<TaskId, Task>` — `deleted: bool` (`entities.rs:815`), tombstone timestamp `clocks.deleted` (`entities.rs:560`).
  4. `labels: BTreeMap<LabelId, Label>` — `deleted: bool` (`entities.rs:871`), tombstone timestamp `clocks.deleted` (`entities.rs:470`).
  5. `habits.habits: BTreeMap<HabitId, Habit>` — `deleted: bool` (`habit.rs:596`), tombstone timestamp `clocks.deleted` (`habit.rs:478`).
  6. `habits.events: BTreeMap<HabitEventId, HabitEvent>` — `deleted: Option<HabitEventTombstone>` (`habit_event.rs:220`), tombstone timestamp `tomb.at` (`habit_event.rs:182`).
  7. `reflection.entries: BTreeMap<ReflectionId, ReflectionEntry>` — `deleted: bool` (`reflection.rs:316`), tombstone timestamp `updated_at` (`reflection.rs:312`).
- Tables in `PersistedState` that carry **no** row-level tombstone flag (live-only / history / set-membership): `tracking.entries` (`tracking.rs:38-68`), `habits.time_log` (`habit_time.rs:40-65`), `reminders.{rules,alarms,break_rules}` (`reminders.rs:435-465,696-702`), `roaming`, `validators`, `sync`, `outbox`, `journal`. (Per-task `Task.label_memberships` holds OR-set `MembershipState::Removed` sub-row tombstones at `entities.rs:689,797`; intentionally excluded from full-row table totals so row ratios stay directly comparable to SQLite entity tables.)

### 1.4 `#138` — Outbox Drain & Coalescing Reality
- Storage appends every `PendingOp` (`crates/taskboard-domain/src/outbox.rs:200-207`) to the `outbox` table without at-rest compaction. `LocalOp` has 19 variants (`outbox.rs:23-90`).
- Push-time grouping/coalescing already lives in `plan_pushes` (`crates/taskboard-domain/src/push.rs:435-528`), whose normative per-entity rules (`push.rs:605-855`) collapse:
  - **Task:** `DeleteTask` subsumes all other ops on that task; `CreateTask` subsumes all task-mutation ops (`UpdateTask`/`MoveTask`/`AssignLabel`/`UnassignLabel`); otherwise non-move edits (`UpdateTask`/`AssignLabel`/`UnassignLabel`) collapse to one `UpdateTask` group and `MoveTask` ops collapse to one `MoveTask` group (distinct from `UpdateTask`); duplicate `UpdateAppData` for the same task collapse to one.
  - **Stack:** all stack ops (`CreateStack`/`RenameStack`/`MoveStack`/`DeleteStack`) collapse to one group per `StackId`.
  - **Label:** all label ops (`CreateLabel`/`UpdateLabel`/`DeleteLabel`) collapse to one group per `LabelId`.
  - **Board:** `UpdateBoard`/`DeleteBoard` collapse to one group per `BoardId`; `DeleteBoard` subsumes `FlushBoardAppData` on that board, otherwise duplicate `FlushBoardAppData` collapse to one.
  - **Ref-deletes:** `DeleteRemoteCard` / `DeleteRemoteStack` are uncoalesced in `plan_pushes` (`push.rs:858`), so duplicate ops targeting the exact same `RemoteCardRef` / `RemoteStackRef` are redundant.
- Every non-empty outbox drain in the workspace occurs at **four** sites across the two sync connectors:
  1. `crates/taskboard-sync-nextcloud/src/actor.rs:590-612` (`run_cycle`, per-board `board_ops` non-empty).
  2. `crates/taskboard-sync-nextcloud/src/actor.rs:1008-1021` (`drain_standalone_orphans`, non-empty `orphan_ops`).
  3. `crates/taskboard-sync-files-nextcloud/src/board_cycle.rs:1056-1059` (`drain_board`, non-empty `owned_ops`).
  4. `crates/taskboard-sync-files-nextcloud/src/board_cycle.rs:1296-1308` (`drain_orphans_only`, non-empty `orphan_ops`).

---

## 2. Architecture & Detailed Design

### 2.1 Pure Watch Module: `crates/taskboard-domain/src/watch.rs`

Create a single pure Rust module `crates/taskboard-domain/src/watch.rs` (SPDX `MIT OR Apache-2.0`, `#![forbid(unsafe_code)]`, zero wall-clock, zero I/O, zero async) and export its public types/functions from `crates/taskboard-domain/src/lib.rs`.

Placing all pure structs, threshold constants, classifiers, AND structured `tracing` emission helpers in `taskboard-domain::watch` achieves three goals simultaneously:
1. Single source of truth for structured field names across `taskboard-state`, `taskboard-sync-nextcloud`, and `taskboard-sync-files-nextcloud` (zero duplication under Sonar's 3% new-code duplication gate).
2. Deterministic, clock-free, 100%-mutation-tested pure classifiers (`assert_eq!` / `matches!` on typed structs and enums).
3. Zero branching inside `taskboard-state/src/actor.rs` so `cargo-mutants` on the `state` shard has no unkillable log-guard mutants.

#### A. `#131` — `RemoteIndex` Rebuild Watch

```rust
/// Which production call site rebuilt the [`crate::RemoteIndex`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RemoteIndexSite {
    /// `taskboard-state`: `ingest_sync_report` Deck snapshot arm.
    DeckSyncReport,
    /// `taskboard-state`: `ingest_sync_report` Files snapshot arm.
    FilesBoardSnapshot,
    /// `taskboard-state`: `ingest_sync_report` Failed-with-pushes arm.
    PushReport,
    /// `taskboard-sync-nextcloud`: `run_cycle` push-overlay build.
    DeckPushPlan,
}

impl RemoteIndexSite {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::DeckSyncReport => "deck_sync_report",
            Self::FilesBoardSnapshot => "files_board_snapshot",
            Self::PushReport => "push_report",
            Self::DeckPushPlan => "deck_push_plan",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RemoteIndexRebuildSample {
    pub site: RemoteIndexSite,
    pub scanned_tasks: usize,
    pub scanned_stacks: usize,
    pub scanned_labels: usize,
    pub indexed_tasks: usize,
    pub indexed_stacks: usize,
    pub indexed_labels: usize,
    pub elapsed_ms: u64,
}
```
- Constructors & accessors:
  - `RemoteIndexRebuildSample::from_state_and_index(site, state: &AppState, index: &RemoteIndex, elapsed_ms: u64) -> Self`
  - `RemoteIndexRebuildSample::from_persisted_and_index(site, persisted: &PersistedState, index: &RemoteIndex, elapsed_ms: u64) -> Self`
  - `scanned_total(&self) -> usize` (`scanned_tasks.saturating_add(scanned_stacks).saturating_add(scanned_labels)`)
  - `indexed_total(&self) -> usize` (`indexed_tasks.saturating_add(indexed_stacks).saturating_add(indexed_labels)`)
- Thresholds:
  ```rust
  #[derive(Debug, Clone, Copy, PartialEq, Eq)]
  pub struct RemoteIndexWatchThresholds {
      /// Warn when rebuild wall duration reaches or exceeds this many ms.
      pub warn_elapsed_ms: u64,
      /// Warn when total scanned entities (tasks + stacks + labels) reach
      /// or exceed this count, even on fast desktop CPUs.
      pub warn_scanned_entities: usize,
  }

  impl RemoteIndexWatchThresholds {
      pub const DEFAULT: Self = Self {
          warn_elapsed_ms: 10,
          warn_scanned_entities: 5_000,
      };
  }
  ```
- Verdict & classifier:
  ```rust
  #[derive(Debug, Clone, Copy, PartialEq, Eq)]
  pub enum RemoteIndexWatchVerdict {
      Normal,
      Warn {
          elapsed_exceeded: bool,
          entities_exceeded: bool,
      },
  }

  #[must_use]
  pub fn classify_remote_index_rebuild(
      sample: &RemoteIndexRebuildSample,
      thresholds: RemoteIndexWatchThresholds,
  ) -> RemoteIndexWatchVerdict {
      let elapsed_exceeded = sample.elapsed_ms >= thresholds.warn_elapsed_ms;
      let entities_exceeded = sample.scanned_total() >= thresholds.warn_scanned_entities;
      if elapsed_exceeded || entities_exceeded {
          RemoteIndexWatchVerdict::Warn {
              elapsed_exceeded,
              entities_exceeded,
          }
      } else {
          RemoteIndexWatchVerdict::Normal
      }
  }
  ```
- Emitter: `emit_remote_index_watch(sample: &RemoteIndexRebuildSample, thresholds: RemoteIndexWatchThresholds) -> RemoteIndexWatchVerdict`:
  - `Normal` → `tracing::debug!(watch_metric = "remote_index_rebuild", site = sample.site.as_str(), elapsed_ms = sample.elapsed_ms, scanned_total = sample.scanned_total(), indexed_total = sample.indexed_total(), scanned_tasks = sample.scanned_tasks, scanned_stacks = sample.scanned_stacks, scanned_labels = sample.scanned_labels, indexed_tasks = sample.indexed_tasks, indexed_stacks = sample.indexed_stacks, indexed_labels = sample.indexed_labels, "remote index rebuilt")`
  - `Warn { elapsed_exceeded, entities_exceeded }` → `tracing::warn!(..., elapsed_exceeded, entities_exceeded, "remote index rebuild watch threshold exceeded")`

#### B. `#135` — Tombstone / DB-Bloat Watch

```rust
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TombstoneStats {
    pub total_live: usize,
    pub total_tombstones: usize,
    pub boards_tombstones: usize,
    pub stacks_tombstones: usize,
    pub tasks_tombstones: usize,
    pub labels_tombstones: usize,
    pub habits_tombstones: usize,
    pub habit_events_tombstones: usize,
    pub reflections_tombstones: usize,
    /// Whole days since the oldest tombstone across all 7 tombstonable
    /// tables, clamped to 0 on future clock skew. `None` when
    /// `total_tombstones == 0`.
    pub oldest_tombstone_age_days: Option<u64>,
}
```
- Pure extractor: `tombstone_stats(persisted: &PersistedState, now: DateTime<Utc>) -> TombstoneStats`:
  - Single linear pass over the 7 tombstonable maps (`boards`, `stacks`, `tasks`, `labels`, `habits.habits`, `habits.events`, `reflection.entries`) with zero allocations and zero extra DB queries.
  - Helper `TombstoneStats::tombstone_ratio_pct(&self) -> u8`: integer floor percentage `0..=100` (`0` when `total_live + total_tombstones == 0`, else `u8::try_from((total_tombstones as u128 * 100) / (total as u128)).unwrap_or(100)`).
- Thresholds:
  ```rust
  #[derive(Debug, Clone, Copy, PartialEq, Eq)]
  pub struct TombstoneWatchThresholds {
      /// Warn when total tombstones across all tables reach or exceed this count.
      pub warn_tombstone_count: usize,
      /// Warn when tombstone ratio (0..=100%) reaches or exceeds this percentage
      /// AND `total_tombstones >= min_tombstones_for_ratio`.
      pub warn_tombstone_ratio_pct: u8,
      /// Minimum tombstone count before the ratio check can trigger (prevents
      /// false-positive bloat warnings on tiny/fresh boards).
      pub min_tombstones_for_ratio: usize,
  }

  impl TombstoneWatchThresholds {
      pub const DEFAULT: Self = Self {
          warn_tombstone_count: 500,
          warn_tombstone_ratio_pct: 50,
          min_tombstones_for_ratio: 100,
      };
  }
  ```
- Verdict & classifier:
  ```rust
  #[derive(Debug, Clone, Copy, PartialEq, Eq)]
  pub enum TombstoneWatchVerdict {
      Normal,
      Warn {
          count_exceeded: bool,
          ratio_exceeded: bool,
      },
  }

  #[must_use]
  pub fn classify_tombstones(
      stats: &TombstoneStats,
      thresholds: TombstoneWatchThresholds,
  ) -> TombstoneWatchVerdict {
      let count_exceeded = stats.total_tombstones >= thresholds.warn_tombstone_count;
      let ratio_exceeded = stats.total_tombstones >= thresholds.min_tombstones_for_ratio
          && stats.tombstone_ratio_pct() >= thresholds.warn_tombstone_ratio_pct;
      if count_exceeded || ratio_exceeded {
          TombstoneWatchVerdict::Warn {
              count_exceeded,
              ratio_exceeded,
          }
      } else {
          TombstoneWatchVerdict::Normal
      }
  }
  ```
- Emitter: `emit_tombstone_watch(stats: &TombstoneStats, thresholds: TombstoneWatchThresholds) -> TombstoneWatchVerdict`:
  - `Normal` → `tracing::info!(watch_metric = "tombstone_bloat", total_live = stats.total_live, total_tombstones = stats.total_tombstones, tombstone_ratio_pct = stats.tombstone_ratio_pct(), boards_tombstones = stats.boards_tombstones, stacks_tombstones = stats.stacks_tombstones, tasks_tombstones = stats.tasks_tombstones, labels_tombstones = stats.labels_tombstones, habits_tombstones = stats.habits_tombstones, habit_events_tombstones = stats.habit_events_tombstones, reflections_tombstones = stats.reflections_tombstones, oldest_tombstone_age_days = stats.oldest_tombstone_age_days, "boot tombstone diagnostics")`
  - `Warn { count_exceeded, ratio_exceeded }` → `tracing::warn!(..., count_exceeded, ratio_exceeded, "boot tombstone watch threshold exceeded")`
  - Note: `oldest_tombstone_age_days = stats.oldest_tombstone_age_days` leverages `tracing`'s native `Option<u64>: Value` impl (omits the field cleanly when `None`, emits bare integer `u64` when `Some(days)`).

#### C. `#138` — Outbox Push-Burst & Redundant-Op Watch

```rust
/// Which outbox drain site produced the burst sample.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OutboxDrainSite {
    DeckBoardDrain,
    DeckOrphanDrain,
    FilesBoardDrain,
    FilesOrphanDrain,
}

impl OutboxDrainSite {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::DeckBoardDrain => "deck_board_drain",
            Self::DeckOrphanDrain => "deck_orphan_drain",
            Self::FilesBoardDrain => "files_board_drain",
            Self::FilesOrphanDrain => "files_orphan_drain",
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct OutboxBurstStats {
    pub queued_ops: usize,
    pub distinct_entities: usize,
    pub coalescible_ops: usize,
}
```
- Pure analyzer: `analyze_outbox_burst(ops: &[PendingOp]) -> OutboxBurstStats`:
  - Single deterministic pass over `ops` using `BTreeMap` accumulators across all 19 `LocalOp` variants (exhaustive match — any future `LocalOp` variant fails to compile until classified):
    - **Task (`TaskId`)**: tracks `has_delete`, `has_create`, `edits` (`UpdateTask | AssignLabel | UnassignLabel`), `moves` (`MoveTask`), `appdata` (`UpdateAppData`), `mut_total`.
      - If `has_delete`: `(mut_total + appdata).saturating_sub(1)` coalescible.
      - Else if `has_create`: `mut_total.saturating_sub(1) + appdata.saturating_sub(1)` coalescible.
      - Else: `edits.saturating_sub(1) + moves.saturating_sub(1) + appdata.saturating_sub(1)` coalescible.
    - **Stack (`StackId`)**: all 4 variants collapse to 1 → `count.saturating_sub(1)` coalescible.
    - **Label (`LabelId`)**: all 3 variants collapse to 1 → `count.saturating_sub(1)` coalescible.
    - **Board (`BoardId`)**: tracks `has_delete`, `row_ops` (`UpdateBoard | DeleteBoard`), `flush_ops` (`FlushBoardAppData`).
      - If `has_delete`: `(row_ops + flush_ops).saturating_sub(1)` coalescible.
      - Else: `row_ops.saturating_sub(1) + flush_ops.saturating_sub(1)` coalescible.
    - **RemoteCard (`RemoteCardRef`)** / **RemoteStack (`RemoteStackRef`)**: duplicate refs → `count.saturating_sub(1)` coalescible.
  - `distinct_entities` = sum of map lengths across the 6 entity families.
  - Guaranteed invariants (pinned via `proptest`):
    - `queued_ops == ops.len()`
    - `ops.is_empty()` ⇔ `distinct_entities == 0 && coalescible_ops == 0`
    - `!ops.is_empty()` ⇒ `1 <= distinct_entities <= queued_ops` and `coalescible_ops <= queued_ops - distinct_entities`
- Thresholds:
  ```rust
  #[derive(Debug, Clone, Copy, PartialEq, Eq)]
  pub struct OutboxWatchThresholds {
      /// Warn when a single non-empty drain sees at least this many queued ops.
      pub warn_queued_ops: usize,
      /// Warn when a single non-empty drain sees at least this many redundant/
      /// coalescible ops.
      pub warn_coalescible_ops: usize,
  }

  impl OutboxWatchThresholds {
      pub const DEFAULT: Self = Self {
          warn_queued_ops: 50,
          warn_coalescible_ops: 20,
      };
  }
  ```
- Verdict & classifier:
  ```rust
  #[derive(Debug, Clone, Copy, PartialEq, Eq)]
  pub enum OutboxWatchVerdict {
      Normal,
      Warn {
          depth_exceeded: bool,
          redundant_exceeded: bool,
      },
  }

  #[must_use]
  pub fn classify_outbox_burst(
      stats: &OutboxBurstStats,
      thresholds: OutboxWatchThresholds,
  ) -> OutboxWatchVerdict {
      let depth_exceeded = stats.queued_ops >= thresholds.warn_queued_ops;
      let redundant_exceeded = stats.coalescible_ops >= thresholds.warn_coalescible_ops;
      if depth_exceeded || redundant_exceeded {
          OutboxWatchVerdict::Warn {
              depth_exceeded,
              redundant_exceeded,
          }
      } else {
          OutboxWatchVerdict::Normal
      }
  }
  ```
- Emitter: `emit_outbox_burst_watch(site: OutboxDrainSite, stats: &OutboxBurstStats, planned_groups: usize, thresholds: OutboxWatchThresholds) -> OutboxWatchVerdict`:
  - `Normal` → `tracing::debug!(watch_metric = "outbox_push_burst", site = site.as_str(), queued_ops = stats.queued_ops, distinct_entities = stats.distinct_entities, coalescible_ops = stats.coalescible_ops, planned_groups, "outbox drain burst metrics")`
  - `Warn { depth_exceeded, redundant_exceeded }` → `tracing::warn!(..., depth_exceeded, redundant_exceeded, "outbox drain watch threshold exceeded")`

---

### 2.2 Pipeline Pre-Built `RemoteIndex` Seams (Zero `mutation-accepted.txt` Line Shift!)

To measure exact `RemoteIndex::from_state` duration in `taskboard-state` WITHOUT reading `std::time::Instant` inside `taskboard-domain` AND WITHOUT breaking any of the 60+ existing callers of `apply_sync_report` / `apply_files_board_snapshot` / `apply_push_report`:

In `crates/taskboard-domain/src/pipeline.rs`:
1. Rename the three existing implementations in-place to:
   - `pub fn apply_sync_report_with_index(..., mut ctx: RemoteIndex)` (line 446): add `mut ctx: RemoteIndex,` to the parameter list (+1 line) and remove `let mut ctx = RemoteIndex::from_state(current);` at line 491 (-1 line) → **net 0 line shift after line 491**.
   - `pub fn apply_files_board_snapshot_with_index(..., mut ctx: RemoteIndex)` (line 1854): add `mut ctx: RemoteIndex,` (+1 line) and remove `let mut ctx = RemoteIndex::from_state(current);` at line 1880 (-1 line) → **net 0 line shift after line 1880**.
   - `pub fn apply_push_report_with_index(..., mut ctx: RemoteIndex)` (line 2104): add `mut ctx: RemoteIndex,` (+1 line) and remove `let mut ctx = RemoteIndex::from_state(current);` at line 2131 (-1 line) → **net 0 line shift after line 2131**.
2. Place the three backwards-compatible thin delegators (`apply_sync_report`, `apply_files_board_snapshot`, `apply_push_report`) at the bottom of non-test code **after line 2619** (right before `#[cfg(test)]` at line 2625), each calling its `*_with_index(..., RemoteIndex::from_state(current))`.
3. Re-export `apply_sync_report_with_index`, `apply_files_board_snapshot_with_index`, `apply_push_report_with_index` in `crates/taskboard-domain/src/lib.rs:155`.

**`scripts/mutation-accepted.txt` verification:** All 20 accepted mutants in `crates/taskboard-domain/src/pipeline.rs` sit at lines 56, 57, 66, 67, 76, 77, 83, 84, 200, 301, 351, 403 (all `< 446`), 596, 1099, 1113, 1224, 1247, 1318, 1792 (all in `492..1853`), and 2446 (`> 2131`, `< 2619`). None sit inside `446..491`, `1854..1880`, or `2104..2131`. With the +1/-1 net-zero swap, **zero** existing `mutation-accepted.txt` line numbers shift! Stage 2 must verify with `git diff` that line 596, 1792, and 2446 remain at their exact line numbers.

---

### 2.3 Wiring the Actor Boundaries (Zero Behavior Change)

1. **`crates/taskboard-state/src/actor.rs`**:
   - **Boot hydration (`#135`):** Right after the existing hydration log at `actor.rs:371-378` (before `EngineCore::from_persisted(persisted)` at `:379`):
     ```rust
     let tombstones = taskboard_domain::tombstone_stats(&persisted, clock.now());
     let _ = taskboard_domain::emit_tombstone_watch(
         &tombstones,
         taskboard_domain::TombstoneWatchThresholds::DEFAULT,
     );
     ```
   - **Sync report ingestion (`#131`):** Add one small private helper `build_observed_remote_index(app: &AppState, site: taskboard_domain::RemoteIndexSite) -> taskboard_domain::RemoteIndex` that wraps `RemoteIndex::from_state(app)` with `std::time::Instant::now()` / `elapsed()`, builds `RemoteIndexRebuildSample::from_state_and_index(site, app, &index, elapsed_ms)`, calls `emit_remote_index_watch(&sample, RemoteIndexWatchThresholds::DEFAULT)`, and returns `index`.
   - Call it at the three `ingest_sync_report` arms:
     - `actor.rs:1188` (`RemoteBoardSnapshot::Deck`): `let app = core.app(); let ctx = build_observed_remote_index(&app, RemoteIndexSite::DeckSyncReport);` → `apply_sync_report_with_index(&app, ..., ctx)`
     - `actor.rs:1250` (`RemoteBoardSnapshot::Files`): `let app = core.app(); let ctx = build_observed_remote_index(&app, RemoteIndexSite::FilesBoardSnapshot);` → `apply_files_board_snapshot_with_index(&app, ..., ctx)`
     - `actor.rs:1352` (`SyncReport::Failed` non-empty `pushes`): `let app = core.app(); let ctx = build_observed_remote_index(&app, RemoteIndexSite::PushReport);` → `apply_push_report_with_index(&app, ..., ctx)`

2. **`crates/taskboard-sync-nextcloud/src/actor.rs`**:
   - **`#131` (line 591, `run_cycle` push phase when `!board_ops.is_empty()`):** Time `RemoteIndex::from_bindings(...)` with `std::time::Instant::now()`, construct `RemoteIndexRebuildSample::from_persisted_and_index(RemoteIndexSite::DeckPushPlan, persisted, &index, elapsed_ms)`, and call `emit_remote_index_watch(&sample, RemoteIndexWatchThresholds::DEFAULT)`.
   - **`#138` (line 612, `run_cycle` per-board drain):** Bind `let groups = plan_pushes(&board_ops, tables, &ownership);`, compute `let burst = analyze_outbox_burst(&board_ops);`, call `emit_outbox_burst_watch(OutboxDrainSite::DeckBoardDrain, &burst, groups.len(), OutboxWatchThresholds::DEFAULT);`, and iterate `for group in groups` (exact same loop, zero behavior change).
   - **`#138` (line 1021, `drain_standalone_orphans`):** Bind `let groups = plan_pushes(orphan_ops, tables, &ownership);`, compute `let burst = analyze_outbox_burst(orphan_ops);`, call `emit_outbox_burst_watch(OutboxDrainSite::DeckOrphanDrain, &burst, groups.len(), OutboxWatchThresholds::DEFAULT);`, and iterate `for group in groups`.

3. **`crates/taskboard-sync-files-nextcloud/src/board_cycle.rs`**:
   - **`#138` (line 1059, `drain_board`, after `if owned_ops.is_empty() { return Ok(()); }`):** Right after `let groups = plan_pushes(&owned_ops, tables, &ownership);`, compute `let burst = analyze_outbox_burst(&owned_ops);` and call `emit_outbox_burst_watch(OutboxDrainSite::FilesBoardDrain, &burst, groups.len(), OutboxWatchThresholds::DEFAULT);`.
   - **`#138` (line 1308, `drain_orphans_only`, after `if orphan_ops.is_empty() { return; }`):** Bind `let groups = plan_pushes(orphan_ops, tables, &ownership);`, compute `let burst = analyze_outbox_burst(orphan_ops);`, call `emit_outbox_burst_watch(OutboxDrainSite::FilesOrphanDrain, &burst, groups.len(), OutboxWatchThresholds::DEFAULT);`, and iterate `for group in groups`.

---

### 2.4 Additive `TracingRecorder` Enhancement

In `crates/taskboard-domain/Cargo.toml`:
- Add `tracing-subscriber.workspace = true` under `[dev-dependencies]` (already a workspace-pinned optional dependency under `test-support`).

In `crates/taskboard-domain/src/test_support/mod.rs:30-31`:
- Remove the redundant `#[cfg(feature = "test-support")]` gate on `pub mod tracing_recorder;` so `taskboard-domain`'s own unit tests (including `cargo mutants -p taskboard-domain`) can use `TracingRecorder` directly without `--features test-support` (matches `proptest`).

In `crates/taskboard-domain/src/test_support/tracing_recorder.rs`:
- Additively add:
  ```rust
  #[derive(Debug, Clone)]
  pub struct RecordedEvent {
      pub level: tracing::Level,
      pub fields: EventRecord,
  }
  ```
- Store `recorded_events: Arc<Mutex<Vec<RecordedEvent>>>` inside `TracingRecorder` (populated in `on_event` alongside existing `events` so `events()` stays 100% source- and behavior-compatible with all `#1533` tests), add `pub fn recorded_events(&self) -> Vec<RecordedEvent>`, and implement `fn record_bool(&mut self, field: &Field, value: bool)` on `FieldCollector`.

---

## 3. Threshold Summary Table

| Issue | Watch Metric (`watch_metric`) | Normal Level | Warn Level | Default Thresholds | Rationale |
|---|---|---|---|---|---|
| `#131` | `remote_index_rebuild` | `DEBUG` | `WARN` | `warn_elapsed_ms = 10` OR `warn_scanned_entities = 5_000` | Typical boards (<500 entities) rebuild in <1 ms; ≥10 ms signals tangible per-sync latency on kiosk/desktop, while ≥5,000 scanned entities flags scale growth even on fast CPUs. |
| `#135` | `tombstone_bloat` | `INFO` (boot) | `WARN` | `warn_tombstone_count = 500` OR (`total_tombstones >= 100` AND `tombstone_ratio_pct >= 50`) | Surfaces both absolute bloat (≥500 dead rows hydrated every boot) and high dead-to-live ratios (≥50% tombstones) while the 100-tombstone floor suppresses noise on small/fresh boards. Also emits `oldest_tombstone_age_days` to inform `#135`'s eventual retention ADR. |
| `#138` | `outbox_push_burst` | `DEBUG` | `WARN` | `warn_queued_ops = 50` OR `warn_coalescible_ops = 20` | Interactive edits enqueue 1–5 ops per cycle; ≥50 queued ops flags offline/bulk bursts and ≥20 coalescible ops flags meaningful at-rest compaction savings. |

---

## 4. Test & Mutation-Kill Plan

All tests assert **typed structs, enums, `tracing::Level`, and structured event fields** — NEVER log message text (`AGENTS.md` §5). Per the 2026-12-13 ruling, Stage 2 lands tests + implementation together in clean green commits (no deliberately red commits), recording red-run evidence in commit bodies where applicable.

### 4.1 `crates/taskboard-domain/src/watch.rs` (Unit + Property + Emitter Tests)
Every threshold predicate (`>=`, `&&`, `||`) and every entity counter gets exact boundary coverage to guarantee **0 surviving mutants** in `domain-data`:
1. **`#131` tests:**
   - `remote_index_site_tags_are_distinct_and_non_empty`: checks all 4 `RemoteIndexSite::as_str()` values.
   - `remote_index_sample_counts_scanned_and_indexed_separately`: constructs `AppState` and `PersistedState` with mix of bound + unbound tasks/stacks/labels (`scanned != indexed`, distinct non-zero per-kind counts), verifying `scanned_tasks`, `scanned_stacks`, `scanned_labels`, `scanned_total`, `indexed_tasks`, `indexed_stacks`, `indexed_labels`, `indexed_total`.
   - `classify_remote_index_rebuild_boundaries`: pins `(T-1, E-1) => Normal`, `(T, 0) => Warn { elapsed: true, entities: false }`, `(T+1, 0) => Warn`, `(0, E) => Warn { elapsed: false, entities: true }`, `(0, E+1) => Warn`, `(T, E) => Warn { elapsed: true, entities: true }`.
   - `emit_remote_index_watch_records_debug_when_normal_and_warn_when_exceeded`: uses `TracingRecorder::recorded_events()` to assert `Level::DEBUG` vs `Level::WARN`, `watch_metric == "remote_index_rebuild"`, `site`, `elapsed_ms`, `scanned_total`, `indexed_total`, `elapsed_exceeded`, `entities_exceeded`.
2. **`#135` tests:**
   - `tombstone_stats_empty_state_is_zero_with_no_oldest_age`: pins empty `PersistedState` → `total_live == 0`, `total_tombstones == 0`, `tombstone_ratio_pct() == 0`, `oldest_tombstone_age_days == None`.
   - `tombstone_stats_counts_every_tombstonable_table_and_tracks_oldest_age`: seeds live AND tombstoned rows in ALL 7 tables (`boards`, `stacks`, `tasks`, `labels`, `habits.habits`, `habits.events`, `reflection.entries`) with distinct counts and places the oldest tombstone in a non-first table (e.g., `habit_events` and `reflections` in separate checks) to kill any omitted table or `.min()` bug; also tests future-skewed tombstone clamping to `Some(0)` and sub-day tombstone yielding `Some(0)`.
   - `tombstone_ratio_pct_integer_boundaries`: pins `0/0 => 0`, `0/5 => 100`, `3/1 => 25`, `1/1 => 50`, `51/49 => 49`.
   - `classify_tombstones_boundaries`: pins `total = min_for_ratio - 1` at 100% ratio (`Normal`, kills `&& -> ||` and `< -> <=`), `total = min_for_ratio` at `ratio - 1` (`Normal`), `total = min_for_ratio` at `ratio` (`Warn { count: false, ratio: true }`), `total = warn_count - 1` at low ratio (`Normal`), `total = warn_count` at low ratio (`Warn { count: true, ratio: false }`), and both exceeded (`Warn { count: true, ratio: true }`).
   - `emit_tombstone_watch_records_info_when_normal_and_warn_when_exceeded`: uses `TracingRecorder::recorded_events()` to assert `Level::INFO` vs `Level::WARN`, `watch_metric == "tombstone_bloat"`, exact counts, `oldest_tombstone_age_days` omitted when `None` and present as numeric string when `Some(n)`.
3. **`#138` tests:**
   - `analyze_outbox_burst_empty_is_zero`
   - `analyze_outbox_burst_task_coalescing_rules`: pins single update (`0`), duplicate updates (`1`), update + move (`0`, distinct endpoints), duplicate moves (`1`), assign + unassign (`1`), create + update + move (`2`), create + appdata (`0`), duplicate appdata (`1`), update + move + appdata + delete (`3`).
   - `analyze_outbox_burst_stack_label_board_and_ref_rules`: pins stacks (create/rename/move/delete collapse to 1), labels (create/update/delete collapse to 1), boards (update+update → 1, flush+flush → 1, update+flush → 0, update+flush+delete → 2), remote card/stack ref-deletes (distinct refs → 0, duplicate ref → 1), and multi-entity `distinct_entities` sum.
   - `classify_outbox_burst_boundaries`: pins `(D-1, R-1) => Normal`, `(D, 0) => Warn { depth: true, redundant: false }`, `(0, R) => Warn { depth: false, redundant: true }`, `(D, R) => Warn { depth: true, redundant: true }`.
   - `emit_outbox_burst_watch_records_debug_when_normal_and_warn_when_exceeded`: asserts `Level::DEBUG` vs `Level::WARN`, `watch_metric == "outbox_push_burst"`, `site`, `queued_ops`, `distinct_entities`, `coalescible_ops`, `planned_groups`.
   - `prop_analyze_outbox_burst_invariants` (`proptest`): for arbitrary `Vec<PendingOp>` spanning all 19 `LocalOp` variants, pins `queued_ops == ops.len()`, emptiness equivalence, `distinct_entities <= queued_ops`, and `coalescible_ops <= queued_ops.saturating_sub(distinct_entities)`.

### 4.2 `crates/taskboard-state/tests/suite/watch_metrics.rs` (wired in `tests/state_engine.rs`)
1. `boot_hydration_emits_info_tombstone_diagnostics_under_threshold`: boots engine with small mixed live+tombstoned `PersistedState` under `TracingRecorder`; asserts one `Level::INFO` event with `watch_metric == "tombstone_bloat"`, exact `total_live`, `total_tombstones`, `oldest_tombstone_age_days`, and zero `Level::WARN` bloat events.
2. `boot_hydration_emits_warn_when_tombstone_threshold_exceeded`: boots engine with 100 tombstoned tasks + 100 live tasks (50% ratio, ≥100 floor) under `TracingRecorder`; asserts one `Level::WARN` event with `watch_metric == "tombstone_bloat"`, `total_tombstones == "100"`, `tombstone_ratio_pct == "50"`, `ratio_exceeded == "true"`.
3. `sync_report_ingestion_emits_remote_index_rebuild_metrics_for_all_three_arms`: drives a Deck `SyncReport::Completed`, a Files `SyncReport::Completed`, and a `SyncReport::Failed` (with non-empty pushes) through the spawned engine under `TracingRecorder`; asserts three `watch_metric == "remote_index_rebuild"` events with `site` equal to `"deck_sync_report"`, `"files_board_snapshot"`, and `"push_report"` respectively, carrying `elapsed_ms`, `scanned_total`, and `indexed_total`.

### 4.3 `crates/taskboard-sync-nextcloud/tests/suite/watch_metrics.rs` (wired in `tests/nextcloud_wiremock.rs`)
1. `deck_push_cycle_emits_remote_index_and_outbox_burst_metrics`: seeds a bound Deck board with redundant queued ops (e.g., 3 `UpdateTask` ops on 1 task) against wiremock under `TracingRecorder`; asserts:
   - one `watch_metric == "remote_index_rebuild"` event with `site == "deck_push_plan"` and `elapsed_ms`, AND
   - one `watch_metric == "outbox_push_burst"` event with `site == "deck_board_drain"`, `queued_ops == "3"`, `distinct_entities == "1"`, `coalescible_ops == "2"`, `planned_groups == "1"`.
2. `deck_standalone_orphan_drain_emits_outbox_burst_metrics`: runs an orphan-only Deck cycle with duplicate orphan ops under `TracingRecorder`; asserts `watch_metric == "outbox_push_burst"` with `site == "deck_orphan_drain"` and exact `queued_ops` / `coalescible_ops`.

### 4.4 `crates/taskboard-sync-files-nextcloud/src/board_cycle.rs` (`mod tests`)
1. `files_board_drain_emits_outbox_burst_metrics`: runs `run_cycle` over `FakeFilesTransport` with redundant task updates queued on a files-bound board under `TracingRecorder`; asserts `watch_metric == "outbox_push_burst"` with `site == "files_board_drain"`, exact `queued_ops`, `distinct_entities`, `coalescible_ops`, `planned_groups`.
2. `files_zero_board_orphan_drain_emits_outbox_burst_metrics`: runs zero-board orphan drain under `TracingRecorder`; asserts `watch_metric == "outbox_push_burst"` with `site == "files_orphan_drain"` and exact `queued_ops` / `coalescible_ops`.

---

## 5. Affected Files Checklist

### Files to Create
- `crates/taskboard-domain/src/watch.rs`
- `crates/taskboard-state/tests/suite/watch_metrics.rs`
- `crates/taskboard-sync-nextcloud/tests/suite/watch_metrics.rs`

### Files to Modify
- `crates/taskboard-domain/Cargo.toml` (add `tracing-subscriber.workspace = true` to `[dev-dependencies]`)
- `crates/taskboard-domain/src/lib.rs` (declare `pub mod watch;` and re-export `watch::*` + `apply_*_with_index`)
- `crates/taskboard-domain/src/pipeline.rs` (net-zero-line-shift `*_with_index` extraction + bottom delegators)
- `crates/taskboard-domain/src/test_support/mod.rs` (un-gate `tracing_recorder` inside `test_support`)
- `crates/taskboard-domain/src/test_support/tracing_recorder.rs` (additive `RecordedEvent` + `recorded_events()` + `record_bool`)
- `crates/taskboard-state/src/actor.rs` (boot tombstone watch call + `build_observed_remote_index` helper at 3 report arms)
- `crates/taskboard-state/tests/state_engine.rs` (register `watch_metrics` module)
- `crates/taskboard-sync-nextcloud/src/actor.rs` (Deck `RemoteIndex` timing + Deck board/orphan outbox burst metrics)
- `crates/taskboard-sync-nextcloud/tests/nextcloud_wiremock.rs` (register `watch_metrics` module)
- `crates/taskboard-sync-files-nextcloud/src/board_cycle.rs` (Files board/orphan outbox burst metrics + 2 unit tests)

### Commit Plan (Stage 2 — All Commits Green)
1. `feat(domain): pure scale-watch metrics, classifiers, and pipeline index seams (#131, #135, #138)` — `watch.rs`, `pipeline.rs`, `lib.rs`, `Cargo.toml`, `tracing_recorder.rs`, `test_support/mod.rs` + all unit/property/emitter tests.
2. `feat(state): emit boot tombstone and RemoteIndex rebuild watch metrics (#131, #135)` — `taskboard-state/src/actor.rs` + `tests/suite/watch_metrics.rs` + `tests/state_engine.rs`.
3. `feat(sync): emit Deck RemoteIndex timing and Deck/Files outbox burst watch metrics (#131, #138)` — `taskboard-sync-nextcloud/src/actor.rs`, `tests/suite/watch_metrics.rs`, `tests/nextcloud_wiremock.rs`, `taskboard-sync-files-nextcloud/src/board_cycle.rs`.

---

## 6. Stage-2 Dispatch Prompt (Implementation — Paste-Ready)

> Work ONLY inside worktree `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-feat-observability-scale-watch-metrics` on branch `feat/observability-scale-watch-metrics`. Read `.artifacts/templates/stage-digests/implementer.md` first, then read `.artifacts/plans/2026-12-13-observability-scale-watch-metrics-plan.md` in full.
>
> **Long-command & workspace discipline (non-negotiable, restated verbatim):**
> - Never run any `cargo` command bare — route every `cargo` invocation through `scripts/memory-gate.sh <command>` (targeted builds/tests/clippy) or `scripts/run-quality-gates.sh` (full quality gate sequence). For scoped mutation checks use `scripts/mutants-gate.sh --file <path> --re '<unanchored-pattern>'`.
> - Never run the local `cargo llvm-cov` coverage trio (CI's Code Coverage job is the oracle; operator ruling 2026-12-04).
> - Commands expected to run over ~3 minutes must run in the background (no sleep-loop pollers); commit all landed work before any long wait.
> - No push, no pull request, no `--no-verify`. Every commit must build cleanly and pass pre-commit hooks on its own (2026-12-13 ruling: no deliberately red commits; record red-run evidence in commit bodies).
> - Never assert log message text strings (`AGENTS.md` §5); assert typed structs, enums, `tracing::Level`, and structured event fields via `TracingRecorder`.
> - Out-of-scope findings become `backlog:` GitHub issues (search first); report issue numbers.
>
> **Implementation scope & invariants:**
> 1. Implement `.artifacts/plans/2026-12-13-observability-scale-watch-metrics-plan.md` §2–§5 in three clean green commits (domain → state → sync).
> 2. **Critical `pipeline.rs` line-number invariant:** Verify via `git diff crates/taskboard-domain/src/pipeline.rs` that the 20 existing `scripts/mutation-accepted.txt` line numbers in `pipeline.rs` (especially lines 596, 1792, 2446) did NOT shift by even 1 line.
> 3. **Zero behavior change:** Do not modify merge outcomes, SQLite schema/queries, outbox push order, `StateCommand`, or wire formats.
> 4. **Mutation hygiene:** Run a scoped mutation check on the new pure module via `scripts/mutants-gate.sh -p taskboard-domain --file crates/taskboard-domain/src/watch.rs --re 'watch'` (and confirm 0 surviving mutants).
> 5. Before finishing, run the full §10 quality gate via `scripts/run-quality-gates.sh` (`fmt`, `clippy --workspace --all-targets -- -D warnings`, `nextest run --workspace`, `test --doc --workspace`, `deny check`) and report exact commit SHAs, test counts, mutation check output, and any out-of-scope issues opened.

---

## 7. Stage-3 Dispatch Prompt (Review — Paste-Ready)

> Work ONLY inside worktree `/home/viktoria/nextcloud/viktoria/programming/taskboard-WT-feat-observability-scale-watch-metrics` on branch `feat/observability-scale-watch-metrics`. Read `.artifacts/templates/stage-digests/reviewer.md` first, then read `.artifacts/plans/2026-12-13-observability-scale-watch-metrics-plan.md` in full.
>
> **Long-command & workspace discipline (non-negotiable, restated verbatim):**
> - Never run any `cargo` command bare — route every `cargo` invocation through `scripts/memory-gate.sh <command>` or `scripts/run-quality-gates.sh`. Use `scripts/mutants-gate.sh` for any scoped mutation verification.
> - Never run the local `cargo llvm-cov` coverage trio (CI's Code Coverage job is the oracle; operator ruling 2026-12-04).
> - Commands over ~3 minutes run in the background; no sleep-loop pollers.
> - Scope ends at review + PR open only if explicitly authorized by the dispatcher (do not push or open a PR unless ordered by the dispatch message). Never `--no-verify`.
> - Out-of-scope findings become `backlog:` GitHub issues (search first); report issue numbers.
>
> **Chunk-specific traps to audit:**
> 1. **Crate purity (`AGENTS.md` §2):** Confirm `std::time::Instant` and `Utc::now()` appear ZERO times inside `crates/taskboard-domain/src/`. Timing lives strictly in `taskboard-state` and `taskboard-sync-nextcloud`; boot tombstone age uses injected `clock.now()`.
> 2. **Exhaustiveness of all three watch surfaces:**
>    - `#131`: All 4 production `RemoteIndex` rebuild sites (`apply_sync_report` Deck, `apply_files_board_snapshot` Files, `apply_push_report` Failed-with-pushes, Deck `run_cycle` push phase) are instrumented.
>    - `#135`: All 7 tombstonable `PersistedState` tables (`boards`, `stacks`, `tasks`, `labels`, `habits.habits`, `habits.events`, `reflection.entries`) are counted without extra SQLite queries or migrations; `min_tombstones_for_ratio` prevents false warnings on small boards; future-skewed tombstones clamp age to 0 instead of underflowing.
>    - `#138`: All 19 `LocalOp` variants are handled exhaustively in `analyze_outbox_burst` (and `[UpdateTask(t), MoveTask(t)]` is NOT miscounted as coalescible); all 4 non-empty drain sites (Deck board/orphan, Files board/orphan) emit metrics without altering push grouping or order.
> 3. **No text assertions (`AGENTS.md` §5):** Audit every new test to confirm zero assertions on log message text — only typed structs/enums, `tracing::Level`, and structured field keys/values.
> 4. **Zero `scripts/mutation-accepted.txt` line drift:** Confirm `crates/taskboard-domain/src/pipeline.rs` lines 56..2446 did not shift and all new pure code in `watch.rs` and `actor.rs` has tight boundary tests (`<`, `==`, `>`) with 0 surviving mutants.
> 5. **Zero behavior change & zero Sonar duplication:** Confirm no merge, persistence, outbox order, or schema behavior changed, and no tracing emission logic was copy-pasted across crates.
> 6. Re-verify the full §10 quality gate through `scripts/run-quality-gates.sh` and produce the final Stage-3 review report.
