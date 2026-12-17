// SPDX-License-Identifier: MIT OR Apache-2.0
//! The undo journal substrate (ADR 0019): pure data shapes, the
//! deterministic retention eviction, and the derived [`UndoView`]
//! projection.
//!
//! Everything here is pure: no clock, no ids, no IO. An entry records
//! what an accepted mutating command *did* — the verbatim intent, the
//! pre-images captured from the pre-state, the post-write clock stamps
//! (the invertibility watermark), and the outbox ops its batch enqueued.
//! Undo/redo planning lives in [`crate::command`] (it synthesizes inverse
//! commands through [`crate::command::plan_command`]); this module is the
//! line's vocabulary.
//!
//! Determinism devices (the state.rs convergence property): the watermark
//! and the task-membership maps are `BTreeMap`s, entries and op ids are
//! `Vec`s in append order — equal inputs serialize equally, so the journal
//! rides the snapshot corpus byte-stably.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, TimeDelta, Utc};
use serde::{Deserialize, Serialize};

use crate::entities::{
    Board, BoardClocks, Label, LabelClocks, MembershipState, Stack, StackClocks, Task, TaskClocks,
};
use crate::habit::{Habit, HabitClocks};
use crate::ids::{
    BoardId, HabitId, JournalId, LabelId, ReminderRuleId, StackId, TaskId, TimeEntryId,
};
use crate::messages::StateCommand;
use crate::outbox::OpId;
use crate::reminders::ReminderRule;
use crate::tracking::TimeEntry;

/// The retention cap (R-U11): the journal evicts oldest-first **leaf**
/// entries beyond this many.
pub const JOURNAL_CAP: usize = 1000;

/// The retention age floor (R-U11): an entry younger than this never
/// evicts, however far past the cap the line is.
pub const JOURNAL_AGE_FLOOR: TimeDelta = TimeDelta::days(90);

/// The bounded "recent commands" window of the [`UndoView`] projection.
pub const UNDO_RECENT_WINDOW: usize = 10;

/// One journal node: an accepted mutating command and the facts its
/// inverse needs. `parent` is the line head when the command planned —
/// day-one tree shape (D-U4), linear v1 line.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct JournalEntry {
    /// The entry's identity (the undo/redo receipt names it).
    pub id: JournalId,
    /// The head this command planned from; `None` = the line's first
    /// entry.
    pub parent: Option<JournalId>,
    /// The intent, verbatim (the undo label; redo re-plans it).
    pub command: StateCommand,
    /// The pre-images and watermark — or the typed reason the command is
    /// not undoable.
    pub facts: UndoFacts,
    /// The outbox ops the command's batch enqueued, in batch order. The
    /// pushed-edit rule reads this list (`FailOp` retraction before the
    /// push boundary).
    pub ops: Vec<OpId>,
    /// `false` until a completed push completed one of `ops`
    /// ([`PersistenceAction::MarkJournalPushed`] flips it — never
    /// planning).
    pub pushed: bool,
    /// Best-effort touched-board tag (D-U4's per-board note deferred to
    /// v2; `None` when not board-scoped, e.g. `StopTracking`).
    pub board: Option<BoardId>,
    /// The planner's stamp (the redo tie-break's first key; the eviction
    /// floor's reference is the *incoming* entry's stamp).
    pub created_at: DateTime<Utc>,
}

/// What undo needs to know about the command's effects.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum UndoFacts {
    /// The command is invertible in v1: the entities it touched with
    /// their pre-images, and the post-write clock stamps it left (the
    /// watermark, full clock structs per D8 — the per-arm *checked*
    /// subset is the check site's decision, decision D7).
    PreImages {
        /// One per entity the batch upserted; `before: None` = the
        /// command created it.
        images: Vec<PreImage>,
        /// Per touched entity, the post-write clock set.
        watermark: UndoWatermark,
    },
    /// The command's class is not undoable in v1 — refuse and name it
    /// (R-U6).
    NotUndoable(NotUndoableReason),
}

