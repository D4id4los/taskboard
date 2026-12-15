// SPDX-License-Identifier: MIT OR Apache-2.0
//! The sidecar flush (chunk 4's D11/D12): the read-modify-write union
//! upload that runs **between the cycle's pull and its report**.
//!
//! The flush is never a blind overwrite: the base is the document this
//! cycle actually read (`Document` evidence, or an empty document when
//! rebuilding over `Absent`/foreign content), the overlay carries the
//! board's local truth as of `read_at`, and [`taskboard_domain::union`]
//! merges per-key embedded-clock LWW (ties to the overlay — the
//! just-stamped local writes). The lane GC and the snapshot-absence GC
//! run on the union, then one PUT lands it (D-S5).
//!
//! Failure semantics (D-S7's fence table): a transport-class upload
//! failure strands (no outcomes, ops retry next cycle, the cycle still
//! reports `Completed`); a permanent `BadRequest` dead-letters the
//! group's primary as a counted `FailOp` (the native bad-request
//! path's convergence cadence, mirrored); the flush never aborts the
//! cycle.

use std::collections::{BTreeMap, BTreeSet};

use taskboard_domain::{
    AppDataDocument, AppDataEvidence, AppDataSections, AppDataUnreadable,
    BREAK_DISMISSALS_ENTRY_KEY, BoardId, BreakRule, BreakRuleId, DeckBoardSnapshot, DeckFeatures,
    EntityTables, HabitState, LocalOp, PendingOp, PushGroup, PushOutcome, PushResult, ReminderRule,
    ReminderRuleId, RemoteBoardId, Stack, SyncErrorKind, Task, TaskId, TimeEntry, TimeEntryId,
    break_dismissals_entry_for, break_rules_for, derive_break_rule_tombstones,
    derive_rule_tombstones, derive_time_entry_tombstones, dismissals_entry_for, habit_events_for,
    habit_time_entries_for, habits_for, lane_gc_old_habit_events, lane_gc_old_habit_log,
    lane_gc_old_habit_time_entries, lane_gc_old_time_entries, lane_gc_scheduled,
    moved_habit_records_for, prune_absent_cards, rules_entry_for, task_entry_for, time_entries_for,
    union,
};

use crate::anchor::{self, ANCHOR_ATTACHMENT_FILENAME, ANCHOR_ATTACHMENT_MIME, AnchorAction};
use crate::client::{AttachmentUpload, DeckClient};
use crate::error::DeckError;
use crate::mapping::{self, PushCtx};
use crate::migrate;

/// The upload response's metadata pair — the `LoopState.documents`
/// cache refresh's change-detection input (the next cycle must not
/// re-GET our own write).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct AttachmentStamp {
    pub last_modified: i64,
    pub filesize: i64,
}

/// What one flush attempt produced. `Idle` covers both "no work" and
/// "the evidence fences flush nothing" — ops stay queued either way.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum FlushVerdict {
    /// Nothing uploaded; no outcomes (transport fence, or no work).
    Idle,
    /// The document landed: one `Applied { echo: None }` per resolved
    /// member op, plus the stamps and content for the cache refresh.
    Applied {
        outcomes: Vec<PushOutcome>,
        stamp: AttachmentStamp,
        document: Box<AppDataDocument>,
        /// The pre-prune card-keyed entries the snapshot-absence GC
        /// dropped from the uploaded document — the migration
        /// reservoir's feed (plan D11); never uploaded itself.
        evicted: AppDataSections,
    },
    /// The write landed but its echo did not decode: outcomes still
    /// complete (the write is authoritative), the cache stays cold so
    /// the next cycle re-GETs honestly.
    AppliedUncached {
        outcomes: Vec<PushOutcome>,
        evicted: AppDataSections,
    },
    /// Permanent 4xx: the group's primary dead-letters as a counted
    /// `FailOp`; subsumed ops re-form the group next cycle.
    DeadLettered { primary: taskboard_domain::OpId },
}

/// Everything one flush attempt reads. The `group` is the cycle's
/// deferred document group (`None` in the pure-rebuild case: no ops
/// queued, only the rebuild triggers fired).
pub(crate) struct FlushCtx<'a> {
    pub client: &'a DeckClient,
    pub target: RemoteBoardId,
    pub features: DeckFeatures,
    pub read_at: chrono::DateTime<chrono::Utc>,
    pub snapshot: &'a DeckBoardSnapshot,
    pub evidence: &'a AppDataEvidence,
    pub action: &'a AnchorAction,
    pub group: Option<&'a PushGroup>,
    pub outbox: &'a [PendingOp],
    pub tasks: &'a BTreeMap<TaskId, Task>,
    pub stacks: &'a BTreeMap<taskboard_domain::StackId, Stack>,
    pub rules: &'a BTreeMap<ReminderRuleId, ReminderRule>,
    /// The local dismissal set — the `dismissals` section's overlay
    /// input (the emission filter inside `dismissals_entry_for` keeps
    /// the wire Rule-ref-only, design D-4).
    pub dismissals: &'a BTreeSet<taskboard_domain::ReminderDismissal>,
    /// The local time entries — the board-level `time-entries`
    /// section's overlay input (design D-T10).
    pub entries: &'a BTreeMap<TimeEntryId, TimeEntry>,
    /// The local habit state — the board-level `habits`/`habit-log`
    /// sections' overlay input (DR-6 §4.5).
    pub habits: &'a HabitState,
    /// The local break rules — the board-level `break-rules` section's
    /// overlay input (#588 D-7).
    pub break_rules: &'a BTreeMap<BreakRuleId, BreakRule>,
    /// The local board whose document this is (the actor's loop
    /// variable): the habit builders scope their emission to it.
    pub board: BoardId,
    /// Device-local "today" (the injected day calendar): the habit-log
    /// retention boundary — never a second local-date vocabulary.
    pub today: chrono::NaiveDate,
    /// The cross-board migration fragment (#350): sibling entries the
    /// destination snapshot lists and the destination base lacks. Empty
    /// on every board whose evidence is unreadable or that has no
    /// migrating sibling. Unions *under* the local overlay (D7).
    pub migration: &'a AppDataSections,
    /// This device's author identity (F1's `by` stamp source): every
    /// overlay row's author leg. `None` = an identity-less context —
    /// the rows stamp authorless (the honest `None < Some` floor).
    pub author: Option<taskboard_domain::ids::AuthorId>,
}

/// D12's lazy gate: any live task of `board` carrying app-data (the
/// three always-app fields, rules, or — while the connector lacks
/// native `startdate` — a scheduled value), or any habit content of
/// `board` (D-H9). Boards whose users touch only native fields never
/// grow an anchor.
#[allow(clippy::too_many_arguments)] // the gate reads every lane's inputs; bundling hides the seams
pub(crate) fn board_has_local_app_data(
    tables: EntityTables<'_>,
    rules: &BTreeMap<ReminderRuleId, ReminderRule>,
    entries: &BTreeMap<TimeEntryId, TimeEntry>,
    habits: &HabitState,
    break_rules: &BTreeMap<BreakRuleId, BreakRule>,
    today: chrono::NaiveDate,
    now: chrono::DateTime<chrono::Utc>,
    board: BoardId,
    native_scheduled: bool,
) -> bool {
    let board_tasks: BTreeSet<TaskId> = tables
        .tasks
        .values()
        .filter(|task| {
            task.is_live()
                && tables
                    .stacks
                    .get(&task.stack)
                    .is_some_and(|stack| stack.board == board)
        })
        .map(|task| task.id)
        .collect();
    let window_start = now
        - chrono::TimeDelta::try_days(taskboard_domain::TRACKING_SYNC_RETENTION_DAYS)
            .expect("180 days is within TimeDelta's range");
    tables.tasks.values().any(|task| {
        board_tasks.contains(&task.id)
            && (task.effort.is_some()
                || task.importance.is_some()
                || task.urgency.is_some()
                || (!native_scheduled && task.scheduled.is_some())
                || task.recur.is_some() // no native lane — always document content
                || task.kind != taskboard_domain::entities::TaskKind::default()
                || rules.values().any(|rule| rule.task == task.id))
    }) || entries
        .values()
        .any(|entry| board_tasks.contains(&entry.task) && entry.start >= window_start)
    // The habit clauses (D-H9): a board whose users touch only habits
    // must still grow the anchor. The retention window applies here too
    // — a long-empty board's aged events do not hold the anchor up on
    // their own; definitions count while any live one exists.
    || habits.habits.values().any(|habit| habit.is_live() && habit.board == board)
    || habit_events_for(&habits.events, &habits.habits, board, today, None)
        .keys()
        .next()
        .is_some()
    // The habit-time clause (#1305 D-6): a board whose only sidecar
    // content is habit time entries still grows its anchor. Same
    // retention window as the task-tracking clause.
    || habits
        .time_log
        .values()
        .any(|entry| entry.start >= window_start)
    // The break clause (#588 D-7, D-H9's device): a board whose only
    // sidecar content is break rules still grows its anchor.
    || break_rules.values().any(|rule| rule.board == board)
}

