// SPDX-License-Identifier: MIT OR Apache-2.0
//! Pure runtime-observability scale-watch metrics (`#131`, `#135`, `#138`).
//!
//! One home for the threshold constants, sample/stat types, verdict
//! classifiers, and the structured [`tracing`] emitters that measure the
//! three watch conditions the 2026-12-02 operator ruling put under
//! active measurement before the deferred mechanisms land:
//!
//! - `remote_index_rebuild` (`#131`): the per-cycle [`RemoteIndex`]
//!   rebuild's duration and scanned/indexed scale.
//! - `tombstone_bloat` (`#135`): the boot-hydrated tombstone inventory
//!   across the tombstonable tables — DB-bloat diagnostics with zero
//!   extra storage queries and zero migrations.
//! - `outbox_push_burst` (`#138`): a non-empty drain's burst depth and
//!   its redundant (coalescible) op count under the current
//!   `plan_pushes` grouping rules.
//!
//! Everything here is pure data-in/data-out: no I/O, no async, no clock
//! reads (elapsed durations and `now` instants arrive as parameters,
//! measured at the actor boundaries). The emitters write structured
//! fields only — every consumer (and every test) keys on
//! `watch_metric` and the typed fields, never on message text
//! (`AGENTS.md` §5).

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};

use crate::ids::{BoardId, LabelId, RemoteCardRef, RemoteStackRef, StackId, TaskId};
use crate::outbox::{LocalOp, PendingOp};
use crate::persistence::PersistedState;
use crate::remote::RemoteIndex;
use crate::state::AppState;

// ---------------------------------------------------------------------
// #131 — RemoteIndex rebuild watch
// ---------------------------------------------------------------------

/// Which production call site rebuilt the [`RemoteIndex`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RemoteIndexSite {
    /// `taskboard-state`: `ingest_sync_report`'s Deck snapshot arm.
    DeckSyncReport,
    /// `taskboard-state`: `ingest_sync_report`'s Files snapshot arm.
    FilesBoardSnapshot,
    /// `taskboard-state`: `ingest_sync_report`'s failed-with-pushes arm.
    PushReport,
    /// `taskboard-sync-nextcloud`: the `run_cycle` push-overlay build.
    DeckPushPlan,
}

impl RemoteIndexSite {
    /// The structured `site` field's value.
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

/// One observed [`RemoteIndex`] rebuild: where, how much it scanned and
/// indexed, and how long it took (elapsed measured at the actor
/// boundary — never inside this crate).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RemoteIndexRebuildSample {
    /// The rebuild's production call site.
    pub site: RemoteIndexSite,
    /// The entity rows the rebuild scanned (the whole local map).
    pub scanned_tasks: usize,
    /// The stack rows the rebuild scanned.
    pub scanned_stacks: usize,
    /// The label rows the rebuild scanned.
    pub scanned_labels: usize,
    /// The task bindings that landed in the index.
    pub indexed_tasks: usize,
    /// The stack bindings that landed in the index.
    pub indexed_stacks: usize,
    /// The label bindings that landed in the index.
    pub indexed_labels: usize,
    /// The rebuild's wall duration in whole milliseconds.
    pub elapsed_ms: u64,
}

impl RemoteIndexRebuildSample {
    /// Samples a rebuild over a whole [`AppState`] (the
    /// [`RemoteIndex::from_state`] sites).
    #[must_use]
    pub fn from_state_and_index(
        site: RemoteIndexSite,
        state: &AppState,
        index: &RemoteIndex,
        elapsed_ms: u64,
    ) -> Self {
        Self {
            site,
            scanned_tasks: state.tasks.len(),
            scanned_stacks: state.stacks.len(),
            scanned_labels: state.labels.len(),
            indexed_tasks: index.task_by_ref.len(),
            indexed_stacks: index.stack_by_ref.len(),
            indexed_labels: index.label_by_ref.len(),
            elapsed_ms,
        }
    }

    /// Samples a rebuild over hydrated [`PersistedState`] (the
    /// `from_bindings` sites the sync actors run).
    #[must_use]
    pub fn from_persisted_and_index(
        site: RemoteIndexSite,
        persisted: &PersistedState,
        index: &RemoteIndex,
        elapsed_ms: u64,
    ) -> Self {
        Self {
            site,
            scanned_tasks: persisted.tasks.len(),
            scanned_stacks: persisted.stacks.len(),
            scanned_labels: persisted.labels.len(),
            indexed_tasks: index.task_by_ref.len(),
            indexed_stacks: index.stack_by_ref.len(),
            indexed_labels: index.label_by_ref.len(),
            elapsed_ms,
        }
    }

    /// Every row the rebuild scanned, across the three entity kinds.
    #[must_use]
    pub fn scanned_total(&self) -> usize {
        self.scanned_tasks
            .saturating_add(self.scanned_stacks)
            .saturating_add(self.scanned_labels)
    }

    /// Every binding the rebuild indexed, across the three entity kinds.
    #[must_use]
    pub fn indexed_total(&self) -> usize {
        self.indexed_tasks
            .saturating_add(self.indexed_stacks)
            .saturating_add(self.indexed_labels)
    }
}

/// The `remote_index_rebuild` watch's thresholds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RemoteIndexWatchThresholds {
    /// Warn when the rebuild's wall duration reaches or exceeds this
    /// many milliseconds.
    pub warn_elapsed_ms: u64,
    /// Warn when the total scanned entities (tasks + stacks + labels)
    /// reach or exceed this count, even on fast desktop CPUs.
    pub warn_scanned_entities: usize,
}

impl RemoteIndexWatchThresholds {
    /// The ruling's defaults: typical boards (<500 entities) rebuild in
    /// well under a millisecond, so ≥10 ms or ≥5,000 scanned rows is
    /// tangible scale (`#131`'s watch condition).
    pub const DEFAULT: Self = Self {
        warn_elapsed_ms: 10,
        warn_scanned_entities: 5_000,
    };
}

/// The rebuild verdict: under both thresholds, or the exceeded legs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemoteIndexWatchVerdict {
    /// The rebuild is within every threshold.
    Normal,
    /// At least one threshold was reached or exceeded; the legs name
    /// which.
    Warn {
        /// The elapsed threshold was reached or exceeded.
        elapsed_exceeded: bool,
        /// The scanned-entities threshold was reached or exceeded.
        entities_exceeded: bool,
    },
}

/// Classifies one rebuild sample against the thresholds.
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

/// Classifies and emits the rebuild's structured watch event:
/// [`tracing::Level::DEBUG`] when normal, [`tracing::Level::WARN`] when
/// a threshold is exceeded. Returns the verdict.
pub fn emit_remote_index_watch(
    sample: &RemoteIndexRebuildSample,
    thresholds: RemoteIndexWatchThresholds,
) -> RemoteIndexWatchVerdict {
    let verdict = classify_remote_index_rebuild(sample, thresholds);
    match verdict {
        RemoteIndexWatchVerdict::Normal => {
            tracing::debug!(
                watch_metric = "remote_index_rebuild",
                site = sample.site.as_str(),
                elapsed_ms = sample.elapsed_ms,
                scanned_total = sample.scanned_total(),
                indexed_total = sample.indexed_total(),
                scanned_tasks = sample.scanned_tasks,
                scanned_stacks = sample.scanned_stacks,
                scanned_labels = sample.scanned_labels,
                indexed_tasks = sample.indexed_tasks,
                indexed_stacks = sample.indexed_stacks,
                indexed_labels = sample.indexed_labels,
                "remote index rebuilt"
            );
        }
        RemoteIndexWatchVerdict::Warn {
            elapsed_exceeded,
            entities_exceeded,
        } => {
            tracing::warn!(
                watch_metric = "remote_index_rebuild",
                site = sample.site.as_str(),
                elapsed_ms = sample.elapsed_ms,
                scanned_total = sample.scanned_total(),
                indexed_total = sample.indexed_total(),
                elapsed_exceeded,
                entities_exceeded,
                "remote index rebuild watch threshold exceeded"
            );
        }
    }
    verdict
}

// ---------------------------------------------------------------------
// #135 — tombstone / DB-bloat watch
// ---------------------------------------------------------------------