/// Why a journaled command's head refuses undo (the #353–#357 families
/// plus the two post-design surfaces).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NotUndoableReason {
    /// **Retired, kept for serde stability** (the C8 D-8 precedent): a
    /// pre-#901 persisted journal that recorded this reason decodes
    /// unchanged and keeps refusing with its recorded reason. No
    /// command classifies here anymore — #901 moved `DeleteLabel`,
    /// `DeleteTimeEntry`, and `DeleteHabit` to `PreImages` with
    /// synthesized restore inverses.
    RestoreClass,
    /// Board ceremonies are their own defense (#357): the create/bind/
    /// rename/color/archive/delete/reset/unbind/reconcile family.
    BoardCeremony,
    /// Reminder-surface ephemera are cheap to redo by hand (#354):
    /// snoozes, mutes, dismissals, rule edits, adhoc alarms.
    ReminderSurface,
    /// The tracking composites whose inverse no single command
    /// expresses (chunk 2 re-word — the structural law died with the
    /// reopen verbs; ADR 0017 amended): `StartTracking`/`StopTracking`
    /// /`StartHabitTracking`/`StopHabitTracking` close N rows across
    /// two families plus side effects (dismissals; the #506
    /// one-inverse-command precedent), so the per-row recovery surface
    /// is the reopen verbs, never a composite inverse. No command
    /// classifies here anymore for a *closing* `AdjustTimeEntry` — the
    /// close-end fence retired (D-e9/D-e12): it journals `PreImages`
    /// and its inverse restores the open row verbatim.
    TrackingSurface,
    /// **Retired, kept for serde stability** (the `RestoreClass` C8
    /// precedent): a pre-#1520 persisted journal that recorded this
    /// reason decodes unchanged and keeps refusing with its recorded
    /// reason. No classifier may reference it anymore: the D24/D25
    /// fences died with the event-log grammar (#1519 — the absent-
    /// window adjust inverts exactly through the per-event snapshot,
    /// and the conversion seam journals the ordinary habit pre-image;
    /// windows are derived, there is no clock slot to watermark
    /// against). `PauseHabit` and the convert composites moved to
    /// [`NotUndoableReason::HabitPolicy`].
    HabitSurface,
    /// Habit verbs whose inverse is deliberately unexposed by policy —
    /// not by structural impossibility: `PauseHabit` (the
    /// `HabitChanges` change mask has no `paused_until` leg, so the
    /// standard `UpdateHabit` inverse cannot express the restore) and
    /// the series↔habit convert composites (the rule+habit composite
    /// restore stays unexpressible in the one-inverse-command
    /// synthesis; issue #506). The D24/D25 *exactness* fences these
    /// arms used to share are gone (#1519); what remains here is the
    /// policy fence, honestly named.
    HabitPolicy,
    /// Reflection verbs are not undoable in v1 (DR-7 D-J7), for three
    /// recorded reasons: (i) the inverse of a record is a tombstone —
    /// a *different stored fact* than row-absence, exactly the lossiness
    /// that made the absent-window `AdjustHabitLog` `HabitSurface`
    /// (`LogHabit` itself left the fence — journal-invertible since
    /// 2026-11-21, habit-family UX plan R-7); (ii) un-delete would
    /// resurrect with a minted-then-inverted clock — the tracking
    /// close/reopen asymmetry (ADR 0017) in mirror; (iii) the family's
    /// own `UpdateReflection`/`DeleteReflection` verbs are the recovery
    /// surface — cheaper than undo for self-authored text — and the
    /// task operations a review walk dispatches ride existing,
    /// classified commands, so P9's "undo everywhere" is served there.
    ReflectionSurface,
}

/// The pre-image of one entity the batch upserted. `before: None` = the
/// entity did not exist before the command (a create — its inverse is a
/// delete/retraction, never a value restore).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PreImage {
    Board {
        id: BoardId,
        before: Option<Box<Board>>,
    },
    Stack {
        id: StackId,
        before: Option<Box<Stack>>,
    },
    Task {
        id: TaskId,
        before: Option<Box<Task>>,
    },
    Label {
        id: LabelId,
        before: Option<Box<Label>>,
    },
    Habit {
        id: HabitId,
        before: Option<Box<Habit>>,
    },
    TimeEntry {
        id: TimeEntryId,
        before: Option<Box<TimeEntry>>,
    },
    /// One habit time entry row's pre-image (the
    /// [`PreImage::TimeEntry`] habit-log twin; the reopen verb's
    /// capture — parent D11.iii). Appended: the additive serde law,
    /// old journals decode unchanged.
    HabitTimeEntry {
        id: crate::ids::HabitTimeEntryId,
        before: Option<Box<crate::habit_time::HabitTimeEntry>>,
    },
    /// One habit-log window row's pre-image. **Retired writer** (the
    /// #1519 event-log grammar): no production classifier captures
    /// this shape anymore — the four habit write classes journal
    /// [`PreImage::HabitEventWindow`] over the addressed window's
    /// event membership. The variant stays decode-only so pre-#1520
    /// journal entries decode and keep undoing through the unchanged
    /// legacy inverse paths until the last legacy entry ages out of
    /// the retention window (no migration; no weakening of the legacy
    /// undo tests).
    HabitLogRow {
        key: crate::habit::HabitLogKey,
        before: Option<crate::habit::HabitLogEntry>,
    },
    /// The addressed window's **exact per-event tombstone-state
    /// snapshot** (the #1519 event grammar, D-J1): the fold
    /// membership the window's derivations attribute at pre-command
    /// time, each member with its tombstone state (live members are
    /// `None` — the fold only attributes live events). One variant
    /// serves every habit write class: `LogHabit`/`SkipHabit`/
    /// `UnskipHabit` (the pre-state beside the recorded minted ids)
    /// and `AdjustHabitLog` (the exact restore source). Snapshot, not
    /// recomputation: the entry is the truth forever after.
    HabitEventWindow {
        habit: crate::ids::HabitId,
        window: crate::habit::WindowStart,
        /// Ascending-`HabitEventId` order (deterministic
        /// serialization; the undo guard compares elementwise on
        /// `(id, tombstone-state)` — set semantics).
        events: Vec<(
            crate::habit_event::HabitEventId,
            Option<crate::habit_event::HabitEventTombstone>,
        )>,
        /// The facts this entry's command MINTED — the batch's
        /// `UpsertHabitEvent` writes whose ids are not pre-fold
        /// members. Recorded explicitly because set-difference at undo
        /// cannot distinguish a mint from a member another window
        /// displaced in (the reconcile's tombstones re-attribute
        /// grace-repaired events): the post snapshot covers displaced
        /// members too, so the minted list is the only exact
        /// tombstone-on-inverse source. Ascending id order.
        minted: Vec<crate::habit_event::HabitEventId>,
    },
    /// One habit event row's pre-image (the entity-upsert capture for
    /// the undo-facing synthesis commands `TombstoneHabitEvent` /
    /// `RestoreHabitEvent` — the #900 capture posture at event grain).
    /// `before: None` is unreachable for a real write (the command
    /// refuses an absent id) but kept for the enum's `before`
    /// convention (the [`PreImage::HabitLogRow`] precedent).
    HabitEventRow {
        id: crate::habit_event::HabitEventId,
        before: Option<crate::habit_event::HabitEvent>,
    },
    /// One reminder rule the batch hard-deleted (the #900 cascade
    /// capture — `DeleteTask`/`DeleteStack`/`DeleteBoard` cascades and
    /// the rule-remove verbs). `before: None` is unreachable for a
    /// real cascade (the rule existed) but kept for the enum's
    /// `before` convention (the [`PreImage::HabitLogRow`] precedent).
    /// No watermark: rule deletes carry no clock stamps (D19 — the row
    /// is removed, not tombstoned); the resurrect's divergence guard
    /// is the owning task's own watermark (rules ride the task).
    ReminderRule {
        id: ReminderRuleId,
        before: Option<Box<ReminderRule>>,
    },
}

