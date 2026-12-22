// SPDX-License-Identifier: MIT OR Apache-2.0
//! The undo planning layer's unit suite (ADR 0019 §14, domain layer):
//! wrapper contract, pre-images, watermark scopes, the synthesis
//! catalogue per undoable arm, line mechanics, and the pushed-edit
//! rule. One behavior, one test, lowest layer — pure functions over a
//! seeded `PersistedState`, fixed/stepping clocks, typed outcomes.

use chrono::TimeZone;

use super::*;
use crate::messages::RedoConsent;
use crate::persistence::{PersistedState, apply_actions};
use crate::test_support::CountingIds;

fn ts(secs: i64) -> chrono::DateTime<chrono::Utc> {
    chrono::Utc.timestamp_opt(secs, 0).unwrap()
}

/// The pause commands' adapter-law span for the harness's calendar
/// (UTC midnight): `from` = the harness clock's today-window open (the
/// ruled default start — a fresh pause is never backdated), `until` =
/// `through + 1`'s window open (the D4 morning-instant law).
fn planned_pause(through: chrono::NaiveDate) -> crate::habit::PlannedPause {
    let day = Harness::day();
    let now = ts(1_000_060);
    let today = day.today(now);
    crate::habit::PlannedPause {
        from: day.day_first_instant(today),
        until: day.day_first_instant(through.succ_opt().expect("through + 1 is representable")),
    }
}

/// The chunk-5 C6 oracle: the derived count of one habit's window
/// (the mirror rows are gone — the events are the truth).
fn derived_count(
    disk: &PersistedState,
    habit: crate::ids::HabitId,
    window: crate::habit::WindowStart,
) -> u32 {
    let row = disk.habits.habits.get(&habit).expect("habit row");
    crate::habit_event::derive_window_counts(row, disk.habits.events.values(), Harness::day())
        .get(&window)
        .copied()
        .unwrap_or(0)
}

/// The derived skip posture of one habit's window.
fn derived_skip(
    disk: &PersistedState,
    habit: crate::ids::HabitId,
    window: crate::habit::WindowStart,
) -> bool {
    let row = disk.habits.habits.get(&habit).expect("habit row");
    crate::habit_event::derive_skip_posture(row, disk.habits.events.values(), Harness::day())
        .get(&window)
        .copied()
        .unwrap_or(false)
}

/// The pure harness: a `PersistedState` the batches apply to, an
/// `AppState` view over it, a stepping clock (one step = 60s), and the
/// journal. `exec` advances memory exactly the way the engine does
/// (plan → apply → interpret the same batch).
struct Harness {
    disk: PersistedState,
    journal: JournalState,
    outbox: Vec<crate::outbox::PendingOp>,
    ids: CountingIds,
    now: i64,
}

impl Harness {
    fn new() -> Self {
        Self {
            disk: PersistedState::default(),
            journal: JournalState::default(),
            outbox: Vec::new(),
            ids: CountingIds::new(),
            now: 1_000_000,
        }
    }

    fn app(&self) -> AppState {
        let mut persisted = self.disk.clone();
        crate::state::derive_sync_states(
            &persisted.boards,
            &persisted.stacks,
            &persisted.tasks,
            &persisted.labels,
            &persisted.outbox,
            &mut persisted.sync,
        );
        AppState::from(persisted)
    }

    fn day() -> DayCalendar {
        DayCalendar {
            day_start_time: chrono::NaiveTime::MIN,
            offset: chrono::FixedOffset::east_opt(0).expect("zero offset"),
        }
    }

    fn tick(&mut self) -> chrono::DateTime<chrono::Utc> {
        self.now += 60;
        ts(self.now)
    }

    fn exec(&mut self, command: &StateCommand) -> Result<CommandOutcome, CommandError> {
        self.exec_with_author(None, command)
    }

    /// `exec` with the acting author explicit (the engine passes the
    /// resolved device identity through; the author-stamp pins need a
    /// `Some` to distinguish a fresh stamp from a verbatim ride).
    fn exec_with_author(
        &mut self,
        author: Option<crate::ids::AuthorId>,
        command: &StateCommand,
    ) -> Result<CommandOutcome, CommandError> {
        let now = self.tick();
        let plan = plan_journaled_command(
            &self.app(),
            &self.outbox,
            &self.journal,
            command,
            &self.ids,
            &crate::reminders::ReminderDefaults::default(),
            Self::day(),
            now,
            author,
        )?;
        apply_actions(&mut self.disk, &plan.actions);
        self.outbox = self.disk.outbox.clone();
        self.journal = self.disk.journal.clone();
        Ok(plan.outcome)
    }

    /// Executes with the raw plan visible (batch-shape assertions).
    fn exec_plan(&mut self, command: &StateCommand) -> Result<CommandPlan, CommandError> {
        let now = self.tick();
        let plan = plan_journaled_command(
            &self.app(),
            &self.outbox,
            &self.journal,
            command,
            &self.ids,
            &crate::reminders::ReminderDefaults::default(),
            Self::day(),
            now,
            None,
        )?;
        apply_actions(&mut self.disk, &plan.actions);
        self.outbox = self.disk.outbox.clone();
        self.journal = self.disk.journal.clone();
        Ok(plan)
    }

    /// Re-derives the harness views after a direct `disk` mutation in a
    /// fixture (the engine reads the persisted shape).
    fn sync(&mut self) {
        self.outbox = self.disk.outbox.clone();
        self.journal = self.disk.journal.clone();
    }

    fn board(&mut self) -> crate::ids::BoardId {
        match self
            .exec(&StateCommand::CreateBoard {
                title: "board".into(),
                color: crate::entities::Color::new("0000ff"),
            })
            .expect("board created")
        {
            CommandOutcome::CreatedBoard(id) => id,
            other => panic!("expected CreatedBoard, got {other:?}"),
        }
    }

    fn stack(&mut self, board: crate::ids::BoardId) -> crate::ids::StackId {
        match self
            .exec(&StateCommand::CreateStack {
                board,
                title: "stack".into(),
                order: 1,
            })
            .expect("stack created")
        {
            CommandOutcome::CreatedStack(id) => id,
            other => panic!("expected CreatedStack, got {other:?}"),
        }
    }

    fn task(&mut self, stack: crate::ids::StackId, title: &str) -> crate::ids::TaskId {
        match self
            .exec(&StateCommand::CreateTask {
                title: title.into(),
                stack,
                order: 1,
            })
            .expect("task created")
        {
            CommandOutcome::CreatedTask(id) => id,
            other => panic!("expected CreatedTask, got {other:?}"),
        }
    }

    fn label(&mut self, board: crate::ids::BoardId) -> crate::ids::LabelId {
        match self
            .exec(&StateCommand::CreateLabel {
                board,
                title: "label".into(),
                color: crate::entities::Color::new("00ff00"),
            })
            .expect("label created")
        {
            CommandOutcome::CreatedLabel(id) => id,
            other => panic!("expected CreatedLabel, got {other:?}"),
        }
    }
}

use crate::command::{CommandError, CommandOutcome, CommandPlan};
use crate::days::DayCalendar;
use crate::journal::{JournalState, NotUndoableReason};
use crate::messages::StateCommand;
use crate::state::AppState;

// ---- wrapper contract --------------------------------------------------

#[test]
fn an_accepted_mutation_appends_record_journal_last_with_the_prior_head() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    let plan = h
        .exec_plan(&StateCommand::UpdateTask {
            id: task,
            changes: crate::messages::TaskChanges {
                title: Some("renamed".into()),
                ..Default::default()
            },
        })
        .expect("planned");
    let last = plan.actions.last().expect("non-empty batch");
    let PersistenceAction::RecordJournal(entry) = last else {
        panic!("the batch must end with RecordJournal, got {last:?}");
    };
    // parent = the prior head (the CreateTask entry), command verbatim.
    let prior_head = h.journal.entries[2].id;
    assert_eq!(entry.parent, Some(prior_head));
    assert_eq!(
        entry.command,
        StateCommand::UpdateTask {
            id: task,
            changes: crate::messages::TaskChanges {
                title: Some("renamed".into()),
                ..Default::default()
            }
        }
    );
    // ops = the batch's enqueues in order.
    let enqueued: Vec<_> = plan
        .actions
        .iter()
        .filter_map(|action| match action {
            PersistenceAction::EnqueueOp(op) => Some(op.op_id),
            _ => None,
        })
        .collect();
    assert_eq!(entry.ops, enqueued);
    assert!(!entry.pushed);
}

#[test]
fn an_empty_batch_journals_nothing() {
    let mut h = Harness::new();
    h.board();
    // RequestSync plans zero actions (and the engine early-returns it
    // before the wrapper anyway).
    let plan = h.exec_plan(&StateCommand::RequestSync).expect("planned");
    assert_eq!(plan.actions, Vec::new());
    // An accepted no-op (the empty changeset) plans zero actions.
    let board = *h.disk.boards.keys().next().unwrap();
    let stack = h.stack(board);
    let task = h.task(stack, "same");
    let plan = h
        .exec_plan(&StateCommand::UpdateTask {
            id: task,
            changes: crate::messages::TaskChanges::default(),
        })
        .expect("planned");
    assert!(plan.actions.is_empty(), "an empty changeset is a no-op");
    assert_eq!(
        h.journal.entries.len(),
        3,
        "the no-op journaled nothing (only the three creates)"
    );
}

#[test]
fn pre_images_capture_creates_and_overwrites() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    // The journal's last entry is the create: its pre-image is `None`.
    let create_entry = h.journal.entries.last().unwrap();
    let UndoFacts::PreImages { images, .. } = &create_entry.facts else {
        panic!("CreateTask journals PreImages");
    };
    assert!(
        images
            .iter()
            .any(|image| matches!(image, PreImage::Task { before: None, .. })),
        "a create captures before: None"
    );
    // The update's entry captures the pre entity.
    h.exec(&StateCommand::UpdateTask {
        id: task,
        changes: crate::messages::TaskChanges {
            title: Some("renamed".into()),
            ..Default::default()
        },
    })
    .expect("updated");
    let update_entry = h.journal.entries.last().unwrap();
    let UndoFacts::PreImages { images, .. } = &update_entry.facts else {
        panic!("UpdateTask journals PreImages");
    };
    let PreImage::Task {
        before: Some(pre), ..
    } = &images[0]
    else {
        panic!("an overwrite captures the pre entity");
    };
    assert_eq!(pre.title, "t");
}

fn habit_target() -> crate::habit::HabitTarget {
    crate::habit::HabitTarget::PerDay(crate::habit::NonZeroCount::new(1).expect("valid quota"))
}

#[test]
fn log_time_capture_journals_the_minted_entry_id_and_pre_absence() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    h.exec(&StateCommand::LogTime {
        task,
        start: ts(400),
        end: ts(500),
        kind: crate::tracking::TimeEntryKind::Work,
    })
    .expect("logged");
    let entry = h.journal.entries.last().unwrap();
    let UndoFacts::PreImages { images, .. } = &entry.facts else {
        panic!("LogTime journals PreImages");
    };
    // The minted id is journaled — there is no other source for it.
    let minted = *h.disk.tracking.entries.keys().next().expect("entry row");
    assert_eq!(
        images.iter().find_map(|image| match image {
            PreImage::TimeEntry { id, before, .. } => Some((*id, before.is_none())),
            _ => None,
        }),
        Some((minted, true)),
        "the minted id rides the entry with before: None"
    );
}

/// The chunk-5 deletion-safety pin (plan D-3, ruling 3):
/// `us3_legacy_row_preimage_still_undoes` — a PRE-#1520 journal entry
/// carrying `PreImage::HabitLogRow` + `EntityStamps::HabitLog` still
/// undoes through the retained legacy inverse legs after the mirror's
/// deletion, with the guards re-keyed onto the derived views (the
/// recorded honesty note: the whole-row compare downgrades to a
/// count/posture-grain compare for these entries only). The entry is
/// hand-built (that shape has no writer anymore) — decode-shaped
/// fixtures, the journal's persisted grammar.
#[test]
fn us3_legacy_row_preimage_still_undoes() {
    let mut h = Harness::new();
    let board = h.board();
    let habit = {
        match h
            .exec(&StateCommand::CreateHabit {
                board,
                title: "habit".into(),
                target: crate::habit::HabitTarget::PerDay(
                    crate::habit::NonZeroCount::new(5).expect("valid quota"),
                ),
            })
            .expect("created")
        {
            CommandOutcome::HabitCreated(id) => id,
            other => panic!("expected HabitCreated, got {other:?}"),
        }
    };
    let window = crate::habit::WindowStart::of_period(
        crate::habit::PeriodKind::Day,
        Harness::day().today(ts(1_000_000)),
    );
    let key = crate::habit::HabitLogKey { habit, window };
    // The legacy pre row (count 0, the logged leg's `before: None`
    // shape is the count-0/absent equivalence) and post row (count 3,
    // skip true — the SKIP legacy leg's recorded post).
    let pre_row = crate::habit::HabitLogEntry {
        count: 0,
        clock: ts(999_000),
        by: None,

        skip: false,
    };
    let post_row = crate::habit::HabitLogEntry {
        count: 3,
        clock: ts(1_000_000),
        by: None,

        skip: true,
    };
    // The CURRENT state must show the recorded post truth through the
    // derived views: three completions in the window and the skip mark.
    for ordinal in 0..3_u32 {
        let at = ts(1_000_000);
        let id =
            crate::habit_event::legacy_habit_event_id(habit, window.as_date(), at, Some(ordinal));
        h.disk.habits.events.insert(
            id,
            crate::habit_event::HabitEvent {
                id,
                habit,
                kind: crate::habit_event::HabitEventKind::Completion,
                at,
                by: None,
                deleted: None,
            },
        );
    }
    let mark_at = ts(1_000_060);
    let mark_id = crate::habit_event::legacy_habit_event_id(habit, window.as_date(), mark_at, None);
    h.disk.habits.events.insert(
        mark_id,
        crate::habit_event::HabitEvent {
            id: mark_id,
            habit,
            kind: crate::habit_event::HabitEventKind::Skip { window },
            at: mark_at,
            by: None,
            deleted: None,
        },
    );
    // The synthetic pre-#1520 entry: the legacy SkipHabit shape.
    let entry = JournalEntry {
        id: crate::ids::JournalId::from(uuid::Uuid::from_u128(0xF00)),
        board: Some(board),
        created_at: ts(1_000_000),
        parent: None,
        command: StateCommand::SkipHabit { habit },
        facts: UndoFacts::PreImages {
            images: vec![PreImage::HabitLogRow {
                key,
                before: Some(pre_row),
            }],
            watermark: UndoWatermark(
                [(
                    JournalEntity::HabitLog(key),
                    EntityStamps::HabitLog(post_row),
                )]
                .into_iter()
                .collect(),
            ),
        },
        ops: Vec::new(),
        pushed: false,
    };
    h.disk.journal.entries.push(entry);
    h.disk.journal.head = Some(crate::ids::JournalId::from(uuid::Uuid::from_u128(0xF00)));
    h.sync();
    // The undo pops through the re-keyed legacy leg: the derived
    // posture (skipped) matches the recorded post, so the inverse
    // plans — the mirror's absence never refuses.
    h.exec(&StateCommand::Undo)
        .expect("the legacy row-preimage entry still undoes");
}

#[test]
fn widened_noop_repeats_journal_nothing() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    let habit = {
        match h
            .exec(&StateCommand::CreateHabit {
                board,
                title: "habit".into(),
                target: habit_target(),
            })
            .expect("created")
        {
            CommandOutcome::HabitCreated(id) => id,
            other => panic!("expected HabitCreated, got {other:?}"),
        }
    };
    let order = h.disk.habits.habits[&habit].order;
    let entry_id = {
        h.exec(&StateCommand::LogTime {
            task,
            start: ts(400),
            end: ts(500),
            kind: crate::tracking::TimeEntryKind::Work,
        })
        .expect("logged");
        *h.disk.tracking.entries.keys().next().expect("entry row")
    };
    let (entry_start, entry_end) = {
        let stored = &h.disk.tracking.entries[&entry_id];
        (stored.start, stored.end)
    };
    let before = h.journal.entries.len();
    h.exec(&StateCommand::MoveHabit { habit, order })
        .expect("accepted no-op");
    h.exec(&StateCommand::AdjustTimeEntry {
        id: entry_id,
        start: Some(entry_start),
        end: entry_end,
        kind: None,
    })
    .expect("accepted no-op");
    h.exec(&StateCommand::UpdateHabit {
        habit,
        changes: crate::messages::HabitChanges::default(),
    })
    .expect("accepted no-op");
    assert_eq!(
        h.journal.entries.len(),
        before,
        "identical-order/unchanged-mask repeats plan empty batches"
    );
}

// ---- the widened round-trips (#555: verb → undo → pre-state → redo) -----

#[test]
fn log_time_round_trips() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    let logged = h
        .exec(&StateCommand::LogTime {
            task,
            start: ts(400),
            end: ts(500),
            kind: crate::tracking::TimeEntryKind::Work,
        })
        .expect("logged");
    let CommandOutcome::TimeLogged { entry } = logged else {
        panic!("expected TimeLogged");
    };
    let entry_ops = h.journal.entries.last().unwrap().ops.clone();
    let plan = h.exec_plan(&StateCommand::Undo).expect("undone");
    // Retraction: the un-pushed entry's op fails, nothing enqueues.
    let fails: Vec<_> = plan
        .actions
        .iter()
        .filter_map(|action| match action {
            PersistenceAction::FailOp(op) => Some(*op),
            _ => None,
        })
        .collect();
    assert_eq!(fails, entry_ops);
    assert!(
        !plan
            .actions
            .iter()
            .any(|action| matches!(action, PersistenceAction::EnqueueOp(_)))
    );
    assert!(
        !h.disk.tracking.entries.contains_key(&entry.id),
        "the undo deleted the created entry"
    );
    // Redo re-mints: a fresh id, the same intent.
    h.exec(&StateCommand::Redo {
        consent: RedoConsent::None,
    })
    .expect("redone");
    let fresh = h
        .disk
        .tracking
        .entries
        .values()
        .next()
        .expect("re-minted entry");
    assert_ne!(fresh.id, entry.id, "the old id stays retired");
    assert_eq!(
        (fresh.task, fresh.start, fresh.end),
        (entry.task, entry.start, entry.end)
    );
    assert_eq!(fresh.task_title, entry.task_title);
}

#[test]
fn adjust_time_entry_round_trips_on_a_closed_entry() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    h.exec(&StateCommand::LogTime {
        task,
        start: ts(400),
        end: ts(500),
        kind: crate::tracking::TimeEntryKind::Work,
    })
    .expect("logged");
    let entry_id = *h.disk.tracking.entries.keys().next().expect("entry");
    let pre = h.disk.tracking.entries[&entry_id].clone();
    h.exec(&StateCommand::AdjustTimeEntry {
        id: entry_id,
        start: Some(ts(420)),
        end: Some(ts(560)),
        kind: None,
    })
    .expect("adjusted");
    h.exec(&StateCommand::Undo).expect("undone");
    let after = &h.disk.tracking.entries[&entry_id];
    assert_eq!((after.start, after.end), (pre.start, pre.end));
    assert_eq!(after.updated_at, ts(h.now), "fresh write clock");
    // Redo re-applies the exact forward mask.
    h.exec(&StateCommand::Redo {
        consent: RedoConsent::None,
    })
    .expect("redone");
    let after = &h.disk.tracking.entries[&entry_id];
    assert_eq!((after.start, after.end), (ts(420), Some(ts(560))));
}

#[test]
fn adjust_open_entry_start_round_trips_and_stays_open() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    h.exec(&StateCommand::StartTracking {
        task,
        kind: crate::tracking::TimeEntryKind::Work,
    })
    .expect("started (journals NotUndoable, mints the open entry)");
    let entry_id = h
        .disk
        .tracking
        .entries
        .values()
        .find(|entry| entry.end.is_none())
        .expect("open entry")
        .id;
    let pre_start = h.disk.tracking.entries[&entry_id].start;
    h.exec(&StateCommand::AdjustTimeEntry {
        id: entry_id,
        start: Some(ts(600)),
        end: None,
        kind: None,
    })
    .expect("adjusted");
    h.exec(&StateCommand::Undo).expect("undone");
    let after = &h.disk.tracking.entries[&entry_id];
    assert_eq!(after.start, pre_start);
    assert!(
        after.end.is_none(),
        "a start-only adjust of an open entry undoes without closing"
    );
}

#[test]
fn create_habit_round_trips() {
    let mut h = Harness::new();
    let board = h.board();
    let created = h
        .exec(&StateCommand::CreateHabit {
            board,
            title: "meditate".into(),
            target: habit_target(),
        })
        .expect("created");
    let CommandOutcome::HabitCreated(habit) = created else {
        panic!("expected HabitCreated");
    };
    h.exec(&StateCommand::Undo).expect("undone");
    assert!(
        h.disk.habits.habits[&habit].deleted,
        "the undo tombstoned the created habit"
    );
    // Redo re-mints at the appended order (the old id stays retired).
    h.exec(&StateCommand::Redo {
        consent: RedoConsent::None,
    })
    .expect("redone");
    let fresh = h
        .disk
        .habits
        .habits
        .values()
        .find(|row| row.is_live())
        .expect("re-minted habit");
    assert_ne!(fresh.id, habit);
    assert_eq!((fresh.title.as_str(), fresh.board), ("meditate", board));
}

#[test]
fn update_habit_round_trips_over_all_three_clocked_fields() {
    let mut h = Harness::new();
    let board = h.board();
    let habit = {
        match h
            .exec(&StateCommand::CreateHabit {
                board,
                title: "meditate".into(),
                target: habit_target(),
            })
            .expect("created")
        {
            CommandOutcome::HabitCreated(id) => id,
            other => panic!("expected HabitCreated, got {other:?}"),
        }
    };
    // Give the habit a chip first, so the big edit's anchor-clear is a
    // Some→None round-trip (the double-option discipline).
    h.exec(&StateCommand::UpdateHabit {
        habit,
        changes: crate::messages::HabitChanges {
            anchor_time: Some(Some(chrono::NaiveTime::from_hms_opt(7, 0, 0).unwrap())),
            ..Default::default()
        },
    })
    .expect("chip set");
    let pre = h.disk.habits.habits[&habit].clone();
    let week = crate::habit::HabitTarget::PerWeek(
        crate::habit::NonZeroCount::new(2).expect("valid quota"),
    );
    h.exec(&StateCommand::UpdateHabit {
        habit,
        changes: crate::messages::HabitChanges {
            title: Some("meditate 2".into()),
            target: Some(week),
            // `Some(None)` clears the chip.
            anchor_time: Some(None),
            ..Default::default()
        },
    })
    .expect("edited");
    h.exec(&StateCommand::Undo).expect("undone");
    let after = &h.disk.habits.habits[&habit];
    assert_eq!(after.title, pre.title);
    assert_eq!(after.target, pre.target);
    assert_eq!(after.anchor_time, pre.anchor_time);
    assert_eq!(after.clocks.title, ts(h.now), "fresh clocks on restore");
    // Redo re-applies the exact forward changeset.
    h.exec(&StateCommand::Redo {
        consent: RedoConsent::None,
    })
    .expect("redone");
    let after = &h.disk.habits.habits[&habit];
    assert_eq!(after.title, "meditate 2");
    assert_eq!(after.target, week);
    assert_eq!(after.anchor_time, None);
}

#[test]
fn move_habit_round_trips_restoring_the_pre_image_order() {
    let mut h = Harness::new();
    let board = h.board();
    let habit = {
        match h
            .exec(&StateCommand::CreateHabit {
                board,
                title: "habit".into(),
                target: habit_target(),
            })
            .expect("created")
        {
            CommandOutcome::HabitCreated(id) => id,
            other => panic!("expected HabitCreated, got {other:?}"),
        }
    };
    let pre_order = h.disk.habits.habits[&habit].order;
    h.exec(&StateCommand::MoveHabit { habit, order: 42 })
        .expect("moved");
    // The pre-image itself carries the pre order position (never the
    // payload of any later edit).
    let UndoFacts::PreImages { images, .. } = &h.journal.entries.last().unwrap().facts else {
        panic!("MoveHabit journals PreImages");
    };
    let Some(PreImage::Habit {
        before: Some(pre), ..
    }) = images
        .iter()
        .find(|image| matches!(image, PreImage::Habit { id, .. } if *id == habit))
    else {
        panic!("the move captured the pre entity");
    };
    assert_eq!(pre.order, pre_order);
    h.exec(&StateCommand::Undo).expect("undone");
    let after = &h.disk.habits.habits[&habit];
    assert_eq!(after.order, pre_order, "the pre-image's order restored");
    assert_eq!(after.clocks.order, ts(h.now), "fresh order clock");
    h.exec(&StateCommand::Redo {
        consent: RedoConsent::None,
    })
    .expect("redone");
    assert_eq!(h.disk.habits.habits[&habit].order, 42);
}

/// A habit plus a second live board to move it to (the board-move
/// undo tests' fixture).
fn habit_on_first_of_two_boards(
    h: &mut Harness,
) -> (
    crate::ids::HabitId,
    crate::ids::BoardId,
    crate::ids::BoardId,
) {
    let b1 = h.board();
    let b2 = h.board();
    let habit = {
        match h
            .exec(&StateCommand::CreateHabit {
                board: b1,
                title: "habit".into(),
                target: habit_target(),
            })
            .expect("created")
        {
            CommandOutcome::HabitCreated(id) => id,
            other => panic!("expected HabitCreated, got {other:?}"),
        }
    };
    (habit, b1, b2)
}

fn board_move(to: crate::ids::BoardId) -> crate::messages::HabitChanges {
    crate::messages::HabitChanges {
        board: Some(to),
        ..Default::default()
    }
}

#[test]
fn update_habit_board_atomic_with_field_edits_journals_one_pre_row_entry() {
    // DC-2 atomicity: the board leg rides the same `UpdateHabit` batch
    // as every other leg — one journal entry, one undo step, and the
    // `PreImage::Habit` snapshot carries the pre board and pre order.
    let mut h = Harness::new();
    let (habit, b1, b2) = habit_on_first_of_two_boards(&mut h);
    let pre = h.disk.habits.habits[&habit].clone();
    let entries_before = h.journal.entries.len();
    h.exec(&StateCommand::UpdateHabit {
        habit,
        changes: crate::messages::HabitChanges {
            title: Some("renamed".into()),
            board: Some(b2),
            ..Default::default()
        },
    })
    .expect("moved and renamed in one mask");
    assert_eq!(
        h.journal.entries.len(),
        entries_before + 1,
        "one journal entry for the combined mask"
    );
    let UndoFacts::PreImages { images, .. } = &h.journal.entries.last().unwrap().facts else {
        panic!("UpdateHabit journals PreImages");
    };
    let Some(PreImage::Habit {
        before: Some(before),
        ..
    }) = images
        .iter()
        .find(|image| matches!(image, PreImage::Habit { id, .. } if *id == habit))
    else {
        panic!("the combined mask captured the pre entity");
    };
    assert_eq!(before.board, b1, "the pre row carries the pre board");
    assert_eq!(before.order, pre.order, "the pre row carries the pre order");
    assert_eq!(before.title, pre.title);
    let after = &h.disk.habits.habits[&habit];
    assert_eq!(after.board, b2);
    assert_eq!(after.title, "renamed");
}

#[test]
fn undo_of_a_move_restores_board_and_order() {
    let mut h = Harness::new();
    let (habit, b1, b2) = habit_on_first_of_two_boards(&mut h);
    // A sibling on the target board: the move appends after it, so the
    // restored order is distinguishable from a stale carry-over.
    {
        match h
            .exec(&StateCommand::CreateHabit {
                board: b2,
                title: "target sibling".into(),
                target: habit_target(),
            })
            .expect("created")
        {
            CommandOutcome::HabitCreated(_) => {}
            other => panic!("expected HabitCreated, got {other:?}"),
        }
    }
    let pre = h.disk.habits.habits[&habit].clone();
    h.exec(&StateCommand::UpdateHabit {
        habit,
        changes: board_move(b2),
    })
    .expect("moved");
    let moved = &h.disk.habits.habits[&habit];
    assert_eq!(moved.board, b2);
    assert_eq!(moved.order, 1, "appended after the target board's sibling");
    // The inverse's synthesized changeset names the board leg (and
    // nothing else — every other field matches its pre image).
    let entry = h.journal.entries.last().unwrap();
    let UndoFacts::PreImages { images, watermark } = &entry.facts else {
        panic!("the move journals PreImages");
    };
    let inverses =
        synthesize_undo(&h.app(), entry, images, watermark, Harness::day()).expect("inverts");
    let [
        StateCommand::UpdateHabit {
            habit: inverse_habit,
            changes,
        },
    ] = &inverses[..]
    else {
        panic!("one inverse command for one habit edit");
    };
    assert_eq!(*inverse_habit, habit);
    assert_eq!(changes.board, Some(b1), "the inverse's board leg");
    assert_eq!(changes.title, None, "the title leg stays untouched");
    // The undo runs that inverse through the ordinary planner: the
    // restore re-stamps both clocks (its own planner run's `now`).
    h.exec(&StateCommand::Undo).expect("undone");
    let restored = &h.disk.habits.habits[&habit];
    assert_eq!(restored.board, b1);
    assert_eq!(restored.order, pre.order, "the pre-move order restored");
    assert_eq!(restored.title, pre.title);
    assert_eq!(
        restored.clocks.board,
        ts(h.now),
        "re-stamped by the inverse's own planner run"
    );
    assert_eq!(restored.clocks.order, ts(h.now));
}

#[test]
fn undo_board_watermark_fires_when_board_clock_advanced() {
    // A second board move between a move and its undo advances
    // `clocks.board`; the first entry's watermark then refuses the
    // restore typed (the board leg's `UndoField::Board`).
    let mut h = Harness::new();
    let (habit, b1, b2) = habit_on_first_of_two_boards(&mut h);
    h.exec(&StateCommand::UpdateHabit {
        habit,
        changes: board_move(b2),
    })
    .expect("move one");
    h.exec(&StateCommand::UpdateHabit {
        habit,
        changes: board_move(b1),
    })
    .expect("move two");
    // The head undo pops move two (restore B2) — it must succeed.
    h.exec(&StateCommand::Undo).expect("the second move undoes");
    assert_eq!(h.disk.habits.habits[&habit].board, b2);
    // The next undo pops move one — its watermark names the board
    // clock move two advanced.
    let err = h.exec(&StateCommand::Undo).expect_err("refused");
    assert!(matches!(
        err,
        CommandError::TargetNoLongerInvertible {
            field: UndoField::Board,
            ..
        }
    ));
    assert!(
        h.disk.habits.habits[&habit].is_live(),
        "state untouched by the refusal"
    );
}

#[test]
fn undo_board_watermark_checks_only_the_board_clock() {
    // The board leg's watermark is scoped to `HabitClocks.board`: a
    // same-board reorder between the move and its undo advances
    // `clocks.order` alone — the board check passes and the restore
    // proceeds (the restore re-stamps the order through its own
    // planner run; the D2.2 leg stamps both clocks together).
    let mut h = Harness::new();
    let (habit, b1, b2) = habit_on_first_of_two_boards(&mut h);
    h.exec(&StateCommand::UpdateHabit {
        habit,
        changes: board_move(b2),
    })
    .expect("moved");
    let move_entry = h.journal.entries.last().unwrap().id;
    h.exec(&StateCommand::MoveHabit { habit, order: 5 })
        .expect("reordered on the target board");
    h.exec(&StateCommand::Undo).expect("the reorder undoes");
    assert_eq!(h.disk.habits.habits[&habit].board, b2);
    // Aim the line's head at the move entry (the reorder's own entry
    // must not intercept — this test owns the board watermark's
    // scope).
    let mut journal = h.journal.clone();
    journal.head = Some(move_entry);
    h.journal = journal;
    h.exec(&StateCommand::Undo)
        .expect("the move undo passes the board watermark");
    let restored = &h.disk.habits.habits[&habit];
    assert_eq!(
        restored.board, b1,
        "the restore proceeds despite the order churn"
    );
    assert_eq!(
        restored.clocks.board,
        ts(h.now),
        "the restore's own planner stamp"
    );
}

#[test]
fn undo_of_a_move_refuses_typed_when_source_board_deleted() {
    // DC-2: restoring onto a dead board would forge placement — the
    // inverse's synthesized `UpdateHabit` hits the planner's live-board
    // guard and the undo surfaces the typed refusal, nothing applied.
    let mut h = Harness::new();
    let (habit, b1, b2) = habit_on_first_of_two_boards(&mut h);
    h.exec(&StateCommand::UpdateHabit {
        habit,
        changes: board_move(b2),
    })
    .expect("moved");
    let move_entry = h.journal.entries.last().unwrap().id;
    h.exec(&StateCommand::DeleteBoard { board: b1 })
        .expect("source board deleted (no habit cascade — the habit rides)");
    assert!(h.disk.habits.habits[&habit].is_live());
    // Aim the line's head at the move entry (the delete's own entry
    // must not intercept — this test owns the move inverse's guard).
    let mut journal = h.journal.clone();
    journal.head = Some(move_entry);
    let err = plan_undo(
        &h.app(),
        &h.outbox,
        &journal,
        UndoScope::Global,
        &h.ids,
        &crate::reminders::ReminderDefaults::default(),
        Harness::day(),
        ts(h.now + 60),
        None,
    )
    .expect_err("refused");
    assert!(matches!(err, CommandError::HabitBoardNotLive { .. }));
    assert_eq!(
        h.disk.habits.habits[&habit].board, b2,
        "nothing applied by the refused undo"
    );
}

#[test]
fn habit_reorder_undo_restores_the_section() {
    // The reorder inverse class (chunk A1 D1, #1198): the section's
    // pre-move orders (every touched row) restore as one journaled
    // inverse step — a single-row pre-image cannot express it.
    let mut h = Harness::new();
    let board = h.board();
    let mut ids = Vec::new();
    for k in 0..3 {
        let created = h
            .exec(&StateCommand::CreateHabit {
                board,
                title: format!("habit {k}"),
                target: habit_target(),
            })
            .expect("created");
        match created {
            CommandOutcome::HabitCreated(id) => ids.push(id),
            other => panic!("expected HabitCreated, got {other:?}"),
        }
    }
    let seq = |h: &Harness| -> Vec<crate::ids::HabitId> {
        let mut rows: Vec<(i64, crate::ids::HabitId)> = h
            .disk
            .habits
            .habits
            .values()
            .filter(|habit| !habit.deleted)
            .map(|habit| (habit.order, habit.id))
            .collect();
        rows.sort();
        rows.into_iter().map(|(_, id)| id).collect()
    };
    let pre = seq(&h);
    h.exec(&StateCommand::HabitReorder {
        habit: ids[2],
        target: 0,
    })
    .expect("moved");
    assert_eq!(seq(&h), vec![ids[2], ids[0], ids[1]]);
    h.exec(&StateCommand::Undo).expect("undone");
    assert_eq!(seq(&h), pre, "the section's pre-move sequence restored");
    h.exec(&StateCommand::Redo {
        consent: RedoConsent::None,
    })
    .expect("redone");
    assert_eq!(seq(&h), vec![ids[2], ids[0], ids[1]]);
}

#[test]
fn adjust_habit_log_round_trips() {
    let mut h = Harness::new();
    let board = h.board();
    // DELIBERATE DELTA (2026-11-27, #1519): the audited target sits at
    // the quota — an over-quota audited count is not expressible as
    // derived facts (the attribution rule repairs the synthesized
    // events into an unmet predecessor; the recorded grammar limit).
    let habit = {
        match h
            .exec(&StateCommand::CreateHabit {
                board,
                title: "habit".into(),
                target: crate::habit::HabitTarget::PerDay(
                    crate::habit::NonZeroCount::new(5).expect("valid quota"),
                ),
            })
            .expect("created")
        {
            CommandOutcome::HabitCreated(id) => id,
            other => panic!("expected HabitCreated, got {other:?}"),
        }
    };
    // Seed the window row (1) — the seeding verbs are excluded arms;
    // they only lay the state the adjust under test edits. The
    // chunk-5 C6 oracle: the derived count (the mirror rows are gone).
    h.exec(&StateCommand::LogHabit { habit })
        .expect("seeded count 1");
    let key = crate::habit::HabitLogKey {
        habit,
        window: crate::habit::WindowStart::of_period(
            crate::habit::PeriodKind::Day,
            Harness::day().today(ts(1_000_060)),
        ),
    };
    assert_eq!(derived_count(&h.disk, habit, key.window), 1);
    h.exec(&StateCommand::AdjustHabitLog {
        habit,
        window: key.window,
        count: 5,
    })
    .expect("adjusted");
    assert_eq!(derived_count(&h.disk, habit, key.window), 5);
    h.exec(&StateCommand::Undo).expect("undone");
    assert_eq!(
        derived_count(&h.disk, habit, key.window),
        1,
        "the pre count restored"
    );
    h.exec(&StateCommand::Redo {
        consent: RedoConsent::None,
    })
    .expect("redone");
    assert_eq!(derived_count(&h.disk, habit, key.window), 5);
}

#[test]
fn log_time_undo_after_task_delete_still_deletes_the_entry() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    h.exec(&StateCommand::LogTime {
        task,
        start: ts(400),
        end: ts(500),
        kind: crate::tracking::TimeEntryKind::Work,
    })
    .expect("logged");
    let entry_id = *h.disk.tracking.entries.keys().next().expect("entry");
    h.exec(&StateCommand::DeleteTask { id: task })
        .expect("task deleted");
    // The delete's undo pops first (resurrect), then the log-time undo
    // proceeds: entry-only resolution (R-10) — a deleted task never
    // blocks history editing.
    h.exec(&StateCommand::Undo).expect("the delete undoes");
    h.exec(&StateCommand::Undo).expect("the log time undoes");
    assert!(
        !h.disk.tracking.entries.contains_key(&entry_id),
        "the entry deleted despite the task's tombstone history"
    );
}

#[test]
fn create_habit_undo_after_log_keeps_the_log() {
    let mut h = Harness::new();
    let board = h.board();
    let habit = {
        match h
            .exec(&StateCommand::CreateHabit {
                board,
                title: "habit".into(),
                target: habit_target(),
            })
            .expect("created")
        {
            CommandOutcome::HabitCreated(id) => id,
            other => panic!("expected HabitCreated, got {other:?}"),
        }
    };
    h.exec(&StateCommand::LogHabit { habit })
        .expect("logged (excluded arm — the fact lands)");
    assert_eq!(h.disk.habits.events.len(), 1);
    // Park the head on the create entry — the line state a v2 branch
    // picker could produce (the tree is queryable, D-U4; the fixture
    // seam the occupancy test uses too).
    let create_entry = h
        .journal
        .entries
        .iter()
        .find(|entry| matches!(entry.command, StateCommand::CreateHabit { .. }))
        .unwrap()
        .id;
    apply_actions(
        &mut h.disk,
        &[PersistenceAction::MoveJournalHead(Some(create_entry))],
    );
    h.sync();
    h.exec(&StateCommand::Undo).expect("the create undoes");
    // D26's successor: no occupancy guard — the event facts outlive
    // the tombstone.
    assert!(h.disk.habits.habits[&habit].deleted);
    assert_eq!(
        h.disk.habits.events.len(),
        1,
        "the completion survives the create-undo untouched"
    );
}

// ---- the record-time dynamic refusals (§7) ------------------------------

#[test]
fn a_closing_adjust_journals_pre_images_for_the_verbatim_inverse() {
    // The D23 close-end fence is RETIRED (chunk 2, D-e9/D-e12; ADR 0017
    // amended): a closing adjust journals its PreImages like any other
    // adjust, and the undo restores the open row verbatim (the
    // end-to-end pin is `us4_s3_undo_of_a_closing_adjust_restores_the_open_row`).
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    h.exec(&StateCommand::StartTracking {
        task,
        kind: crate::tracking::TimeEntryKind::Work,
    })
    .expect("started");
    let entry_id = h
        .disk
        .tracking
        .entries
        .values()
        .find(|entry| entry.end.is_none())
        .expect("open entry")
        .id;
    let closing_end = ts(h.now + 60);
    h.exec(&StateCommand::AdjustTimeEntry {
        id: entry_id,
        start: None,
        end: Some(closing_end),
        kind: None,
    })
    .expect("accepted (the adjust itself is legal)");
    let entry = h.journal.entries.last().unwrap();
    assert!(
        matches!(entry.facts, UndoFacts::PreImages { .. }),
        "the closing adjust journals its pre-images (the fence is gone)"
    );
    assert!(
        h.disk.tracking.entries[&entry_id].end.is_some(),
        "the closed end stands"
    );
}

#[test]
fn an_absent_window_adjust_journals_not_undoable() {
    let mut h = Harness::new();
    let board = h.board();
    let habit = {
        match h
            .exec(&StateCommand::CreateHabit {
                board,
                title: "habit".into(),
                target: habit_target(),
            })
            .expect("created")
        {
            CommandOutcome::HabitCreated(id) => id,
            other => panic!("expected HabitCreated, got {other:?}"),
        }
    };
    let absent = crate::habit::WindowStart::of_period(
        crate::habit::PeriodKind::Day,
        chrono::NaiveDate::from_ymd_opt(2026, 10, 26).unwrap(),
    );
    h.exec(&StateCommand::AdjustHabitLog {
        habit,
        window: absent,
        count: 3,
    })
    .expect("accepted (the backfill itself is legal)");
    // DELIBERATE DELTA (2026-11-27, #1519): the D24 fence is DELETED —
    // the absent window journals an EMPTY event snapshot, and the
    // inverse restores emptiness exactly (the fence's successor law).
    let entry = h.journal.entries.last().unwrap();
    let UndoFacts::PreImages { images, .. } = &entry.facts else {
        panic!("the absent-window adjust journals PreImages");
    };
    assert!(
        images.iter().any(
            |image| matches!(image, PreImage::HabitEventWindow { events, .. } if events.is_empty())
        ),
        "the empty pre snapshot rides the entry"
    );
    h.exec(&StateCommand::Undo)
        .expect("the absent-window adjust undoes — emptiness restores exactly");
    let tombstoned = h
        .disk
        .habits
        .events
        .values()
        .filter(|event| event.deleted.is_some())
        .count();
    assert!(
        tombstoned > 0,
        "every synthesized fact is a tombstone again"
    );
}

#[test]
fn a_seam_addressed_update_journals_and_restores_the_whole_edit() {
    let mut h = Harness::new();
    let board = h.board();
    let habit = {
        match h
            .exec(&StateCommand::CreateHabit {
                board,
                title: "habit".into(),
                target: habit_target(),
            })
            .expect("created")
        {
            CommandOutcome::HabitCreated(id) => id,
            other => panic!("expected HabitCreated, got {other:?}"),
        }
    };
    // DELIBERATE DELTA (2026-11-27, #1519): the D25 seam fence is
    // DELETED — windows are derived, there is no clock slot to
    // watermark against anymore, so a seam-addressed edit journals the
    // ordinary `PreImage::Habit` row pre-image and inverts exactly
    // like any other edit leg.
    h.exec(&StateCommand::UpdateHabit {
        habit,
        changes: crate::messages::HabitChanges {
            title: Some("renamed".into()),
            continued_from: Some(Some(crate::ids::SeriesId::from_uuid(
                uuid::Uuid::from_u128(0x5e),
            ))),
            ..Default::default()
        },
    })
    .expect("accepted");
    let entry = h.journal.entries.last().unwrap();
    let UndoFacts::PreImages { images, .. } = &entry.facts else {
        panic!("the seam edit journals pre-images");
    };
    assert!(
        images
            .iter()
            .any(|image| matches!(image, PreImage::Habit { .. })),
        "the ordinary habit row pre-image covers the seam leg"
    );
    h.exec(&StateCommand::Undo).expect("the seam edit undoes");
    assert_eq!(
        h.disk.habits.habits[&habit].title, "habit",
        "the rename restored"
    );
    assert!(
        h.disk.habits.habits[&habit].continued_from.is_none(),
        "the seam leg restored with the rest"
    );
}

// ---- the watermark refusals over the new scopes (§11.4) -----------------

#[test]
fn a_created_habit_edited_since_refuses_the_undo_field_named() {
    let mut h = Harness::new();
    let board = h.board();
    let habit = {
        match h
            .exec(&StateCommand::CreateHabit {
                board,
                title: "habit".into(),
                target: habit_target(),
            })
            .expect("created")
        {
            CommandOutcome::HabitCreated(id) => id,
            other => panic!("expected HabitCreated, got {other:?}"),
        }
    };
    h.exec(&StateCommand::UpdateHabit {
        habit,
        changes: crate::messages::HabitChanges {
            title: Some("renamed".into()),
            ..Default::default()
        },
    })
    .expect("edited");
    // The first undo pops the edit (restoring the title with a fresh
    // clock — the create entry's recorded mint stamps have diverged).
    h.exec(&StateCommand::Undo).expect("the edit undoes");
    let err = h.exec(&StateCommand::Undo).expect_err("refused");
    assert!(matches!(
        err,
        CommandError::TargetNoLongerInvertible {
            field: UndoField::Title,
            ..
        }
    ));
    assert!(
        h.disk.habits.habits[&habit].is_live(),
        "state untouched by the refusal"
    );
}

#[test]
fn a_logged_entry_adjusted_since_refuses_the_log_time_undo() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    h.exec(&StateCommand::LogTime {
        task,
        start: ts(400),
        end: ts(500),
        kind: crate::tracking::TimeEntryKind::Work,
    })
    .expect("logged");
    let entry_id = *h.disk.tracking.entries.keys().next().expect("entry");
    h.exec(&StateCommand::AdjustTimeEntry {
        id: entry_id,
        start: None,
        end: Some(ts(560)),
        kind: None,
    })
    .expect("adjusted");
    h.exec(&StateCommand::Undo).expect("the adjust undoes");
    let err = h.exec(&StateCommand::Undo).expect_err("refused");
    assert!(matches!(
        err,
        CommandError::TargetNoLongerInvertible {
            field: UndoField::UpdatedAt,
            ..
        }
    ));
}

#[test]
fn consecutive_adjust_undos_restore_exactly_in_the_event_grammar() {
    // DELIBERATE DELTA (2026-11-27, #1519): the legacy row-clock guard
    // refused the older adjust's undo (its own restore re-stamped the
    // compared row — the burst-undo deadlock the stage-1 plan's R5
    // names). The snapshot grammar's inverse tombstones/restores
    // *different* facts than the compared snapshot, so consecutive
    // same-window pops are exact and refuse nothing; an interleaved
    // write still refuses (pinned by
    // `an_interleaved_tombstone_refuses_the_older_log_undo`).
    let mut h = Harness::new();
    let board = h.board();
    let habit = {
        match h
            .exec(&StateCommand::CreateHabit {
                board,
                title: "habit".into(),
                target: habit_target(),
            })
            .expect("created")
        {
            CommandOutcome::HabitCreated(id) => id,
            other => panic!("expected HabitCreated, got {other:?}"),
        }
    };
    h.exec(&StateCommand::LogHabit { habit })
        .expect("seeded count 1");
    let key = crate::habit::HabitLogKey {
        habit,
        window: crate::habit::WindowStart::of_period(
            crate::habit::PeriodKind::Day,
            Harness::day().today(ts(1_000_060)),
        ),
    };
    h.exec(&StateCommand::AdjustHabitLog {
        habit,
        window: key.window,
        count: 5,
    })
    .expect("first adjust");
    h.exec(&StateCommand::AdjustHabitLog {
        habit,
        window: key.window,
        count: 7,
    })
    .expect("second adjust");
    h.exec(&StateCommand::Undo)
        .expect("the newest adjust undoes");
    h.exec(&StateCommand::Undo)
        .expect("the older adjust undoes too — exact, no deadlock");
    // Both adjusts' synthesized facts are tombstones again; exactly
    // the seed completion stays live.
    let live = h
        .disk
        .habits
        .events
        .values()
        .filter(|event| event.is_live())
        .count();
    assert_eq!(live, 1, "the seed completion is the one live fact");
    assert_eq!(
        derived_count(&h.disk, habit, key.window),
        1,
        "the window derives the seed count again"
    );
}

#[test]
fn a_same_window_burst_pops_one_event_per_undo() {
    // The snapshot grammar's burst-undo law (the stage-1 plan R5,
    // re-derived): consecutive same-window pops each tombstone a
    // DIFFERENT fact, so the guard — which no longer re-stamps the
    // compared row — cannot deadlock. A tombstoned sibling is not an
    // interleaved live write: it is exactly the state the older
    // entry's inverse must produce, so the pop succeeds.
    let mut h = Harness::new();
    let board = h.board();
    let habit = {
        match h
            .exec(&StateCommand::CreateHabit {
                board,
                title: "habit".into(),
                target: habit_target(),
            })
            .expect("created")
        {
            CommandOutcome::HabitCreated(id) => id,
            other => panic!("expected HabitCreated, got {other:?}"),
        }
    };
    h.exec(&StateCommand::LogHabit { habit })
        .expect("first log");
    h.exec(&StateCommand::LogHabit { habit })
        .expect("second log");
    h.exec(&StateCommand::Undo).expect("the newest log undoes");
    h.exec(&StateCommand::Undo)
        .expect("the older log undoes too");
    let live = h
        .disk
        .habits
        .events
        .values()
        .filter(|event| event.is_live())
        .count();
    assert_eq!(live, 0, "both burst facts tombstoned, one per pop");
}

#[test]
fn us3_s1_week_undo_tombstones_event_id() {
    // W-8/US-3 AC-1: a Week-kind log undone tombstones exactly the
    // receipt's minted id; the derived count AND the day attribution
    // drop it — the #1341 phantom-cell class pinned dead at the
    // engine layer.
    let mut h = Harness::new();
    let board = h.board();
    let habit = {
        match h
            .exec(&StateCommand::CreateHabit {
                board,
                title: "week".into(),
                target: crate::habit::HabitTarget::PerWeek(
                    crate::habit::NonZeroCount::new(1).expect("valid quota"),
                ),
            })
            .expect("created")
        {
            CommandOutcome::HabitCreated(id) => id,
            other => panic!("expected HabitCreated, got {other:?}"),
        }
    };
    let CommandOutcome::HabitLogged { event, .. } =
        h.exec(&StateCommand::LogHabit { habit }).expect("logged")
    else {
        panic!("expected HabitLogged");
    };
    let minted = event.expect("the receipt names the minted event");
    let day = Harness::day();
    let row = h.disk.habits.habits[&habit].clone();
    let before_days =
        crate::habit_event::derive_day_counts(&row, h.disk.habits.events.values(), day);
    assert_eq!(before_days.values().sum::<u32>(), 1);
    h.exec(&StateCommand::Undo).expect("undone");
    let tombstoned = h
        .disk
        .habits
        .events
        .values()
        .filter(|event| event.deleted.is_some())
        .count();
    assert_eq!(tombstoned, 1, "exactly the minted id tombstoned");
    assert!(h.disk.habits.events[&minted].deleted.is_some());
    let row = h.disk.habits.habits[&habit].clone();
    let after_days =
        crate::habit_event::derive_day_counts(&row, h.disk.habits.events.values(), day);
    assert_eq!(
        after_days.values().sum::<u32>(),
        0,
        "the day attribution dropped the undone completion"
    );
}

#[test]
fn us2_s2_adjust_preimage_restores_exactly() {
    // W-5/US-2 S2: undo of an adjust restores the exact pre
    // tombstone-state set — the synthesized completions tombstone and
    // the pre-existing tombstone un-tombstones (the second undo pops
    // the tombstone the first adjust wrote).
    let mut h = Harness::new();
    let board = h.board();
    let habit = {
        match h
            .exec(&StateCommand::CreateHabit {
                board,
                title: "habit".into(),
                target: crate::habit::HabitTarget::PerDay(
                    crate::habit::NonZeroCount::new(3).expect("valid quota"),
                ),
            })
            .expect("created")
        {
            CommandOutcome::HabitCreated(id) => id,
            other => panic!("expected HabitCreated, got {other:?}"),
        }
    };
    h.exec(&StateCommand::LogHabit { habit }).expect("log one");
    h.exec(&StateCommand::LogHabit { habit }).expect("log two");
    let window = crate::habit::WindowStart::of_period(
        crate::habit::PeriodKind::Day,
        Harness::day().today(ts(1_000_060)),
    );
    h.exec(&StateCommand::AdjustHabitLog {
        habit,
        window,
        count: 1,
    })
    .expect("audited down to one");
    h.exec(&StateCommand::AdjustHabitLog {
        habit,
        window,
        count: 3,
    })
    .expect("audited up to three");
    h.exec(&StateCommand::Undo).expect("the up-adjust undoes");
    // Exact pre state: one live completion, the down-adjust's
    // tombstone standing, the synthesized pair gone.
    let live = h
        .disk
        .habits
        .events
        .values()
        .filter(|event| event.is_live())
        .count();
    let tombstoned = h
        .disk
        .habits
        .events
        .values()
        .filter(|event| event.deleted.is_some())
        .count();
    assert_eq!(live, 1);
    assert_eq!(
        tombstoned, 3,
        "the pre tombstone stands; both synthesized mints are tombstones again"
    );
    h.exec(&StateCommand::Undo).expect("the down-adjust undoes");
    let tombstoned = h
        .disk
        .habits
        .events
        .values()
        .filter(|event| event.deleted.is_some())
        .count();
    assert_eq!(
        tombstoned, 2,
        "the un-tombstone restored the pre fact; the synthesized pair stays tombstoned"
    );
    let row = h.disk.habits.habits[&habit].clone();
    let day = Harness::day();
    assert_eq!(
        crate::habit_event::derive_window_counts(&row, h.disk.habits.events.values(), day)
            .values()
            .sum::<u32>(),
        2,
        "both completions derive again"
    );
}

#[test]
fn undo_of_a_displacing_adjust_restores_exactly() {
    // The displacement law: a downward adjust's tombstone can
    // RE-ATTRIBUTE a grace-repaired completion into the addressed
    // window (the attribution rule's repair arm), so the reconcile's
    // mirror rows span two windows. The journaled snapshot must stay
    // bound to the ADDRESSED window (named by the command, never the
    // batch's first mirror row) and cover the displaced member — the
    // undo restores exactly: it never tombstones a pre-existing fact,
    // never silently consumes the entry as a no-op.
    let mut h = Harness::new();
    let board = h.board();
    let habit = {
        match h
            .exec(&StateCommand::CreateHabit {
                board,
                title: "habit".into(),
                target: crate::habit::HabitTarget::PerDay(
                    crate::habit::NonZeroCount::new(3).expect("valid quota"),
                ),
            })
            .expect("created")
        {
            CommandOutcome::HabitCreated(id) => id,
            other => panic!("expected HabitCreated, got {other:?}"),
        }
    };
    for _ in 0..4 {
        h.exec(&StateCommand::LogHabit { habit }).expect("logged");
    }
    let day = Harness::day();
    let today =
        crate::habit::WindowStart::of_period(crate::habit::PeriodKind::Day, day.today(ts(h.now)));
    let row = h.disk.habits.habits[&habit].clone();
    let counts = crate::habit_event::derive_window_counts(&row, h.disk.habits.events.values(), day);
    assert_eq!(counts.get(&today), Some(&3), "three completions today");
    assert_eq!(
        counts.values().sum::<u32>(),
        4,
        "the fourth completion repaired into yesterday (the attribution rule)"
    );
    h.exec(&StateCommand::AdjustHabitLog {
        habit,
        window: today,
        count: 2,
    })
    .expect("audited down to two");
    // The #1549 limit's mirror case (same ruling, derived truth wins):
    // the tombstone un-quota'd the natural window, so the repaired
    // sibling re-attributes INTO it — the window derives 3 against the
    // audited target of 2 (the arm comment documents the limit).
    let row = h.disk.habits.habits[&habit].clone();
    let counts = crate::habit_event::derive_window_counts(&row, h.disk.habits.events.values(), day);
    assert_eq!(
        counts.get(&today),
        Some(&3),
        "the derived truth overshoots the audited target (documented grammar limit)"
    );
    h.exec(&StateCommand::Undo)
        .expect("the displacing adjust undoes");
    assert!(
        h.disk
            .habits
            .events
            .values()
            .all(crate::habit_event::HabitEvent::is_live),
        "every fact restored live — the tombstone undone, nothing extra tombstoned"
    );
    let row = h.disk.habits.habits[&habit].clone();
    let counts = crate::habit_event::derive_window_counts(&row, h.disk.habits.events.values(), day);
    assert_eq!(counts.get(&today), Some(&3), "today's count restored");
    assert_eq!(
        counts.values().sum::<u32>(),
        4,
        "all four completions derive again"
    );
}

// ---- the synthesis catalogue -------------------------------------------

#[test]
fn undo_of_create_retracts_delete_class_ops_and_moves_the_head() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    let outbox_before = h.outbox.clone();
    // The head (the entry being undone) and its op list, captured
    // before the undo pops it.
    let undone_entry = h.journal.entries.last().unwrap().clone();
    let plan = h.exec_plan(&StateCommand::Undo).expect("undo planned");
    // Typed receipt names the undone entry (the CreateTask node).
    assert!(
        matches!(plan.outcome, CommandOutcome::Undone { .. }),
        "got {:?}",
        plan.outcome
    );
    // Retraction: every entry op is failed, zero fresh enqueues.
    let fails: Vec<_> = plan
        .actions
        .iter()
        .filter_map(|action| match action {
            PersistenceAction::FailOp(op) => Some(*op),
            _ => None,
        })
        .collect();
    assert_eq!(fails, undone_entry.ops);
    assert!(
        !plan
            .actions
            .iter()
            .any(|action| matches!(action, PersistenceAction::EnqueueOp(_))),
        "a retraction enqueues nothing"
    );
    // The task is tombstoned locally; the outbox op is gone.
    assert!(h.disk.tasks[&task].deleted);
    assert_eq!(h.disk.outbox.len(), outbox_before.len() - 1);
    // The head moved without a new node.
    assert_eq!(h.journal.head, undone_entry.parent);
    assert_eq!(h.journal.entries.len(), 3);
}

#[test]
fn undo_of_update_restores_pre_image_values_with_fresh_clocks() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    let pre_clocks = h.disk.tasks[&task].clocks;
    let remote_seen_before = h.disk.tasks[&task].remote_seen;
    h.exec(&StateCommand::UpdateTask {
        id: task,
        changes: crate::messages::TaskChanges {
            title: Some("renamed".into()),
            ..Default::default()
        },
    })
    .expect("updated");
    h.exec(&StateCommand::Undo).expect("undone");
    let after = &h.disk.tasks[&task];
    assert_eq!(after.title, "t");
    // Fresh write clock on the restored field only.
    assert_eq!(after.clocks.title, ts(h.now));
    assert_eq!(after.clocks.description, pre_clocks.description);
    // Observation machinery never rewound (D-U3): remote_seen is
    // byte-identical through plan→undo (both leave it alone).
    assert_eq!(after.remote_seen, remote_seen_before);
}

#[test]
fn a_covered_field_edit_refuses_the_undo_typed() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    h.exec(&StateCommand::UpdateTask {
        id: task,
        changes: crate::messages::TaskChanges {
            title: Some("first".into()),
            ..Default::default()
        },
    })
    .expect("updated");
    // A later write on the covered field (title).
    h.exec(&StateCommand::UpdateTask {
        id: task,
        changes: crate::messages::TaskChanges {
            title: Some("second".into()),
            ..Default::default()
        },
    })
    .expect("updated again");
    // The first undo pops the newest edit off the head (it wrote
    // last — its own stamps still stand).
    h.exec(&StateCommand::Undo).expect("the newest edit undoes");
    // Now the first edit's recorded title stamp has diverged (the
    // undo-restored value carries a fresh clock): refuse.
    let err = h.exec(&StateCommand::Undo).expect_err("refused");
    assert!(matches!(
        err,
        CommandError::TargetNoLongerInvertible {
            field: UndoField::Title,
            ..
        }
    ));
    assert_eq!(h.disk.tasks[&task].title, "first", "state untouched");
}

#[test]
fn an_uncovered_field_edit_does_not_refuse_the_done_undo() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    h.exec(&StateCommand::SetTaskDone {
        id: task,
        done: true,
    })
    .expect("done");
    // An unrelated touch after the completion: a description edit —
    // outside the done-undo's checked scope (the `done` clock only).
    h.exec(&StateCommand::UpdateTask {
        id: task,
        changes: crate::messages::TaskChanges {
            description: Some("touched".into()),
            ..Default::default()
        },
    })
    .expect("touched");
    // The interposed edit pops first; the done-undo then proceeds.
    h.exec(&StateCommand::Undo).expect("the edit undoes");
    h.exec(&StateCommand::Undo).expect("undo proceeds");
    assert_eq!(h.disk.tasks[&task].done, None, "the flag restored");
    assert_eq!(
        h.disk.tasks[&task].description, "",
        "the description edit was undone too"
    );
}

#[test]
fn undo_of_set_done_reopens_but_one_way_facts_stay() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    h.exec(&StateCommand::SetTaskDone {
        id: task,
        done: true,
    })
    .expect("done");
    h.exec(&StateCommand::Undo).expect("undone");
    let after = &h.disk.tasks[&task];
    assert_eq!(after.done, None, "the completion flag restored");
    assert_eq!(after.clocks.done, ts(h.now), "fresh done clock");
    // D9: the undo never rewinds observation machinery — and the
    // watermark's `done`-only scope means the undo proceeds.
}

#[test]
fn undo_of_move_restores_stack_and_order() {
    let mut h = Harness::new();
    let board = h.board();
    let stack_a = h.stack(board);
    let stack_b = h.stack(board);
    let task = h.task(stack_a, "t");
    h.exec(&StateCommand::MoveTask {
        id: task,
        stack: stack_b,
        order: 5,
    })
    .expect("moved");
    h.exec(&StateCommand::Undo).expect("undone");
    let after = &h.disk.tasks[&task];
    assert_eq!((after.stack, after.order), (stack_a, 1));
    assert_eq!(after.clocks.position, ts(h.now));
}

#[test]
fn undo_of_task_compact_move_restores_the_pre_move_sequence() {
    // US-14 (#1031) / B3 (2026-11-24, #1247): the compact-move pair
    // and the same-stack reorder verb share the multi-row
    // `InverseClass::TaskReorder` — the swap-expressing move changes
    // two rows' orders, which the single-pre-image `MoveTask` class
    // cannot express. The undo batch restores every touched row's
    // pre-move order; the canonical sequence equals the pre-move
    // sequence (the D-4 requirement pin).
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let _below = h.task(stack, "below");
    let subject = h.task(stack, "subject");
    let canonical = |h: &Harness| {
        let mut rows: Vec<_> = h.disk.tasks.values().map(|t| (t.order, t.id)).collect();
        rows.sort();
        rows
    };
    let before = canonical(&h);
    let subject_pre_clock = h.disk.tasks[&subject].clocks.position;
    h.exec(&StateCommand::TaskMoveUp { id: subject })
        .expect("moved up");
    assert_ne!(canonical(&h), before, "the dense adjacent stroke swapped");
    h.exec(&StateCommand::Undo).expect("undone");
    assert_eq!(
        canonical(&h),
        before,
        "the pre-move canonical sequence restored"
    );
    // The mover re-stamped fresh at the undo (the batch's `MoveTask`
    // payload writes its own position clock) — asserted structurally,
    // never against the wall clock.
    assert_ne!(
        h.disk.tasks[&subject].clocks.position, subject_pre_clock,
        "the mover re-stamped at the undo"
    );
}

#[test]
fn undo_of_task_reorder_restores_the_whole_stack() {
    // B3 (2026-11-24, #1247): a long-distance `TaskReorder` renumbers
    // up to the whole stack; its undo restores the whole pre-move
    // sequence as one batch of `MoveTask` rows (per-row order
    // watermarks — a diverged row refuses the whole batch).
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let a = h.task(stack, "a");
    let b = h.task(stack, "b");
    let c = h.task(stack, "c");
    let canonical = |h: &Harness| -> Vec<_> {
        let mut rows: Vec<(i64, _)> = h.disk.tasks.values().map(|t| (t.order, t.id)).collect();
        rows.sort();
        rows.into_iter().map(|(_, id)| id).collect()
    };
    let before = canonical(&h);
    assert_eq!(before, vec![a, b, c]);
    h.exec(&StateCommand::TaskReorder { id: c, target: 0 })
        .expect("reordered");
    assert_eq!(canonical(&h), vec![c, a, b]);
    h.exec(&StateCommand::Undo).expect("undone");
    assert_eq!(
        canonical(&h),
        before,
        "the whole stack's pre-move sequence restored"
    );
    // Two stacked reorders, the newest undone first (its own stamps
    // still stand): the older entry's recorded post-write stamps have
    // diverged on the re-restored rows, so the second undo refuses
    // the whole batch typed — never a partial restore (the per-row
    // watermark law, the `HabitReorder` precedent carried verbatim).
    h.exec(&StateCommand::TaskReorder { id: c, target: 0 })
        .expect("reordered");
    assert_eq!(canonical(&h), vec![c, a, b]);
    h.exec(&StateCommand::TaskReorder { id: c, target: 3 })
        .expect("reordered back");
    assert_eq!(canonical(&h), vec![a, b, c]);
    h.exec(&StateCommand::Undo)
        .expect("the newest reorder undoes");
    assert_eq!(canonical(&h), vec![c, a, b]);
    let refused = h.exec(&StateCommand::Undo);
    assert!(
        matches!(refused, Err(CommandError::TargetNoLongerInvertible { .. })),
        "a diverged row refuses the whole batch"
    );
    assert_eq!(canonical(&h), vec![c, a, b], "no partial restore landed");
}

#[test]
fn us73_s1_move_tasks_to_gap_undo_restores_the_pre_move_arrangement() {
    // Ruling 39a (2026-12-03, #1695 + #1355): the unified mint rides
    // the reorder inverse class — one undo restores every touched
    // row's (stack, order): the cross-stack mover AND the target
    // stack's renumbered neighbours (the source stack's remaining rows
    // are untouched — sparse orders are the canonical sort's input,
    // never renumbered across stacks), each guarded by its position
    // watermark. The restore leg and the refusal leg need separate
    // journal lines (an undo followed by a new edit forks the line),
    // so each runs on its own fixture.
    let canonical = |h: &Harness| -> Vec<_> {
        let mut rows: Vec<(crate::ids::StackId, i64, _)> = h
            .disk
            .tasks
            .values()
            .map(|t| (t.stack, t.order, t.id))
            .collect();
        rows.sort();
        rows.into_iter().map(|(stack, _, id)| (stack, id)).collect()
    };
    // The restore leg: move → undo restores the whole arrangement.
    let mut h = Harness::new();
    let board = h.board();
    let stack_a = h.stack(board);
    let stack_b = h.stack(board);
    let a = h.task(stack_a, "a");
    let b = h.task(stack_a, "b");
    let c = h.task(stack_b, "c");
    let before = canonical(&h);
    h.exec(&StateCommand::MoveTasksToGap {
        tasks: vec![b],
        stack: stack_b,
        gap: 0,
    })
    .expect("moved");
    assert_eq!(
        canonical(&h),
        vec![(stack_a, a), (stack_b, b), (stack_b, c)],
        "the mover joined stack b's top; the target stack renumbered dense"
    );
    h.exec(&StateCommand::Undo).expect("undone");
    assert_eq!(
        canonical(&h),
        before,
        "every touched row's (stack, order) restored in one step"
    );

    // The refusal leg (its own line): an interleaved position-stamping
    // write on a watermarked row (the mover — the aim's untouched rows
    // carry no pre-image) diverges the entry's recorded stamps once
    // its own undo consumed the head — the move's undo then refuses
    // typed, never a partial restore.
    let mut h = Harness::new();
    let board = h.board();
    let stack_a = h.stack(board);
    let stack_b = h.stack(board);
    let b = h.task(stack_a, "b");
    h.task(stack_b, "c");
    let post_move = {
        h.exec(&StateCommand::MoveTasksToGap {
            tasks: vec![b],
            stack: stack_b,
            gap: 0,
        })
        .expect("moved");
        canonical(&h)
    };
    h.exec(&StateCommand::MoveTask {
        id: b,
        stack: stack_a,
        order: 5,
    })
    .expect("interleaved write");
    h.exec(&StateCommand::Undo)
        .expect("the interleaved write undoes first");
    let refused = h.exec(&StateCommand::Undo);
    assert!(
        matches!(refused, Err(CommandError::TargetNoLongerInvertible { .. })),
        "the interleaved write refuses the move's undo"
    );
    assert_eq!(
        canonical(&h),
        post_move,
        "the refusal landed no partial restore"
    );
}

#[test]
fn move_tasks_to_gap_redo_replays_the_same_aim() {
    // Redo determinism (US-73/AC-3): the resolution is a pure function
    // of apply-time state, so redo re-applies the same splice — the
    // post sequence again.
    let mut h = Harness::new();
    let board = h.board();
    let stack_a = h.stack(board);
    let stack_b = h.stack(board);
    let a = h.task(stack_a, "a");
    let b = h.task(stack_a, "b");
    let c = h.task(stack_b, "c");
    let canonical = |h: &Harness| -> Vec<_> {
        let mut rows: Vec<(crate::ids::StackId, i64, _)> = h
            .disk
            .tasks
            .values()
            .map(|t| (t.stack, t.order, t.id))
            .collect();
        rows.sort();
        rows.into_iter().map(|(stack, _, id)| (stack, id)).collect()
    };
    h.exec(&StateCommand::MoveTasksToGap {
        tasks: vec![b],
        stack: stack_b,
        gap: 0,
    })
    .expect("moved");
    let post = canonical(&h);
    assert_eq!(post, vec![(stack_a, a), (stack_b, b), (stack_b, c)]);
    h.exec(&StateCommand::Undo).expect("undone");
    h.exec(&StateCommand::Redo {
        consent: RedoConsent::None,
    })
    .expect("redone");
    assert_eq!(canonical(&h), post, "redo replays the same aim");
    let _ = c;
}

#[test]
fn move_tasks_to_gap_labels_the_head_entry() {
    // The journal entry exists with a label arm (presence, never the
    // phrase — the journeys-suite law): the head entry's command is
    // the move, the derived view projects a non-empty label.
    let mut h = Harness::new();
    let board = h.board();
    let stack_a = h.stack(board);
    let stack_b = h.stack(board);
    let b = h.task(stack_a, "b");
    h.task(stack_b, "c");
    h.exec(&StateCommand::MoveTasksToGap {
        tasks: vec![b],
        stack: stack_b,
        gap: 0,
    })
    .expect("moved");
    let head_id = h.journal.head.expect("the move journaled a head");
    let entry = h.journal.entry(head_id).expect("the head entry resolves");
    assert!(
        matches!(entry.command, StateCommand::MoveTasksToGap { .. }),
        "the head entry carries the move"
    );
    assert!(
        !crate::journal::command_label(&entry.command).is_empty(),
        "the arm carries a label"
    );
    let view = crate::journal::UndoView::derive(&h.journal);
    assert!(view.head_label.is_some(), "the head projects a label");
}

#[test]
fn undo_of_rename_stack_restores_the_title() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    h.exec(&StateCommand::RenameStack {
        id: stack,
        new_title: "renamed".into(),
    })
    .expect("renamed");
    h.exec(&StateCommand::Undo).expect("undone");
    assert_eq!(h.disk.stacks[&stack].title, "stack");
}

#[test]
fn undo_of_move_stack_restores_the_order() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    h.exec(&StateCommand::MoveStack {
        id: stack,
        order: 9,
    })
    .expect("moved");
    h.exec(&StateCommand::Undo).expect("undone");
    assert_eq!(h.disk.stacks[&stack].order, 1);
}

#[test]
fn undo_of_create_label_deletes_the_label() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    let label = h.label(board);
    // An assignment after the create must not block (memberships are
    // not entity destruction — §3 row 11).
    h.exec(&StateCommand::AssignLabel { task, label })
        .expect("assigned");
    h.exec(&StateCommand::Undo)
        .expect("undo of the assign first");
    h.exec(&StateCommand::Undo)
        .expect("undo of the create proceeds");
    assert!(h.disk.labels[&label].deleted);
}

#[test]
fn undo_of_update_label_restores_both_fields() {
    let mut h = Harness::new();
    let board = h.board();
    let label = h.label(board);
    h.exec(&StateCommand::UpdateLabel {
        id: label,
        changes: crate::messages::LabelChanges {
            title: Some("new".into()),
            color: Some(crate::entities::Color::new("ff0000")),
        },
    })
    .expect("updated");
    h.exec(&StateCommand::Undo).expect("undone");
    let after = &h.disk.labels[&label];
    assert_eq!(after.title, "label");
    assert_eq!(after.color.as_str(), "00ff00");
}

#[test]
fn undo_of_unassign_reassigns_and_of_assign_unassigns() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    let label = h.label(board);
    // Unassign of an absent pair is the accepted no-op (terminal
    // repeat) — nothing journaled.
    let outcome = h
        .exec(&StateCommand::UnassignLabel { task, label })
        .expect("accepted");
    assert_eq!(outcome, CommandOutcome::NoOp);
    h.exec(&StateCommand::AssignLabel { task, label })
        .expect("assigned");
    h.exec(&StateCommand::Undo).expect("undone");
    assert!(matches!(
        h.disk.tasks[&task].label_memberships.get(&label),
        Some(crate::entities::MembershipState::Removed { .. })
    ));
    // Redo the forward intent: assigned again (fresh stamp).
    h.exec(&StateCommand::Redo {
        consent: RedoConsent::None,
    })
    .expect("redone");
    assert!(matches!(
        h.disk.tasks[&task].label_memberships.get(&label),
        Some(crate::entities::MembershipState::Added { .. })
    ));
}

#[test]
fn undo_of_delete_resurrects_locally_when_never_pushed() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "pre-image");
    h.exec(&StateCommand::DeleteTask { id: task })
        .expect("deleted");
    h.exec(&StateCommand::Undo).expect("undone");
    let after = &h.disk.tasks[&task];
    assert!(!after.deleted);
    assert_eq!(after.title, "pre-image", "the pre-image values ride back");
    assert_eq!(after.clocks.deleted, ts(h.now), "fresh tombstone clock");
    // No new op: the server never knew. (The unbound delete cancelled
    // the task's pending create op; the resurrect mints none. The
    // stack's own create op legitimately stands.)
    assert!(
        !h.disk
            .outbox
            .iter()
            .any(|pending| crate::outbox::op_targets_task(&pending.op, task)),
        "no task op survives or re-posts"
    );
}

#[test]
fn undo_of_pushed_delete_reposts_as_a_create() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "bound");
    // Push-bound: adopt a remote ref (the echo adoption shape), clear
    // the outbox, flip the entry's pushed flag (the R-U9 boundary).
    {
        let mut bound = h.disk.tasks[&task].clone();
        bound.remote = Some(crate::ids::RemoteCardRef {
            board: crate::ids::RemoteBoardId::deck(7),
            stack: crate::ids::RemoteStackId::deck(8),
            card: crate::ids::RemoteCardId::deck(9),
        });
        h.disk.tasks.insert(task, bound);
        h.disk.outbox.clear();
        for entry in &mut h.disk.journal.entries {
            entry.pushed = true;
        }
        h.sync();
    }
    h.exec(&StateCommand::DeleteTask { id: task })
        .expect("deleted");
    // The delete push completes: the pending op lands, the entry flips
    // at the boundary (the R-U9 pass — simulated at the seam here).
    h.disk.outbox.clear();
    h.disk.journal.entries.last_mut().unwrap().pushed = true;
    h.sync();
    let outbox_before = h.disk.outbox.len();
    h.exec_plan(&StateCommand::Undo).expect("undone");
    let after = &h.disk.tasks[&task];
    assert!(!after.deleted);
    // A pushed delete undoes as a new edit: the re-POST create op.
    assert_eq!(h.disk.outbox.len(), outbox_before + 1);
    assert!(
        h.disk.outbox.iter().any(
            |pending| matches!(pending.op, crate::outbox::LocalOp::CreateTask(t) if t == task)
        ),
        "Deck undelete is re-POST"
    );
}

#[test]
fn undo_of_create_stack_refuses_when_occupied() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    // A live task in the created stack: a create after the stack (the
    // natural shape; every later task carries no pre-image stamps the
    // watermark could see — presence, not clocks).
    let _squat = h.task(stack, "squat");
    // Park the head back onto the stack-create entry — the line state a
    // v2 branch picker could produce (the tree is queryable, D-U4).
    let stack_entry = h
        .journal
        .entries
        .iter()
        .find(|entry| matches!(entry.command, StateCommand::CreateStack { .. }))
        .unwrap()
        .id;
    apply_actions(
        &mut h.disk,
        &[PersistenceAction::MoveJournalHead(Some(stack_entry))],
    );
    h.sync();
    let err = h.exec(&StateCommand::Undo);
    assert!(matches!(
        err,
        Err(CommandError::UndoTargetHasDependents { stack }) if stack == stack
    ));
}

#[test]
fn undo_of_create_stack_refuses_after_a_rename() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    h.exec(&StateCommand::RenameStack {
        id: stack,
        new_title: "renamed".into(),
    })
    .expect("renamed");
    // Undo the rename: the title value restores, but with a fresh stamp
    // — the create entry's recorded title stamp has since diverged.
    h.exec(&StateCommand::Undo).expect("the rename undoes");
    let err = h.exec(&StateCommand::Undo);
    assert!(matches!(
        err,
        Err(CommandError::TargetNoLongerInvertible { .. })
    ));
}

#[test]
fn not_undoable_heads_refuse_and_name_the_reason() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    // Reminder surface.
    h.exec(&StateCommand::SnoozeReminder {
        reminder: crate::reminders::ReminderRef::Default(task),
        occurrence: ts(500),
        postpone: chrono::TimeDelta::minutes(5),
    })
    .expect("snoozed");
    assert!(matches!(
        h.exec(&StateCommand::Undo),
        Err(CommandError::TargetNotUndoable(
            NotUndoableReason::ReminderSurface
        ))
    ));
    // The refusal must not move the head: undo the snooze refuses, the
    // prior entry stays reachable.
    // Tracking surface (StartTracking: structurally non-invertible per
    // ADR 0017; LogTime/CreateHabit joined the undoable catalogue in
    // #555 — the representatives moved with them, D30).
    h.exec(&StateCommand::StartTracking {
        task,
        kind: crate::tracking::TimeEntryKind::Work,
    })
    .expect("started");
    assert!(matches!(
        h.exec(&StateCommand::Undo),
        Err(CommandError::TargetNotUndoable(
            NotUndoableReason::TrackingSurface
        ))
    ));
    // Habit policy (DELIBERATE DELTA, 2026-11-27 #1519, amended
    // 2026-12-15 chunk 2 D-e10: the pause arm LEFT the fence — the
    // triple restores through RestoreHabitPause; the fence keeps
    // EXACTLY the convert composites, the seam verbs whose inverse is
    // unexpressible in the one-inverse-command synthesis).
    h.exec(&StateCommand::CreateHabit {
        board,
        title: "habit".into(),
        target: habit_target(),
    })
    .expect("created");
    let habit = *h.disk.habits.habits.keys().next().expect("habit row");
    h.exec(&StateCommand::PauseHabit {
        habit,
        pause: Some(planned_pause(
            chrono::NaiveDate::from_ymd_opt(2026, 12, 31).expect("valid date"),
        )),
    })
    .expect("the pause applies");
    // The pause undoes to the pre-pause posture (the reclassification
    // is pinned in full by undo_of_a_pause_restores_the_previous_posture).
    h.exec(&StateCommand::Undo).expect("the pause undoes");
    assert_eq!(h.disk.habits.habits[&habit].paused_until, None);
    assert_eq!(h.disk.habits.habits[&habit].pause_span, None);
    // (`DeleteStack` left the restore-class family in #356's D-1
    // reclassification; #901 moved `DeleteLabel`/`DeleteTimeEntry`/
    // `DeleteHabit` to `PreImages` too — their heads now undo through
    // the restore machinery, pinned by the restore-family tests. The
    // retired `RestoreClass` reason's decode path is pinned by
    // `a_retired_restore_class_reason_still_refuses_with_its_recorded_reason`.)
    // The habit create (the roster's last seed) is the line's head:
    // the pause's own undo moved the head back onto its parent — the
    // refusal walk leaves the line on the last undoable seed, one
    // entry behind the line's tip.
    assert_eq!(
        h.journal.head,
        h.journal.entries.last().unwrap().parent,
        "the walk lands on the pause's parent (the last seed)"
    );
}

#[test]
fn the_kind_switching_start_tracking_journals_the_tracking_surface() {
    // P-5 (#599): the same-task different-kind switch is an effectful
    // StartTracking — it journals one node classified
    // NotUndoable(TrackingSurface) exactly like every other mutating
    // tracking command (the old kind-blind arm returned a no-op that
    // journaled nothing, leaving the previous command as the head).
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    // The prior undoable command on the line: the create-task's
    // pre-images are head-worthy, so an undo *before* the switch
    // would target them.
    h.exec(&StateCommand::UpdateTask {
        id: task,
        changes: crate::messages::TaskChanges {
            title: Some("renamed".into()),
            ..Default::default()
        },
    })
    .expect("renamed");
    // Seed the open Work entry directly (the engine's apply shape).
    h.disk.tracking.entries.insert(
        crate::ids::TimeEntryId::from(uuid::Uuid::from_u128(7_001)),
        crate::tracking::TimeEntry {
            id: crate::ids::TimeEntryId::from(uuid::Uuid::from_u128(7_001)),
            task,
            task_title: "t".into(),
            start: ts(999_000),
            end: None,
            created_at: ts(999_000),
            updated_at: ts(999_000),
            kind: crate::tracking::TimeEntryKind::Work,
            by: None,
            start_stamp: None,
            end_stamp: None,
        },
    );
    h.sync();
    h.exec(&StateCommand::StartTracking {
        task,
        kind: crate::tracking::TimeEntryKind::Respite,
    })
    .expect("switched");
    // The head moved onto the switch node and names the tracking
    // surface.
    let head_id = h.journal.head.expect("the switch journaled a node");
    let head = h.journal.entry(head_id).expect("the head is on the line");
    assert!(matches!(
        &head.command,
        StateCommand::StartTracking {
            kind: crate::tracking::TimeEntryKind::Respite,
            ..
        }
    ));
    assert!(matches!(
        head.facts,
        UndoFacts::NotUndoable(NotUndoableReason::TrackingSurface)
    ));
    // Undo right after the switch refuses typed instead of undoing
    // the rename underneath.
    assert!(matches!(
        h.exec(&StateCommand::Undo),
        Err(CommandError::TargetNotUndoable(
            NotUndoableReason::TrackingSurface
        ))
    ));
}

// ---- line mechanics -----------------------------------------------------

#[test]
fn undo_moves_the_head_via_the_batch_and_redo_reapplies() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    h.exec(&StateCommand::UpdateTask {
        id: task,
        changes: crate::messages::TaskChanges {
            title: Some("renamed".into()),
            ..Default::default()
        },
    })
    .expect("updated");
    let plan = h.exec_plan(&StateCommand::Undo).expect("undo planned");
    assert!(
        plan.actions
            .iter()
            .any(|action| matches!(action, PersistenceAction::MoveJournalHead(_))),
        "the head move rides the undo batch (D4)"
    );
    assert_eq!(h.disk.tasks[&task].title, "t");
    h.exec(&StateCommand::Redo {
        consent: RedoConsent::None,
    })
    .expect("redone");
    assert_eq!(h.disk.tasks[&task].title, "renamed");
    assert_eq!(
        h.disk.tasks[&task].clocks.title,
        ts(h.now),
        "redo is a fresh edit"
    );
}

#[test]
fn nothing_to_undo_and_nothing_to_redo_on_the_empty_line_and_tip() {
    let mut h = Harness::new();
    assert!(matches!(
        h.exec(&StateCommand::Undo),
        Err(CommandError::NothingToUndo)
    ));
    assert!(matches!(
        h.exec(&StateCommand::Redo {
            consent: RedoConsent::None
        }),
        Err(CommandError::NothingToRedo)
    ));
    let board = h.board();
    let stack = h.stack(board);
    let _task = h.task(stack, "t");
    // At the tip: nothing to redo.
    assert!(matches!(
        h.exec(&StateCommand::Redo {
            consent: RedoConsent::None
        }),
        Err(CommandError::NothingToRedo)
    ));
}

#[test]
fn a_new_edit_after_undos_forks_and_the_old_redo_path_dies() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "one");
    h.exec(&StateCommand::UpdateTask {
        id: task,
        changes: crate::messages::TaskChanges {
            title: Some("two".into()),
            ..Default::default()
        },
    })
    .expect("updated");
    h.exec(&StateCommand::Undo).expect("undone");
    let retreat_head = h.journal.head.unwrap();
    h.exec(&StateCommand::UpdateTask {
        id: task,
        changes: crate::messages::TaskChanges {
            title: Some("three".into()),
            ..Default::default()
        },
    })
    .expect("forked");
    // The new edit's parent is the head it forked from (the tree shape).
    let fork = h.journal.entries.last().unwrap();
    assert_eq!(fork.parent, Some(retreat_head));
    // D5: the fork retires the old branch's redo path — the head (the
    // fork) has no children, so redo is empty and "two" is dead.
    assert!(matches!(
        h.exec(&StateCommand::Redo {
            consent: RedoConsent::None
        }),
        Err(CommandError::NothingToRedo)
    ));
    assert_eq!(h.disk.tasks[&task].title, "three");
}

#[test]
fn a_redo_that_reenqueues_crosses_the_push_boundary() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    h.task(stack, "t");
    // Undo the create (retraction), then redo: the re-planned create
    // mints a fresh task and enqueues a fresh op — the redo's writes
    // are heading to the server, so its batch must flip the entry's
    // flag past the push boundary (a redo is a new edit, always).
    h.exec(&StateCommand::Undo).expect("undone");
    let redo_plan = h
        .exec_plan(&StateCommand::Redo {
            consent: RedoConsent::None,
        })
        .expect("redone");
    assert!(
        redo_plan
            .actions
            .iter()
            .any(|action| matches!(action, PersistenceAction::EnqueueOp(_)))
    );
    let target = h.journal.entries.last().unwrap().id;
    assert!(
        redo_plan.actions.iter().any(|action| matches!(
            action,
            PersistenceAction::MarkJournalPushed(id) if *id == target
        )),
        "the re-enqueueing redo carries its own boundary flip"
    );
    assert!(
        h.journal.entry(target).is_some_and(|entry| entry.pushed),
        "the flag survives in the applied journal"
    );
}

#[test]
fn the_pushed_flag_keeps_the_inverse_ops_and_drops_the_retraction() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    h.exec(&StateCommand::UpdateTask {
        id: task,
        changes: crate::messages::TaskChanges {
            title: Some("renamed".into()),
            ..Default::default()
        },
    })
    .expect("updated");
    // The push boundary lands: the entry flips pushed (the R-U9 pass).
    for entry in &mut h.journal.entries {
        entry.pushed = true;
    }
    h.disk.journal = h.journal.clone();
    let outbox_before = h.disk.outbox.len();
    let plan = h.exec_plan(&StateCommand::Undo).expect("undo planned");
    assert!(
        plan.actions
            .iter()
            .any(|action| matches!(action, PersistenceAction::EnqueueOp(_))),
        "a pushed undo enqueues the inverse as a new edit"
    );
    assert!(
        !plan
            .actions
            .iter()
            .any(|action| matches!(action, PersistenceAction::FailOp(_))),
        "no retraction past the boundary"
    );
    assert_eq!(h.disk.outbox.len(), outbox_before + 1);
    assert_eq!(h.disk.tasks[&task].title, "t");
}

#[test]
fn engine_routed_commands_are_typed_rejections_in_the_catalogue() {
    let mut h = Harness::new();
    let board = h.board();
    // Direct dispatch through the plain catalogue is a typed rejection
    // (the wrapper is the only legal route). The scoped arms (#355)
    // ride the same rejection arm — engine-routed like Undo/Redo.
    for command in [
        StateCommand::Undo,
        StateCommand::Redo {
            consent: RedoConsent::None,
        },
        StateCommand::UndoOnBoard { board },
        StateCommand::RedoOnBoard {
            board,
            consent: RedoConsent::None,
        },
    ] {
        let err = crate::command::plan_command(
            &h.app(),
            &[],
            &command,
            &h.ids,
            &crate::reminders::ReminderDefaults::default(),
            Harness::day(),
            ts(h.now),
            None,
        )
        .expect_err("typed");
        assert!(matches!(err, CommandError::EngineRouted));
    }
}

// ---- journal_push_marks (R-U9) -------------------------------------------

#[test]
fn push_marks_flag_exactly_the_owners_of_completed_ops_once() {
    let ids = CountingIds::new();
    let op = ids.new_op_id();
    let mut a = JournalEntry {
        id: ids.new_journal_id(),
        parent: None,
        command: StateCommand::RequestSync,
        facts: UndoFacts::NotUndoable(NotUndoableReason::BoardCeremony),
        ops: vec![op],
        pushed: false,
        board: None,
        created_at: ts(100),
    };
    let mut b = a.clone();
    b.id = ids.new_journal_id();
    b.parent = Some(a.id);
    b.created_at = ts(200);
    let mut c = b.clone();
    c.id = ids.new_journal_id();
    c.parent = Some(b.id);
    c.ops = Vec::new();
    c.created_at = ts(300);
    a.pushed = true; // already past the boundary: never re-flagged
    let journal = JournalState {
        entries: vec![a.clone(), b.clone(), c],
        head: None,
    };
    let marks = journal_push_marks(&journal, &[PersistenceAction::CompleteOp(op)]);
    // Only b owns the completed op and is still unpushed; a is pushed,
    // c owns nothing. One mark, once.
    assert_eq!(marks, vec![PersistenceAction::MarkJournalPushed(b.id)]);
    // A batch without completions marks nothing.
    assert_eq!(journal_push_marks(&journal, &[]), Vec::new());
    // Double-completion of the same op dedups to one mark.
    let marks = journal_push_marks(
        &journal,
        &[
            PersistenceAction::CompleteOp(op),
            PersistenceAction::CompleteOp(op),
        ],
    );
    assert_eq!(marks.len(), 1);
}

// ---- the lockstep smoke ---------------------------------------------------

/// Walks every `StateCommand` arm through the wrapper against a seeded
/// state asserting *entry-or-noop only* — the classification table's
/// completeness smoke (the per-arm semantics live in the tests above
/// and in the catalogue's own suite). A newly added arm that skips this
/// table is exactly what the no-wildcard matches catch at compile time;
/// this test catches a row that journals when it must not (or the
/// reverse) at run time.
#[allow(clippy::too_many_lines)] // one arm per row; the table IS the test
#[test]
fn every_arm_journals_entry_or_nothing() {
    use crate::ids::TimeEntryId;
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    let label = h.label(board);
    h.exec(&StateCommand::CreateHabit {
        board,
        title: "habit".into(),
        target: crate::habit::HabitTarget::PerDay(
            crate::habit::NonZeroCount::new(1).expect("valid quota"),
        ),
    })
    .expect("habit");
    let habit_id = *h.disk.habits.habits.keys().next().expect("habit row");
    let entry_id: TimeEntryId = {
        h.exec(&StateCommand::LogTime {
            task,
            start: ts(400),
            end: ts(500),
            kind: crate::tracking::TimeEntryKind::Work,
        })
        .expect("logged");
        *h.disk.tracking.entries.keys().next().expect("entry row")
    };
    let rule_id = {
        h.exec(&StateCommand::AddReminderRule {
            task,
            offset: crate::reminders::ReminderOffset::before(chrono::TimeDelta::minutes(-30))
                .expect("valid"),
            at: None,
            insistence: crate::reminders::Insistence::Normal,
        })
        .expect("rule");
        *h.disk.reminders.rules.keys().next().expect("rule row")
    };
    let alarm_id = {
        h.exec(&StateCommand::CreateAdhocAlarm {
            label: "alarm".into(),
            when: crate::reminders::AdhocWhen::In(chrono::TimeDelta::minutes(5)),
            insistence: crate::reminders::Insistence::Normal,
        })
        .expect("alarm");
        *h.disk.reminders.alarms.keys().next().expect("alarm row")
    };
    // The entry payload for the restore row below, captured before the
    // vec (the entry is hard-deleted mid-list by `DeleteTimeEntry`).
    let entry_payload = h.disk.tracking.entries[&entry_id].clone();
    let commands: Vec<StateCommand> = vec![
        StateCommand::CreateTask {
            title: "n".into(),
            stack,
            order: 2,
        },
        StateCommand::CaptureTask {
            title: "c".into(),
            board: Some(board),
        },
        StateCommand::UpdateTask {
            id: task,
            changes: crate::messages::TaskChanges {
                title: Some("u".into()),
                ..Default::default()
            },
        },
        StateCommand::SetTaskDone {
            id: task,
            done: true,
        },
        StateCommand::MoveTask {
            id: task,
            stack,
            order: 3,
        },
        // The unified move mint (ruling 39a): a real crossing (the task
        // is not already at the aimed slot) — one journaled entry like
        // its TaskReorder/MoveTask siblings.
        StateCommand::MoveTasksToGap {
            tasks: vec![task],
            stack,
            gap: 3,
        },
        StateCommand::DeleteTask { id: task },
        StateCommand::CreateStack {
            board,
            title: "s2".into(),
            order: 2,
        },
        StateCommand::RenameStack {
            id: stack,
            new_title: "s-renamed".into(),
        },
        StateCommand::MoveStack {
            id: stack,
            order: 2,
        },
        StateCommand::CreateLabel {
            board,
            title: "l2".into(),
            color: crate::entities::Color::new("0000ff"),
        },
        StateCommand::UpdateLabel {
            id: label,
            changes: crate::messages::LabelChanges {
                title: Some("l-renamed".into()),
                color: None,
            },
        },
        StateCommand::DeleteLabel { id: label },
        StateCommand::AssignLabel { task, label },
        StateCommand::UnassignLabel { task, label },
        StateCommand::CreateBoard {
            title: "b2".into(),
            color: crate::entities::Color::new("0000ff"),
        },
        StateCommand::BindBoard {
            board,
            remote: crate::ids::RemoteBoardId::deck(1),
            connector: crate::ids::ConnectorId::from("test"),
            upload_local: false,
        },
        StateCommand::RenameBoard {
            board,
            title: "b-renamed".into(),
        },
        StateCommand::SetBoardColor {
            board,
            color: crate::entities::Color::new("ff0000"),
        },
        StateCommand::SetBoardArchived {
            board,
            archived: true,
        },
        StateCommand::SnoozeReminder {
            reminder: crate::reminders::ReminderRef::Default(task),
            occurrence: ts(500),
            postpone: chrono::TimeDelta::minutes(5),
        },
        StateCommand::SetTaskRemindersMuted { task, muted: true },
        StateCommand::DismissReminder {
            reminder: crate::reminders::ReminderRef::Default(task),
            occurrence: ts(999),
        },
        StateCommand::AddReminderRule {
            task,
            offset: crate::reminders::ReminderOffset::before(chrono::TimeDelta::minutes(-15))
                .expect("valid"),
            at: None,
            insistence: crate::reminders::Insistence::Normal,
        },
        StateCommand::RemoveReminderRule { rule: rule_id },
        StateCommand::ClearReminderRules { task },
        StateCommand::CreateAdhocAlarm {
            label: "a2".into(),
            when: crate::reminders::AdhocWhen::In(chrono::TimeDelta::minutes(9)),
            insistence: crate::reminders::Insistence::Normal,
        },
        StateCommand::CancelAdhocAlarm { alarm: alarm_id },
        StateCommand::StartTracking {
            task,
            kind: crate::tracking::TimeEntryKind::Work,
        },
        StateCommand::StopTracking,
        StateCommand::LogTime {
            task,
            start: ts(600),
            end: ts(700),
            kind: crate::tracking::TimeEntryKind::Work,
        },
        StateCommand::AdjustTimeEntry {
            id: entry_id,
            start: None,
            end: Some(ts(650)),
            kind: None,
        },
        StateCommand::DeleteTimeEntry { id: entry_id },
        StateCommand::CreateHabit {
            board,
            title: "h2".into(),
            target: crate::habit::HabitTarget::PerWeek(
                crate::habit::NonZeroCount::new(2).expect("valid quota"),
            ),
        },
        StateCommand::UpdateHabit {
            habit: habit_id,
            changes: crate::messages::HabitChanges {
                title: Some("h-renamed".into()),
                ..Default::default()
            },
        },
        StateCommand::MoveHabit {
            habit: habit_id,
            order: 2,
        },
        StateCommand::LogHabit { habit: habit_id },
        StateCommand::AdjustHabitLog {
            habit: habit_id,
            window: crate::habit::WindowStart::of_period(
                crate::habit::PeriodKind::Day,
                chrono::NaiveDate::from_ymd_opt(2026, 10, 26).unwrap(),
            ),
            count: 3,
        },
        StateCommand::DeleteHabit { habit: habit_id },
        StateCommand::RestoreTask {
            id: task,
            resurrect: Box::new(h.disk.tasks[&task].clone()),
        },
        // The #901 restore-family rows: the three deletes journaled
        // PreImages above; the restore verbs (each a journaled PreImages
        // entry of its own write) ride here, after the earlier arms made
        // their targets tombstoned/absent.
        StateCommand::RestoreLabel { id: label },
        StateCommand::RestoreHabit { id: habit_id },
        StateCommand::RestoreTimeEntry {
            entry: Box::new(entry_payload),
        },
        // The destructive ceremonies go last: they hard-remove the rows
        // the earlier arms read fixtures from.
        StateCommand::UnbindBoard { board },
        StateCommand::ReconcileByTitle { board },
        StateCommand::DeleteStack { id: stack },
        // The tombstoned stack takes the restore verb (the #356 row:
        // accepted, journals one PreImages entry, stack live again).
        StateCommand::RestoreStack { id: stack },
        StateCommand::ResetBoard { board },
        StateCommand::DeleteBoard { board },
        // The engine-routed scoped arms (#355): like Undo/Redo, they
        // route to the line and journal nothing — the lockstep table's
        // two "nothing" rows; the line mechanics live in the scoped
        // tests above. Skipped here for the same reason as Undo/Redo.
        StateCommand::UndoOnBoard { board },
        StateCommand::RedoOnBoard {
            board,
            consent: RedoConsent::None,
        },
        StateCommand::RequestSync,
    ];
    for command in &commands {
        // Undo/Redo (and their scoped #355 twins) route to the line (no
        // journaling classification) — exercised in the line-mechanics
        // tests; skip here.
        if matches!(
            command,
            StateCommand::Undo
                | StateCommand::Redo { .. }
                | StateCommand::UndoOnBoard { .. }
                | StateCommand::RedoOnBoard { .. }
        ) {
            continue;
        }
        let before = h.journal.entries.len();
        // Rejections are legal here (a terminal repeat, an unassign of
        // an absent pair); the smoke asserts only the *journaling*
        // contract on acceptance.
        if let Ok(plan) = h.exec_plan(command) {
            let after = h.journal.entries.len();
            if plan.actions.is_empty() {
                assert_eq!(
                    after, before,
                    "an empty batch journals nothing: {command:?}"
                );
            } else {
                assert_eq!(
                    after,
                    before + 1,
                    "an accepted mutating command journals exactly one entry: {command:?}"
                );
                assert!(
                    matches!(
                        plan.actions.last(),
                        Some(PersistenceAction::RecordJournal(_))
                    ),
                    "RecordJournal rides last: {command:?}"
                );
            }
        }
    }
}

// ---- RestoreTask's own three cases (the planner arm) ----------------------

#[test]
fn restore_task_on_a_live_target_is_the_accepted_noop() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    let outcome = h
        .exec(&StateCommand::RestoreTask {
            id: task,
            resurrect: Box::new(h.disk.tasks[&task].clone()),
        })
        .expect("accepted");
    assert_eq!(outcome, CommandOutcome::NoOp);
}

#[test]
fn restore_task_with_a_pending_delete_op_retracts_without_a_new_op() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    // A pushed (bound) task: adopt a remote ref and clear the standing
    // ops so the delete enqueues exactly one pending delete op.
    {
        let mut bound = h.disk.tasks[&task].clone();
        bound.remote = Some(crate::ids::RemoteCardRef {
            board: crate::ids::RemoteBoardId::deck(7),
            stack: crate::ids::RemoteStackId::deck(8),
            card: crate::ids::RemoteCardId::deck(9),
        });
        h.disk.tasks.insert(task, bound);
        h.disk.outbox.clear();
        h.sync();
    }
    h.exec(&StateCommand::DeleteTask { id: task })
        .expect("deleted");
    let pending_delete = h
        .disk
        .outbox
        .iter()
        .find(|pending| matches!(pending.op, crate::outbox::LocalOp::DeleteTask(t) if t == task))
        .map(|pending| pending.op_id)
        .expect("the delete op is pending");
    let outbox_len = h.disk.outbox.len();
    h.exec(&StateCommand::RestoreTask {
        id: task,
        resurrect: Box::new(h.disk.tasks[&task].clone()),
    })
    .expect("restored");
    assert!(!h.disk.tasks[&task].deleted);
    assert!(
        !h.disk
            .outbox
            .iter()
            .any(|pending| pending.op_id == pending_delete),
        "the pending delete failed"
    );
    assert_eq!(
        h.disk.outbox.len(),
        outbox_len - 1,
        "no new op minted (pure retraction)"
    );
}

#[test]
fn restore_task_of_an_unknown_id_is_typed() {
    let mut h = Harness::new();
    let stranger = crate::ids::TaskId::from_uuid(h.ids.new_task_id().as_uuid());
    let err = h.exec(&StateCommand::RestoreTask {
        id: stranger,
        resurrect: Box::new(crate::entities::Task {
            id: stranger,
            remote: None,
            title: "ghost".into(),
            description: String::new(),
            duedate: None,
            scheduled: None,
            done: None,
            stack: crate::ids::StackId::from_uuid(h.ids.new_stack_id().as_uuid()),
            order: 1,
            label_memberships: std::collections::BTreeMap::default(),
            effort: None,
            importance: None,
            urgency: None,
            recur: None,
            kind: crate::entities::TaskKind::Standard,
            archived: false,
            deleted: true,
            clocks: crate::entities::TaskClocks {
                title: ts(1),
                description: ts(1),
                duedate: ts(1),
                scheduled: ts(1),
                done: ts(1),
                position: ts(1),
                effort: ts(1),
                importance: ts(1),
                urgency: ts(1),
                recur: ts(1),
                kind: ts(1),
                archived: ts(1),
                deleted: ts(1),
            },
            authors: crate::entities::TaskAuthors::default(),
            remote_seen: None,
            remote_baseline: None,
        }),
    });
    assert!(matches!(err, Err(CommandError::UnknownTask(_))));
}

// ---- the tracker task kind (backlog round 2 chunk 4.2, #492) ------

#[test]
fn undo_restores_a_kind_edit_and_the_watermark_names_it() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    h.exec(&StateCommand::UpdateTask {
        id: task,
        changes: crate::messages::TaskChanges {
            kind: Some(Some(crate::entities::TaskKind::Tracker)),
            ..Default::default()
        },
    })
    .expect("converted");
    h.exec(&StateCommand::Undo).expect("the kind edit undoes");
    assert_eq!(
        h.disk.tasks[&task].kind,
        crate::entities::TaskKind::Standard,
        "the kind restores"
    );
    // The watermark names the field: a kind clock diverged since the
    // recorded write refuses typed, with `Kind` in the payload.
    let mut diverged = h.disk.clone();
    let entry = diverged.tasks.get_mut(&task).unwrap();
    entry.kind = crate::entities::TaskKind::Tracker;
    entry.clocks.kind = ts(1_002_000);
    h.disk = diverged;
    h.sync();
    let err = h.exec(&StateCommand::Undo).expect_err("refused");
    assert!(matches!(
        err,
        CommandError::TargetNoLongerInvertible {
            field: UndoField::Kind,
            ..
        }
    ));
}

#[test]
fn undoing_past_a_conversion_never_recompletes_a_tracker() {
    // The LIFO walk: done → reopen → convert → undo pops the
    // *conversion* first (a legal kind restore), so the reopen's
    // inverse replans against the restored `Standard` kind and
    // succeeds — the journal can never produce a re-completion of a
    // tracker, because the kind restore always precedes the replan.
    // The uniformity of the guard at the journal boundary is pinned
    // separately below (the stage-1 plan's D-13 refusal scenario is
    // unreachable through plain LIFO undo — a recorded correction).
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    h.exec(&StateCommand::SetTaskDone {
        id: task,
        done: true,
    })
    .expect("done");
    h.exec(&StateCommand::SetTaskDone {
        id: task,
        done: false,
    })
    .expect("reopened");
    h.exec(&StateCommand::UpdateTask {
        id: task,
        changes: crate::messages::TaskChanges {
            kind: Some(Some(crate::entities::TaskKind::Tracker)),
            ..Default::default()
        },
    })
    .expect("converted");
    h.exec(&StateCommand::Undo).expect("the conversion undoes");
    assert_eq!(
        h.disk.tasks[&task].kind,
        crate::entities::TaskKind::Standard,
        "the kind restored"
    );
    // The reopen's inverse replans a completion — against the restored
    // standard kind it succeeds.
    h.exec(&StateCommand::Undo).expect("the reopen undoes");
    assert!(h.disk.tasks[&task].done.is_some());

    // The boundary pin (D-5 row 7's uniformity): a journal-level
    // replan of a completion against a tracker task hits the engine's
    // guard typed — the wrapper does not bypass it.
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    h.exec(&StateCommand::UpdateTask {
        id: task,
        changes: crate::messages::TaskChanges {
            kind: Some(Some(crate::entities::TaskKind::Tracker)),
            ..Default::default()
        },
    })
    .expect("converted");
    let entries_before = h.journal.entries.len();
    let head_before = h.journal.head;
    let err = h
        .exec(&StateCommand::SetTaskDone {
            id: task,
            done: true,
        })
        .expect_err("the guard applies at the journal boundary");
    assert!(matches!(
        err,
        CommandError::TrackerTaskNotDoneable(id) if id == task
    ));
    assert_eq!(h.journal.entries.len(), entries_before);
    assert_eq!(h.journal.head, head_before, "the head keeps its line");
    assert_eq!(
        h.disk.tasks[&task].kind,
        crate::entities::TaskKind::Tracker,
        "state untouched by the refusal"
    );
}

// ---- the property: same-verb lines undo all the way back ------------------

proptest::proptest! {
    #![proptest_config(crate::test_support::proptest_config(64))]

    #[test]
    fn random_distinct_field_lines_undo_all_the_way_back(
        edits in proptest::collection::vec((0u8..4, "[a-z][a-z0-9 ]{0,11}"), 1..5),
    ) {
        // Keep the first edit per field: any second write to a field
        // makes the earlier edit's undo refuse by design (R-U7), which
        // the interleaved-refusal property covers separately.
        let mut seen = std::collections::BTreeSet::new();
        let edits: Vec<_> = edits
            .into_iter()
            .filter(|(kind, _)| seen.insert(*kind))
            .collect();
        let mut h = Harness::new();
        let board = h.board();
        let stack = h.stack(board);
        let task = h.task(stack, "origin");
        let original = h.disk.tasks[&task].clone();
        for (kind, text) in &edits {
            let command = match kind {
                0 => StateCommand::UpdateTask {
                    id: task,
                    changes: crate::messages::TaskChanges {
                        title: Some(text.clone()),
                        ..Default::default()
                    },
                },
                1 => StateCommand::UpdateTask {
                    id: task,
                    changes: crate::messages::TaskChanges {
                        description: Some(text.clone()),
                        ..Default::default()
                    },
                },
                2 => StateCommand::MoveTask {
                    id: task,
                    stack,
                    order: 7,
                },
                _ => StateCommand::SetTaskDone { id: task, done: true },
            };
            h.exec(&command).expect("accepted");
        }
        // Undo all the way back over the edit entries (the seeded
        // board/stack/task creates stay).
        let guard = h.journal.entries.len() - 3;
        for _ in 0..guard {
            h.exec(&StateCommand::Undo).expect("undo proceeds: fields are disjoint");
        }
        let restored = h.disk.tasks[&task].clone();
        // Field-level pre-image restoration; the observation fields
        // never moved (D-U3).
        assert_eq!(restored.title, original.title);
        assert_eq!(restored.description, original.description);
        assert_eq!(restored.stack, original.stack);
        assert_eq!(restored.order, original.order);
        assert_eq!(restored.done, original.done);
        assert_eq!(restored.remote_seen, original.remote_seen);
        assert_eq!(restored.remote_baseline, original.remote_baseline);
        // Redo re-applies every edit forward, fresh.
        for _ in 0..guard {
            h.exec(&StateCommand::Redo { consent: RedoConsent::None }).expect("redo planned");
        }
        assert_eq!(h.journal.head, h.journal.entries.last().map(|e| e.id));
    }

    #[test]
    fn an_interleaved_covered_write_is_a_typed_refusal_never_corruption(
        title_a in "[a-z]{1,8}",
        title_b in "[a-z]{1,8}",
        title_c in "[a-z]{1,8}",
    ) {
        proptest::prelude::prop_assume!(title_a != title_b && title_b != title_c);
        let mut h = Harness::new();
        let board = h.board();
        let stack = h.stack(board);
        let task = h.task(stack, "base");
        for title in [&title_a, &title_b, &title_c] {
            h.exec(&StateCommand::UpdateTask {
                id: task,
                changes: crate::messages::TaskChanges {
                    title: Some(title.clone()),
                    ..Default::default()
                },
            })
            .unwrap();
        }
        // Undo pops C (its own stamps stand). B's recorded title stamp
        // has since diverged — C's undo wrote the restored value with a
        // fresh clock — so the next undo refuses typed, and every byte
        // stays exactly where the last successful operation left it.
        h.exec(&StateCommand::Undo).expect("the newest edit undoes");
        let err = h.exec(&StateCommand::Undo);
        assert!(matches!(
            err,
            Err(CommandError::TargetNoLongerInvertible { .. })
        ));
        assert_eq!(h.disk.tasks[&task].title, title_b);
        assert_eq!(
            h.journal.head,
            Some(h.journal.entries[h.journal.entries.len() - 2].id),
            "the head did not move past the pop"
        );
    }
}

// ---- the series pause (issue #506): one-field edit, UpdateTask
// inverse -----------------------------------------------------------

fn daily_rule() -> crate::recur::RecurRule {
    crate::recur::RecurRule {
        series: crate::ids::SeriesId::from_uuid(uuid::Uuid::from_u128(9_000)),
        anchor: chrono::NaiveDate::from_ymd_opt(2026, 6, 1).unwrap(),
        pattern: crate::recur::RecurPattern::Daily {
            every: crate::recur::EveryDays::new(1).unwrap(),
        },
        bound: crate::recur::RecurBound::None,
        continued_from: None,
        paused_until: None,
        pause_span: None,
    }
}

fn recur_task(h: &mut Harness, title: &str) -> (crate::ids::TaskId, crate::recur::RecurRule) {
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, title);
    let rule = daily_rule();
    h.exec(&StateCommand::UpdateTask {
        id: task,
        changes: crate::messages::TaskChanges {
            recur: Some(Some(rule.clone())),
            ..Default::default()
        },
    })
    .expect("rule set");
    (task, rule)
}

#[test]
#[allow(clippy::too_many_lines)] // the three postures are one contract
fn undo_of_a_pause_restores_the_previous_posture() {
    // Chunk 2, D-e10 (parent D11.vi/D20/R-7): the pause journals its
    // pre-images and the inverse restores the pre-pause TRIPLE
    // field-scoped — none/scheduled/active alike, byte-exact including
    // the pre's clock (a fresh stamp or a re-derived through-date
    // would forge a different stored fact, the #900 law).
    let mut h = Harness::new();
    let board = h.board();
    let CommandOutcome::HabitCreated(habit) = h
        .exec(&StateCommand::CreateHabit {
            board,
            title: "Stretch".into(),
            target: crate::habit::HabitTarget::PerDay(
                crate::habit::NonZeroCount::new(1).expect("valid quota"),
            ),
        })
        .expect("habit created")
    else {
        panic!("expected HabitCreated");
    };
    let day = Harness::day();
    let ws = |d: chrono::NaiveDate| crate::days::window_start(d, day.day_start_time, day.offset);
    let minted_today = |from: chrono::NaiveDate, through: chrono::NaiveDate| {
        Some(crate::habit::PlannedPause {
            from: ws(from),
            until: ws(through.succ_opt().expect("in range")),
        })
    };
    let clock_today = chrono::Utc.timestamp_opt(h.now, 0).unwrap().date_naive();
    let triple_of = |disk: &crate::persistence::PersistedState| {
        let row = &disk.habits.habits[&habit];
        (
            row.pause_span.clone(),
            row.paused_until,
            row.clocks.paused_until,
        )
    };

    // NONE -> SCHEDULED: undo restores the unpaused posture byte-exact.
    let pre_none = triple_of(&h.disk);
    h.exec(&StateCommand::PauseHabit {
        habit,
        pause: minted_today(clock_today, clock_today + chrono::Duration::days(7)),
    })
    .expect("the scheduled pause applies");
    let scheduled_facts = h.journal.entries.last().unwrap().facts.clone();
    assert!(
        matches!(scheduled_facts, crate::journal::UndoFacts::PreImages { .. }),
        "the pause journals PreImages (the HabitPolicy fence keeps only the convert composites)"
    );
    h.exec(&StateCommand::Undo).expect("undone");
    assert_eq!(
        triple_of(&h.disk),
        pre_none,
        "the none posture restores exact"
    );

    // SCHEDULED -> ACTIVE-ish (a different span): undo restores the
    // scheduled posture byte-exact — span, through-date AND clock.
    h.exec(&StateCommand::PauseHabit {
        habit,
        pause: minted_today(clock_today, clock_today + chrono::Duration::days(3)),
    })
    .expect("the first pause applies");
    let pre_scheduled = triple_of(&h.disk);
    h.exec(&StateCommand::PauseHabit {
        habit,
        pause: minted_today(clock_today, clock_today + chrono::Duration::days(30)),
    })
    .expect("the edit applies");
    assert_ne!(
        triple_of(&h.disk),
        pre_scheduled,
        "the edit moved the triple"
    );
    h.exec(&StateCommand::Undo).expect("undone");
    assert_eq!(
        triple_of(&h.disk),
        pre_scheduled,
        "the scheduled posture restores byte-exact (clock included)"
    );

    // ACTIVE -> the aged-from extension: age the clock one day, then
    // extend with the stored (now aged) from UNCHANGED — the D-e5
    // exception passes the command and the undo restores the active
    // posture byte-exact.
    h.exec(&StateCommand::PauseHabit {
        habit,
        pause: minted_today(clock_today, clock_today + chrono::Duration::days(4)),
    })
    .expect("the active pause applies");
    let pre_active = triple_of(&h.disk);
    let aged_from = pre_active
        .0
        .as_ref()
        .map(|span| span.from)
        .expect("active span");
    // Age one day: the stored from's date is now before today.
    h.now += 60 * 60 * 24;
    let aged_today = chrono::Utc.timestamp_opt(h.now, 0).unwrap().date_naive();
    assert!(
        day.calendar_date(aged_from) < aged_today,
        "the fixture actually aged (the exception's precondition)"
    );
    h.exec(&StateCommand::PauseHabit {
        habit,
        pause: Some(crate::habit::PlannedPause {
            from: aged_from,
            until: ws(aged_today + chrono::Duration::days(40)),
        }),
    })
    .expect("the aged-start extension applies (the D-e5 exception)");
    h.exec(&StateCommand::Undo).expect("undone");
    assert_eq!(
        triple_of(&h.disk),
        pre_active,
        "the active posture restores byte-exact (aged from included)"
    );
}

#[test]
fn an_old_shaped_pause_payload_decodes_pause_less() {
    // The D19 serde pin: the `until: Option<NaiveDate>` leg is
    // REPLACED by `pause` (`#[serde(default)]`) — an old payload
    // decodes on new builds with `pause = None` (the resume posture);
    // new payloads on old builds do not decode (the standing
    // no-downgrade posture).
    let old_json =
        r#"{"PauseHabit":{"habit":"00000000-0000-0000-0000-000000000001","until":"2026-07-10"}}"#;
    let command: StateCommand = serde_json::from_str(old_json).expect("the old shape decodes");
    assert!(matches!(
        command,
        StateCommand::PauseHabit { pause: None, .. }
    ));
    // The same for the series twin.
    let old_json =
        r#"{"PauseSeries":{"head":"00000000-0000-0000-0000-000000000002","until":"2026-07-10"}}"#;
    let command: StateCommand = serde_json::from_str(old_json).expect("the old shape decodes");
    assert!(matches!(
        command,
        StateCommand::PauseSeries { pause: None, .. }
    ));
    // The new shape round-trips losslessly.
    let fresh = StateCommand::PauseHabit {
        habit: crate::ids::HabitId::from_uuid(uuid::Uuid::from_u128(1)),
        pause: Some(planned_pause(
            chrono::NaiveDate::from_ymd_opt(2026, 7, 10).unwrap(),
        )),
    };
    let json = serde_json::to_string(&fresh).unwrap();
    let back: StateCommand = serde_json::from_str(&json).unwrap();
    assert_eq!(back, fresh);
}

#[test]
fn redo_of_an_aged_pause_refuses_typed() {
    // D-e11's recorded consequence, pinned as a contract: redo
    // re-plans the journaled forward command through `plan_command`,
    // so the D-e5 floor applies at redo time — a pause minted days ago
    // (its `from` now before today, no stored span after the undo)
    // refuses typed, nothing applied, the redo head stays.
    let mut h = Harness::new();
    let board = h.board();
    let _stack = h.stack(board);
    let (task, _) = recur_task(&mut h, "chore");
    let head_before = h.journal.head;
    h.exec(&StateCommand::PauseSeries {
        head: task,
        pause: Some(planned_pause(
            chrono::NaiveDate::from_ymd_opt(2999, 1, 10).unwrap(),
        )),
    })
    .expect("paused");
    h.exec(&StateCommand::Undo).expect("undone");
    // Age the clock past the minted from (the pause minted at T0+120s
    // is days old at the redo).
    h.now += 60 * 60 * 24 * 400;
    let err = h.exec(&StateCommand::Redo {
        consent: RedoConsent::None,
    });
    assert!(
        matches!(err, Err(CommandError::PauseStartInThePast { .. })),
        "the aged redo refuses typed"
    );
    // The redo head never moved (nothing applied).
    assert_eq!(h.journal.head, head_before);
}

#[test]
fn a_pause_journals_pre_images_and_undoes_to_the_pre_pause_rule() {
    let mut h = Harness::new();
    let (task, rule) = recur_task(&mut h, "chore");
    let until = chrono::NaiveDate::from_ymd_opt(2026, 7, 10).unwrap();
    h.exec(&StateCommand::PauseSeries {
        head: task,
        pause: Some(planned_pause(until)),
    })
    .expect("paused");
    // The journaled facts are PreImages with the pre-pause rule.
    let entry = h.journal.entries.last().unwrap();
    let UndoFacts::PreImages { images, .. } = &entry.facts else {
        panic!("PauseSeries journals PreImages");
    };
    let PreImage::Task {
        before: Some(pre), ..
    } = &images[0]
    else {
        panic!("the pause captures the pre entity");
    };
    assert_eq!(pre.recur.as_ref().unwrap().paused_until, None);
    // Undo restores the pre-pause rule byte-for-byte.
    h.exec(&StateCommand::Undo).expect("undone");
    let restored = h.disk.tasks[&task].recur.clone().unwrap();
    assert_eq!(restored, rule);
    // Redo re-applies the pause.
    h.exec(&StateCommand::Redo {
        consent: RedoConsent::None,
    })
    .expect("redone");
    let redone = h.disk.tasks[&task].recur.clone().unwrap();
    assert_eq!(redone.paused_until, Some(until));
    assert_eq!(redone.pattern, rule.pattern, "only the pause field moves");
}

#[test]
fn a_pause_with_a_later_rule_edit_refuses_typed() {
    // The watermark scope is the recur clock: a concurrent pattern
    // edit after the pause diverges the clock, so the undo refuses
    // instead of restoring a stale rule (R-U7).
    let mut h = Harness::new();
    let (task, _) = recur_task(&mut h, "chore");
    let until = chrono::NaiveDate::from_ymd_opt(2026, 7, 10).unwrap();
    h.exec(&StateCommand::PauseSeries {
        head: task,
        pause: Some(planned_pause(until)),
    })
    .expect("paused");
    h.exec(&StateCommand::UpdateTask {
        id: task,
        changes: crate::messages::TaskChanges {
            recur: Some(Some({
                let mut edited = daily_rule();
                edited.paused_until = Some(until);
                edited.pattern = crate::recur::RecurPattern::Daily {
                    every: crate::recur::EveryDays::new(2).unwrap(),
                };
                edited
            })),
            ..Default::default()
        },
    })
    .expect("rule edited after the pause");
    // The later edit undoes first (its own clock stands).
    h.exec(&StateCommand::Undo)
        .expect("the later rule edit undoes");
    // Undoing the pause now would restore a stale rule across the
    // edited recur clock (rewritten by the restore) — refuse typed.
    let err = h.exec(&StateCommand::Undo);
    assert!(matches!(
        err,
        Err(CommandError::TargetNoLongerInvertible { .. })
    ));
}

// ---- the convert composites (issue #506): the D25 extension -------

#[test]
fn both_convert_directions_journal_not_undoable_and_refuse_typed() {
    use crate::habit::{HabitTarget, NonZeroCount};
    let mut h = Harness::new();
    let (task, _) = recur_task(&mut h, "chore");
    // Leg A: series → habit.
    h.exec(&StateCommand::ConvertSeriesToHabit {
        head: task,
        target: HabitTarget::PerDay(NonZeroCount::new(1).unwrap()),
    })
    .expect("converted");
    let entry = h.journal.entries.last().unwrap();
    assert!(matches!(
        entry.facts,
        UndoFacts::NotUndoable(NotUndoableReason::HabitPolicy)
    ));
    let err = h.exec(&StateCommand::Undo);
    assert!(
        matches!(
            err,
            Err(CommandError::TargetNotUndoable(
                NotUndoableReason::HabitPolicy
            ))
        ),
        "the composite refuses-and-names, never skips"
    );
    // Leg B: habit → series.
    let board = h.board();
    let habit = match h
        .exec(&StateCommand::CreateHabit {
            board,
            title: "stretch".into(),
            target: HabitTarget::PerDay(NonZeroCount::new(2).unwrap()),
        })
        .expect("habit created")
    {
        CommandOutcome::HabitCreated(id) => id,
        other => panic!("expected HabitCreated, got {other:?}"),
    };
    h.exec(&StateCommand::ConvertHabitToSeries {
        habit,
        pattern: crate::recur::RecurPattern::Daily {
            every: crate::recur::EveryDays::new(1).unwrap(),
        },
    })
    .expect("converted back");
    let entry = h.journal.entries.last().unwrap();
    assert!(matches!(
        entry.facts,
        UndoFacts::NotUndoable(NotUndoableReason::HabitPolicy)
    ));
    let err = h.exec(&StateCommand::Undo);
    assert!(matches!(
        err,
        Err(CommandError::TargetNotUndoable(
            NotUndoableReason::HabitPolicy
        ))
    ));
    // The seams stay readable from state: the retired habit is
    // tombstoned but present, the minted head carries the link.
    let retired = h.disk.habits.habits[&habit].clone();
    assert!(retired.deleted);
    let linked = h
        .disk
        .tasks
        .values()
        .find(|t| {
            t.recur
                .as_ref()
                .is_some_and(|r| r.continued_from == Some(habit))
        })
        .expect("the minted head links to the habit");
    assert!(linked.is_live());
}

// ---- DR-7 chunk 1: the reflection undo arm (§5.3) ----

/// A record → the typed `ReflectionSurface` fact; a later undo of
/// the reflection head refuses with the same typed reason.
#[test]
fn reflection_heads_are_typed_not_undoable() {
    let mut h = Harness::new();
    let recorded = h
        .exec(&StateCommand::RecordReflection {
            cadence: crate::reflection::ReviewCadence::Day,
            text: "the day's close".into(),
            mood: Some(4),
            energy: None,
            flags: std::collections::BTreeSet::from([crate::reflection::HealthFlag::GoodDay]),
        })
        .expect("accepted");
    let CommandOutcome::ReflectionRecorded { entry } = recorded else {
        panic!("wrong receipt");
    };
    let facts = &h.journal.entries.last().expect("journaled").facts;
    assert!(
        matches!(
            facts,
            UndoFacts::NotUndoable(NotUndoableReason::ReflectionSurface)
        ),
        "typed classification, no text"
    );
    // The head refuses typed: `TargetNotUndoable(ReflectionSurface)`.
    let err = plan_undo(
        &h.app(),
        &h.outbox,
        &h.journal,
        UndoScope::Global,
        &h.ids,
        &crate::reminders::ReminderDefaults::default(),
        Harness::day(),
        ts(h.now),
        None,
    )
    .expect_err("the head is not undoable");
    assert!(matches!(
        err,
        CommandError::TargetNotUndoable(NotUndoableReason::ReflectionSurface)
    ));
    let _ = entry;
}

/// An edit and a tombstone classify the same way; a no-op record
/// journals nothing (the empty-batch rule at the undo tier).
#[test]
fn reflection_edits_and_deletes_classify_not_undoable() {
    let mut h = Harness::new();
    let (day, (start, end)) = reflection_day_window();
    let id = crate::ids::ReflectionId::from(uuid::Uuid::from_u128(701));
    h.disk.reflection.entries.insert(
        id,
        crate::reflection::ReflectionEntry {
            id,
            cadence: crate::reflection::ReviewCadence::Day,
            // Journaled at the old window's opening: the derived window
            // equals the pre-round stored window (zero drift).
            at: start,
            text: "seeded".into(),
            attributes: crate::reflection::ReflectionAttributes::default(),
            created_at: ts(900_000),
            updated_at: ts(900_000),
            deleted: false,
        },
    );
    h.exec(&StateCommand::UpdateReflection {
        id,
        text: Some("edited".into()),
        mood: None,
        energy: None,
        flags_add: std::collections::BTreeSet::new(),
        flags_remove: std::collections::BTreeSet::new(),
    })
    .expect("accepted");
    h.exec(&StateCommand::DeleteReflection { id })
        .expect("accepted");
    for entry in &h.journal.entries {
        assert!(matches!(
            entry.facts,
            UndoFacts::NotUndoable(NotUndoableReason::ReflectionSurface)
        ));
    }
    assert_eq!(h.journal.entries.len(), 2);
    let _ = (day, start, end);
}

fn reflection_day_window() -> (
    chrono::NaiveDate,
    (chrono::DateTime<chrono::Utc>, chrono::DateTime<chrono::Utc>),
) {
    use chrono::TimeZone as _;
    let day = chrono::NaiveDate::from_ymd_opt(2026, 11, 5).unwrap();
    let start = chrono::Utc.with_ymd_and_hms(2026, 11, 5, 0, 0, 0).unwrap();
    let end = chrono::Utc.with_ymd_and_hms(2026, 11, 6, 0, 0, 0).unwrap();
    (day, (start, end))
}

// ---- the stack restore surface (#356, round C8) ---------------------------

/// Seeds `stack` + `n` tasks (titles "t0".."t{n}") and returns the ids.
fn seeded_stack(
    h: &mut Harness,
    board: crate::ids::BoardId,
    n: usize,
) -> (crate::ids::StackId, Vec<crate::ids::TaskId>) {
    let stack = h.stack(board);
    let tasks = (0..n).map(|i| h.task(stack, &format!("t{i}"))).collect();
    (stack, tasks)
}

/// Adopts a remote ref on the stack and every named task, then clears
/// the standing create ops (the pushed/bound seed shape).
fn bind_stack_and_tasks(h: &mut Harness, stack: crate::ids::StackId, tasks: &[crate::ids::TaskId]) {
    {
        let mut bound = h.disk.stacks[&stack].clone();
        bound.remote = Some(crate::ids::RemoteStackRef {
            board: crate::ids::RemoteBoardId::deck(7),
            stack: crate::ids::RemoteStackId::deck(8),
        });
        h.disk.stacks.insert(stack, bound);
        for task in tasks {
            let mut bound = h.disk.tasks[task].clone();
            bound.remote = Some(crate::ids::RemoteCardRef {
                board: crate::ids::RemoteBoardId::deck(7),
                stack: crate::ids::RemoteStackId::deck(8),
                card: crate::ids::RemoteCardId::deck(9),
            });
            h.disk.tasks.insert(*task, bound);
        }
        h.disk.outbox.clear();
        h.sync();
    }
}

#[test]
fn delete_stack_journals_pre_images_and_is_undoable() {
    let mut h = Harness::new();
    let board = h.board();
    let (stack, tasks) = seeded_stack(&mut h, board, 2);
    h.exec(&StateCommand::DeleteStack { id: stack })
        .expect("deleted");
    let entry = h
        .journal
        .entries
        .iter()
        .find(|entry| matches!(entry.command, StateCommand::DeleteStack { .. }))
        .expect("the delete journals one entry");
    let UndoFacts::PreImages { images, .. } = &entry.facts else {
        panic!("DeleteStack journals PreImages, got {:?}", entry.facts);
    };
    // The capture is arm-agnostic: the stack image plus one image per
    // cascaded task, each with a `Some` pre-state.
    let stack_images = images
        .iter()
        .filter(|image| {
            matches!(
                image,
                PreImage::Stack {
                    before: Some(_),
                    ..
                }
            )
        })
        .count();
    let task_images = images
        .iter()
        .filter(|image| {
            matches!(
                image,
                PreImage::Task {
                    before: Some(_),
                    ..
                }
            )
        })
        .count();
    assert_eq!(stack_images, 1);
    assert_eq!(task_images, tasks.len());
    // Undoable: the head targets the delete entry and undo plans.
    assert_eq!(h.journal.head, Some(entry.id));
    let plan = h
        .exec_plan(&StateCommand::Undo)
        .expect("the reclassified delete undoes");
    assert!(matches!(plan.outcome, CommandOutcome::Undone { .. }));
}

#[test]
fn undo_of_delete_stack_restores_stack_and_cascade_locally() {
    let mut h = Harness::new();
    let board = h.board();
    let (stack, tasks) = seeded_stack(&mut h, board, 2);
    let create_ops_before = h
        .disk
        .outbox
        .iter()
        .filter(|pending| matches!(pending.op, crate::outbox::LocalOp::CreateStack(_)))
        .count();
    h.exec(&StateCommand::DeleteStack { id: stack })
        .expect("deleted");
    h.exec(&StateCommand::Undo).expect("undone");
    let create_ops_after = h
        .disk
        .outbox
        .iter()
        .filter(|pending| matches!(pending.op, crate::outbox::LocalOp::CreateStack(_)))
        .count();
    assert_eq!(create_ops_after, create_ops_before);
    // The stack and every member live again, pre-delete values intact.
    assert!(!h.disk.stacks[&stack].deleted);
    for task in &tasks {
        assert!(!h.disk.tasks[task].deleted);
    }
    assert_eq!(h.disk.stacks[&stack].title, "stack");
    // The pending stack-delete op retracted (the unbound shape: no new
    // create ops minted).
    assert!(
        !h.disk.outbox.iter().any(
            |pending| matches!(pending.op, crate::outbox::LocalOp::DeleteStack(s) if s == stack)
        )
    );
    // The head moved off the delete entry.
    let delete_entry = h
        .journal
        .entries
        .iter()
        .find(|entry| matches!(entry.command, StateCommand::DeleteStack { .. }))
        .expect("delete entry");
    assert_eq!(h.journal.head, delete_entry.parent);
}

#[test]
fn undo_of_pushed_delete_stack_reposts_as_creates() {
    let mut h = Harness::new();
    let board = h.board();
    let (stack, tasks) = seeded_stack(&mut h, board, 2);
    bind_stack_and_tasks(&mut h, stack, &tasks);
    h.exec(&StateCommand::DeleteStack { id: stack })
        .expect("deleted");
    // The delete reached the server: flip the pushed flag and retire
    // the entry's ops from the outbox (the R-U9 post-pass post-state:
    // completed ops leave the pending queue).
    let delete_entry_id = h.journal.head.expect("delete is the head");
    let mut j = h.disk.journal.clone();
    let entry = j
        .entries
        .iter_mut()
        .find(|entry| entry.id == delete_entry_id)
        .expect("delete entry");
    entry.pushed = true;
    let completed = entry.ops.clone();
    h.disk.journal = j;
    h.disk
        .outbox
        .retain(|pending| !completed.contains(&pending.op_id));
    h.sync();
    h.exec(&StateCommand::Undo).expect("undone");
    // Repost: a CreateStack op for the stack and a CreateTask op per
    // member; the entry's own ops are not re-failed (the server
    // completed them).
    assert!(
        h.disk.outbox.iter().any(
            |pending| matches!(pending.op, crate::outbox::LocalOp::CreateStack(s) if s == stack)
        )
    );
    for task in &tasks {
        assert!(h.disk.outbox.iter().any(
            |pending| matches!(pending.op, crate::outbox::LocalOp::CreateTask(t) if t == *task)
        ));
    }
    assert!(!h.disk.stacks[&stack].deleted);
}

/// The defensive leg of the C4 relaxation (2026-12-14) at stack grain:
/// a member tombstoned on a stamp strictly OLDER than the recorded
/// watermark still refuses typed, naming the member. (The test's
/// previous form pinned the old exact-equality law on an ABOVE-stamp
/// bump — a scenario the ruled law now reconciles by stamp, pinned by
/// `undo_of_a_deleted_stack_proceeds_after_an_in_window_task_delete`.)
/// Unreachable by tombstone-merge monotonicity — every merge maxes —
/// but the guard keeps the lower bound honest.
#[test]
fn undo_of_a_deleted_stack_refuses_when_a_member_stamp_stands_below_the_recorded() {
    let mut h = Harness::new();
    let board = h.board();
    let (stack, tasks) = seeded_stack(&mut h, board, 2);
    h.exec(&StateCommand::DeleteStack { id: stack })
        .expect("deleted");
    // A member's tombstone clock stands strictly below the recorded one.
    let member = tasks[0];
    let mut diverged = h.disk.tasks[&member].clone();
    diverged.clocks.deleted = ts(h.now - 10_000);
    h.disk.tasks.insert(member, diverged);
    h.sync();
    let head_before = h.journal.head;
    let err = h.exec(&StateCommand::Undo);
    assert!(matches!(
        err,
        Err(CommandError::TargetNoLongerInvertible {
            entity: crate::journal::JournalEntity::Task(entity),
            field: UndoField::Deleted,
        }) if entity == member
    ));
    // Atomicity: the whole line refuses, the head never moves.
    assert_eq!(h.journal.head, head_before);
    assert!(h.disk.stacks[&stack].deleted);
}

#[test]
fn undo_of_delete_stack_refuses_when_a_member_was_individually_restored() {
    let mut h = Harness::new();
    let board = h.board();
    let (stack, tasks) = seeded_stack(&mut h, board, 2);
    h.exec(&StateCommand::DeleteStack { id: stack })
        .expect("deleted");
    // One member takes its own recovery path: it resurrects live, and
    // the stack-delete entry's recorded tombstone stamp has diverged.
    // The head rewinds to the stack delete (a later line walk — the
    // undo targets the delete entry, not the member restore).
    let member = tasks[1];
    h.exec(&StateCommand::RestoreTask {
        id: member,
        resurrect: Box::new(h.disk.tasks[&member].clone()),
    })
    .expect("restored");
    assert!(!h.disk.tasks[&member].deleted);
    let delete_entry = h
        .journal
        .entries
        .iter()
        .find(|entry| matches!(entry.command, StateCommand::DeleteStack { .. }))
        .expect("delete entry");
    h.disk.journal.head = Some(delete_entry.id);
    h.sync();
    let head_before = h.journal.head;
    let err = h.exec(&StateCommand::Undo);
    assert!(matches!(
        err,
        Err(CommandError::TargetNoLongerInvertible {
            field: UndoField::Deleted,
            ..
        })
    ));
    assert_eq!(h.journal.head, head_before);
    assert!(h.disk.stacks[&stack].deleted, "no partial restore");
}

#[test]
fn restore_stack_on_a_live_stack_is_the_accepted_noop() {
    let mut h = Harness::new();
    let board = h.board();
    let (stack, _) = seeded_stack(&mut h, board, 1);
    let before = h.journal.entries.len();
    let outcome = h
        .exec(&StateCommand::RestoreStack { id: stack })
        .expect("accepted");
    assert_eq!(outcome, CommandOutcome::NoOp);
    assert_eq!(h.journal.entries.len(), before, "nothing journaled");
}

#[test]
fn restore_stack_then_undo_re_deletes_through_the_cascade() {
    let mut h = Harness::new();
    let board = h.board();
    let (stack, tasks) = seeded_stack(&mut h, board, 1);
    h.exec(&StateCommand::DeleteStack { id: stack })
        .expect("deleted");
    // Forward restore: the stack entity only — the member keeps its own
    // tombstone (the documented leniency).
    let outcome = h
        .exec(&StateCommand::RestoreStack { id: stack })
        .expect("restored");
    assert!(matches!(outcome, CommandOutcome::StackRestored { .. }));
    assert!(!h.disk.stacks[&stack].deleted);
    assert!(h.disk.tasks[&tasks[0]].deleted);
    // Undo re-deletes the stack through the ordinary cascade.
    h.exec(&StateCommand::Undo).expect("undone");
    assert!(h.disk.stacks[&stack].deleted);
    assert!(
        !h.disk.outbox.iter().any(
            |pending| matches!(pending.op, crate::outbox::LocalOp::DeleteStack(s) if s == stack)
        ),
        "the unbound re-delete retracts its own op"
    );
    // Redo re-plans the forward intent: the stack is restored again.
    h.exec(&StateCommand::Redo {
        consent: RedoConsent::None,
    })
    .expect("redone");
    assert!(!h.disk.stacks[&stack].deleted);
}

#[test]
fn a_new_edit_after_stack_restores_forks_and_the_old_redo_path_dies() {
    let mut h = Harness::new();
    let board = h.board();
    let (stack, _) = seeded_stack(&mut h, board, 1);
    h.exec(&StateCommand::DeleteStack { id: stack })
        .expect("deleted");
    h.exec(&StateCommand::Undo).expect("undone");
    // The new edit forks the line; the delete's redo path dies.
    h.exec(&StateCommand::RenameStack {
        id: stack,
        new_title: "renamed".into(),
    })
    .expect("renamed");
    let err = h.exec(&StateCommand::Redo {
        consent: RedoConsent::None,
    });
    assert!(matches!(err, Err(CommandError::NothingToRedo)));
}

#[test]
fn stack_delete_and_restore_entries_carry_the_board_tag() {
    let mut h = Harness::new();
    let board = h.board();
    let (stack, _) = seeded_stack(&mut h, board, 1);
    h.exec(&StateCommand::DeleteStack { id: stack })
        .expect("deleted");
    h.exec(&StateCommand::RestoreStack { id: stack })
        .expect("restored");
    for command in h.journal.entries.iter().rev() {
        match command.command {
            StateCommand::DeleteStack { .. } | StateCommand::RestoreStack { .. } => {
                assert_eq!(command.board, Some(board));
            }
            _ => {}
        }
    }
}

#[test]
fn undo_of_delete_stack_refuses_when_the_stack_row_gone() {
    let mut h = Harness::new();
    let board = h.board();
    let (stack, _tasks) = seeded_stack(&mut h, board, 1);
    h.exec(&StateCommand::DeleteStack { id: stack })
        .expect("deleted");
    // The stack row is hard-removed (an external sweep / eviction).
    h.disk.stacks.remove(&stack);
    h.sync();
    let err = h.exec(&StateCommand::Undo);
    assert!(matches!(
        err,
        Err(CommandError::TargetNoLongerInvertible {
            field: UndoField::Deleted,
            ..
        })
    ));
}

// ---- the wave-1 board-edit inverses (#357, design §2.1) -------------------

#[test]
fn undo_of_rename_board_restores_title_and_clocks() {
    let mut h = Harness::new();
    let board = h.board();
    let pre = h.disk.boards[&board].clone();
    h.exec(&StateCommand::RenameBoard {
        board,
        title: "renamed".into(),
    })
    .expect("renamed");
    let stamped = h.disk.boards[&board].clocks.title;
    h.exec(&StateCommand::Undo).expect("undone");
    let after = &h.disk.boards[&board];
    // The pre-value is restored verbatim; the inverse is a fresh edit
    // (D-U2), so the field clock re-stamps past the verb's own stamp.
    assert_eq!(after.title, pre.title);
    assert_ne!(after.clocks.title, stamped);
    // Nothing else on the board moved.
    assert_eq!(after.color, pre.color);
    assert_eq!(after.clocks.color, pre.clocks.color);
    assert_eq!(after.archived, pre.archived);
    assert_eq!(after.clocks.archived, pre.clocks.archived);
    assert_eq!(after.remote, pre.remote);
}

#[test]
fn undo_of_set_board_color_restores_color() {
    let mut h = Harness::new();
    let board = h.board();
    let pre = h.disk.boards[&board].clone();
    h.exec(&StateCommand::SetBoardColor {
        board,
        color: crate::entities::Color::new("ff0000"),
    })
    .expect("recolor");
    h.exec(&StateCommand::Undo).expect("undone");
    let after = &h.disk.boards[&board];
    // The color value restores; the inverse re-stamps the color clock
    // fresh (D-U2), so only the untouched fields stay clock-equal.
    assert_eq!(after.color, pre.color);
    assert_eq!(after.title, pre.title);
    assert_eq!(after.clocks.title, pre.clocks.title);
    assert_eq!(after.archived, pre.archived);
    assert_eq!(after.clocks.archived, pre.clocks.archived);
}

#[test]
fn undo_of_set_board_archived_restores_flag() {
    let mut h = Harness::new();
    let board = h.board();
    let pre = h.disk.boards[&board].clone();
    h.exec(&StateCommand::SetBoardArchived {
        board,
        archived: true,
    })
    .expect("archived");
    h.exec(&StateCommand::Undo).expect("undone");
    let after = &h.disk.boards[&board];
    // The flag restores; the archived clock re-stamps fresh (D-U2),
    // so only the untouched fields stay clock-equal.
    assert!(!after.archived);
    assert_eq!(after.title, pre.title);
    assert_eq!(after.clocks.title, pre.clocks.title);
    assert_eq!(after.color, pre.color);
    assert_eq!(after.clocks.color, pre.clocks.color);
}

#[test]
fn board_edit_undo_refuses_on_newer_foreign_write() {
    let mut h = Harness::new();
    let board = h.board();
    h.exec(&StateCommand::RenameBoard {
        board,
        title: "renamed".into(),
    })
    .expect("renamed");
    // A third-party write to the same field after the verb (a fold
    // adopt of a newer remote row) — the undo's watermark check must
    // refuse typed and leave the row standing.
    let foreign = h.disk.boards.get_mut(&board).expect("board present");
    foreign.clocks.title = ts(9_999_999);
    foreign.title = "foreign".into();
    h.sync();
    let err = h.exec(&StateCommand::Undo);
    assert!(matches!(
        err,
        Err(CommandError::TargetNoLongerInvertible {
            entity: JournalEntity::Board(_),
            field: UndoField::Title,
            ..
        })
    ));
    assert_eq!(h.disk.boards[&board].title, "foreign");
}

#[test]
fn board_edit_undo_redo_round_trip_restores_the_edit() {
    let mut h = Harness::new();
    let board = h.board();
    h.exec(&StateCommand::RenameBoard {
        board,
        title: "renamed".into(),
    })
    .expect("renamed");
    h.exec(&StateCommand::Undo).expect("undone");
    assert_eq!(h.disk.boards[&board].title, "board");
    let outcome = h
        .exec(&StateCommand::Redo {
            consent: RedoConsent::None,
        })
        .expect("redone");
    assert!(matches!(outcome, CommandOutcome::Redone { .. }));
    assert_eq!(h.disk.boards[&board].title, "renamed");
}

/// The no-migration law (design §2.1): a legacy persisted entry that
/// recorded `NotUndoable(BoardCeremony)` for one of the reclassified
/// verbs decodes unchanged and keeps refusing — the entry's *stored*
/// facts are the oracle, never a fresh classification.
#[test]
fn legacy_ceremony_entry_for_a_board_edit_still_refuses() {
    let mut h = Harness::new();
    let board = h.board();
    let entry = JournalEntry {
        id: h.ids.new_journal_id(),
        parent: h.journal.head,
        command: StateCommand::RenameBoard {
            board,
            title: "renamed".into(),
        },
        facts: UndoFacts::NotUndoable(NotUndoableReason::BoardCeremony),
        ops: Vec::new(),
        pushed: false,
        board: Some(board),
        created_at: ts(1_000_060),
    };
    let id = entry.id;
    h.journal.entries.push(entry);
    h.journal.head = Some(id);
    h.sync();
    let err = h.exec(&StateCommand::Undo);
    assert!(matches!(
        err,
        Err(CommandError::TargetNotUndoable(
            NotUndoableReason::BoardCeremony
        ))
    ));
}

/// The no-migration law (D8) for the delete recovery reclassification
/// (#357/#980): a persisted entry that recorded
/// `NotUndoable(BoardCeremony)` for `DeleteBoard` decodes unchanged and
/// keeps refusing — undo target resolution reads the entry's stored
/// facts, never a fresh classification.
#[test]
fn legacy_ceremony_entry_for_delete_board_still_refuses() {
    let mut h = Harness::new();
    let board = h.board();
    let entry = JournalEntry {
        id: h.ids.new_journal_id(),
        parent: h.journal.head,
        command: StateCommand::DeleteBoard { board },
        facts: UndoFacts::NotUndoable(NotUndoableReason::BoardCeremony),
        ops: Vec::new(),
        pushed: false,
        board: Some(board),
        created_at: ts(1_000_060),
    };
    let id = entry.id;
    h.journal.entries.push(entry);
    h.journal.head = Some(id);
    h.sync();
    let err = h.exec(&StateCommand::Undo);
    assert!(matches!(
        err,
        Err(CommandError::TargetNotUndoable(
            NotUndoableReason::BoardCeremony
        ))
    ));
}

// ---- the wave-1 delete recovery inverses (#357/#980, design §2.2) -------

/// Seeds a bound board: the board row carries a remote binding, the
/// stack and its tasks carry remote refs, the standing create ops are
/// cleared (the pushed/bound seed shape — `bind_stack_and_tasks`
/// extended to the board row).
fn bind_board(
    h: &mut Harness,
    board: crate::ids::BoardId,
    stack: crate::ids::StackId,
    tasks: &[crate::ids::TaskId],
) {
    let mut bound = h.disk.boards[&board].clone();
    bound.remote = Some(crate::ids::RemoteBoardBinding {
        connector: crate::ids::ConnectorId::from("test"),
        board: crate::ids::RemoteBoardId::deck(7),
    });
    h.disk.boards.insert(board, bound);
    bind_stack_and_tasks(h, stack, tasks);
}

/// The C4 boundary tamper: forges a tombstone stamp strictly past the
/// harness clock (a foreign write / push echo that outruns the recorded
/// watermark) and drags the harness clock past it, so the undo's own
/// tick lands strictly later and its fresh restore stamp is the LWW
/// winner. Returns the forged instant.
fn forge_later_deleted_stamp(h: &mut Harness) -> chrono::DateTime<chrono::Utc> {
    let forged = ts(h.now + 9_999);
    h.now += 9_999;
    forged
}

#[test]
#[allow(clippy::too_many_lines)] // one composite journey: seed, delete, undo, per-leg asserts
fn undo_of_delete_board_restores_subtree_pre_push() {
    let mut h = Harness::new();
    let board = h.board();
    let (stack, tasks) = seeded_stack(&mut h, board, 2);
    let label = h.label(board);
    let task = tasks[0];
    h.exec(&StateCommand::AssignLabel { task, label })
        .expect("assigned");
    let rule_id = {
        h.exec(&StateCommand::AddReminderRule {
            task,
            offset: crate::reminders::ReminderOffset::before(chrono::TimeDelta::minutes(-30))
                .expect("valid"),
            at: None,
            insistence: crate::reminders::Insistence::Normal,
        })
        .expect("rule");
        *h.disk.reminders.rules.keys().next().expect("rule row")
    };
    // A bound board (the pushed-shape seed): the pre-push undo must
    // keep the binding (R9c — the remote never heard the delete).
    bind_board(&mut h, board, stack, &tasks);
    // A queued op of a live child: the forward delete cancels it, and
    // the undo must NOT resurrect it (OD-2: cancelled stays cancelled).
    h.exec(&StateCommand::UpdateTask {
        id: tasks[1],
        changes: crate::messages::TaskChanges {
            title: Some("edited".into()),
            ..Default::default()
        },
    })
    .expect("edited");
    let child_op = h
        .outbox
        .iter()
        .find(|op| matches!(op.op, crate::outbox::LocalOp::UpdateTask(t) if t == tasks[1]))
        .map(|op| op.op_id)
        .expect("a queued child op");
    let pre_board = h.disk.boards[&board].clone();
    let pre_stack = h.disk.stacks[&stack].clone();
    let pre_tasks: Vec<_> = tasks.iter().map(|t| h.disk.tasks[t].clone()).collect();
    let pre_label = h.disk.labels[&label].clone();
    let pre_rule = h.disk.reminders.rules[&rule_id].clone();

    // The delete and the undo run as one author (device A): the C1
    // author-stamp pin needs the acting identity to be visible.
    let author = crate::ids::AuthorId::from_uuid(uuid::Uuid::from_u128(0xA11CE));
    h.exec_with_author(Some(author), &StateCommand::DeleteBoard { board })
        .expect("deleted");
    let delete_op = h
        .outbox
        .iter()
        .find(|op| matches!(op.op, crate::outbox::LocalOp::DeleteBoard(b) if b == board))
        .map(|op| op.op_id)
        .expect("the delete wire intent");

    let outcome = h
        .exec_with_author(Some(author), &StateCommand::Undo)
        .expect("undone");
    let crate::command::CommandOutcome::UndoneBoardRestored {
        board: restored_board,
        bound,
        ..
    } = outcome
    else {
        panic!("expected UndoneBoardRestored, got {outcome:?}");
    };
    assert_eq!(restored_board, board);
    assert!(bound, "a pre-push undo keeps the binding (R9c)");
    // The board row is live again: its VALUES stay verbatim from the
    // pre-image (the narrowed D-3 law) while the liveness stamps
    // re-mint fresh (C1, 2026-12-14 — a verbatim clock is a live row
    // dressed in a dead clock, and every LWW layer reads the clock).
    let mut expected_board = pre_board.clone();
    expected_board.clocks.deleted = ts(h.now);
    expected_board.authors.deleted = Some(author);
    assert_ne!(
        expected_board.clocks.deleted, pre_board.clocks.deleted,
        "the board's tombstone clock re-stamps fresh (C1)"
    );
    assert_eq!(h.disk.boards[&board], expected_board);
    let mut expected_stack = pre_stack.clone();
    expected_stack.deleted = false;
    expected_stack.clocks.deleted = h.disk.stacks[&stack].clocks.deleted;
    // The stack restore verb resurrects the STORED tombstone row: its
    // author slot rides the forward cascade's stamp (stale-Some), the
    // clocks slot re-stamps (plan §1.3).
    expected_stack.authors.deleted = Some(author);
    assert_ne!(
        expected_stack.clocks.deleted, pre_stack.clocks.deleted,
        "the tombstone clock re-stamps fresh (the resurrection signal)"
    );
    assert_eq!(h.disk.stacks[&stack], expected_stack);
    for (i, task_id) in tasks.iter().enumerate() {
        let mut expected = pre_tasks[i].clone();
        expected.deleted = false;
        expected.clocks.deleted = h.disk.tasks[task_id].clocks.deleted;
        assert_ne!(expected.clocks.deleted, pre_tasks[i].clocks.deleted);
        assert_eq!(&h.disk.tasks[task_id], &expected);
    }
    let mut expected_label = pre_label.clone();
    expected_label.deleted = false;
    expected_label.clocks.deleted = h.disk.labels[&label].clocks.deleted;
    expected_label.authors.deleted = Some(author);
    assert_eq!(h.disk.labels[&label], expected_label);
    // Rules resurrect action-level: VERBATIM (the #900 D-3 law — no
    // re-stamp; rules carry no clock stamps at all).
    assert_eq!(h.disk.reminders.rules[&rule_id], pre_rule);
    // The outbox: the delete op retracted, exactly ONE flush re-queued
    // (OD-2), no per-child ops — the cancelled child op stays cancelled.
    assert!(
        !h.outbox
            .iter()
            .any(|op| matches!(op.op, crate::outbox::LocalOp::DeleteBoard(_)))
    );
    assert!(
        !h.outbox
            .iter()
            .any(|op| matches!(op.op, crate::outbox::LocalOp::CreateTask(_))),
        "no re-POST create ops ride the pre-push undo"
    );
    let flushes: Vec<_> = h
        .outbox
        .iter()
        .filter(|op| matches!(op.op, crate::outbox::LocalOp::FlushBoardAppData(b) if b == board))
        .collect();
    assert_eq!(flushes.len(), 1, "exactly one flush re-queued (OD-2)");
    assert!(
        !h.outbox.iter().any(|op| op.op_id == child_op),
        "the cancelled child op stays cancelled"
    );
    assert!(
        !h.outbox.iter().any(|op| op.op_id == delete_op),
        "the delete wire intent is retracted"
    );
}

#[test]
fn undo_of_pushed_delete_board_restores_unbound() {
    let mut h = Harness::new();
    let board = h.board();
    let (stack, tasks) = seeded_stack(&mut h, board, 2);
    let label = h.label(board);
    let task = tasks[0];
    let rule_id = {
        h.exec(&StateCommand::AddReminderRule {
            task,
            offset: crate::reminders::ReminderOffset::before(chrono::TimeDelta::minutes(-30))
                .expect("valid"),
            at: None,
            insistence: crate::reminders::Insistence::Normal,
        })
        .expect("rule");
        *h.disk.reminders.rules.keys().next().expect("rule row")
    };
    bind_board(&mut h, board, stack, &tasks);
    let pre_board = h.disk.boards[&board].clone();
    let pre_stack = h.disk.stacks[&stack].clone();
    let pre_tasks: Vec<_> = tasks.iter().map(|t| h.disk.tasks[t].clone()).collect();
    let pre_label = h.disk.labels[&label].clone();
    let pre_rule = h.disk.reminders.rules[&rule_id].clone();

    h.exec(&StateCommand::DeleteBoard { board })
        .expect("deleted");
    // The push boundary lands: the delete op was delivered (the R-U9
    // pass flips the flag; the op left the outbox).
    {
        let entry = h.disk.journal.entries.last_mut().expect("the delete entry");
        entry.pushed = true;
    }
    h.disk
        .outbox
        .retain(|op| !matches!(op.op, crate::outbox::LocalOp::DeleteBoard(b) if b == board));
    h.sync();

    let outcome = h.exec(&StateCommand::Undo).expect("undone");
    let crate::command::CommandOutcome::UndoneBoardRestored {
        board: restored_board,
        bound,
        ..
    } = outcome
    else {
        panic!("expected UndoneBoardRestored, got {outcome:?}");
    };
    assert_eq!(restored_board, board);
    assert!(!bound, "a pushed undo restores the board UNBOUND (OD-1)");
    assert!(h.disk.boards[&board].remote.is_none());
    // The subtree is live again: the board row keeps the pre-image's
    // values verbatim (remote cleared by the pushed posture; stale
    // child refs ride verbatim too — inert under an unbound board)
    // and its liveness stamps re-mint fresh (C1, 2026-12-14).
    let mut board_row = pre_board.clone();
    board_row.remote = None;
    board_row.clocks.deleted = ts(h.now);
    assert_ne!(
        board_row.clocks.deleted, pre_board.clocks.deleted,
        "the board's tombstone clock re-stamps fresh (C1)"
    );
    assert_eq!(h.disk.boards[&board], board_row);
    let mut expected_stack = pre_stack.clone();
    expected_stack.deleted = false;
    expected_stack.clocks.deleted = h.disk.stacks[&stack].clocks.deleted;
    assert_eq!(h.disk.stacks[&stack], expected_stack);
    for (i, task_id) in tasks.iter().enumerate() {
        let mut expected = pre_tasks[i].clone();
        expected.deleted = false;
        expected.clocks.deleted = h.disk.tasks[task_id].clocks.deleted;
        assert_eq!(&h.disk.tasks[task_id], &expected);
    }
    let mut expected_label = pre_label.clone();
    expected_label.deleted = false;
    expected_label.clocks.deleted = h.disk.labels[&label].clocks.deleted;
    assert_eq!(h.disk.labels[&label], expected_label);
    assert_eq!(h.disk.reminders.rules[&rule_id], pre_rule);
    // Zero board-scoped remote ops (the unbound posture, OD-1): no
    // re-POST creates, no flush — only the rule resurrects'
    // UpdateAppData document triggers may ride.
    assert!(
        h.outbox
            .iter()
            .all(|op| matches!(op.op, crate::outbox::LocalOp::UpdateAppData(_))),
        "a post-push undo plans no board-scoped remote ops"
    );
    assert!(
        h.outbox
            .iter()
            .any(|op| matches!(op.op, crate::outbox::LocalOp::UpdateAppData(t) if t == task)),
        "the rule's document trigger survives"
    );
}

/// S4a inverted (the C4 relaxation, 2026-12-14, ruling OD-C): a foreign
/// write that moves the board's tombstone stamp past the recorded
/// watermark no longer refuses the undo — the composite restore
/// proceeds and its fresh stamp reverses the newer tombstone by LWW.
/// The old exact-equality guard refused here forever with no recovery
/// path (the divergence trap the operator explicitly replaced).
#[test]
fn undo_of_delete_board_reverses_a_newer_foreign_board_stamp() {
    let mut h = Harness::new();
    let board = h.board();
    let (stack, tasks) = seeded_stack(&mut h, board, 1);
    h.exec(&StateCommand::DeleteBoard { board })
        .expect("deleted");
    // A third-party write moves the tombstone's deleted clock.
    let mut diverged = h.disk.boards[&board].clone();
    diverged.clocks.deleted = forge_later_deleted_stamp(&mut h);
    h.disk.boards.insert(board, diverged);
    h.sync();

    let outcome = h
        .exec(&StateCommand::Undo)
        .expect("an at-or-above stamp no longer refuses (C4)");
    let crate::command::CommandOutcome::UndoneBoardRestored {
        board: restored_board,
        ..
    } = outcome
    else {
        panic!("expected UndoneBoardRestored, got {outcome:?}");
    };
    assert_eq!(restored_board, board);
    // The board is live again on the undo's own fresh stamp — the
    // reversal — and the subtree is restored.
    assert!(!h.disk.boards[&board].deleted);
    assert_eq!(h.disk.boards[&board].clocks.deleted, ts(h.now));
    assert!(!h.disk.stacks[&stack].deleted);
    assert!(!h.disk.tasks[&tasks[0]].deleted);
    assert_eq!(h.disk.stacks[&stack].title, "stack");
}

// ---- the 2026-12-14 board-delete undo restamp batch (C1+C4, #1617/#1645)

/// S4a (the C4 relaxation): a peer's in-window delete of ONE member —
/// its tombstone stamp strictly past the recorded watermark — no longer
/// bricks the composite undo. The walk proceeds (at-or-above) and the
/// restore's fresh stamps reverse the peer delete at the fold (ruling
/// OD-C); the old exact-equality guard refused forever.
#[test]
fn undo_of_delete_board_proceeds_after_an_in_window_child_delete() {
    let mut h = Harness::new();
    let board = h.board();
    let (stack, tasks) = seeded_stack(&mut h, board, 2);
    h.exec(&StateCommand::DeleteBoard { board })
        .expect("deleted");
    // The peer's tombstone lands on one member before the undo.
    let mut diverged = h.disk.tasks[&tasks[0]].clone();
    diverged.clocks.deleted = forge_later_deleted_stamp(&mut h);
    h.disk.tasks.insert(tasks[0], diverged);
    h.sync();

    let outcome = h
        .exec(&StateCommand::Undo)
        .expect("an at-or-above member stamp no longer refuses (C4)");
    let crate::command::CommandOutcome::UndoneBoardRestored {
        board: restored, ..
    } = outcome
    else {
        panic!("expected UndoneBoardRestored, got {outcome:?}");
    };
    assert_eq!(restored, board);
    // The whole subtree is live again; the tampered member rides the
    // restore verb's fresh stamp — the LWW reversal of the peer delete.
    assert!(!h.disk.boards[&board].deleted);
    assert_eq!(h.disk.boards[&board].clocks.deleted, ts(h.now));
    assert!(!h.disk.stacks[&stack].deleted);
    for task in &tasks {
        assert!(!h.disk.tasks[task].deleted);
    }
    assert_eq!(h.disk.tasks[&tasks[0]].clocks.deleted, ts(h.now));
}

/// The Deck echo defect (report §3.2): a delete-push echo whose
/// `last_modified` outran the local delete stamp advanced the board's
/// `clocks.deleted` past the recorded watermark, and the old
/// exact-equality guard refused the pushed-case undo forever. C4 admits
/// at-or-above: the undo proceeds and restores unbound (OD-1).
#[test]
fn pushed_undo_of_delete_board_proceeds_after_an_echo_advanced_stamp() {
    let mut h = Harness::new();
    let board = h.board();
    let (stack, tasks) = seeded_stack(&mut h, board, 2);
    let label = h.label(board);
    let rule_task = tasks[0];
    let rule_id = {
        h.exec(&StateCommand::AddReminderRule {
            task: rule_task,
            offset: crate::reminders::ReminderOffset::before(chrono::TimeDelta::minutes(-30))
                .expect("valid"),
            at: None,
            insistence: crate::reminders::Insistence::Normal,
        })
        .expect("rule");
        *h.disk.reminders.rules.keys().next().expect("rule row")
    };
    bind_board(&mut h, board, stack, &tasks);
    let pre_board = h.disk.boards[&board].clone();
    let pre_stack = h.disk.stacks[&stack].clone();
    let pre_label = h.disk.labels[&label].clone();
    let pre_rule = h.disk.reminders.rules[&rule_id].clone();

    h.exec(&StateCommand::DeleteBoard { board })
        .expect("deleted");
    // The push boundary lands: the delete op was delivered (the R-U9
    // pass flips the flag; the op left the outbox).
    {
        let entry = h.disk.journal.entries.last_mut().expect("the delete entry");
        entry.pushed = true;
    }
    h.disk
        .outbox
        .retain(|op| !matches!(op.op, crate::outbox::LocalOp::DeleteBoard(b) if b == board));
    // The echo advances the tombstone past the recorded stamp the way
    // `adopt_board_after_delete_push` would (merge.rs): the deleted
    // clock maxes to the echo's `last_modified` and the binding clears.
    let mut echoed = h.disk.boards[&board].clone();
    let echo_stamp = forge_later_deleted_stamp(&mut h);
    echoed.clocks.deleted = echo_stamp;
    echoed.remote = None;
    echoed.remote_seen = Some(echo_stamp);
    h.disk.boards.insert(board, echoed);
    h.sync();

    let outcome = h
        .exec(&StateCommand::Undo)
        .expect("an echo-advanced stamp no longer refuses (C4)");
    let crate::command::CommandOutcome::UndoneBoardRestored {
        board: restored,
        bound,
        ..
    } = outcome
    else {
        panic!("expected UndoneBoardRestored, got {outcome:?}");
    };
    assert_eq!(restored, board);
    assert!(!bound, "a pushed undo restores the board UNBOUND (OD-1)");
    let mut expected_board = pre_board.clone();
    expected_board.remote = None;
    expected_board.clocks.deleted = ts(h.now);
    assert_eq!(h.disk.boards[&board], expected_board);
    let mut expected_stack = pre_stack.clone();
    expected_stack.deleted = false;
    expected_stack.clocks.deleted = h.disk.stacks[&stack].clocks.deleted;
    assert_eq!(h.disk.stacks[&stack], expected_stack);
    let mut expected_label = pre_label.clone();
    expected_label.deleted = false;
    expected_label.clocks.deleted = h.disk.labels[&label].clocks.deleted;
    assert_eq!(h.disk.labels[&label], expected_label);
    for task in &tasks {
        assert!(!h.disk.tasks[task].deleted);
    }
    assert_eq!(h.disk.reminders.rules[&rule_id], pre_rule);
}

/// The honest live-row refusal keeps its shape under C4: with the
/// delete entry still the head, a board row that is live again — the
/// repeat-undo / concurrent-restore state (a peer's wire undelete
/// landed through sync) — has nothing left to undo and refuses typed
/// with zero actions. The board-row twin of the child tombstone-stand
/// pins below.
#[test]
fn undo_of_delete_board_refuses_when_the_board_is_already_live() {
    let mut h = Harness::new();
    let board = h.board();
    let (stack, tasks) = seeded_stack(&mut h, board, 1);
    h.exec(&StateCommand::DeleteBoard { board })
        .expect("deleted");
    // The row is live again while the delete entry is still the head
    // (the peer-restore posture; the repeat-undo state's row shape).
    let mut resurrected = h.disk.boards[&board].clone();
    resurrected.deleted = false;
    h.disk.boards.insert(board, resurrected);
    h.sync();
    let live_state = h.disk.clone();

    let err = h
        .exec(&StateCommand::Undo)
        .expect_err("the live board row refuses the undo");
    assert!(matches!(
        err,
        CommandError::TargetNoLongerInvertible {
            entity: crate::journal::JournalEntity::Board(entity),
            field: crate::journal::UndoField::Deleted,
        } if entity == board
    ));
    // Zero actions: the live state stood untouched.
    assert_eq!(h.disk.boards[&board], live_state.boards[&board]);
    assert_eq!(h.disk.stacks[&stack], live_state.stacks[&stack]);
    assert_eq!(h.disk.tasks[&tasks[0]], live_state.tasks[&tasks[0]]);
}

/// The absent-row refusal keeps its shape under C4: a hard-removed
/// board row (an external sweep / eviction) has nothing to restore —
/// typed refusal, the same variant.
#[test]
fn undo_of_delete_board_refuses_when_the_board_row_is_absent() {
    let mut h = Harness::new();
    let board = h.board();
    h.exec(&StateCommand::DeleteBoard { board })
        .expect("deleted");
    // The board row is hard-removed (an external sweep / eviction).
    h.disk.boards.remove(&board);
    h.sync();
    let err = h.exec(&StateCommand::Undo);
    assert!(matches!(
        err,
        Err(CommandError::TargetNoLongerInvertible {
            entity: crate::journal::JournalEntity::Board(entity),
            field: crate::journal::UndoField::Deleted,
        }) if entity == board
    ));
}

/// The `DeletedStack` twin of the in-window member delete (C4): one
/// member's tombstone stamp strictly past the recorded watermark no
/// longer bricks the stack composite — the walk proceeds at-or-above
/// and the restore's fresh stamps reverse the peer delete (ruling
/// OD-C); the old exact-equality guard refused forever.
#[test]
fn undo_of_a_deleted_stack_proceeds_after_an_in_window_task_delete() {
    let mut h = Harness::new();
    let board = h.board();
    let (stack, tasks) = seeded_stack(&mut h, board, 2);
    h.exec(&StateCommand::DeleteStack { id: stack })
        .expect("deleted");
    // The peer's tombstone lands on one member before the undo.
    let mut diverged = h.disk.tasks[&tasks[0]].clone();
    diverged.clocks.deleted = forge_later_deleted_stamp(&mut h);
    h.disk.tasks.insert(tasks[0], diverged);
    h.sync();

    h.exec(&StateCommand::Undo)
        .expect("an at-or-above member stamp no longer refuses (C4)");
    assert!(!h.disk.stacks[&stack].deleted);
    for task in &tasks {
        assert!(!h.disk.tasks[task].deleted);
    }
    assert_eq!(h.disk.tasks[&tasks[0]].clocks.deleted, ts(h.now));
    assert_eq!(h.disk.stacks[&stack].title, "stack");
}

/// The undo → redo → undo consequence (the pair-of-laws posture,
/// design §5 risk 5): the redo re-runs the delete cascade with FRESH
/// tombstone stamps on the re-adopted entry (no new journal node — the
/// recorded watermark stays the original delete's), so the row stands
/// tombstoned on a stamp strictly above the recorded one. Under the
/// new C4 law the second undo proceeds; the old exact-equality guard
/// refused it permanently.
#[test]
fn undo_after_a_redo_proceeds_on_the_redos_own_stamps() {
    let mut h = Harness::new();
    let board = h.board();
    let (stack, tasks) = seeded_stack(&mut h, board, 2);
    h.exec(&StateCommand::DeleteBoard { board })
        .expect("deleted");
    let delete_entry = h.journal.head.expect("the delete entry");
    let delete_stamp = h.disk.boards[&board].clocks.deleted;
    h.exec(&StateCommand::Undo).expect("undone");
    assert!(!h.disk.boards[&board].deleted);

    // The redo re-arms the consent ceremony; the confirmed exit
    // re-runs the cascade with fresh stamps and re-adopts the entry.
    let outcome = h
        .exec(&StateCommand::Redo {
            consent: RedoConsent::Confirmed,
        })
        .expect("the confirmed redo commits");
    let CommandOutcome::Redone { entry } = outcome else {
        panic!("expected Redone, got {outcome:?}");
    };
    assert_eq!(entry, delete_entry, "the redo branch is adopted");
    assert!(h.disk.boards[&board].deleted, "the cascade re-ran");
    assert_ne!(
        h.disk.boards[&board].clocks.deleted, delete_stamp,
        "the re-delete stamps a fresh tombstone clock"
    );

    // The second undo: the row is tombstoned on the redo's own stamp
    // (≥ the recorded watermark) — the walk proceeds.
    let outcome = h
        .exec(&StateCommand::Undo)
        .expect("an at-or-above stamp on the re-adopted entry proceeds (C4)");
    let crate::command::CommandOutcome::UndoneBoardRestored {
        board: restored, ..
    } = outcome
    else {
        panic!("expected UndoneBoardRestored, got {outcome:?}");
    };
    assert_eq!(restored, board);
    assert!(!h.disk.boards[&board].deleted);
    assert_eq!(h.disk.boards[&board].clocks.deleted, ts(h.now));
    assert!(!h.disk.stacks[&stack].deleted);
    for task in &tasks {
        assert!(!h.disk.tasks[task].deleted);
    }
}

#[test]
#[allow(clippy::too_many_lines)] // both OD-3 exits asserted in one journey
fn redo_of_undone_delete_board_re_arms_the_confirm() {
    let mut h = Harness::new();
    let board = h.board();
    let (stack, tasks) = seeded_stack(&mut h, board, 2);
    let label = h.label(board);
    bind_board(&mut h, board, stack, &tasks);
    let live_title = h.disk.stacks[&stack].title.clone();
    h.exec(&StateCommand::DeleteBoard { board })
        .expect("deleted");
    let delete_entry = h.journal.head.expect("the delete entry");
    h.exec(&StateCommand::Undo).expect("undone");
    assert!(!h.disk.boards[&board].deleted);
    let head_before = h.journal.head;
    let outbox_before = h.outbox.len();

    // The cancel exit: the redo reflex re-arms the ceremony, refuses
    // typed, dispatches nothing, and leaves the redo entry on the
    // stack (the pointer advances only on committed commands).
    let err = h.exec(&StateCommand::Redo {
        consent: RedoConsent::None,
    });
    assert!(matches!(
        err,
        Err(CommandError::RedoConfirmationRequired { entry, stacks: 1, tasks: 2, labels: 1, bound: true, .. })
            if entry == delete_entry && head_before.is_some()
    ));
    assert!(!h.disk.boards[&board].deleted, "cancel dispatches nothing");
    assert_eq!(h.disk.stacks[&stack].title, live_title);
    assert!(!h.disk.labels[&label].deleted);
    assert_eq!(h.journal.head, head_before, "the pointer never moved");
    assert_eq!(h.outbox.len(), outbox_before, "the outbox never moved");
    // The refusal is repeatable (a later redo attempt re-arms again).
    assert!(matches!(
        h.exec(&StateCommand::Redo {
            consent: RedoConsent::None
        }),
        Err(CommandError::RedoConfirmationRequired { .. })
    ));

    // The confirm exit: the cascade re-runs with FRESH tombstone
    // clocks and the redo branch is adopted (the pointer advances
    // onto the original entry).
    let pre_redo_clocks = h.disk.boards[&board].clocks.deleted;
    let outcome = h
        .exec(&StateCommand::Redo {
            consent: RedoConsent::Confirmed,
        })
        .expect("the confirmed redo commits");
    let CommandOutcome::Redone { entry } = outcome else {
        panic!("expected Redone, got {outcome:?}");
    };
    assert_eq!(entry, delete_entry, "the redo branch is adopted");
    assert!(h.disk.boards[&board].deleted, "the cascade re-ran");
    assert_ne!(
        h.disk.boards[&board].clocks.deleted, pre_redo_clocks,
        "the re-delete stamps a fresh tombstone clock"
    );
    assert!(h.disk.stacks[&stack].deleted);
    assert!(h.disk.labels[&label].deleted);
    // The re-delete's wire intent rides the outbox (the D-U2 flip).
    assert!(
        h.outbox
            .iter()
            .any(|op| matches!(op.op, crate::outbox::LocalOp::DeleteBoard(b) if b == board))
    );
}

#[test]
fn redo_refusal_scope_facts_match_the_forward_precount() {
    let mut h = Harness::new();
    let board = h.board();
    let (stack, tasks) = seeded_stack(&mut h, board, 2);
    let _label = h.label(board);
    bind_board(&mut h, board, stack, &tasks);
    // One queued doomed op: the forward delete cancels it; the redo
    // pre-count names it.
    h.exec(&StateCommand::UpdateTask {
        id: tasks[0],
        changes: crate::messages::TaskChanges {
            title: Some("edited".into()),
            ..Default::default()
        },
    })
    .expect("edited");
    h.exec(&StateCommand::DeleteBoard { board })
        .expect("deleted");
    h.exec(&StateCommand::Undo).expect("undone");
    // The undo's own flush re-queue is the one pending op.
    let err = h.exec(&StateCommand::Redo {
        consent: RedoConsent::None,
    });
    assert!(matches!(
        err,
        Err(CommandError::RedoConfirmationRequired {
            stacks: 1,
            tasks: 2,
            labels: 1,
            pending_ops: 1,
            bound: true,
            ..
        })
    ));
}

// ---- the proptest corpus (#356) -------------------------------------------

use crate::test_support::proptest_config;
use proptest::prelude::*;

proptest! {
    #![proptest_config(proptest_config(16))]

    /// P1: undo of a stack delete either refuses typed or restores
    /// exactly the entry's own pre-image set — the stack and its N
    /// members — leaving the board (and everything else) untouched.
    #[test]
    fn undo_delete_stack_restores_exactly_the_cascade(
        n in 1usize..=4,
        bind in proptest::bool::ANY,
    ) {
        let mut h = Harness::new();
        let board = h.board();
        let (stack, tasks) = seeded_stack(&mut h, board, n);
        if bind {
            bind_stack_and_tasks(&mut h, stack, &tasks);
        }
        let board_before = h.disk.boards[&board].clone();
        let pre_titles: Vec<String> =
            tasks.iter().map(|t| h.disk.tasks[t].title.clone()).collect();
        h.exec(&StateCommand::DeleteStack { id: stack }).expect("deleted");
        match h.exec(&StateCommand::Undo) {
            Ok(_) => {
                prop_assert!(!h.disk.stacks[&stack].deleted);
                for (i, task) in tasks.iter().enumerate() {
                    prop_assert!(!h.disk.tasks[task].deleted);
                    prop_assert_eq!(&h.disk.tasks[task].title, &pre_titles[i]);
                }
                prop_assert_eq!(&h.disk.boards[&board], &board_before);
            }
            Err(CommandError::UndoTargetHasDependents { .. }) => {
                // The occupancy guard: only reachable when the inverse is
                // a DeleteStack — never for this composite restore.
                prop_assert!(false, "the composite restore never trips the guard");
            }
            Err(other) => {
                // Any refusal is typed and leaves the tombstones standing.
                let _ = other;
                prop_assert!(h.disk.stacks[&stack].deleted);
            }
        }
    }

    /// P-board (wave-1 #357/#980): delete → undo → equal → redo →
    /// equal, at board scale. The undo restores exactly the entry's own
    /// pre-image set (values verbatim, the cleared tombstone clocks
    /// re-stamped); the confirmed redo re-tombstones the same id set
    /// with fresh clocks and values equal to the post-delete rows. Both
    /// directions assert the whole subtree, the rules included.
    #[test]
    fn delete_board_undo_redo_round_trip_restores_the_subtree(
        n_stacks in 1usize..=3,
        n_labels in 0usize..=2,
        bound in proptest::bool::ANY,
    ) {
        let mut h = Harness::new();
        let board = h.board();
        let mut stacks = Vec::new();
        let mut tasks = Vec::new();
        for i in 0..n_stacks {
            let stack = h.stack(board);
            let t: Vec<_> = (0..2).map(|j| h.task(stack, &format!("s{i}t{j}"))).collect();
            stacks.push(stack);
            tasks.extend(t);
        }
        let labels: Vec<_> = (0..n_labels).map(|_| h.label(board)).collect();
        // A rule under the first task: the resurrect leg rides every
        // round-trip direction.
        let rule_id = {
            h.exec(&StateCommand::AddReminderRule {
                task: tasks[0],
                offset: crate::reminders::ReminderOffset::before(chrono::TimeDelta::minutes(-30))
                    .expect("valid"),
                at: None,
                insistence: crate::reminders::Insistence::Normal,
            })
            .expect("rule");
            *h.disk.reminders.rules.keys().next().expect("rule row")
        };
        if bound {
            bind_board(&mut h, board, stacks[0], &tasks);
        }
        let pre_rows: std::collections::BTreeMap<_, _> = tasks
            .iter()
            .map(|t| (*t, h.disk.tasks[t].clone()))
            .collect();
        let pre_stack_rows: std::collections::BTreeMap<_, _> = stacks
            .iter()
            .map(|s| (*s, h.disk.stacks[s].clone()))
            .collect();
        let pre_label_rows: std::collections::BTreeMap<_, _> = labels
            .iter()
            .map(|l| (*l, h.disk.labels[l].clone()))
            .collect();
        let pre_rule = h.disk.reminders.rules[&rule_id].clone();
        let pre_board = h.disk.boards[&board].clone();

        h.exec(&StateCommand::DeleteBoard { board })
            .expect("deleted");
        let post_delete_rows: std::collections::BTreeMap<_, _> = tasks
            .iter()
            .map(|t| (*t, h.disk.tasks[t].clone()))
            .collect();

        h.exec(&StateCommand::Undo).expect("undone");
        // Equal: every restored row carries the pre values verbatim;
        // only the cleared tombstone clock re-stamps (the verbs' own
        // semantics). The board row keeps the pre VALUES verbatim while
        // its liveness stamps re-mint fresh (C1, 2026-12-14 — the D-3
        // no-re-stamp law narrowed for the board row).
        let mut expected_board = pre_board.clone();
        expected_board.clocks.deleted = ts(h.now);
        prop_assert_eq!(&h.disk.boards[&board], &expected_board);
        for stack in &stacks {
            let row = &h.disk.stacks[stack];
            prop_assert!(!row.deleted);
            prop_assert_eq!(&row.title, &pre_stack_rows[stack].title);
            prop_assert_eq!(row.clocks.title, pre_stack_rows[stack].clocks.title);
            prop_assert_eq!(row.order, pre_stack_rows[stack].order);
        }
        for task in &tasks {
            let row = &h.disk.tasks[task];
            prop_assert!(!row.deleted);
            prop_assert_eq!(&row.title, &pre_rows[task].title);
            prop_assert_eq!(row.clocks.title, pre_rows[task].clocks.title);
            prop_assert_eq!(row.stack, pre_rows[task].stack);
        }
        for label in &labels {
            let row = &h.disk.labels[label];
            prop_assert!(!row.deleted);
            prop_assert_eq!(&row.title, &pre_label_rows[label].title);
            prop_assert_eq!(row.clocks.title, pre_label_rows[label].clocks.title);
        }
        prop_assert_eq!(&h.disk.reminders.rules[&rule_id], &pre_rule);

        h.exec(&StateCommand::Redo { consent: RedoConsent::Confirmed })
            .expect("the confirmed redo commits");
        // Equal: the same id set tombstoned again, values equal to the
        // post-delete state's values (the refreshed tombstone clocks
        // excluded — the redo is a fresh edit).
        prop_assert!(h.disk.boards[&board].deleted);
        for stack in &stacks {
            let row = &h.disk.stacks[stack];
            prop_assert!(row.deleted);
            prop_assert_eq!(&row.title, &pre_stack_rows[stack].title);
        }
        for task in &tasks {
            let row = &h.disk.tasks[task];
            prop_assert!(row.deleted);
            prop_assert_eq!(&row.title, &post_delete_rows[task].title);
            prop_assert_eq!(row.stack, post_delete_rows[task].stack);
        }
        for label in &labels {
            prop_assert!(h.disk.labels[label].deleted);
        }
        // The rule re-cascaded (the redo re-runs the forward delete).
        prop_assert!(!h.disk.reminders.rules.contains_key(&rule_id));
    }

    /// P2: delete → undo round-trips every member's content fields to
    /// their pre-delete values (the refreshed tombstone clock excluded).
    #[test]
    fn delete_undo_round_trip_preserves_member_fields(n in 1usize..=4) {
        let mut h = Harness::new();
        let board = h.board();
        let (stack, tasks) = seeded_stack(&mut h, board, n);
        let mut pre = std::collections::BTreeMap::new();
        for task in &tasks {
            pre.insert(*task, h.disk.tasks[task].clone());
        }
        h.exec(&StateCommand::DeleteStack { id: stack }).expect("deleted");
        h.exec(&StateCommand::Undo).expect("undone");
        for task in &tasks {
            let before = &pre[task];
            let after = &h.disk.tasks[task];
            prop_assert!(!after.deleted);
            prop_assert_eq!(&after.title, &before.title);
            prop_assert_eq!(after.stack, before.stack);
            prop_assert_eq!(after.order, before.order);
            prop_assert_eq!(after.done, before.done);
            prop_assert_eq!(after.duedate, before.duedate);
            prop_assert_eq!(after.archived, before.archived);
            prop_assert_eq!(after.clocks.title, before.clocks.title);
            prop_assert_eq!(after.clocks.position, before.clocks.position);
        }
        prop_assert!(!h.disk.stacks[&stack].deleted);
    }
}

/// P3 (D-6 fence property): over the still-fenced board-ceremony
/// family, every journaled entry's facts are
/// `NotUndoable(BoardCeremony)` — the ceremony family never journals
/// pre-images. (The wave-1 board-edit reclassification, #357, moved
/// `RenameBoard`/`SetBoardColor`/`SetBoardArchived` out of the fence;
/// the remaining ceremonies keep pinning it.)
#[test]
fn board_ceremony_commands_never_journal_pre_images() {
    let mut h = Harness::new();
    let board = h.board();
    let ceremonies = [
        StateCommand::UnbindBoard { board },
        StateCommand::ReconcileByTitle { board },
    ];
    for command in ceremonies {
        if let Ok(plan) = h.exec_plan(&command) {
            if plan.actions.is_empty() {
                continue;
            }
            let Some(PersistenceAction::RecordJournal(entry)) = plan.actions.last() else {
                panic!("RecordJournal rides last for {command:?}");
            };
            assert!(
                matches!(
                    entry.facts,
                    UndoFacts::NotUndoable(NotUndoableReason::BoardCeremony)
                ),
                "a ceremony journaled non-ceremony facts for {command:?}"
            );
        }
    }
}

// ---- the per-board undo scope (#355, D-1..D-5) ----------------------------

#[test]
fn scoped_undo_refuses_typed_when_the_head_is_another_boards_edit() {
    let mut h = Harness::new();
    let board_a = h.board();
    let board_b = h.board();
    let stack_a = h.stack(board_a);
    let stack_b = h.stack(board_b);
    h.task(stack_a, "a");
    h.task(stack_b, "b");
    // The head is board B's edit.
    let disk_before = h.disk.clone();
    let journal_before = h.journal.clone();
    let err = h
        .exec(&StateCommand::UndoOnBoard { board: board_a })
        .expect_err("the frontier belongs to another board");
    assert!(matches!(
        err,
        CommandError::NothingToUndoForBoard { board } if board == board_a
    ));
    // State and journal byte-identical, head unmoved: the head is
    // checked, never skipped past (the strict frontier rule, D-1).
    assert_eq!(h.disk, disk_before);
    assert_eq!(h.journal, journal_before);
    // The global undo still reaches the head.
    h.exec(&StateCommand::Undo).expect("global undo");
}

#[test]
fn scoped_undo_restores_when_the_head_is_in_scope() {
    let mut h = Harness::new();
    let board_a = h.board();
    let board_b = h.board();
    let stack_b = h.stack(board_b);
    h.task(stack_b, "b");
    let stack_a = h.stack(board_a);
    let task = h.task(stack_a, "a");
    // The head is board A's edit: the scoped undo plans the same shape
    // as the global undo — the create undone.
    let outcome = h
        .exec(&StateCommand::UndoOnBoard { board: board_a })
        .expect("in scope");
    assert!(matches!(outcome, CommandOutcome::Undone { .. }));
    assert!(h.disk.tasks[&task].deleted);
    // Composition with the C8 restore (D-1): a DeleteStack head in
    // scope fires the combined stack+cascade restore through the
    // scoped arm.
    let (stack, tasks) = seeded_stack(&mut h, board_a, 2);
    h.exec(&StateCommand::DeleteStack { id: stack })
        .expect("deleted");
    let outcome = h
        .exec(&StateCommand::UndoOnBoard { board: board_a })
        .expect("combined restore");
    assert!(matches!(outcome, CommandOutcome::Undone { .. }));
    assert!(!h.disk.stacks[&stack].deleted);
    for task in &tasks {
        assert!(!h.disk.tasks[task].deleted);
    }
}

#[test]
fn scoped_undo_on_a_none_tagged_head_refuses() {
    let mut h = Harness::new();
    let board = h.board();
    // The honest-ambiguity fixture: an inbox capture carries no board
    // tag (D-3: `None` belongs to no board scope).
    h.exec(&StateCommand::CaptureTask {
        title: "inbox".into(),
        board: None,
    })
    .expect("captured");
    let disk_before = h.disk.clone();
    let err = h
        .exec(&StateCommand::UndoOnBoard { board })
        .expect_err("a None tag is out of every board scope");
    assert!(matches!(
        err,
        CommandError::NothingToUndoForBoard { board: b } if b == board
    ));
    assert_eq!(h.disk, disk_before, "the scoped refusal is inert");
    // The global undo still reaches the None-tagged head.
    h.exec(&StateCommand::Undo).expect("global undo reaches it");
}

#[test]
fn scoped_undo_on_a_not_undoable_head_still_names_the_reason() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    h.task(stack, "t");
    // A still-fenced ceremony head (#357 moved the mechanical board
    // edits out of the fence; `ResetBoard` stays in it). The board is
    // non-empty so the reset plans a real batch and journals the head.
    h.exec(&StateCommand::ResetBoard { board }).expect("reset");
    // In scope, so the classification check runs — the D-5 passthrough
    // row, verbatim from the global undo.
    let err = h
        .exec(&StateCommand::UndoOnBoard { board })
        .expect_err("ceremony head");
    assert!(matches!(
        err,
        CommandError::TargetNotUndoable(NotUndoableReason::BoardCeremony)
    ));
}

#[test]
fn scoped_redo_picks_the_greatest_in_scope_child() {
    let mut h = Harness::new();
    let board_a = h.board();
    let board_b = h.board();
    let stack_a = h.stack(board_a);
    let stack_b = h.stack(board_b);
    h.task(stack_a, "seed");
    // Fork off the seed entry: first an in-scope (A) child, then an
    // out-of-scope (B) child — the B child is newer, so the global
    // greatest is the B child.
    h.exec(&StateCommand::Undo).expect("retreat to the seed");
    let _child_a = match h
        .exec(&StateCommand::CreateTask {
            title: "child-a".into(),
            stack: stack_a,
            order: 1,
        })
        .expect("child a")
    {
        CommandOutcome::CreatedTask(id) => id,
        other => panic!("expected CreatedTask, got {other:?}"),
    };
    h.exec(&StateCommand::Undo).expect("retreat again");
    h.exec(&StateCommand::CreateTask {
        title: "child-b".into(),
        stack: stack_b,
        order: 1,
    })
    .expect("child b");
    h.exec(&StateCommand::Undo)
        .expect("retreat to the fork point");
    let entry_a = h
        .journal
        .entries
        .iter()
        .find(|entry| matches!(entry.command, StateCommand::CreateTask { ref title, .. } if title == "child-a"))
        .map(|entry| entry.id)
        .expect("the A child entry");
    let entry_b = h
        .journal
        .entries
        .iter()
        .find(|entry| matches!(entry.command, StateCommand::CreateTask { ref title, .. } if title == "child-b"))
        .map(|entry| entry.id)
        .expect("the B child entry");
    // Scoped: the sibling rule narrowed — the in-scope child wins even
    // though the out-of-scope sibling is newer.
    let outcome = h
        .exec(&StateCommand::RedoOnBoard {
            board: board_a,
            consent: RedoConsent::None,
        })
        .expect("in-scope child");
    assert_eq!(
        outcome,
        CommandOutcome::Redone { entry: entry_a },
        "the greatest in-scope child"
    );
    // Global: the D5 rule unchanged — the greatest overall.
    h.exec(&StateCommand::Undo)
        .expect("retreat to the fork point");
    let outcome = h
        .exec(&StateCommand::Redo {
            consent: RedoConsent::None,
        })
        .expect("global redo");
    assert_eq!(outcome, CommandOutcome::Redone { entry: entry_b });
}

#[test]
fn scoped_redo_refuses_when_no_child_is_in_scope() {
    let mut h = Harness::new();
    let board_a = h.board();
    let board_b = h.board();
    let stack_b = h.stack(board_b);
    // Both the seed and the child sit on board B: the head retreats to
    // the stack_b entry, whose children are all out of A's scope.
    h.task(stack_b, "seed");
    h.exec(&StateCommand::Undo).expect("retreat to the seed");
    h.exec(&StateCommand::CreateTask {
        title: "child-b".into(),
        stack: stack_b,
        order: 1,
    })
    .expect("child b");
    h.exec(&StateCommand::Undo)
        .expect("retreat to the fork point");
    let err = h
        .exec(&StateCommand::RedoOnBoard {
            board: board_a,
            consent: RedoConsent::None,
        })
        .expect_err("the only child is out of scope");
    assert!(matches!(
        err,
        CommandError::NothingToRedoForBoard { board: b } if b == board_a
    ));
    // The global redo still picks the out-of-scope child.
    h.exec(&StateCommand::Redo {
        consent: RedoConsent::None,
    })
    .expect("global redo");
}

#[test]
fn scoped_undo_moves_the_head_and_journals_nothing() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    h.task(stack, "t");
    let head = h.journal.head.expect("a head exists");
    let head_parent = h.journal.entry(head).expect("the head entry").parent;
    let plan = h
        .exec_plan(&StateCommand::UndoOnBoard { board })
        .expect("planned");
    // The engine-routed contract, asserted structurally: the batch ends
    // with the head move and carries no RecordJournal.
    assert!(
        !plan
            .actions
            .iter()
            .any(|action| matches!(action, PersistenceAction::RecordJournal(_)))
    );
    assert_eq!(
        plan.actions.last(),
        Some(&PersistenceAction::MoveJournalHead(head_parent)),
        "the head moves to the undone entry's parent"
    );
}

#[test]
fn cross_board_move_entry_is_tagged_with_the_source_board() {
    let mut h = Harness::new();
    let board_a = h.board();
    let board_b = h.board();
    let stack_a = h.stack(board_a);
    let stack_b = h.stack(board_b);
    let task = h.task(stack_a, "mover");
    h.exec(&StateCommand::MoveTask {
        id: task,
        stack: stack_b,
        order: 1,
    })
    .expect("moved");
    let entry = h.journal.entries.last().expect("journaled");
    // D-4: `touched_board` reads the pre-state, so the cross-board move
    // is tagged with the *source* board — the board whose state the
    // entry's inverse restores.
    assert_eq!(entry.board, Some(board_a));
    // The recorded consequence (R-3): the source scope can undo the
    // move; the destination scope refuses typed.
    h.exec(&StateCommand::UndoOnBoard { board: board_b })
        .expect_err("the destination scope cannot undo a move into it");
    h.exec(&StateCommand::UndoOnBoard { board: board_a })
        .expect("the source scope undoes the move");
    assert_eq!(h.disk.tasks[&task].stack, stack_a);
}

// ---- root-entry redo (#1952): the emptied line's children --------------

/// Seeds the adoption lineage (#1952): the entity rows exist but the
/// journal line restarts empty — the posture of a device that adopted
/// its boards before its first journaled command, so the next accepted
/// edit is the line's first-ever (root) entry.
fn wipe_journal_line(h: &mut Harness) {
    h.disk.journal = JournalState::default();
    h.sync();
}

/// #1952 (Decision 26.2): the undo of a root `DeleteBoard` entry moves
/// the head to `None` (the emptied line), and the redo from there
/// re-plans and re-applies that root entry — informed consent and all —
/// instead of refusing `NothingToRedo` forever.
#[test]
fn undo_of_a_root_delete_restores_and_redo_replans_from_the_emptied_line() {
    let mut h = Harness::new();
    let board = h.board();
    wipe_journal_line(&mut h);
    h.exec(&StateCommand::DeleteBoard { board })
        .expect("deleted");
    assert_eq!(h.journal.entries.len(), 1, "the line restarted here");
    assert_eq!(
        h.journal.entries[0].parent, None,
        "the delete is the line's root entry"
    );
    let delete_entry = h.journal.entries[0].id;

    let outcome = h.exec(&StateCommand::Undo).expect("the root undo plans");
    assert!(
        matches!(outcome, CommandOutcome::UndoneBoardRestored { board: b, .. } if b == board),
        "the delete's inverse restores the board"
    );
    assert_eq!(h.journal.head, None, "the emptied line");
    assert!(!h.disk.boards[&board].deleted, "the board is back");

    let outcome = h
        .exec(&StateCommand::Redo {
            consent: RedoConsent::ForEntry(delete_entry),
        })
        .expect("the root redo replans");
    assert_eq!(
        outcome,
        CommandOutcome::Redone {
            entry: delete_entry
        }
    );
    assert!(h.disk.boards[&board].deleted, "the re-delete applied");
    assert_eq!(
        h.journal.head,
        Some(delete_entry),
        "the head adopts the root branch"
    );
}

/// The D5 selection reaches root children with the scope law intact
/// (#1952): from the emptied line, a board-scoped redo takes the
/// greatest *in-scope* root child — the newer out-of-scope root sibling
/// never blocks it — while the global redo takes the greatest overall.
#[test]
fn scoped_redo_picks_the_greatest_in_scope_root_child() {
    let mut h = Harness::new();
    let board_a = h.board();
    let board_b = h.board();
    let stack_a = h.stack(board_a);
    let stack_b = h.stack(board_b);
    wipe_journal_line(&mut h);
    // Root child A (in scope), then root child B (newer, out of scope);
    // each undone, so the line ends emptied with two root children.
    h.exec(&StateCommand::CreateTask {
        title: "child-a".into(),
        stack: stack_a,
        order: 1,
    })
    .expect("child a");
    h.exec(&StateCommand::Undo)
        .expect("retreat to the emptied line");
    h.exec(&StateCommand::CreateTask {
        title: "child-b".into(),
        stack: stack_b,
        order: 1,
    })
    .expect("child b");
    h.exec(&StateCommand::Undo)
        .expect("retreat to the emptied line");
    let entry_a = h
        .journal
        .entries
        .iter()
        .find(|entry| matches!(entry.command, StateCommand::CreateTask { ref title, .. } if title == "child-a"))
        .map(|entry| entry.id)
        .expect("the A root child entry");
    let entry_b = h
        .journal
        .entries
        .iter()
        .find(|entry| matches!(entry.command, StateCommand::CreateTask { ref title, .. } if title == "child-b"))
        .map(|entry| entry.id)
        .expect("the B root child entry");

    let outcome = h
        .exec(&StateCommand::RedoOnBoard {
            board: board_a,
            consent: RedoConsent::None,
        })
        .expect("in-scope root child");
    assert_eq!(
        outcome,
        CommandOutcome::Redone { entry: entry_a },
        "the greatest in-scope root child, though the out-of-scope sibling is newer"
    );
    h.exec(&StateCommand::Undo)
        .expect("retreat to the emptied line");
    let outcome = h
        .exec(&StateCommand::Redo {
            consent: RedoConsent::None,
        })
        .expect("global redo");
    assert_eq!(outcome, CommandOutcome::Redone { entry: entry_b });
}

/// The entry-pinned consent gate (#1659) sees the emptied line's root
/// truth (#1952): a `ForEntry` pin that is not the greatest root child
/// refuses typed with that root child as `actual`; with no root child
/// at all it refuses typed with `actual: None` — never a panic, and
/// consent for one entry never applies to another.
#[test]
fn redo_consent_mismatch_from_the_emptied_line_names_the_root_target() {
    let mut h = Harness::new();
    let board = h.board();
    let stranger = crate::ids::JournalId::from_uuid(uuid::Uuid::from_u128(99));
    // The emptied line with no root children: `actual: None`.
    let err = h
        .exec(&StateCommand::Redo {
            consent: RedoConsent::ForEntry(stranger),
        })
        .expect_err("no candidate to consent to");
    assert_eq!(
        err,
        CommandError::RedoTargetMismatch {
            expected: stranger,
            actual: None,
        }
    );
    // With a root delete as the only (and thus greatest) root child, a
    // foreign pin names it as `actual`.
    wipe_journal_line(&mut h);
    h.exec(&StateCommand::DeleteBoard { board })
        .expect("deleted");
    let delete_entry = h.journal.entries[0].id;
    h.exec(&StateCommand::Undo).expect("the emptied line");
    let err = h
        .exec(&StateCommand::Redo {
            consent: RedoConsent::ForEntry(stranger),
        })
        .expect_err("stale pinned consent must refuse");
    assert_eq!(
        err,
        CommandError::RedoTargetMismatch {
            expected: stranger,
            actual: Some(delete_entry),
        }
    );
    assert_eq!(h.journal.head, None, "the refusal never moves the head");
}

/// The picker agrees with the bare redo on root visibility (#1952):
/// from the emptied line, `RedoTo` walks a root target (the undo-to-fork
/// leg is vacuous — the fork is the virtual root), and a foreign id
/// still refuses `TargetNotInLine` typed.
#[test]
fn redo_to_replans_a_root_target_from_the_emptied_line() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    wipe_journal_line(&mut h);
    h.exec(&StateCommand::CreateTask {
        title: "root-a".into(),
        stack,
        order: 1,
    })
    .expect("root a");
    h.exec(&StateCommand::Undo)
        .expect("retreat to the emptied line");
    h.exec(&StateCommand::CreateTask {
        title: "root-b".into(),
        stack,
        order: 2,
    })
    .expect("root b");
    h.exec(&StateCommand::Undo)
        .expect("retreat to the emptied line");
    let root_a = h
        .journal
        .entries
        .iter()
        .find(|entry| matches!(entry.command, StateCommand::CreateTask { ref title, .. } if title == "root-a"))
        .map(|entry| entry.id)
        .expect("the root-a entry");

    let foreign = crate::ids::JournalId::from_uuid(uuid::Uuid::from_u128(77));
    let err = h
        .exec(&StateCommand::RedoTo {
            target: foreign,
            consent: RedoConsent::None,
        })
        .expect_err("a foreign id is not on the line");
    assert!(matches!(err, CommandError::TargetNotInLine));
    assert_eq!(h.journal.head, None, "the refusal never moves the head");

    let outcome = h
        .exec(&StateCommand::RedoTo {
            target: root_a,
            consent: RedoConsent::None,
        })
        .expect("the picker walks the root target");
    assert_eq!(outcome, CommandOutcome::Redone { entry: root_a });
    assert_eq!(
        h.journal.head,
        Some(root_a),
        "the head lands on the chosen root branch"
    );
}

// ---- the per-board proptest corpus (#355) ---------------------------------

/// The shared two-board edit fixture: board B's edits land first, board
/// A's last — so the head's scope is B when `edits_a == 0 && edits_b > 0`,
/// and A otherwise. Every edit is a distinct-title `UpdateTask` (never a
/// no-op, so the line always grows as the counts say).
fn two_board_edit_fixture(
    h: &mut Harness,
    edits_a: usize,
    edits_b: usize,
) -> (
    crate::ids::BoardId,
    crate::ids::BoardId,
    crate::ids::TaskId,
    crate::ids::TaskId,
) {
    let board_a = h.board();
    let board_b = h.board();
    let stack_a = h.stack(board_a);
    let stack_b = h.stack(board_b);
    let task_a = h.task(stack_a, "a");
    let task_b = h.task(stack_b, "b");
    for i in 0..edits_b {
        h.exec(&StateCommand::UpdateTask {
            id: task_b,
            changes: crate::messages::TaskChanges {
                title: Some(format!("b-edited-{i}")),
                ..Default::default()
            },
        })
        .expect("edit b");
    }
    for i in 0..edits_a {
        h.exec(&StateCommand::UpdateTask {
            id: task_a,
            changes: crate::messages::TaskChanges {
                title: Some(format!("a-edited-{i}")),
                ..Default::default()
            },
        })
        .expect("edit a");
    }
    (board_a, board_b, task_a, task_b)
}

proptest! {
    #![proptest_config(proptest_config(16))]

    /// P1 (#355's core property, mechanical via the frontier rule): a
    /// scoped undo either refuses typed or leaves every entity of every
    /// other board byte-identical.
    #[test]
    fn scoped_undo_never_touches_out_of_scope_entities(
        edits_a in 0usize..=4,
        edits_b in 0usize..=4,
    ) {
        let mut h = Harness::new();
        let (board_a, board_b, task_a, task_b) =
            two_board_edit_fixture(&mut h, edits_a, edits_b);
        let task_a_before = h.disk.tasks[&task_a].clone();
        let task_b_before = h.disk.tasks[&task_b].clone();
        let stack_b_before = h.disk.stacks.values().find(|s| s.board == board_b).cloned().unwrap();
        match h.exec(&StateCommand::UndoOnBoard { board: board_a }) {
            Err(CommandError::NothingToUndoForBoard { .. }) => {
                // The strict frontier rule: the head is B's edit, the
                // refusal is typed, and nothing moved at all.
                prop_assert_eq!(&h.disk.tasks[&task_a], &task_a_before);
                prop_assert_eq!(&h.disk.tasks[&task_b], &task_b_before);
            }
            Ok(_) => {
                // The undo touched A's frontier only: board B's task and
                // stack are byte-identical.
                prop_assert_eq!(&h.disk.tasks[&task_b], &task_b_before);
                let stack_b_after = h.disk.stacks.values().find(|s| s.board == board_b).cloned().unwrap();
                prop_assert_eq!(stack_b_after, stack_b_before);
            }
            Err(other) => prop_assert!(false, "unexpected typed refusal: {other:?}"),
        }
    }

    /// P2 (D-6's by-construction agreement, proven): `derive_for_board`
    /// and the scoped planners share one predicate — `can_undo` iff a
    /// scoped `plan_undo` does not refuse `NothingToUndoForBoard`, and
    /// `can_redo` iff a scoped `plan_redo` does not refuse
    /// `NothingToRedoForBoard`.
    #[test]
    fn derive_for_board_agrees_with_the_scoped_planners(
        edits_a in 0usize..=3,
        edits_b in 0usize..=3,
        retreats in 0usize..=2,
    ) {
        let mut h = Harness::new();
        let (board_a, board_b, _, _) = two_board_edit_fixture(&mut h, edits_a, edits_b);
        // Retreats along the global line (every head here is undoable
        // until the line's NotUndoable ceremony roots); a typed refusal
        // just ends the retreats early.
        for _ in 0..retreats {
            if h.exec(&StateCommand::Undo).is_err() {
                break;
            }
        }
        for board in [board_a, board_b] {
            let view = crate::journal::UndoView::derive_for_board(&h.journal, board);
            let undo_refused = matches!(
                plan_undo(
                    &h.app(),
                    &h.outbox,
                    &h.journal,
                    UndoScope::Board(board),
                    &h.ids,
                    &crate::reminders::ReminderDefaults::default(),
                    Harness::day(),
                    ts(h.now),
                    None,
                ),
                Err(CommandError::NothingToUndoForBoard { .. })
            );
            prop_assert_eq!(view.can_undo, !undo_refused);
            let redo_refused = matches!(
                plan_redo(
                    &h.app(),
                    &h.outbox,
                    &h.journal,
                    UndoScope::Board(board),
                    RedoConsent::None,
                    &h.ids,
                    &crate::reminders::ReminderDefaults::default(),
                    Harness::day(),
                    ts(h.now),
                    None,
                ),
                Err(CommandError::NothingToRedoForBoard { .. })
            );
            prop_assert_eq!(view.can_redo, !redo_refused);
        }
    }
}

// ---- the restore family (#913 + #900 + #901) -------------------------------

/// Fixture: one reminder rule on a task (the legacy due-offset shape).
fn rule_for(h: &mut Harness, task: crate::ids::TaskId) -> crate::reminders::ReminderRule {
    h.exec(&StateCommand::AddReminderRule {
        task,
        offset: crate::reminders::ReminderOffset::before(chrono::TimeDelta::minutes(-30))
            .expect("valid"),
        at: None,
        insistence: crate::reminders::Insistence::Normal,
    })
    .expect("rule");
    h.disk
        .reminders
        .rules
        .values()
        .next()
        .cloned()
        .expect("rule row")
}

/// Fixture: flips every journal entry past the push boundary (the
/// `the_pushed_flag_keeps_the_inverse_ops_and_drops_the_retraction`
/// precedent) so an undo's inverse enqueues survive the retraction.
fn mark_journal_pushed(h: &mut Harness) {
    for entry in &mut h.journal.entries {
        entry.pushed = true;
    }
    h.disk.journal = h.journal.clone();
}

#[test]
fn undo_of_restore_task_re_deletes_through_delete_task() {
    let mut h = Harness::new();
    let board = h.board();
    let (_stack, tasks) = seeded_stack(&mut h, board, 1);
    let task = tasks[0];
    let resurrect = h.disk.tasks[&task].clone();
    h.exec(&StateCommand::DeleteTask { id: task })
        .expect("deleted");
    // The restore step is the journaled forward verb (the #913 entry
    // shape): undoing *it* is the bug's scenario.
    h.exec(&StateCommand::RestoreTask {
        id: task,
        resurrect: Box::new(resurrect),
    })
    .expect("restored");
    assert!(!h.disk.tasks[&task].deleted);
    // The #913 scenario: undoing the restore re-deletes through the
    // ordinary DeleteTask cascade — NOT NothingToUndo.
    h.exec(&StateCommand::Undo)
        .expect("undo the restore: task re-deleted");
    assert!(h.disk.tasks[&task].deleted);
    // The restore entry journaled PreImages of its own writes.
    let restore_entry = h
        .journal
        .entries
        .iter()
        .find(|entry| matches!(entry.command, StateCommand::RestoreTask { .. }))
        .expect("restore entry journaled");
    assert!(matches!(restore_entry.facts, UndoFacts::PreImages { .. }));
    // The head moved back past the restore entry.
    assert_eq!(h.journal.head, restore_entry.parent);
}

#[test]
fn undo_of_restore_task_refuses_field_named_when_edited_since() {
    let mut h = Harness::new();
    let board = h.board();
    let (_stack, tasks) = seeded_stack(&mut h, board, 1);
    let task = tasks[0];
    let resurrect = h.disk.tasks[&task].clone();
    h.exec(&StateCommand::DeleteTask { id: task })
        .expect("deleted");
    h.exec(&StateCommand::RestoreTask {
        id: task,
        resurrect: Box::new(resurrect),
    })
    .expect("restored");
    h.exec(&StateCommand::UpdateTask {
        id: task,
        changes: crate::messages::TaskChanges {
            title: Some("edited since".into()),
            ..Default::default()
        },
    })
    .expect("edited");
    // Retreat past the edit entry so the restore entry is the head.
    h.exec(&StateCommand::Undo).expect("undone the edit");
    let state_after_edit_undo = h.disk.tasks[&task].clone();
    let err = h.exec(&StateCommand::Undo);
    assert!(matches!(
        err,
        Err(CommandError::TargetNoLongerInvertible {
            field: UndoField::Title,
            ..
        })
    ));
    // Zero actions: the refusal leaves the state byte-identical.
    assert_eq!(h.disk.tasks[&task], state_after_edit_undo);
}

#[test]
fn undo_of_restore_task_refuses_when_re_tombstoned_since() {
    let mut h = Harness::new();
    let board = h.board();
    let (_stack, tasks) = seeded_stack(&mut h, board, 1);
    let task = tasks[0];
    let resurrect = h.disk.tasks[&task].clone();
    h.exec(&StateCommand::DeleteTask { id: task })
        .expect("deleted");
    h.exec(&StateCommand::RestoreTask {
        id: task,
        resurrect: Box::new(resurrect),
    })
    .expect("restored");
    // Reach the restore entry as the head, then tombstone the task
    // externally (an ordinary re-delete journals its own entry, so a
    // *standing* re-tombstone under a restore head is divergence — the
    // `undo_of_delete_stack_refuses_when_the_stack_row_gone` precedent).
    h.exec(&StateCommand::DeleteTask { id: task })
        .expect("re-tombstoned");
    h.exec(&StateCommand::Undo).expect("undone the re-delete");
    let mut diverged = h.disk.tasks[&task].clone();
    diverged.deleted = true;
    diverged.clocks.deleted = ts(5);
    h.disk.tasks.insert(task, diverged);
    h.sync();
    let err = h.exec(&StateCommand::Undo);
    assert!(matches!(
        err,
        Err(CommandError::TargetNoLongerInvertible {
            field: UndoField::Deleted,
            ..
        })
    ));
    // The guard is the tombstone stamp, not the DeleteStack-shaped
    // occupancy guard: a dependents refusal is structurally impossible
    // for a DeleteTask inverse.
    assert!(!matches!(
        err,
        Err(CommandError::UndoTargetHasDependents { .. })
    ));
}

#[test]
fn undo_of_delete_stack_resurrects_the_cascaded_reminder_rules() {
    let mut h = Harness::new();
    let board = h.board();
    let (stack, tasks) = seeded_stack(&mut h, board, 1);
    let rule = rule_for(&mut h, tasks[0]);
    h.exec(&StateCommand::DeleteStack { id: stack })
        .expect("deleted");
    assert!(
        h.disk.reminders.rules.is_empty(),
        "the cascade removed the rule"
    );
    // Past the push boundary: the resurrect's flush triggers survive the
    // undo (the delete's own document-lane trigger, mirrored).
    mark_journal_pushed(&mut h);
    h.exec(&StateCommand::Undo).expect("undone");
    assert!(!h.disk.tasks[&tasks[0]].deleted);
    // Every rule row back verbatim (same id, same created_at, whole row).
    assert_eq!(h.disk.reminders.rules.get(&rule.id), Some(&rule));
    // The flush trigger enqueued per rule's task.
    assert!(
        h.disk
            .outbox
            .iter()
            .any(|pending| matches!(pending.op, crate::outbox::LocalOp::UpdateAppData(t) if t == rule.task)),
        "the resurrect enqueued the document-lane flush trigger"
    );
    // Deliveries stay pruned: a resurrect does not forge delivery proofs
    // back into existence (D-3, correct-by-design).
    assert!(
        h.disk
            .reminders
            .deliveries
            .iter()
            .all(|d| d.reminder != crate::reminders::ReminderRef::Rule(rule.id)),
        "no delivery proofs were forged back"
    );
}

#[test]
fn undo_of_delete_task_resurrects_its_rules_and_a_rule_readded_since_is_skipped() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    let rule_a = rule_for(&mut h, task);
    let rule_b = {
        h.exec(&StateCommand::RemoveReminderRule { rule: rule_a.id })
            .expect("removed");
        rule_for(&mut h, task)
    };
    let rule_b_original = rule_b.clone();
    h.exec(&StateCommand::DeleteTask { id: task })
        .expect("deleted");
    assert!(h.disk.reminders.rules.is_empty());
    // A prior resurrect (or external forge) placed a *different* row
    // under rule_a's id: the skip-not-refuse guard leaves it standing.
    let mut rule_a_modified = rule_a.clone();
    rule_a_modified.insistence = crate::reminders::Insistence::Alarm;
    h.disk
        .reminders
        .rules
        .insert(rule_a.id, rule_a_modified.clone());
    h.sync();
    h.exec(&StateCommand::Undo).expect("undone");
    assert!(!h.disk.tasks[&task].deleted);
    // The present same-id row was not clobbered…
    assert_eq!(
        h.disk.reminders.rules.get(&rule_a.id),
        Some(&rule_a_modified)
    );
    // …and the absent rule came back verbatim.
    assert_eq!(
        h.disk.reminders.rules.get(&rule_b.id),
        Some(&rule_b_original)
    );
}

// ---- the rule-verb undo family (#354, UF1) ---------------------------------

/// Fixture: one reminder rule on a task, the exact outcome id returned
/// (unambiguous beside other rules). `seq` varies the offset so
/// consecutive calls never dedup into a survivor.
fn added_rule(
    h: &mut Harness,
    task: crate::ids::TaskId,
    seq: i64,
) -> crate::reminders::ReminderRule {
    let offset = crate::reminders::ReminderOffset::before(chrono::TimeDelta::minutes(-30 - seq))
        .expect("valid offset");
    match h
        .exec(&StateCommand::AddReminderRule {
            task,
            offset,
            at: None,
            insistence: crate::reminders::Insistence::Normal,
        })
        .expect("rule added")
    {
        CommandOutcome::ReminderRuleAdded { rule, added: true } => {
            h.disk.reminders.rules[&rule].clone()
        }
        other => panic!("unexpected outcome: {other:?}"),
    }
}

/// US-1/S4 (AC-1, W-1/W-2): a journaled rule removal inverts through
/// the #900 verbatim resurrect — same id, same `created_at`, whole row
/// — never a re-added fresh identity.
#[test]
fn us1_s4_removed_rule_resurrects_verbatim() {
    let mut h = Harness::new();
    let board = h.board();
    let (_stack, tasks) = seeded_stack(&mut h, board, 1);
    let task = tasks[0];
    let rule = added_rule(&mut h, task, 1);
    let original = rule.clone();
    h.exec(&StateCommand::RemoveReminderRule { rule: rule.id })
        .expect("removed");
    assert!(
        !h.disk.reminders.rules.contains_key(&rule.id),
        "the removal removed the row"
    );
    h.exec(&StateCommand::Undo).expect("undone");
    assert_eq!(
        h.disk.reminders.rules.get(&rule.id),
        Some(&original),
        "the resurrect restores the exact stored fact"
    );
    assert!(
        h.disk
            .reminders
            .deliveries
            .iter()
            .all(|d| d.reminder != crate::reminders::ReminderRef::Rule(rule.id)),
        "no delivery proofs were forged back"
    );
}

/// US-1/S4 (AC-2, the D-U2 pushed class): past the push boundary the
/// undo keeps the inverse's document-lane flush — the resurrect's
/// trigger restores the server document, never a retraction.
#[test]
fn us1_s4b_pushed_removal_enqueues_flush_not_retraction() {
    let mut h = Harness::new();
    let board = h.board();
    let (_stack, tasks) = seeded_stack(&mut h, board, 1);
    let task = tasks[0];
    let rule = added_rule(&mut h, task, 1);
    h.exec(&StateCommand::RemoveReminderRule { rule: rule.id })
        .expect("removed");
    mark_journal_pushed(&mut h);
    let plan = h.exec_plan(&StateCommand::Undo).expect("undone");
    assert!(
        plan.actions
            .iter()
            .any(|a| matches!(a, PersistenceAction::EnqueueOp(_))),
        "the flushed undo keeps an enqueue"
    );
    assert!(
        !plan
            .actions
            .iter()
            .any(|a| matches!(a, PersistenceAction::FailOp(_))),
        "a pushed entry's undo fails nothing"
    );
    assert!(
        h.disk.outbox.iter().any(
            |pending| matches!(pending.op, crate::outbox::LocalOp::UpdateAppData(t) if t == task)
        ),
        "the resurrect's document-lane flush survived the push boundary"
    );
    assert_eq!(
        h.disk.reminders.rules.get(&rule.id),
        Some(&rule),
        "the rule came back verbatim"
    );
}

/// US-1/S4 (AC-3, the D-U2 unpushed class): the server never knew the
/// removal — the undo fails the entry's own ops and leaves no enqueue
/// of its own (the resurrect's upsert stays action-level; only its
/// flush trigger is dropped).
#[test]
fn us1_s4c_unpushed_removal_retracts() {
    let mut h = Harness::new();
    let board = h.board();
    let (_stack, tasks) = seeded_stack(&mut h, board, 1);
    let task = tasks[0];
    let rule = added_rule(&mut h, task, 1);
    h.exec_plan(&StateCommand::RemoveReminderRule { rule: rule.id })
        .expect("removed");
    let entry_ops: Vec<_> = h
        .journal
        .entries
        .last()
        .map(|entry| entry.ops.clone())
        .expect("the removal journaled");
    assert!(!entry_ops.is_empty(), "the removal enqueued its flush");
    let undo_plan = h.exec_plan(&StateCommand::Undo).expect("undone");
    assert_eq!(
        h.disk.reminders.rules.get(&rule.id),
        Some(&rule),
        "the resurrect restores the row"
    );
    assert!(
        !undo_plan
            .actions
            .iter()
            .any(|a| matches!(a, PersistenceAction::EnqueueOp(_))),
        "the unpushed undo enqueues nothing of its own"
    );
    let retracted = undo_plan
        .actions
        .iter()
        .filter_map(|a| match a {
            PersistenceAction::FailOp(op) => Some(*op),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(
        retracted, entry_ops,
        "the entry's own ops are failed, each once"
    );
}

/// US-2/S4 (AC-1, W-1/W-2): the add's head inverts through the
/// ordinary remove over the minted id — the plan carries the
/// delete-rule action for exactly the added rule.
#[test]
fn us2_s4_added_rule_deletes_again() {
    let mut h = Harness::new();
    let board = h.board();
    let (_stack, tasks) = seeded_stack(&mut h, board, 1);
    let task = tasks[0];
    let rule = added_rule(&mut h, task, 1);
    let add_parent = h
        .journal
        .entries
        .last()
        .map(|entry| entry.parent)
        .expect("the add journaled");
    let plan = h.exec_plan(&StateCommand::Undo).expect("undone");
    assert!(
        plan.actions
            .iter()
            .any(|a| matches!(a, PersistenceAction::DeleteReminderRule(id) if *id == rule.id)),
        "the inverse deletes the added rule's id"
    );
    assert!(
        !h.disk.reminders.rules.contains_key(&rule.id),
        "the undo removed the rule"
    );
    // The journal head moved to the entry's parent (the undo line).
    assert_eq!(h.journal.head, add_parent, "the line popped past the add");
}

/// US-2/S4 (AC-2, the hard constraint): a delivery that fired between
/// the add and the undo changes nothing about the plan — the plan pins
/// the same `DeleteReminderRule` inverse with **no action addressing
/// the delivery record** (the record's own prune-on-rule-delete is the
/// pre-existing `DeleteReminderRule` action contract, the same shape a
/// hand removal takes; the undo adds no delivery-addressing action of
/// its own).
#[test]
fn us2_s4b_delivery_proof_untouched() {
    let mut h = Harness::new();
    let board = h.board();
    let (_stack, tasks) = seeded_stack(&mut h, board, 1);
    let task = tasks[0];
    let rule = added_rule(&mut h, task, 1);
    h.disk
        .reminders
        .deliveries
        .insert(crate::reminders::ReminderDelivery {
            reminder: crate::reminders::ReminderRef::Rule(rule.id),
            occurrence: ts(h.now + 60),
            delivered_at: ts(h.now + 60),
        });
    h.sync();
    let plan = h.exec_plan(&StateCommand::Undo).expect("undone");
    assert!(
        plan.actions
            .iter()
            .any(|a| matches!(a, PersistenceAction::DeleteReminderRule(id) if *id == rule.id)),
        "the rule edit still inverts"
    );
    assert!(
        !plan.actions.iter().any(|a| matches!(
            a,
            PersistenceAction::RecordReminderDismissal(_)
                | PersistenceAction::RecordReminderSnooze(_)
                | PersistenceAction::RecordReminderDelivery(_)
        )),
        "no action addresses the delivery record"
    );
}

/// US-3/S4 (AC-1, the catalogue-only verb): a journaled clear inverts
/// through one verbatim resurrect per cleared rule, id-ascending.
#[test]
fn us3_s4_cleared_set_resurrects_id_ascending() {
    let mut h = Harness::new();
    let board = h.board();
    let (_stack, tasks) = seeded_stack(&mut h, board, 1);
    let task = tasks[0];
    let mut rules = Vec::new();
    for seq in 1..=3 {
        rules.push(added_rule(&mut h, task, i64::from(seq)));
    }
    rules.sort_by_key(|rule| rule.id);
    h.exec(&StateCommand::ClearReminderRules { task })
        .expect("cleared");
    assert!(h.disk.reminders.rules.is_empty(), "the clear cleared");
    let plan = h.exec_plan(&StateCommand::Undo).expect("undone");
    let resurrected: Vec<_> = plan
        .actions
        .iter()
        .filter_map(|a| match a {
            PersistenceAction::UpsertReminderRule(rule) => Some(rule.id),
            _ => None,
        })
        .collect();
    let expected: Vec<_> = rules.iter().map(|rule| rule.id).collect();
    assert_eq!(resurrected, expected, "id-ascending verbatim resurrect");
    for rule in &rules {
        assert_eq!(
            h.disk.reminders.rules.get(&rule.id),
            Some(rule),
            "each cleared rule came back verbatim"
        );
    }
}

#[test]
fn delete_label_journals_pre_images_and_undo_restores_label_and_memberships() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task_a = h.task(stack, "a");
    let task_b = h.task(stack, "b");
    let label = h.label(board);
    h.exec(&StateCommand::AssignLabel {
        task: task_a,
        label,
    })
    .expect("assigned");
    let plan = h
        .exec_plan(&StateCommand::DeleteLabel { id: label })
        .expect("deleted");
    // The delete journals the full cascade pre-images (label + stamped
    // membership removals).
    let Some(PersistenceAction::RecordJournal(entry)) = plan.actions.last() else {
        panic!("RecordJournal rides last");
    };
    assert!(matches!(entry.facts, UndoFacts::PreImages { .. }));
    assert!(h.disk.labels[&label].deleted);
    assert!(!matches!(
        h.disk.tasks[&task_a].label_memberships.get(&label),
        Some(crate::entities::MembershipState::Added { .. })
    ));
    h.exec(&StateCommand::Undo).expect("undone");
    // The label is live again…
    assert!(!h.disk.labels[&label].deleted);
    // …and the member task's membership re-Added through the inverse.
    assert!(matches!(
        h.disk.tasks[&task_a].label_memberships.get(&label),
        Some(crate::entities::MembershipState::Added { .. })
    ));
    // The unassigned member stays unassigned (the entry's own facts).
    assert!(!matches!(
        h.disk.tasks[&task_b].label_memberships.get(&label),
        Some(crate::entities::MembershipState::Added { .. })
    ));
}

#[test]
fn undo_of_delete_label_refuses_when_a_member_membership_diverged() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    let checked = h.label(board);
    let unrelated = {
        h.exec(&StateCommand::CreateLabel {
            board,
            title: "unrelated".into(),
            color: crate::entities::Color::new("ff00ff"),
        })
        .expect("created");
        *h.disk.labels.keys().last().expect("label row")
    };
    for label in [checked, unrelated] {
        h.exec(&StateCommand::AssignLabel { task, label })
            .expect("assigned");
    }
    h.exec(&StateCommand::DeleteLabel { id: checked })
        .expect("deleted");
    // An unrelated label's membership edit must not refuse (the
    // covered-field discipline — only the deleted label's own
    // membership stamp is checked).
    h.exec(&StateCommand::UnassignLabel {
        task,
        label: unrelated,
    })
    .expect("unassigned unrelated");
    // Two retreats: past the unrelated edit, then the label restore.
    h.exec(&StateCommand::Undo)
        .expect("undone the unrelated edit");
    h.exec(&StateCommand::Undo).expect("restored the label");
    assert!(!h.disk.labels[&checked].deleted);
    // A fresh delete + a direct edit to the *checked* membership does
    // refuse, field-named.
    h.exec(&StateCommand::DeleteLabel { id: checked })
        .expect("re-deleted");
    let mut diverged = h.disk.tasks[&task].clone();
    diverged.label_memberships.insert(
        checked,
        crate::entities::MembershipState::Added { at: ts(5) },
    );
    h.disk.tasks.insert(task, diverged);
    h.sync();
    let err = h.exec(&StateCommand::Undo);
    assert!(matches!(
        err,
        Err(CommandError::TargetNoLongerInvertible {
            field: UndoField::Membership,
            ..
        })
    ));
}

#[test]
fn restore_label_on_a_live_label_is_the_accepted_noop() {
    let mut h = Harness::new();
    let board = h.board();
    let label = h.label(board);
    let plan = h
        .exec_plan(&StateCommand::RestoreLabel { id: label })
        .expect("planned");
    assert_eq!(plan.actions, Vec::new());
    assert!(matches!(plan.outcome, CommandOutcome::NoOp));
}

#[test]
fn restore_label_of_an_unknown_id_is_typed() {
    let mut h = Harness::new();
    let stranger = crate::ids::LabelId::from(uuid::Uuid::from_u128(7_777));
    let err = h.exec(&StateCommand::RestoreLabel { id: stranger });
    assert!(matches!(err, Err(CommandError::UnknownLabel(_))));
}

#[test]
fn restore_label_then_undo_re_deletes_and_redo_re_restores() {
    let mut h = Harness::new();
    let board = h.board();
    let label = h.label(board);
    h.exec(&StateCommand::DeleteLabel { id: label })
        .expect("deleted");
    let outcome = h
        .exec(&StateCommand::RestoreLabel { id: label })
        .expect("restored");
    assert!(matches!(outcome, CommandOutcome::LabelRestored { .. }));
    assert!(!h.disk.labels[&label].deleted);
    // Undo the restore: the label is tombstoned again through the
    // ordinary DeleteLabel.
    h.exec(&StateCommand::Undo).expect("undone");
    assert!(h.disk.labels[&label].deleted);
    // Redo re-plans the forward intent: live again.
    h.exec(&StateCommand::Redo {
        consent: RedoConsent::None,
    })
    .expect("redone");
    assert!(!h.disk.labels[&label].deleted);
}

#[test]
fn delete_time_entry_journals_pre_images_and_undo_restores_the_row_verbatim() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    h.exec(&StateCommand::LogTime {
        task,
        start: ts(400),
        end: ts(500),
        kind: crate::tracking::TimeEntryKind::Work,
    })
    .expect("logged");
    let entry_id = *h.disk.tracking.entries.keys().next().expect("entry row");
    let row_before = h.disk.tracking.entries[&entry_id].clone();
    h.exec(&StateCommand::DeleteTimeEntry { id: entry_id })
        .expect("deleted");
    assert!(!h.disk.tracking.entries.contains_key(&entry_id));
    mark_journal_pushed(&mut h);
    h.exec(&StateCommand::Undo).expect("undone");
    // The row returns byte-identical (id, task, start/end, description,
    // both stamps — the pre-image payload is the resurrect source).
    assert_eq!(h.disk.tracking.entries.get(&entry_id), Some(&row_before));
    // The flush trigger enqueued (the delete's own UpdateAppData shape).
    assert!(
        h.disk.outbox.iter().any(
            |pending| matches!(pending.op, crate::outbox::LocalOp::UpdateAppData(t) if t == task)
        ),
        "the restore enqueued the document-lane flush trigger"
    );
}

#[test]
fn undo_of_delete_time_entry_refuses_when_a_row_reappeared() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    h.exec(&StateCommand::LogTime {
        task,
        start: ts(400),
        end: ts(500),
        kind: crate::tracking::TimeEntryKind::Work,
    })
    .expect("logged");
    let entry_id = *h.disk.tracking.entries.keys().next().expect("entry row");
    let mut forged = h.disk.tracking.entries[&entry_id].clone();
    h.exec(&StateCommand::DeleteTimeEntry { id: entry_id })
        .expect("deleted");
    // A present same-id row with different content is divergence (ids
    // are minted once): refuse, never clobber.
    forged.start = ts(405);
    h.disk.tracking.entries.insert(entry_id, forged);
    h.sync();
    let err = h.exec(&StateCommand::Undo);
    assert!(matches!(
        err,
        Err(CommandError::TargetNoLongerInvertible {
            field: UndoField::Deleted,
            ..
        })
    ));
}

#[test]
fn restore_time_entry_undo_re_deletes_the_restored_row() {
    // The #1187 regression: undoing a CLI `track restore` must answer
    // the re-delete inverse. The restore's own journal shape carries a
    // `before: None` time-entry pre-image (the row was hard-absent
    // pre-restore), which the inverse synthesis must accept — the
    // `Some`-demanding shape belongs to the delete family's journal.
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    h.exec(&StateCommand::LogTime {
        task,
        start: ts(400),
        end: ts(500),
        kind: crate::tracking::TimeEntryKind::Work,
    })
    .expect("logged");
    let entry_id = *h.disk.tracking.entries.keys().next().expect("entry row");
    let payload = h.disk.tracking.entries[&entry_id].clone();
    h.exec(&StateCommand::DeleteTimeEntry { id: entry_id })
        .expect("deleted");
    h.exec(&StateCommand::RestoreTimeEntry {
        entry: Box::new(payload),
    })
    .expect("restored");
    h.exec(&StateCommand::Undo).expect("the restore undoes");
    assert!(
        !h.disk.tracking.entries.contains_key(&entry_id),
        "the undo re-deleted the restored row"
    );
    // Redo re-restores (the line's child is the restore, replayed
    // through the ordinary catalogue).
    h.exec(&StateCommand::Redo {
        consent: RedoConsent::None,
    })
    .expect("the re-delete redoes");
    assert!(
        h.disk.tracking.entries.contains_key(&entry_id),
        "the redo re-materialized the row"
    );
}

#[test]
fn undo_of_a_reopen_restores_the_closed_row_exactly() {
    // US-4/AC-1: the reopen's undo restores the target row byte-exact —
    // values AND stamps; the close-all row's closure is a separate fact
    // the undo never resurrects (US-4/S2).
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    let CommandOutcome::HabitCreated(habit) = h
        .exec(&StateCommand::CreateHabit {
            board,
            title: "Stretch".into(),
            target: crate::habit::HabitTarget::PerDay(
                crate::habit::NonZeroCount::new(1).expect("valid quota"),
            ),
        })
        .expect("habit created")
    else {
        panic!("expected HabitCreated");
    };
    let CommandOutcome::TrackingStarted { entry: opened, .. } = h
        .exec(&StateCommand::StartTracking {
            task,
            kind: crate::tracking::TimeEntryKind::Work,
        })
        .expect("tracking started")
    else {
        panic!("expected TrackingStarted");
    };
    // The habit start closes the task runner (a close-all row the
    // reopen below will also not resurrect).
    let CommandOutcome::HabitTrackingStarted {
        entry: habit_open, ..
    } = h
        .exec(&StateCommand::StartHabitTracking { habit })
        .expect("habit tracking started")
    else {
        panic!("expected HabitTrackingStarted");
    };
    let closed_before_reopen = h.disk.tracking.entries[&opened.id].clone();
    // Reopen: the habit runner closes, the task row reopens. The
    // habit runner's CLOSURE is the separate fact the undo must leave
    // standing (captured post-reopen).
    h.exec(&StateCommand::ReopenTimeEntry { id: opened.id })
        .expect("reopened");
    assert!(h.disk.tracking.entries[&opened.id].end.is_none());
    assert!(h.disk.habits.time_log[&habit_open.id].end.is_some());
    let habit_closed_by_reopen = h.disk.habits.time_log[&habit_open.id].clone();
    h.exec(&StateCommand::Undo).expect("undone");
    // Byte-exact: the target row is the pre-reopen closed fact —
    // values, `updated_at`, and stamps alike.
    assert_eq!(
        h.disk.tracking.entries.get(&opened.id),
        Some(&closed_before_reopen),
        "the undo restores the closed row exactly (stamps included)"
    );
    // The close-all row's closure stands: undoing the reopen never
    // resurrects the habit runner (US-4/S2) — the closure is a
    // separate fact.
    assert_eq!(
        h.disk.habits.time_log.get(&habit_open.id),
        Some(&habit_closed_by_reopen),
        "the close-all closure is a separate fact the undo leaves standing"
    );
    // Redo re-plans the journaled intent (the reopen again).
    h.exec(&StateCommand::Redo {
        consent: RedoConsent::None,
    })
    .expect("the reopen redoes");
    assert!(h.disk.tracking.entries[&opened.id].end.is_none());
    assert!(h.disk.habits.time_log[&habit_open.id].end.is_some());
}

#[test]
fn undo_of_a_reopen_habit_entry_restores_exactly() {
    // The habit-log twin of the reopen undo: byte-exact restore through
    // the verbatim verb.
    let mut h = Harness::new();
    let board = h.board();
    let CommandOutcome::HabitCreated(habit) = h
        .exec(&StateCommand::CreateHabit {
            board,
            title: "Stretch".into(),
            target: crate::habit::HabitTarget::PerDay(
                crate::habit::NonZeroCount::new(1).expect("valid quota"),
            ),
        })
        .expect("habit created")
    else {
        panic!("expected HabitCreated");
    };
    let CommandOutcome::HabitTrackingStarted { entry: opened, .. } = h
        .exec(&StateCommand::StartHabitTracking { habit })
        .expect("habit tracking started")
    else {
        panic!("expected HabitTrackingStarted");
    };
    h.exec(&StateCommand::StopHabitTracking { habit })
        .expect("stopped");
    let closed_before_reopen = h.disk.habits.time_log[&opened.id].clone();
    h.exec(&StateCommand::ReopenHabitTimeEntry { id: opened.id })
        .expect("reopened");
    assert!(h.disk.habits.time_log[&opened.id].end.is_none());
    h.exec(&StateCommand::Undo).expect("undone");
    assert_eq!(
        h.disk.habits.time_log.get(&opened.id),
        Some(&closed_before_reopen),
        "the undo restores the closed habit row exactly (stamps included)"
    );
}

#[test]
fn a_reopened_entry_edited_since_refuses_the_reopen_undo() {
    // The reopen inverse's checked scope is the row's `updated_at`
    // (chunk 2, D-e9): a value edit between the reopen and its undo
    // moved a fact, and the edit's own mask undo re-stamps — the
    // reopen's restore would clobber that fact, so it refuses typed
    // (the `a_logged_entry_adjusted_since_refuses_the_log_time_undo`
    // twin; never a silent clobber).
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    let CommandOutcome::TrackingStarted { entry: opened, .. } = h
        .exec(&StateCommand::StartTracking {
            task,
            kind: crate::tracking::TimeEntryKind::Work,
        })
        .expect("tracking started")
    else {
        panic!("expected TrackingStarted");
    };
    h.exec(&StateCommand::StopTracking).expect("stopped");
    h.exec(&StateCommand::ReopenTimeEntry { id: opened.id })
        .expect("reopened");
    h.exec(&StateCommand::AdjustTimeEntry {
        id: opened.id,
        start: Some(ts(400)),
        end: None,
        kind: None,
    })
    .expect("edited after the reopen");
    // The later edit undoes first (its mask inverse re-stamps the row
    // — that fresh stamp is exactly what the reopen's guard reads).
    h.exec(&StateCommand::Undo).expect("the edit undoes");
    let err = h.exec(&StateCommand::Undo);
    assert!(matches!(
        err,
        Err(CommandError::TargetNoLongerInvertible {
            field: UndoField::UpdatedAt,
            ..
        })
    ));
}

#[test]
fn us4_s3_undo_of_a_closing_adjust_restores_the_open_row() {
    // The D23 close-end fence is retired (chunk 2, D-e9/D-e12): the
    // closing adjust journals PreImages and its inverse restores the
    // open row verbatim — the pre-adjust stamps, never a re-stamp.
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    let CommandOutcome::TrackingStarted { entry: opened, .. } = h
        .exec(&StateCommand::StartTracking {
            task,
            kind: crate::tracking::TimeEntryKind::Work,
        })
        .expect("tracking started")
    else {
        panic!("expected TrackingStarted");
    };
    let open_before_adjust = h.disk.tracking.entries[&opened.id].clone();
    let started_at = h.disk.tracking.entries[&opened.id].start;
    h.exec(&StateCommand::AdjustTimeEntry {
        id: opened.id,
        start: None,
        end: Some(started_at + chrono::TimeDelta::try_hours(1).expect("1 h is representable")),
        kind: None,
    })
    .expect("the adjust closed the open entry");
    assert!(h.disk.tracking.entries[&opened.id].end.is_some());
    h.exec(&StateCommand::Undo).expect("undone");
    // The open row restored exact: `end = None`, the pre-adjust row
    // byte-identical (a re-stamp would forge a different fact, #900).
    assert_eq!(
        h.disk.tracking.entries.get(&opened.id),
        Some(&open_before_adjust),
        "the closing adjust's undo restores the open row verbatim"
    );
}

#[test]
fn start_stop_tracking_stay_refused_with_the_reworded_reason() {
    // The composite fence keeps its serde-stable variant (chunk 2,
    // D-e12): the refusal is typed on the stored journal fact.
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    for command in [
        StateCommand::StartTracking {
            task,
            kind: crate::tracking::TimeEntryKind::Work,
        },
        StateCommand::StopTracking,
    ] {
        let start_len = h.journal.entries.len();
        h.exec(&command).expect("the composite plans");
        let entry = h
            .journal
            .entries
            .get(start_len)
            .expect("the composite journaled");
        assert!(matches!(
            entry.facts,
            crate::journal::UndoFacts::NotUndoable(
                crate::journal::NotUndoableReason::TrackingSurface
            )
        ));
        let err = h.exec(&StateCommand::Undo).expect_err("the head refuses");
        assert!(matches!(
            err,
            CommandError::TargetNotUndoable(crate::journal::NotUndoableReason::TrackingSurface)
        ));
    }
}

#[test]
fn restore_time_entry_round_trips_and_conflicts_typed() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    h.exec(&StateCommand::LogTime {
        task,
        start: ts(400),
        end: ts(500),
        kind: crate::tracking::TimeEntryKind::Work,
    })
    .expect("logged");
    let entry_id = *h.disk.tracking.entries.keys().next().expect("entry row");
    let payload = h.disk.tracking.entries[&entry_id].clone();
    h.exec(&StateCommand::DeleteTimeEntry { id: entry_id })
        .expect("deleted");
    // The forward verb restores a journaled payload verbatim.
    let outcome = h
        .exec(&StateCommand::RestoreTimeEntry {
            entry: Box::new(payload.clone()),
        })
        .expect("restored");
    assert!(matches!(outcome, CommandOutcome::EntryRestored { .. }));
    assert_eq!(h.disk.tracking.entries.get(&entry_id), Some(&payload));
    // A direct dispatch onto a present different row refuses typed.
    let mut mutant = payload.clone();
    mutant.start = ts(405);
    let err = h.exec(&StateCommand::RestoreTimeEntry {
        entry: Box::new(mutant),
    });
    assert!(matches!(err, Err(CommandError::TimeEntryAlreadyPresent(_))));
    // A gone owner task is a typed rejection.
    let mut orphan = payload.clone();
    orphan.task = crate::ids::TaskId::from_uuid(h.ids.new_task_id().as_uuid());
    let err = h.exec(&StateCommand::RestoreTimeEntry {
        entry: Box::new(orphan),
    });
    assert!(matches!(err, Err(CommandError::UnknownTask(_))));
}

#[test]
fn delete_habit_journals_pre_images_and_undo_restores_the_tombstone_target() {
    let mut h = Harness::new();
    let board = h.board();
    h.exec(&StateCommand::CreateHabit {
        board,
        title: "habit".into(),
        target: habit_target(),
    })
    .expect("created");
    let habit_id = *h.disk.habits.habits.keys().next().expect("habit row");
    let habit_before = h.disk.habits.habits[&habit_id].clone();
    h.exec(&StateCommand::LogHabit { habit: habit_id })
        .expect("logged");
    let events_before = h.disk.habits.events.clone();
    h.exec(&StateCommand::DeleteHabit { habit: habit_id })
        .expect("deleted");
    assert!(h.disk.habits.habits[&habit_id].deleted);
    h.exec(&StateCommand::Undo).expect("undone");
    // The habit is live again on its pre-tombstone values with a fresh
    // deleted clock; the log map is untouched (D26 — history outlives
    // the tracker, pinned as structural map equality).
    let after = &h.disk.habits.habits[&habit_id];
    assert!(!after.deleted);
    assert_eq!(after.title, habit_before.title);
    assert_eq!(after.target, habit_before.target);
    assert_eq!(after.order, habit_before.order);
    assert_eq!(after.clocks.title, habit_before.clocks.title);
    assert_eq!(after.clocks.target, habit_before.clocks.target);
    assert_eq!(after.clocks.order, habit_before.clocks.order);
    assert_eq!(h.disk.habits.events, events_before);
}

#[test]
fn restore_habit_on_a_live_habit_is_the_accepted_noop() {
    let mut h = Harness::new();
    let board = h.board();
    h.exec(&StateCommand::CreateHabit {
        board,
        title: "habit".into(),
        target: habit_target(),
    })
    .expect("created");
    let habit_id = *h.disk.habits.habits.keys().next().expect("habit row");
    let plan = h
        .exec_plan(&StateCommand::RestoreHabit { id: habit_id })
        .expect("planned");
    assert_eq!(plan.actions, Vec::new());
    assert!(matches!(plan.outcome, CommandOutcome::NoOp));
}

#[test]
fn restore_habit_then_undo_re_deletes_through_delete_habit() {
    let mut h = Harness::new();
    let board = h.board();
    h.exec(&StateCommand::CreateHabit {
        board,
        title: "habit".into(),
        target: habit_target(),
    })
    .expect("created");
    let habit_id = *h.disk.habits.habits.keys().next().expect("habit row");
    h.exec(&StateCommand::DeleteHabit { habit: habit_id })
        .expect("deleted");
    let outcome = h
        .exec(&StateCommand::RestoreHabit { id: habit_id })
        .expect("restored");
    assert!(matches!(outcome, CommandOutcome::HabitRestored { .. }));
    assert!(!h.disk.habits.habits[&habit_id].deleted);
    // Undo the restore: tombstoned again through the ordinary
    // DeleteHabit.
    h.exec(&StateCommand::Undo).expect("undone");
    assert!(h.disk.habits.habits[&habit_id].deleted);
    // Redo re-plans the forward intent: live again.
    h.exec(&StateCommand::Redo {
        consent: RedoConsent::None,
    })
    .expect("redone");
    assert!(!h.disk.habits.habits[&habit_id].deleted);
}

#[test]
fn label_habit_and_time_entry_restore_entries_carry_the_board_tag() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    let label = h.label(board);
    h.exec(&StateCommand::LogTime {
        task,
        start: ts(400),
        end: ts(500),
        kind: crate::tracking::TimeEntryKind::Work,
    })
    .expect("logged");
    let entry_id = *h.disk.tracking.entries.keys().next().expect("entry row");
    let payload = h.disk.tracking.entries[&entry_id].clone();
    h.exec(&StateCommand::CreateHabit {
        board,
        title: "habit".into(),
        target: habit_target(),
    })
    .expect("created");
    let habit_id = *h.disk.habits.habits.keys().next().expect("habit row");
    h.exec(&StateCommand::DeleteLabel { id: label })
        .expect("label deleted");
    h.exec(&StateCommand::RestoreLabel { id: label })
        .expect("label restored");
    h.exec(&StateCommand::DeleteTimeEntry { id: entry_id })
        .expect("entry deleted");
    h.exec(&StateCommand::RestoreTimeEntry {
        entry: Box::new(payload),
    })
    .expect("entry restored");
    h.exec(&StateCommand::DeleteHabit { habit: habit_id })
        .expect("habit deleted");
    h.exec(&StateCommand::RestoreHabit { id: habit_id })
        .expect("habit restored");
    for entry in &h.journal.entries {
        match entry.command {
            StateCommand::DeleteLabel { .. }
            | StateCommand::RestoreLabel { .. }
            | StateCommand::DeleteTimeEntry { .. }
            | StateCommand::RestoreTimeEntry { .. }
            | StateCommand::DeleteHabit { .. }
            | StateCommand::RestoreHabit { .. } => {
                assert_eq!(entry.board, Some(board), "tag for {entry:?}");
            }
            _ => {}
        }
    }
}

#[test]
fn a_retired_restore_class_reason_still_refuses_with_its_recorded_reason() {
    // Persisted-journal compatibility (D-7): a pre-#901 entry carrying
    // the retired `RestoreClass` reason decodes unchanged and keeps
    // refusing with that reason.
    let ids = CountingIds::new();
    let entry = JournalEntry {
        id: ids.new_journal_id(),
        parent: None,
        command: StateCommand::RequestSync,
        facts: UndoFacts::NotUndoable(NotUndoableReason::RestoreClass),
        ops: Vec::new(),
        pushed: false,
        board: None,
        created_at: ts(100),
    };
    let journal = JournalState {
        entries: vec![entry],
        head: None,
    };
    let head = journal.entries[0].id;
    let journal = JournalState {
        head: Some(head),
        ..journal
    };
    let err = plan_undo(
        &Harness::new().app(),
        &[],
        &journal,
        UndoScope::Global,
        &ids,
        &crate::reminders::ReminderDefaults::default(),
        Harness::day(),
        ts(200),
        None,
    )
    .expect_err("refuses");
    assert!(matches!(
        err,
        CommandError::TargetNotUndoable(NotUndoableReason::RestoreClass)
    ));
}

#[test]
fn the_restore_family_new_shapes_round_trip_serde() {
    let ids = CountingIds::new();
    let rule = crate::reminders::ReminderRule {
        id: crate::ids::ReminderRuleId::from(uuid::Uuid::from_u128(7_101)),
        task: crate::ids::TaskId::from(uuid::Uuid::from_u128(7_102)),
        kind: crate::reminders::ReminderKind::DueOffset(
            crate::reminders::ReminderOffset::before(chrono::TimeDelta::minutes(-30))
                .expect("valid"),
        ),
        insistence: crate::reminders::Insistence::Normal,
        created_at: ts(100),
        updated_at: ts(100),
        by: None,
    };
    let payload = crate::tracking::TimeEntry {
        id: crate::ids::TimeEntryId::from(uuid::Uuid::from_u128(7_103)),
        task: crate::ids::TaskId::from(uuid::Uuid::from_u128(7_102)),
        task_title: "t".into(),
        start: ts(400),
        end: Some(ts(500)),
        created_at: ts(400),
        updated_at: ts(400),
        kind: crate::tracking::TimeEntryKind::Work,
        by: None,
        start_stamp: None,
        end_stamp: None,
    };
    let entry = JournalEntry {
        id: ids.new_journal_id(),
        parent: None,
        command: StateCommand::RestoreTimeEntry {
            entry: Box::new(payload.clone()),
        },
        facts: UndoFacts::PreImages {
            images: vec![
                PreImage::ReminderRule {
                    id: rule.id,
                    before: Some(Box::new(rule.clone())),
                },
                PreImage::TimeEntry {
                    id: payload.id,
                    before: None,
                },
            ],
            watermark: UndoWatermark::default(),
        },
        ops: Vec::new(),
        pushed: false,
        board: None,
        created_at: ts(100),
    };
    let json = serde_json::to_string(&entry).expect("serializes");
    let back: JournalEntry = serde_json::from_str(&json).expect("decodes");
    assert_eq!(back, entry);
    // The three new arms decode byte-stably.
    for command in [
        StateCommand::RestoreLabel {
            id: crate::ids::LabelId::from(uuid::Uuid::from_u128(7_104)),
        },
        StateCommand::RestoreTimeEntry {
            entry: Box::new(payload),
        },
        StateCommand::RestoreHabit {
            id: crate::ids::HabitId::from(uuid::Uuid::from_u128(7_105)),
        },
    ] {
        let json = serde_json::to_string(&command).expect("serializes");
        let back: StateCommand = serde_json::from_str(&json).expect("decodes");
        assert_eq!(back, command);
    }
    // The retired reason decodes unchanged (serde stability).
    let json = serde_json::to_string(&NotUndoableReason::RestoreClass).unwrap();
    let back: NotUndoableReason = serde_json::from_str(&json).unwrap();
    assert_eq!(back, NotUndoableReason::RestoreClass);
}

// ---- the restore-family proptests ------------------------------------------

fn label_fixture(h: &mut Harness, board: crate::ids::BoardId) -> crate::ids::LabelId {
    h.label(board)
}

fn habit_fixture(h: &mut Harness, board: crate::ids::BoardId) -> crate::ids::HabitId {
    h.exec(&StateCommand::CreateHabit {
        board,
        title: "habit".into(),
        target: habit_target(),
    })
    .expect("created");
    *h.disk.habits.habits.keys().next().expect("habit row")
}

fn entry_fixture(h: &mut Harness, task: crate::ids::TaskId) -> crate::ids::TimeEntryId {
    h.exec(&StateCommand::LogTime {
        task,
        start: ts(400),
        end: ts(500),
        kind: crate::tracking::TimeEntryKind::Work,
    })
    .expect("logged");
    *h.disk.tracking.entries.keys().next().expect("entry row")
}

proptest! {
    #![proptest_config(proptest_config(16))]

    /// P1 (the C8 P2 shape generalized): for a generated task, label
    /// (with a member), habit, and time entry, delete → undo (the
    /// restore) leaves every content field at its pre-delete value
    /// modulo the documented fresh-clock fields. (The restore-entry
    /// re-delete/redo legs ride the forward restore verbs — covered by
    /// the dedicated round-trip tests above; the head-move line makes
    /// undo-of-delete itself the restore step here.)
    #[test]
    fn restore_undo_round_trips_never_lose_fields(n in 1usize..=3) {
        let mut h = Harness::new();
        let board = h.board();
        let (_stack, tasks) = seeded_stack(&mut h, board, n);
        let label = label_fixture(&mut h, board);
        let habit = habit_fixture(&mut h, board);
        h.exec(&StateCommand::AssignLabel { task: tasks[0], label })
            .expect("assigned");
        let entry = entry_fixture(&mut h, tasks[0]);
        let pre_task = h.disk.tasks[&tasks[0]].clone();
        let pre_label = h.disk.labels[&label].clone();
        let pre_habit = h.disk.habits.habits[&habit].clone();
        let pre_entry = h.disk.tracking.entries[&entry].clone();

        // Task: delete → undo → every content field at its pre value.
        h.exec(&StateCommand::DeleteTask { id: tasks[0] }).expect("deleted");
        h.exec(&StateCommand::Undo).expect("restored");
        let after = &h.disk.tasks[&tasks[0]];
        prop_assert!(!after.deleted);
        prop_assert_eq!(&after.title, &pre_task.title);
        prop_assert_eq!(after.stack, pre_task.stack);
        prop_assert_eq!(after.order, pre_task.order);
        prop_assert_eq!(after.duedate, pre_task.duedate);
        prop_assert_eq!(after.done, pre_task.done);
        prop_assert_eq!(after.clocks.title, pre_task.clocks.title);
        prop_assert_eq!(after.clocks.position, pre_task.clocks.position);

        // Label: delete → undo → live again, title verbatim, the member
        // task's membership re-Added through the composite inverse.
        h.exec(&StateCommand::DeleteLabel { id: label }).expect("deleted");
        h.exec(&StateCommand::Undo).expect("restored");
        prop_assert!(!h.disk.labels[&label].deleted);
        prop_assert_eq!(&h.disk.labels[&label].title, &pre_label.title);
        let membership_added = matches!(
            h.disk.tasks[&tasks[0]].label_memberships.get(&label),
            Some(crate::entities::MembershipState::Added { .. })
        );
        prop_assert!(membership_added);

        // Habit: delete → undo → live again, title/target verbatim.
        h.exec(&StateCommand::DeleteHabit { habit }).expect("deleted");
        h.exec(&StateCommand::Undo).expect("restored");
        prop_assert!(!h.disk.habits.habits[&habit].deleted);
        prop_assert_eq!(&h.disk.habits.habits[&habit].title, &pre_habit.title);
        prop_assert_eq!(h.disk.habits.habits[&habit].target, pre_habit.target);

        // Time entry: delete → undo → the row returns verbatim.
        h.exec(&StateCommand::DeleteTimeEntry { id: entry }).expect("deleted");
        h.exec(&StateCommand::Undo).expect("restored");
        prop_assert_eq!(h.disk.tracking.entries.get(&entry), Some(&pre_entry));
    }

    /// P2: over a generated stack with N tasks × M rules, undo of the
    /// delete leaves exactly the rules the cascade removed — no more,
    /// no fewer — byte-identical.
    #[test]
    fn rule_resurrect_restores_exactly_the_cascaded_set(n in 1usize..=3, m in 1usize..=3) {
        let mut h = Harness::new();
        let board = h.board();
        let (stack, tasks) = seeded_stack(&mut h, board, n);
        let mut rules_before = std::collections::BTreeMap::new();
        for (i, task) in tasks.iter().enumerate() {
            for j in 0..m {
                let distinct: i64 = (i * 10 + j)
                    .try_into()
                    .expect("fixture sizes fit an i64");
                h.exec(&StateCommand::AddReminderRule {
                    task: *task,
                    offset: crate::reminders::ReminderOffset::before(
                        chrono::TimeDelta::try_minutes(-30 - distinct)
                            .expect("representable"),
                    )
                    .expect("valid"),
                    at: None,
                    insistence: crate::reminders::Insistence::Normal,
                })
                .expect("rule");
            }
        }
        for (id, rule) in &h.disk.reminders.rules {
            rules_before.insert(*id, rule.clone());
        }
        prop_assert_eq!(rules_before.len(), n * m);
        h.exec(&StateCommand::DeleteStack { id: stack }).expect("deleted");
        prop_assert!(h.disk.reminders.rules.is_empty());
        mark_journal_pushed(&mut h);
        h.exec(&StateCommand::Undo).expect("undone");
        prop_assert_eq!(h.disk.reminders.rules, rules_before);
    }
}

/// P3 (the D-6 fence property, re-proven over the migrated table): the
/// ceremony, reminder-surface, and reflection families never journal
/// `PreImages` — the #901 reclassification moved exactly three rows.
#[test]
fn ceremony_and_surface_fences_hold() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    // The #354 reclassification (UF1) moved Add/Remove/ClearReminderRule
    // out of the fenced family into the PreImages catalogue — their
    // coverage lives in the us1/us2/us3 fold tests below. The fence
    // keeps the delivery-surface representatives (the hard-constraint
    // rows) plus mute (R-1).
    let reminder_surface = [
        StateCommand::SnoozeReminder {
            reminder: crate::reminders::ReminderRef::Default(task),
            occurrence: ts(500),
            postpone: chrono::TimeDelta::minutes(5),
        },
        StateCommand::SetTaskRemindersMuted { task, muted: true },
        StateCommand::CreateAdhocAlarm {
            label: "a".into(),
            when: crate::reminders::AdhocWhen::In(chrono::TimeDelta::minutes(9)),
            insistence: crate::reminders::Insistence::Normal,
        },
    ];
    let reflection_surface = [StateCommand::RecordReflection {
        cadence: crate::reflection::ReviewCadence::Day,
        text: "review".into(),
        mood: None,
        energy: None,
        flags: std::collections::BTreeSet::default(),
    }];
    let ceremonies = [
        // The wave-1 board-edit reclassification (#357) moved the
        // mechanical board edits out of the fence; the representatives
        // stay still-fenced verbs.
        StateCommand::ResetBoard { board },
        StateCommand::UnbindBoard { board },
    ];
    for command in reminder_surface
        .into_iter()
        .chain(reflection_surface)
        .chain(ceremonies)
    {
        if let Ok(plan) = h.exec_plan(&command) {
            if plan.actions.is_empty() {
                continue;
            }
            let Some(PersistenceAction::RecordJournal(entry)) = plan.actions.last() else {
                panic!("RecordJournal rides last for {command:?}");
            };
            assert!(
                !matches!(entry.facts, UndoFacts::PreImages { .. }),
                "a fenced family journaled PreImages for {command:?}"
            );
        }
    }
}

// ---- HF1: the skip/unskip mirror-verb inverse (2026-11-21) -------------

/// The skip's journal entry carries the prior row shape (or none) as
/// its pre-image; the undo plans the mirror verb; the mark flips and
/// the count survives; redo re-applies the mark. The `LogHabit` under
/// the skip stays reachable on the line (its own invertibility is
/// HF2's; here it simply pops as the next entry when it is newest).
#[test]
fn a_skip_journal_entry_inverts_through_the_mirror_verb() {
    let mut h = Harness::new();
    let board = h.board();
    let outcome = h
        .exec(&StateCommand::CreateHabit {
            board,
            title: "water".into(),
            target: crate::habit::HabitTarget::PerDay(crate::habit::NonZeroCount::new(2).unwrap()),
        })
        .expect("accepted");
    let habit = match outcome {
        CommandOutcome::HabitCreated(id) => id,
        other => panic!("expected HabitCreated, got {other:?}"),
    };
    h.exec(&StateCommand::LogHabit { habit }).expect("accepted");
    h.exec(&StateCommand::SkipHabit { habit })
        .expect("accepted");
    // The window date derives from the harness clock; find the touched
    // window from the journal entry instead of hardcoding.
    let entry = h.journal.entries.last().expect("journaled").clone();
    let key = match &entry.command {
        StateCommand::SkipHabit { .. } => crate::habit::HabitLogKey {
            habit,
            window: crate::habit::WindowStart::of_period(
                crate::habit::PeriodKind::Day,
                Harness::day().today(ts(1_000_060)),
            ),
        },
        _ => panic!("expected the skip journaled"),
    };
    assert!(derived_skip(&h.disk, habit, key.window));
    assert_eq!(derived_count(&h.disk, habit, key.window), 1);
    // Undo: the mirror verb flips the mark, keeps the count.
    h.exec(&StateCommand::Undo).expect("undone");
    assert!(
        !derived_skip(&h.disk, habit, key.window),
        "the mark cleared"
    );
    assert_eq!(
        derived_count(&h.disk, habit, key.window),
        1,
        "the count survived"
    );
    // Redo re-applies the skip intent.
    h.exec(&StateCommand::Redo {
        consent: RedoConsent::None,
    })
    .expect("redone");
    assert!(
        derived_skip(&h.disk, habit, key.window),
        "redo re-applied the mark"
    );
    // The pre-image round-trips through the persisted journal.
    let persisted = h.disk.clone();
    let restored: JournalState =
        serde_json::from_str(&serde_json::to_string(&persisted.journal).unwrap()).unwrap();
    let restored_entry = restored.entries.last().expect("journaled").clone();
    assert_eq!(restored_entry.command, entry.command);
}

/// The skip of an EMPTY window (pre-image "none" shape) inverts the
/// same way — the mark flips, the row stays a count-0 unmarked row
/// (analytically identical to absence for every projection).
#[test]
fn a_skip_of_an_empty_window_inverts_to_the_unmarked_row() {
    let mut h = Harness::new();
    let board = h.board();
    let outcome = h
        .exec(&StateCommand::CreateHabit {
            board,
            title: "run".into(),
            target: crate::habit::HabitTarget::PerDay(crate::habit::NonZeroCount::new(1).unwrap()),
        })
        .expect("accepted");
    let habit = match outcome {
        CommandOutcome::HabitCreated(id) => id,
        other => panic!("expected HabitCreated, got {other:?}"),
    };
    h.exec(&StateCommand::SkipHabit { habit })
        .expect("accepted");
    let key = crate::habit::HabitLogKey {
        habit,
        window: crate::habit::WindowStart::of_period(
            crate::habit::PeriodKind::Day,
            Harness::day().today(ts(1_000_060)),
        ),
    };
    assert!(derived_skip(&h.disk, habit, key.window));
    h.exec(&StateCommand::Undo).expect("undone");
    assert!(
        !derived_skip(&h.disk, habit, key.window),
        "the mark cleared on the none-pre-image shape too"
    );
    assert_eq!(derived_count(&h.disk, habit, key.window), 0);
}

// ---- UF2: the UndoTo/RedoTo walk planners (#353) -----------------------

/// Builds the fork fixture the walk tests share: board → stack → task
/// "alpha" (entry 1), undo, task "beta" (entry 2) — two sibling
/// branches under the stack's fork, head on "beta".
fn fork_fixture() -> (Harness, crate::ids::JournalId, crate::ids::JournalId) {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let _alpha = h.task(stack, "alpha");
    h.exec(&StateCommand::Undo).expect("undo alpha");
    let _beta = h.task(stack, "beta");
    let beta_entry = h.journal.entries.last().expect("beta journaled").id;
    let alpha_entry = h.journal.entries[h.journal.entries.len() - 2].id;
    (h, alpha_entry, beta_entry)
}

/// US-2/AC-1 (W-5): the ancestor walk lands the head exactly on the
/// target — every intermediate inverse applied (the task the newer
/// entries created is gone from state), one merged batch, the receipt
/// naming the walk's final undone entry.
#[test]
fn us2_ac1_undo_to_lands_head_exactly_on_target() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let alpha = h.task(stack, "alpha");
    let beta = h.task(stack, "beta");
    let gamma = h.task(stack, "gamma");
    let alpha_entry = h.journal.entries[2].id;
    let beta_entry = h.journal.entries[3].id;
    let gamma_entry = h.journal.entries[4].id;
    // Batch shape: one plan, N steps' inverses, one head move onto the
    // target (the walk's internal head moves name the interim entries).
    let plan = h
        .exec_plan(&StateCommand::UndoTo {
            target: alpha_entry,
        })
        .expect("the ancestor walk commits");
    let target_moves = plan
        .actions
        .iter()
        .filter(|action| {
            matches!(action, PersistenceAction::MoveJournalHead(Some(id)) if *id == alpha_entry)
        })
        .count();
    assert_eq!(target_moves, 1, "the walk ends on the target's head move");
    assert!(matches!(plan.outcome, CommandOutcome::Undone { entry } if entry == beta_entry));
    assert_eq!(
        h.journal.head,
        Some(alpha_entry),
        "head lands on the target"
    );
    assert!(h.journal.entry(gamma_entry).is_some());
    // The state reflects the earlier point: beta and gamma are gone
    // (their inverses tombstoned them), alpha still stands.
    let tasks = h.app().tasks;
    assert!(tasks.get(&alpha).is_some_and(|task| !task.deleted));
    assert!(tasks.get(&beta).is_some_and(|task| task.deleted));
    assert!(tasks.get(&gamma).is_some_and(|task| task.deleted));
}

/// US-2/AC-2 (W-5): a target not on the current line refuses typed —
/// `TargetNotInLine` for both verbs, head unmoved — the stale picker
/// row after an intervening edit. `RedoTo` additionally refuses a
/// non-descendant sibling that `UndoTo` accepts (the direction law).
#[test]
fn us2_ac2_stale_target_refuses_typed() {
    let (mut h, alpha_entry, beta_entry) = fork_fixture();
    // Head is beta; alpha is a *sibling*, not an ancestor: UndoTo
    // refuses typed.
    let now = h.tick();
    let err = plan_undo_to(
        &h.app(),
        &h.outbox,
        &h.journal,
        alpha_entry,
        &h.ids,
        &crate::reminders::ReminderDefaults::default(),
        Harness::day(),
        now,
        None,
    )
    .expect_err("a sibling is not an ancestor");
    assert!(matches!(err, CommandError::TargetNotInLine));
    assert_eq!(h.journal.head, Some(beta_entry), "head unmoved");
    // And an unknown/evicted id refuses for both verbs (no fork in
    // common with the head — the stale-picker-row case).
    let stranger = h.ids.new_journal_id();
    let now = h.tick();
    let err = plan_undo_to(
        &h.app(),
        &h.outbox,
        &h.journal,
        stranger,
        &h.ids,
        &crate::reminders::ReminderDefaults::default(),
        Harness::day(),
        now,
        None,
    )
    .expect_err("a foreign id is not on the line");
    assert!(matches!(err, CommandError::TargetNotInLine));
    let now = h.tick();
    let err = plan_redo_to(
        &h.app(),
        &h.outbox,
        &h.journal,
        stranger,
        RedoConsent::None,
        &h.ids,
        &crate::reminders::ReminderDefaults::default(),
        Harness::day(),
        now,
        None,
    )
    .expect_err("a foreign id is not reachable");
    assert!(matches!(err, CommandError::TargetNotInLine));
}

/// US-1/S2b (W-5): the walk stops at a `NotUndoable` entry on the path
/// — the planner's own typed refusal surfaces verbatim (never a skip),
/// and because an error plan emits no actions the head stays exactly
/// where the walk started.
#[test]
fn us1_s2b_walk_stops_at_unreachable_target() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let _alpha = h.task(stack, "alpha");
    let board_entry = h.journal.entries[0].id;
    let alpha_entry = h.journal.entries[2].id;
    // Splice a `NotUndoable` surface entry between the board ceremony
    // and the task entry (the by-hand construction is the only way to
    // place a refusing entry below an undoable one — real surfaces
    // cannot journal a newer entry above an undone line). The walk's
    // law: the refusal stops the walk before crossing it, and the
    // ceremony's ancestors stay unreachable with it.
    let mut fence = h.journal.entries[1].clone();
    fence.id = h.ids.new_journal_id();
    fence.parent = Some(board_entry);
    fence.command = StateCommand::SnoozeReminder {
        reminder: crate::reminders::ReminderRef::Adhoc(crate::ids::AdhocAlarmId::from_uuid(
            uuid::Uuid::nil(),
        )),
        occurrence: chrono::DateTime::from_timestamp(1_000, 0).expect("timestamp"),
        postpone: chrono::TimeDelta::try_seconds(600).expect("positive duration"),
    };
    fence.facts = UndoFacts::NotUndoable(crate::journal::NotUndoableReason::ReminderSurface);
    let fence_id = fence.id;
    h.journal.entries.insert(2, fence);
    h.journal.entries[3].parent = Some(fence_id);
    // The splice rides the disk mirror too — the wrapper's exec
    // re-reads the journal from the persisted shape.
    h.disk.journal = h.journal.clone();
    h.sync();
    let beta_entry = h.journal.entries[3].id;
    assert_eq!(h.journal.head, Some(beta_entry));
    // The walk to the board ceremony stops at the fence: the planner's
    // typed refusal surfaces verbatim (never a skip), and because an
    // error plan emits no actions the head stays where the walk began.
    let now = h.tick();
    let err = plan_undo_to(
        &h.app(),
        &h.outbox,
        &h.journal,
        board_entry,
        &h.ids,
        &crate::reminders::ReminderDefaults::default(),
        Harness::day(),
        now,
        None,
    )
    .expect_err("the fence blocks the walk");
    assert!(
        matches!(
            err,
            CommandError::TargetNotUndoable(crate::journal::NotUndoableReason::ReminderSurface)
        ),
        "the walk refuses before crossing the unreachable entry"
    );
    assert_eq!(h.journal.head, Some(beta_entry), "head unmoved");
    // The bounded target just below the fence (the fence itself) still
    // serves — landing *on* a refusing entry needs no crossing.
    let outcome = h
        .exec(&StateCommand::UndoTo { target: fence_id })
        .expect("the walk stops exactly at the fence");
    assert!(matches!(outcome, CommandOutcome::Undone { .. }));
    assert_eq!(h.journal.head, Some(fence_id));
    // The alpha entry (now parented under the fence) is unchanged.
    assert_eq!(
        h.journal.entry(alpha_entry).map(|e| e.parent),
        Some(Some(fence_id))
    );
}

/// US-3/AC-1 (W-5): the regression fence — plain `Redo` keeps the D5
/// greatest-child choice even with two siblings present. The picker
/// never changes the reflex's semantics; `RedoTo` is the only way to
/// the non-greatest branch.
#[test]
fn us3_ac1_redo_greatest_child_unchanged_with_siblings() {
    let (mut h, _alpha_entry, beta_entry) = fork_fixture();
    // The reflex's starting point is the picker's: the head sits at
    // the fork (beta undone), two siblings beneath it.
    h.exec(&StateCommand::Undo)
        .expect("undo beta back to the fork");
    let outcome = h
        .exec(&StateCommand::Redo {
            consent: RedoConsent::None,
        })
        .expect("redo plans");
    match outcome {
        CommandOutcome::Redone { entry } => {
            assert_eq!(entry, beta_entry, "greatest child (newest) wins");
        }
        other => panic!("expected Redone, got {other:?}"),
    }
}

/// US-1/S2 (W-5): the sibling walk — `RedoTo` takes the *non-greatest*
/// branch (the one thing repeated `Redo` cannot express), replans the
/// forward intents, and lands the head on the chosen branch's tip with
/// the receipt naming it. The v1 composes: plain `Redo` afterwards has
/// no children left on the chosen branch.
#[test]
fn us1_s2_redo_to_takes_the_chosen_sibling_branch() {
    let (mut h, alpha_entry, _beta_entry) = fork_fixture();
    // Without the picker verb, repeated Redo lands on beta (the fence
    // above); with it, alpha is reachable directly.
    let now = h.tick();
    let plan = plan_redo_to(
        &h.app(),
        &h.outbox,
        &h.journal,
        alpha_entry,
        RedoConsent::None,
        &h.ids,
        &crate::reminders::ReminderDefaults::default(),
        Harness::day(),
        now,
        None,
    )
    .expect("the sibling walk plans");
    // One merged batch, one final head move onto the branch tip.
    let head_moves = plan
        .actions
        .iter()
        .filter(|action| {
            matches!(action, PersistenceAction::MoveJournalHead(Some(id)) if *id == alpha_entry)
        })
        .count();
    assert_eq!(head_moves, 1, "the walk ends on the branch tip's move");
    assert!(matches!(plan.outcome, CommandOutcome::Redone { .. }));
    // Commit through the wrapper and verify the terminal state.
    let outcome = h
        .exec(&StateCommand::RedoTo {
            target: alpha_entry,
            consent: RedoConsent::None,
        })
        .expect("the sibling walk commits");
    match outcome {
        CommandOutcome::Redone { entry } => assert_eq!(entry, alpha_entry, "the tip is named"),
        other => panic!("expected Redone, got {other:?}"),
    }
    assert_eq!(h.journal.head, Some(alpha_entry));
    // The presented state reflects the chosen branch's head: the walk
    // undid beta back to the fork, then replanned alpha's forward
    // intent (a fresh live row — redo is a new edit).
    let tasks = h.app().tasks;
    let alpha_live = tasks
        .values()
        .any(|task| task.title == "alpha" && !task.deleted);
    let beta_live = tasks
        .values()
        .any(|task| task.title == "beta" && !task.deleted);
    assert!(alpha_live, "the chosen branch's content is live");
    assert!(!beta_live, "the abandoned sibling stays parked");
}

// ---- the zero-input journal-addressed restore (D-5, W-10) ---------------

/// US-5/AC-3 (W-10): a `DeleteTimeEntry` head whose capture carries no
/// row (`before: None`, the pre-#901 decode ghost's shape) refuses
/// typed — the bounded honesty of the retention law's edge. A
/// non-delete entry refuses with its own kind, and an unknown journal
/// id refuses before anything plans.
#[test]
fn us5_ac3_none_preimage_refuses_typed() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let _task = h.task(stack, "t");
    let non_delete_head = h.journal.head.expect("the line has entries");
    let ghost_id = crate::ids::JournalId::from_uuid(uuid::Uuid::now_v7());
    let entry_id = crate::ids::TimeEntryId::from_uuid(uuid::Uuid::now_v7());
    let ghost_stamp = h.tick();
    h.journal.entries.push(crate::journal::JournalEntry {
        id: ghost_id,
        parent: Some(non_delete_head),
        command: StateCommand::DeleteTimeEntry { id: entry_id },
        facts: UndoFacts::PreImages {
            images: vec![PreImage::TimeEntry {
                id: entry_id,
                before: None,
            }],
            watermark: UndoWatermark::default(),
        },
        ops: Vec::new(),
        pushed: false,
        board: None,
        created_at: ghost_stamp,
    });
    // Not-a-delete: an edit entry's id names no restorable row.
    match h.exec(&StateCommand::RestoreTimeEntryFromJournal {
        from: non_delete_head,
    }) {
        Err(CommandError::JournalEntryNotTimeEntryDelete(_)) => {}
        other => panic!("typed not-a-delete refusal, got {other:?}"),
    }
    // The `None` pre-image ghost.
    match h.exec(&StateCommand::RestoreTimeEntryFromJournal { from: ghost_id }) {
        Err(CommandError::JournalEntryPreImageMissing(_)) => {}
        other => panic!("typed none-preimage refusal, got {other:?}"),
    }
    // Unknown id (evicted or never existed).
    let unknown = crate::ids::JournalId::from_uuid(uuid::Uuid::now_v7());
    match h.exec(&StateCommand::RestoreTimeEntryFromJournal { from: unknown }) {
        Err(CommandError::UnknownJournalEntry(id)) => assert_eq!(id, unknown),
        other => panic!("typed unknown-id refusal, got {other:?}"),
    }
}

/// US-5/S3 (W-10): the wrapper reads the delete's pre-image and
/// re-materializes the row verbatim through the pinned payload verb;
/// the journaled head is the *wrapper* with `PreImages` of its own
/// writes, so the global undo re-deletes (the #1187 law) and redo
/// re-restores.
#[test]
fn us5_s3_from_journal_restores_verbatim_and_journals() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    h.exec(&StateCommand::LogTime {
        task,
        start: ts(400),
        end: ts(500),
        kind: crate::tracking::TimeEntryKind::Work,
    })
    .expect("logged");
    let entry_id = *h.disk.tracking.entries.keys().next().expect("entry row");
    let row_before = h.disk.tracking.entries[&entry_id].clone();
    h.exec(&StateCommand::DeleteTimeEntry { id: entry_id })
        .expect("deleted");
    let delete_journal_id = h.journal.head.expect("the delete journaled");
    // A newer edit on top: plain undo would walk it back too — the
    // out-of-line restore must not.
    h.exec(&StateCommand::UpdateTask {
        id: task,
        changes: crate::messages::TaskChanges {
            title: Some("renamed on top".into()),
            ..Default::default()
        },
    })
    .expect("edited");
    let outcome = h
        .exec(&StateCommand::RestoreTimeEntryFromJournal {
            from: delete_journal_id,
        })
        .expect("restored from the journal");
    assert!(matches!(outcome, CommandOutcome::EntryRestored { id } if id == entry_id));
    assert_eq!(
        h.disk.tracking.entries.get(&entry_id),
        Some(&row_before),
        "the row came back verbatim from the pre-image"
    );
    // The journaled head is the wrapper itself.
    let head = h
        .journal
        .entry(h.journal.head.expect("the restore journaled"))
        .expect("head entry");
    assert_eq!(
        head.command,
        StateCommand::RestoreTimeEntryFromJournal {
            from: delete_journal_id
        },
        "the wrapper intent is what the line records"
    );
    assert!(matches!(head.facts, UndoFacts::PreImages { .. }));
    // Undo re-deletes (the #1187 law, the wrapper's own undo).
    h.exec(&StateCommand::Undo).expect("undone");
    assert!(!h.disk.tracking.entries.contains_key(&entry_id));
    h.exec(&StateCommand::Redo {
        consent: RedoConsent::None,
    })
    .expect("redone");
    assert_eq!(h.disk.tracking.entries.get(&entry_id), Some(&row_before));
}

/// US-6/S1 (W-10/W-11): the CLI-resolved journal id and the GUI
/// roster's journal id plan the *same* engine arm — the roster row's
/// `journal_id` is the wrapper's target, an already-restored equal row
/// is the accepted no-op (nothing journaled), and a direct
/// `plan_command` route is the typed `EngineRouted` rejection (the
/// wrapper is journal-addressed; the catalogue never sees it).
#[test]
fn us6_s1_cli_verb_and_gui_verb_share_the_engine_arm() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    h.exec(&StateCommand::LogTime {
        task,
        start: ts(400),
        end: ts(500),
        kind: crate::tracking::TimeEntryKind::Work,
    })
    .expect("logged");
    let entry_id = *h.disk.tracking.entries.keys().next().expect("entry row");
    h.exec(&StateCommand::DeleteTimeEntry { id: entry_id })
        .expect("deleted");
    // The roster's deleted-entry row carries the journal id both
    // surfaces resolve to.
    let roster = crate::roster::RestoreRoster::derive_parts(
        &h.disk.labels,
        &h.disk.habits,
        &h.disk.tracking,
        &h.journal,
    );
    let from = {
        let [row] = roster.deleted_entries.as_slice() else {
            panic!("one restorable row");
        };
        row.journal_id
    };
    let outcome = h
        .exec(&StateCommand::RestoreTimeEntryFromJournal { from })
        .expect("restored");
    assert!(matches!(outcome, CommandOutcome::EntryRestored { .. }));
    // The exact repeat: the accepted no-op, nothing journaled.
    let head_before = h.journal.head;
    let actions_before = h.journal.entries.len();
    let outcome = h
        .exec(&StateCommand::RestoreTimeEntryFromJournal { from })
        .expect("repeat planned");
    assert!(matches!(outcome, CommandOutcome::NoOp));
    assert_eq!(h.journal.head, head_before, "the no-op journals nothing");
    assert_eq!(h.journal.entries.len(), actions_before);
    // The catalogue route is typed-closed.
    let now = h.tick();
    match plan_command(
        &h.app(),
        &h.outbox,
        &StateCommand::RestoreTimeEntryFromJournal { from },
        &h.ids,
        &crate::reminders::ReminderDefaults::default(),
        Harness::day(),
        now,
        None,
    ) {
        Err(CommandError::EngineRouted) => {}
        other => panic!("the wrapper is journal-routed, got {other:?}"),
    }
}

/// US-3/S5 (W-7, the journey plan's nominated fold name): the
/// clear-all journaled, one undo step restores all n rules verbatim —
/// the same behavior the UF1 corpus pins under
/// `us3_s4_cleared_set_resurrects_id_ascending`; this named twin is
/// the plan §8's exact-name nomination (the fence row's address).
#[test]
fn us3_s5_clear_reminder_rules_undo_restores_all_rules() {
    let mut h = Harness::new();
    let board = h.board();
    let (_stack, tasks) = seeded_stack(&mut h, board, 1);
    let task = tasks[0];
    let mut rules = Vec::new();
    for seq in 1..=3 {
        rules.push(added_rule(&mut h, task, i64::from(seq)));
    }
    h.exec(&StateCommand::ClearReminderRules { task })
        .expect("cleared");
    assert!(h.disk.reminders.rules.is_empty());
    h.exec(&StateCommand::Undo).expect("undone");
    for rule in &rules {
        assert_eq!(
            h.disk.reminders.rules.get(&rule.id),
            Some(rule),
            "one undo step restored the rule verbatim"
        );
    }
}

// ---- #1226 fence (D1ii US-4/AC-1) ---------------------------------------

/// US-4/S1 (W-4's fence): with the payload-enriched projection in
/// place, the plain v1 reflex (`Undo`/`Redo`) keeps its exact
/// semantics — the enriched rows ride along but the walk's outcomes
/// and the line's shape are unchanged.
#[test]
fn us4_s1_plain_reflex_semantics_unchanged_with_enriched_rows() {
    let mut h = Harness::new();
    let board = h
        .exec(&StateCommand::CreateBoard {
            title: "b".into(),
            color: crate::entities::Color::new("000000"),
        })
        .expect("board create");
    let CommandOutcome::CreatedBoard(board) = board else {
        panic!("created board: {board:?}")
    };
    let stack = h
        .exec(&StateCommand::CreateStack {
            board,
            title: "s".into(),
            order: 1,
        })
        .expect("stack create");
    let CommandOutcome::CreatedStack(stack) = stack else {
        panic!("created stack: {stack:?}")
    };
    h.exec(&StateCommand::CreateTask {
        title: "alpha".into(),
        stack,
        order: 1,
    })
    .expect("task one");
    h.exec(&StateCommand::CreateTask {
        title: "beta".into(),
        stack,
        order: 2,
    })
    .expect("task two");

    // The projection carries the enrichment…
    let view = crate::journal::UndoView::derive(&h.journal);
    assert_eq!(view.recent[0].payload.as_deref(), Some("beta"));
    assert_eq!(view.recent[1].payload.as_deref(), Some("alpha"));

    // …and the reflex semantics are byte-identical: two undos drain
    // the line in append order, one redo re-applies the newest child.
    assert!(matches!(
        h.exec(&StateCommand::Undo).expect("undo one"),
        CommandOutcome::Undone { .. }
    ));
    assert!(matches!(
        h.exec(&StateCommand::Undo).expect("undo two"),
        CommandOutcome::Undone { .. }
    ));
    assert!(
        h.app()
            .tasks
            .values()
            .filter(|t| t.title == "beta")
            .all(|t| t.deleted),
        "beta is gone after two undos"
    );
    let view = crate::journal::UndoView::derive(&h.journal);
    assert_eq!(view.branch_children.len(), 1, "one sibling branch");
    // Both undone tasks hang off the line as the walk's abandoned
    // steps; the head's direct child is `alpha`.
    assert_eq!(view.branch_children[0].payload.as_deref(), Some("alpha"));
    assert!(matches!(
        h.exec(&StateCommand::Redo {
            consent: RedoConsent::None
        })
        .expect("redo one"),
        CommandOutcome::Redone { .. }
    ));
    assert!(
        h.app()
            .tasks
            .values()
            .filter(|t| t.title == "alpha")
            .any(|t| !t.deleted),
        "the newest child (alpha) re-applies first"
    );
    assert!(matches!(
        h.exec(&StateCommand::Redo {
            consent: RedoConsent::None
        })
        .expect("redo two"),
        CommandOutcome::Redone { .. }
    ));
    assert!(
        h.app()
            .tasks
            .values()
            .filter(|t| t.title == "beta")
            .any(|t| !t.deleted),
        "beta is back after the second redo"
    );
}

// ---- the 2026-11-30 mutant-kill batch (#1604) --------------------------
//
// Each test pins one guard/one capture arm the mutation sweep caught
// surviving; the lowest layer (this pure harness) is the right tier for
// every one of them.

/// The redo-consent gate's scope facts count only the DELETED board's
/// live subtree and the DELETED board's pending ops: a foreign board's
/// live rows and ops stay out of the confirmation prompt, tombstoned
/// rows of the deleted board stay out too, and the ref-delete /
/// label-op / board-op arms each key on the gate board exactly.
#[test]
fn redo_of_delete_board_counts_scope_facts_from_its_own_live_subtree() {
    let mut h = Harness::new();
    let board = h.board();
    let live_stack = h.stack(board);
    let live_task = h.task(live_stack, "t");
    let live_label = h.label(board);
    // A tombstoned stack / task / label of the SAME board: the gate
    // must not count them.
    let dead_stack = h.stack(board);
    let dead_task = h.task(live_stack, "dead");
    let dead_label = h.label(board);
    h.exec(&StateCommand::DeleteTask { id: dead_task })
        .expect("deleted task");
    h.exec(&StateCommand::DeleteStack { id: dead_stack })
        .expect("deleted stack");
    h.exec(&StateCommand::DeleteLabel { id: dead_label })
        .expect("deleted label");
    // A foreign board with its own live subtree and pending ops: the
    // gate must not count any of them.
    let other = h.board();
    let other_stack = h.stack(other);
    let _other_task = h.task(other_stack, "o");
    let other_label = h.label(other);
    h.exec(&StateCommand::UpdateLabel {
        id: other_label,
        changes: crate::messages::LabelChanges {
            title: Some("renamed".into()),
            ..Default::default()
        },
    })
    .expect("renamed");
    // Ref-delete ops key their board exactly: one for the gate board,
    // one for the foreign board (decode-shaped outbox rows — the
    // ref-delete grammar the push pipeline writes).
    h.disk.outbox.push(crate::outbox::PendingOp {
        op_id: h.ids.new_op_id(),
        op: crate::outbox::LocalOp::DeleteRemoteStack {
            board,
            stack: crate::ids::RemoteStackRef {
                board: crate::ids::RemoteBoardId::deck(7),
                stack: crate::ids::RemoteStackId::deck(41),
            },
        },
        queued_at: ts(h.now),
    });
    h.disk.outbox.push(crate::outbox::PendingOp {
        op_id: h.ids.new_op_id(),
        op: crate::outbox::LocalOp::DeleteRemoteStack {
            board: other,
            stack: crate::ids::RemoteStackRef {
                board: crate::ids::RemoteBoardId::deck(7),
                stack: crate::ids::RemoteStackId::deck(42),
            },
        },
        queued_at: ts(h.now),
    });
    // The gate board is bound: `bound` rides the receipt.
    let mut bound_board = h.disk.boards[&board].clone();
    bound_board.remote = Some(crate::ids::RemoteBoardBinding {
        connector: crate::ids::ConnectorId::from("test"),
        board: crate::ids::RemoteBoardId::deck(7),
    });
    h.disk.boards.insert(board, bound_board);
    h.sync();

    h.exec(&StateCommand::DeleteBoard { board })
        .expect("deleted");
    h.exec(&StateCommand::Undo).expect("undone");
    let err = h
        .exec(&StateCommand::Redo {
            consent: RedoConsent::None,
        })
        .expect_err("the board re-delete needs consent");
    assert!(
        matches!(
            &err,
            CommandError::RedoConfirmationRequired {
                stacks: 1,
                tasks: 1,
                labels: 1,
                pending_ops: 1,
                bound: true,
                ..
            }
        ),
        "the gate counts the board's own live subtree and its own pending ops, got {err:?}"
    );
    let _ = (live_task, live_label);
}

/// Decision 46 (#2000): the consent strip's scope facts count the
/// board's live habits — the re-delete now tombstones them, so the
/// informed-consent receipt names them. Lowest layer: the facts
/// function itself (the engine-level refusal routing is the sibling
/// scope-facts test above's shape).
#[test]
fn delete_redo_scope_facts_count_the_boards_live_habits() {
    let mut h = Harness::new();
    let board = h.board();
    let habit = habit_fixture(&mut h, board);
    // A live habit on a foreign board: outside the gate's scope.
    let other = h.board();
    let foreign = habit_fixture(&mut h, other);
    let (.., habits, _pending, _bound) = delete_redo_scope_facts(&h.app(), &h.outbox, board);
    assert_eq!(habits, 1, "only the doomed board's live habits count");
    let _ = (habit, foreign);
}

/// The synthesis verbs' capture (#1519): a `TombstoneHabitEvent`
/// command's journal entry carries the event row pre-image (`before:
/// Some`) AND the post-write watermark stamp — and the honest undo
/// restores the captured row verbatim through the
/// `HabitEventTombstoned` inverse.
#[test]
fn a_tombstone_entry_captures_the_event_row_pre_image_and_post_stamp() {
    let mut h = Harness::new();
    let board = h.board();
    let habit = match h
        .exec(&StateCommand::CreateHabit {
            board,
            title: "water".into(),
            target: crate::habit::HabitTarget::PerDay(
                crate::habit::NonZeroCount::new(1).expect("valid quota"),
            ),
        })
        .expect("created")
    {
        CommandOutcome::HabitCreated(id) => id,
        other => panic!("expected HabitCreated, got {other:?}"),
    };
    h.exec(&StateCommand::LogHabit { habit }).expect("logged");
    let event = *h.disk.habits.events.keys().next().expect("minted event");
    h.exec(&StateCommand::TombstoneHabitEvent { event })
        .expect("tombstoned");

    let entry = h.journal.entries.last().expect("journaled").clone();
    let UndoFacts::PreImages { images, watermark } = &entry.facts else {
        panic!("a tombstone journals PreImages");
    };
    let pre_row = images.iter().find_map(|image| match image {
        PreImage::HabitEventRow {
            id: image_id,
            before,
        } if *image_id == event => Some(*before),
        _ => None,
    });
    let Some(Some(pre_row)) = pre_row else {
        panic!("the tombstone captures the alive pre row, got {pre_row:?}");
    };
    assert!(
        pre_row.deleted.is_none(),
        "the captured pre row is the alive row"
    );
    assert!(matches!(
        watermark.0.get(&JournalEntity::HabitEvent(event)),
        Some(EntityStamps::HabitEvent(post)) if post.deleted.is_some()
    ));

    // The honest undo restores the captured row verbatim.
    h.exec(&StateCommand::Undo).expect("undone");
    let restored = h.disk.habits.events.get(&event).expect("row");
    assert!(
        restored.deleted.is_none(),
        "the undo un-tombstones the captured fact"
    );
}

/// The synthesis verbs' verbatim-row guard: a row that moved since the
/// tombstone (any fact, here the tombstone stamp itself) refuses the
/// undo typed — never a stale restore.
#[test]
fn undo_of_a_tombstone_refuses_when_the_row_moved_since() {
    let mut h = Harness::new();
    let board = h.board();
    let habit = match h
        .exec(&StateCommand::CreateHabit {
            board,
            title: "water".into(),
            target: crate::habit::HabitTarget::PerDay(
                crate::habit::NonZeroCount::new(1).expect("valid quota"),
            ),
        })
        .expect("created")
    {
        CommandOutcome::HabitCreated(id) => id,
        other => panic!("expected HabitCreated, got {other:?}"),
    };
    h.exec(&StateCommand::LogHabit { habit }).expect("logged");
    let event = *h.disk.habits.events.keys().next().expect("minted event");
    h.exec(&StateCommand::TombstoneHabitEvent { event })
        .expect("tombstoned");

    // A third-party write moves the row's tombstone stamp.
    let row = h.disk.habits.events.get_mut(&event).expect("row");
    row.deleted = Some(crate::habit_event::HabitEventTombstone {
        at: ts(h.now + 9_999),
        by: None,
    });
    h.sync();

    let err = h
        .exec(&StateCommand::Undo)
        .expect_err("the moved row refuses the undo");
    assert!(
        matches!(
            err,
            CommandError::TargetNoLongerInvertible {
                entity: JournalEntity::HabitEvent(moved),
                field: UndoField::HabitEvents,
            } if moved == event
        ),
        "the guard names the moved event, got {err:?}"
    );
}

/// The journal-restore resolution (#1187): a decoded
/// `RestoreTimeEntryFromJournal` entry resolves its payload from the
/// addressed entry's OWN `DeleteTimeEntry` pre-image — never the first
/// `TimeEntry` image in the list (the decode-ghost two-image entry the
/// resolution order must survive).
#[test]
fn a_journal_restore_resolves_the_addressed_entry_row_not_a_sibling_image() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    h.exec(&StateCommand::LogTime {
        task,
        start: ts(400),
        end: ts(500),
        kind: crate::tracking::TimeEntryKind::Work,
    })
    .expect("logged");
    let sibling = *h.disk.tracking.entries.keys().next().expect("minted row");
    let sibling_row = h.disk.tracking.entries[&sibling].clone();

    // The addressed delete's payload: a hard-absent row the restore
    // must resurrect.
    let target_id = crate::ids::TimeEntryId::from(uuid::Uuid::from_u128(0xE2));
    let mut target_row = sibling_row.clone();
    target_row.id = target_id;
    target_row.start = ts(700);
    target_row.end = Some(ts(800));

    let head_before = h.journal.head.expect("a head");
    let g_id = crate::ids::JournalId::from(uuid::Uuid::from_u128(0xE10));
    let f_id = crate::ids::JournalId::from(uuid::Uuid::from_u128(0xE11));
    let delete_entry = JournalEntry {
        id: g_id,
        board: Some(board),
        created_at: ts(h.now),
        parent: Some(head_before),
        command: StateCommand::DeleteTimeEntry { id: target_id },
        facts: UndoFacts::PreImages {
            images: vec![
                // The sibling image FIRST: a resolution by list order
                // picks the wrong row.
                PreImage::TimeEntry {
                    id: sibling,
                    before: Some(Box::new(sibling_row)),
                },
                PreImage::TimeEntry {
                    id: target_id,
                    before: Some(Box::new(target_row.clone())),
                },
            ],
            watermark: UndoWatermark::default(),
        },
        ops: Vec::new(),
        pushed: false,
    };
    let restore_entry = JournalEntry {
        id: f_id,
        board: Some(board),
        created_at: ts(h.now),
        parent: Some(g_id),
        command: StateCommand::RestoreTimeEntryFromJournal { from: g_id },
        facts: UndoFacts::PreImages {
            images: Vec::new(),
            watermark: UndoWatermark::default(),
        },
        ops: Vec::new(),
        pushed: false,
    };
    h.disk.journal.entries.push(delete_entry);
    h.disk.journal.entries.push(restore_entry);
    h.disk.journal.head = Some(g_id);
    h.sync();

    h.exec(&StateCommand::Redo {
        consent: RedoConsent::None,
    })
    .expect("redone");
    let restored = h
        .disk
        .tracking
        .entries
        .get(&target_id)
        .expect("resurrected");
    assert_eq!(
        restored.start,
        ts(700),
        "the addressed entry's own pre-image is the resurrect payload"
    );
}

/// The window-snapshot resolution: an adjust undo reads the snapshot
/// pair of its OWN habit's window — a sibling habit's
/// `HabitEventWindow` image earlier in the pre-image list never
/// hijacks the inverse (the decode-ghost two-habit entry).
#[test]
fn an_adjust_undo_uses_its_own_habit_window_snapshot() {
    let mut h = Harness::new();
    let board = h.board();
    let mut habit_of = |title: &str| match h
        .exec(&StateCommand::CreateHabit {
            board,
            title: title.into(),
            target: crate::habit::HabitTarget::PerDay(
                crate::habit::NonZeroCount::new(1).expect("valid quota"),
            ),
        })
        .expect("created")
    {
        CommandOutcome::HabitCreated(id) => id,
        other => panic!("expected HabitCreated, got {other:?}"),
    };
    let other = habit_of("other");
    let habit = habit_of("mine");
    let window = crate::habit::WindowStart::of_period(
        crate::habit::PeriodKind::Day,
        Harness::day().today(ts(1_000_000)),
    );
    // The addressed habit's window holds one live completion; its
    // undo tombstones exactly that minted fact.
    h.exec(&StateCommand::LogHabit { habit }).expect("logged");
    let event = h
        .disk
        .habits
        .events
        .values()
        .find(|e| e.habit == habit)
        .expect("minted event")
        .id;

    let head_before = h.journal.head.expect("a head");
    let entry_id = crate::ids::JournalId::from(uuid::Uuid::from_u128(0xE20));
    let stranger_stamp: EventSnapshot = vec![(
        crate::habit_event::HabitEventId::from(uuid::Uuid::from_u128(0xE21)),
        None,
    )];
    let entry = JournalEntry {
        id: entry_id,
        board: Some(board),
        created_at: ts(h.now),
        parent: Some(head_before),
        command: StateCommand::AdjustHabitLog {
            habit,
            window,
            count: 0,
        },
        facts: UndoFacts::PreImages {
            images: vec![
                // The stranger habit's window image FIRST: a
                // resolution by list order hijacks the inverse.
                PreImage::HabitEventWindow {
                    habit: other,
                    window,
                    events: Vec::new(),
                    minted: Vec::new(),
                },
                PreImage::HabitEventWindow {
                    habit,
                    window,
                    events: Vec::new(),
                    minted: vec![event],
                },
            ],
            watermark: UndoWatermark(
                [
                    (
                        JournalEntity::HabitEventWindow(other, window),
                        EntityStamps::HabitEventWindow(stranger_stamp),
                    ),
                    (
                        JournalEntity::HabitEventWindow(habit, window),
                        EntityStamps::HabitEventWindow(vec![(event, None)]),
                    ),
                ]
                .into_iter()
                .collect(),
            ),
        },
        ops: Vec::new(),
        pushed: false,
    };
    h.disk.journal.entries.push(entry);
    h.disk.journal.head = Some(entry_id);
    h.sync();

    h.exec(&StateCommand::Undo).expect("undone");
    let restored = h.disk.habits.events.get(&event).expect("row");
    assert!(
        restored.deleted.is_some(),
        "the undo tombstoned the addressed habit's minted fact"
    );
}

/// The label-clock guard: a label row whose title clock moved since
/// the journaled update refuses the undo typed — never a stale
/// restore through the pre-image diff.
#[test]
fn undo_of_a_label_update_refuses_when_the_title_clock_moved_since() {
    let mut h = Harness::new();
    let board = h.board();
    let label = h.label(board);
    h.exec(&StateCommand::UpdateLabel {
        id: label,
        changes: crate::messages::LabelChanges {
            title: Some("v2".into()),
            ..Default::default()
        },
    })
    .expect("renamed");

    // A third-party write moves both the title and its clock.
    let mut diverged = h.disk.labels[&label].clone();
    diverged.title = "v3".into();
    diverged.clocks.title = ts(h.now + 9_999);
    h.disk.labels.insert(label, diverged);
    h.sync();

    let err = h
        .exec(&StateCommand::Undo)
        .expect_err("the moved label clock refuses the undo");
    assert!(
        matches!(
            err,
            CommandError::TargetNoLongerInvertible {
                entity: JournalEntity::Label(moved),
                field: UndoField::Title,
            } if moved == label
        ),
        "the guard names the label's title field, got {err:?}"
    );
}

/// The `DeleteTask` undo's tombstone-stand guard: a task resurrected
/// since the journaled delete (its `deleted` clock untouched — the
/// peer-merge resurrect shape) refuses; the inverse is never a
/// re-delete of a live row.
#[test]
fn undo_of_a_task_delete_refuses_when_the_tombstone_does_not_stand() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    h.exec(&StateCommand::DeleteTask { id: task })
        .expect("deleted");

    // A peer resurrect: live again on the SAME recorded deleted clock.
    let mut resurrected = h.disk.tasks[&task].clone();
    resurrected.deleted = false;
    h.disk.tasks.insert(task, resurrected);
    h.sync();

    let err = h
        .exec(&StateCommand::Undo)
        .expect_err("the resurrected task refuses the undo");
    assert!(
        matches!(
            err,
            CommandError::TargetNoLongerInvertible {
                entity: JournalEntity::Task(moved),
                field: UndoField::Deleted,
            } if moved == task
        ),
        "the guard names the task's deleted field, got {err:?}"
    );
}

/// The walk budget is the walk's step supply, not a decorative number:
/// an `UndoTo` two entries deep consumes two steps and lands the head
/// exactly on the target.
#[test]
fn undo_to_lands_the_head_on_the_target_across_two_steps() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    let label = h.label(board);
    let stack_entry = h
        .journal
        .entries
        .iter()
        .find(|e| matches!(e.command, StateCommand::CreateStack { .. }))
        .expect("journaled")
        .id;
    h.exec(&StateCommand::UndoTo {
        target: stack_entry,
    })
    .expect("walked");
    assert_eq!(
        h.disk.journal.head,
        Some(stack_entry),
        "the head landed exactly on the target"
    );
    assert!(
        h.disk.tasks[&task].deleted && h.disk.labels[&label].deleted,
        "the create-task and create-label steps undid"
    );
}

/// The legacy row-grammar resolution (the pre-#1520 decode ghost): a
/// `LogHabit` entry carrying TWO `HabitLogRow` pre-images resolves the
/// key, the recorded pre count, and the recorded post stamp from its
/// OWN habit's row — the first-listed stranger habit's row never
/// hijacks the inverse.
#[test]
fn a_legacy_log_undo_resolves_its_own_habits_row_pre_image() {
    let mut h = Harness::new();
    let board = h.board();
    let mut habit_of = |title: &str| match h
        .exec(&StateCommand::CreateHabit {
            board,
            title: title.into(),
            target: crate::habit::HabitTarget::PerDay(
                crate::habit::NonZeroCount::new(5).expect("valid quota"),
            ),
        })
        .expect("created")
    {
        CommandOutcome::HabitCreated(id) => id,
        other => panic!("expected HabitCreated, got {other:?}"),
    };
    let stranger = habit_of("stranger");
    let habit = habit_of("mine");
    let window = crate::habit::WindowStart::of_period(
        crate::habit::PeriodKind::Day,
        Harness::day().today(ts(1_000_000)),
    );
    // The addressed habit's window holds one completion: the derived
    // count 1 matches the recorded post, so the honest undo corrects
    // the count back to the recorded pre (3).
    h.exec(&StateCommand::LogHabit { habit }).expect("logged");
    let stranger_key = crate::habit::HabitLogKey {
        habit: stranger,
        window,
    };
    let key = crate::habit::HabitLogKey { habit, window };
    let row_of = |count: u32, at: i64, skip: bool| crate::habit::HabitLogEntry {
        count,
        clock: ts(at),
        by: None,
        skip,
    };
    let head_before = h.journal.head.expect("a head");
    let entry_id = crate::ids::JournalId::from(uuid::Uuid::from_u128(0xE30));
    let entry = JournalEntry {
        id: entry_id,
        board: Some(board),
        created_at: ts(h.now),
        parent: Some(head_before),
        command: StateCommand::LogHabit { habit },
        facts: UndoFacts::PreImages {
            images: vec![
                // The stranger habit's row FIRST: a resolution by list
                // order (or by any-identity) hijacks the inverse.
                PreImage::HabitLogRow {
                    key: stranger_key,
                    before: Some(row_of(7, 999_000, false)),
                },
                PreImage::HabitLogRow {
                    key,
                    before: Some(row_of(3, 999_000, false)),
                },
            ],
            watermark: UndoWatermark(
                [
                    (
                        JournalEntity::HabitLog(stranger_key),
                        EntityStamps::HabitLog(row_of(9, h.now, false)),
                    ),
                    (
                        JournalEntity::HabitLog(key),
                        EntityStamps::HabitLog(row_of(1, h.now, false)),
                    ),
                ]
                .into_iter()
                .collect(),
            ),
        },
        ops: Vec::new(),
        pushed: false,
    };
    h.disk.journal.entries.push(entry);
    h.disk.journal.head = Some(entry_id);
    h.sync();

    h.exec(&StateCommand::Undo).expect("undone");
    assert_eq!(
        derived_count(&h.disk, habit, window),
        3,
        "the undo corrected the count to the addressed habit's recorded pre"
    );
}

/// The verbatim-row inverse's resolution: a decoded tombstone entry
/// carrying TWO `HabitEventRow` pre-images restores the ADDRESSED
/// event's captured row — the first-listed stranger row never
/// hijacks the inverse (the restore leg and its re-tombstone twin
/// share the resolution law).
#[test]
fn a_tombstone_undo_resolves_the_addressed_event_row_not_a_sibling_image() {
    let mut h = Harness::new();
    let board = h.board();
    let habit = match h
        .exec(&StateCommand::CreateHabit {
            board,
            title: "water".into(),
            target: crate::habit::HabitTarget::PerDay(
                crate::habit::NonZeroCount::new(1).expect("valid quota"),
            ),
        })
        .expect("created")
    {
        CommandOutcome::HabitCreated(id) => id,
        other => panic!("expected HabitCreated, got {other:?}"),
    };
    h.exec(&StateCommand::LogHabit { habit }).expect("logged");
    let event = *h.disk.habits.events.keys().next().expect("minted event");
    let alive_row = *h.disk.habits.events.get(&event).expect("row");

    // The stranger row is a live fact the inverse must never touch.
    let stranger_id = crate::habit_event::HabitEventId::from(uuid::Uuid::from_u128(0xE40));
    let mut stranger_row = alive_row;
    stranger_row.id = stranger_id;
    h.disk.habits.events.insert(stranger_id, stranger_row);
    // The tombstone stands: the addressed row is currently tombstoned
    // (the recorded post stamp verbatim) — the undo's restore payload
    // is the captured ALIVE pre row.
    let mut tombstoned = alive_row;
    tombstoned.deleted = Some(crate::habit_event::HabitEventTombstone {
        at: ts(h.now),
        by: None,
    });
    h.disk.habits.events.insert(event, tombstoned);
    h.sync();

    let head_before = h.journal.head.expect("a head");
    let entry_id = crate::ids::JournalId::from(uuid::Uuid::from_u128(0xE41));
    let entry = JournalEntry {
        id: entry_id,
        board: Some(board),
        created_at: ts(h.now),
        parent: Some(head_before),
        command: StateCommand::TombstoneHabitEvent { event },
        facts: UndoFacts::PreImages {
            images: vec![
                // The stranger row FIRST: a resolution by list order
                // resurrects the wrong fact.
                PreImage::HabitEventRow {
                    id: stranger_id,
                    before: Some(stranger_row),
                },
                PreImage::HabitEventRow {
                    id: event,
                    before: Some(alive_row),
                },
            ],
            watermark: UndoWatermark(
                [(
                    JournalEntity::HabitEvent(event),
                    EntityStamps::HabitEvent(h.disk.habits.events[&event]),
                )]
                .into_iter()
                .collect(),
            ),
        },
        ops: Vec::new(),
        pushed: false,
    };
    h.disk.journal.entries.push(entry);
    h.disk.journal.head = Some(entry_id);
    h.sync();

    h.exec(&StateCommand::Undo).expect("undone");
    assert!(
        h.disk.habits.events[&event].deleted.is_none(),
        "the addressed fact was resurrected"
    );
    assert!(
        h.disk.habits.events[&stranger_id].deleted.is_none(),
        "the stranger fact was never touched"
    );
}

// ---- the 2026-11-30 mutant-kill batch 2 (#1604) ------------------------

/// The `DeletedStack` composite's tombstone-stand guard: a stack
/// resurrected since the journaled delete (its `deleted` clock
/// untouched — the peer-merge resurrect shape) refuses typed.
#[test]
fn undo_of_a_deleted_stack_refuses_when_the_tombstone_does_not_stand() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    h.exec(&StateCommand::DeleteStack { id: stack })
        .expect("deleted");

    let mut resurrected = h.disk.stacks[&stack].clone();
    resurrected.deleted = false;
    h.disk.stacks.insert(stack, resurrected);
    h.sync();

    let err = h
        .exec(&StateCommand::Undo)
        .expect_err("the resurrected stack refuses the undo");
    assert!(
        matches!(
            err,
            CommandError::TargetNoLongerInvertible {
                entity: JournalEntity::Stack(moved),
                field: UndoField::Deleted,
            } if moved == stack
        ),
        "the guard names the stack's deleted field, got {err:?}"
    );
}

/// The `DeletedBoard` composite is all-or-nothing over the children's
/// `deleted` stamps: one resurrected child (clock untouched) refuses
/// the whole restore — per child kind, four guards, four pins
/// (Decision 46, #2000: habits joined the cascade).
#[test]
fn undo_of_a_deleted_board_refuses_when_a_child_habits_tombstone_does_not_stand() {
    let mut h = Harness::new();
    let board = h.board();
    let habit = habit_fixture(&mut h, board);
    h.exec(&StateCommand::DeleteBoard { board })
        .expect("deleted");
    let mut resurrected = h.disk.habits.habits[&habit].clone();
    resurrected.deleted = false;
    h.disk.habits.habits.insert(habit, resurrected);
    h.sync();
    let err = h
        .exec(&StateCommand::Undo)
        .expect_err("the resurrected child habit refuses the undo");
    assert!(matches!(
        err,
        CommandError::TargetNoLongerInvertible {
            entity: JournalEntity::Habit(_),
            field: UndoField::Deleted,
        }
    ));
}

/// Decision 46 (#2000): the composite restore's habits leg — the
/// cascaded habit comes back with the board (values verbatim, the
/// liveness stamp re-minted, the child-restore verbs' semantics) and
/// the confirmed redo re-cascades it.
#[test]
fn delete_board_undo_restores_the_cascaded_habit_and_redo_re_deletes() {
    let mut h = Harness::new();
    let board = h.board();
    let habit = habit_fixture(&mut h, board);
    let pre = h.disk.habits.habits[&habit].clone();
    h.exec(&StateCommand::DeleteBoard { board })
        .expect("deleted");
    assert!(
        h.disk.habits.habits[&habit].deleted,
        "the forward cascade tombstoned the habit"
    );
    h.exec(&StateCommand::Undo).expect("undone");
    let restored = &h.disk.habits.habits[&habit];
    assert!(!restored.deleted, "the habit rides the composite restore");
    assert_eq!(restored.title, pre.title);
    assert_eq!(restored.target, pre.target);
    assert_eq!(restored.order, pre.order);
    assert_eq!(restored.clocks.title, pre.clocks.title);
    assert_eq!(
        restored.clocks.deleted,
        ts(h.now),
        "the fresh liveness stamp"
    );
    h.exec(&StateCommand::Redo {
        consent: RedoConsent::Confirmed,
    })
    .expect("the confirmed redo commits");
    assert!(
        h.disk.habits.habits[&habit].deleted,
        "the redo re-cascades the habit"
    );
}

#[test]
fn undo_of_a_deleted_board_refuses_when_a_child_stacks_tombstone_does_not_stand() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    h.exec(&StateCommand::DeleteBoard { board })
        .expect("deleted");
    let mut resurrected = h.disk.stacks[&stack].clone();
    resurrected.deleted = false;
    h.disk.stacks.insert(stack, resurrected);
    h.sync();
    let err = h
        .exec(&StateCommand::Undo)
        .expect_err("the resurrected child stack refuses the undo");
    assert!(matches!(
        err,
        CommandError::TargetNoLongerInvertible {
            entity: JournalEntity::Stack(_),
            field: UndoField::Deleted,
        }
    ));
}

#[test]
fn undo_of_a_deleted_board_refuses_when_a_child_tasks_tombstone_does_not_stand() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    h.exec(&StateCommand::DeleteBoard { board })
        .expect("deleted");
    let mut resurrected = h.disk.tasks[&task].clone();
    resurrected.deleted = false;
    h.disk.tasks.insert(task, resurrected);
    h.sync();
    let err = h
        .exec(&StateCommand::Undo)
        .expect_err("the resurrected child task refuses the undo");
    assert!(matches!(
        err,
        CommandError::TargetNoLongerInvertible {
            entity: JournalEntity::Task(_),
            field: UndoField::Deleted,
        }
    ));
}

#[test]
fn undo_of_a_deleted_board_refuses_when_a_child_labels_tombstone_does_not_stand() {
    let mut h = Harness::new();
    let board = h.board();
    let label = h.label(board);
    h.exec(&StateCommand::DeleteBoard { board })
        .expect("deleted");
    let mut resurrected = h.disk.labels[&label].clone();
    resurrected.deleted = false;
    h.disk.labels.insert(label, resurrected);
    h.sync();
    let err = h
        .exec(&StateCommand::Undo)
        .expect_err("the resurrected child label refuses the undo");
    assert!(matches!(
        err,
        CommandError::TargetNoLongerInvertible {
            entity: JournalEntity::Label(_),
            field: UndoField::Deleted,
        }
    ));
}

/// The `DeletedLabel` tombstone-stand guard: a label resurrected since
/// the journaled delete refuses typed.
#[test]
fn undo_of_a_deleted_label_refuses_when_the_tombstone_does_not_stand() {
    let mut h = Harness::new();
    let board = h.board();
    let label = h.label(board);
    h.exec(&StateCommand::DeleteLabel { id: label })
        .expect("deleted");
    let mut resurrected = h.disk.labels[&label].clone();
    resurrected.deleted = false;
    h.disk.labels.insert(label, resurrected);
    h.sync();
    let err = h
        .exec(&StateCommand::Undo)
        .expect_err("the resurrected label refuses the undo");
    assert!(matches!(
        err,
        CommandError::TargetNoLongerInvertible {
            entity: JournalEntity::Label(moved),
            field: UndoField::Deleted,
        } if moved == label
    ));
}

/// The `DeletedHabit` tombstone-stand guard: a habit resurrected since
/// the journaled delete refuses typed.
#[test]
fn undo_of_a_deleted_habit_refuses_when_the_tombstone_does_not_stand() {
    let mut h = Harness::new();
    let board = h.board();
    let habit = match h
        .exec(&StateCommand::CreateHabit {
            board,
            title: "run".into(),
            target: crate::habit::HabitTarget::PerDay(
                crate::habit::NonZeroCount::new(1).expect("valid quota"),
            ),
        })
        .expect("created")
    {
        CommandOutcome::HabitCreated(id) => id,
        other => panic!("expected HabitCreated, got {other:?}"),
    };
    h.exec(&StateCommand::DeleteHabit { habit })
        .expect("deleted");
    let mut resurrected = h.disk.habits.habits[&habit].clone();
    resurrected.deleted = false;
    h.disk.habits.habits.insert(habit, resurrected);
    h.sync();
    let err = h
        .exec(&StateCommand::Undo)
        .expect_err("the resurrected habit refuses the undo");
    assert!(matches!(
        err,
        CommandError::TargetNoLongerInvertible {
            entity: JournalEntity::Habit(_),
            field: UndoField::Deleted,
        }
    ));
}

/// The bulk habit restore's undo (#1345): one fact, N re-deletes —
/// every restored habit of the bundle is tombstoned again, and a
/// habit whose content moved since (a third-party title edit) refuses
/// the whole undo typed.
#[test]
fn a_bulk_habit_restore_undo_redeletes_every_restored_habit() {
    let mut h = Harness::new();
    let board = h.board();
    let mut habit_of = |title: &str| match h
        .exec(&StateCommand::CreateHabit {
            board,
            title: title.into(),
            target: crate::habit::HabitTarget::PerDay(
                crate::habit::NonZeroCount::new(1).expect("valid quota"),
            ),
        })
        .expect("created")
    {
        CommandOutcome::HabitCreated(id) => id,
        other => panic!("expected HabitCreated, got {other:?}"),
    };
    let first = habit_of("first");
    let second = habit_of("second");
    h.exec(&StateCommand::DeleteHabit { habit: first })
        .expect("deleted");
    h.exec(&StateCommand::DeleteHabit { habit: second })
        .expect("deleted");
    h.exec(&StateCommand::RestoreHabitsBulk {
        ids: vec![first, second],
    })
    .expect("restored");
    h.exec(&StateCommand::Undo).expect("undone");
    assert!(
        h.disk.habits.habits[&first].deleted && h.disk.habits.habits[&second].deleted,
        "both restored habits re-tombstoned"
    );
}

#[test]
fn a_bulk_habit_restore_undo_refuses_when_a_habits_content_moved_since() {
    let mut h = Harness::new();
    let board = h.board();
    let habit = match h
        .exec(&StateCommand::CreateHabit {
            board,
            title: "run".into(),
            target: crate::habit::HabitTarget::PerDay(
                crate::habit::NonZeroCount::new(1).expect("valid quota"),
            ),
        })
        .expect("created")
    {
        CommandOutcome::HabitCreated(id) => id,
        other => panic!("expected HabitCreated, got {other:?}"),
    };
    h.exec(&StateCommand::DeleteHabit { habit })
        .expect("deleted");
    h.exec(&StateCommand::RestoreHabitsBulk { ids: vec![habit] })
        .expect("restored");

    // A third-party write moves the title and its clock.
    let mut diverged = h.disk.habits.habits[&habit].clone();
    diverged.title = "renamed".into();
    diverged.clocks.title = ts(h.now + 9_999);
    h.disk.habits.habits.insert(habit, diverged);
    h.sync();

    let err = h
        .exec(&StateCommand::Undo)
        .expect_err("the moved habit content refuses the undo");
    assert!(matches!(
        err,
        CommandError::TargetNoLongerInvertible {
            entity: JournalEntity::Habit(_),
            field: UndoField::Title,
        }
    ));
}

/// The bulk label restore's undo (#1345): the labels twin — every
/// restored label re-deleted, and a label whose title or color moved
/// since refuses the whole undo typed, field-named.
#[test]
fn a_bulk_label_restore_undo_redeletes_every_restored_label() {
    let mut h = Harness::new();
    let board = h.board();
    let first = h.label(board);
    let second = h.label(board);
    h.exec(&StateCommand::DeleteLabel { id: first })
        .expect("deleted");
    h.exec(&StateCommand::DeleteLabel { id: second })
        .expect("deleted");
    h.exec(&StateCommand::RestoreLabelsBulk {
        ids: vec![first, second],
    })
    .expect("restored");
    h.exec(&StateCommand::Undo).expect("undone");
    assert!(
        h.disk.labels[&first].deleted && h.disk.labels[&second].deleted,
        "both restored labels re-deleted"
    );
}

#[test]
fn a_bulk_label_restore_undo_refuses_when_a_labels_title_moved_since() {
    let mut h = Harness::new();
    let board = h.board();
    let label = h.label(board);
    h.exec(&StateCommand::DeleteLabel { id: label })
        .expect("deleted");
    h.exec(&StateCommand::RestoreLabelsBulk { ids: vec![label] })
        .expect("restored");
    let mut diverged = h.disk.labels[&label].clone();
    diverged.title = "renamed".into();
    diverged.clocks.title = ts(h.now + 9_999);
    h.disk.labels.insert(label, diverged);
    h.sync();
    let err = h
        .exec(&StateCommand::Undo)
        .expect_err("the moved label title refuses the undo");
    assert!(matches!(
        err,
        CommandError::TargetNoLongerInvertible {
            entity: JournalEntity::Label(_),
            field: UndoField::Title,
        }
    ));
}

#[test]
fn a_bulk_label_restore_undo_refuses_when_a_labels_color_moved_since() {
    let mut h = Harness::new();
    let board = h.board();
    let label = h.label(board);
    h.exec(&StateCommand::DeleteLabel { id: label })
        .expect("deleted");
    h.exec(&StateCommand::RestoreLabelsBulk { ids: vec![label] })
        .expect("restored");
    let mut diverged = h.disk.labels[&label].clone();
    diverged.color = crate::entities::Color::new("123456");
    diverged.clocks.color = ts(h.now + 9_999);
    h.disk.labels.insert(label, diverged);
    h.sync();
    let err = h
        .exec(&StateCommand::Undo)
        .expect_err("the moved label color refuses the undo");
    assert!(matches!(
        err,
        CommandError::TargetNoLongerInvertible {
            entity: JournalEntity::Label(_),
            field: UndoField::Color,
        }
    ));
}

/// The legacy skip inverse selects the mirror verb by the stored
/// command: undoing a pre-#1520 `SkipHabit` entry UNSKIPS (the mark
/// clears); the decode-ghost entry never re-skips through the
/// fallback arm.
#[test]
fn a_legacy_skip_undo_flips_the_posture_through_the_mirror_verb() {
    let mut h = Harness::new();
    let board = h.board();
    let habit = match h
        .exec(&StateCommand::CreateHabit {
            board,
            title: "water".into(),
            target: crate::habit::HabitTarget::PerDay(
                crate::habit::NonZeroCount::new(5).expect("valid quota"),
            ),
        })
        .expect("created")
    {
        CommandOutcome::HabitCreated(id) => id,
        other => panic!("expected HabitCreated, got {other:?}"),
    };
    let window = crate::habit::WindowStart::of_period(
        crate::habit::PeriodKind::Day,
        Harness::day().today(ts(1_000_000)),
    );
    let key = crate::habit::HabitLogKey { habit, window };
    // The CURRENT state shows the recorded post truth: the window is
    // skipped (one mark event) and carries one completion.
    for ordinal in 0..1_u32 {
        let at = ts(1_000_000);
        let id =
            crate::habit_event::legacy_habit_event_id(habit, window.as_date(), at, Some(ordinal));
        h.disk.habits.events.insert(
            id,
            crate::habit_event::HabitEvent {
                id,
                habit,
                kind: crate::habit_event::HabitEventKind::Completion,
                at,
                by: None,
                deleted: None,
            },
        );
    }
    let mark_at = ts(1_000_060);
    let mark_id = crate::habit_event::legacy_habit_event_id(habit, window.as_date(), mark_at, None);
    h.disk.habits.events.insert(
        mark_id,
        crate::habit_event::HabitEvent {
            id: mark_id,
            habit,
            kind: crate::habit_event::HabitEventKind::Skip { window },
            at: mark_at,
            by: None,
            deleted: None,
        },
    );
    let entry = JournalEntry {
        id: crate::ids::JournalId::from(uuid::Uuid::from_u128(0xF01)),
        board: Some(board),
        created_at: ts(1_000_000),
        parent: None,
        command: StateCommand::SkipHabit { habit },
        facts: UndoFacts::PreImages {
            images: vec![PreImage::HabitLogRow {
                key,
                before: Some(crate::habit::HabitLogEntry {
                    count: 1,
                    clock: ts(999_000),
                    by: None,
                    skip: false,
                }),
            }],
            watermark: UndoWatermark(
                [(
                    JournalEntity::HabitLog(key),
                    EntityStamps::HabitLog(crate::habit::HabitLogEntry {
                        count: 1,
                        clock: ts(1_000_000),
                        by: None,
                        skip: true,
                    }),
                )]
                .into_iter()
                .collect(),
            ),
        },
        ops: Vec::new(),
        pushed: false,
    };
    h.disk.journal.entries.push(entry);
    h.disk.journal.head = Some(crate::ids::JournalId::from(uuid::Uuid::from_u128(0xF01)));
    h.sync();

    h.exec(&StateCommand::Undo).expect("undone");
    assert!(
        !derived_skip(&h.disk, habit, window),
        "the legacy skip undo cleared the mark"
    );
    assert_eq!(derived_count(&h.disk, habit, window), 1, "the count stood");
}

/// The pushed `DeletedBoard` undo's retraction (OD-1) covers every
/// board-scoped re-POST enqueue the composite's restore inverses
/// produce: a BOUND label restores through `plan_label_restore`'s
/// pushed shape (a fresh `CreateLabel` re-POST), and that op is
/// retracted with the rest — the restored board comes back unbound,
/// so a re-POST would chase the deleted remote list. The foreign
/// board's pending op rides untouched.
#[test]
fn a_pushed_board_undo_retracts_the_bound_children_repost_creates() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    let label = h.label(board);
    // The pushed/bound seed shape: stack, task, AND label bound.
    bind_board(&mut h, board, stack, &[task]);
    let mut bound_label = h.disk.labels[&label].clone();
    bound_label.remote = Some(crate::ids::RemoteLabelRef {
        board: crate::ids::RemoteBoardId::deck(7),
        label: crate::ids::RemoteLabelId::deck(11),
    });
    h.disk.labels.insert(label, bound_label);
    // A foreign board's pending op: the undo must never touch it.
    let other = h.board();
    let other_stack = h.stack(other);
    h.sync();

    h.exec(&StateCommand::DeleteBoard { board })
        .expect("deleted");
    {
        let entry = h.disk.journal.entries.last_mut().expect("the delete entry");
        entry.pushed = true;
    }
    h.disk
        .outbox
        .retain(|op| !matches!(op.op, crate::outbox::LocalOp::DeleteBoard(b) if b == board));
    h.sync();

    let outcome = h.exec(&StateCommand::Undo).expect("undone");
    assert!(matches!(
        outcome,
        crate::command::CommandOutcome::UndoneBoardRestored { bound: false, .. }
    ));
    for op in &h.outbox {
        let addressed_to_board = match &op.op {
            crate::outbox::LocalOp::CreateLabel(l) => *l == label,
            crate::outbox::LocalOp::CreateStack(s) => *s == stack,
            crate::outbox::LocalOp::CreateTask(t) => *t == task,
            _ => false,
        };
        assert!(
            !addressed_to_board,
            "the restored board's re-POST creates are retracted, found {:?}",
            op.op
        );
    }
    assert!(
        h.outbox
            .iter()
            .any(|op| matches!(op.op, crate::outbox::LocalOp::CreateStack(s) if s == other_stack)),
        "the foreign board's pending create rides untouched"
    );
}

/// The membership inverse plans against the real label row: undoing an
/// unassign whose label row was DELETED since (a divergence no writer
/// journals above the unassign — the planner's decode-consistency
/// posture) refuses typed at the catalogue's live-label check, never
/// re-assigns through a phantom live view.
#[test]
fn undo_of_an_unassign_refuses_when_the_label_row_was_deleted_since() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    let label = h.label(board);
    h.exec(&StateCommand::AssignLabel { task, label })
        .expect("assigned");
    h.exec(&StateCommand::UnassignLabel { task, label })
        .expect("unassigned");

    // The label row is deleted under the unassign entry (hand-set: no
    // writer journals above it), its clock moved — the membership
    // stamp the entry recorded is untouched.
    let mut deleted = h.disk.labels[&label].clone();
    deleted.deleted = true;
    deleted.clocks.deleted = ts(h.now + 9_999);
    h.disk.labels.insert(label, deleted);
    h.sync();

    let err = h
        .exec(&StateCommand::Undo)
        .expect_err("the deleted label refuses the re-assign inverse");
    assert!(
        matches!(err, CommandError::LabelDeleted(deleted_label) if deleted_label == label),
        "the refusal names the deleted label, got {err:?}"
    );
}

/// The legacy adjust guard (the pre-#1520 decode ghost): an
/// `AdjustHabitLog` entry whose window's derived count moved since
/// (the recorded post stamp names a count the window no longer
/// carries) refuses typed — never an inverse against a moved window.
#[test]
fn undo_of_a_legacy_adjust_refuses_when_the_window_count_moved_since() {
    let mut h = Harness::new();
    let board = h.board();
    let habit = match h
        .exec(&StateCommand::CreateHabit {
            board,
            title: "run".into(),
            target: crate::habit::HabitTarget::PerDay(
                crate::habit::NonZeroCount::new(5).expect("valid quota"),
            ),
        })
        .expect("created")
    {
        CommandOutcome::HabitCreated(id) => id,
        other => panic!("expected HabitCreated, got {other:?}"),
    };
    let window = crate::habit::WindowStart::of_period(
        crate::habit::PeriodKind::Day,
        Harness::day().today(ts(1_000_000)),
    );
    // The window currently derives ONE completion; the entry's
    // recorded post names FIVE — a window that moved since.
    h.exec(&StateCommand::LogHabit { habit }).expect("logged");
    let key = crate::habit::HabitLogKey { habit, window };
    let head_before = h.journal.head.expect("a head");
    let entry_id = crate::ids::JournalId::from(uuid::Uuid::from_u128(0xE50));
    let entry = JournalEntry {
        id: entry_id,
        board: Some(board),
        created_at: ts(h.now),
        parent: Some(head_before),
        command: StateCommand::AdjustHabitLog {
            habit,
            window,
            count: 0,
        },
        facts: UndoFacts::PreImages {
            images: vec![PreImage::HabitLogRow {
                key,
                before: Some(crate::habit::HabitLogEntry {
                    count: 2,
                    clock: ts(999_000),
                    by: None,
                    skip: false,
                }),
            }],
            watermark: UndoWatermark(
                [(
                    JournalEntity::HabitLog(key),
                    EntityStamps::HabitLog(crate::habit::HabitLogEntry {
                        count: 5,
                        clock: ts(h.now),
                        by: None,
                        skip: false,
                    }),
                )]
                .into_iter()
                .collect(),
            ),
        },
        ops: Vec::new(),
        pushed: false,
    };
    h.disk.journal.entries.push(entry);
    h.disk.journal.head = Some(entry_id);
    h.sync();

    let err = h
        .exec(&StateCommand::Undo)
        .expect_err("the moved window count refuses the undo");
    assert!(
        matches!(
            err,
            CommandError::TargetNoLongerInvertible {
                entity: JournalEntity::HabitLog(moved),
                field: UndoField::HabitLogCount,
            } if moved == key
        ),
        "the guard names the moved window, got {err:?}"
    );
}

// ---- the walk mirror's carried rows (#1604) ----------------------------
//
// WalkMirror::seed carries the behaviour rows a walk's step planning
// reads; each test walks one step whose inverse planning touches the
// carried map, so a missing carry fails the walk typed.

/// A walk step planning a `CreatedTimeEntry` inverse reads the carried
/// tracking rows: the undo of a journaled log resolves the entry's
/// existence against the mirror, and the walk lands the head on the
/// target with the row gone.
#[test]
fn a_walk_step_plans_against_the_carried_tracking_rows() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    h.exec(&StateCommand::LogTime {
        task,
        start: ts(400),
        end: ts(500),
        kind: crate::tracking::TimeEntryKind::Work,
    })
    .expect("logged");
    let entry_id = *h.disk.tracking.entries.keys().next().expect("row");
    let task_entry = h
        .journal
        .entries
        .iter()
        .find(|e| matches!(e.command, StateCommand::CreateTask { .. }))
        .expect("journaled")
        .id;
    h.exec(&StateCommand::UndoTo { target: task_entry })
        .expect("walked");
    assert_eq!(h.disk.journal.head, Some(task_entry));
    assert!(
        !h.disk.tracking.entries.contains_key(&entry_id),
        "the log-time step undid"
    );
}

/// A walk step planning a `CreatedHabit` inverse reads the carried
/// habit rows: the undo of a journaled habit create tombstones through
/// the mirror, never against an empty roster.
#[test]
fn a_walk_step_plans_against_the_carried_habit_rows() {
    let mut h = Harness::new();
    let board = h.board();
    // The walk target is the create-stack entry; the walk's one step
    // undoes the habit create above it.
    let _stack = h.stack(board);
    let habit = match h
        .exec(&StateCommand::CreateHabit {
            board,
            title: "run".into(),
            target: crate::habit::HabitTarget::PerDay(
                crate::habit::NonZeroCount::new(1).expect("valid quota"),
            ),
        })
        .expect("created")
    {
        CommandOutcome::HabitCreated(id) => id,
        other => panic!("expected HabitCreated, got {other:?}"),
    };
    let stack_entry = h
        .journal
        .entries
        .iter()
        .find(|e| matches!(e.command, StateCommand::CreateStack { .. }))
        .expect("journaled")
        .id;
    h.exec(&StateCommand::UndoTo {
        target: stack_entry,
    })
    .expect("walked");
    assert_eq!(h.disk.journal.head, Some(stack_entry));
    assert!(
        h.disk.habits.habits[&habit].deleted,
        "the create-habit step undid"
    );
}

/// A walk step replanning a `DeleteTask` forward reads the carried
/// reminder rules: the redo-down-the-branch leg's delete cascade
/// deletes the task's sync-imported rules from the carried map, and
/// the walk lands with the rule gone.
#[test]
fn a_redo_to_walk_replans_the_delete_cascade_against_the_carried_rules() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    let _ = stack;
    let _ = stack;
    let task_entry = h
        .journal
        .entries
        .iter()
        .find(|e| matches!(e.command, StateCommand::CreateTask { .. }))
        .expect("journaled")
        .id;
    // A peer-imported rule (sync writes rules without journaling).
    let rule_id = crate::ids::ReminderRuleId::from(uuid::Uuid::from_u128(0xE60));
    h.disk.reminders.rules.insert(
        rule_id,
        crate::reminders::ReminderRule {
            id: rule_id,
            task,
            kind: crate::reminders::ReminderKind::DueOffset(
                crate::reminders::ReminderOffset::at_due(),
            ),
            insistence: crate::reminders::Insistence::Normal,
            created_at: ts(h.now),
            updated_at: ts(h.now),
            by: None,
        },
    );
    h.sync();
    h.exec(&StateCommand::DeleteTask { id: task })
        .expect("deleted");
    let delete_entry = h.journal.head.expect("journaled");

    // Undo the delete, then redo down the chosen branch: the replanned
    // delete's rule cascade reads the carried rules.
    h.exec(&StateCommand::UndoTo { target: task_entry })
        .expect("walked back");
    h.exec(&StateCommand::RedoTo {
        target: delete_entry,
        consent: RedoConsent::None,
    })
    .expect("walked forward");
    assert_eq!(h.disk.journal.head, Some(delete_entry));
    assert!(
        !h.disk.reminders.rules.contains_key(&rule_id),
        "the replanned delete cascade removed the carried rule"
    );
    assert!(
        h.disk.tasks[&task].deleted,
        "the replanned delete re-tombstoned the task"
    );
}

/// A walk step undoing a `DeleteBoard` reads the carried board rows:
/// the composite restore guards the board row against the mirror's
/// boards map, and the walk lands on the target with the subtree
/// restored.
#[test]
fn a_walk_step_plans_against_the_carried_board_rows() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    h.task(stack, "t");
    h.exec(&StateCommand::DeleteBoard { board })
        .expect("deleted");
    let stack_entry = h
        .journal
        .entries
        .iter()
        .find(|e| matches!(e.command, StateCommand::CreateStack { .. }))
        .expect("journaled")
        .id;
    h.exec(&StateCommand::UndoTo {
        target: stack_entry,
    })
    .expect("walked");
    assert_eq!(h.disk.journal.head, Some(stack_entry));
    assert!(
        !h.disk.boards[&board].deleted,
        "the delete-board step restored the subtree"
    );
}

// ---- #1659: entry-pinned redo consent ------------------------------------

/// `RedoConsent::ForEntry(expected)` commits when `expected` is still
/// the head's greatest child: the cascade re-runs and the head advances
/// onto `expected`.
#[test]
fn redo_pinned_consent_commits_when_entry_matches_redo_head() {
    let mut h = Harness::new();
    let board = h.board();
    h.exec(&StateCommand::DeleteBoard { board })
        .expect("deleted");
    let delete_entry = h.journal.head.expect("delete entry");
    h.exec(&StateCommand::Undo).expect("undone");
    assert_eq!(
        crate::journal::UndoView::derive(&h.journal).redo_delete,
        Some(crate::journal::RedoDeleteTarget {
            entry: delete_entry,
            board,
        })
    );

    let outcome = h
        .exec(&StateCommand::Redo {
            consent: RedoConsent::ForEntry(delete_entry),
        })
        .expect("pinned consent for the current redo head commits");
    assert_eq!(
        outcome,
        CommandOutcome::Redone {
            entry: delete_entry
        }
    );
    assert!(h.disk.boards[&board].deleted, "the cascade re-ran");
    assert_eq!(h.journal.head, Some(delete_entry));
}

/// Cross-lane race #1659 (different `DeleteBoard` now at redo head):
/// consent pinned to board A's delete refuses typed when board B's
/// delete replaced it as the head's greatest child — neither board is
/// deleted and the head never moves.
#[test]
fn redo_pinned_consent_refuses_when_different_delete_replaced_head() {
    let mut h = Harness::new();
    let board_a = h.board();
    let board_b = h.board();
    h.exec(&StateCommand::DeleteBoard { board: board_a })
        .expect("deleted A");
    let delete_a = h.journal.head.expect("delete A entry");
    h.exec(&StateCommand::Undo).expect("undone A");
    // Cross-lane action: delete B, then undo B — now B's delete is the
    // newer sibling at the same head, so it becomes the greatest child.
    h.exec(&StateCommand::DeleteBoard { board: board_b })
        .expect("deleted B");
    let delete_b = h.journal.head.expect("delete B entry");
    h.exec(&StateCommand::Undo).expect("undone B");
    let head_before = h.journal.head;

    let err = h
        .exec(&StateCommand::Redo {
            consent: RedoConsent::ForEntry(delete_a),
        })
        .expect_err("stale pinned consent must refuse");
    assert_eq!(
        err,
        CommandError::RedoTargetMismatch {
            expected: delete_a,
            actual: Some(delete_b),
        }
    );
    assert!(!h.disk.boards[&board_a].deleted, "board A stays live");
    assert!(!h.disk.boards[&board_b].deleted, "board B stays live");
    assert_eq!(h.journal.head, head_before, "the pointer never moved");
}

/// Cross-lane race #1659 (non-delete entry now at redo head): consent
/// pinned to an undone `DeleteBoard` refuses typed when a non-delete
/// edit took the redo head, never silently applying the unrelated edit.
#[test]
fn redo_pinned_consent_refuses_when_non_delete_replaced_head() {
    let mut h = Harness::new();
    let board = h.board();
    let title_before = h.disk.boards[&board].title.clone();
    h.exec(&StateCommand::DeleteBoard { board })
        .expect("deleted");
    let delete_entry = h.journal.head.expect("delete entry");
    h.exec(&StateCommand::Undo).expect("undone");
    h.exec(&StateCommand::RenameBoard {
        board,
        title: "cross-lane rename".into(),
    })
    .expect("renamed");
    let rename_entry = h.journal.head.expect("rename entry");
    h.exec(&StateCommand::Undo).expect("undone rename");
    let head_before = h.journal.head;

    let err = h
        .exec(&StateCommand::Redo {
            consent: RedoConsent::ForEntry(delete_entry),
        })
        .expect_err("pinned consent must not apply a different non-delete entry");
    assert_eq!(
        err,
        CommandError::RedoTargetMismatch {
            expected: delete_entry,
            actual: Some(rename_entry),
        }
    );
    assert_eq!(
        h.disk.boards[&board].title, title_before,
        "the unrelated rename did not apply"
    );
    assert!(!h.disk.boards[&board].deleted, "the board stays live");
    assert_eq!(h.journal.head, head_before, "the pointer never moved");
}

/// Cross-lane race #1659 (redo line exhausted — e.g. CLI already ran
/// `tasks redo --confirm`): consent pinned to `delete_entry` refuses
/// typed with `actual: None`.
#[test]
fn redo_pinned_consent_refuses_when_no_redo_candidate_remains() {
    let mut h = Harness::new();
    let board = h.board();
    h.exec(&StateCommand::DeleteBoard { board })
        .expect("deleted");
    let delete_entry = h.journal.head.expect("delete entry");
    h.exec(&StateCommand::Undo).expect("undone");
    // Cross-lane CLI redo already consumed the entry.
    h.exec(&StateCommand::Redo {
        consent: RedoConsent::Confirmed,
    })
    .expect("cross-lane redo committed");
    let head_before = h.journal.head;

    let err = h
        .exec(&StateCommand::Redo {
            consent: RedoConsent::ForEntry(delete_entry),
        })
        .expect_err("pinned consent with no redo child refuses typed");
    assert_eq!(
        err,
        CommandError::RedoTargetMismatch {
            expected: delete_entry,
            actual: None,
        }
    );
    assert_eq!(h.journal.head, head_before);
}

/// Board-scoped redo (`RedoOnBoard`) enforces the same entry-pinned
/// check within the requested board scope.
#[test]
fn redo_on_board_pinned_consent_refuses_mismatch() {
    let mut h = Harness::new();
    let board = h.board();
    h.exec(&StateCommand::DeleteBoard { board })
        .expect("deleted");
    let delete_entry = h.journal.head.expect("delete entry");
    h.exec(&StateCommand::Undo).expect("undone");
    h.exec(&StateCommand::RenameBoard {
        board,
        title: "later edit".into(),
    })
    .expect("renamed");
    let rename_entry = h.journal.head.expect("rename entry");
    h.exec(&StateCommand::Undo).expect("undone rename");

    let err = h
        .exec(&StateCommand::RedoOnBoard {
            board,
            consent: RedoConsent::ForEntry(delete_entry),
        })
        .expect_err("scoped pinned consent refuses stale target");
    assert_eq!(
        err,
        CommandError::RedoTargetMismatch {
            expected: delete_entry,
            actual: Some(rename_entry),
        }
    );
}

/// `RedoTo` with `RedoConsent::ForEntry` permits the named delete entry
/// along a multi-step walk (non-delete steps walk normally) and refuses
/// a different delete entry with `RedoConfirmationRequired`.
#[test]
fn redo_to_pinned_consent_permits_only_named_delete_entry() {
    let mut h = Harness::new();
    let board_a = h.board();
    let board_b = h.board();
    let fork = h.journal.head.expect("fork head");
    h.exec(&StateCommand::RenameBoard {
        board: board_a,
        title: "before delete".into(),
    })
    .expect("renamed");
    h.exec(&StateCommand::DeleteBoard { board: board_a })
        .expect("deleted A");
    let delete_a = h.journal.head.expect("delete A");
    h.exec(&StateCommand::UndoTo { target: fork })
        .expect("undone to fork");
    h.exec(&StateCommand::DeleteBoard { board: board_b })
        .expect("deleted B");
    let delete_b = h.journal.head.expect("delete B");
    h.exec(&StateCommand::UndoTo { target: fork })
        .expect("undone B to fork");

    // Consent pinned to delete_b must NOT permit walking delete_a.
    let err = h
        .exec(&StateCommand::RedoTo {
            target: delete_a,
            consent: RedoConsent::ForEntry(delete_b),
        })
        .expect_err("wrong delete entry must still require confirmation");
    assert!(matches!(
        err,
        CommandError::RedoConfirmationRequired { entry, .. } if entry == delete_a
    ));
    assert!(!h.disk.boards[&board_a].deleted);

    // Consent pinned to delete_a walks the preceding rename + delete_a.
    let outcome = h
        .exec(&StateCommand::RedoTo {
            target: delete_a,
            consent: RedoConsent::ForEntry(delete_a),
        })
        .expect("pinned consent for delete_a completes the multi-step walk");
    assert_eq!(outcome, CommandOutcome::Redone { entry: delete_a });
    assert!(h.disk.boards[&board_a].deleted);
}

#[test]
fn log_habit_undo_restores_event_without_reopening_closed_habit_time_entry() {
    // #1700 (Batch 2a ruling 12a): LogHabit closes that habit's open time
    // entry at `now`, and Undo restores only the completion event without
    // re-opening the closed habit time entry.
    let mut h = Harness::new();
    let board = h.board();
    let CommandOutcome::HabitCreated(habit) = h
        .exec(&StateCommand::CreateHabit {
            board,
            title: "Stretch".into(),
            target: crate::habit::HabitTarget::PerDay(
                crate::habit::NonZeroCount::new(1).expect("valid quota"),
            ),
        })
        .expect("habit created")
    else {
        panic!("expected HabitCreated");
    };
    let CommandOutcome::HabitTrackingStarted { entry, .. } = h
        .exec(&StateCommand::StartHabitTracking { habit })
        .expect("habit tracking started")
    else {
        panic!("expected HabitTrackingStarted");
    };
    assert!(h.disk.habits.time_log[&entry.id].end.is_none());

    let CommandOutcome::HabitLogged {
        event,
        closed_entries,
        ..
    } = h.exec(&StateCommand::LogHabit { habit }).expect("logged")
    else {
        panic!("expected HabitLogged");
    };
    let minted = event.expect("completion event minted");
    assert_eq!(closed_entries, vec![entry.id]);
    let closed_end = h.disk.habits.time_log[&entry.id]
        .end
        .expect("time entry closed on LogHabit");

    h.exec(&StateCommand::Undo).expect("LogHabit undone");
    assert!(
        h.disk.habits.events[&minted].deleted.is_some(),
        "completion event tombstoned by undo"
    );
    assert_eq!(
        h.disk.habits.time_log[&entry.id].end,
        Some(closed_end),
        "closed habit time entry remains closed after undoing LogHabit"
    );
}

// ---- the 2026-12-16 sweep triage kills (#1993) -------------------------

/// The pause restore's resolution scope: the inverse resolves the
/// addressed habit's OWN pre-image — another habit's `PreImage::Habit`
/// in the images slice is not this line's subject, and the synthesis
/// refuses rather than restore a foreign pause triple.
#[test]
fn the_pause_restore_resolves_only_the_addressed_habits_pre_image() {
    let mut h = Harness::new();
    let board = h.board();
    let habit = |h: &mut Harness, title: &str| match h
        .exec(&StateCommand::CreateHabit {
            board,
            title: title.into(),
            target: crate::habit::HabitTarget::PerDay(
                crate::habit::NonZeroCount::new(1).expect("valid quota"),
            ),
        })
        .expect("habit created")
    {
        CommandOutcome::HabitCreated(id) => id,
        other => panic!("expected HabitCreated, got {other:?}"),
    };
    let other = habit(&mut h, "other");
    let addressed = habit(&mut h, "addressed");
    let day = Harness::day();
    let ws = |d: chrono::NaiveDate| crate::days::window_start(d, day.day_start_time, day.offset);
    let today = chrono::Utc.timestamp_opt(h.now, 0).unwrap().date_naive();
    let minted_today = |from: chrono::NaiveDate, through: chrono::NaiveDate| {
        Some(crate::habit::PlannedPause {
            from: ws(from),
            until: ws(through.succ_opt().expect("in range")),
        })
    };
    let before_other = h.journal.entries.len();
    h.exec(&StateCommand::PauseHabit {
        habit: other,
        pause: minted_today(today, today + chrono::Duration::days(7)),
    })
    .expect("the other habit paused");
    let before_addressed = h.journal.entries.len();
    h.exec(&StateCommand::PauseHabit {
        habit: addressed,
        pause: minted_today(today, today + chrono::Duration::days(3)),
    })
    .expect("the addressed habit paused");
    let crate::journal::UndoFacts::PreImages {
        images: other_images,
        ..
    } = h.journal.entries[before_other].facts.clone()
    else {
        panic!("the pause journals PreImages");
    };
    let addressed_entry = h.journal.entries[before_addressed].clone();
    let addressed_facts = addressed_entry.facts.clone();
    let crate::journal::UndoFacts::PreImages { watermark, .. } = addressed_facts else {
        panic!("the pause journals PreImages");
    };
    // The addressed line carries the OTHER habit's pre-images: the
    // resolution must refuse, never adopt the foreign row.
    let err = synthesize_undo(&h.app(), &addressed_entry, &other_images, &watermark, day);
    assert!(
        matches!(err, Err(CommandError::NothingToUndo)),
        "a foreign habit's pre-image does not satisfy the resolution, got {err:?}"
    );
}

/// The habit-log reopen's checked scope (the
/// `a_reopened_entry_edited_since_refuses_the_reopen_undo` twin): a
/// row whose `updated_at` moved since the recorded stamp refuses the
/// verbatim restore typed — never a silent clobber.
#[test]
fn a_reopened_habit_entry_edited_since_refuses_the_reopen_undo() {
    let mut h = Harness::new();
    let board = h.board();
    let CommandOutcome::HabitCreated(habit) = h
        .exec(&StateCommand::CreateHabit {
            board,
            title: "Stretch".into(),
            target: crate::habit::HabitTarget::PerDay(
                crate::habit::NonZeroCount::new(1).expect("valid quota"),
            ),
        })
        .expect("habit created")
    else {
        panic!("expected HabitCreated");
    };
    let CommandOutcome::HabitTrackingStarted { entry: opened, .. } = h
        .exec(&StateCommand::StartHabitTracking { habit })
        .expect("habit tracking started")
    else {
        panic!("expected HabitTrackingStarted");
    };
    h.exec(&StateCommand::StopHabitTracking { habit })
        .expect("stopped");
    let before_reopen = h.journal.entries.len();
    h.exec(&StateCommand::ReopenHabitTimeEntry { id: opened.id })
        .expect("reopened");
    // A later write moved the row's rank after the reopen.
    let mut moved = h.disk.habits.time_log[&opened.id].clone();
    moved.updated_at = h.tick();
    h.disk.habits.time_log.insert(opened.id, moved);
    h.sync();
    let crate::journal::UndoFacts::PreImages { images, watermark } =
        h.journal.entries[before_reopen].facts.clone()
    else {
        panic!("the reopen journals PreImages");
    };
    let err = synthesize_undo(
        &h.app(),
        &h.journal.entries[before_reopen],
        &images,
        &watermark,
        Harness::day(),
    );
    assert!(matches!(
        err,
        Err(CommandError::TargetNoLongerInvertible {
            field: UndoField::UpdatedAt,
            ..
        })
    ));
}

/// The `DeletedStack` tombstone-stand guard is a FLOOR, not equality
/// (2026-12-14): a stack re-tombstoned on a stamp strictly above the
/// recorded one still stands at-or-above, and the composite restore
/// goes through.
#[test]
fn undo_of_a_deleted_stack_succeeds_when_the_tombstone_advanced() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    h.exec(&StateCommand::DeleteStack { id: stack })
        .expect("deleted");
    // A peer re-delete wrote a later stamp onto the standing tombstone.
    let mut advanced = h.disk.stacks[&stack].clone();
    advanced.clocks.deleted = ts(h.now + 3_600);
    h.disk.stacks.insert(stack, advanced);
    h.sync();
    h.exec(&StateCommand::Undo)
        .expect("the at-or-above tombstone still undoes");
    assert!(!h.disk.stacks[&stack].deleted, "the stack is restored");
}

/// The `DeletedBoard` label leg of the at-or-above floor law: a label
/// re-tombstoned above the recorded stamp keeps the composite restore
/// alive — the whole line refuses under an equality-armed guard.
#[test]
fn undo_of_a_deleted_board_succeeds_when_a_child_labels_tombstone_advanced() {
    let mut h = Harness::new();
    let board = h.board();
    let label = h.label(board);
    h.exec(&StateCommand::DeleteBoard { board })
        .expect("deleted");
    let mut advanced = h.disk.labels[&label].clone();
    advanced.clocks.deleted = ts(h.now + 3_600);
    h.disk.labels.insert(label, advanced);
    h.sync();
    h.exec(&StateCommand::Undo)
        .expect("the label's at-or-above tombstone still undoes");
    assert!(
        !h.disk.labels[&label].deleted,
        "the label rides the composite restore"
    );
}

/// The reopen restore's resolution scope: the inverse resolves the
/// addressed row's OWN pre-image — another entry's `PreImage::TimeEntry`
/// is not this line's subject, and the synthesis refuses.
#[test]
fn the_reopen_restore_resolves_only_the_addressed_rows_pre_image() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    let closed = |h: &mut Harness| {
        let CommandOutcome::TrackingStarted { entry, .. } = h
            .exec(&StateCommand::StartTracking {
                task,
                kind: crate::tracking::TimeEntryKind::Work,
            })
            .expect("tracking started")
        else {
            panic!("expected TrackingStarted");
        };
        h.exec(&StateCommand::StopTracking).expect("stopped");
        entry.id
    };
    let first = closed(&mut h);
    let second = closed(&mut h);
    let before_first = h.journal.entries.len();
    h.exec(&StateCommand::ReopenTimeEntry { id: first })
        .expect("the first reopen");
    let before_second = h.journal.entries.len();
    h.exec(&StateCommand::ReopenTimeEntry { id: second })
        .expect("the second reopen");
    let crate::journal::UndoFacts::PreImages {
        images: first_images,
        ..
    } = h.journal.entries[before_first].facts.clone()
    else {
        panic!("the reopen journals PreImages");
    };
    let second_entry = h.journal.entries[before_second].clone();
    let second_facts = second_entry.facts.clone();
    let crate::journal::UndoFacts::PreImages { watermark, .. } = second_facts else {
        panic!("the reopen journals PreImages");
    };
    let err = synthesize_undo(
        &h.app(),
        &second_entry,
        &first_images,
        &watermark,
        Harness::day(),
    );
    assert!(
        matches!(err, Err(CommandError::NothingToUndo)),
        "a foreign entry's pre-image does not satisfy the resolution, got {err:?}"
    );
}

/// The habit-log twin of the resolution scope: another row's
/// `PreImage::HabitTimeEntry` is not the addressed reopen's subject.
#[test]
fn the_habit_reopen_restore_resolves_only_the_addressed_rows_pre_image() {
    let mut h = Harness::new();
    let board = h.board();
    let CommandOutcome::HabitCreated(habit) = h
        .exec(&StateCommand::CreateHabit {
            board,
            title: "Stretch".into(),
            target: crate::habit::HabitTarget::PerDay(
                crate::habit::NonZeroCount::new(1).expect("valid quota"),
            ),
        })
        .expect("habit created")
    else {
        panic!("expected HabitCreated");
    };
    let closed = |h: &mut Harness| {
        let CommandOutcome::HabitTrackingStarted { entry, .. } = h
            .exec(&StateCommand::StartHabitTracking { habit })
            .expect("habit tracking started")
        else {
            panic!("expected HabitTrackingStarted");
        };
        h.exec(&StateCommand::StopHabitTracking { habit })
            .expect("stopped");
        entry.id
    };
    let first = closed(&mut h);
    let second = closed(&mut h);
    let before_first = h.journal.entries.len();
    h.exec(&StateCommand::ReopenHabitTimeEntry { id: first })
        .expect("the first reopen");
    let before_second = h.journal.entries.len();
    h.exec(&StateCommand::ReopenHabitTimeEntry { id: second })
        .expect("the second reopen");
    let crate::journal::UndoFacts::PreImages {
        images: first_images,
        ..
    } = h.journal.entries[before_first].facts.clone()
    else {
        panic!("the reopen journals PreImages");
    };
    let second_entry = h.journal.entries[before_second].clone();
    let second_facts = second_entry.facts.clone();
    let crate::journal::UndoFacts::PreImages { watermark, .. } = second_facts else {
        panic!("the reopen journals PreImages");
    };
    let err = synthesize_undo(
        &h.app(),
        &second_entry,
        &first_images,
        &watermark,
        Harness::day(),
    );
    assert!(
        matches!(err, Err(CommandError::NothingToUndo)),
        "a foreign row's pre-image does not satisfy the resolution, got {err:?}"
    );
}

/// The `RestoredTimeEntryVerbatim` totality row's law: the verb never
/// journals, but a line carrying it inverts to the re-delete of the
/// restored row (the `RestoredTimeEntry` mirror) — the catalogue stays
/// total, guarded by the row's `updated_at`.
#[test]
fn undo_of_a_verbatim_restore_redeletes_the_restored_row() {
    let mut h = Harness::new();
    let board = h.board();
    let stack = h.stack(board);
    let task = h.task(stack, "t");
    let CommandOutcome::TrackingStarted { entry: opened, .. } = h
        .exec(&StateCommand::StartTracking {
            task,
            kind: crate::tracking::TimeEntryKind::Work,
        })
        .expect("tracking started")
    else {
        panic!("expected TrackingStarted");
    };
    h.exec(&StateCommand::StopTracking).expect("stopped");
    let row = h.disk.tracking.entries[&opened.id].clone();
    let images = vec![PreImage::TimeEntry {
        id: opened.id,
        before: Some(Box::new(row.clone())),
    }];
    let watermark = UndoWatermark(std::collections::BTreeMap::from([(
        JournalEntity::TimeEntry(opened.id),
        EntityStamps::TimeEntry(row.updated_at),
    )]));
    let line = JournalEntry {
        id: crate::ids::JournalId::from_uuid(uuid::Uuid::from_u128(0x0019_9301)),
        parent: None,
        command: StateCommand::RestoreTimeEntryVerbatim {
            entry: Box::new(row),
        },
        facts: crate::journal::UndoFacts::PreImages {
            images: images.clone(),
            watermark: watermark.clone(),
        },
        ops: Vec::new(),
        pushed: false,
        board: None,
        created_at: ts(h.now),
    };
    let inverses = synthesize_undo(&h.app(), &line, &images, &watermark, Harness::day())
        .expect("the verbatim restore inverts");
    assert_eq!(
        inverses,
        vec![StateCommand::DeleteTimeEntry { id: opened.id }],
        "undoing the verbatim restore re-deletes the restored row"
    );
}