/// The boot-hydrated tombstone inventory across the seven tombstonable
/// tables (`boards`, `stacks`, `tasks`, `labels`, `habits`,
/// `habit_events`, `reflections`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TombstoneStats {
    /// Live rows across the seven tables.
    pub total_live: usize,
    /// Tombstoned rows across the seven tables.
    pub total_tombstones: usize,
    /// Tombstoned boards.
    pub boards_tombstones: usize,
    /// Tombstoned stacks.
    pub stacks_tombstones: usize,
    /// Tombstoned tasks.
    pub tasks_tombstones: usize,
    /// Tombstoned labels.
    pub labels_tombstones: usize,
    /// Tombstoned habits.
    pub habits_tombstones: usize,
    /// Tombstoned habit events.
    pub habit_events_tombstones: usize,
    /// Tombstoned reflection entries.
    pub reflections_tombstones: usize,
    /// Whole days since the oldest tombstone across all seven tables,
    /// clamped to 0 on future clock skew. `None` when there are no
    /// tombstones at all.
    pub oldest_tombstone_age_days: Option<u64>,
}

impl TombstoneStats {
    /// The tombstone share of all rows, floored to a whole percent in
    /// `0..=100` (`0` when there are no rows at all).
    #[must_use]
    pub fn tombstone_ratio_pct(&self) -> u8 {
        let total = self.total_live.saturating_add(self.total_tombstones);
        if total == 0 {
            return 0;
        }
        u8::try_from((self.total_tombstones as u128 * 100) / total as u128).unwrap_or(100)
    }
}

/// The `tombstone_bloat` watch's thresholds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TombstoneWatchThresholds {
    /// Warn when the total tombstones across all tables reach or exceed
    /// this count.
    pub warn_tombstone_count: usize,
    /// Warn when the tombstone ratio (0..=100%) reaches or exceeds this
    /// percentage AND the tombstone count reaches
    /// [`min_tombstones_for_ratio`](Self::min_tombstones_for_ratio).
    pub warn_tombstone_ratio_pct: u8,
    /// Minimum tombstone count before the ratio check can trigger —
    /// suppresses false-positive bloat warnings on tiny/fresh boards.
    pub min_tombstones_for_ratio: usize,
}

impl TombstoneWatchThresholds {
    /// The ruling's defaults: ≥500 dead rows is absolute bloat, and a
    /// ≥50% dead share matters once at least 100 tombstones exist.
    pub const DEFAULT: Self = Self {
        warn_tombstone_count: 500,
        warn_tombstone_ratio_pct: 50,
        min_tombstones_for_ratio: 100,
    };
}

/// The tombstone-inventory verdict: under every threshold, or the
/// exceeded legs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TombstoneWatchVerdict {
    /// The inventory is within every threshold.
    Normal,
    /// At least one threshold was reached or exceeded; the legs name
    /// which.
    Warn {
        /// The absolute-count threshold was reached or exceeded.
        count_exceeded: bool,
        /// The ratio threshold (above its floor) was reached or
        /// exceeded.
        ratio_exceeded: bool,
    },
}

/// One table's live/tombstone fold, plus the oldest tombstone stamp seen
/// across every table folded so far.
#[derive(Default)]
struct TombstoneFold {
    live: usize,
    dead: usize,
    oldest: Option<DateTime<Utc>>,
}

impl TombstoneFold {
    fn observe(&mut self, deleted: bool, stamp: DateTime<Utc>) {
        if deleted {
            self.dead += 1;
            self.oldest = Some(self.oldest.map_or(stamp, |seen| seen.min(stamp)));
        } else {
            self.live += 1;
        }
    }
}

/// Counts every tombstoned row across the seven tombstonable tables in
/// one linear pass over the already-hydrated state — zero extra storage
/// queries, zero migrations. `now` is the caller's instant (the engine's
/// injected clock at boot), never read from a clock here.
#[must_use]
pub fn tombstone_stats(persisted: &PersistedState, now: DateTime<Utc>) -> TombstoneStats {
    let mut boards = TombstoneFold::default();
    for board in persisted.boards.values() {
        boards.observe(board.deleted, board.clocks.deleted);
    }
    let mut stacks = TombstoneFold::default();
    for stack in persisted.stacks.values() {
        stacks.observe(stack.deleted, stack.clocks.deleted);
    }
    let mut tasks = TombstoneFold::default();
    for task in persisted.tasks.values() {
        tasks.observe(task.deleted, task.clocks.deleted);
    }
    let mut labels = TombstoneFold::default();
    for label in persisted.labels.values() {
        labels.observe(label.deleted, label.clocks.deleted);
    }
    let mut habits = TombstoneFold::default();
    for habit in persisted.habits.habits.values() {
        habits.observe(habit.deleted, habit.clocks.deleted);
    }
    let mut habit_events = TombstoneFold::default();
    for event in persisted.habits.events.values() {
        // The event's tombstone is an embedded option, not a flag: the
        // stamp only exists when the tombstone does (the fold ignores a
        // live row's stamp).
        match event.deleted {
            Some(tombstone) => habit_events.observe(true, tombstone.at),
            None => habit_events.observe(false, now),
        }
    }
    let mut reflections = TombstoneFold::default();
    for entry in persisted.reflection.entries.values() {
        reflections.observe(entry.deleted, entry.updated_at);
    }

    let folds = [
        &boards,
        &stacks,
        &tasks,
        &labels,
        &habits,
        &habit_events,
        &reflections,
    ];
    let total_live = folds.iter().map(|fold| fold.live).sum();
    let total_tombstones = folds.iter().map(|fold| fold.dead).sum();
    let oldest = folds.iter().filter_map(|fold| fold.oldest).min();
    TombstoneStats {
        total_live,
        total_tombstones,
        boards_tombstones: boards.dead,
        stacks_tombstones: stacks.dead,
        tasks_tombstones: tasks.dead,
        labels_tombstones: labels.dead,
        habits_tombstones: habits.dead,
        habit_events_tombstones: habit_events.dead,
        reflections_tombstones: reflections.dead,
        oldest_tombstone_age_days: oldest.map(|oldest| {
            let days = (now - oldest).num_days().max(0);
            u64::try_from(days).unwrap_or(0)
        }),
    }
}

/// Classifies the tombstone inventory against the thresholds.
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

/// Classifies and emits the boot tombstone diagnostics:
/// [`tracing::Level::INFO`] when normal (the boot log's inventory
/// event), [`tracing::Level::WARN`] when a threshold is exceeded.
/// Returns the verdict.
pub fn emit_tombstone_watch(
    stats: &TombstoneStats,
    thresholds: TombstoneWatchThresholds,
) -> TombstoneWatchVerdict {
    let verdict = classify_tombstones(stats, thresholds);
    match verdict {
        TombstoneWatchVerdict::Normal => {
            tracing::info!(
                watch_metric = "tombstone_bloat",
                total_live = stats.total_live,
                total_tombstones = stats.total_tombstones,
                tombstone_ratio_pct = stats.tombstone_ratio_pct(),
                boards_tombstones = stats.boards_tombstones,
                stacks_tombstones = stats.stacks_tombstones,
                tasks_tombstones = stats.tasks_tombstones,
                labels_tombstones = stats.labels_tombstones,
                habits_tombstones = stats.habits_tombstones,
                habit_events_tombstones = stats.habit_events_tombstones,
                reflections_tombstones = stats.reflections_tombstones,
                oldest_tombstone_age_days = stats.oldest_tombstone_age_days,
                "boot tombstone diagnostics"
            );
        }
        TombstoneWatchVerdict::Warn {
            count_exceeded,
            ratio_exceeded,
        } => {
            tracing::warn!(
                watch_metric = "tombstone_bloat",
                total_live = stats.total_live,
                total_tombstones = stats.total_tombstones,
                tombstone_ratio_pct = stats.tombstone_ratio_pct(),
                boards_tombstones = stats.boards_tombstones,
                stacks_tombstones = stats.stacks_tombstones,
                tasks_tombstones = stats.tasks_tombstones,
                labels_tombstones = stats.labels_tombstones,
                habits_tombstones = stats.habits_tombstones,
                habit_events_tombstones = stats.habit_events_tombstones,
                reflections_tombstones = stats.reflections_tombstones,
                oldest_tombstone_age_days = stats.oldest_tombstone_age_days,
                count_exceeded,
                ratio_exceeded,
                "boot tombstone watch threshold exceeded"
            );
        }
    }
    verdict
}

