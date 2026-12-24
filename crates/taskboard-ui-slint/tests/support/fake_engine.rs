// SPDX-License-Identifier: AGPL-3.0-only

//! The forwarder-boundary fake (design §8.1, chunk decision D4): a
//! test fake stands in for the engine; AGENTS §5 fakes-over-mocks.
//! Owns the receiver half of the UI command channel — exactly where
//! `spawn_ui_command_forwarder` would sit in the app — plus the
//! `ArcSwap` it feeds.
//!
//! CONTRACT: `settle`'s application is *fixture continuity, not an
//! oracle* — the simplest structural change that makes the next
//! journey step's precondition true. It is deliberately not tested:
//! the state engine's own `insta` suite owns command semantics.

use std::sync::Arc;

use arc_swap::ArcSwap;
use taskboard_domain::{AppState, StateCommand};
use taskboard_ui_slint::UiHandle;
use tokio::sync::mpsc;

pub struct FakeEngine {
    commands: mpsc::Receiver<StateCommand>,
    state: Arc<ArcSwap<AppState>>,
    received: Vec<StateCommand>,
    /// The prefix of `received` already folded into the state
    /// snapshot (assertions drain the channel first; `settle`
    /// applies from the log, not the channel).
    applied: usize,
    /// The redoable stack: the faces Undo popped (the wave-1 board
    /// verbs' redo leg; the older families' journeys never redo).
    /// Replaying applies the face's `after` half forward.
    redoable: Vec<UndoFace>,
    /// The chronological undo ledger (oldest first): every
    /// continuity-bearing mutating command pushes exactly one face;
    /// `Undo` pops the newest and applies its inverse — one level
    /// per command, across families (#1219). Fixture continuity,
    /// not an oracle.
    ledger: Vec<UndoFace>,
    /// Deterministic journal-id counter for fake board-delete faces
    /// (#1659 pinned-consent journeys).
    next_journal_id: u128,
    /// The typed refusal from the last `Redo` command that failed the
    /// fake's OD-3 / #1659 consent gate (fixture continuity for the
    /// stale-head journey).
    last_redo_refusal: Option<taskboard_domain::CommandError>,
}

/// One continuity-bearing mutation's inverse (the ledger's entry,
/// #1219): the face an `Undo` pops, in the order the mutations
/// landed.
enum UndoFace {
    /// A removed rule row, restored verbatim (UF1's journeys).
    RemovedRule(taskboard_domain::ReminderRule),
    /// An add's minted id, deleted on the undo.
    AddedRule(taskboard_domain::ReminderRuleId),
    /// A restored entity, re-tombstoned (the #1187 law; the domain
    /// fold suite owns the undo semantics).
    RestoredEntity(RestoredEntity),
    /// A cleared batch, restored verbatim (W-7: one undo step
    /// restores all n).
    ClearedBatch(Vec<taskboard_domain::ReminderRule>),
    /// A habit reorder's pre-move section order (#1198 chunk A1 D1;
    /// the domain's inverse suite owns undo semantics).
    ReorderedSections(Vec<(taskboard_domain::HabitId, i64)>),
    /// A reopened time entry's pre-image face (the reopen journeys'
    /// continuity, US-4/S2): the end/stamp legs the undo restores.
    /// Fixture continuity, never an oracle — the domain undo suite
    /// (`undo/tests.rs::undo_of_a_reopen_restores_the_closed_row_exactly`)
    /// owns the restore semantics.
    ReopenedTimeEntry {
        id: taskboard_domain::TimeEntryId,
        end: Option<chrono::DateTime<chrono::Utc>>,
        updated_at: chrono::DateTime<chrono::Utc>,
        end_stamp: Option<taskboard_domain::tracking::FieldStamp>,
    },
    /// A habit pause's pre-image face (the pause-span journeys'
    /// continuity, US-6/S5): the pause triple the undo restores.
    /// Fixture continuity, never an oracle — the domain undo suite
    /// owns the pause-restore semantics.
    HabitPauseChanged {
        habit: taskboard_domain::HabitId,
        paused_until: Option<chrono::NaiveDate>,
        pause_span: Option<taskboard_domain::habit::PauseSpan>,
    },
    /// A board edit's field face (the wave-1 edit verbs).
    BoardEdited(BoardEditFace),
    /// A deleted board's subtree face (the wave-1 delete verb).
    BoardDeleted(Box<BoardSubtreeFace>),
}

/// One restored entity's continuity fact (the fake's undo face).
enum RestoredEntity {
    Label(taskboard_domain::LabelId),
    Habit(taskboard_domain::HabitId),
}

/// The wave-1 board verbs' continuity faces (#357/#980): each stores
/// the before/after of the single field the verb stamps (undo applies
/// `before`, redo re-applies `after` — the same-verb inverse shape).
enum BoardEditFace {
    Renamed {
        id: taskboard_domain::BoardId,
        before: String,
        after: String,
    },
    Recolored {
        id: taskboard_domain::BoardId,
        before: String,
        after: String,
    },
    Archived {
        id: taskboard_domain::BoardId,
        before: bool,
        after: bool,
    },
}

/// A deleted board's subtree, cloned verbatim at tombstone time (the
/// D-3 no-fresh-id law's fake twin): the board row and the live
/// stacks, tasks, labels and — Decision 46, #2000 — habits, restored
/// as they were.
struct BoardSubtreeFace {
    /// Synthetic journal entry id for this delete face (#1659).
    entry: taskboard_domain::JournalId,
    board: taskboard_domain::Board,
    stacks: Vec<taskboard_domain::Stack>,
    tasks: Vec<taskboard_domain::Task>,
    labels: Vec<taskboard_domain::Label>,
    habits: Vec<taskboard_domain::Habit>,
    /// The push-boundary fact (OD-1): a pushed delete's undo restores
    /// the board with its binding cleared (the R9c law) — unbound.
    pushed: bool,
}

impl FakeEngine {
    /// The current state snapshot (the journeys' read seam — the
    /// settle's application is observable through it).
    pub fn snapshot(&self) -> arc_swap::Guard<Arc<AppState>> {
        self.state.load()
    }

    /// The push-boundary test seam (the OD-1 journeys): the newest
    /// delete face's ops have gone out — the undo then restores the
    /// board with its binding cleared (the R9c law's fake twin).
    pub fn mark_last_delete_pushed(&mut self) {
        if let Some(UndoFace::BoardDeleted(face)) = self.ledger.last_mut() {
            face.pushed = true;
        }
    }

    /// The last typed refusal emitted by the fake's redo consent gate
    /// (#1659).
    pub fn last_redo_refusal(&self) -> Option<&taskboard_domain::CommandError> {
        self.last_redo_refusal.as_ref()
    }

    /// Simulates a cross-lane head move (e.g. CLI delete + undo on
    /// `board`) WITHOUT publishing a new snapshot to the UI yet — the
    /// exact race window #1659 closes. Returns the new redo head's
    /// journal id.
    pub fn replace_redo_head_out_of_band(
        &mut self,
        board: taskboard_domain::BoardId,
    ) -> taskboard_domain::JournalId {
        let entry = Self::next_journal_id(&mut self.next_journal_id);
        let snapshot = self.state.load();
        let row = snapshot
            .boards
            .get(&board)
            .expect("target board present in fixture")
            .clone();
        self.redoable
            .push(UndoFace::BoardDeleted(Box::new(BoardSubtreeFace {
                entry,
                board: row,
                stacks: Vec::new(),
                tasks: Vec::new(),
                labels: Vec::new(),
                habits: Vec::new(),
                pushed: false,
            })));
        entry
    }