/// The invertibility watermark (R-U7): per touched entity, the post-write
/// clock set the command's own upserts carried. A `BTreeMap` internally —
/// deterministic order — serialized as a sorted pair sequence (an
/// enum-keyed JSON map is not representable; the seq is).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UndoWatermark(pub BTreeMap<JournalEntity, EntityStamps>);

impl Serialize for UndoWatermark {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(self.0.iter())
    }
}

impl<'de> Deserialize<'de> for UndoWatermark {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let pairs: Vec<(JournalEntity, EntityStamps)> = Vec::deserialize(deserializer)?;
        Ok(Self(pairs.into_iter().collect()))
    }
}

/// A watermark key: one entity, by kind. `Ord` = declaration order, then
/// the id — deterministic for equal inputs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum JournalEntity {
    Board(BoardId),
    Stack(StackId),
    Task(TaskId),
    Label(LabelId),
    Habit(HabitId),
    TimeEntry(TimeEntryId),
    /// One habit-log window row (appended last — `Ord` is declaration
    /// order; a new kind never reshuffles existing keys). **Retired
    /// writer** (the #1519 event grammar): decode-only for pre-#1520
    /// entries — no production classifier stamps this key anymore.
    HabitLog(crate::habit::HabitLogKey),
    /// One habit's addressed window (the #1519 event grammar): the
    /// post-write snapshot key for the four habit write classes.
    /// Appended last — `Ord` is declaration order; a new kind never
    /// reshuffles existing keys.
    HabitEventWindow(crate::ids::HabitId, crate::habit::WindowStart),
    /// One habit event row (the synthesis commands' capture key).
    HabitEvent(crate::habit_event::HabitEventId),
    /// One reminder rule (appended last — #900's capture key; no
    /// `EntityStamps` variant exists: rule deletes carry no clock
    /// stamps, D19).
    ReminderRule(ReminderRuleId),
    /// One habit time entry row (appended last — the reopen verb's
    /// capture key; `Ord` is declaration order, a new kind never
    /// reshuffles existing keys).
    HabitTimeEntry(crate::ids::HabitTimeEntryId),
}