// ---------------------------------------------------------------------
// #138 — outbox push-burst watch
// ---------------------------------------------------------------------

/// Which outbox drain site produced the burst sample.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OutboxDrainSite {
    /// `taskboard-sync-nextcloud`'s per-board drain.
    DeckBoardDrain,
    /// `taskboard-sync-nextcloud`'s standalone orphan drain.
    DeckOrphanDrain,
    /// `taskboard-sync-files-nextcloud`'s per-board drain.
    FilesBoardDrain,
    /// `taskboard-sync-files-nextcloud`'s standalone orphan drain.
    FilesOrphanDrain,
}

impl OutboxDrainSite {
    /// The structured `site` field's value.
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

/// One non-empty drain's burst shape: how many ops it saw, how many
/// distinct entities they target, and how many of them the current
/// `plan_pushes` grouping rules collapse onto an earlier sibling.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct OutboxBurstStats {
    /// The drain's op count (`== ops.len()`).
    pub queued_ops: usize,
    /// Distinct target entities across the six families (tasks, stacks,
    /// labels, boards, remote card refs, remote stack refs).
    pub distinct_entities: usize,
    /// Ops the grouping rules fold onto a sibling in the same drain
    /// (the at-rest compaction headroom, `#138`).
    pub coalescible_ops: usize,
}

/// One task's op mix under the planner's task rules: a delete subsumes
/// every sibling; absent a delete, a create subsumes the row mutations
/// while the app-data lane stays its own group; absent both, edits,
/// moves, and app-data each collapse to one group.
#[derive(Default)]
struct TaskFold {
    has_delete: bool,
    has_create: bool,
    edits: usize,
    moves: usize,
    appdata: usize,
}

impl TaskFold {
    /// The card-row write ops (everything but the app-data lane).
    fn rows(&self) -> usize {
        usize::from(self.has_create) + usize::from(self.has_delete) + self.edits + self.moves
    }
    fn coalescible(&self) -> usize {
        if self.has_delete {
            self.rows().saturating_add(self.appdata).saturating_sub(1)
        } else if self.has_create {
            self.rows()
                .saturating_sub(1)
                .saturating_add(self.appdata.saturating_sub(1))
        } else {
            self.edits.saturating_sub(1)
                + self.moves.saturating_sub(1)
                + self.appdata.saturating_sub(1)
        }
    }
}

/// One board's op mix: row ops (`UpdateBoard`/`DeleteBoard`) and the
/// flush lane; a delete dominates both.
#[derive(Default)]
struct BoardFold {
    has_delete: bool,
    row_ops: usize,
    flush_ops: usize,
}

impl BoardFold {
    fn coalescible(&self) -> usize {
        if self.has_delete {
            self.row_ops
                .saturating_add(self.flush_ops)
                .saturating_sub(1)
        } else {
            self.row_ops.saturating_sub(1) + self.flush_ops.saturating_sub(1)
        }
    }
}

/// The one-group-per-entity families' redundant count: every duplicate
/// beyond the first op is coalescible.
fn collapses(values: impl Iterator<Item = usize>) -> usize {
    values.map(|count| count.saturating_sub(1)).sum()
}

/// Analyzes one non-empty drain's ops under the normative `plan_pushes`
/// grouping rules (`#138`): the task family's delete dominance and
/// create subsumption, the edit/move split, the stack/label/board
/// one-group-per-entity collapses, and the uncoalesced remote
/// ref-deletes (duplicates only). Pure and order-independent.
#[must_use]
pub fn analyze_outbox_burst(ops: &[PendingOp]) -> OutboxBurstStats {
    let mut tasks: BTreeMap<TaskId, TaskFold> = BTreeMap::new();
    let mut stacks: BTreeMap<StackId, usize> = BTreeMap::new();
    let mut labels: BTreeMap<LabelId, usize> = BTreeMap::new();
    let mut boards: BTreeMap<BoardId, BoardFold> = BTreeMap::new();
    let mut ref_cards: BTreeMap<RemoteCardRef, usize> = BTreeMap::new();
    let mut ref_stacks: BTreeMap<RemoteStackRef, usize> = BTreeMap::new();

    for entry in ops {
        match entry.op {
            LocalOp::CreateTask(task) => {
                tasks.entry(task).or_default().has_create = true;
            }
            LocalOp::DeleteTask(task) => {
                tasks.entry(task).or_default().has_delete = true;
            }
            LocalOp::UpdateTask(task)
            | LocalOp::AssignLabel(task, _)
            | LocalOp::UnassignLabel(task, _) => {
                tasks.entry(task).or_default().edits += 1;
            }
            LocalOp::MoveTask(task) => {
                tasks.entry(task).or_default().moves += 1;
            }
            LocalOp::UpdateAppData(task) => {
                tasks.entry(task).or_default().appdata += 1;
            }
            LocalOp::CreateStack(stack)
            | LocalOp::RenameStack(stack)
            | LocalOp::MoveStack(stack)
            | LocalOp::DeleteStack(stack) => {
                *stacks.entry(stack).or_default() += 1;
            }
            LocalOp::CreateLabel(label)
            | LocalOp::UpdateLabel(label)
            | LocalOp::DeleteLabel(label) => {
                *labels.entry(label).or_default() += 1;
            }
            LocalOp::UpdateBoard(board) => {
                boards.entry(board).or_default().row_ops += 1;
            }
            LocalOp::DeleteBoard(board) => {
                let fold = boards.entry(board).or_default();
                fold.has_delete = true;
                fold.row_ops += 1;
            }
            LocalOp::FlushBoardAppData(board) => {
                boards.entry(board).or_default().flush_ops += 1;
            }
            LocalOp::DeleteRemoteCard { card, .. } => {
                *ref_cards.entry(card).or_default() += 1;
            }
            LocalOp::DeleteRemoteStack { stack, .. } => {
                *ref_stacks.entry(stack).or_default() += 1;
            }
        }
    }

    let task_coalescible: usize = tasks.values().map(TaskFold::coalescible).sum();
    let board_coalescible: usize = boards.values().map(BoardFold::coalescible).sum();
    let stack_coalescible = collapses(stacks.values().copied());
    let label_coalescible = collapses(labels.values().copied());
    let ref_card_coalescible = collapses(ref_cards.values().copied());
    let ref_stack_coalescible = collapses(ref_stacks.values().copied());
    OutboxBurstStats {
        queued_ops: ops.len(),
        distinct_entities: tasks.len()
            + stacks.len()
            + labels.len()
            + boards.len()
            + ref_cards.len()
            + ref_stacks.len(),
        coalescible_ops: task_coalescible
            + board_coalescible
            + stack_coalescible
            + label_coalescible
            + ref_card_coalescible
            + ref_stack_coalescible,
    }
}

/// The `outbox_push_burst` watch's thresholds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutboxWatchThresholds {
    /// Warn when a single non-empty drain sees at least this many
    /// queued ops.
    pub warn_queued_ops: usize,
    /// Warn when a single non-empty drain sees at least this many
    /// redundant (coalescible) ops.
    pub warn_coalescible_ops: usize,
}

impl OutboxWatchThresholds {
    /// The ruling's defaults: interactive edits enqueue 1–5 ops per
    /// cycle, so ≥50 queued ops is an offline/bulk burst and ≥20
    /// coalescible ops is meaningful at-rest compaction headroom.
    pub const DEFAULT: Self = Self {
        warn_queued_ops: 50,
        warn_coalescible_ops: 20,
    };
}

/// The burst verdict: under both thresholds, or the exceeded legs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutboxWatchVerdict {
    /// The burst is within every threshold.
    Normal,
    /// At least one threshold was reached or exceeded; the legs name
    /// which.
    Warn {
        /// The queued-ops threshold was reached or exceeded.
        depth_exceeded: bool,
        /// The coalescible-ops threshold was reached or exceeded.
        redundant_exceeded: bool,
    },
}

/// Classifies one burst sample against the thresholds.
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