/// Whether the flush must run this cycle (D11's has-work gate):
/// the board planned a document group, or a rebuild trigger fired and
/// local app-data exists.
#[allow(clippy::too_many_arguments)] // the gate reads every lane's inputs; bundling hides the seams
pub(crate) fn has_flush_work(
    group: Option<&PushGroup>,
    migration: &AppDataSections,
    evidence: &AppDataEvidence,
    tables: EntityTables<'_>,
    rules: &BTreeMap<ReminderRuleId, ReminderRule>,
    entries: &BTreeMap<TimeEntryId, TimeEntry>,
    habits: &HabitState,
    break_rules: &BTreeMap<BreakRuleId, BreakRule>,
    today: chrono::NaiveDate,
    now: chrono::DateTime<chrono::Utc>,
    board: BoardId,
    native_scheduled: bool,
) -> bool {
    if group.is_some() {
        tracing::debug!(
            board = %board.as_uuid(),
            verdict = true,
            clause = "group queued",
            "flush work gate"
        );
        return true;
    }
    // The migration fragment (#350): sibling entries waiting to land in
    // this board's document are flush work on their own.
    if !migrate::is_empty(migration) {
        tracing::debug!(
            board = %board.as_uuid(),
            verdict = true,
            clause = "migration fragment",
            "flush work gate"
        );
        return true;
    }
    let rebuild_trigger = matches!(
        evidence,
        AppDataEvidence::Absent | AppDataEvidence::Unreadable(AppDataUnreadable::ForeignBoard)
    );
    let verdict = rebuild_trigger
        && board_has_local_app_data(
            tables,
            rules,
            entries,
            habits,
            break_rules,
            today,
            now,
            board,
            native_scheduled,
        );
    let clause = if rebuild_trigger {
        "rebuild trigger"
    } else {
        "idle"
    };
    tracing::debug!(board = %board.as_uuid(), verdict, clause, "flush work gate");
    verdict
}

/// The flush overlay's derived `Moved` rows (#1766 W-5): the pure
/// projection of [`moved_habit_records_for`] onto the fetched base —
/// the base document's `habits` keys are the residency gate, so a
/// board whose document never carried the habit derives nothing (an
/// `Absent`/rebuild base gates nothing). Pure; `run_flush` inserts the
/// rows into its `habits_for` overlay.
fn moved_rows_for_flush(
    base: &AppDataDocument,
    habits: &HabitState,
    board: BoardId,
    author: Option<taskboard_domain::ids::AuthorId>,
) -> BTreeMap<String, taskboard_domain::appdata::HabitRecord> {
    let base_resident: BTreeSet<String> = base
        .sections
        .habits
        .as_ref()
        .map(|rows| rows.keys().cloned().collect())
        .unwrap_or_default();
    moved_habit_records_for(&habits.habits, board, &base_resident, author)
}