/// The post-write clock set of one touched entity (full structs, D8;
/// the membership map forfeits `Copy` — clone-at-record is the cost).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum EntityStamps {
    Task {
        clocks: TaskClocks,
        /// The post-write membership map (the OR-set stamps the
        /// assign/unassign watermark reads).
        memberships: BTreeMap<LabelId, MembershipState>,
    },
    Stack(StackClocks),
    Board(BoardClocks),
    Label(LabelClocks),
    Habit(HabitClocks),
    TimeEntry(DateTime<Utc>),
    /// The post-write log row (count AND clock compared as a whole —
    /// any later write to the window moves the clock and refuses).
    /// **Retired writer** (the #1519 event grammar): decode-only for
    /// pre-#1520 entries.
    HabitLog(crate::habit::HabitLogEntry),
    /// The post-write window snapshot (the #1519 event grammar, D-J1):
    /// the addressed window's per-event tombstone-state set as the
    /// batch left it — the undo guard's oracle, compared elementwise
    /// on `(id, deleted-state)`. The same ascending-id Vec shape as
    /// [`PreImage::HabitEventWindow`].
    HabitEventWindow(
        Vec<(
            crate::habit_event::HabitEventId,
            Option<crate::habit_event::HabitEventTombstone>,
        )>,
    ),
    /// The post-write event row, verbatim (the entity-upsert stamp for
    /// the synthesis commands — the guard compares the current row as
    /// a whole; any later write to the id moved a fact and refuses).
    HabitEvent(crate::habit_event::HabitEvent),
    /// The habit time entry row's post-write `updated_at` (the
    /// `TimeEntry` stamp's habit-log twin; the reopen's watermark).
    HabitTimeEntry(DateTime<Utc>),
}

/// One divergent clocked field, named by a refusal (the toast payload;
/// error-payload-only — the check site knows the entity).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UndoField {
    Title,
    Description,
    Duedate,
    Scheduled,
    Done,
    Position,
    Effort,
    Importance,
    Urgency,
    Recur,
    /// The tracker task kind (`TaskClocks.kind`, issue #492).
    Kind,
    Archived,
    Deleted,
    Order,
    Color,
    Membership,
    UpdatedAt,
    /// The habit target's write clock (`HabitClocks.target`).
    HabitTarget,
    /// The habit anchor chip's write clock (`HabitClocks.anchor_time`).
    HabitAnchorTime,
    /// The log window row's count (the row's whole `(count, clock)` shape
    /// is compared — the field names the refused scope). **Retired
    /// refuse-site** (the #1519 event grammar): decode-only — legacy
    /// entries recorded before the event grammar can still refuse
    /// through it.
    HabitLogCount,
    /// The addressed window's event snapshot (the #1519 event grammar):
    /// the window's whole `(id, tombstone-state)` set is compared
    /// elementwise — the field names the refused scope.
    HabitEvents,
    /// The habit board-placement's write clock (`HabitClocks.board`,
    /// #1766 D8): a board move between the entry and its undo advanced
    /// it and the restore refuses.
    Board,
    /// The habit pause triple's ONE clock leg (`HabitClocks.
    /// paused_until`, the D20 law — the span, the legacy through-date
    /// and the clock move together, so one field names the refused
    /// scope): a later pause write between the entry and its undo
    /// advanced it and the restore refuses.
    PausedUntil,
}

/// The persisted undo line (R-U10): the entries in append order
/// (= chronological; storage mirrors it with `ORDER BY rowid`) and the
/// explicit head. The head moves on undo/redo without a new node, so it
/// cannot be derived — it is persisted state.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct JournalState {
    /// Append order = chronological.
    pub entries: Vec<JournalEntry>,
    /// The line head; `None` = the empty line.
    pub head: Option<JournalId>,
}

impl JournalState {
    /// The entry with this id, if the line still carries it (eviction may
    /// have pruned it).
    #[must_use]
    pub fn entry(&self, id: JournalId) -> Option<&JournalEntry> {
        self.entries.iter().find(|entry| entry.id == id)
    }

    /// The ids of the entries whose `parent` is `id` (the redo
    /// candidates, D5). `None` = the line's root entries — the children
    /// of the emptied line's virtual root (#1952): what a redo
    /// considers when the head sits at `None`.
    #[must_use]
    pub fn children_of(&self, id: Option<JournalId>) -> Vec<&JournalEntry> {
        self.entries
            .iter()
            .filter(|entry| entry.parent == id)
            .collect()
    }
}

/// The UI-facing undo projection (memory-only, like `last_updated`):
/// derived from the [`JournalState`] at every publish — never persisted.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct UndoView {
    /// A head exists. A `NotUndoable` head still shows `true` — the undo
    /// attempt refuses and names the reason (R-U6).
    pub can_undo: bool,
    /// The head has a child (a redo target exists) — or, from the
    /// emptied line (head `None`, #1952), the line carries a root entry.
    pub can_redo: bool,
    /// Derived display text of the head's command (never test-asserted —
    /// the label is presentation, the typed facts are the contract).
    pub head_label: Option<String>,
    /// The bounded recent-command window, newest first.
    pub recent: Vec<UndoLabel>,
    /// Full count of entries in the line (or in-scope entries for
    /// [`UndoView::derive_for_board`]) before capping at
    /// [`UNDO_RECENT_WINDOW`] (#812, Batch 2a ruling 10a — drives the
    /// engine-derived window caption in the undo picker).
    pub total_recent: usize,
    /// The head's children — the redo candidates, i.e. the abandoned
    /// sibling branches (UF2, #353) — or, from the emptied line (head
    /// `None`, #1952), the line's root entries: newest-first by the redo
    /// tie-break's `(created_at, id)` order, bounded by the same cap
    /// discipline as `recent` ([`UNDO_RECENT_WINDOW`]; kiosk memory
    /// stays modest). Engine-derived typed projection — the UI renders
    /// `command_label`, never synthesizes (trap c); never persisted;
    /// derived at every publish like the rest of the view.
    pub branch_children: Vec<UndoLabel>,
    /// The OD-3 re-arm fact (wave-1 #357/#980; target pinning #1659):
    /// the redo target — the head's greatest child, the same selection
    /// a bare `Redo` replans — is a `DeleteBoard` entry, naming BOTH
    /// the exact journal entry and its board so the consent ceremony
    /// can pin its confirmation to that entry and name the board.
    /// `None` = the redo target is not a delete (the redo dispatches
    /// plainly). Memory-only, derived at every publish like the rest
    /// of the view; never persisted. The UI command lane is
    /// fire-and-forget (the engine's `RedoConfirmationRequired`
    /// refusal never reaches it), so this published fact is the only
    /// route the strip's arming has.
    pub redo_delete: Option<RedoDeleteTarget>,
}