    fn next_journal_id(counter: &mut u128) -> taskboard_domain::JournalId {
        *counter += 1;
        taskboard_domain::JournalId::from_uuid(uuid::Uuid::from_u128(*counter))
    }

    fn top_redo_delete(redoable: &[UndoFace]) -> Option<taskboard_domain::RedoDeleteTarget> {
        match redoable.last() {
            Some(UndoFace::BoardDeleted(face)) => Some(taskboard_domain::RedoDeleteTarget {
                entry: face.entry,
                board: face.board.id,
            }),
            _ => None,
        }
    }

    /// The post-mutation undo-view posture (fixture continuity — the
    /// engine derives the view at every publish; the fake notes the
    /// fields the journeys read).
    fn note_board_mutation(state: &mut AppState) {
        state.undo.can_undo = true;
        state.undo.can_redo = false;
        state.undo.redo_delete = None;
    }

    /// One board face's undo half: applies the inverse and answers the
    /// redo-target fact (`Some(target)` iff the face is a delete — the
    /// derived `redo_delete` field's fake twin).
    fn apply_board_undo(
        state: &mut AppState,
        face: &UndoFace,
    ) -> Option<taskboard_domain::RedoDeleteTarget> {
        match face {
            UndoFace::BoardEdited(BoardEditFace::Renamed { id, before, .. }) => {
                if let Some(row) = state.boards.get_mut(id) {
                    row.title.clone_from(before);
                }
                None
            }
            UndoFace::BoardEdited(BoardEditFace::Recolored { id, before, .. }) => {
                if let Some(row) = state.boards.get_mut(id) {
                    row.color = taskboard_domain::Color::new(before);
                }
                None
            }
            UndoFace::BoardEdited(BoardEditFace::Archived { id, before, .. }) => {
                if let Some(row) = state.boards.get_mut(id) {
                    row.archived = *before;
                }
                None
            }
            UndoFace::BoardDeleted(face) => {
                let mut board = face.board.clone();
                if face.pushed {
                    board.remote = None;
                }
                board.deleted = false;
                state.boards.insert(board.id, board);
                for stack in &face.stacks {
                    let mut row = stack.clone();
                    row.deleted = false;
                    state.stacks.insert(row.id, row);
                }
                for task in &face.tasks {
                    let mut row = task.clone();
                    row.deleted = false;
                    state.tasks.insert(row.id, row);
                }
                for label in &face.labels {
                    let mut row = label.clone();
                    row.deleted = false;
                    state.labels.insert(row.id, row);
                }
                for habit in &face.habits {
                    let mut row = habit.clone();
                    row.deleted = false;
                    state.habits.habits.insert(row.id, row);
                }
                // The roster re-projection's continuity (the engine derives the
                // roster at every publish — taskboard-state core.rs:151): both
                // halves re-derive from the post-mutation maps — the restored
                // subtree's rows leave, the other boards' tombstones carry.
                let tombstones = taskboard_domain::RestoreRoster::derive_tombstones(
                    &state.labels,
                    &state.habits,
                );
                state.roster.tombstoned_labels = tombstones.tombstoned_labels;
                state.roster.tombstoned_habits = tombstones.tombstoned_habits;
                Some(taskboard_domain::RedoDeleteTarget {
                    entry: face.entry,
                    board: face.board.id,
                })
            }
            _ => None,
        }
    }

    /// One board face's redo half: re-lands the forward verb (the
    /// `after` half for the edit verbs, a verbatim re-tombstone for
    /// the delete — fresh continuity, the D-U2 shape).
    fn apply_board_redo(state: &mut AppState, face: &UndoFace) {
        match face {
            UndoFace::BoardEdited(BoardEditFace::Renamed { id, after, .. }) => {
                if let Some(row) = state.boards.get_mut(id) {
                    row.title.clone_from(after);
                }
            }
            UndoFace::BoardEdited(BoardEditFace::Recolored { id, after, .. }) => {
                if let Some(row) = state.boards.get_mut(id) {
                    row.color = taskboard_domain::Color::new(after);
                }
            }
            UndoFace::BoardEdited(BoardEditFace::Archived { id, after, .. }) => {
                if let Some(row) = state.boards.get_mut(id) {
                    row.archived = *after;
                }
            }
            UndoFace::BoardDeleted(face) => {
                if let Some(row) = state.boards.get_mut(&face.board.id) {
                    row.deleted = true;
                }
                for stack in &face.stacks {
                    if let Some(row) = state.stacks.get_mut(&stack.id) {
                        row.deleted = true;
                    }
                }
                for task in &face.tasks {
                    if let Some(row) = state.tasks.get_mut(&task.id) {
                        row.deleted = true;
                    }
                }
                for label in &face.labels {
                    if let Some(row) = state.labels.get_mut(&label.id) {
                        row.deleted = true;
                    }
                }
                for habit in &face.habits {
                    if let Some(row) = state.habits.habits.get_mut(&habit.id) {
                        row.deleted = true;
                    }
                }
                // The roster re-projection's continuity (the engine derives the
                // roster at every publish — taskboard-state core.rs:151): both
                // halves re-derive from the post-mutation maps — the replay's
                // re-tombstoned rows re-enter, the other boards' tombstones
                // carry.
                let tombstones = taskboard_domain::RestoreRoster::derive_tombstones(
                    &state.labels,
                    &state.habits,
                );
                state.roster.tombstoned_labels = tombstones.tombstoned_labels;
                state.roster.tombstoned_habits = tombstones.tombstoned_habits;
            }
            _ => {}
        }
    }
}

/// The compact-move pair's fake-side resolution (US-14, #1031; B3
/// 2026-11-24 #1247): the same gap-index strokes the real engine
/// plans through `task_reorder_plan` — up targets the row above's gap
/// (`position - 1`), down the gap after the lower neighbour
/// (`position + 2`); the boundary is the fake's no-op (the typed
/// refusal is the real engine's).
fn apply_compact_move(state: &mut AppState, id: taskboard_domain::TaskId, up: bool) {
    let Some(subject) = state.tasks.get(&id).cloned() else {
        return;
    };
    let mut rows: Vec<&taskboard_domain::entities::Task> = state
        .tasks
        .values()
        .filter(|t| t.is_live() && t.stack == subject.stack)
        .collect();
    rows.sort_by_key(|t| (t.order, t.id));
    let Some(position) = rows.iter().position(|t| t.id == id) else {
        return;
    };
    let target = if up {
        position.checked_sub(1)
    } else {
        (position + 2 <= rows.len()).then_some(position + 2)
    };
    if let Some(target) = target {
        apply_task_reorder(state, id, target);
    }
}