/// Runs the flush (D11). Call sites: the sync actor's cycle, after
/// `sidecar_evidence`, before the report — the only position satisfying
/// D-S4's three clauses (after the cycle's card pushes, after the pull,
/// before the report; the stamp bump lands in the next cycle's pull).
#[allow(clippy::too_many_lines)] // one ladder, one outcome table; splitting hides the fence rows
pub(crate) async fn run_flush(ctx: FlushCtx<'_>) -> FlushVerdict {
    // The Deck connector addresses Deck-tagged payloads only (D-BF4):
    // the tag discrimination happens once here, every ladder below
    // works in raw wire numbers. A Files payload is a routing bug
    // surfaced as the typed Idle verdict — no Deck endpoint is ever
    // addressed with a foreign id.
    let Some(target_deck) = ctx.target.as_deck() else {
        tracing::debug!(board = %ctx.target, verdict = "Idle", clause = "non-deck payload", "flush verdict");
        return FlushVerdict::Idle;
    };
    // The fold/flush fences: a document we could not read must never be
    // re-encoded (D-S7: every Unreadable form — Transport, AccessDenied,
    // ServerFault, Decode, FormatTooNew — strands loudly; the residual
    // arm below denies future forms too).
    let base = match ctx.evidence {
        AppDataEvidence::Document(document) => (**document).clone(),
        AppDataEvidence::Absent | AppDataEvidence::Unreadable(AppDataUnreadable::ForeignBoard) => {
            // Rebuild content over the silence (or D-S2's moved-card
            // fence: the flush may replace foreign content).
            AppDataDocument {
                format: taskboard_domain::APPDATA_FORMAT,
                board: ctx.target,
                sections: AppDataSections::default(),
                unknown: BTreeMap::new(),
            }
        }
        AppDataEvidence::Unreadable(_) => {
            tracing::debug!(
                board = target_deck,
                verdict = "Idle",
                clause = "unreadable evidence fence",
                "flush verdict"
            );
            return FlushVerdict::Idle;
        }
    };

    // ---- overlay assembly -------------------------------------------
    // Normal scope: the deferred group's member tasks (resolved, live).
    // Rebuild scope: ALL live board tasks with app-data — a rebuild is
    // about scope, never about blind overwrite.
    let member_ops: Vec<&PendingOp> = match ctx.group {
        Some(group) => ctx
            .outbox
            .iter()
            .filter(|entry| entry.op_id == group.primary || group.subsumed.contains(&entry.op_id))
            .collect(),
        None => Vec::new(),
    };
    // A rebuild trigger widens the scope even when a group is queued:
    // the base carries no usable content (absence or a foreign key), so
    // flushing only the group's tasks over the empty base would drop
    // every other local task's entries from the uploaded document.
    let rebuild = ctx.group.is_none()
        || matches!(
            ctx.evidence,
            AppDataEvidence::Absent | AppDataEvidence::Unreadable(AppDataUnreadable::ForeignBoard)
        );
    let mut scoped: BTreeMap<TaskId, chrono::DateTime<chrono::Utc>> = BTreeMap::new();
    if rebuild {
        let tables = board_tables(&ctx);
        for task in tables.tasks.values() {
            if task.is_live()
                && task.remote.is_some_and(|r| r.board == ctx.target)
                && task_has_app_data(task, ctx.rules, ctx.features)
            {
                scoped.insert(task.id, ctx.read_at);
            }
        }
    }
    // The queued ops' own stamps (≥ `read_at` by the boundary
    // convention) dominate the rebuild seeding.
    for entry in &member_ops {
        if let LocalOp::UpdateAppData(task_id) = entry.op {
            scoped.insert(task_id, entry.queued_at);
        }
    }

    let mut overlay_tasks: BTreeMap<String, taskboard_domain::TaskEntry> = BTreeMap::new();
    let mut overlay_rules: BTreeMap<String, taskboard_domain::RulesEntry> = BTreeMap::new();
    let mut overlay_dismissals: BTreeMap<String, taskboard_domain::DismissalsEntry> =
        BTreeMap::new();
    for (task_id, stamp) in &scoped {
        let Some(task) = ctx.tasks.get(task_id) else {
            continue;
        };
        // Unresolved (create failed / still unbound) tasks are omitted:
        // no entry, no outcome — they ride the next cycle (D10).
        let Some(binding) = task.remote else {
            continue;
        };
        if binding.board != ctx.target || !task.is_live() {
            continue;
        }
        let Some(card_num) = binding.card.as_deck() else {
            continue; // a non-Deck payload has no sidecar card key
        };
        let card_key = card_num.to_string();
        overlay_tasks.insert(
            card_key.clone(),
            task_entry_for(task, ctx.features.card_startdate),
        );
        let mut rules_entry = rules_entry_for(ctx.rules, *task_id, ctx.author);
        // The removal tombstones derive from the base (D8): only
        // base-present live rules missing locally tombstone, stamped
        // with the removing op's instant (or `read_at` in a rebuild).
        if let Some(base_entry) = base
            .sections
            .reminder_rules
            .as_ref()
            .and_then(|entries| entries.get(&card_key))
        {
            for (key, tombstone) in
                derive_rule_tombstones(base_entry, ctx.rules, *stamp, ctx.author)
            {
                rules_entry.rules.insert(key, tombstone);
            }
        }
        overlay_rules.insert(card_key.clone(), rules_entry);
        // The dismissal rows join the same overlay card (design D-1/D-9):
        // the builder's filter emits the task's Rule-ref rows only.
        let dismissals_entry =
            dismissals_entry_for(ctx.dismissals, ctx.rules, *task_id, ctx.author);
        if !dismissals_entry.dismissals.is_empty() {
            overlay_dismissals.insert(card_key, dismissals_entry);
        }
    }
    // The time-entries section is board-level: it does not join the
    // card-scoped loop (D-T10). The builder emits the in-window,
    // card-bound rows; the derivation adds tombstones for base-present
    // rows missing locally (D-T12's truncated-view guard), stamped with
    // the same scoped stamp the rules derivation uses — the group
    // primary's `queued_at`, or `read_at` in a rebuild.
    let mut overlay_time =
        time_entries_for(ctx.entries, ctx.tasks, ctx.target, ctx.read_at, ctx.author);
    let entry_stamp = ctx.group.and_then(|group| {
        ctx.outbox
            .iter()
            .find(|entry| entry.op_id == group.primary)
            .map(|entry| entry.queued_at)
    });
    let resolvable_cards: BTreeSet<String> = ctx
        .tasks
        .values()
        .filter_map(|task| {
            let binding = task.remote.as_ref()?;
            (binding.board == ctx.target)
                .then_some(())
                .and_then(|()| binding.card.as_deck())
                .map(|num| num.to_string())
        })
        .collect();
    for (key, tombstone) in derive_time_entry_tombstones(
        base.sections
            .time_entries
            .as_ref()
            .unwrap_or(&BTreeMap::new()),
        ctx.entries,
        &resolvable_cards,
        ctx.read_at,
        entry_stamp.unwrap_or(ctx.read_at),
        ctx.author,
    ) {
        overlay_time.insert(key, tombstone);
    }
    // The habit sections are board-level too (DR-6 §4.5, D-H9): the
    // definitions emit every live row and tombstone of this board (no
    // retention — deletions must roam forever), the log emits its
    // fail-closed in-window rows. No tombstone *derivation* exists for
    // either section (D-H7): a deleted habit leaves a tombstoned row
    // the overlay emits directly, and log rows are never deleted.
    // The habit-time-entries section is board-level too (#1305 D-6):
    // in-window rows whose habit belongs to this board, no tombstone
    // derivation (no delete verb exists — the habit-log posture).
    let overlay_habit_time = habit_time_entries_for(
        &ctx.habits.time_log,
        &ctx.habits.habits,
        ctx.board,
        ctx.read_at,
        ctx.author,
    );
    let mut overlay_habits = habits_for(&ctx.habits.habits, ctx.board, ctx.author);
    // The derived `Moved` rows (#1766 D6/W-5): a habit re-homed OFF
    // this board whose row the fetched base document still carries
    // leaves a `Moved` fact row in the source section, so peers — old
    // readers included — learn the move. The base gate is the fetched
    // evidence (`base`; an `Absent`/rebuild base carries nothing and
    // derives nothing), and it bounds the derived set to O(habits ever
    // on this board). Union law gives each row LWW against any older
    // row for the key.
    overlay_habits.extend(moved_rows_for_flush(
        &base, ctx.habits, ctx.board, ctx.author,
    ));
    // The events cut-over (D-7 / Ruling D1's writer half): this build
    // never emits the legacy `habit-log` section — the overlay's
    // `habit_log` slot stays `None` (the legacy write builder is
    // deleted; the read-side shim's retirement is backlog #1571's
    // fleet-upgrade gate) and the event rows emit under
    // `habit-events`.
    let overlay_events = habit_events_for(
        &ctx.habits.events,
        &ctx.habits.habits,
        ctx.board,
        ctx.today,
        ctx.author,
    );
    // The break-rules section is board-level too (#588 D-7): live rows
    // of this board, plus the base-driven removal tombstones (the
    // `derive_rule_tombstones` shape with its truncated-view guard),
    // stamped with the same scoped stamp the time-entries derivation
    // uses. A deleted rule leaves no local row to emit from — hard
    // delete + base derivation, not the habit soft-delete model.
    let mut overlay_break_rules = break_rules_for(ctx.break_rules, ctx.board, ctx.author);
    for (key, tombstone) in derive_break_rule_tombstones(
        base.sections
            .break_rules
            .as_ref()
            .unwrap_or(&BTreeMap::new()),
        ctx.break_rules,
        entry_stamp.unwrap_or(ctx.read_at),
        ctx.author,
    ) {
        overlay_break_rules.insert(key, tombstone);
    }
    // The reserved board-level `break` dismissals entry (#588 D-10):
    // the local set's Break-ref rows for this board's rules, inserted
    // under the reserved key only when non-empty (the
    // `overlay_dismissals` gate's shape).
    let mut overlay_break_dismissals =
        break_dismissals_entry_for(ctx.dismissals, ctx.break_rules, ctx.board, ctx.author);
    if !overlay_break_dismissals.dismissals.is_empty() {
        overlay_dismissals.insert(
            BREAK_DISMISSALS_ENTRY_KEY.to_owned(),
            std::mem::take(&mut overlay_break_dismissals),
        );
    }
    let overlay = AppDataDocument {
        format: taskboard_domain::APPDATA_FORMAT,
        board: ctx.target,
        sections: AppDataSections {
            tasks: (!overlay_tasks.is_empty()).then_some(overlay_tasks),
            reminder_rules: (!overlay_rules.is_empty()).then_some(overlay_rules),
            dismissals: (!overlay_dismissals.is_empty()).then_some(overlay_dismissals),
            time_entries: (!overlay_time.is_empty()).then_some(overlay_time),
            habits: (!overlay_habits.is_empty()).then_some(overlay_habits),
            // The legacy slot stays None — never emitted since the
            // D-7 cut-over; the field survives until the shim's
            // retirement (backlog #1571).
            habit_log: None,
            habit_events: (!overlay_events.is_empty()).then_some(overlay_events),
            break_rules: (!overlay_break_rules.is_empty()).then_some(overlay_break_rules),
            habit_time_entries: (!overlay_habit_time.is_empty()).then_some(overlay_habit_time),
            unknown: BTreeMap::new(),
        },
        unknown: BTreeMap::new(),
    };
    let overlay = overlay_with_migration(ctx.target, ctx.migration, &overlay);

    // ---- union + GC chain --------------------------------------------
    let merged = union(&base, &overlay);
    let merged = lane_gc_scheduled(&merged, ctx.features.card_startdate);
    let merged = lane_gc_old_time_entries(&merged, ctx.read_at);
    // The habit-log wire GC beside the time-entries one (D-H14) —
    // kept after the D-7 cut-over: base documents from old peers
    // still carry legacy sections that must age out. Document-side
    // compaction only — the local database never drops.
    let merged = lane_gc_old_habit_log(&merged, ctx.today);
    // The habit-events wire GC beside it (D-8): the same daily step,
    // document-side compaction only.
    let merged = lane_gc_old_habit_events(&merged, ctx.today);
    // The habit-time-entries wire GC beside the others (#1305 D-6):
    // document-side compaction only — the local database never drops.
    let merged = lane_gc_old_habit_time_entries(&merged, ctx.read_at);
    let present_cards: BTreeSet<String> = ctx
        .snapshot
        .tasks
        .iter()
        .filter_map(|task| task.id.card.as_deck().map(|num| num.to_string()))
        .collect();
    let evicted = gc_evicted(&merged, &present_cards);
    let merged = prune_absent_cards(&merged, &present_cards);
    let bytes = serde_json::to_vec(&merged).expect(
        "owned serde data serializes infallibly; an empty body would be a corrupt overwrite",
    );
    let upload = AttachmentUpload {
        file_name: ANCHOR_ATTACHMENT_FILENAME.to_owned(),
        mime_type: ANCHOR_ATTACHMENT_MIME.to_owned(),
        content: bytes,
    };

    // ---- the upload ladder (per anchor_action) ------------------------
    let Some(ladder) = ladder_for(ctx.action) else {
        tracing::debug!(board = target_deck, verdict = "Idle", clause = "no ladder for action", action = ?ctx.action, "flush verdict");
        return FlushVerdict::Idle;
    };
    tracing::debug!(board = target_deck, action = ?ctx.action, ?ladder, "flush ladder resolved");
    let upload_result = match ladder {
        Ladder::Use(location) => upload_onto(&ctx, target_deck, &location, &upload, false).await,
        Ladder::RestoreThenReplace(location) => {
            // Restore-then-replace (never create-against-a-tombstone).
            match ctx
                .client
                .restore_attachment(
                    target_deck,
                    location
                        .stack
                        .as_deck()
                        .expect("deck-tagged: the ladder's snapshot is the gated Deck payload"),
                    location
                        .card
                        .as_deck()
                        .expect("deck-tagged: the ladder's snapshot is the gated Deck payload"),
                    location.attachment_id,
                )
                .await
            {
                Ok(_) => upload_onto(&ctx, target_deck, &location, &upload, false).await,
                Err(err) => Err(err),
            }
        }
        Ladder::Adopt(location) => upload_onto(&ctx, target_deck, &location, &upload, true).await,
        Ladder::Create => upload_with_create(&ctx, target_deck, &upload).await,
    };

    // ---- outcome assembly --------------------------------------------
    let resolved_members: Vec<taskboard_domain::OpId> = member_ops
        .iter()
        .filter_map(|entry| match entry.op {
            LocalOp::UpdateAppData(task_id) => {
                if ctx
                    .tasks
                    .get(&task_id)
                    .and_then(|task| task.remote)
                    .is_some_and(|binding| binding.board == ctx.target)
                    && ctx.tasks.get(&task_id).is_some_and(Task::is_live)
                {
                    Some(entry.op_id)
                } else {
                    None
                }
            }
            // The task-less flush trigger is board-carried: the upload
            // IS its resolution — no binding to check, no row to strand.
            LocalOp::FlushBoardAppData(_) => Some(entry.op_id),
            _ => None,
        })
        .collect();
    let verdict = match upload_result {
        Ok(Some(stamp)) => FlushVerdict::Applied {
            outcomes: resolved_members
                .iter()
                .map(|op| PushOutcome {
                    op: *op,
                    result: PushResult::Applied { echo: None },
                })
                .collect(),
            stamp,
            document: Box::new(merged),
            evicted,
        },
        Ok(None) => FlushVerdict::AppliedUncached {
            outcomes: resolved_members
                .iter()
                .map(|op| PushOutcome {
                    op: *op,
                    result: PushResult::Applied { echo: None },
                })
                .collect(),
            evicted,
        },
        Err(err) => {
            let classified = mapping::classify_push(
                &err,
                PushCtx {
                    existing: true,
                    delete: false,
                },
            );
            match classified {
                // Permanent 4xx: dead-letter the primary (D-S5's
                // completion clause); subsumed ops re-form next cycle.
                Some(PushResult::Rejected {
                    kind: SyncErrorKind::BadRequest,
                }) => match ctx.group {
                    Some(group) => FlushVerdict::DeadLettered {
                        primary: group.primary,
                    },
                    None => FlushVerdict::Idle,
                },
                Some(_) => {
                    // Other classified failures strand (retryable: auth,
                    // forbidden, server, rate limit…).
                    tracing::warn!(board = target_deck, %err, "sidecar flush rejected; ops stay queued");
                    FlushVerdict::Idle
                }
                None => {
                    tracing::warn!(board = target_deck, %err, "sidecar flush failed (transport); ops stay queued");
                    FlushVerdict::Idle
                }
            }
        }
    };
    tracing::debug!(board = target_deck, ?verdict, "flush verdict");
    verdict
}