/// The published identity of an undone `DeleteBoard` sitting at the
/// redo head (OD-3 re-arm, #1659): pairs the exact [`JournalId`] that
/// consent pins to with the [`BoardId`] the strip names and guards on.
/// One atomic option on [`UndoView`] makes a half-populated fact
/// unrepresentable. Memory-only (`Serialize`-only; never persisted).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct RedoDeleteTarget {
    /// The journal entry at the redo head that consent is pinned to.
    pub entry: JournalId,
    /// The board that entry would re-delete.
    pub board: BoardId,
}

/// One recent-command row of the [`UndoView`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UndoLabel {
    pub id: JournalId,
    pub label: String,
    /// D-3 (D1ii, #1226): the engine-derived payload context — the
    /// journaled command's own data (a task title, a stack name, …).
    /// `None` where the arm has no natural subject; the UI hides a
    /// `None` payload, never renders a blank dash. One derivation for
    /// both windows (D-2), carried by `recent` and `branch_children`
    /// alike. Additive + serde-additive (the struct is `Serialize`
    /// only; no consumer pins its byte shape — #993 pins
    /// `CommandOutcome`, not this row).
    pub payload: Option<String>,
    /// #1657 (Batch 2a ruling 9a): if this row is a `DeleteBoard`
    /// command, names the board it would re-delete so clicking or
    /// keyboard-invoking the row in the undo picker re-arms the
    /// board-delete redo confirmation strip instead of dispatching an
    /// unconsented `RedoTo`. Memory-only (`Serialize`-only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redo_delete: Option<BoardId>,
    /// #812 (Batch 2a ruling 10a): if this row's journal facts are
    /// [`UndoFacts::NotUndoable`], carries the typed refusal reason so
    /// the undo picker can render the row visually disabled/greyed
    /// before clicking. Memory-only (`Serialize`-only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub not_undoable: Option<NotUndoableReason>,
}

fn undo_label_of(entry: &JournalEntry) -> UndoLabel {
    UndoLabel {
        id: entry.id,
        label: command_label(&entry.command),
        payload: command_payload(&entry.command),
        redo_delete: redo_delete_of_entry(entry).map(|target| target.board),
        not_undoable: match entry.facts {
            UndoFacts::NotUndoable(reason) => Some(reason),
            UndoFacts::PreImages { .. } => None,
        },
    }
}

impl UndoView {
    /// The single derivation used by both `EngineCore::app()` and
    /// `From<PersistedState> for AppState`.
    #[must_use]
    pub fn derive(journal: &JournalState) -> Self {
        let head = journal.head.and_then(|id| journal.entry(id));
        // The redo candidates are the head's children — or, from the
        // emptied line (head `None`, #1952), the line's root entries.
        let can_redo = !journal.children_of(journal.head).is_empty();
        // Newest-first by the redo tie-break's own `(created_at, id)`
        // order (the greatest child is the one repeated `Redo` would
        // take), then the bounded window.
        let mut rows: Vec<(DateTime<Utc>, JournalId)> = journal
            .children_of(journal.head)
            .into_iter()
            .map(|entry| (entry.created_at, entry.id))
            .collect();
        rows.sort_by_key(|&(created_at, id)| std::cmp::Reverse((created_at, id)));
        let branch_children: Vec<UndoLabel> = rows
            .into_iter()
            .take(UNDO_RECENT_WINDOW)
            .filter_map(|(_, id)| journal.entry(id).map(undo_label_of))
            .collect();
        UndoView {
            can_undo: head.is_some(),
            can_redo,
            head_label: head.map(|entry| command_label(&entry.command)),
            redo_delete: redo_delete_target(journal, journal.head),
            total_recent: journal.entries.len(),
            recent: journal
                .entries
                .iter()
                .rev()
                .take(UNDO_RECENT_WINDOW)
                .map(undo_label_of)
                .collect(),
            branch_children,
        }
    }