/// Classifies and emits one drain's structured burst event:
/// [`tracing::Level::DEBUG`] when normal, [`tracing::Level::WARN`] when
/// a threshold is exceeded. `planned_groups` is the drain's actual
/// `plan_pushes` group count — the burst stats' companion fact.
/// Returns the verdict.
pub fn emit_outbox_burst_watch(
    site: OutboxDrainSite,
    stats: &OutboxBurstStats,
    planned_groups: usize,
    thresholds: OutboxWatchThresholds,
) -> OutboxWatchVerdict {
    let verdict = classify_outbox_burst(stats, thresholds);
    match verdict {
        OutboxWatchVerdict::Normal => {
            tracing::debug!(
                watch_metric = "outbox_push_burst",
                site = site.as_str(),
                queued_ops = stats.queued_ops,
                distinct_entities = stats.distinct_entities,
                coalescible_ops = stats.coalescible_ops,
                planned_groups,
                "outbox drain burst metrics"
            );
        }
        OutboxWatchVerdict::Warn {
            depth_exceeded,
            redundant_exceeded,
        } => {
            tracing::warn!(
                watch_metric = "outbox_push_burst",
                site = site.as_str(),
                queued_ops = stats.queued_ops,
                distinct_entities = stats.distinct_entities,
                coalescible_ops = stats.coalescible_ops,
                planned_groups,
                depth_exceeded,
                redundant_exceeded,
                "outbox drain watch threshold exceeded"
            );
        }
    }
    verdict
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone as _;
    use proptest::prelude::*;
    use tracing::Level;
    use tracing_subscriber::layer::SubscriberExt as _;
    use uuid::Uuid;

    use crate::ids::{BoardId, HabitId, LabelId, ReflectionId, StackId, TaskId};
    use crate::outbox::{OpId, PendingOp};
    use crate::persistence::PersistedState;
    use crate::test_support::tracing_recorder::TracingRecorder;
    use crate::test_support::{mint_board, mint_label, mint_stack, mint_task};

    use super::*;

    /// A fixed UTC instant for fixture stamps.
    fn ts(secs: i64) -> chrono::DateTime<chrono::Utc> {
        chrono::Utc.timestamp_opt(secs, 0).unwrap()
    }

    /// The fixed "now" every tombstone fixture measures against.
    fn now() -> chrono::DateTime<chrono::Utc> {
        ts(1_000_000)
    }

    /// A live habit of `board` with the deterministic id `raw`.
    fn habit(
        raw: u128,
        board: BoardId,
        deleted: bool,
        stamp: chrono::DateTime<chrono::Utc>,
    ) -> crate::habit::Habit {
        crate::habit::Habit {
            id: HabitId::from_uuid(Uuid::from_u128(raw)),
            board,
            title: "water".into(),
            description: String::new(),
            target: crate::habit::HabitTarget::PerDay(crate::habit::NonZeroCount::new(3).unwrap()),
            order: 0,
            anchor_time: None,
            anchor_day: None,
            scheduled_days: None,
            reminder: None,
            clocks: crate::habit::HabitClocks::all(stamp),
            continued_from: None,
            deleted,
            by: None,
            paused_until: None,
        }
    }

    /// A habit-completion event with an optional tombstone at `stamp`.
    fn habit_event(
        raw: u128,
        deleted_at: Option<chrono::DateTime<chrono::Utc>>,
    ) -> crate::habit_event::HabitEvent {
        crate::habit_event::HabitEvent {
            id: crate::habit_event::HabitEventId::from(Uuid::from_u128(raw)),
            habit: HabitId::from_uuid(Uuid::from_u128(0x42)),
            kind: crate::habit_event::HabitEventKind::Completion,
            at: ts(900_000),
            by: None,
            deleted: deleted_at.map(|at| crate::habit_event::HabitEventTombstone { at, by: None }),
        }
    }

    /// A reflection entry, tombstoned at `stamp` when `deleted`.
    fn reflection(
        raw: u128,
        deleted: bool,
        stamp: chrono::DateTime<chrono::Utc>,
    ) -> crate::reflection::ReflectionEntry {
        crate::reflection::ReflectionEntry {
            id: ReflectionId::from_uuid(Uuid::from_u128(raw)),
            cadence: crate::reflection::ReviewCadence::Week,
            day: chrono::NaiveDate::from_ymd_opt(2026, 12, 13).unwrap(),
            window_start: stamp,
            window_end: stamp,
            text: String::new(),
            attributes: crate::reflection::ReflectionAttributes::default(),
            created_at: stamp,
            updated_at: stamp,
            deleted,
        }
    }

    /// A bound task: `remote` set so the index indexes it.
    fn bound(task: &mut crate::entities::Task, raw: u64) {
        task.remote = Some(crate::ids::RemoteCardRef {
            board: crate::ids::RemoteBoardId::deck(raw),
            stack: crate::ids::RemoteStackId::deck(raw),
            card: crate::ids::RemoteCardId::deck(raw),
        });
    }

    // ---- #131: RemoteIndex rebuild watch -------------------------------

    #[test]
    fn remote_index_site_tags_are_distinct_and_non_empty() {
        let tags = [
            RemoteIndexSite::DeckSyncReport.as_str(),
            RemoteIndexSite::FilesBoardSnapshot.as_str(),
            RemoteIndexSite::PushReport.as_str(),
            RemoteIndexSite::DeckPushPlan.as_str(),
        ];
        for tag in &tags {
            assert_ne!(*tag, "");
        }
        assert_eq!(
            tags.iter().collect::<std::collections::BTreeSet<_>>().len(),
            tags.len(),
            "the four site tags are pairwise distinct"
        );
    }

    #[test]
    fn remote_index_sample_counts_scanned_and_indexed_separately() {
        // Two bound tasks + one unbound; one bound stack + one unbound;
        // one bound label + two unbound — scanned counts every row,
        // indexed only the bound ones.
        let board = mint_board(1, "b");
        let stack = mint_stack(2, board.id, "s");
        let mut bound_stack = mint_stack(3, board.id, "s2");
        bound_stack.remote = Some(crate::ids::RemoteStackRef {
            board: crate::ids::RemoteBoardId::deck(7),
            stack: crate::ids::RemoteStackId::deck(8),
        });
        let mut t0 = mint_task(10, stack.id, "bound");
        bound(&mut t0, 100);
        let mut t1 = mint_task(11, stack.id, "bound2");
        bound(&mut t1, 101);
        let mut l0 = mint_label(20, board.id, "bound");
        l0.remote = Some(crate::ids::RemoteLabelRef {
            board: crate::ids::RemoteBoardId::deck(7),
            label: crate::ids::RemoteLabelId::deck(9),
        });

        let mut state = PersistedState::default();
        state.boards.insert(board.id, board);
        state.stacks.insert(stack.id, stack);
        state.stacks.insert(bound_stack.id, bound_stack);
        state.tasks.insert(t0.id, t0);
        state.tasks.insert(t1.id, t1);
        state
            .tasks
            .insert(task_id(12), mint_task(12, stack_id(2), "unbound"));
        state.labels.insert(l0.id, l0);
        state
            .labels
            .insert(label_id(21), mint_label(21, board_id(1), "u1"));
        state
            .labels
            .insert(label_id(22), mint_label(22, board_id(1), "u2"));
        let index = RemoteIndex::from_state(&AppState::from(state.clone()));

        let sample = RemoteIndexRebuildSample::from_state_and_index(
            RemoteIndexSite::DeckSyncReport,
            &AppState::from(state.clone()),
            &index,
            3,
        );
        assert_eq!(sample.scanned_tasks, 3);
        assert_eq!(sample.scanned_stacks, 2);
        assert_eq!(sample.scanned_labels, 3);
        assert_eq!(sample.scanned_total(), 8);
        assert_eq!(sample.indexed_tasks, 2);
        assert_eq!(sample.indexed_stacks, 1);
        assert_eq!(sample.indexed_labels, 1);
        assert_eq!(sample.indexed_total(), 4);
        assert_eq!(sample.elapsed_ms, 3);
        assert_eq!(sample.site, RemoteIndexSite::DeckSyncReport);

        // The persisted-state constructor counts the same rows.
        let persisted_sample = RemoteIndexRebuildSample::from_persisted_and_index(
            RemoteIndexSite::DeckPushPlan,
            &state,
            &index,
            1,
        );
        assert_eq!(persisted_sample.scanned_total(), sample.scanned_total());
        assert_eq!(persisted_sample.indexed_total(), sample.indexed_total());
        assert_eq!(persisted_sample.site, RemoteIndexSite::DeckPushPlan);
    }

    #[test]
    fn classify_remote_index_rebuild_boundaries() {
        // T = 10 ms, E = 5000 entities.
        let thresholds = RemoteIndexWatchThresholds::DEFAULT;
        let sample = |elapsed_ms: u64, scanned: usize| RemoteIndexRebuildSample {
            site: RemoteIndexSite::PushReport,
            scanned_tasks: scanned,
            scanned_stacks: 0,
            scanned_labels: 0,
            indexed_tasks: 0,
            indexed_stacks: 0,
            indexed_labels: 0,
            elapsed_ms,
        };
        assert_eq!(
            classify_remote_index_rebuild(&sample(9, 4_999), thresholds),
            RemoteIndexWatchVerdict::Normal,
            "both legs one below the thresholds stay normal"
        );
        assert_eq!(
            classify_remote_index_rebuild(&sample(10, 0), thresholds),
            RemoteIndexWatchVerdict::Warn {
                elapsed_exceeded: true,
                entities_exceeded: false
            }
        );
        assert!(
            matches!(
                classify_remote_index_rebuild(&sample(11, 0), thresholds),
                RemoteIndexWatchVerdict::Warn {
                    elapsed_exceeded: true,
                    entities_exceeded: false
                }
            ),
            "one above the elapsed threshold stays an elapsed-only warn"
        );
        assert_eq!(
            classify_remote_index_rebuild(&sample(0, 5_000), thresholds),
            RemoteIndexWatchVerdict::Warn {
                elapsed_exceeded: false,
                entities_exceeded: true
            }
        );
        assert!(
            matches!(
                classify_remote_index_rebuild(&sample(0, 5_001), thresholds),
                RemoteIndexWatchVerdict::Warn {
                    elapsed_exceeded: false,
                    entities_exceeded: true
                }
            ),
            "one above the entities threshold stays an entities-only warn"
        );
        assert_eq!(
            classify_remote_index_rebuild(&sample(10, 5_000), thresholds),
            RemoteIndexWatchVerdict::Warn {
                elapsed_exceeded: true,
                entities_exceeded: true
            }
        );
    }

    #[test]
    fn emit_remote_index_watch_records_debug_when_normal_and_warn_when_exceeded() {
        let recorder = TracingRecorder::default();
        let _guard = tracing::subscriber::set_default(
            tracing_subscriber::Registry::default().with(recorder.clone()),
        );

        let normal = RemoteIndexRebuildSample {
            site: RemoteIndexSite::DeckSyncReport,
            scanned_tasks: 2,
            scanned_stacks: 1,
            scanned_labels: 0,
            indexed_tasks: 1,
            indexed_stacks: 1,
            indexed_labels: 0,
            elapsed_ms: 1,
        };
        assert_eq!(
            emit_remote_index_watch(&normal, RemoteIndexWatchThresholds::DEFAULT),
            RemoteIndexWatchVerdict::Normal
        );
        let hot = RemoteIndexRebuildSample {
            site: RemoteIndexSite::DeckPushPlan,
            scanned_tasks: 6_000,
            scanned_stacks: 0,
            scanned_labels: 0,
            indexed_tasks: 0,
            indexed_stacks: 0,
            indexed_labels: 0,
            elapsed_ms: 12,
        };
        assert_eq!(
            emit_remote_index_watch(&hot, RemoteIndexWatchThresholds::DEFAULT),
            RemoteIndexWatchVerdict::Warn {
                elapsed_exceeded: true,
                entities_exceeded: true
            }
        );

        let events = recorder.recorded_events();
        let metric_events: Vec<_> = events
            .iter()
            .filter(|event| {
                event.fields.get("watch_metric").map(String::as_str) == Some("remote_index_rebuild")
            })
            .collect();
        assert_eq!(metric_events.len(), 2, "one event per emit");
        let normal_event = metric_events[0];
        assert_eq!(normal_event.level, Level::DEBUG);
        assert_eq!(
            normal_event.fields.get("site").map(String::as_str),
            Some("deck_sync_report")
        );
        assert_eq!(
            normal_event.fields.get("elapsed_ms").map(String::as_str),
            Some("1")
        );
        assert_eq!(
            normal_event.fields.get("scanned_total").map(String::as_str),
            Some("3")
        );
        assert_eq!(
            normal_event.fields.get("indexed_total").map(String::as_str),
            Some("2")
        );
        assert!(
            !normal_event.fields.contains_key("elapsed_exceeded"),
            "the normal event carries no verdict legs"
        );
        let warn_event = metric_events[1];
        assert_eq!(warn_event.level, Level::WARN);
        assert_eq!(
            warn_event.fields.get("site").map(String::as_str),
            Some("deck_push_plan")
        );
        assert_eq!(
            warn_event
                .fields
                .get("elapsed_exceeded")
                .map(String::as_str),
            Some("true")
        );
        assert_eq!(
            warn_event
                .fields
                .get("entities_exceeded")
                .map(String::as_str),
            Some("true")
        );
    }

    // ---- #135: tombstone / DB-bloat watch -------------------------------

    #[test]
    fn tombstone_stats_empty_state_is_zero_with_no_oldest_age() {
        let stats = tombstone_stats(&PersistedState::default(), now());
        assert_eq!(stats.total_live, 0);
        assert_eq!(stats.total_tombstones, 0);
        assert_eq!(stats.tombstone_ratio_pct(), 0);
        assert_eq!(stats.oldest_tombstone_age_days, None);
        assert_eq!(
            classify_tombstones(&stats, TombstoneWatchThresholds::DEFAULT),
            TombstoneWatchVerdict::Normal
        );
    }

    #[test]
    fn tombstone_stats_counts_every_tombstonable_table_and_tracks_oldest_age() {
        let board = mint_board(1, "b");
        let stack = mint_stack(2, board.id, "s");
        let task_stack = stack.id;
        let mut state = PersistedState::default();
        // boards: 2 live + 1 dead (oldest at now - 1 day).
        let mut dead_board = mint_board(3, "dead");
        dead_board.deleted = true;
        dead_board.clocks.deleted = ts(1_000_000 - 86_400);
        state.boards.insert(board.id, board.clone());
        state
            .boards
            .insert(mint_board(4, "b2").id, mint_board(4, "b2"));
        state.boards.insert(dead_board.id, dead_board);
        // stacks: 1 live + 2 dead.
        let mut dead_stack = mint_stack(5, board.id, "d1");
        dead_stack.deleted = true;
        dead_stack.clocks.deleted = ts(999_000);
        let mut dead_stack2 = mint_stack(6, board.id, "d2");
        dead_stack2.deleted = true;
        dead_stack2.clocks.deleted = ts(998_000);
        state.stacks.insert(stack.id, stack);
        state.stacks.insert(dead_stack.id, dead_stack);
        state.stacks.insert(dead_stack2.id, dead_stack2);
        // tasks: 3 live + 1 dead (oldest task tombstone now - 3 days).
        let mut dead_task = mint_task(10, task_stack, "dead");
        dead_task.deleted = true;
        dead_task.clocks.deleted = ts(1_000_000 - 3 * 86_400);
        for raw in [7u128, 8, 9] {
            let live = mint_task(raw, task_stack, "live");
            state.tasks.insert(live.id, live);
        }
        state.tasks.insert(dead_task.id, dead_task);
        // labels: 2 live + 1 dead.
        let mut dead_label = mint_label(20, board.id, "dead");
        dead_label.deleted = true;
        dead_label.clocks.deleted = ts(997_000);
        for raw in [21u128, 22] {
            let live = mint_label(raw, board.id, "live");
            state.labels.insert(live.id, live);
        }
        state.labels.insert(dead_label.id, dead_label);
        // habits: 1 live + 1 dead (stamp now - 2 days).
        state.habits.habits.insert(
            HabitId::from_uuid(Uuid::from_u128(0x41)),
            habit(0x41, board.id, false, ts(999_999)),
        );
        let dead_habit_stamp = ts(1_000_000 - 2 * 86_400);
        state.habits.habits.insert(
            HabitId::from_uuid(Uuid::from_u128(0x42)),
            habit(0x42, board.id, true, dead_habit_stamp),
        );
        // habit events: 1 live + 1 dead — the OLDEST tombstone of all
        // (now - 5 days), in a late table to catch any omitted table or
        // min/max confusion.
        state.habits.events.insert(
            crate::habit_event::HabitEventId::from(Uuid::from_u128(0xE1)),
            habit_event(0xE1, None),
        );
        state.habits.events.insert(
            crate::habit_event::HabitEventId::from(Uuid::from_u128(0xE2)),
            habit_event(0xE2, Some(ts(1_000_000 - 5 * 86_400))),
        );
        // reflections: 1 live + 1 dead (sub-day stamp — not the oldest).
        state.reflection.entries.insert(
            ReflectionId::from_uuid(Uuid::from_u128(0xF1)),
            reflection(0xF1, false, ts(999_999)),
        );
        state.reflection.entries.insert(
            ReflectionId::from_uuid(Uuid::from_u128(0xF2)),
            reflection(0xF2, true, ts(1_000_000 - 3_600)),
        );

        let inventory = tombstone_stats(&state, now());
        assert_eq!(inventory.boards_tombstones, 1);
        assert_eq!(inventory.stacks_tombstones, 2);
        assert_eq!(inventory.tasks_tombstones, 1);
        assert_eq!(inventory.labels_tombstones, 1);
        assert_eq!(inventory.habits_tombstones, 1);
        assert_eq!(inventory.habit_events_tombstones, 1);
        assert_eq!(inventory.reflections_tombstones, 1);
        assert_eq!(inventory.total_tombstones, 8);
        // live: 2 boards + 1 stack + 3 tasks + 2 labels + 1 habit
        // + 1 event + 1 reflection = 11.
        assert_eq!(inventory.total_live, 11);
        assert_eq!(
            inventory.oldest_tombstone_age_days,
            Some(5),
            "the oldest tombstone is the habit event at now - 5 days"
        );
        // Ratio: 8 / (11 + 8) = 42%.
        assert_eq!(inventory.tombstone_ratio_pct(), 42);
    }

    #[test]
    fn tombstone_age_clamps_future_skew_and_sub_day_tombstones_to_zero() {
        let mut state = PersistedState::default();
        let board = mint_board(1, "b");
        state.boards.insert(board.id, board);
        let mut future_dead = mint_task(10, StackId::from_uuid(Uuid::from_u128(2)), "future");
        future_dead.deleted = true;
        future_dead.clocks.deleted = ts(1_000_000 + 2 * 86_400);
        state.tasks.insert(future_dead.id, future_dead);
        let future_stats = tombstone_stats(&state, now());
        assert_eq!(
            future_stats.oldest_tombstone_age_days,
            Some(0),
            "future clock skew clamps to zero, never underflows"
        );

        let mut sub_day_state = PersistedState::default();
        let board2 = mint_board(5, "b");
        sub_day_state.boards.insert(board2.id, board2);
        let mut fresh_dead = mint_task(11, StackId::from_uuid(Uuid::from_u128(6)), "fresh");
        fresh_dead.deleted = true;
        fresh_dead.clocks.deleted = ts(1_000_000 - 3_600);
        sub_day_state.tasks.insert(fresh_dead.id, fresh_dead);
        let fresh_stats = tombstone_stats(&sub_day_state, now());
        assert_eq!(fresh_stats.oldest_tombstone_age_days, Some(0));
    }

    #[test]
    fn tombstone_ratio_pct_integer_boundaries() {
        let stats = |live: usize, dead: usize| TombstoneStats {
            total_live: live,
            total_tombstones: dead,
            ..TombstoneStats::default()
        };
        assert_eq!(stats(0, 0).tombstone_ratio_pct(), 0, "no rows at all");
        assert_eq!(stats(0, 5).tombstone_ratio_pct(), 100, "all rows dead");
        assert_eq!(stats(3, 1).tombstone_ratio_pct(), 25);
        assert_eq!(stats(1, 1).tombstone_ratio_pct(), 50);
        assert_eq!(
            stats(51, 49).tombstone_ratio_pct(),
            49,
            "integer floor, never rounds up"
        );
    }

    #[test]
    fn classify_tombstones_boundaries() {
        // Defaults: count 500, ratio 50%, floor 100.
        let thresholds = TombstoneWatchThresholds::DEFAULT;
        let stats = |live: usize, dead: usize| TombstoneStats {
            total_live: live,
            total_tombstones: dead,
            ..TombstoneStats::default()
        };
        // 99 dead at a 100% ratio: the ratio leg is armed (>= floor) but
        // the count is one below, and the ratio must NOT warn alone.
        assert_eq!(
            classify_tombstones(&stats(0, 99), thresholds),
            TombstoneWatchVerdict::Normal
        );
        // 100 dead (floor reached) at 49%: one below the ratio.
        assert_eq!(
            classify_tombstones(&stats(104, 100), thresholds),
            TombstoneWatchVerdict::Normal
        );
        // 100 dead (floor reached) at exactly 50%: ratio-only warn.
        assert_eq!(
            classify_tombstones(&stats(100, 100), thresholds),
            TombstoneWatchVerdict::Warn {
                count_exceeded: false,
                ratio_exceeded: true
            }
        );
        // 499 dead at a low ratio: one below the count.
        assert_eq!(
            classify_tombstones(&stats(1_500, 499), thresholds),
            TombstoneWatchVerdict::Normal
        );
        // 500 dead at a low ratio (25%): count-only warn.
        assert_eq!(
            classify_tombstones(&stats(1_500, 500), thresholds),
            TombstoneWatchVerdict::Warn {
                count_exceeded: true,
                ratio_exceeded: false
            }
        );
        // 500 dead at 83%: both legs.
        assert_eq!(
            classify_tombstones(&stats(100, 500), thresholds),
            TombstoneWatchVerdict::Warn {
                count_exceeded: true,
                ratio_exceeded: true
            }
        );
    }

    #[test]
    fn emit_tombstone_watch_records_info_when_normal_and_warn_when_exceeded() {
        let recorder = TracingRecorder::default();
        let _guard = tracing::subscriber::set_default(
            tracing_subscriber::Registry::default().with(recorder.clone()),
        );

        let normal = TombstoneStats {
            total_live: 11,
            total_tombstones: 3,
            boards_tombstones: 1,
            tasks_tombstones: 2,
            oldest_tombstone_age_days: Some(5),
            ..TombstoneStats::default()
        };
        assert_eq!(
            emit_tombstone_watch(&normal, TombstoneWatchThresholds::DEFAULT),
            TombstoneWatchVerdict::Normal
        );
        let hot = TombstoneStats {
            total_live: 100,
            total_tombstones: 100,
            tasks_tombstones: 100,
            oldest_tombstone_age_days: None,
            ..TombstoneStats::default()
        };
        assert_eq!(
            emit_tombstone_watch(&hot, TombstoneWatchThresholds::DEFAULT),
            TombstoneWatchVerdict::Warn {
                count_exceeded: false,
                ratio_exceeded: true
            }
        );

        let events = recorder.recorded_events();
        let metric_events: Vec<_> = events
            .iter()
            .filter(|event| {
                event.fields.get("watch_metric").map(String::as_str) == Some("tombstone_bloat")
            })
            .collect();
        assert_eq!(metric_events.len(), 2, "one event per emit");
        let normal_event = metric_events[0];
        assert_eq!(normal_event.level, Level::INFO);
        assert_eq!(
            normal_event.fields.get("total_live").map(String::as_str),
            Some("11")
        );
        assert_eq!(
            normal_event
                .fields
                .get("total_tombstones")
                .map(String::as_str),
            Some("3")
        );
        assert_eq!(
            normal_event
                .fields
                .get("tasks_tombstones")
                .map(String::as_str),
            Some("2")
        );
        assert_eq!(
            normal_event
                .fields
                .get("oldest_tombstone_age_days")
                .map(String::as_str),
            Some("5")
        );
        assert!(
            !normal_event.fields.contains_key("count_exceeded"),
            "the normal event carries no verdict legs"
        );
        let warn_event = metric_events[1];
        assert_eq!(warn_event.level, Level::WARN);
        assert_eq!(
            warn_event
                .fields
                .get("total_tombstones")
                .map(String::as_str),
            Some("100")
        );
        assert_eq!(
            warn_event
                .fields
                .get("tombstone_ratio_pct")
                .map(String::as_str),
            Some("50")
        );
        assert_eq!(
            warn_event.fields.get("count_exceeded").map(String::as_str),
            Some("false")
        );
        assert_eq!(
            warn_event.fields.get("ratio_exceeded").map(String::as_str),
            Some("true")
        );
        assert!(
            !warn_event.fields.contains_key("oldest_tombstone_age_days"),
            "the age field is omitted when there is no tombstone stamp"
        );
    }

    // ---- #138: outbox burst watch ---------------------------------------

    /// A `PendingOp` over `op` with a deterministic id.
    fn pending(seq: u128, op: LocalOp) -> PendingOp {
        PendingOp {
            op_id: OpId(Uuid::from_u128(seq)),
            op,
            queued_at: ts(1_000),
        }
    }

    fn task_id(raw: u128) -> TaskId {
        TaskId::from_uuid(Uuid::from_u128(raw))
    }

    fn stack_id(raw: u128) -> StackId {
        StackId::from_uuid(Uuid::from_u128(raw))
    }

    fn label_id(raw: u128) -> LabelId {
        LabelId::from_uuid(Uuid::from_u128(raw))
    }

    fn board_id(raw: u128) -> BoardId {
        BoardId::from_uuid(Uuid::from_u128(raw))
    }

    fn card_ref(raw: u64) -> crate::ids::RemoteCardRef {
        crate::ids::RemoteCardRef {
            board: crate::ids::RemoteBoardId::deck(raw),
            stack: crate::ids::RemoteStackId::deck(raw),
            card: crate::ids::RemoteCardId::deck(raw),
        }
    }

    fn stack_ref(raw: u64) -> crate::ids::RemoteStackRef {
        crate::ids::RemoteStackRef {
            board: crate::ids::RemoteBoardId::deck(raw),
            stack: crate::ids::RemoteStackId::deck(raw),
        }
    }

    #[test]
    fn analyze_outbox_burst_empty_is_zero() {
        assert_eq!(analyze_outbox_burst(&[]), OutboxBurstStats::default());
    }

    #[test]
    fn analyze_outbox_burst_task_coalescing_rules() {
        let t = task_id(1);
        let burst = |ops: Vec<LocalOp>| {
            let pending: Vec<PendingOp> = ops
                .into_iter()
                .enumerate()
                .map(|(seq, op)| pending(seq as u128, op))
                .collect();
            analyze_outbox_burst(&pending)
        };
        // Single update: no redundancy anywhere.
        assert_eq!(burst(vec![LocalOp::UpdateTask(t)]).coalescible_ops, 0);
        // Duplicate updates collapse to one update group.
        assert_eq!(
            burst(vec![LocalOp::UpdateTask(t), LocalOp::UpdateTask(t)]).coalescible_ops,
            1
        );
        // One edit + one move: two distinct groups (the edit/move split).
        assert_eq!(
            burst(vec![LocalOp::UpdateTask(t), LocalOp::MoveTask(t)]).coalescible_ops,
            0
        );
        // Duplicate moves collapse to one move group.
        assert_eq!(
            burst(vec![LocalOp::MoveTask(t), LocalOp::MoveTask(t)]).coalescible_ops,
            1
        );
        // Assign + unassign are both edits: one update group.
        let l = label_id(9);
        assert_eq!(
            burst(vec![
                LocalOp::AssignLabel(t, l),
                LocalOp::UnassignLabel(t, l)
            ])
            .coalescible_ops,
            1
        );
        // A create subsumes every later task-row mutation: create +
        // update + move leaves two groups (create + the move split? no —
        // the create subsumes both, one group).
        assert_eq!(
            burst(vec![
                LocalOp::CreateTask(t),
                LocalOp::UpdateTask(t),
                LocalOp::MoveTask(t)
            ])
            .coalescible_ops,
            2
        );
        // Create + appdata: the create group and the single appdata are
        // both distinct-group survivors — nothing redundant.
        assert_eq!(
            burst(vec![LocalOp::CreateTask(t), LocalOp::UpdateAppData(t)]).coalescible_ops,
            0
        );
        // Duplicate appdata collapse to one flush group.
        assert_eq!(
            burst(vec![LocalOp::UpdateAppData(t), LocalOp::UpdateAppData(t)]).coalescible_ops,
            1
        );
        // Delete dominance: update + move + appdata + delete leaves the
        // delete group alone — three redundant siblings.
        assert_eq!(
            burst(vec![
                LocalOp::UpdateTask(t),
                LocalOp::MoveTask(t),
                LocalOp::UpdateAppData(t),
                LocalOp::DeleteTask(t)
            ])
            .coalescible_ops,
            3
        );
    }

    #[test]
    fn analyze_outbox_burst_stack_label_and_distinct_rules() {
        let burst = |ops: Vec<LocalOp>| {
            let pending: Vec<PendingOp> = ops
                .into_iter()
                .enumerate()
                .map(|(seq, op)| pending(seq as u128, op))
                .collect();
            analyze_outbox_burst(&pending)
        };
        let s = stack_id(2);
        // All four stack variants collapse to one group per stack.
        assert_eq!(
            burst(vec![
                LocalOp::CreateStack(s),
                LocalOp::RenameStack(s),
                LocalOp::MoveStack(s),
                LocalOp::DeleteStack(s)
            ])
            .coalescible_ops,
            3
        );
        let l = label_id(3);
        // All three label variants collapse to one group per label.
        assert_eq!(
            burst(vec![
                LocalOp::CreateLabel(l),
                LocalOp::UpdateLabel(l),
                LocalOp::DeleteLabel(l)
            ])
            .coalescible_ops,
            2
        );
        // Duplicates shrink distinct_entities without dropping queued_ops.
        let dup = burst(vec![
            LocalOp::UpdateTask(task_id(1)),
            LocalOp::UpdateTask(task_id(1)),
            LocalOp::RenameStack(s),
        ]);
        assert_eq!(dup.queued_ops, 3);
        assert_eq!(dup.distinct_entities, 2);
        assert_eq!(dup.coalescible_ops, 1);
    }

    #[test]
    fn analyze_outbox_burst_board_and_ref_rules() {
        let burst = |ops: Vec<LocalOp>| {
            let pending: Vec<PendingOp> = ops
                .into_iter()
                .enumerate()
                .map(|(seq, op)| pending(seq as u128, op))
                .collect();
            analyze_outbox_burst(&pending)
        };
        let s = stack_id(2);
        let l = label_id(3);
        let b = board_id(4);
        // Board row ops collapse to one; the flush lane is its own group.
        assert_eq!(
            burst(vec![LocalOp::UpdateBoard(b), LocalOp::UpdateBoard(b)]).coalescible_ops,
            1
        );
        assert_eq!(
            burst(vec![
                LocalOp::FlushBoardAppData(b),
                LocalOp::FlushBoardAppData(b)
            ])
            .coalescible_ops,
            1
        );
        assert_eq!(
            burst(vec![LocalOp::UpdateBoard(b), LocalOp::FlushBoardAppData(b)]).coalescible_ops,
            0,
            "a row write and a flush are distinct groups"
        );
        // Delete dominance on the board: update + flush + delete leaves
        // the delete group alone.
        assert_eq!(
            burst(vec![
                LocalOp::UpdateBoard(b),
                LocalOp::FlushBoardAppData(b),
                LocalOp::DeleteBoard(b)
            ])
            .coalescible_ops,
            2
        );
        // Remote ref-deletes are uncoalesced across refs; duplicates of
        // the exact same ref are redundant.
        assert_eq!(
            burst(vec![
                LocalOp::DeleteRemoteCard {
                    board: b,
                    card: card_ref(10)
                },
                LocalOp::DeleteRemoteCard {
                    board: b,
                    card: card_ref(11)
                }
            ])
            .coalescible_ops,
            0
        );
        assert_eq!(
            burst(vec![
                LocalOp::DeleteRemoteCard {
                    board: b,
                    card: card_ref(10)
                },
                LocalOp::DeleteRemoteCard {
                    board: b,
                    card: card_ref(10)
                }
            ])
            .coalescible_ops,
            1
        );
        assert_eq!(
            burst(vec![
                LocalOp::DeleteRemoteStack {
                    board: b,
                    stack: stack_ref(12)
                },
                LocalOp::DeleteRemoteStack {
                    board: b,
                    stack: stack_ref(12)
                }
            ])
            .coalescible_ops,
            1
        );
        // distinct_entities sums across the six families: one task, one
        // stack, one label, one board, two card refs, one stack ref.
        let multi = burst(vec![
            LocalOp::UpdateTask(task_id(1)),
            LocalOp::RenameStack(s),
            LocalOp::UpdateLabel(l),
            LocalOp::UpdateBoard(b),
            LocalOp::DeleteRemoteCard {
                board: b,
                card: card_ref(10),
            },
            LocalOp::DeleteRemoteCard {
                board: b,
                card: card_ref(11),
            },
            LocalOp::DeleteRemoteStack {
                board: b,
                stack: stack_ref(12),
            },
        ]);
        assert_eq!(multi.queued_ops, 7);
        assert_eq!(multi.distinct_entities, 7);
        assert_eq!(multi.coalescible_ops, 0);
    }

    #[test]
    fn classify_outbox_burst_boundaries() {
        // Defaults: depth 50, redundancy 20.
        let thresholds = OutboxWatchThresholds::DEFAULT;
        let stats = |queued: usize, coalescible: usize| OutboxBurstStats {
            queued_ops: queued,
            distinct_entities: queued - coalescible.min(queued),
            coalescible_ops: coalescible,
        };
        assert_eq!(
            classify_outbox_burst(&stats(49, 19), thresholds),
            OutboxWatchVerdict::Normal,
            "both legs one below the thresholds stay normal"
        );
        assert_eq!(
            classify_outbox_burst(&stats(50, 0), thresholds),
            OutboxWatchVerdict::Warn {
                depth_exceeded: true,
                redundant_exceeded: false
            }
        );
        assert_eq!(
            classify_outbox_burst(&stats(0, 20), thresholds),
            OutboxWatchVerdict::Warn {
                depth_exceeded: false,
                redundant_exceeded: true
            }
        );
        assert_eq!(
            classify_outbox_burst(&stats(50, 20), thresholds),
            OutboxWatchVerdict::Warn {
                depth_exceeded: true,
                redundant_exceeded: true
            }
        );
    }

    #[test]
    fn emit_outbox_burst_watch_records_debug_when_normal_and_warn_when_exceeded() {
        let recorder = TracingRecorder::default();
        let _guard = tracing::subscriber::set_default(
            tracing_subscriber::Registry::default().with(recorder.clone()),
        );

        let normal = OutboxBurstStats {
            queued_ops: 3,
            distinct_entities: 2,
            coalescible_ops: 1,
        };
        assert_eq!(
            emit_outbox_burst_watch(
                OutboxDrainSite::DeckBoardDrain,
                &normal,
                2,
                OutboxWatchThresholds::DEFAULT
            ),
            OutboxWatchVerdict::Normal
        );
        let hot = OutboxBurstStats {
            queued_ops: 60,
            distinct_entities: 20,
            coalescible_ops: 40,
        };
        assert_eq!(
            emit_outbox_burst_watch(
                OutboxDrainSite::FilesOrphanDrain,
                &hot,
                20,
                OutboxWatchThresholds::DEFAULT
            ),
            OutboxWatchVerdict::Warn {
                depth_exceeded: true,
                redundant_exceeded: true
            }
        );

        let events = recorder.recorded_events();
        let metric_events: Vec<_> = events
            .iter()
            .filter(|event| {
                event.fields.get("watch_metric").map(String::as_str) == Some("outbox_push_burst")
            })
            .collect();
        assert_eq!(metric_events.len(), 2, "one event per emit");
        let normal_event = metric_events[0];
        assert_eq!(normal_event.level, Level::DEBUG);
        assert_eq!(
            normal_event.fields.get("site").map(String::as_str),
            Some("deck_board_drain")
        );
        assert_eq!(
            normal_event.fields.get("queued_ops").map(String::as_str),
            Some("3")
        );
        assert_eq!(
            normal_event
                .fields
                .get("distinct_entities")
                .map(String::as_str),
            Some("2")
        );
        assert_eq!(
            normal_event
                .fields
                .get("coalescible_ops")
                .map(String::as_str),
            Some("1")
        );
        assert_eq!(
            normal_event
                .fields
                .get("planned_groups")
                .map(String::as_str),
            Some("2")
        );
        assert!(
            !normal_event.fields.contains_key("depth_exceeded"),
            "the normal event carries no verdict legs"
        );
        let warn_event = metric_events[1];
        assert_eq!(warn_event.level, Level::WARN);
        assert_eq!(
            warn_event.fields.get("site").map(String::as_str),
            Some("files_orphan_drain")
        );
        assert_eq!(
            warn_event.fields.get("depth_exceeded").map(String::as_str),
            Some("true")
        );
        assert_eq!(
            warn_event
                .fields
                .get("redundant_exceeded")
                .map(String::as_str),
            Some("true")
        );
    }

    // ---- proptest: burst invariants over arbitrary op mixes -------------

    proptest! {
        #![proptest_config(crate::test_support::proptest_config(256))]

        /// Every observable invariant of the burst analysis holds for an
        /// arbitrary op mix spanning all 19 `LocalOp` variants (small id
        /// pools force duplicates).
        #[test]
        fn prop_analyze_outbox_burst_invariants(
            ops in proptest::collection::vec(any_local_op(), 0..24),
        ) {
            let pending: Vec<PendingOp> = ops
                .into_iter()
                .enumerate()
                .map(|(seq, op)| pending(seq as u128, op))
                .collect();
            let stats = analyze_outbox_burst(&pending);

            prop_assert_eq!(stats.queued_ops, pending.len());
            prop_assert_eq!(
                pending.is_empty(),
                stats.distinct_entities == 0 && stats.coalescible_ops == 0
            );
            if !pending.is_empty() {
                prop_assert!(stats.distinct_entities >= 1);
                prop_assert!(stats.distinct_entities <= stats.queued_ops);
                prop_assert!(
                    stats.coalescible_ops
                        <= stats.queued_ops.saturating_sub(stats.distinct_entities)
                );
            }
        }
    }

    /// A small-pool strategy spanning all 19 `LocalOp` variants.
    fn any_local_op() -> impl Strategy<Value = LocalOp> {
        let task = 0u128..4;
        let stack = 0u128..4;
        let label = 0u128..4;
        let board = 0u128..4;
        let ref_no = 0u64..4;
        prop_oneof![
            3 => (task.clone(), task.clone()).prop_map(|(t, l)| LocalOp::AssignLabel(
                TaskId::from_uuid(Uuid::from_u128(t)),
                LabelId::from_uuid(Uuid::from_u128(l)),
            )),
            3 => (task.clone(), label.clone()).prop_map(|(t, l)| LocalOp::UnassignLabel(
                TaskId::from_uuid(Uuid::from_u128(t)),
                LabelId::from_uuid(Uuid::from_u128(l)),
            )),
            3 => task.clone().prop_map(|t| LocalOp::UpdateAppData(task_id(t))),
            3 => task.clone().prop_map(|t| LocalOp::CreateTask(task_id(t))),
            3 => task.clone().prop_map(|t| LocalOp::UpdateTask(task_id(t))),
            3 => task.clone().prop_map(|t| LocalOp::MoveTask(task_id(t))),
            3 => task.prop_map(|t| LocalOp::DeleteTask(task_id(t))),
            2 => stack.clone().prop_map(|s| LocalOp::CreateStack(stack_id(s))),
            2 => stack.clone().prop_map(|s| LocalOp::RenameStack(stack_id(s))),
            2 => stack.clone().prop_map(|s| LocalOp::MoveStack(stack_id(s))),
            2 => stack.prop_map(|s| LocalOp::DeleteStack(stack_id(s))),
            2 => label.clone().prop_map(|l| LocalOp::CreateLabel(label_id(l))),
            2 => label.clone().prop_map(|l| LocalOp::UpdateLabel(label_id(l))),
            2 => label.prop_map(|l| LocalOp::DeleteLabel(label_id(l))),
            2 => board.clone().prop_map(|b| LocalOp::UpdateBoard(board_id(b))),
            2 => board.clone().prop_map(|b| LocalOp::DeleteBoard(board_id(b))),
            2 => (board, ref_no.clone()).prop_map(|(b, r)| LocalOp::DeleteRemoteCard {
                board: board_id(b),
                card: card_ref(r),
            }),
            2 => (ref_no.clone()).prop_map(|r| LocalOp::DeleteRemoteStack {
                board: board_id(0),
                stack: stack_ref(r),
            }),
            2 => ref_no.prop_map(|b| LocalOp::FlushBoardAppData(board_id(u128::from(b)))),
        ]
    }
}