/// The same-stack task reorder's fake-side resolution (B3, 2026-11-24
/// #1247 — the engine's `task_reorder_plan` mirrored verbatim): the
/// canonical `(order, id)` row source, the clamped gap, the in-place
/// no-op and the dense renumber — fake ≡ engine by construction. The
/// Today compact-move pair's helper (ruling 39a retired the
/// `TaskReorder` arm; the pair still resolves through this shape).
fn apply_task_reorder(state: &mut AppState, id: taskboard_domain::TaskId, target: usize) {
    let Some(subject) = state.tasks.get(&id).cloned() else {
        return;
    };
    let mut rows: Vec<taskboard_domain::entities::Task> = state
        .tasks
        .values()
        .filter(|t| t.is_live() && t.stack == subject.stack)
        .cloned()
        .collect();
    rows.sort_by_key(|t| (t.order, t.id));
    let Some(position) = rows.iter().position(|t| t.id == id) else {
        return;
    };
    let target = target.min(rows.len());
    if target == position || target == position + 1 {
        return;
    }
    let moved = rows.remove(position);
    let insert_at = if target <= position {
        target
    } else {
        target - 1
    };
    rows.insert(insert_at, moved);
    for (index, mut row) in rows.into_iter().enumerate() {
        row.order = i64::try_from(index).expect("stack length fits i64");
        if let Some(stored) = state.tasks.get_mut(&row.id) {
            *stored = row;
        }
    }
}

/// The unified move mint's fake-side resolution (ruling 39a, #1695 +
/// #1355 — the engine's `move_tasks_to_gap_plan` mirrored): the
/// canonical `(order, id)` remaining rows minus the live members, the
/// clamped gap, the identity no-op, the splice in payload order and
/// the dense renumber — no ledger face, matching the reorder's
/// posture (the undo watermark does not ride the fake).
fn apply_move_tasks_to_gap(
    state: &mut AppState,
    tasks: &[taskboard_domain::TaskId],
    stack: taskboard_domain::StackId,
    gap: usize,
) {
    let mut members: Vec<taskboard_domain::TaskId> = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for id in tasks {
        if seen.insert(*id)
            && state
                .tasks
                .get(id)
                .is_some_and(taskboard_domain::Task::is_live)
        {
            members.push(*id);
        }
    }
    if members.is_empty() {
        return;
    }
    let set: std::collections::BTreeSet<taskboard_domain::TaskId> =
        members.iter().copied().collect();
    let mut remaining: Vec<taskboard_domain::entities::Task> = state
        .tasks
        .values()
        .filter(|t| t.is_live() && t.stack == stack && !set.contains(&t.id))
        .cloned()
        .collect();
    remaining.sort_by_key(|t| (t.order, t.id));
    let gap = gap.min(remaining.len());
    let mut post: Vec<taskboard_domain::entities::Task> = remaining[..gap].to_vec();
    post.extend(members.iter().filter_map(|id| state.tasks.get(id).cloned()));
    post.extend(remaining[gap..].iter().cloned());
    let mut current: Vec<taskboard_domain::TaskId> = state
        .tasks
        .values()
        .filter(|t| t.is_live() && t.stack == stack)
        .map(|t| t.id)
        .collect();
    current.sort_by_key(|id| {
        let t = &state.tasks[id];
        (t.order, t.id)
    });
    let post_ids: Vec<taskboard_domain::TaskId> = post.iter().map(|t| t.id).collect();
    if post_ids == current {
        return;
    }
    for (index, mut row) in post.into_iter().enumerate() {
        row.stack = stack;
        row.order = i64::try_from(index).expect("stack length fits i64");
        if let Some(stored) = state.tasks.get_mut(&row.id) {
            *stored = row;
        }
    }
}

/// The habit reorder's fake-side resolution (#1198 chunk A1 D1): the
/// same canonical row source, clamped gap, in-place no-op and dense
/// renumber the real engine plans — one step of fixture continuity.
fn apply_habit_reorder(
    state: &mut AppState,
    habit: taskboard_domain::HabitId,
    target: usize,
    ledger: &mut Vec<UndoFace>,
) {
    let Some(subject) = state.habits.habits.get(&habit).cloned() else {
        return;
    };
    let mut rows: Vec<taskboard_domain::habit::Habit> = state
        .habits
        .habits
        .values()
        .filter(|h| h.is_live() && h.board == subject.board)
        .cloned()
        .collect();
    rows.sort_by_key(|h| (h.order, h.id));
    let Some(position) = rows.iter().position(|h| h.id == habit) else {
        return;
    };
    let target = target.min(rows.len());
    if target == position || target == position + 1 {
        return;
    }
    ledger.push(UndoFace::ReorderedSections(
        rows.iter().map(|h| (h.id, h.order)).collect(),
    ));
    let moved = rows.remove(position);
    let insert_at = if target <= position {
        target
    } else {
        target - 1
    };
    rows.insert(insert_at, moved);
    let renumbered: Vec<(taskboard_domain::HabitId, i64)> = rows
        .into_iter()
        .enumerate()
        .map(|(index, mut row)| {
            row.order = i64::try_from(index).expect("section length fits i64");
            (row.id, row.order)
        })
        .collect();
    for (id, order) in &renumbered {
        if let Some(row) = state.habits.habits.get_mut(id) {
            row.order = *order;
            row.clocks.order = chrono::Utc::now();
        }
    }
}

impl FakeEngine {
    /// Opens the boundary channel over `state` (the same `ArcSwap`
    /// [`taskboard_ui_slint::mount`] reads).
    #[must_use]
    pub fn channel(state: Arc<ArcSwap<AppState>>) -> (mpsc::Sender<StateCommand>, Self) {
        let (tx, rx) = mpsc::channel(64);
        (
            tx,
            Self {
                commands: rx,
                state,
                received: Vec::new(),
                applied: 0,
                ledger: Vec::new(),
                redoable: Vec::new(),
                next_journal_id: 0x1659_0000,
                last_redo_refusal: None,
            },
        )
    }

    /// Drains every command that reached the boundary (typed capture),
    /// appending to the received log. The drained prefix is the
    /// journeys' assertion input: exact `StateCommand` variants — the
    /// routing-only rule.
    pub fn drain(&mut self) -> Vec<StateCommand> {
        let drained: Vec<_> = std::iter::from_fn(|| self.commands.try_recv().ok()).collect();
        self.received.extend(drained.iter().cloned());
        drained
    }