    /// The per-board projection (#355, D-6): the same [`UndoView`]
    /// shape narrowed to one board's tag. The scope predicate is D-3's:
    /// an entry is in scope iff `entry.board == Some(board)` — a
    /// `None`-tagged entry belongs to no board scope. `can_undo` iff
    /// the head exists *and* is in scope (the strict frontier rule);
    /// `can_redo` iff the head has at least one in-scope child — or,
    /// from the emptied line, an in-scope root child (#1952) — (the
    /// sibling rule); `head_label` only when `can_undo`; `recent` is
    /// the newest-first in-scope slice, still bounded by
    /// [`UNDO_RECENT_WINDOW`] (the window applies per board). Pure, so
    /// future UI consumers and the engine-side tests share one
    /// derivation — the [`UndoView::derive`] precedent. Memory-only;
    /// `AppState` and the publish path are untouched.
    #[must_use]
    pub fn derive_for_board(journal: &JournalState, board: BoardId) -> Self {
        let head = journal.head.and_then(|id| journal.entry(id));
        let can_redo = journal
            .children_of(journal.head)
            .iter()
            .any(|entry| entry.board == Some(board));
        // UF2 (N1): `branch_children` stays a global-line projection —
        // the board-scoped picker ships with #355's scoping vehicle,
        // so the per-board view carries the empty default.
        let total_recent = journal
            .entries
            .iter()
            .filter(|entry| entry.board == Some(board))
            .count();
        UndoView {
            branch_children: Vec::new(),
            can_undo: head.is_some_and(|entry| entry.board == Some(board)),
            can_redo,
            head_label: head
                .filter(|entry| entry.board == Some(board))
                .map(|entry| command_label(&entry.command)),
            redo_delete: redo_delete_target_scoped(journal, journal.head, board),
            total_recent,
            recent: journal
                .entries
                .iter()
                .rev()
                .filter(|entry| entry.board == Some(board))
                .take(UNDO_RECENT_WINDOW)
                .map(undo_label_of)
                .collect(),
        }
    }
}

/// The undo-line redo selection shared by the bare `Redo` planner and
/// the derived fact: the head's children — or, with the head `None`,
/// the line's root entries (#1952) — newest-first by the tie-break's
/// `(created_at, id)` order. No candidates → empty.
fn redo_children_newest_first(
    journal: &JournalState,
    head: Option<JournalId>,
) -> Vec<&JournalEntry> {
    let mut rows: Vec<&JournalEntry> = journal.children_of(head);
    rows.sort_by_key(|entry| std::cmp::Reverse((entry.created_at, entry.id)));
    rows
}

/// The OD-3 re-arm fact's derivation (`UndoView::redo_delete`): the
/// greatest child — the entry a bare `Redo` replans — names its entry
/// and board iff it is a stored `DeleteBoard`.
fn redo_delete_target(journal: &JournalState, head: Option<JournalId>) -> Option<RedoDeleteTarget> {
    redo_children_newest_first(journal, head)
        .first()
        .and_then(|entry| redo_delete_of_entry(entry))
}

/// The board-scoped variant (#355): the fact follows the scope — the
/// greatest *in-scope* child is the entry a scoped redo replans.
fn redo_delete_target_scoped(
    journal: &JournalState,
    head: Option<JournalId>,
    board: BoardId,
) -> Option<RedoDeleteTarget> {
    redo_children_newest_first(journal, head)
        .into_iter()
        .find(|entry| entry.board == Some(board))
        .and_then(redo_delete_of_entry)
}

fn redo_delete_of_entry(entry: &JournalEntry) -> Option<RedoDeleteTarget> {
    match entry.command {
        StateCommand::DeleteBoard { board } => Some(RedoDeleteTarget {
            entry: entry.id,
            board,
        }),
        _ => None,
    }
}

/// The derived payload context of a journaled intent (D1ii D-3,
/// #1226): the command's own data only — a natural subject present in
/// the journaled payload (a title, a name). `None` where the arm
/// carries no subject (id-only or subjectless arms; never an empty
/// string). Presentation-only, like [`command_label`]; a sibling
/// function, not a rewrite of it (I-2: `command_label`'s consumers —
/// toasts, `head_label` — keep their bare verb phrases byte-for-byte).
#[must_use]
// The same-bodied arms bind different change-set types (`LabelChanges`
// vs `HabitChanges`); merging them is not expressible without erasing
// the types, and the arms stay separate on purpose.
#[allow(clippy::match_same_arms)]
pub fn command_payload(command: &StateCommand) -> Option<String> {
    match command {
        StateCommand::CreateTask { title, .. } | StateCommand::CaptureTask { title, .. } => {
            Some(title.clone())
        }
        StateCommand::UpdateTask { changes, .. } => changes.title.clone(),
        StateCommand::CreateStack { title, .. }
        | StateCommand::CreateLabel { title, .. }
        | StateCommand::CreateBoard { title, .. }
        | StateCommand::RenameBoard { title, .. }
        | StateCommand::CreateHabit { title, .. } => Some(title.clone()),
        StateCommand::RenameStack { new_title, .. } => Some(new_title.clone()),
        StateCommand::UpdateLabel { changes, .. } => changes.title.clone(),
        StateCommand::UpdateHabit { changes, .. } => changes.title.clone(),
        StateCommand::CreateAdhocAlarm { label, .. }
        | StateCommand::CreateBreakRule { label, .. } => Some(label.clone()),
        StateCommand::UpdateReflection { text, .. } => text.clone(),
        _ => None,
    }
}