#[derive(Debug, Clone, Copy)]
struct RemoteCardLocation {
    stack: taskboard_domain::RemoteStackId,
    card: taskboard_domain::RemoteCardId,
    attachment_id: u64,
}

/// The upload ladder (per `anchor_action`): which wire steps land the
/// assembled document.
#[derive(Debug, Clone, Copy)]
enum Ladder {
    /// Replace the live carrier's content.
    Use(RemoteCardLocation),
    /// Restore the tombstoned carrier, then replace.
    RestoreThenReplace(RemoteCardLocation),
    /// A first upload onto the unconfirmed title match.
    Adopt(RemoteCardLocation),
    /// The two-step create ladder.
    Create,
}

fn ladder_for(action: &AnchorAction) -> Option<Ladder> {
    match action {
        AnchorAction::Use(candidate) => {
            let location = RemoteCardLocation {
                stack: candidate.card.stack,
                card: candidate.card.card,
                attachment_id: candidate.attachment_id,
            };
            Some(if candidate.tombstoned {
                Ladder::RestoreThenReplace(location)
            } else {
                Ladder::Use(location)
            })
        }
        AnchorAction::Adopt(card_ref) => Some(Ladder::Adopt(RemoteCardLocation {
            stack: card_ref.stack,
            card: card_ref.card,
            attachment_id: 0,
        })),
        AnchorAction::Create => Some(Ladder::Create),
        AnchorAction::None => None,
    }
}

fn board_tables<'a>(ctx: &'a FlushCtx<'a>) -> EntityTables<'a> {
    EntityTables {
        tasks: ctx.tasks,
        stacks: ctx.stacks,
        labels: empty_labels(),
        boards: empty_boards(),
    }
}

fn empty_labels() -> &'static BTreeMap<taskboard_domain::LabelId, taskboard_domain::entities::Label>
{
    static EMPTY: std::sync::LazyLock<
        BTreeMap<taskboard_domain::LabelId, taskboard_domain::entities::Label>,
    > = std::sync::LazyLock::new(BTreeMap::new);
    &EMPTY
}

fn empty_boards() -> &'static BTreeMap<BoardId, taskboard_domain::Board> {
    static EMPTY: std::sync::LazyLock<BTreeMap<BoardId, taskboard_domain::Board>> =
        std::sync::LazyLock::new(BTreeMap::new);
    &EMPTY
}

/// One scoped task's app-data presence (the rebuild scope's filter).
fn task_has_app_data(
    task: &Task,
    rules: &BTreeMap<ReminderRuleId, ReminderRule>,
    features: DeckFeatures,
) -> bool {
    task.effort.is_some()
        || task.importance.is_some()
        || task.urgency.is_some()
        || (!features.card_startdate && task.scheduled.is_some())
        || task.recur.is_some() // recurrence has no native lane — always document content
        // The kind (issue #492) is total: value presence alone gates
        // it. A reset-to-standard write needs no gate term — its own
        // queued `UpdateAppData` op scopes the card unconditionally.
        // No clock term: a remote adoption stamps every field clock,
        // so an epoch compare would hold the gate for every synced
        // task forever (the tracking-only pin caught exactly that).
        || task.kind != taskboard_domain::entities::TaskKind::default()
        || rules.values().any(|rule| rule.task == task.id)
}

/// `Ok(Some(stamp))` on a decoded response, `Ok(None)` when the write
/// landed but the echo did not decode (the cache stays cold), `Err`
/// for the classification table.
async fn upload_onto(
    ctx: &FlushCtx<'_>,
    target_deck: u64,
    location: &RemoteCardLocation,
    upload: &AttachmentUpload,
    fresh_card: bool,
) -> Result<Option<AttachmentStamp>, DeckError> {
    let step = if fresh_card { "upload" } else { "replace" };
    // The ladder's locations derive from this cycle's Deck snapshot
    // (the run_flush gate proved the tag); a foreign payload here is
    // the typed expectation failure, never a mis-addressed endpoint.
    let stack_deck = location
        .stack
        .as_deck()
        .expect("deck-tagged: the ladder's snapshot is the gated Deck payload");
    let card_deck = location
        .card
        .as_deck()
        .expect("deck-tagged: the ladder's snapshot is the gated Deck payload");
    let attachment = if fresh_card {
        ctx.client
            .upload_attachment(target_deck, stack_deck, card_deck, upload)
            .await
    } else {
        ctx.client
            .update_attachment_content(target_deck, card_deck, location.attachment_id, upload)
            .await
    }
    .map_err(|err| {
        tracing::debug!(board = target_deck, step, %err, "flush ladder step failed");
        err
    })?;
    let stamp = attachment_stamp(&attachment);
    tracing::debug!(
        board = target_deck,
        step,
        stamped = stamp.is_some(),
        "flush ladder step landed"
    );
    Ok(stamp)
}

/// The Create ladder: `creation_target` (the first live stack at last
/// position) → the convention-titled card → the first upload. Actor-side
/// and lazy; the next pull adopts the carrier (R6).
async fn upload_with_create(
    ctx: &FlushCtx<'_>,
    target_deck: u64,
    upload: &AttachmentUpload,
) -> Result<Option<AttachmentStamp>, DeckError> {
    let Some((stack, order)) = anchor::creation_target(&ctx.snapshot.stacks, &ctx.snapshot.tasks)
    else {
        // No live stack: the flush strands this cycle (the actor never
        // auto-creates stacks); ops stay queued.
        tracing::warn!(
            board = target_deck,
            "sidecar flush stranded: no live stack for the anchor"
        );
        return Ok(None);
    };
    let created = ctx
        .client
        .create_card(
            target_deck,
            stack.as_deck().expect("deck-tagged: the snapshot is the Deck leg"),
            &crate::client::NewCard {
                title: taskboard_domain::ANCHOR_CARD_TITLE.to_owned(),
                order: Some(order),
                description: None,
                duedate: None,
                startdate: None,
                kind: None,
            },
        )
        .await
        .map_err(|err| {
            tracing::debug!(board = target_deck, step = "create_card", %err, "flush ladder step failed");
            err
        })?;
    tracing::debug!(
        board = target_deck,
        card = created.id,
        step = "create_card",
        "flush ladder step landed"
    );
    let attachment = ctx
        .client
        .upload_attachment(
            target_deck,
            stack
                .as_deck()
                .expect("deck-tagged: the snapshot is the Deck leg"),
            created.id,
            upload,
        )
        .await
        .map_err(|err| {
            tracing::debug!(board = target_deck, step = "upload", %err, "flush ladder step failed");
            err
        })?;
    let stamp = attachment_stamp(&attachment);
    tracing::debug!(
        board = target_deck,
        step = "upload",
        stamped = stamp.is_some(),
        "flush ladder step landed"
    );
    Ok(stamp)
}