    /// Applies drained commands to the state snapshot for journey
    /// continuity (insert/create, mark done, move, delete, retitle),
    /// stores, and triggers the UI's deterministic refresh.
    #[allow(clippy::too_many_lines)] // one wiring match, kept flat
    pub fn settle(&mut self, ui: &UiHandle) {
        self.drain();
        let unapplied = &self.received[self.applied..];
        if unapplied.is_empty() {
            return;
        }
        self.applied = self.received.len();
        let mut state = self.state.load_full().as_ref().clone();
        for command in unapplied.iter().cloned() {
            match command {
                StateCommand::CreateTask {
                    title,
                    stack,
                    order,
                } => {
                    let id = taskboard_domain::TaskId::from_uuid(uuid::Uuid::now_v7());
                    state.tasks.insert(
                        id,
                        taskboard_domain::Task {
                            id,
                            remote: None,
                            title,
                            description: String::new(),
                            duedate: None,
                            scheduled: None,
                            done: None,
                            stack,
                            order,
                            label_memberships: std::collections::BTreeMap::new(),
                            effort: None,
                            importance: None,
                            urgency: None,
                            recur: None,
                            kind: taskboard_domain::entities::TaskKind::Standard,

                            archived: false,
                            deleted: false,
                            clocks: taskboard_domain::TaskClocks {
                                title: taskboard_domain::BoardClocks::epoch(),
                                description: taskboard_domain::BoardClocks::epoch(),
                                duedate: taskboard_domain::BoardClocks::epoch(),
                                scheduled: taskboard_domain::BoardClocks::epoch(),
                                done: taskboard_domain::BoardClocks::epoch(),
                                position: taskboard_domain::BoardClocks::epoch(),
                                effort: taskboard_domain::BoardClocks::epoch(),
                                importance: taskboard_domain::BoardClocks::epoch(),
                                urgency: taskboard_domain::BoardClocks::epoch(),
                                recur: taskboard_domain::BoardClocks::epoch(),
                                kind: taskboard_domain::BoardClocks::epoch(),

                                archived: taskboard_domain::BoardClocks::epoch(),
                                deleted: taskboard_domain::BoardClocks::epoch(),
                            },
                            authors: taskboard_domain::entities::TaskAuthors::default(),
                            remote_seen: None,
                            remote_baseline: None,
                        },
                    );
                }
                StateCommand::UpdateTask { id, changes } => {
                    if let Some(task) = state.tasks.get_mut(&id) {
                        if let Some(title) = changes.title {
                            task.title = title;
                        }
                        if let Some(duedate) = changes.duedate {
                            task.duedate = duedate;
                        }
                        if let Some(description) = changes.description {
                            task.description = description;
                        }
                        if let Some(scheduled) = changes.scheduled {
                            task.scheduled = scheduled;
                        }
                        // #1024: the ratings/series/kind masks fold too
                        // (fixture continuity with the engine's
                        // `UpdateTask` application in
                        // `taskboard-domain/src/command.rs` — the
                        // oracle; each double-option field unwraps the
                        // outer layer only, `Some(None)` clears).
                        if let Some(effort) = changes.effort {
                            task.effort = effort;
                        }
                        if let Some(importance) = changes.importance {
                            task.importance = importance;
                        }
                        if let Some(urgency) = changes.urgency {
                            task.urgency = urgency;
                        }
                        if let Some(recur) = changes.recur {
                            task.recur = recur;
                        }
                        if let Some(kind) = changes.kind {
                            task.kind = kind.unwrap_or_default();
                        }
                        if let Some(archived) = changes.archived {
                            task.archived = archived;
                        }
                    }
                }
                StateCommand::SetTaskDone { id, done } => {
                    if let Some(task) = state.tasks.get_mut(&id) {
                        task.done = done.then(chrono::Utc::now);
                    }
                }
                // The label verbs' OR-set semantics (M2b D-8; the
                // domain's membership-guarded arms): assign re-adds
                // over a remembered tombstone, unassign tombstones —
                // the inverted directions are the engine's no-ops.
                StateCommand::AssignLabel { task, label } => {
                    if let Some(task) = state.tasks.get_mut(&task)
                        && !matches!(
                            task.label_memberships.get(&label),
                            Some(taskboard_domain::entities::MembershipState::Added { .. })
                        )
                    {
                        task.label_memberships.insert(
                            label,
                            taskboard_domain::entities::MembershipState::Added {
                                at: chrono::Utc::now(),
                            },
                        );
                    }
                }
                StateCommand::UnassignLabel { task, label } => {
                    if let Some(task) = state.tasks.get_mut(&task)
                        && matches!(
                            task.label_memberships.get(&label),
                            Some(taskboard_domain::entities::MembershipState::Added { .. })
                        )
                    {
                        task.label_memberships.insert(
                            label,
                            taskboard_domain::entities::MembershipState::Removed {
                                at: chrono::Utc::now(),
                            },
                        );
                    }
                }
                // The timers verbs (DR-3/3, D-P13): the planner's
                // `In` arm mirrors the engine's stamp (now + dur,
                // `At` verbatim); cancel is terminal-by-deletion.
                StateCommand::CreateAdhocAlarm {
                    label,
                    when,
                    insistence: taskboard_domain::Insistence::Normal,
                } => {
                    let id = taskboard_domain::AdhocAlarmId::from_uuid(uuid::Uuid::now_v7());
                    let fire_at = match when {
                        taskboard_domain::AdhocWhen::At(at) => at,
                        taskboard_domain::AdhocWhen::In(dur) => chrono::Utc::now() + dur,
                    };
                    state.reminders.alarms.insert(
                        id,
                        taskboard_domain::AdhocAlarm {
                            insistence: taskboard_domain::Insistence::Normal,
                            id,
                            label,
                            fire_at,
                            created_at: chrono::Utc::now(),
                        },
                    );
                }
                StateCommand::CancelAdhocAlarm { alarm } => {
                    state.reminders.alarms.remove(&alarm);
                }
                // The break-rule verbs (T-14, #797): create inserts
                // the roaming row; delete is terminal-by-removal (the
                // `CancelAdhocAlarm` law).
                StateCommand::CreateBreakRule {
                    board: Some(board),
                    label,
                    threshold,
                    insistence,
                } => {
                    let id = taskboard_domain::BreakRuleId::from_uuid(uuid::Uuid::now_v7());
                    state.reminders.break_rules.insert(
                        id,
                        taskboard_domain::BreakRule {
                            id,
                            board,
                            label,
                            threshold,
                            insistence,
                            created_at: taskboard_domain::BoardClocks::epoch(),
                            by: None,
                        },
                    );
                }
                StateCommand::DeleteBreakRule { id } => {
                    state.reminders.break_rules.remove(&id);
                }
                // The labels overlay's delete (D-6, #881): terminal-by
                // -removal (the `DeleteBreakRule` law) — the roster's
                // subsequent reads see the refreshed model, nothing
                // else. Fixture continuity, not an oracle (the file's
                // contract comment).
                StateCommand::DeleteLabel { id } => {
                    state.labels.remove(&id);
                }
                // The journal verbs (T-15, #798): the edit applies the
                // exact change mask (the planner's contract — the
                // engine re-mints the ratings); the delete is the
                // in-place tombstone (the row survives, the ledger
                // renders live rows only).
                StateCommand::UpdateReflection {
                    id,
                    text,
                    mood,
                    energy,
                    ref flags_add,
                    ref flags_remove,
                } => {
                    if let Some(entry) = state.reflection.entries.get_mut(&id) {
                        if let Some(new_text) = text {
                            entry.text = new_text;
                        }
                        if let Some(mood) = mood {
                            entry.attributes.mood = mood.map(|n| {
                                taskboard_domain::reflection::Rating::try_new(n)
                                    .expect("the fixture rating is 1..=5")
                            });
                        }
                        if let Some(energy) = energy {
                            entry.attributes.energy = energy.map(|n| {
                                taskboard_domain::reflection::Rating::try_new(n)
                                    .expect("the fixture rating is 1..=5")
                            });
                        }
                        for flag in flags_add {
                            entry.attributes.flags.insert(*flag);
                        }
                        for flag in flags_remove {
                            entry.attributes.flags.remove(flag);
                        }
                    }
                }
                StateCommand::DeleteReflection { id } => {
                    if let Some(entry) = state.reflection.entries.get_mut(&id) {
                        entry.deleted = true;
                    }
                }
                StateCommand::DismissReminder {
                    reminder,
                    occurrence,
                } => {
                    state
                        .reminders
                        .dismissals
                        .insert(taskboard_domain::ReminderDismissal {
                            reminder,
                            occurrence,
                            dismissed_at: chrono::Utc::now(),
                        });
                }
                StateCommand::MoveTask { id, stack, order } => {
                    if let Some(task) = state.tasks.get_mut(&id) {
                        task.stack = stack;
                        task.order = order;
                    }
                }
                // The Today compact-move pair (US-14, #1031): the
                // fake resolves the same slot arithmetic the real
                // engine plans — one up-step/down-step per command.
                StateCommand::TaskMoveUp { id } => {
                    apply_compact_move(&mut state, id, true);
                }
                StateCommand::TaskMoveDown { id } => {
                    apply_compact_move(&mut state, id, false);
                }
                // The unified move mint's continuity half (ruling 39a,
                // #1695 + #1355): the engine's `move_tasks_to_gap_plan`
                // mirrored — the remaining-minus-members row source,
                // the clamped gap, the splice in payload order, the
                // dense renumber. No UI path mints the legacy
                // `TaskReorder` any more, so the fake carries no arm
                // for it.
                StateCommand::MoveTasksToGap { tasks, stack, gap } => {
                    apply_move_tasks_to_gap(&mut state, &tasks, stack, gap);
                }
                // The habit reorder's continuity half (#1198 chunk
                // A1 D1): the engine's resolution mirrored (the
                // canonical row source, the clamped gap, the dense
                // renumber) and the pre-move section kept for the
                // `Undo` face.
                StateCommand::HabitReorder { habit, target } => {
                    apply_habit_reorder(&mut state, habit, target, &mut self.ledger);
                }
                StateCommand::MoveStack { id, order } => {
                    if let Some(stack) = state.stacks.get_mut(&id) {
                        stack.order = order;
                    }
                }
                StateCommand::DeleteTask { id } => {
                    if let Some(task) = state.tasks.get_mut(&id) {
                        task.deleted = true;
                    }
                }
                StateCommand::DeleteHabit { habit } => {
                    // The domain's DeleteHabit grammar (command.rs:4378): the row
                    // tombstones; the log/events maps are never touched (D-H5). A
                    // repeat tombstones a dead row — the accepted no-op falls out of
                    // the same write. Fixture continuity, not an oracle (the file's
                    // contract comment).
                    if let Some(row) = state.habits.habits.get_mut(&habit) {
                        row.deleted = true;
                    }
                    // The roster re-projection's continuity half: the engine derives
                    // the roster at every publish (taskboard-state core.rs:151); the
                    // fake folds the habits half with the domain's journal-free
                    // tombstone fold (roster.rs:168) — the labels/journal sections
                    // carry verbatim (the verb never touches them).
                    state.roster.tombstoned_habits =
                        taskboard_domain::RestoreRoster::derive_tombstones(
                            &state.labels,
                            &state.habits,
                        )
                        .tombstoned_habits;
                }
                // The wave-1 board edit verbs (#357): the settle
                // stamps the field and pushes the face (before/after —
                // the undo applies `before`, the redo re-applies
                // `after`).
                StateCommand::RenameBoard { board, title } => {
                    if let Some(row) = state.boards.get_mut(&board) {
                        let before = std::mem::take(&mut row.title);
                        row.title.clone_from(&title);
                        self.ledger
                            .push(UndoFace::BoardEdited(BoardEditFace::Renamed {
                                id: board,
                                before,
                                after: title,
                            }));
                        Self::note_board_mutation(&mut state);
                    }
                }
                StateCommand::SetBoardColor { board, color } => {
                    if let Some(row) = state.boards.get_mut(&board) {
                        let before = row.color.as_str().to_owned();
                        row.color = color.clone();
                        self.ledger
                            .push(UndoFace::BoardEdited(BoardEditFace::Recolored {
                                id: board,
                                before,
                                after: color.as_str().to_owned(),
                            }));
                        Self::note_board_mutation(&mut state);
                    }
                }
                // The archived-boards roster's verb (UX R-1 D-1): the
                // continuity half of the unarchive journey — the board
                // rejoins the live set on the settle's refresh; the
                // wave-1 face rides along (the verb is undoable now).
                StateCommand::SetBoardArchived { board, archived } => {
                    if let Some(row) = state.boards.get_mut(&board) {
                        let before = row.archived;
                        row.archived = archived;
                        self.ledger
                            .push(UndoFace::BoardEdited(BoardEditFace::Archived {
                                id: board,
                                before,
                                after: archived,
                            }));
                        Self::note_board_mutation(&mut state);
                    }
                }
                // The wave-1 delete (#357/#980): the fake tombstones
                // the subtree verbatim (no wire intents — the sync
                // lanes are out of the fake's scope) and clones the
                // pre-state into the face.
                StateCommand::DeleteBoard { board } => {
                    let live_stack_ids: Vec<_> = state
                        .stacks
                        .values()
                        .filter(|s| s.board == board && !s.deleted)
                        .map(|s| s.id)
                        .collect();
                    if let Some(row) = state.boards.get(&board)
                        && !row.deleted
                    {
                        let entry = Self::next_journal_id(&mut self.next_journal_id);
                        let subtree = BoardSubtreeFace {
                            entry,
                            board: row.clone(),
                            stacks: state
                                .stacks
                                .values()
                                .filter(|s| s.board == board && !s.deleted)
                                .cloned()
                                .collect(),
                            tasks: state
                                .tasks
                                .values()
                                .filter(|t| live_stack_ids.contains(&t.stack) && t.is_live())
                                .cloned()
                                .collect(),
                            labels: state
                                .labels
                                .values()
                                .filter(|l| l.board == board && !l.deleted)
                                .cloned()
                                .collect(),
                            habits: state
                                .habits
                                .habits
                                .values()
                                .filter(|h| h.board == board && h.is_live())
                                .cloned()
                                .collect(),
                            pushed: false,
                        };
                        if let Some(row) = state.boards.get_mut(&board) {
                            row.deleted = true;
                        }
                        for id in &live_stack_ids {
                            if let Some(stack) = state.stacks.get_mut(id) {
                                stack.deleted = true;
                            }
                        }
                        for task in state.tasks.values_mut() {
                            if live_stack_ids.contains(&task.stack) && task.is_live() {
                                task.deleted = true;
                            }
                        }
                        for label in state.labels.values_mut() {
                            if label.board == board && !label.deleted {
                                label.deleted = true;
                            }
                        }
                        // Decision 46 (#2000): the board's live habits
                        // follow the cascade (the DeleteHabit grammar's
                        // liveness half — the fake keeps the captured
                        // rows verbatim in the face).
                        for habit in state.habits.habits.values_mut() {
                            if habit.board == board && habit.is_live() {
                                habit.deleted = true;
                            }
                        }
                        self.ledger.push(UndoFace::BoardDeleted(Box::new(subtree)));
                        Self::note_board_mutation(&mut state);
                    }
                    // The roster re-projection's continuity (the engine derives
                    // the roster at every publish — taskboard-state core.rs:151):
                    // both halves re-derive from the post-mutation maps — the
                    // cascade's new label/habit deaths enter, the other boards'
                    // tombstones carry. Unconditional (the DeleteHabit fold's
                    // idempotent shape): a repeat delete of an already-dead
                    // board re-derives the unchanged maps — a no-op assignment.
                    let tombstones = taskboard_domain::RestoreRoster::derive_tombstones(
                        &state.labels,
                        &state.habits,
                    );
                    state.roster.tombstoned_labels = tombstones.tombstoned_labels;
                    state.roster.tombstoned_habits = tombstones.tombstoned_habits;
                }
                // The rule cursor journeys' continuity half (J3 US-6,
                // round 9 chunk 12): the removal rejoins the roster on
                // the settle's refresh — the cursor's prune reads it.
                // UF1: the row is kept (newest last) so the undo line's
                // continuity face can restore it verbatim.
                StateCommand::RemoveReminderRule { rule } => {
                    if let Some(row) = state.reminders.rules.get(&rule) {
                        self.ledger.push(UndoFace::RemovedRule(row.clone()));
                    }
                    state.reminders.rules.remove(&rule);
                }
                // The UF1 journeys' continuity half (the `RemoveReminderRule`
                // precedent): the add mints a rule row so the next journey
                // step sees it in the presented roster.
                StateCommand::AddReminderRule {
                    task, offset, at, ..
                } => {
                    let id = taskboard_domain::ReminderRuleId::from_uuid(uuid::Uuid::now_v7());
                    let kind = match at {
                        None => taskboard_domain::ReminderKind::DueOffset(offset),
                        Some(taskboard_domain::AdhocWhen::At(at)) => {
                            taskboard_domain::ReminderKind::At(
                                taskboard_domain::AtInstant::whole_second(at)
                                    .expect("whole second"),
                            )
                        }
                        Some(taskboard_domain::AdhocWhen::In(dur)) => {
                            taskboard_domain::ReminderKind::At(
                                taskboard_domain::AtInstant::whole_second(chrono::Utc::now() + dur)
                                    .expect("whole second"),
                            )
                        }
                    };
                    let now = chrono::Utc::now();
                    let row = taskboard_domain::ReminderRule {
                        insistence: taskboard_domain::Insistence::Normal,
                        id,
                        task,
                        kind,
                        created_at: now,
                        updated_at: now,
                        by: None,
                    };
                    self.ledger.push(UndoFace::AddedRule(id));
                    state.reminders.rules.insert(id, row);
                }
                // The UF1 undo-line continuity (fixture continuity,
                // never an oracle — the state engine's fold suite owns
                // undo semantics): a rule removal restores its row, an
                // add deletes the minted rule; neither touches the
                // delivery records.
                StateCommand::Undo => {
                    // The ledger's pop (the #1219 model — one level
                    // per Undo, the newest face's inverse only;
                    // fixture continuity, never an oracle — the
                    // state engine's fold suite owns undo
                    // semantics).
                    match self.ledger.pop() {
                        // The clear-all's undo face (W-7): one undo
                        // step restores the whole cleared batch
                        // verbatim.
                        Some(UndoFace::ClearedBatch(batch)) => {
                            for rule in batch {
                                state.reminders.rules.insert(rule.id, rule);
                            }
                        }
                        // The restore journeys' undo face (W-2/W-3):
                        // a restored row re-tombstones (the #1187
                        // law).
                        Some(UndoFace::RestoredEntity(RestoredEntity::Label(id))) => {
                            if let Some(label) = state.labels.get_mut(&id) {
                                label.deleted = true;
                            }
                            // The undo's continuity half: the re-tombstoned
                            // row re-enters the derived list the publish the
                            // flag flips (the journal-free fold — without it
                            // the round-trip hides the row from the section).
                            state.roster.tombstoned_labels =
                                taskboard_domain::RestoreRoster::derive_tombstones(
                                    &state.labels,
                                    &state.habits,
                                )
                                .tombstoned_labels;
                        }
                        Some(UndoFace::RestoredEntity(RestoredEntity::Habit(id))) => {
                            if let Some(habit) = state.habits.habits.get_mut(&id) {
                                habit.deleted = true;
                            }
                            // The habits twin of the undo's continuity half:
                            // the re-tombstoned row re-enters the derived
                            // list (the journal-free fold — without it the
                            // round-trip hides the row from the section).
                            state.roster.tombstoned_habits =
                                taskboard_domain::RestoreRoster::derive_tombstones(
                                    &state.labels,
                                    &state.habits,
                                )
                                .tombstoned_habits;
                        }
                        Some(UndoFace::RemovedRule(row)) => {
                            state.reminders.rules.entry(row.id).or_insert(row);
                        }
                        Some(UndoFace::AddedRule(added)) => {
                            state.reminders.rules.remove(&added);
                        }
                        Some(UndoFace::ReorderedSections(section)) => {
                            for (id, order) in section {
                                if let Some(row) = state.habits.habits.get_mut(&id) {
                                    row.order = order;
                                }
                            }
                        }
                        // The reopen's undo face (US-4/S2): the
                        // pre-image restores the closed row's stamped
                        // end.
                        Some(UndoFace::ReopenedTimeEntry {
                            id,
                            end,
                            updated_at,
                            end_stamp,
                        }) => {
                            if let Some(entry) = state.tracking.entries.get_mut(&id) {
                                entry.end = end;
                                entry.updated_at = updated_at;
                                entry.end_stamp = end_stamp;
                            }
                        }
                        // The pause's undo face (US-6/S5): the
                        // pre-image restores the pause triple.
                        Some(UndoFace::HabitPauseChanged {
                            habit,
                            paused_until,
                            pause_span,
                        }) => {
                            if let Some(row) = state.habits.habits.get_mut(&habit) {
                                row.paused_until = paused_until;
                                row.pause_span = pause_span;
                            }
                        }
                        // The wave-1 board faces (#357/#980): the
                        // inverse applies the `before` half; the popped
                        // face joins the redoable stack (the replay
                        // leg's continuity). A pushed delete restores
                        // the board unbound (OD-1 — the R9c law).
                        Some(face @ (UndoFace::BoardEdited(_) | UndoFace::BoardDeleted(_))) => {
                            let redo_delete = Self::apply_board_undo(&mut state, &face);
                            self.redoable.push(face);
                            state.undo.can_undo = true;
                            state.undo.can_redo = true;
                            state.undo.redo_delete = redo_delete;
                        }
                        None => {}
                    }
                }
                // The redo leg's continuity (the wave-1 board verbs;
                // target-pinned consent #1659): enforces `ForEntry`
                // mismatch and unconsented delete refusal so the
                // journeys observe the typed refusal and unchanged
                // state; otherwise pops and replays the `after` half.
                StateCommand::Redo { consent } => {
                    let top_entry = match self.redoable.last() {
                        Some(UndoFace::BoardDeleted(face)) => Some(face.entry),
                        _ => None,
                    };
                    if let taskboard_domain::RedoConsent::ForEntry(expected) = consent
                        && top_entry != Some(expected)
                    {
                        self.last_redo_refusal =
                            Some(taskboard_domain::CommandError::RedoTargetMismatch {
                                expected,
                                actual: top_entry,
                            });
                        state.undo.redo_delete = Self::top_redo_delete(&self.redoable);
                        continue;
                    }
                    if let Some(UndoFace::BoardDeleted(face)) = self.redoable.last()
                        && !consent.permits(face.entry)
                    {
                        self.last_redo_refusal =
                            Some(taskboard_domain::CommandError::RedoConfirmationRequired {
                                entry: face.entry,
                                stacks: face.stacks.len(),
                                tasks: face.tasks.len(),
                                labels: face.labels.len(),
                                habits: face.habits.len(),
                                pending_ops: 0,
                                bound: face.board.remote.is_some(),
                            });
                        continue;
                    }
                    self.last_redo_refusal = None;
                    if let Some(face) = self.redoable.pop() {
                        Self::apply_board_redo(&mut state, &face);
                        self.ledger.push(face);
                        state.undo.can_undo = true;
                        state.undo.can_redo = !self.redoable.is_empty();
                        state.undo.redo_delete = Self::top_redo_delete(&self.redoable);
                    }
                }
                // The tracking verbs' continuity (round 9 chunk 11,
                // J3 US-4/US-5): StartTracking inserts the open
                // entry (the running timer), StopTracking stamps the
                // newest open entry's end — the smart toggle's
                // state-correct second press must see the first
                // press's entry to route the stop half.
                StateCommand::StartTracking { task, kind } => {
                    let now = chrono::Utc::now();
                    let title = state
                        .tasks
                        .get(&task)
                        .map(|task| task.title.clone())
                        .unwrap_or_default();
                    let id = taskboard_domain::TimeEntryId::from_uuid(uuid::Uuid::now_v7());
                    state.tracking.entries.insert(
                        id,
                        taskboard_domain::TimeEntry {
                            id,
                            task,
                            task_title: title,
                            start: now,
                            end: None,
                            created_at: now,
                            updated_at: now,
                            kind,
                            by: None,
                            start_stamp: None,
                            end_stamp: None,
                        },
                    );
                }
                StateCommand::StopTracking => {
                    let now = chrono::Utc::now();
                    for entry in state.tracking.entries.values_mut() {
                        if entry.end.is_none() {
                            entry.end = Some(now);
                            entry.updated_at = now;
                        }
                    }
                    for entry in state.habits.time_log.values_mut() {
                        if entry.end.is_none() {
                            entry.end = Some(now);
                            entry.updated_at = now;
                        }
                    }
                }
                StateCommand::StartHabitTracking { habit } => {
                    let now = chrono::Utc::now();
                    for entry in state.tracking.entries.values_mut() {
                        if entry.end.is_none() {
                            entry.end = Some(now);
                            entry.updated_at = now;
                        }
                    }
                    for entry in state.habits.time_log.values_mut() {
                        if entry.end.is_none() {
                            entry.end = Some(now);
                            entry.updated_at = now;
                        }
                    }
                    if let Some(h) = state.habits.habits.get(&habit) {
                        let id = taskboard_domain::ids::HabitTimeEntryId::from(
                            uuid::Uuid::from_u128(0x9000 + state.habits.time_log.len() as u128 + 1),
                        );
                        state.habits.time_log.insert(
                            id,
                            taskboard_domain::habit_time::HabitTimeEntry {
                                id,
                                habit,
                                habit_title: h.title.clone(),
                                start: now,
                                end: None,
                                created_at: now,
                                updated_at: now,
                                by: None,
                                start_stamp: None,
                                end_stamp: None,
                            },
                        );
                    }
                }
                StateCommand::StopHabitTracking { habit } => {
                    let now = chrono::Utc::now();
                    for entry in state.habits.time_log.values_mut() {
                        if entry.habit == habit && entry.end.is_none() {
                            entry.end = Some(now);
                            entry.updated_at = now;
                        }
                    }
                }
                // The reopen verb's continuity (the time-storage
                // round's reopen journeys, US-1/S5 + US-4/S2): the end
                // clears and the pre-image face lands on the ledger —
                // fixture continuity, never an oracle (the domain undo
                // suite owns the restore semantics).
                StateCommand::ReopenTimeEntry { id } => {
                    if let Some(entry) = state.tracking.entries.get_mut(&id) {
                        let face = UndoFace::ReopenedTimeEntry {
                            id,
                            end: entry.end,
                            updated_at: entry.updated_at,
                            end_stamp: entry.end_stamp.clone(),
                        };
                        entry.end = None;
                        entry.updated_at = chrono::Utc::now();
                        self.ledger.push(face);
                    }
                }
                // The pause verb's continuity (the time-storage
                // round's pause-span journeys, US-6/S4 + US-6/S5): the
                // triple applies and the pre-image face lands on the
                // ledger — fixture continuity, never an oracle.
                StateCommand::PauseHabit { habit, pause } => {
                    let day = crate::support::fixture::harness_calendar();
                    if let Some(row) = state.habits.habits.get_mut(&habit) {
                        let face = UndoFace::HabitPauseChanged {
                            habit,
                            paused_until: row.paused_until,
                            pause_span: row.pause_span.clone(),
                        };
                        if let Some(commanded) = pause {
                            let span = taskboard_domain::habit::PauseSpan::from(&commanded);
                            row.paused_until =
                                Some(taskboard_domain::habit::pause_through_date(&span, day));
                            row.pause_span = Some(span);
                        } else {
                            row.paused_until = None;
                            row.pause_span = None;
                        }
                        self.ledger.push(face);
                    }
                }
                StateCommand::LogHabit { habit } => {
                    let now = chrono::Utc::now();
                    if state.habits.habits.contains_key(&habit) {
                        let id = taskboard_domain::habit_event::HabitEventId::from(
                            uuid::Uuid::from_u128(0xa000 + state.habits.events.len() as u128 + 1),
                        );
                        state.habits.events.insert(
                            id,
                            taskboard_domain::habit_event::HabitEvent {
                                id,
                                habit,
                                kind: taskboard_domain::habit_event::HabitEventKind::Completion,
                                at: now,
                                by: None,
                                deleted: None,
                            },
                        );
                        for entry in state.habits.time_log.values_mut() {
                            if entry.habit == habit && entry.end.is_none() {
                                entry.end = Some(now);
                                entry.updated_at = now;
                            }
                        }
                    }
                }
                // The restore verbs' continuity (the undo-family
                // journeys, W-2/W-3): the tombstone flips live — the
                // roster's re-derivation rides the next refresh; the
                // row is kept so the `Undo` face can re-tombstone.
                // The clear-all's continuity (the undo-family
                // journeys, W-4): the settle clears the subject's
                // rules — the presented roster's next read sees the
                // empty list (fixture continuity, not an oracle).
                StateCommand::ClearReminderRules { task } => {
                    let cleared: Vec<_> = state
                        .reminders
                        .rules
                        .values()
                        .filter(|rule| rule.task == task)
                        .cloned()
                        .collect();
                    for rule in &cleared {
                        state.reminders.rules.remove(&rule.id);
                    }
                    self.ledger.push(UndoFace::ClearedBatch(cleared));
                }
                StateCommand::RestoreLabel { id } => {
                    if let Some(label) = state.labels.get_mut(&id) {
                        label.deleted = false;
                        self.ledger
                            .push(UndoFace::RestoredEntity(RestoredEntity::Label(id)));
                    }
                    // The labels twin of the restore's continuity half: the
                    // derived projection drops the restored row the same
                    // publish the flag flips (the journal-free fold; the
                    // habits half carries verbatim).
                    state.roster.tombstoned_labels =
                        taskboard_domain::RestoreRoster::derive_tombstones(
                            &state.labels,
                            &state.habits,
                        )
                        .tombstoned_labels;
                }
                StateCommand::RestoreHabit { id } => {
                    if let Some(habit) = state.habits.habits.get_mut(&id) {
                        habit.deleted = false;
                        self.ledger
                            .push(UndoFace::RestoredEntity(RestoredEntity::Habit(id)));
                    }
                    // The restore's continuity half: the engine re-derives
                    // the roster at every publish, so the restored row
                    // leaves the tombstoned list (the journal-free fold; the
                    // labels half carries verbatim).
                    state.roster.tombstoned_habits =
                        taskboard_domain::RestoreRoster::derive_tombstones(
                            &state.labels,
                            &state.habits,
                        )
                        .tombstoned_habits;
                }
                // The journey session exercises only the task verbs
                // and the stack reorder above; anything else is
                // continuity-relevant never — log-and-keep (the
                // received log still records it).
                other => tracing::debug!(?other, "fake engine: unapplied command"),
            }
        }
        self.state.store(Arc::new(state));
        ui.refresh();
    }