/// The derived display text of a journaled intent. Presentation-only
/// (the `head_label` contract); a plain verb phrase per arm.
#[must_use]
pub fn command_label(command: &StateCommand) -> String {
    match command {
        StateCommand::CreateTask { .. } => "Create task".into(),
        StateCommand::CaptureTask { .. } => "Capture task".into(),
        StateCommand::UpdateTask { .. } => "Edit task".into(),
        StateCommand::SetTaskDone { .. } => "Mark done".into(),
        StateCommand::MoveTask { .. } => "Move task".into(),
        StateCommand::TaskMoveUp { .. } => "Move task up".into(),
        StateCommand::TaskMoveDown { .. } => "Move task down".into(),
        StateCommand::TaskReorder { .. } => "Reorder task".into(),
        StateCommand::MoveTasksToGap { .. } => "Move tasks".into(),
        StateCommand::DeleteTask { .. } => "Delete task".into(),
        StateCommand::CreateStack { .. } => "Create stack".into(),
        StateCommand::RenameStack { .. } => "Rename stack".into(),
        StateCommand::DeleteStack { .. } => "Delete stack".into(),
        StateCommand::MoveStack { .. } => "Move stack".into(),
        StateCommand::CreateLabel { .. } => "Create label".into(),
        StateCommand::UpdateLabel { .. } => "Edit label".into(),
        StateCommand::DeleteLabel { .. } => "Delete label".into(),
        StateCommand::AssignLabel { .. } => "Assign label".into(),
        StateCommand::UnassignLabel { .. } => "Unassign label".into(),
        StateCommand::CreateBoard { .. } => "Create board".into(),
        StateCommand::BindBoard { .. } => "Bind board".into(),
        StateCommand::RebindBoard { .. } => "Rebind board".into(),
        StateCommand::RenameBoard { .. } => "Rename board".into(),
        StateCommand::SetBoardColor { .. } => "Set board color".into(),
        StateCommand::SetBoardArchived { .. } => "Archive board".into(),
        StateCommand::DeleteBoard { .. } => "Delete board".into(),
        StateCommand::ResetBoard { .. } => "Reset board".into(),
        StateCommand::SnoozeReminder { .. } => "Snooze reminder".into(),
        StateCommand::SetTaskRemindersMuted { .. } => "Mute reminders".into(),
        StateCommand::DismissReminder { .. } => "Dismiss reminder".into(),
        StateCommand::AddReminderRule { .. } => "Add reminder rule".into(),
        StateCommand::RemoveReminderRule { .. } => "Remove reminder rule".into(),
        StateCommand::ClearReminderRules { .. } => "Clear reminder rules".into(),
        StateCommand::UnbindBoard { .. } => "Unbind board".into(),
        StateCommand::ReconcileByTitle { .. } => "Reconcile duplicates".into(),
        StateCommand::CreateAdhocAlarm { .. } => "Create alarm".into(),
        StateCommand::CancelAdhocAlarm { .. } => "Cancel alarm".into(),
        StateCommand::CreateBreakRule { .. } => "Create break rule".into(),
        StateCommand::DeleteBreakRule { .. } => "Delete break rule".into(),
        StateCommand::StartTracking { .. } => "Start tracking".into(),
        StateCommand::StopTracking => "Stop tracking".into(),
        StateCommand::StartHabitTracking { .. } => "Start habit tracking".into(),
        StateCommand::StopHabitTracking { .. } => "Stop habit tracking".into(),
        StateCommand::LogTime { .. } => "Log time".into(),
        StateCommand::AdjustTimeEntry { .. } => "Adjust time entry".into(),
        StateCommand::DeleteTimeEntry { .. } => "Delete time entry".into(),
        StateCommand::ReopenTimeEntry { .. } => "Reopen time entry".into(),
        StateCommand::ReopenHabitTimeEntry { .. } => "Reopen habit entry".into(),
        StateCommand::CreateHabit { .. } => "Create habit".into(),
        StateCommand::UpdateHabit { .. } => "Edit habit".into(),
        StateCommand::MoveHabit { .. } => "Move habit".into(),
        StateCommand::HabitReorder { .. } => "Reorder habit".into(),
        StateCommand::LogHabit { .. } => "Log habit".into(),
        StateCommand::SkipHabit { .. } => "Skip habit".into(),
        StateCommand::UnskipHabit { .. } => "Unskip habit".into(),
        // The undo-facing synthesis verbs (the `RestoreTask` label
        // precedent): catalogue labels only, never a user surface.
        StateCommand::TombstoneHabitEvent { .. } => "Remove habit entry".into(),
        StateCommand::RestoreHabitEvent { .. }
        | StateCommand::RestoreHabitTimeEntryVerbatim { .. } => "Restore habit entry".into(),
        // The pause-restore synthesis verb: catalogue label only
        // (planned outside the line).
        StateCommand::RestoreHabitPause { .. } => "Restore habit pause".into(),
        StateCommand::PauseHabit { .. } => "Pause habit".into(),
        StateCommand::AdjustHabitLog { .. } => "Adjust habit log".into(),
        StateCommand::DeleteHabit { .. } => "Delete habit".into(),
        StateCommand::RecordReflection { .. } => "Record reflection".into(),
        StateCommand::UpdateReflection { .. } => "Edit reflection".into(),
        StateCommand::DeleteReflection { .. } => "Delete reflection".into(),
        StateCommand::RestoreTask { .. } => "Restore task".into(),
        StateCommand::RestoreStack { .. } => "Restore stack".into(),
        StateCommand::RestoreLabel { .. } => "Restore label".into(),
        // The verbatim-restore synthesis verbs share their shape's
        // catalogue label (planned outside the line, the
        // `RestoreHabitEvent` posture).
        StateCommand::RestoreTimeEntry { .. }
        | StateCommand::RestoreTimeEntryFromJournal { .. }
        | StateCommand::RestoreTimeEntryVerbatim { .. } => "Restore time entry".into(),
        StateCommand::RestoreHabit { .. } => "Restore habit".into(),
        StateCommand::RestoreHabitsBulk { .. } => "Restore habits (bulk)".into(),
        StateCommand::RestoreLabelsBulk { .. } => "Restore labels (bulk)".into(),
        StateCommand::PauseSeries { .. } => "Pause series".into(),
        StateCommand::ConvertSeriesToHabit { .. } => "Convert series to habit".into(),
        StateCommand::ConvertHabitToSeries { .. } => "Convert habit to series".into(),
        StateCommand::Undo
        | StateCommand::Redo { .. }
        | StateCommand::UndoOnBoard { .. }
        | StateCommand::RedoOnBoard { .. }
        | StateCommand::UndoTo { .. }
        | StateCommand::RedoTo { .. } => "Undo/redo".into(),
        StateCommand::RequestSync => "Sync".into(),
        StateCommand::UpdateSettings { .. } => "Update settings".into(),
        // Never journaled (the engine's special arm handles it before
        // the planner) — the label is totality only.
        StateCommand::PublishRoamingSetting { .. } => "Publish setting".into(),
    }
}