fn attachment_stamp(attachment: &crate::model::Attachment) -> Option<AttachmentStamp> {
    let filesize = attachment
        .extended_data
        .as_ref()
        .map(|data| data.size)
        .or_else(|| attachment.data.as_ref().map(|data| data.size));
    filesize.map(|filesize| AttachmentStamp {
        last_modified: attachment.last_modified,
        filesize,
    })
}

/// The migration composition (D7): the fragment unions *under* the
/// local overlay — per-entry clock comparisons keep their existing
/// semantics, so local truth wins any collision of the same card key
/// and the migrated content fills only what local truth does not
/// already carry. An empty fragment is the identity (every existing
/// flush behaves byte-identically).
fn overlay_with_migration(
    target: RemoteBoardId,
    migration: &AppDataSections,
    local_overlay: &AppDataDocument,
) -> AppDataDocument {
    if migrate::is_empty(migration) {
        return local_overlay.clone();
    }
    let migration_doc = AppDataDocument {
        format: taskboard_domain::APPDATA_FORMAT,
        board: target,
        sections: migration.clone(),
        unknown: BTreeMap::new(),
    };
    union(&migration_doc, local_overlay)
}

/// The GC-eviction reservoir's feed (D11): the card-keyed entries the
/// snapshot-absence GC is about to drop — pre-prune keys minus
/// `present_cards`, over the three card-keyed sections only (the
/// board-level sections are never card-pruned and never migrate).
/// Private migration fuel: never uploaded, never folded.
fn gc_evicted(document: &AppDataDocument, present_cards: &BTreeSet<String>) -> AppDataSections {
    fn evicted_from<V: Clone>(
        map: &BTreeMap<String, V>,
        present: &BTreeSet<String>,
    ) -> BTreeMap<String, V> {
        map.iter()
            .filter(|(card, _)| !present.contains(card.as_str()))
            .map(|(card, entry)| (card.clone(), entry.clone()))
            .collect()
    }
    let mut evicted = AppDataSections::default();
    if let Some(tasks) = &document.sections.tasks {
        let dropped = evicted_from(tasks, present_cards);
        evicted.tasks = (!dropped.is_empty()).then_some(dropped);
    }
    if let Some(rules) = &document.sections.reminder_rules {
        let dropped = evicted_from(rules, present_cards);
        evicted.reminder_rules = (!dropped.is_empty()).then_some(dropped);
    }
    if let Some(dismissals) = &document.sections.dismissals {
        let dropped = evicted_from(dismissals, present_cards);
        evicted.dismissals = (!dropped.is_empty()).then_some(dropped);
    }
    evicted
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn ts(secs: i64) -> chrono::DateTime<chrono::Utc> {
        chrono::Utc.timestamp_opt(secs, 0).unwrap()
    }

    /// One live (or soft-deleted) bound task in one stack on `board`:
    /// the owned tables, so each test builds its own `EntityTables`.
    fn fixture(
        deleted: bool,
    ) -> (
        BTreeMap<TaskId, Task>,
        BTreeMap<taskboard_domain::StackId, Stack>,
        TaskId,
    ) {
        let board = BoardId::from(uuid::Uuid::from_u128(1));
        let stack_id = taskboard_domain::StackId::from(uuid::Uuid::from_u128(2));
        let id = TaskId::from(uuid::Uuid::from_u128(1));
        let t = Task {
            id,
            remote: Some(taskboard_domain::RemoteCardRef {
                board: RemoteBoardId::deck(77),
                stack: taskboard_domain::RemoteStackId::deck(7),
                card: taskboard_domain::RemoteCardId::deck(412),
            }),
            title: "task".to_owned(),
            description: String::new(),
            duedate: None,
            scheduled: None,
            done: None,
            stack: stack_id,
            order: 0,
            label_memberships: BTreeMap::new(),
            effort: None,
            importance: None,
            urgency: None,
            recur: None,
            kind: taskboard_domain::entities::TaskKind::Standard,
            archived: false,
            deleted,
            clocks: taskboard_domain::TaskClocks {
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
            authors: taskboard_domain::entities::TaskAuthors::default(),
            remote_seen: None,
            remote_baseline: None,
        };
        let stack = Stack {
            id: stack_id,
            remote: Some(taskboard_domain::RemoteStackRef {
                board: RemoteBoardId::deck(77),
                stack: taskboard_domain::RemoteStackId::deck(7),
            }),
            board,
            title: "stack".to_owned(),
            order: 0,
            archived: false,
            deleted: false,
            clocks: taskboard_domain::StackClocks {
                title: ts(1),
                order: ts(1),
                deleted: ts(1),
            },
            authors: taskboard_domain::entities::StackAuthors::default(),
            remote_seen: None,
        };
        (
            BTreeMap::from([(id, t)]),
            BTreeMap::from([(stack_id, stack)]),
            id,
        )
    }

    fn entry(
        id: u128,
        task: TaskId,
        start: chrono::DateTime<chrono::Utc>,
    ) -> (TimeEntryId, TimeEntry) {
        (
            TimeEntryId::from(uuid::Uuid::from_u128(id)),
            TimeEntry {
                id: TimeEntryId::from(uuid::Uuid::from_u128(id)),
                task,
                task_title: "task".to_owned(),
                start,
                end: None,
                created_at: start,
                updated_at: start,
                kind: taskboard_domain::tracking::TimeEntryKind::Work,
                by: None,
                start_stamp: None,
                end_stamp: None,
            },
        )
    }

    // ---- chunk 3 (#1766): the derived Moved rows (W-5) ---------------------

    /// A habit re-homed OFF board 1 onto board 2 with a real placement
    /// stamp (the move leg's stored shape).
    fn moved_habit(raw: u128, to: u128, stamp: i64) -> taskboard_domain::Habit {
        taskboard_domain::Habit {
            id: taskboard_domain::ids::HabitId::from(uuid::Uuid::from_u128(raw)),
            board: BoardId::from(uuid::Uuid::from_u128(to)),
            title: "water".to_owned(),
            description: String::new(),
            target: taskboard_domain::HabitTarget::PerDay(
                taskboard_domain::NonZeroCount::new(3).unwrap(),
            ),
            order: 0,
            anchor_time: None,
            anchor_day: None,
            scheduled_days: None,
            reminder: None,
            clocks: taskboard_domain::HabitClocks::all(ts(stamp)),
            continued_from: None,
            deleted: false,
            by: None,

            paused_until: None,
            pause_span: None,
        }
    }

    fn empty_base() -> AppDataDocument {
        AppDataDocument {
            format: taskboard_domain::APPDATA_FORMAT,
            board: RemoteBoardId::deck(77),
            sections: AppDataSections::default(),
            unknown: BTreeMap::new(),
        }
    }

    #[test]
    fn source_section_emits_moved_for_base_resident_moved_habit() {
        let habit = moved_habit(0x42, 2, 10_000_000);
        let habits = taskboard_domain::HabitState {
            habits: [(habit.id, habit.clone())].into_iter().collect(),
            ..taskboard_domain::HabitState::default()
        };
        let key = habit.id.as_uuid().to_string();
        // The fetched base still carries an older row for the habit in
        // the source section (the previous flush's derivation): the
        // gate passes and the newer fact derives.
        let base = AppDataDocument {
            sections: AppDataSections {
                habits: Some(
                    [(
                        key.clone(),
                        taskboard_domain::appdata::HabitRecord::Moved {
                            to: BoardId::from(uuid::Uuid::from_u128(2)),
                            clock: ts(9_999_999),
                            by: None,
                        },
                    )]
                    .into_iter()
                    .collect(),
                ),
                ..AppDataSections::default()
            },
            ..empty_base()
        };
        let rows = moved_rows_for_flush(
            &base,
            &habits,
            BoardId::from(uuid::Uuid::from_u128(1)),
            None,
        );
        let taskboard_domain::appdata::HabitRecord::Moved { to, clock, by } = &rows[&key] else {
            panic!("the source section derives the move fact");
        };
        assert_eq!(to.as_uuid(), uuid::Uuid::from_u128(2));
        assert_eq!(*clock, ts(10_000_000));
        assert_eq!(*by, None);
    }

    #[test]
    fn no_moved_emitted_without_base_row() {
        let habit = moved_habit(0x42, 2, 10_000_000);
        let habits = taskboard_domain::HabitState {
            habits: [(habit.id, habit.clone())].into_iter().collect(),
            ..taskboard_domain::HabitState::default()
        };
        let board = BoardId::from(uuid::Uuid::from_u128(1));
        // The D6 bound, absent-base leg: a rebuild base carries no
        // habits section, so nothing derives.
        let absent = empty_base();
        assert!(moved_rows_for_flush(&absent, &habits, board, None).is_empty());
        // The residency leg: a base whose source section never carried
        // this habit derives nothing (a device that never saw the
        // habit here learns the move from the target board's row).
        let stranger = AppDataDocument {
            sections: AppDataSections {
                habits: Some(
                    [(
                        "stranger".to_owned(),
                        taskboard_domain::appdata::HabitRecord::Tombstone {
                            clock: ts(1),
                            by: None,
                        },
                    )]
                    .into_iter()
                    .collect(),
                ),
                ..AppDataSections::default()
            },
            ..empty_base()
        };
        assert!(moved_rows_for_flush(&stranger, &habits, board, None).is_empty());
    }

    #[test]
    fn a_tracking_only_board_fires_the_tracking_clause() {
        let (tasks, stacks, task_id) = fixture(false);
        let tables = EntityTables {
            tasks: &tasks,
            stacks: &stacks,
            labels: empty_labels(),
            boards: empty_boards(),
        };
        let board = BoardId::from(uuid::Uuid::from_u128(1));
        let now = ts(10_000_000);
        let today = chrono::NaiveDate::from_ymd_opt(2026, 10, 28).unwrap();
        let habit_empty = taskboard_domain::HabitState::default();
        // No entries: a task with no app-data has no flush work.
        let empty: BTreeMap<TimeEntryId, TimeEntry> = BTreeMap::new();
        assert!(!has_flush_work(
            None,
            &AppDataSections::default(),
            &AppDataEvidence::Absent,
            tables,
            &BTreeMap::new(),
            &empty,
            &habit_empty,
            &BTreeMap::new(),
            today,
            now,
            board,
            false
        ));
        // One in-window bound entry: the tracking clause fires alone.
        let entries = BTreeMap::from([entry(1, task_id, ts(9_000_000))]);
        assert!(has_flush_work(
            None,
            &AppDataSections::default(),
            &AppDataEvidence::Absent,
            tables,
            &BTreeMap::new(),
            &entries,
            &habit_empty,
            &BTreeMap::new(),
            today,
            now,
            board,
            false
        ));
        // An aged entry is not work (the gate agrees with the window).
        let aged_start = now
            - chrono::TimeDelta::try_days(taskboard_domain::TRACKING_SYNC_RETENTION_DAYS).unwrap()
            - chrono::TimeDelta::try_seconds(1).unwrap();
        let aged = BTreeMap::from([entry(2, task_id, aged_start)]);
        assert!(!has_flush_work(
            None,
            &AppDataSections::default(),
            &AppDataEvidence::Absent,
            tables,
            &BTreeMap::new(),
            &aged,
            &habit_empty,
            &BTreeMap::new(),
            today,
            now,
            board,
            false
        ));
    }

    // T9: a non-empty migration fragment is flush work on its own —
    // no queued group and no rebuild trigger needed; an empty fragment
    // changes nothing (every pin above passes with the default arg).
    #[test]
    fn a_nonempty_migration_fragment_is_flush_work_without_ops_or_rebuild() {
        let empty_tasks: BTreeMap<TaskId, Task> = BTreeMap::new();
        let empty_stacks: BTreeMap<taskboard_domain::StackId, Stack> = BTreeMap::new();
        let tables = EntityTables {
            tasks: &empty_tasks,
            stacks: &empty_stacks,
            labels: empty_labels(),
            boards: empty_boards(),
        };
        let board = BoardId::from(uuid::Uuid::from_u128(1));
        let now = ts(10_000_000);
        let today = chrono::NaiveDate::from_ymd_opt(2026, 10, 28).unwrap();
        let habit_empty = taskboard_domain::HabitState::default();
        let empty = AppDataSections::default();
        // Without a fragment, the idle shape stays idle (Document
        // evidence, no group, no local app-data).
        assert!(!has_flush_work(
            None,
            &empty,
            &AppDataEvidence::Document(Box::new(taskboard_domain::AppDataDocument {
                format: taskboard_domain::APPDATA_FORMAT,
                board: RemoteBoardId::deck(1),
                sections: AppDataSections::default(),
                unknown: BTreeMap::new(),
            })),
            tables,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &habit_empty,
            &BTreeMap::new(),
            today,
            now,
            board,
            false
        ));
        // The fragment alone wakes the gate.
        let fragment = AppDataSections {
            tasks: Some(BTreeMap::from([(
                "500".to_owned(),
                taskboard_domain::TaskEntry::default(),
            )])),
            ..AppDataSections::default()
        };
        assert!(has_flush_work(
            None,
            &fragment,
            &AppDataEvidence::Document(Box::new(taskboard_domain::AppDataDocument {
                format: taskboard_domain::APPDATA_FORMAT,
                board: RemoteBoardId::deck(1),
                sections: AppDataSections::default(),
                unknown: BTreeMap::new(),
            })),
            tables,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &habit_empty,
            &BTreeMap::new(),
            today,
            now,
            board,
            false
        ));
    }

    // T10: the D7 composition — the local overlay wins the card slot
    // over migrated content; the migrated content fills only what local
    // truth does not already carry.
    #[test]
    fn local_overlay_wins_the_card_slot_over_migrated_content() {
        let target = RemoteBoardId::deck(43);
        let mut migrated_entry = taskboard_domain::TaskEntry::default();
        migrated_entry.fields.insert(
            "effort".to_owned(),
            taskboard_domain::TaskFieldWrite {
                value: taskboard_domain::appdata::ModeledValue::Effort(Some(
                    taskboard_domain::entities::Effort::new(100),
                )),
                clock: ts(500),
                by: None,
            },
        );
        let migration = AppDataSections {
            tasks: Some(BTreeMap::from([("500".to_owned(), migrated_entry.clone())])),
            ..AppDataSections::default()
        };
        let mut local_entry = taskboard_domain::TaskEntry::default();
        local_entry.fields.insert(
            "effort".to_owned(),
            taskboard_domain::TaskFieldWrite {
                value: taskboard_domain::appdata::ModeledValue::Effort(Some(
                    taskboard_domain::entities::Effort::new(900),
                )),
                // Equal clocks: the tie resolves to the overlay side —
                // the local truth (the move-back shape).
                clock: ts(500),
                by: None,
            },
        );
        let local_overlay = AppDataDocument {
            format: taskboard_domain::APPDATA_FORMAT,
            board: target,
            sections: AppDataSections {
                tasks: Some(BTreeMap::from([("500".to_owned(), local_entry)])),
                ..AppDataSections::default()
            },
            unknown: BTreeMap::new(),
        };
        let composed = overlay_with_migration(target, &migration, &local_overlay);
        // Equal-clock resolution belongs to the overlay side at the
        // inner union — the local entry, whatever its clock.
        let composed_entry = &composed.sections.tasks.as_ref().unwrap()["500"];
        assert_eq!(
            composed_entry.fields["effort"].value,
            taskboard_domain::appdata::ModeledValue::Effort(Some(
                taskboard_domain::entities::Effort::new(900)
            )),
            "local truth wins the card slot"
        );
        // Per-field LWW keeps its existing semantics: a strictly newer
        // migrated field displaces older local truth.
        let mut newer_migrated = taskboard_domain::TaskEntry::default();
        newer_migrated.fields.insert(
            "effort".to_owned(),
            taskboard_domain::TaskFieldWrite {
                value: taskboard_domain::appdata::ModeledValue::Effort(Some(
                    taskboard_domain::entities::Effort::new(100),
                )),
                clock: ts(600),
                by: None,
            },
        );
        let newer = AppDataSections {
            tasks: Some(BTreeMap::from([("500".to_owned(), newer_migrated)])),
            ..AppDataSections::default()
        };
        let composed = overlay_with_migration(target, &newer, &local_overlay);
        assert_eq!(
            composed.sections.tasks.as_ref().unwrap()["500"].fields["effort"].value,
            taskboard_domain::appdata::ModeledValue::Effort(Some(
                taskboard_domain::entities::Effort::new(100)
            )),
            "a strictly newer migrated write wins its field"
        );
        // A card the local overlay does not carry rides the migration.
        let mut other_entry = taskboard_domain::TaskEntry::default();
        other_entry.fields.insert(
            "urgency".to_owned(),
            taskboard_domain::TaskFieldWrite {
                value: taskboard_domain::appdata::ModeledValue::Urgency(None),
                clock: ts(300),
                by: None,
            },
        );
        let wider = AppDataSections {
            tasks: Some(BTreeMap::from([
                ("500".to_owned(), migrated_entry),
                ("501".to_owned(), other_entry),
            ])),
            ..AppDataSections::default()
        };
        let composed = overlay_with_migration(target, &wider, &local_overlay);
        let tasks = composed.sections.tasks.as_ref().unwrap();
        assert_eq!(
            tasks["501"].fields["urgency"].value,
            taskboard_domain::appdata::ModeledValue::Urgency(None),
            "the migrated card the local truth lacks rides along"
        );
        // An empty fragment is the identity.
        let composed = overlay_with_migration(target, &AppDataSections::default(), &local_overlay);
        assert_eq!(composed, local_overlay);
    }

    // T11: the Applied verdict's reservoir feed — pre-prune keys minus
    // present cards, tombstones included, present cards never evicted,
    // board-level sections never reported.
    #[test]
    fn the_gc_evicted_entries_are_pre_prune_keys_minus_present_cards() {
        let present: BTreeSet<String> = ["500"].iter().map(|card| (*card).to_owned()).collect();
        let mut moved = taskboard_domain::TaskEntry::default();
        moved.fields.insert(
            "effort".to_owned(),
            taskboard_domain::TaskFieldWrite {
                value: taskboard_domain::appdata::ModeledValue::Effort(Some(
                    taskboard_domain::entities::Effort::new(900),
                )),
                clock: ts(500),
                by: None,
            },
        );
        let mut staying = taskboard_domain::TaskEntry::default();
        staying.fields.insert(
            "effort".to_owned(),
            taskboard_domain::TaskFieldWrite {
                value: taskboard_domain::appdata::ModeledValue::Effort(Some(
                    taskboard_domain::entities::Effort::new(1),
                )),
                clock: ts(500),
                by: None,
            },
        );
        let mut moved_rules = taskboard_domain::RulesEntry::default();
        moved_rules.rules.insert(
            "00000000-0000-0000-0000-00000000000a".to_owned(),
            taskboard_domain::RuleEntry::Tombstone {
                clock: ts(600),
                by: None,
            },
        );
        let document = AppDataDocument {
            format: taskboard_domain::APPDATA_FORMAT,
            board: RemoteBoardId::deck(42),
            sections: AppDataSections {
                tasks: Some(BTreeMap::from([
                    ("500".to_owned(), moved),
                    ("501".to_owned(), staying),
                ])),
                reminder_rules: Some(BTreeMap::from([("501".to_owned(), moved_rules)])),
                dismissals: None,
                time_entries: Some(BTreeMap::from([(
                    "00000000-0000-0000-0000-0000000000ff".to_owned(),
                    taskboard_domain::TimeEntryRecord::Verbatim(serde_json::json!({})),
                )])),
                ..AppDataSections::default()
            },
            unknown: BTreeMap::new(),
        };
        let evicted = gc_evicted(&document, &present);
        let tasks = evicted.tasks.as_ref().unwrap();
        assert_eq!(tasks.len(), 1, "only the absent card's entry is evicted");
        assert!(
            tasks.contains_key("501"),
            "the card the snapshot lists is never evicted"
        );
        let rules = evicted.reminder_rules.as_ref().unwrap();
        assert!(
            matches!(
                rules["501"].rules["00000000-0000-0000-0000-00000000000a"],
                taskboard_domain::RuleEntry::Tombstone { .. }
            ),
            "tombstones ride the reservoir"
        );
        assert!(
            evicted.time_entries.is_none()
                && evicted.habits.is_none()
                && evicted.habit_log.is_none()
                && evicted.habit_events.is_none(),
            "board-level sections are never card-pruned and never reported"
        );
        // A document whose cards are all present feeds nothing.
        let only_present = AppDataDocument {
            sections: AppDataSections {
                tasks: Some(BTreeMap::from([(
                    "500".to_owned(),
                    taskboard_domain::TaskEntry::default(),
                )])),
                ..AppDataSections::default()
            },
            ..document.clone()
        };
        assert!(migrate::is_empty(&gc_evicted(&only_present, &present)));
    }

    /// A recurrence rule is document content (no native Deck lane): a
    /// board whose only app-data is a task's recur rule fires the lazy
    /// gate, so the overlay row — which `task_entry_for` emits with the
    /// rule under its clock — actually reaches the wire.
    #[test]
    fn a_recur_only_board_fires_the_appdata_clause() {
        let (mut tasks, stacks, task_id) = fixture(false);
        tasks.get_mut(&task_id).unwrap().recur = Some(taskboard_domain::recur::RecurRule {
            series: taskboard_domain::ids::SeriesId::from_uuid(uuid::Uuid::from_u128(7)),
            anchor: chrono::NaiveDate::from_ymd_opt(2026, 3, 1).unwrap(),
            pattern: taskboard_domain::recur::RecurPattern::Daily {
                every: taskboard_domain::recur::EveryDays::new(1).unwrap(),
            },
            bound: taskboard_domain::recur::RecurBound::None,
            continued_from: None,
            paused_until: None,
            pause_span: None,
        });
        let tables = EntityTables {
            tasks: &tasks,
            stacks: &stacks,
            labels: empty_labels(),
            boards: empty_boards(),
        };
        let board = BoardId::from(uuid::Uuid::from_u128(1));
        let today = chrono::NaiveDate::from_ymd_opt(2026, 10, 28).unwrap();
        let habit_empty = taskboard_domain::HabitState::default();
        let empty: BTreeMap<TimeEntryId, TimeEntry> = BTreeMap::new();
        assert!(
            has_flush_work(
                None,
                &AppDataSections::default(),
                &AppDataEvidence::Absent,
                tables,
                &BTreeMap::new(),
                &empty,
                &habit_empty,
                &BTreeMap::new(),
                today,
                ts(10_000_000),
                board,
                false
            ),
            "the recur-only board grows its anchor"
        );
        assert!(
            task_has_app_data(
                &tasks[&task_id],
                &BTreeMap::new(),
                taskboard_domain::capabilities::DeckFeatures::CONSERVATIVE
            ),
            "the rebuild scope picks the recur-bearing task"
        );
    }

    /// The task kind (issue #492) is total: value presence cannot
    /// discriminate it, so the gate rides the kind clock — a task whose
    /// only app content is the kind write (tracker-marked, or a reset
    /// to standard under a non-epoch clock) fires both the lazy board
    /// gate and the rebuild scope, so `task_entry_for`'s always-emitted
    /// kind row actually reaches the wire.
    #[test]
    fn a_kind_only_tracker_task_holds_the_flush_gate() {
        let (mut tasks, stacks, task_id) = fixture(false);
        tasks.get_mut(&task_id).unwrap().kind = taskboard_domain::entities::TaskKind::Tracker;
        tasks.get_mut(&task_id).unwrap().clocks.kind = ts(500);
        let tables = EntityTables {
            tasks: &tasks,
            stacks: &stacks,
            labels: empty_labels(),
            boards: empty_boards(),
        };
        let board = BoardId::from(uuid::Uuid::from_u128(1));
        let today = chrono::NaiveDate::from_ymd_opt(2026, 10, 28).unwrap();
        let habit_empty = taskboard_domain::HabitState::default();
        let empty: BTreeMap<TimeEntryId, TimeEntry> = BTreeMap::new();
        assert!(
            has_flush_work(
                None,
                &AppDataSections::default(),
                &AppDataEvidence::Absent,
                tables,
                &BTreeMap::new(),
                &empty,
                &habit_empty,
                &BTreeMap::new(),
                today,
                ts(10_000_000),
                board,
                false
            ),
            "the kind-only board grows its anchor"
        );
        assert!(
            task_has_app_data(
                &tasks[&task_id],
                &BTreeMap::new(),
                taskboard_domain::capabilities::DeckFeatures::CONSERVATIVE
            ),
            "the rebuild scope picks the kind-bearing task"
        );
    }

    /// The overlay carries the kind write, and the union with a
    /// pre-kind base keeps both facts (the base's other fields survive;
    /// the kind row rides the newer clock).
    #[test]
    fn the_overlay_carries_the_kind_write_through_the_union() {
        let (mut tasks, _stacks, task_id) = fixture(false);
        let task = tasks.get_mut(&task_id).unwrap();
        task.kind = taskboard_domain::entities::TaskKind::Tracker;
        task.clocks.kind = ts(500);
        let overlay = task_entry_for(task, false);
        let kind_row = overlay.fields.get("kind").expect("the kind row emits");
        assert!(
            matches!(
                kind_row.value,
                taskboard_domain::appdata::ModeledValue::Kind(Some(
                    taskboard_domain::entities::TaskKind::Tracker
                ))
            ),
            "the typed kind rides the envelope"
        );
        // A pre-kind base (no `kind` key at all) unions losslessly: the
        // base's effort stands, the kind row enters.
        let base = taskboard_domain::appdata::AppDataDocument {
            format: taskboard_domain::appdata::APPDATA_FORMAT,
            board: RemoteBoardId::deck(77),
            sections: taskboard_domain::appdata::AppDataSections {
                tasks: Some(BTreeMap::from([(
                    "412".to_owned(),
                    taskboard_domain::appdata::TaskEntry {
                        fields: BTreeMap::from([(
                            "effort".to_owned(),
                            taskboard_domain::appdata::TaskFieldWrite {
                                value: taskboard_domain::appdata::ModeledValue::Effort(Some(
                                    taskboard_domain::entities::Effort::new(60),
                                )),
                                clock: ts(100),
                                by: None,
                            },
                        )]),
                        unmodeled: BTreeMap::new(),
                    },
                )])),
                ..Default::default()
            },
            unknown: BTreeMap::new(),
        };
        let overlay_doc = taskboard_domain::appdata::AppDataDocument {
            format: taskboard_domain::appdata::APPDATA_FORMAT,
            board: RemoteBoardId::deck(77),
            sections: taskboard_domain::appdata::AppDataSections {
                tasks: Some(BTreeMap::from([("412".to_owned(), overlay)])),
                ..Default::default()
            },
            unknown: BTreeMap::new(),
        };
        let merged = union(&base, &overlay_doc);
        let card = &merged.sections.tasks.as_ref().expect("tasks section")["412"];
        assert!(
            matches!(
                card.fields["effort"].value,
                taskboard_domain::appdata::ModeledValue::Effort(Some(_))
            ),
            "the base's other facts survive"
        );
        assert!(
            matches!(
                card.fields["kind"].value,
                taskboard_domain::appdata::ModeledValue::Kind(Some(
                    taskboard_domain::entities::TaskKind::Tracker
                ))
            ),
            "the kind write keeps its fact"
        );
    }
}

#[allow(clippy::too_many_lines)] // one ladder per clause; splitting hides the gate's shape
#[cfg(test)]
mod habit_gate_tests {
    use super::*;
    use chrono::TimeZone;
    use taskboard_domain::{Habit, HabitClocks, HabitTarget, NonZeroCount};

    fn ts(secs: i64) -> chrono::DateTime<chrono::Utc> {
        chrono::Utc.timestamp_opt(secs, 0).unwrap()
    }

    #[test]
    fn a_habit_only_board_fires_the_habit_clauses() {
        let empty_tasks: BTreeMap<TaskId, Task> = BTreeMap::new();
        let empty_stacks: BTreeMap<taskboard_domain::StackId, Stack> = BTreeMap::new();
        let tables = EntityTables {
            tasks: &empty_tasks,
            stacks: &empty_stacks,
            labels: empty_labels(),
            boards: empty_boards(),
        };
        let board = BoardId::from(uuid::Uuid::from_u128(1));
        let foreign = BoardId::from(uuid::Uuid::from_u128(2));
        let now = ts(1_700_000_000);
        let today = chrono::NaiveDate::from_ymd_opt(2023, 11, 14).unwrap();
        let habit = |board: BoardId, deleted: bool| Habit {
            id: taskboard_domain::ids::HabitId::from(uuid::Uuid::from_u128(10)),
            board,
            title: "water".into(),
            description: String::new(),
            target: HabitTarget::PerDay(NonZeroCount::new(3).unwrap()),
            order: 0,
            anchor_time: None,
            anchor_day: None,
            scheduled_days: None,
            reminder: None,
            clocks: HabitClocks::all(now),
            continued_from: None,
            deleted,
            by: None,

            paused_until: None,
            pause_span: None,
        };
        let mut habits = HabitState::default();
        habits
            .habits
            .insert(habit(board, false).id, habit(board, false));
        // A live definition of this board grows the anchor alone.
        assert!(has_flush_work(
            None,
            &AppDataSections::default(),
            &AppDataEvidence::Absent,
            tables,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &habits,
            &BTreeMap::new(),
            today,
            now,
            board,
            false
        ));
        // A foreign-board habit never does.
        let mut foreign_habits = HabitState::default();
        let f = habit(foreign, false);
        foreign_habits.habits.insert(f.id, f);
        assert!(!has_flush_work(
            None,
            &AppDataSections::default(),
            &AppDataEvidence::Absent,
            tables,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &foreign_habits,
            &BTreeMap::new(),
            today,
            now,
            board,
            false
        ));
        // An aged event alone does not hold the anchor up (the D-7
        // cut-over: the gate reads the events lane now).
        let aged_date = today
            .checked_sub_days(chrono::Days::new(
                taskboard_domain::HABIT_EVENT_SYNC_RETENTION_DAYS as u64 + 1,
            ))
            .unwrap();
        let mut aged_only = HabitState::default();
        let dead = habit(board, true);
        let dead_id = dead.id;
        aged_only.habits.insert(dead.id, dead);
        aged_only.events.insert(
            taskboard_domain::habit_event::HabitEventId::from(uuid::Uuid::from_u128(0xE1)),
            taskboard_domain::habit_event::HabitEvent {
                id: taskboard_domain::habit_event::HabitEventId::from(uuid::Uuid::from_u128(0xE1)),
                habit: dead_id,
                kind: taskboard_domain::habit_event::HabitEventKind::Completion,
                at: aged_date.and_time(chrono::NaiveTime::MIN).and_utc(),
                by: None,
                deleted: None,
            },
        );
        assert!(!has_flush_work(
            None,
            &AppDataSections::default(),
            &AppDataEvidence::Absent,
            tables,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &aged_only,
            &BTreeMap::new(),
            today,
            now,
            board,
            false
        ));
        // An in-window event does.
        let mut fresh_log = aged_only.clone();
        fresh_log.events.insert(
            taskboard_domain::habit_event::HabitEventId::from(uuid::Uuid::from_u128(0xE2)),
            taskboard_domain::habit_event::HabitEvent {
                id: taskboard_domain::habit_event::HabitEventId::from(uuid::Uuid::from_u128(0xE2)),
                habit: dead_id,
                kind: taskboard_domain::habit_event::HabitEventKind::Completion,
                at: today.and_time(chrono::NaiveTime::MIN).and_utc(),
                by: None,
                deleted: None,
            },
        );
        assert!(has_flush_work(
            None,
            &AppDataSections::default(),
            &AppDataEvidence::Absent,
            tables,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &fresh_log,
            &BTreeMap::new(),
            today,
            now,
            board,
            false
        ));
    }

    #[test]
    fn a_habit_time_only_board_fires_the_habit_time_clause() {
        let empty_tasks: BTreeMap<TaskId, Task> = BTreeMap::new();
        let empty_stacks: BTreeMap<taskboard_domain::StackId, Stack> = BTreeMap::new();
        let tables = EntityTables {
            tasks: &empty_tasks,
            stacks: &empty_stacks,
            labels: empty_labels(),
            boards: empty_boards(),
        };
        let board = BoardId::from(uuid::Uuid::from_u128(1));
        let now = ts(1_700_000_000);
        let today = chrono::NaiveDate::from_ymd_opt(2023, 11, 14).unwrap();
        let habit = |raw: u128, title: &str| taskboard_domain::Habit {
            id: taskboard_domain::ids::HabitId::from(uuid::Uuid::from_u128(raw)),
            board,
            title: title.to_owned(),
            description: String::new(),
            target: taskboard_domain::HabitTarget::PerDay(
                taskboard_domain::NonZeroCount::new(3).unwrap(),
            ),
            order: 0,
            anchor_time: None,
            anchor_day: None,
            scheduled_days: None,
            reminder: None,
            clocks: taskboard_domain::HabitClocks::all(now),
            continued_from: None,
            deleted: true,
            by: None,
            paused_until: None,
            pause_span: None,
        };
        // A tombstoned definition with NO other sidecar content and one
        // in-window time entry: the habit-time clause fires alone
        // (history outlives the tombstone, D-4).
        let h = habit(10, "water");
        let entry = taskboard_domain::habit_time::HabitTimeEntry {
            id: taskboard_domain::ids::HabitTimeEntryId::from(uuid::Uuid::from_u128(20)),
            habit: h.id,
            habit_title: "water".into(),
            start: ts(1_699_000_000),
            end: Some(ts(1_699_000_600)),
            created_at: ts(1_699_000_000),
            updated_at: ts(1_699_000_600),
            by: None,
            start_stamp: None,
            end_stamp: None,
        };
        let mut habits = taskboard_domain::HabitState::default();
        habits.habits.insert(h.id, h);
        habits.time_log.insert(entry.id, entry);
        assert!(has_flush_work(
            None,
            &AppDataSections::default(),
            &AppDataEvidence::Absent,
            tables,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &habits,
            &BTreeMap::new(),
            today,
            now,
            board,
            false
        ));
        // An aged entry does not hold the anchor up (the window agrees
        // with the gate).
        let dead = habit(11, "stale");
        let aged_start = now
            - chrono::TimeDelta::try_days(taskboard_domain::TRACKING_SYNC_RETENTION_DAYS).unwrap()
            - chrono::TimeDelta::try_seconds(1).unwrap();
        let aged = taskboard_domain::habit_time::HabitTimeEntry {
            id: taskboard_domain::ids::HabitTimeEntryId::from(uuid::Uuid::from_u128(21)),
            habit: dead.id,
            habit_title: "stale".into(),
            start: aged_start,
            end: Some(aged_start + chrono::TimeDelta::try_seconds(60).unwrap()),
            created_at: aged_start,
            updated_at: aged_start,
            by: None,
            start_stamp: None,
            end_stamp: None,
        };
        let mut aged_only = taskboard_domain::HabitState::default();
        aged_only.habits.insert(dead.id, dead);
        aged_only.time_log.insert(aged.id, aged);
        assert!(!has_flush_work(
            None,
            &AppDataSections::default(),
            &AppDataEvidence::Absent,
            tables,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &aged_only,
            &BTreeMap::new(),
            today,
            now,
            board,
            false
        ));
    }
}