    /// Replaces the whole state snapshot and triggers the UI's
    /// deterministic refresh (the D11 drag journey's "a concurrent
    /// engine change lands mid-gesture" step).
    pub fn replace_state(&mut self, state: AppState, ui: &UiHandle) {
        self.state.store(Arc::new(state));
        ui.refresh();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::support::driver::DriverOptions;
    use crate::support::driver::JourneyDriver as _;
    use crate::support::fixture;

    use taskboard_ui_slint::UiSettings;

    /// The ledger self-tests' mount (the driver self-tests' shape,
    /// once): the fake's channel over the shared `ArcSwap`, the UI
    /// mounted on the journey driver so `settle`'s refresh lands. The
    /// assertions address the fake's state snapshot directly — the
    /// ledger's continuity, not the engine's undo semantics.
    fn settle_journey<R>(
        state: AppState,
        job: impl FnOnce(&mut FakeEngine, &tokio::sync::mpsc::Sender<StateCommand>, &UiHandle) -> R
        + Send
        + 'static,
    ) -> R
    where
        R: Send + 'static,
    {
        crate::support::driver::run(
            DriverOptions {
                headless_renderer: crate::HEADLESS_RENDERER,
            },
            move |driver| {
                let state = Arc::new(ArcSwap::from_pointee(state));
                let (tx, mut engine) = FakeEngine::channel(Arc::clone(&state));
                let (requests_tx, _requests_rx) = mpsc::channel(16);
                let (_system_tx, system_rx) = tokio::sync::broadcast::channel(4);
                let (_signals_tx, signals_rx) = tokio::sync::broadcast::channel(4);
                let (_htx, health) = tokio::sync::watch::channel(
                    taskboard_ui_slint::presentation::DeliveryHealth::default(),
                );
                let handle = taskboard_ui_slint::mount(
                    state,
                    signals_rx,
                    system_rx,
                    tx.clone(),
                    requests_tx,
                    UiSettings::default(),
                    health,
                    crate::support::health::detached_audio(),
                    None,
                )
                .expect("mount succeeds on the testing backend");
                driver.bind(&handle);
                driver.advance_time(0);
                job(&mut engine, &tx, &handle)
            },
        )
    }

    /// Sends `command` over the fake's boundary and applies it (the
    /// settle is the fake's application step).
    fn send_and_settle(
        tx: &tokio::sync::mpsc::Sender<StateCommand>,
        engine: &mut FakeEngine,
        ui: &UiHandle,
        command: StateCommand,
    ) {
        tx.blocking_send(command).expect("the boundary is open");
        engine.settle(ui);
    }

    /// The rules roster's typed ids (the ledger assertions' oracle
    /// input — membership, never rendering).
    fn rule_ids(state: &AppState) -> std::collections::BTreeSet<taskboard_domain::ReminderRuleId> {
        state.reminders.rules.keys().copied().collect()
    }

    /// The #1219 regression pin: `Undo` pops exactly one face per
    /// command. Remove → add → undo deletes only the added rule; the
    /// second undo restores the removed row. The old multi-family pop
    /// reverted both operations in one pass, so this interleaved
    /// sequence is the discriminating shape.
    #[test]
    fn undo_pops_one_face_per_command_across_families() {
        let (fx, mut state) = fixture::journey_state();
        let removed = fixture::add_armed_rule(&mut state, fx.task0, 0xA10);
        settle_journey(state, move |engine, tx, ui| {
            let baseline = rule_ids(&engine.snapshot());
            send_and_settle(
                tx,
                engine,
                ui,
                StateCommand::RemoveReminderRule { rule: removed },
            );
            send_and_settle(
                tx,
                engine,
                ui,
                StateCommand::AddReminderRule {
                    task: fx.task0,
                    offset: taskboard_domain::ReminderOffset::at_due(),
                    at: None,
                    insistence: taskboard_domain::Insistence::Normal,
                },
            );
            let after_ops = rule_ids(&engine.snapshot());
            assert!(
                !after_ops.contains(&removed),
                "the removal removed the seeded rule"
            );
            let mut added: Vec<_> = after_ops.difference(&baseline).copied().collect();
            assert_eq!(added.len(), 1, "the add minted exactly one rule");
            let added = added.pop().expect("one minted rule");

            send_and_settle(tx, engine, ui, StateCommand::Undo);
            let after_first_undo = rule_ids(&engine.snapshot());
            assert!(
                !after_first_undo.contains(&added),
                "the first undo deletes only the added rule"
            );
            assert!(
                !after_first_undo.contains(&removed),
                "the first undo leaves the removal in place"
            );

            send_and_settle(tx, engine, ui, StateCommand::Undo);
            assert_eq!(
                rule_ids(&engine.snapshot()),
                baseline,
                "the second undo restores the removed row verbatim"
            );
        });
    }

    /// An `Undo` past the emptied ledger is a typed no-op — the state
    /// snapshot is bit-identical (nothing restored, nothing removed).
    #[test]
    fn undo_past_the_empty_ledger_is_a_noop() {
        let (fx, mut state) = fixture::journey_state();
        let seeded = fixture::add_armed_rule(&mut state, fx.task0, 0xA20);
        settle_journey(state, move |engine, tx, ui| {
            send_and_settle(
                tx,
                engine,
                ui,
                StateCommand::RemoveReminderRule { rule: seeded },
            );
            send_and_settle(tx, engine, ui, StateCommand::Undo);
            let restored = rule_ids(&engine.snapshot());
            assert!(restored.contains(&seeded), "the one undo restored");

            send_and_settle(tx, engine, ui, StateCommand::Undo);
            send_and_settle(tx, engine, ui, StateCommand::Undo);
            assert_eq!(
                rule_ids(&engine.snapshot()),
                restored,
                "the ledger-empty undos changed nothing"
            );
        });
    }

    /// The W-7 face: one `Undo` after `ClearReminderRules` restores
    /// the whole cleared batch — all n rows, as a single popped face.
    #[test]
    fn undo_after_a_clear_restores_the_whole_batch() {
        let (fx, mut state) = fixture::journey_state();
        let first = fixture::add_armed_rule(&mut state, fx.task0, 0xA30);
        let second = fixture::add_armed_rule(&mut state, fx.task0, 0xA31);
        settle_journey(state, move |engine, tx, ui| {
            send_and_settle(
                tx,
                engine,
                ui,
                StateCommand::ClearReminderRules { task: fx.task0 },
            );
            let after_clear = rule_ids(&engine.snapshot());
            assert!(!after_clear.contains(&first) && !after_clear.contains(&second));

            send_and_settle(tx, engine, ui, StateCommand::Undo);
            let restored = rule_ids(&engine.snapshot());
            assert!(
                restored.contains(&first) && restored.contains(&second),
                "the single undo restored both cleared rows"
            );
        });
    }
}