/// The retention eviction (R-U11): the oldest-first **leaf** entries (no
/// descendants via `parent`) to drop when the line exceeds
/// [`JOURNAL_CAP`], judged against the *incoming* entry's stamp —
/// deterministic, no `now` injection. Entries younger than
/// [`JOURNAL_AGE_FLOOR`] never evict (the cap may temporarily stand
/// exceeded — the floor wins). Both the shared `apply_actions` and the
/// sqlite mirror call this one function, so memory ≡ disk holds by
/// construction (D11).
#[must_use]
pub fn evict_journal(
    entries: &[JournalEntry],
    incoming_created_at: DateTime<Utc>,
) -> Vec<JournalId> {
    let line: Vec<(JournalId, Option<JournalId>, DateTime<Utc>)> = entries
        .iter()
        .map(|entry| (entry.id, entry.parent, entry.created_at))
        .collect();
    evict_journal_ids(&line, incoming_created_at)
}

/// The single eviction decision over the line's lean shape — the shape
/// the sqlite mirror reads straight off its table columns (D11: one pure
/// function, two callers, memory ≡ disk by construction).
#[must_use]
pub fn evict_journal_ids(
    line: &[(JournalId, Option<JournalId>, DateTime<Utc>)],
    incoming_created_at: DateTime<Utc>,
) -> Vec<JournalId> {
    if line.len() <= JOURNAL_CAP {
        return Vec::new();
    }
    let parents: BTreeSet<JournalId> = line.iter().filter_map(|(_, parent, _)| *parent).collect();
    let mut leaves: Vec<&(JournalId, Option<JournalId>, DateTime<Utc>)> = line
        .iter()
        .filter(|(id, _, _)| !parents.contains(id))
        .collect();
    // Oldest first: the (created_at, id) order, the redo tie-break's own.
    leaves.sort_by_key(|leaf| (leaf.2, leaf.0));
    let overflow = line.len() - JOURNAL_CAP;
    let mut evicted = Vec::new();
    for leaf in leaves {
        if evicted.len() >= overflow {
            break;
        }
        // Sorted oldest-first: the first too-young leaf ends the sweep.
        if incoming_created_at - leaf.2 < JOURNAL_AGE_FLOOR {
            break;
        }
        evicted.push(leaf.0);
    }
    evicted
}

#[cfg(test)]
mod tests;
