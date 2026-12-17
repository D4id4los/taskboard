// SPDX-License-Identifier: MIT OR Apache-2.0
//! The sync conflict policy's per-entity algebra (ADR 0004, rules R1-R9):
//! pure, total, clock-free functions adopting, merging, and finalizing
//! each entity kind against remote observations and push echoes.
//!
//! Normative rules:
//!
//! - **Per-field LWW**: a remote field value wins iff
//!   `remote.last_modified > field_clock` (strictly); ties keep local.
//! - **Deletion**: boards/stacks/labels carry a real remote `deleted_at`
//!   and LWW against the local tombstone clock. Cards have no remote
//!   delete timestamp, so an observed remote absence always wins
//!   (delete-wins fallback, R3).
//! - **Labels** are per-membership OR-set state (ADR 0004's 2026-10-28
//!   amendment, #129): adds survive concurrently, a removal wins only
//!   when strictly newer, removals are remembered (no-flap), and entity
//!   death dominates. **Position** (`stack` + `order`) is one composite
//!   field.
//! - **Push echoes** are adopted unconditionally (the server normalizes
//!   what we just wrote) with clocks advanced to
//!   `max(local, echo.last_modified)`.
//!
//! The fixed-order composition of these primitives is [`pipeline`]'s
//! `apply_sync_report`, which the state engine runs once per
//! `SyncReport::Completed`. All comparisons are cross-machine wall clock;
//! see ADR 0004's skew disclaimer. Tests use logical times and are
//! skew-free by construction.
//!
//! Unmapped-remote-stack strategy (the single rule every path follows):
//! no code path ever fabricates a stack binding. A remote card whose
//! stack has no local binding keeps its whole local position as a unit
//! ([`merge_task`], [`adopt_task_after_push`]) or is not adopted at all
//! ([`adopt_remote_task`] returns `None` — the pipeline defers it to the
//! next cycle, when its stack exists).
//!
//! These primitives are the public API of the sync conflict policy: the
//! state engine may call them directly (e.g. when executing single
//! commands); only `utc_min` and `remote_wins` stay internal.
//!
//! # Logging contract
//!
//! `trace` events carry entry identities (local id, remote ref, compared
//! timestamps, and the title — the only user content, and only there);
//! `debug` events carry rule verdicts as typed facts (rule tags, outcome
//! discriminants, booleans, ids, timestamps — never prose). Unchanged-
//! remote fast paths are silent by design. Tests never assert this text
//! (AGENTS §5); the events are behavior-neutral by construction. The
//! rule-tag vocabulary — every rule's tag and emission shape, including
//! R2's deliberate silence and the R7/R8 ride-along — is documented at
//! the rule-tag consts block below.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, Utc};

use crate::entities::{Board, Label, MembershipState, RemoteTaskBaseline, Stack, Task};
use crate::ids::{
    LabelId, ReminderRuleId, RemoteBoardId, RemoteCardRef, RemoteLabelId, RemoteStackId, StackId,
    TaskId,
};
use crate::outbox::OpId;
use crate::reminders::ReminderRule;
use crate::remote::{
    RemoteBoard, RemoteIndex, RemoteLabel, RemoteStack, RemoteTask, resolve_label,
};

/// Rule tags for the conflict-policy `tracing` events: single
/// definitions, because tests are forbidden from asserting log text.
///
/// The tag vocabulary, rule by rule (the mapping the events above rely
/// on):
///
/// - **R1** (adoption): a remote entity with no local row is adopted
///   (`adopt_*`, or deferred when its stack has no local binding).
/// - **R2 — the quiet rule**: a local-only (never-pushed) entity is
///   untouched by the merge; no code path emits a verdict event for it
///   (it manifests as the pipeline skipping the merge for unbound
///   rows). No const, by design — a rule with no emission site gets no
///   tag.
/// - **R3** (delete-wins): an observed remote absence tombstones the
///   local row (cards) or LWW-resolves against the local tombstone
///   clock (boards/stacks/labels).
/// - **R4** (per-field LWW) is the *task*-scoped per-field umbrella:
///   one debug event per merged task carries every field verdict as
///   typed booleans. It is also the ride-along for two rules without
///   dedicated events: **R7** (label sets) manifests as
///   `labels_remote_adds`/`labels_remote_removes` and **R8** (composite
///   position) as `position_remote_wins` on that same event.
/// - **R5** (resurrection): a remote edit of a locally deleted task.
/// - **R6** (pull-side entity merge): bound stack/board merges log
///   here, with their own per-field verdict booleans.
/// - **R9** (push echo): server echoes of our own writes are adopted
///   unconditionally.
/// - **`R-dup`** (#150) and **`R-recur-dup`** (§3.6): the crash-window
///   duplicate reconcile and the series-twin collapse — traced, never
///   broadcast; `R-recur-dup` is emitted by [`crate::pipeline`].
pub(crate) const RULE_R1: &str = "R1";
pub(crate) const RULE_R3: &str = "R3";
pub(crate) const RULE_R4: &str = "R4";
pub(crate) const RULE_R5: &str = "R5";
pub(crate) const RULE_R6: &str = "R6";
pub(crate) const RULE_R9: &str = "R9";
/// The crash-window duplicate reconcile's rule tag (#150): collapses are
/// traced, never broadcast — the duplicate was ours.
pub(crate) const RULE_R_DUP: &str = "R-dup";

/// Smallest representable `DateTime<Utc>`: never-newer than anything.
pub(crate) fn utc_min() -> DateTime<Utc> {
    DateTime::<Utc>::MIN_UTC
}

/// Remote value wins iff strictly newer; ties keep local.
pub(crate) fn remote_wins(remote_ts: DateTime<Utc>, field_clock: DateTime<Utc>) -> bool {
    remote_ts > field_clock
}

/// The generalized per-field duel (D-BF2): the incoming fact wins iff
/// its `(clock, author)` tuple outranks the local field's. `AuthorId`'s
/// total `Ord` with the pinned `None < Some` leg makes equal-clock
/// different-author duels converge on every reader (the F1 law); a
/// full-tuple tie keeps local (the strict-`>` fairness pin, unchanged).
/// For the Deck lane the incoming author is always `None`, so the
/// predicate reduces bit-for-bit to [`remote_wins`] — the extension is
/// the files lane's inheritance (chunk 5), pinned by T-DUEL-0.
pub(crate) fn authored_remote_wins(
    remote_ts: DateTime<Utc>,
    remote_author: Option<crate::ids::AuthorId>,
    field_clock: DateTime<Utc>,
    field_author: Option<crate::ids::AuthorId>,
) -> bool {
    (remote_ts, remote_author) > (field_clock, field_author)
}

/// The sidecar fold's duel: the document row wins iff its `(clock, by)`
/// tuple strictly outranks the local row's. The local leg is the local
/// row's *stored* author slot (`local.by`), never the folding device's
/// identity — a full-tuple tie means "the same author wrote the same
/// clock twice", and the local row already holds that exact write, so
/// keeping local is identity-neutral and matches
/// [`authored_tombstone_wins`] and the inline legs. The rank law
/// `Some(_) > None` keeps pre-slot (authorless) rows honest: they lose
/// every equal-clock duel against an authored row and never win one.
pub(crate) fn authored_doc_wins(
    doc_clock: DateTime<Utc>,
    doc_by: Option<crate::ids::AuthorId>,
    local_clock: DateTime<Utc>,
    local_by: Option<crate::ids::AuthorId>,
) -> bool {
    (doc_clock, doc_by) > (local_clock, local_by)
}

/// The tombstone-side duel: strict on the whole tuple (a tie never
/// deletes — the pinned direction).
pub(crate) fn authored_tombstone_wins(
    tomb_clock: DateTime<Utc>,
    tomb_by: Option<crate::ids::AuthorId>,
    local_clock: DateTime<Utc>,
    local_by: Option<crate::ids::AuthorId>,
) -> bool {
    (tomb_clock, tomb_by) > (local_clock, local_by)
}

/// One bool per baseline-covered field: the incoming remote snapshot
/// differs from the last observation. `scheduled`'s consumer still applies
/// its own `native_scheduled` lane gate (D-V2); the diff is lane-blind.
/// The bool fields ARE the data — one predicate per mergeable field.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct BaselineDiff {
    title: bool,
    description: bool,
    duedate: bool,
    scheduled: bool,
    done: bool,
    position: bool,
    labels: bool,
    archived: bool,
}

/// The changed-field diff against the persisted baseline (one traversal,
/// one seam for the property catalogue). Pure: compares field values only.
fn diff_baseline(baseline: &RemoteTaskBaseline, remote: &RemoteTask) -> BaselineDiff {
    BaselineDiff {
        title: remote.title != baseline.title,
        description: remote.description != baseline.description,
        duedate: remote.duedate != baseline.duedate,
        scheduled: remote.scheduled != baseline.scheduled,
        done: remote.done != baseline.done,
        position: remote.stack != baseline.stack || remote.order != baseline.order,
        labels: remote.labels != baseline.labels,
        archived: remote.archived != baseline.archived,
    }
}

fn max_ts(a: DateTime<Utc>, b: DateTime<Utc>) -> DateTime<Utc> {
    if a > b { a } else { b }
}

/// The per-membership OR-set outcome (ADR 0004's labels amendment):
/// the local membership state `l` against the observed remote event
/// `r`. Add-wins-on-tie: a remove beats an add only when strictly
/// newer; an add at an equal stamp survives in both orders.
///
/// | local            | remote event | outcome                                |
/// |------------------|--------------|----------------------------------------|
/// | —                | `Added{t}`   | added                                  |
/// | `Added{a}`       | `Added{t}`   | added; clock `max(a,t)`                |
/// | `Added{a}`       | `Removed{t}` | removed iff `t > a`, else the add stands |
/// | `Removed{r}`     | `Added{t}`   | added iff `t >= r`, else stays removed  |
/// | `Removed{r}`     | `Removed{t}` | removed; clock `max(r,t)`              |
#[must_use]
pub fn merge_membership(l: MembershipState, r: MembershipState) -> MembershipState {
    use MembershipState::{Added, Removed};
    match (l, r) {
        (Added { at: a }, Added { at: t }) => Added { at: max_ts(a, t) },
        (Added { at: a }, Removed { at: t }) if t > a => Removed { at: t },
        // t <= a: the remove is not strictly newer; the add stands.
        (Added { at: a }, Removed { .. }) => Added { at: a },
        (Removed { at: r }, Added { at: t }) if t >= r => Added { at: t },
        // t < r: the stale re-add cannot resurrect behind the tombstone.
        (Removed { at: r }, Added { .. }) => Removed { at: r },
        (Removed { at: r }, Removed { at: t }) => Removed { at: max_ts(r, t) },
    }
}

/// The map-entry form: an event on a membership the map does not know
/// is the table's first row (the "—" row). All callers merge through
/// this so the "—" semantics live in exactly one place.
#[must_use]
pub fn merge_membership_opt(l: Option<MembershipState>, r: MembershipState) -> MembershipState {
    match l {
        None => r,
        Some(l) => merge_membership(l, r),
    }
}

/// R1 — adopt a remotely-created task under a fresh local id. All clocks
/// are stamped with the remote `last_modified`; remote label ids are
/// resolved through `ctx` (unmapped labels are dropped here; the pipeline
/// adopts the label entities before the tasks, so unmapped means the
/// label was already absent remotely).
///
/// Returns `None` when the card's remote stack has no local binding: the
/// pipeline adopts stacks before tasks, so an unresolved stack is absent
/// remotely too, and adopting would fabricate a dangling position. The
/// caller defers the card to the next sync cycle (see the module docs'
/// unmapped-stack strategy).
#[must_use]
pub fn adopt_remote_task(remote: &RemoteTask, id: TaskId, ctx: &RemoteIndex) -> Option<Task> {
    tracing::trace!(
        task_id = ?id,
        card = ?remote.id,
        stack = ?remote.stack,
        remote_ts = ?remote.last_modified,
        title = %remote.title,
        "task adopt entry"
    );
    let Some(stack_id) = resolve_local_stack(ctx, remote.id.board, remote.stack) else {
        tracing::debug!(
            rule = RULE_R1,
            task_id = ?id,
            card = ?remote.id,
            outcome = "deferred_unmapped_stack",
            "task adoption deferred"
        );
        return None;
    };
    tracing::debug!(rule = RULE_R1, task_id = ?id, stack_id = ?stack_id, "task adopted");
    Some(Task {
        id,
        remote: Some(remote.id),
        title: remote.title.clone(),
        description: remote.description.clone(),
        duedate: remote.duedate,
        scheduled: remote.scheduled,
        done: remote.done,
        stack: stack_id,
        order: remote.order,
        label_memberships: map_remote_labels(ctx, remote.id.board, &remote.labels)
            .into_iter()
            .map(|id| {
                (
                    id,
                    MembershipState::Added {
                        at: remote.last_modified,
                    },
                )
            })
            .collect(),
        effort: None,
        importance: None,
        urgency: None,
        recur: None,
        kind: crate::entities::TaskKind::Standard,

        archived: remote.archived,
        deleted: false,
        clocks: clocks_from(remote.last_modified),
        // Deck adoption stamps author `None` (the authorless lane).
        authors: crate::entities::TaskAuthors::default(),
        remote_seen: Some(remote.last_modified),
        remote_baseline: Some(RemoteTaskBaseline::of(remote)),
    })
}

fn clocks_from(ts: DateTime<Utc>) -> crate::entities::TaskClocks {
    crate::entities::TaskClocks {
        title: ts,
        description: ts,
        duedate: ts,
        scheduled: ts,
        done: ts,
        position: ts,
        effort: ts,
        importance: ts,
        urgency: ts,
        recur: ts,
        kind: ts,

        archived: ts,
        deleted: ts,
    }
}

fn resolve_local_stack(
    ctx: &RemoteIndex,
    board: RemoteBoardId,
    stack: RemoteStackId,
) -> Option<StackId> {
    ctx.stack_by_ref
        .get(&crate::ids::RemoteStackRef { board, stack })
        .copied()
}

fn map_remote_labels(
    ctx: &RemoteIndex,
    board: RemoteBoardId,
    remote: &BTreeSet<RemoteLabelId>,
) -> BTreeSet<LabelId> {
    remote
        .iter()
        .filter_map(|rl| resolve_label(ctx, board, *rl))
        .collect()
}

/// Aligns a membership map with an observed live set stamped `ts`: every
/// live id becomes (or stays) `Added` through the outcome table, every
/// local `Added` id absent from the live set is stamped `Removed{max(at,
/// ts)}` — never dropped (the no-flap rule); existing `Removed` entries
/// stay. The shared translation behind the missing-baseline fallback and
/// the push echo (both observe a whole live set).
fn adopt_live_set(
    map: &mut std::collections::BTreeMap<LabelId, MembershipState>,
    live: &BTreeSet<LabelId>,
    ts: DateTime<Utc>,
) {
    for id in live {
        let event = MembershipState::Added { at: ts };
        let entry = map.remove(id);
        map.insert(*id, merge_membership_opt(entry, event));
    }
    let displaced: Vec<LabelId> = map
        .iter()
        .filter(|(id, s)| matches!(s, MembershipState::Added { .. }) && !live.contains(id))
        .map(|(id, _)| *id)
        .collect();
    for id in displaced {
        let local_at = map[&id].at();
        map.insert(
            id,
            MembershipState::Removed {
                at: max_ts(local_at, ts),
            },
        );
    }
}

/// The push echo's membership translation (#129): the echo observes a
/// whole live set, so `adopt_live_set` restamps the echo-present ids at
/// `lm` and tombstones the newly displaced members; an echo-missing id
/// that was *already* `Removed` keeps its tombstone but advances its
/// clock to `max(at, lm)` — the echo is our own PUT's response, so its
/// stamp is still an observation of the membership. A stale
/// (cache-lagged) echo can never resurrect behind a newer tombstone —
/// the outcome table keeps the removal.
fn adopt_echo_memberships(
    local: &std::collections::BTreeMap<LabelId, MembershipState>,
    live: &BTreeSet<LabelId>,
    lm: DateTime<Utc>,
) -> std::collections::BTreeMap<LabelId, MembershipState> {
    let mut memberships = local.clone();
    adopt_live_set(&mut memberships, live, lm);
    for (id, state) in &mut memberships {
        if !live.contains(id) {
            *state = MembershipState::Removed {
                at: max_ts(state.at(), lm),
            };
        }
    }
    memberships
}

/// R7 — applies the OR-set label events of a changed remote snapshot
/// (#129). With a baseline, the remote set diffs against it in remote
/// vocabulary: an observed add stamps `Added{ts_r}`, an observed removal
/// stamps `Removed{ts_r}`, each through the outcome table; unmapped ids
/// are skipped (the pipeline adopts label entities first, so unmapped
/// means absent remotely — entity-death dominance in its quiet form).
/// Without a baseline (local creates, pre-migration rows, freshly bound
/// reconcile survivors) the mapped live set is adopted wholesale; the
/// cycle establishes the record either way. Returns the applied
/// (adds, removes) event counts for the verdict log — the wholesale
/// fallback reports `(0, 0)` (it is not a diff).
fn apply_label_events(
    merged: &mut Task,
    baseline: Option<&RemoteTaskBaseline>,
    remote: &crate::remote::RemoteTask,
    ctx: &RemoteIndex,
    ts_r: DateTime<Utc>,
) -> (usize, usize) {
    let Some(baseline) = baseline else {
        adopt_live_set(
            &mut merged.label_memberships,
            &map_remote_labels(ctx, remote.id.board, &remote.labels),
            ts_r,
        );
        return (0, 0);
    };
    let mut stamp = |events: &[crate::ids::RemoteLabelId], event| {
        let mut applied = 0usize;
        for rl in events {
            let Some(local_id) = resolve_label(ctx, remote.id.board, *rl) else {
                continue;
            };
            let entry = merged.label_memberships.remove(&local_id);
            merged
                .label_memberships
                .insert(local_id, merge_membership_opt(entry, event));
            applied += 1;
        }
        applied
    };
    let add_events: Vec<crate::ids::RemoteLabelId> = remote
        .labels
        .difference(&baseline.labels)
        .copied()
        .collect();
    let remove_events: Vec<crate::ids::RemoteLabelId> = baseline
        .labels
        .difference(&remote.labels)
        .copied()
        .collect();
    let adds = stamp(&add_events, MembershipState::Added { at: ts_r });
    let removes = stamp(&remove_events, MembershipState::Removed { at: ts_r });
    (adds, removes)
}

/// R4/R5/R7/R8 — per-field LWW merge of a bound task against a changed
/// remote snapshot entry (`remote.last_modified > local.remote_seen` is
/// the caller's responsibility; unchanged remotes never reach this).
///
/// The `deleted` field participates like any other: a local tombstone is
/// resurrected iff the remote write is strictly newer than the tombstone
/// (R5); otherwise the tombstone stands and its pending delete re-pushes.
/// This is *adoption* (the card is present), never contention — an
/// *absent* card's delete/edit verdict is R3's
/// [`has_unsynced_work`] carve-out.
#[allow(clippy::too_many_lines)] // one verdict block per field; the length is the schema's
#[must_use]
pub fn merge_task(
    local: &Task,
    remote: &RemoteTask,
    ctx: &RemoteIndex,
    native_scheduled: bool,
) -> Task {
    let ts_r = remote.last_modified;
    tracing::trace!(
        task_id = ?local.id,
        card = ?remote.id,
        remote_ts = ?ts_r,
        remote_seen = ?local.remote_seen,
        title = %local.title,
        "task merge entry"
    );
    let mut merged = local.clone();

    // The changed-field gate (ADR 0004's remote baseline, #128): a field
    // applies only when it also *differs from the last observed remote
    // snapshot*. A missing baseline (local create, pre-migration row)
    // falls back to the blanket rule for this one cycle — and the cycle
    // still establishes the record, so convergence is one pull.
    let changed = match &local.remote_baseline {
        Some(baseline) => diff_baseline(baseline, remote),
        None => BaselineDiff {
            title: true,
            description: true,
            duedate: true,
            scheduled: true,
            done: true,
            position: true,
            labels: true,
            archived: true,
        },
    };

    // Every adoption stamps the winning field's author `None` (the
    // paired-write rule's Deck-lane leg): the lane has no author
    // identity, and `None` keeps `None < Some` meaningful.
    let title_remote_wins =
        authored_remote_wins(ts_r, None, local.clocks.title, local.authors.title) && changed.title;
    if title_remote_wins {
        merged.title.clone_from(&remote.title);
        merged.clocks.title = ts_r;
        merged.authors.title = None;
    }
    let description_remote_wins = authored_remote_wins(
        ts_r,
        None,
        local.clocks.description,
        local.authors.description,
    ) && changed.description;
    if description_remote_wins {
        merged.description.clone_from(&remote.description);
        merged.clocks.description = ts_r;
        merged.authors.description = None;
    }
    let duedate_remote_wins =
        authored_remote_wins(ts_r, None, local.clocks.duedate, local.authors.duedate)
            && changed.duedate;
    if duedate_remote_wins {
        merged.duedate = remote.duedate;
        merged.clocks.duedate = ts_r;
        merged.authors.duedate = None;
    }
    // D-V2's sharp edge: while the connector lacks native `startdate`
    // writes, *nothing native* touches `scheduled` — the always-absent
    // remote value must never clobber local state via "remote wins,
    // value null". The field belongs exclusively to the sidecar fold.
    // The diff is lane-blind; the lane gate stays conjunctive here.
    let scheduled_remote_wins = native_scheduled
        && authored_remote_wins(ts_r, None, local.clocks.scheduled, local.authors.scheduled)
        && changed.scheduled;
    if scheduled_remote_wins {
        merged.scheduled = remote.scheduled;
        merged.clocks.scheduled = ts_r;
        merged.authors.scheduled = None;
    }
    let done_remote_wins =
        authored_remote_wins(ts_r, None, local.clocks.done, local.authors.done) && changed.done;
    if done_remote_wins {
        merged.done = remote.done;
        merged.clocks.done = ts_r;
        merged.authors.done = None;
    }
    // R8: position is one composite field; the diff treats it as a unit.
    let position_remote_wins =
        authored_remote_wins(ts_r, None, local.clocks.position, local.authors.position)
            && changed.position;
    let position_stack = if position_remote_wins {
        resolve_local_stack(ctx, remote.id.board, remote.stack)
    } else {
        None
    };
    if position_remote_wins && let Some(stack) = position_stack {
        merged.stack = stack;
        merged.order = remote.order;
        merged.clocks.position = ts_r;
        merged.authors.position = None;
    }
    // R7: the label memberships are per-membership OR-set state (ADR
    // 0004's labels amendment, #129). An unchanged remote set (against
    // the persisted baseline) emits no events — Deck cache-lag echoes of
    // our own writes are invisible by construction. A changed set diffs
    // against the baseline in remote vocabulary: an observed add stamps
    // `Added{ts_r}`, an observed removal stamps `Removed{ts_r}`, each
    // through the outcome table. Unmapped ids are skipped (the pipeline
    // adopts label entities first, so unmapped means absent remotely —
    // entity-death dominance in its quiet form). A task without a
    // baseline (local creates, pre-migration rows, freshly bound
    // reconcile survivors) falls back to the wholesale live-set
    // adoption; the cycle establishes the record either way.
    let (labels_remote_adds, labels_remote_removes) = if changed.labels {
        apply_label_events(
            &mut merged,
            local.remote_baseline.as_ref(),
            remote,
            ctx,
            ts_r,
        )
    } else {
        (0, 0)
    };
    let archived_remote_wins =
        authored_remote_wins(ts_r, None, local.clocks.archived, local.authors.archived)
            && changed.archived;
    if archived_remote_wins {
        merged.archived = remote.archived;
        merged.clocks.archived = ts_r;
        merged.authors.archived = None;
    }

    // R5, `deleted`: resurrect iff the remote write is strictly newer.
    let resurrected = local.deleted
        && authored_remote_wins(ts_r, None, local.clocks.deleted, local.authors.deleted);
    if resurrected {
        merged.deleted = false;
        merged.clocks.deleted = ts_r;
        merged.authors.deleted = None;
    }

    tracing::debug!(
        rule = RULE_R4,
        task_id = ?local.id,
        remote_ts = ?ts_r,
        title_remote_wins,
        description_remote_wins,
        duedate_remote_wins,
        scheduled_remote_wins,
        done_remote_wins,
        archived_remote_wins,
        labels_changed = changed.labels,
        labels_remote_adds,
        labels_remote_removes,
        position_remote_wins,
        position_stack_resolved = position_stack.is_some(),
        title_changed = changed.title,
        description_changed = changed.description,
        duedate_changed = changed.duedate,
        scheduled_changed = changed.scheduled,
        done_changed = changed.done,
        position_changed = changed.position,
        archived_changed = changed.archived,
        "task field verdicts"
    );
    if local.deleted {
        tracing::debug!(
            rule = RULE_R5,
            task_id = ?local.id,
            outcome = if resurrected { "resurrected" } else { "tombstone_stands" },
            remote_ts = ?ts_r,
            deleted_clock = ?local.clocks.deleted,
            "task tombstone verdict"
        );
    }

    merged.remote = Some(remote.id);
    merged.remote_seen = Some(ts_r);
    // The merge observes the remote wholly even when it adopts partially —
    // and also in fallback mode (a fallback cycle establishes the record).
    merged.remote_baseline = Some(RemoteTaskBaseline::of(remote));
    merged
}

/// The sidecar document fold for one card's app fields (D-S3, chunk 4's
/// D1): applies `entry`'s modeled writes onto `merged` (the post
/// `merge_task` + `keep_task_intent` result) under embedded-clock LWW.
///
/// Semantics (all pinned by tests):
///
/// - **Lane gate**: the `scheduled` key folds only while
///   `!native_scheduled` — while the connector natively owns
///   `startdate`, the document's (stale) key must never write. The
///   other three keys fold unconditionally. The gate is a parameter:
///   this function never names [`crate::capabilities::DeckFeatures`]
///   (the lane decision lives in the sync/pipeline layers).
/// - **Clock rule**: the document's embedded clock `d` wins against the
///   local field clock `l` iff `d >= l` (ties to the document — the
///   fold's input is a *read* result, and an equal-stamp remote write
///   the local side has not adopted yet must land); the winner's clock
///   is `max(l, d)`. `null` is a cleared-field write competing by the
///   same clock.
/// - **Guard copy** (D-S6): a set `intent` flag for a key copies the
///   *local* value **and** local clock over the fold result — a queued
///   `UpdateAppData` op the cycle never saw outranks the document.
/// - **Absence is not deletion**: a key absent from `entry.fields`
///   writes nothing. **No presence facts**: the function returns
///   nothing and touches no index (R3 stays snapshot-only). The card
///   stamp (`remote_seen` / the entity stamp) is never read — the two
///   clock domains stay disjoint.
pub(crate) fn fold_task_app_data(
    merged: &mut Task,
    local: &Task,
    entry: &crate::appdata::TaskEntry,
    intent: crate::pipeline::PendingTaskIntent,
    native_scheduled: bool,
) {
    for (key, write) in &entry.fields {
        // The lane gate: native ownership skips the document's key.
        if native_scheduled && key == "scheduled" {
            continue;
        }
        let (guard, doc_wins, d, by, l, la) = match key.as_str() {
            "effort" => (
                intent.effort,
                matches!(write.value, crate::appdata::ModeledValue::Effort(_)),
                write.clock,
                write.by,
                local.clocks.effort,
                local.authors.effort,
            ),
            "importance" => (
                intent.importance,
                matches!(write.value, crate::appdata::ModeledValue::Importance(_)),
                write.clock,
                write.by,
                local.clocks.importance,
                local.authors.importance,
            ),
            "urgency" => (
                intent.urgency,
                matches!(write.value, crate::appdata::ModeledValue::Urgency(_)),
                write.clock,
                write.by,
                local.clocks.urgency,
                local.authors.urgency,
            ),
            "recur" => (
                intent.recur,
                matches!(write.value, crate::appdata::ModeledValue::Recur(_)),
                write.clock,
                write.by,
                local.clocks.recur,
                local.authors.recur,
            ),
            "kind" => (
                intent.kind,
                matches!(write.value, crate::appdata::ModeledValue::Kind(_)),
                write.clock,
                write.by,
                local.clocks.kind,
                local.authors.kind,
            ),
            "scheduled" => (
                intent.scheduled,
                matches!(write.value, crate::appdata::ModeledValue::Scheduled(_)),
                write.clock,
                write.by,
                local.clocks.scheduled,
                local.authors.scheduled,
            ),
            // Unmodeled content never folds (the codec quarantined it).
            _ => continue,
        };
        if guard {
            // The guard copies the value AND the embedded clock (and
            // the author slot rides its field): the next fold's
            // comparison must see the local write's recency (a failed
            // flush must not let a remote write adopt one cycle late).
            copy_local_field(merged, local, key, l);
            continue;
        }
        if !doc_wins {
            continue;
        }
        // The tuple duel (D-BF2): the document's `(clock, by)` must
        // outrank-or-tie the local field's `(clock, author)` — a lower
        // tuple never lands; an equal tuple lands (ties to the
        // document, the read-result direction, unchanged).
        if (d, by) < (l, la) {
            continue; // local stands; `merged` already holds it.
        }
        adopt_document_field(merged, &write.value, std::cmp::max(l, d), by);
    }
}

/// The guard's copy-over: the *local* value and clock win verbatim.
fn copy_local_field(merged: &mut Task, local: &Task, key: &str, l: chrono::DateTime<Utc>) {
    match key {
        "effort" => {
            merged.effort = local.effort;
            merged.clocks.effort = l;
            merged.authors.effort = local.authors.effort;
        }
        "importance" => {
            merged.importance = local.importance;
            merged.clocks.importance = l;
            merged.authors.importance = local.authors.importance;
        }
        "urgency" => {
            merged.urgency = local.urgency;
            merged.clocks.urgency = l;
            merged.authors.urgency = local.authors.urgency;
        }
        "scheduled" => {
            merged.scheduled = local.scheduled;
            merged.clocks.scheduled = l;
            merged.authors.scheduled = local.authors.scheduled;
        }
        "recur" => {
            merged.recur.clone_from(&local.recur);
            merged.clocks.recur = l;
            merged.authors.recur = local.authors.recur;
        }
        "kind" => {
            merged.kind = local.kind;
            merged.clocks.kind = l;
            merged.authors.kind = local.authors.kind;
        }
        _ => unreachable!("only modeled keys reach here"),
    }
}

/// The adoption arm: the document value lands under the fold clock.
fn adopt_document_field(
    merged: &mut Task,
    value: &crate::appdata::ModeledValue,
    clock: chrono::DateTime<Utc>,
    by: Option<crate::ids::AuthorId>,
) {
    match value {
        crate::appdata::ModeledValue::Effort(value) => {
            merged.effort = *value;
            merged.clocks.effort = clock;
            merged.authors.effort = by;
        }
        crate::appdata::ModeledValue::Importance(value) => {
            merged.importance = *value;
            merged.clocks.importance = clock;
            merged.authors.importance = by;
        }
        crate::appdata::ModeledValue::Urgency(value) => {
            merged.urgency = *value;
            merged.clocks.urgency = clock;
            merged.authors.urgency = by;
        }
        crate::appdata::ModeledValue::Recur(value) => {
            merged.recur.clone_from(value);
            merged.clocks.recur = clock;
            merged.authors.recur = by;
        }
        crate::appdata::ModeledValue::Kind(value) => {
            merged.kind = value.unwrap_or_default();
            merged.clocks.kind = clock;
            merged.authors.kind = by;
        }
        crate::appdata::ModeledValue::Scheduled(value) => {
            merged.scheduled = *value;
            merged.clocks.scheduled = clock;
            merged.authors.scheduled = by;
        }
    }
}

/// The typed deltas one [`fold_reminder_rules`] pass produced: the
/// pipeline turns them into persistence actions and applies the same
/// deltas to the memory view, so batch and view cannot drift (the
/// `apply_push_outcomes` style).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RuleFoldChanges {
    /// Rules adopted or updated from the document.
    pub upserts: Vec<crate::reminders::ReminderRule>,
    /// Rules removed by a strictly newer tombstone.
    pub deletes: Vec<crate::ids::ReminderRuleId>,
}

/// The sidecar document fold for one card's reminder rules (D-S3's
/// rules counterpart, chunk 4's D2). Keyed by the rule UUID — the
/// document *is* the rule's remote identity (D-S9):
///
/// - A live document rule whose `(clock, by)` tuple strictly outranks
///   the local rule's `(updated_at, by)` updates the local rule (and
///   reports an `Upsert`); a full-tuple tie keeps local (D-3's unified
///   direction); an unknown UUID adopts the document's id verbatim.
/// - A tombstone removes the local rule iff strictly newer (a rule
///   re-created after a delete carries a newer clock and stands).
/// - [`crate::appdata::RuleEntry::Verbatim`] content never folds.
/// - **Guard** (`protected`): the whole task's rules fold is skipped
///   and no deltas are reported — exactly D-S6's copy-over collapse
///   (adopt→re-add, update→revert, tombstone→restore all reduce to
///   "nothing happened" when the local set is the protected truth).
///
/// Tombstones never materialize locally: a tombstone for a rule this
/// device never had leaves no trace.
pub fn fold_reminder_rules(
    rules: &mut std::collections::BTreeMap<
        crate::ids::ReminderRuleId,
        crate::reminders::ReminderRule,
    >,
    task: TaskId,
    entry: &crate::appdata::RulesEntry,
    protected: bool,
) -> RuleFoldChanges {
    let mut changes = RuleFoldChanges::default();
    if protected {
        return changes;
    }
    for (key, rule_entry) in &entry.rules {
        match rule_entry {
            crate::appdata::RuleEntry::Rule {
                kind,
                created,
                clock,
                insistence,
                by,
            } => {
                let Ok(uuid) = uuid::Uuid::parse_str(key) else {
                    continue; // an unparseable key is not a rule identity
                };
                let id = crate::ids::ReminderRuleId::from(uuid);
                // The tuple duel (D-BF2): the document row's
                // `(clock, by)` strictly outranks the local row's
                // `(clock, local.by)` — the stored slot is the rank
                // (the folding device's identity never enters the
                // duel), and a full-tuple tie keeps local.
                match rules.get_mut(&id) {
                    Some(local) if authored_doc_wins(*clock, *by, local.updated_at, local.by) => {
                        local.kind = *kind;
                        local.created_at = *created;
                        local.insistence = *insistence;
                        // The document's card key is the rule's remote
                        // scoping (D-S9): when the document wins, the
                        // rule follows the folding card's task — a rule
                        // left on a moved-away task would never fire.
                        local.task = task;
                        local.by = *by;
                        local.updated_at = std::cmp::max(local.updated_at, *clock);
                        changes.upserts.push(local.clone());
                    }
                    Some(_) => {} // local stands
                    None => {
                        let adopted = crate::reminders::ReminderRule {
                            insistence: *insistence,
                            id,
                            task,
                            kind: *kind,
                            created_at: *created,
                            updated_at: *clock,
                            by: *by,
                        };
                        rules.insert(id, adopted.clone());
                        changes.upserts.push(adopted);
                    }
                }
            }
            crate::appdata::RuleEntry::Tombstone { clock, by } => {
                let Ok(uuid) = uuid::Uuid::parse_str(key) else {
                    continue;
                };
                let id = crate::ids::ReminderRuleId::from(uuid);
                if rules.get(&id).is_some_and(|local| {
                    authored_tombstone_wins(*clock, *by, local.updated_at, local.by)
                }) {
                    rules.remove(&id);
                    changes.deletes.push(id);
                }
            }
            crate::appdata::RuleEntry::Verbatim(_) => {}
        }
    }
    changes
}

/// The sidecar document fold for one card's synced dismissals (design
/// D-4/D-9, the §5b position right after [`fold_reminder_rules`]).
/// Rows fold **additively** into the dismissal set — append-only facts,
/// never edited, so no clock comparison and no tombstones (a dismissal
/// is permanent for its occurrence):
///
/// - A `Dismissed` row whose key parses as a `(rule uuid, occurrence)`
///   pair inserts `ReminderDismissal { Rule(rule), occurrence,
///   dismissed_at }` unless the `(reminder, occurrence)` key is already
///   present (first-write-wins, the deliveries-fold discipline).
/// - **Guard-immune**: no `protected` parameter — the D-S6 intent flag
///   protects local *edits*; there is no "edit a dismissal" verb.
/// - [`crate::appdata::DismissalEntry::Verbatim`] rows never fold.
/// - Unparseable keys — a hand-edited document's `default:`/`alarm:`
///   rows, malformed pairs — are **ignored without being dropped**: the
///   codec carried them as `Verbatim`, and the union's additivity keeps
///   them in the document (the verbatim relay, design D-4's fold side).
///
/// Returns the newly folded rows (the pipeline turns them into
/// `RecordReminderDismissal` actions — batch and view are the same
/// deltas by construction).
pub fn fold_reminder_dismissals(
    dismissals: &mut std::collections::BTreeSet<crate::reminders::ReminderDismissal>,
    entry: &crate::appdata::DismissalsEntry,
) -> Vec<crate::reminders::ReminderDismissal> {
    let mut folded = Vec::new();
    for (key, row) in &entry.dismissals {
        let crate::appdata::DismissalEntry::Dismissed { dismissed_at, .. } = row else {
            continue; // verbatim content never folds
        };
        let Some((rule_id, occurrence)) = crate::appdata::parse_dismissal_wire_key(key) else {
            continue; // not a modeled key: ignored, kept verbatim
        };
        let dismissal = crate::reminders::ReminderDismissal {
            reminder: crate::reminders::ReminderRef::Rule(rule_id),
            occurrence,
            dismissed_at: *dismissed_at,
        };
        if dismissals.insert(dismissal) {
            folded.push(dismissal);
        }
    }
    folded
}

/// The typed deltas one [`fold_break_rules`] pass produced (the
/// [`RuleFoldChanges`] pattern).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BreakRuleFoldChanges {
    /// Rules adopted or updated from the document.
    pub upserts: Vec<crate::reminders::BreakRule>,
    /// Rules removed by a strictly newer tombstone.
    pub deletes: Vec<crate::ids::BreakRuleId>,
}

/// The sidecar document fold for the board-level `break-rules` section
/// (#588 D-11, recipe step 8 — the [`fold_habits`] placement with the
/// [`fold_reminder_rules`] comparison). Keyed by the rule UUID;
/// per-row LWW against the local row's write clock — v1's only writer
/// stamps creation, so the comparison clock is `created_at` (D-5):
///
/// - A live `Rule` row whose `(clock, by)` tuple strictly outranks the
///   local `(created_at, by)` overwrites label/threshold/insistence
///   and `created_at` (a full-tuple tie keeps local — D-3's unified
///   direction); an
///   unknown UUID adopts the row verbatim with `board` = the folding
///   document's locally-bound board (the fold stamps it — **no board
///   rides the wire**, D-H11's device). An older row leaves local
///   standing.
/// - A tombstone removes the local row iff strictly newer (a
///   re-created rule is a *new UUID*, D-8 — there is no resurrection
///   under a deleted key). Tombstones for locally-unknown ids leave no
///   trace.
/// - [`crate::appdata::BreakRuleEntry::Verbatim`] rows never fold; an
///   unparseable map key is not an identity and is skipped (kept in
///   the document by the union's additivity).
/// - **Guard-immune**: no `protected` parameter — the D-S6 intent flag
///   protects local *edits*; break rules have no edit verbs and no
///   task, so no intent flag exists to consult (the dismissals
///   precedent).
///
/// Break *evaluation* stays global over all tracked entries (D-2): the
/// board field scopes roaming, never firing.
pub fn fold_break_rules(
    break_rules: &mut std::collections::BTreeMap<
        crate::ids::BreakRuleId,
        crate::reminders::BreakRule,
    >,
    rows: &std::collections::BTreeMap<String, crate::appdata::BreakRuleEntry>,
    board: crate::ids::BoardId,
) -> BreakRuleFoldChanges {
    let mut changes = BreakRuleFoldChanges::default();
    for (key, row) in rows {
        match row {
            crate::appdata::BreakRuleEntry::Rule {
                label,
                threshold,
                created,
                clock,
                insistence,
                by,
            } => {
                let Ok(uuid) = uuid::Uuid::parse_str(key) else {
                    continue; // an unparseable key is not a rule identity
                };
                let id = crate::ids::BreakRuleId::from(uuid);
                match break_rules.get_mut(&id) {
                    // Tuple duel (D-BF2), same shape as the rules fold.
                    Some(local) if authored_doc_wins(*clock, *by, local.created_at, local.by) => {
                        local.label.clone_from(label);
                        local.threshold = *threshold;
                        local.insistence = *insistence;
                        local.created_at = *created;
                        local.by = *by;
                        changes.upserts.push(local.clone());
                    }
                    Some(_) => {} // local stands
                    None => {
                        let adopted = crate::reminders::BreakRule {
                            id,
                            board,
                            label: label.clone(),
                            threshold: *threshold,
                            insistence: *insistence,
                            created_at: *created,
                            by: *by,
                        };
                        break_rules.insert(id, adopted.clone());
                        changes.upserts.push(adopted);
                    }
                }
            }
            crate::appdata::BreakRuleEntry::Tombstone { clock, by } => {
                let Ok(uuid) = uuid::Uuid::parse_str(key) else {
                    continue;
                };
                let id = crate::ids::BreakRuleId::from(uuid);
                if break_rules.get(&id).is_some_and(|local| {
                    authored_tombstone_wins(*clock, *by, local.created_at, local.by)
                }) {
                    break_rules.remove(&id);
                    changes.deletes.push(id);
                }
            }
            crate::appdata::BreakRuleEntry::Verbatim(_) => {}
        }
    }
    changes
}

/// The sidecar document fold for the reserved board-level `break`
/// dismissals entry (#588 D-10, the [`fold_reminder_dismissals`] body
/// with the break parse). Rows fold **additively** into the dismissal
/// set — append-only facts, first-write-wins on the
/// `(reminder, occurrence)` key, **guard-immune**, and **no
/// rule-existence check**: exactly like the Rule-ref fold imports rows
/// for rules it has never seen, an orphan fact is analytically inert,
/// and a rule adopted in a later cycle is immediately suppressed by
/// the already-folded dismissal (the D-9 fold-order property).
/// [`crate::appdata::DismissalEntry::Verbatim`] rows never fold;
/// unparseable keys are ignored without being dropped (the verbatim
/// relay).
///
/// Returns the newly folded rows (the pipeline turns them into
/// `RecordReminderDismissal` actions — batch and view are the same
/// deltas by construction). The **withdraw direction is free**:
/// `withdrawals_for` is ref-generic, so a folded break dismissal
/// withdraws the local toast with no new code.
pub fn fold_break_dismissals(
    dismissals: &mut std::collections::BTreeSet<crate::reminders::ReminderDismissal>,
    entry: &crate::appdata::DismissalsEntry,
) -> Vec<crate::reminders::ReminderDismissal> {
    let mut folded = Vec::new();
    for (key, row) in &entry.dismissals {
        let crate::appdata::DismissalEntry::Dismissed { dismissed_at, .. } = row else {
            continue; // verbatim content never folds
        };
        let Some((rule_id, occurrence)) = crate::appdata::parse_break_dismissal_wire_key(key)
        else {
            continue; // not a modeled key: ignored, kept verbatim
        };
        let dismissal = crate::reminders::ReminderDismissal {
            reminder: crate::reminders::ReminderRef::Break(rule_id),
            occurrence,
            dismissed_at: *dismissed_at,
        };
        if dismissals.insert(dismissal) {
            folded.push(dismissal);
        }
    }
    folded
}

/// The typed deltas one [`fold_time_entries`] pass produced: the
/// pipeline turns them into persistence actions and applies the same
/// deltas to the memory view, so batch and view cannot drift (the
/// [`RuleFoldChanges`] pattern).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TrackingFoldChanges {
    /// Entries adopted or updated from the document.
    pub upserts: Vec<crate::tracking::TimeEntry>,
    /// Entries removed by a strictly newer tombstone.
    pub deletes: Vec<crate::ids::TimeEntryId>,
}

/// The per-field stamp duel (the time-storage unification's D13): the
/// remote leg's effective stamp wins iff its `(clock, author)` tuple
/// strictly outranks the local leg's — [`authored_doc_wins`]'s tuple
/// law applied to the stamp pair. The ONE duel helper for both
/// entry-family folds (the D15 shared-helper law; a second copy is a
/// stage-3 finding).
fn field_stamp_wins(
    remote: &crate::tracking::FieldStamp,
    local: &crate::tracking::FieldStamp,
) -> bool {
    (remote.clock, remote.by) > (local.clock, local.by)
}

/// One span leg's adoption (the shared leg law of both entry-family
/// folds): the wire leg's effective stamp — the stored leg passes
/// through, a `None` leg synthesizes its rank from the row write
/// (`(clock, by)`) — duels the local leg's effective stamp under
/// [`field_stamp_wins`]; a win adopts the remote value AND stamp
/// together, the adopted rank MATERIALIZING even when it was
/// synthesized from the row write (a `None` left behind would re-rank
/// the leg at the next unrelated `updated_at` bump). A lost leg keeps
/// the local value and stamp untouched. Returns whether the leg
/// landed.
fn adopt_span_leg<V>(
    local_effective: &crate::tracking::FieldStamp,
    local_value: &mut V,
    local_stamp: &mut Option<crate::tracking::FieldStamp>,
    remote_value: V,
    remote_leg: Option<crate::appdata::StampRecord>,
    row_clock: chrono::DateTime<chrono::Utc>,
    row_by: Option<crate::ids::AuthorId>,
) -> bool {
    let remote = remote_leg.map_or(
        crate::tracking::FieldStamp {
            clock: row_clock,
            by: row_by,
        },
        crate::tracking::FieldStamp::from,
    );
    if field_stamp_wins(&remote, local_effective) {
        *local_value = remote_value;
        *local_stamp = Some(remote);
        true
    } else {
        false
    }
}

/// The sidecar document fold for the board-level `time-entries` section
/// (design D-T12, recipe step 8 — the §5b position right after
/// [`fold_reminder_dismissals`]). Keyed by the entry UUID; per-key LWW
/// against the local `updated_at`:
///
/// - A live `Entry` row duels per field (the time-storage
///   unification's D13): the row-level fields (`task`, `task_title`,
///   `kind`, the `by` slot) keep the whole-row granularity — they adopt
///   exactly when the row's `(clock, by)` tuple strictly outranks the
///   local `(updated_at, by)` (a full-tuple tie keeps local — D-3's
///   unified direction); the `start`/`end` legs duel their EFFECTIVE
///   stamps (the wire leg, or synthesized `(clock, by)` for a leg-less
///   old-format row) under [`field_stamp_wins`], in both row arms, and
///   the winner's value AND stamp adopt together — the adopted rank
///   materializing even when synthesized. An unknown UUID adopts the
///   row verbatim (wire legs included); a lost row leaves local
///   standing except for a leg its stamps win.
/// - `updated_at` takes `max(local, clock)` whenever the fold changed
///   anything — the legacy clock keeps ranking for old readers, and
///   the pinned invariant holds (`updated_at == max(effective stamp
///   clocks)`, D13/p3).
/// - A tombstone removes the local row iff strictly newer (a delete
///   after an adjust wins; a re-created row carries a newer clock and
///   stands). Tombstones for locally-unknown ids leave no trace.
/// - [`crate::appdata::TimeEntryRecord::Verbatim`] rows never fold.
/// - **Guard-immune** (D-13): no `protected` parameter — the D-S6
///   intent flag protects local *edits* during the copy-over collapse
///   window; entries are independent rows with no such window (the
///   dismissals fold's precedent, but with LWW because entries are
///   editable).
/// - **Fail-closed resolution**: a row with a null `task` or a card
///   absent from `cards` (decimal card key → `TaskId`, board-scoped) is
///   skipped — unresolvable rows are neither imported nor deleted; they
///   age out on the wire instead (D-T12).
pub fn fold_time_entries(
    tracking: &mut crate::tracking::TrackingState,
    rows: &std::collections::BTreeMap<String, crate::appdata::TimeEntryRecord>,
    cards: &std::collections::BTreeMap<String, TaskId>,
) -> TrackingFoldChanges {
    let mut changes = TrackingFoldChanges::default();
    for (key, row) in rows {
        match row {
            crate::appdata::TimeEntryRecord::Entry {
                task: Some(task_card),
                title,
                start,
                end,
                created,
                clock,
                kind,
                by,
                start_stamp,
                end_stamp,
            } => {
                let Ok(uuid) = uuid::Uuid::parse_str(key) else {
                    continue; // an unparseable key is not an entry identity
                };
                let Some(&task_id) = cards.get(task_card) else {
                    continue; // unresolvable: neither imported nor deleted
                };
                if let Some(local) = tracking
                    .entries
                    .get_mut(&crate::ids::TimeEntryId::from(uuid))
                {
                    // Tuple duel (D-BF2), same shape as the rules fold.
                    // The row-level fields keep the whole-row granularity
                    // (D13): they adopt exactly when the `(clock, by)` tuple
                    // wins. The per-field legs duel their EFFECTIVE stamps
                    // in BOTH arms — walk 1 needs a leg win from a row the
                    // row duel lost — and the winner's value AND stamp
                    // adopt together, the adopted rank MATERIALIZING even
                    // when it was synthesized from the row write (a `None`
                    // left behind would re-rank the leg at the next
                    // unrelated `updated_at` bump).
                    let mut touched = false;
                    if authored_doc_wins(*clock, *by, local.updated_at, local.by) {
                        local.task = task_id;
                        local.task_title.clone_from(title);
                        local.kind = *kind;
                        local.by = *by;
                        touched = true;
                    }
                    // The legs duel through the ONE shared adoption
                    // helper (`adopt_span_leg`) — the wire row's
                    // effective stamps: the stored leg passes through,
                    // a `None` leg synthesizes its rank from the row
                    // write (`(clock, by)`).
                    let local_start_effective = local.effective_start_stamp();
                    touched |= adopt_span_leg(
                        &local_start_effective,
                        &mut local.start,
                        &mut local.start_stamp,
                        *start,
                        start_stamp.clone(),
                        *clock,
                        *by,
                    );
                    let local_end_effective = local.effective_end_stamp();
                    touched |= adopt_span_leg(
                        &local_end_effective,
                        &mut local.end,
                        &mut local.end_stamp,
                        *end,
                        end_stamp.clone(),
                        *clock,
                        *by,
                    );
                    // The legacy row clock keeps ranking for old
                    // readers: every arm that changed anything takes
                    // the max, so `updated_at` never drops below the
                    // row clock or any stamp it stamped (p3).
                    if touched {
                        local.updated_at = std::cmp::max(local.updated_at, *clock);
                        changes.upserts.push(local.clone());
                    }
                } else {
                    let adopted = crate::tracking::TimeEntry {
                        id: crate::ids::TimeEntryId::from(uuid),
                        task: task_id,
                        task_title: title.clone(),
                        start: *start,
                        end: *end,
                        created_at: *created,
                        updated_at: *clock,
                        kind: *kind,
                        by: *by,
                        // The orphan import adopts the wire legs as
                        // they are (None for an old-format row).
                        start_stamp: start_stamp.clone().map(crate::tracking::FieldStamp::from),
                        end_stamp: end_stamp.clone().map(crate::tracking::FieldStamp::from),
                    };
                    tracking.entries.insert(adopted.id, adopted.clone());
                    changes.upserts.push(adopted);
                }
            }
            crate::appdata::TimeEntryRecord::Tombstone { clock, by } => {
                let Ok(uuid) = uuid::Uuid::parse_str(key) else {
                    continue;
                };
                let id = crate::ids::TimeEntryId::from(uuid);
                if tracking.entries.get(&id).is_some_and(|local| {
                    authored_tombstone_wins(*clock, *by, local.updated_at, local.by)
                }) {
                    tracking.entries.remove(&id);
                    changes.deletes.push(id);
                }
            }
            crate::appdata::TimeEntryRecord::Entry { task: None, .. }
            | crate::appdata::TimeEntryRecord::Verbatim(_) => {}
        }
    }
    changes
}

/// The typed deltas one [`fold_habit_time_entries`] pass produced.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct HabitTimeFoldChanges {
    /// Entries adopted or updated from the document.
    pub upserts: Vec<crate::habit_time::HabitTimeEntry>,
    /// Entries removed by a strictly newer tombstone.
    pub deletes: Vec<crate::ids::HabitTimeEntryId>,
}

/// The sidecar document fold for the board-level `habit-time-entries`
/// section (#1305 D-6, the [`fold_time_entries`] shape — no card hop at
/// all, so no resolution map is needed). Keyed by the entry UUID;
/// per-key LWW against the local `updated_at` (`authored_doc_wins` —
/// the `(clock, by)` tuple duel):
///
/// - A live `Entry` row duels per field (the [`fold_time_entries`]
///   law, the family twin — the ONE [`field_stamp_wins`] helper): the
///   row-level fields (`habit`, `habit_title`, the `by` slot) adopt
///   exactly when the row's `(clock, by)` tuple strictly outranks the
///   local `(updated_at, by)`; the `start`/`end` legs duel their
///   effective stamps in both row arms, the winner's value AND stamp
///   adopting together; an unknown UUID adopts the row verbatim with
///   `updated_at = clock` (orphan import — the `habit_log` law: the
///   row's habit may arrive in a later cycle); a lost row leaves local
///   standing except for a leg its stamps win.
/// - A tombstone removes the local row iff strictly newer.
///   Tombstones for locally-unknown ids leave no trace.
/// - [`crate::appdata::HabitTimeRecord::Verbatim`] rows never fold.
/// - Guard-immune: entries are independent rows with no collapse
///   window (the [`fold_time_entries`] D-13 ruling).
pub fn fold_habit_time_entries(
    habits: &mut crate::habit::HabitState,
    rows: &std::collections::BTreeMap<String, crate::appdata::HabitTimeRecord>,
) -> HabitTimeFoldChanges {
    let mut changes = HabitTimeFoldChanges::default();
    for (key, row) in rows {
        match row {
            crate::appdata::HabitTimeRecord::Entry {
                habit,
                title,
                start,
                end,
                created,
                clock,
                by,
                start_stamp,
                end_stamp,
            } => {
                let Ok(uuid) = uuid::Uuid::parse_str(key) else {
                    continue; // an unparseable key is not an entry identity
                };
                let Ok(habit_id) = uuid::Uuid::parse_str(habit) else {
                    continue; // an unparseable habit ref is not a habit identity
                };
                let habit_id = crate::ids::HabitId::from(habit_id);
                if let Some(local) = habits
                    .time_log
                    .get_mut(&crate::ids::HabitTimeEntryId::from(uuid))
                {
                    // The per-field law of [`fold_time_entries`], the
                    // family twin (the ONE duel helper and the ONE
                    // leg-adoption helper, D15).
                    let mut touched = false;
                    if authored_doc_wins(*clock, *by, local.updated_at, local.by) {
                        local.habit = habit_id;
                        local.habit_title.clone_from(title);
                        local.by = *by;
                        touched = true;
                    }
                    let local_start_effective = local.effective_start_stamp();
                    touched |= adopt_span_leg(
                        &local_start_effective,
                        &mut local.start,
                        &mut local.start_stamp,
                        *start,
                        start_stamp.clone(),
                        *clock,
                        *by,
                    );
                    let local_end_effective = local.effective_end_stamp();
                    touched |= adopt_span_leg(
                        &local_end_effective,
                        &mut local.end,
                        &mut local.end_stamp,
                        *end,
                        end_stamp.clone(),
                        *clock,
                        *by,
                    );
                    if touched {
                        local.updated_at = std::cmp::max(local.updated_at, *clock);
                        changes.upserts.push(local.clone());
                    }
                } else {
                    let adopted = crate::habit_time::HabitTimeEntry {
                        id: crate::ids::HabitTimeEntryId::from(uuid),
                        habit: habit_id,
                        habit_title: title.clone(),
                        start: *start,
                        end: *end,
                        created_at: *created,
                        updated_at: *clock,
                        by: *by,
                        // The orphan import adopts the wire legs as
                        // they are (None for an old-format row).
                        start_stamp: start_stamp.clone().map(crate::tracking::FieldStamp::from),
                        end_stamp: end_stamp.clone().map(crate::tracking::FieldStamp::from),
                    };
                    habits.time_log.insert(adopted.id, adopted.clone());
                    changes.upserts.push(adopted);
                }
            }
            crate::appdata::HabitTimeRecord::Tombstone { clock, by } => {
                let Ok(uuid) = uuid::Uuid::parse_str(key) else {
                    continue;
                };
                let id = crate::ids::HabitTimeEntryId::from(uuid);
                if habits.time_log.get(&id).is_some_and(|local| {
                    authored_tombstone_wins(*clock, *by, local.updated_at, local.by)
                }) {
                    habits.time_log.remove(&id);
                    changes.deletes.push(id);
                }
            }
            crate::appdata::HabitTimeRecord::Verbatim(_) => {}
        }
    }
    changes
}

/// The typed deltas one [`fold_habits`] pass produced (the
/// [`TrackingFoldChanges`] pattern).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct HabitFoldChanges {
    /// Habits adopted wholesale, tombstoned locally, or re-homed by a
    /// board-leg win (#1766 W-3/W-4 — a re-home persists and re-emits
    /// even when no content leg adopted).
    pub upserts: Vec<crate::habit::Habit>,
}

/// The sidecar document fold for the board-level `habits` section
/// (DR-6 §4.5, recipe step 8 — the [`fold_time_entries`] shape). Keyed
/// by the habit UUID; per-row LWW on the **effective clock** (the
/// `max` of the ten contested-content clocks — the board slot excluded,
/// #1766 W-2 — the union's competition clock):
///
/// - A live `Live` row adopts **wholesale** (all fields, all clock
///   slots — the pause triple `pause_span` + `paused_until` + the ONE
///   `clocks.paused_until` leg rides it together, D20; the fold never
///   normalizes span-vs-date, the D-e6.4 fallback agreement) iff its
///   effective clock is strictly newer than local's;
///   equal/older leaves local standing — but the row's **board leg**
///   duels independently in both arms (#1766 D5.1/W-3: the strictly
///   newer `(clocks.board, by)` tuple re-homes the habit to the
///   section's board, whether the row's content won or lost). An epoch
///   row stamp never beats a real local one, and the wholesale clone
///   never clobbers a real local stamp with the row's epoch default.
///   Adoption **resurrects** a locally-deleted habit — the wire emits
///   `Live` only for a live habit, so the row is the sender's liveness
///   claim (the union's newer-live-beats-older-tombstone property,
///   fold side). A locally-unknown habit adopts
///   the row verbatim with `board` = the document's locally-bound board
///   (the fold stamps it — no `board` rides a `Live` row, D-H11).
/// - A `Tombstone` tombstones a **live** local habit iff strictly newer
///   than its `clocks.deleted`; an already-deleted local never
///   re-stamps; an unknown habit ignores it entirely — no shell
///   materialization (D-H6: a bare tombstone carries nothing to adopt).
/// - A `Moved` row re-homes a **live** local habit iff the placement
///   stamp `(clock, by)` strictly wins the board-leg duel (#1766
///   D5.2/W-4); unknown habits import nothing (no orphan — D-H6's
///   symmetry) and a tombstoned local ignores it (delete dominates a
///   concurrent move). No target-liveness validation: the sender's
///   planner validated at command time, and refusing an adoption whose
///   target row is locally stale would strand the habit (W-4).
/// - [`crate::appdata::HabitRecord::Verbatim`] rows never fold.
pub fn fold_habits(
    habits: &mut crate::habit::HabitState,
    rows: &std::collections::BTreeMap<String, crate::appdata::HabitRecord>,
    board: crate::ids::BoardId,
) -> HabitFoldChanges {
    let mut changes = HabitFoldChanges::default();
    for (key, row) in rows {
        let Ok(uuid) = uuid::Uuid::parse_str(key) else {
            continue; // an unparseable key is not an identity
        };
        let id = crate::ids::HabitId::from(uuid);
        match row {
            crate::appdata::HabitRecord::Live {
                title,
                description,
                target,
                order,
                anchor_time,
                anchor_day,
                paused_until,

                scheduled_days,
                reminder,
                clocks,
                continued_from,
                pause_span,
                by,
            } => {
                let row_clock = effective_clock_of(clocks);
                match habits.habits.get_mut(&id) {
                    // Tuple duel on the effective clock (D-BF2); the
                    // local leg is the stored slot, and the strict
                    // direction keeps local at a full-tuple tie.
                    Some(local) if (row_clock, *by) > (effective_clock(local), local.by) => {
                        // The board leg duels against the PRE-clone
                        // stamp pair (W-3's capture): the wholesale
                        // clone below replaces `clocks.board`/`by` with
                        // the row's. A win keeps the clone's row stamp
                        // and claims the section's board; a loss
                        // restores the local stamp — the row's epoch
                        // board stamp must never clobber a real one
                        // (§0b property (a)).
                        let pre_clone = (local.clocks.board, local.by);
                        let board_leg_won = board_leg_wins(clocks.board, *by, pre_clone);
                        local.title.clone_from(title);
                        local.description.clone_from(description);
                        local.target = *target;
                        local.order = *order;
                        local.anchor_time = *anchor_time;
                        local.anchor_day = *anchor_day;
                        local.paused_until = *paused_until;
                        // The pause triple rides the row wholesale
                        // (D20): span + through-date adopt together
                        // under the ONE `clocks.paused_until` leg
                        // already in the effective-clock chain — never
                        // normalized, never split (the D-e6.4 fallback
                        // agreement: a span-less row's date pause lands
                        // as-is and stays paused through the engine's
                        // date fallback).
                        local.pause_span.clone_from(pause_span);
                        local.clocks = *clocks;
                        local.by = *by;
                        // Wholesale adoption resurrects: the wire emits a
                        // `Live` row only for a live habit, so the row IS
                        // the sender's liveness claim (the union's
                        // newer-live-beats-older-tombstone property, fold
                        // side).
                        local.deleted = false;
                        if board_leg_won {
                            local.board = board;
                        } else {
                            local.clocks.board = pre_clone.0;
                        }
                        changes.upserts.push(local.clone());
                    }
                    // Local stands on content (equal/older) — the board
                    // leg still duels (W-3's lost arm, the convergence
                    // load-bearer): a strictly newer placement claim
                    // re-homes and re-emits even when no content leg
                    // adopted.
                    Some(local) => {
                        if adopt_board_leg(local, board, clocks.board, *by) {
                            changes.upserts.push(local.clone());
                        }
                    }
                    None => {
                        let adopted = crate::habit::Habit {
                            id,
                            board,
                            title: title.clone(),
                            description: description.clone(),
                            target: *target,
                            order: *order,
                            anchor_time: *anchor_time,
                            anchor_day: *anchor_day,
                            paused_until: *paused_until,

                            scheduled_days: *scheduled_days,
                            reminder: *reminder,
                            clocks: *clocks,
                            continued_from: *continued_from,
                            deleted: false,
                            by: *by,
                            pause_span: pause_span.clone(),
                        };
                        habits.habits.insert(id, adopted.clone());
                        changes.upserts.push(adopted);
                    }
                }
            }
            crate::appdata::HabitRecord::Tombstone { clock, by } => {
                if let Some(local) = habits.habits.get_mut(&id)
                    && local.is_live()
                    && (*clock, *by) > (local.clocks.deleted, local.by)
                {
                    local.deleted = true;
                    local.clocks.deleted = *clock;
                    local.by = *by;
                    changes.upserts.push(local.clone());
                }
            }
            // The move fact's application (W-4): a strictly newer
            // placement claim re-homes a live local habit; unknown
            // habits import nothing (no orphan materialization) and a
            // tombstoned local ignores the row (delete dominates a
            // concurrent move — a strictly newer `Live` row still
            // resurrects through the wholesale arm). No
            // target-liveness validation: refusing would strand the
            // habit on the devices whose target row is stale (W-4).
            crate::appdata::HabitRecord::Moved { to, clock, by } => {
                if let Some(local) = habits.habits.get_mut(&id)
                    && local.is_live()
                    && adopt_board_leg(local, *to, *clock, *by)
                {
                    changes.upserts.push(local.clone());
                }
            }
            crate::appdata::HabitRecord::Verbatim(_) => {}
        }
    }
    changes
}

/// The board-leg duel predicate (#1766 W-3b — ADR 0004's clocked-duel
/// law applied to the placement leg): the remote claim wins iff its
/// `(stamp, author)` tuple is strictly newer; a full tie keeps local.
/// `local` names the standing stamp pair to duel against, captured
/// explicitly so the wholesale-adoption arm can duel against its
/// PRE-clone pair (the clone replaces both legs).
fn board_leg_wins(
    stamp: chrono::DateTime<chrono::Utc>,
    by: Option<crate::ids::AuthorId>,
    local: (chrono::DateTime<chrono::Utc>, Option<crate::ids::AuthorId>),
) -> bool {
    (stamp, by) > local
}

/// The unified board-leg adoption triple (#1766 W-3a): claim, stamp,
/// and author write together — the stamp's author and the moved row's
/// author are the same fact (F1's `by` leg), so the duel's tiebreak
/// state must not depend on which arm adopted. The `by` write follows
/// the Tombstone arm's precedent. Returns whether the duel was won;
/// the caller pushes the upsert.
fn adopt_board_leg(
    local: &mut crate::habit::Habit,
    claim: crate::ids::BoardId,
    stamp: chrono::DateTime<chrono::Utc>,
    by: Option<crate::ids::AuthorId>,
) -> bool {
    if board_leg_wins(stamp, by, (local.clocks.board, local.by)) {
        local.board = claim;
        local.clocks.board = stamp;
        local.by = by;
        true
    } else {
        false
    }
}

/// A habit's competition clock — the same effective clock the union
/// competes rows on (`max` of the ten contested-content clock slots;
/// the tombstone slot is one of them, so a tombstoned local's delete
/// time defends; the board slot is deliberately not — the board stamp
/// duels per-leg, never in the row competition, #1766 W-2).
fn effective_clock(habit: &crate::habit::Habit) -> chrono::DateTime<chrono::Utc> {
    effective_clock_of(&habit.clocks)
}

/// The row's competition clock (the union's law, mirrored): the `max`
/// of the ten contested-content slots — deliberately **without**
/// `clocks.board`; the board stamp duels per-leg, never in the row
/// competition (#1766 W-2).
fn effective_clock_of(clocks: &crate::habit::HabitClocks) -> chrono::DateTime<chrono::Utc> {
    clocks
        .title
        .max(clocks.target)
        .max(clocks.order)
        .max(clocks.anchor_time)
        .max(clocks.description)
        .max(clocks.anchor_day)
        .max(clocks.paused_until)
        .max(clocks.scheduled_days)
        .max(clocks.reminder)
        .max(clocks.deleted)
}

/// The typed deltas one events fold pass produced (the events fold
/// and the legacy shim share the shape — D-4/D-6).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct HabitEventFoldChanges {
    /// Events adopted into `habits.events` (the persistence batch's
    /// `UpsertHabitEvent` rows).
    pub upserts: Vec<crate::habit_event::HabitEvent>,
}

/// The fold's one adoption law (D-4), shared by the events fold and
/// the legacy shim: identity is the event UUID — the only competition
/// is the tombstone slot, adopted iff the incoming `deleted` ranks
/// strictly greater under `Option<HabitEventTombstone>`'s derived
/// `Ord` (`None < Some`; `Some` compares `(at, then by)` — the
/// newest-wins max). Consequences pinned by the §2 tests: a
/// tombstone-less row can never displace a tombstoned one (no
/// resurrection); re-folding identical rows is idempotent; **no
/// clock arbitration anywhere** — `at`/`by` are never compared, the
/// uuid alone is the fact.
fn adopt_event(
    habits: &mut crate::habit::HabitState,
    event: crate::habit_event::HabitEvent,
    changes: &mut HabitEventFoldChanges,
) {
    let adopt = match habits.events.get(&event.id) {
        None => true,
        Some(local) => event.deleted > local.deleted,
    };
    if adopt {
        habits.events.insert(event.id, event);
        changes.upserts.push(event);
    }
}

/// The sidecar document fold for the board-level `habit-events`
/// section (the event-log design §4.1, #1519 chunk 4, D-4). Keyed by
/// the event UUID string; per key the [`adopt_event`] law:
///
/// - [`crate::appdata::HabitEventRecord::Verbatim`] rows never fold,
///   and neither does a row whose map key does not parse as a UUID
///   (fail-closed, the `lane_gc_old_habit_log` posture);
/// - **no habit-existence check** (D-H6 verbatim): orphan facts
///   import (persisted via `UpsertHabitEvent`), are analytically
///   inert (`participates()` re-checks membership per derivation),
///   and age out under the wire GC like any row.
pub fn fold_habit_events(
    habits: &mut crate::habit::HabitState,
    rows: &std::collections::BTreeMap<String, crate::appdata::HabitEventRecord>,
) -> HabitEventFoldChanges {
    let mut changes = HabitEventFoldChanges::default();
    for (key, row) in rows {
        let crate::appdata::HabitEventRecord::Event {
            habit,
            kind,
            at,
            by,
            deleted,
        } = row
        else {
            continue; // verbatim content never folds
        };
        let Some(id) = crate::habit_event::HabitEventId::parse(key) else {
            continue; // an unparseable key is not an event identity
        };
        adopt_event(
            habits,
            crate::habit_event::HabitEvent {
                id,
                habit: *habit,
                kind: *kind,
                at: *at,
                by: *by,
                deleted: *deleted,
            },
            &mut changes,
        );
    }
    changes
}

/// The read-side legacy shim for the board-level `habit-log` section
/// (Ruling D1's reader half, D-6): each parsed legacy row
/// synthesizes events under chunk 3's deterministic recipe —
/// [`crate::habit_event::legacy_habit_event_id`] through the domain
/// function, the namespace imported, never re-declared (one recipe,
/// two call sites: the sqlite remap and this shim). The shim **no
/// never writes log rows** — the synthesized events fold into
/// `habits.events` under the same [`adopt_event`] law, so a shim
/// re-import after the same facts arrived via the `habit-events`
/// section is idempotent (identical uuids).
///
/// Synthesis grammar: `skip == true` → one `Skip` mark (no ordinal);
/// `count >= 1` → `count` `Completion` events, ordinals `0..count`;
/// `count == 0` with no skip → nothing (row-absence expresses
/// exactly — the D24 fence's successor posture). `Verbatim` rows and
/// unparsable keys never fold. The synthesized event stamps at the
/// row clock (Ruling A1: migrated Week/Month completions render on
/// the row-clock day). No retention check here — the wire GC owns
/// the age-out (D-8).
pub fn fold_legacy_habit_log(
    habits: &mut crate::habit::HabitState,
    rows: &std::collections::BTreeMap<String, crate::appdata::HabitLogRecord>,
) -> HabitEventFoldChanges {
    let mut changes = HabitEventFoldChanges::default();
    for (key, row) in rows {
        let crate::appdata::HabitLogRecord::Entry {
            count,
            clock,
            by,
            skip,
        } = row
        else {
            continue; // verbatim content never folds
        };
        let Some(parsed) = crate::habit::HabitLogKey::parse_wire_form(key) else {
            continue;
        };
        let window_date = parsed.window.as_date();
        let mut synthesize = |ordinal: Option<u32>,
                              kind: crate::habit_event::HabitEventKind,
                              changes: &mut HabitEventFoldChanges| {
            adopt_event(
                habits,
                crate::habit_event::HabitEvent {
                    id: crate::habit_event::legacy_habit_event_id(
                        parsed.habit,
                        window_date,
                        *clock,
                        ordinal,
                    ),
                    habit: parsed.habit,
                    kind,
                    at: *clock,
                    by: *by,
                    deleted: None,
                },
                changes,
            );
        };
        if *skip {
            synthesize(
                None,
                crate::habit_event::HabitEventKind::Skip {
                    window: parsed.window,
                },
                &mut changes,
            );
        } else {
            for ordinal in 0..*count {
                synthesize(
                    Some(ordinal),
                    crate::habit_event::HabitEventKind::Completion,
                    &mut changes,
                );
            }
        }
    }
    changes
}

/// R3 — observed remote absence of a bound card: delete-wins fallback.
/// The tombstone's write time is the *observation* time (`observed_at`,
/// i.e. "now" passed in by the engine); the remote binding is cleared.
#[must_use]
pub fn tombstone_task(local: &Task, observed_at: DateTime<Utc>) -> Task {
    tracing::trace!(task_id = ?local.id, observed_at = ?observed_at, "task tombstone entry");
    let mut tombstoned = local.clone();
    tombstoned.deleted = true;
    tombstoned.clocks.deleted = max_ts(local.clocks.deleted, observed_at);
    tombstoned.remote = None;
    tombstoned.remote_seen = None;
    tombstoned.remote_baseline = None;
    tracing::debug!(
        rule = RULE_R3,
        task_id = ?local.id,
        deleted_clock = ?tombstoned.clocks.deleted,
        "task tombstoned"
    );
    tombstoned
}

/// D-3a (#130): `true` when the task holds user work the remote has
/// never observed — the delete-contention carve-out's input (R3's
/// resurrect-vs-tombstone fork). Pure; derived from entity state — no
/// persisted flag (ADR 0004's #130 amendment).
///
/// Disjunction of three clauses, each comparing a work stamp against
/// `seen = remote_seen` (the `None` fallback compares against the
/// epoch, resurrect-biased — unreachable for a bound task, defensive
/// only):
///
/// 1. any of the eleven non-`deleted` field clocks strictly newer than
///    `seen` (`deleted` is the tombstone's clock, not user work);
/// 2. any label-membership stamp strictly newer (the OR-set verbs stamp
///    only the membership, never `clocks.labels` — an `Added` *and* a
///    `Removed` both count: a removal is work the server has not seen);
/// 3. any of the task's reminder rules strictly newer (the sidecar
///    lane's user data; its document flush stamps no echo back, so this
///    clause errs toward resurrect until the card's next change — the
///    data-preserving direction, ADR 0004's accepted limitation).
///
/// A fully-synced task is `false` by construction: a drained push's
/// echo maxes all eleven field clocks and every membership stamp to
/// `>= remote_seen`.
#[must_use]
pub fn has_unsynced_work(
    task: &Task,
    reminder_rules: &BTreeMap<ReminderRuleId, ReminderRule>,
) -> bool {
    let seen = task
        .remote_seen
        .unwrap_or_else(crate::entities::BoardClocks::epoch);
    let clocks = &task.clocks;
    let field_work = [
        clocks.title,
        clocks.description,
        clocks.duedate,
        clocks.scheduled,
        clocks.done,
        clocks.position,
        clocks.effort,
        clocks.importance,
        clocks.urgency,
        clocks.recur,
        clocks.archived,
    ]
    .into_iter()
    .any(|clock| clock > seen);
    let membership_work = task
        .label_memberships
        .values()
        .any(|membership| membership.at() > seen);
    let rule_work = reminder_rules
        .values()
        .any(|rule| rule.task == task.id && rule.updated_at > seen);
    field_work || membership_work || rule_work
}

/// R-dup — one crash-window duplicate's create signature: the outbox's
/// pending `CreateTask` op (or the just-landed echo of the replayed one),
/// with the queue stamp the window clause anchors on (#150, D-5b
/// clause 2). No signatures in scope ⇒ the pass cannot fire — the
/// structural no-op is a type-level fact.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CreateSignature {
    /// The task the create op belongs to.
    pub task: TaskId,
    /// The create op's id.
    pub op: OpId,
    /// When the op entered the outbox — the window's lower anchor.
    pub queued_at: DateTime<Utc>,
    /// `true` when the create's echo landed this cycle (the replay arm:
    /// the task is bound to the *newer* card). Pending otherwise.
    pub echoed_this_cycle: bool,
}

/// R-dup — one collapse verdict: the local task, the surviving remote
/// card, every doomed card (each gets a ref-delete push), and the
/// pending create op the collapse satisfies, if any (#150, D-5c).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DuplicateCollapse {
    /// The local task the duplicate group belongs to.
    pub task: TaskId,
    /// The surviving card's remote ref (oldest member; an exact stamp
    /// tie keeps the bound card).
    pub survivor: RemoteCardRef,
    /// `false` when the survivor is the already-bound card — no rebind.
    pub rebind: bool,
    /// Every non-survivor member's ref; one ref-delete push each.
    pub doomed: Vec<RemoteCardRef>,
    /// The pending create op the collapse completes (`Some` only in the
    /// pending arm; the echo arm's op already completed in §1).
    pub satisfied_op: Option<OpId>,
}

/// The duplicate-detection window's half-width in seconds (D-5b
/// clause 3, DEC-4): generous by design — a false positive requires a
/// same-title, same-stack, content-equal card created within a minute
/// of our own create.
const DUP_WINDOW_SECS: i64 = 60;

pub(crate) fn dup_window_contains(
    stamp: DateTime<Utc>,
    queued_at: DateTime<Utc>,
    now: DateTime<Utc>,
) -> bool {
    stamp >= queued_at - chrono::Duration::seconds(DUP_WINDOW_SECS)
        && stamp <= now + chrono::Duration::seconds(DUP_WINDOW_SECS)
}

/// R-dup — detects whether one *unbound* snapshot card is a
/// crash-window duplicate of ours (#150, D-5b): pure, total, injected
/// data only. The four clauses must all hold against one matching
/// create signature; the first matching signature wins (deterministic
/// in `creates` order). `bound_card` is the matched task's bound card
/// observation when one exists in this cycle's evidence (snapshot
/// listing or this cycle's echo); a bound task without an observation
/// fails clause 3 conservatively — the next full pull retries.
///
/// Clause vocabulary: (1) same normalized title + same resolved stack;
/// (2) the create signature (this function runs per signature); (3) the
/// window `[op.queued_at − 60s, now + 60s]` on both stamps; (4) content
/// equality on the pushed shape (description, duedate, done, archived
/// always; `scheduled` only when the server's native `startdate` lane
/// was on — the create never sent it otherwise).
#[must_use]
pub fn detect_crash_window_duplicates(
    candidate: &RemoteTask,
    bound_card: Option<&RemoteTask>,
    tasks: &BTreeMap<TaskId, Task>,
    stacks: &BTreeMap<StackId, Stack>,
    creates: &[CreateSignature],
    now: DateTime<Utc>,
    native_scheduled: bool,
) -> Option<DuplicateCollapse> {
    for sig in creates {
        // A signature whose task vanished mid-cycle (a local delete racing
        // the collapse) disqualifies that signature only — later
        // signatures still get their verdict.
        let Some(local) = tasks.get(&sig.task) else {
            continue;
        };
        // Clause 1: same normalized title, same resolved stack.
        if crate::reconcile::normalized_title(&local.title)
            != crate::reconcile::normalized_title(&candidate.title)
        {
            continue;
        }
        let Some(local_stack_ref) = stacks.get(&local.stack).and_then(|s| s.remote) else {
            // An unmapped local stack fails the clause: the task could
            // not have pushed, so it has no crash window.
            continue;
        };
        if local_stack_ref.stack != candidate.stack || local_stack_ref.board != candidate.id.board {
            continue;
        }
        // Clause 4: byte-ours content equality (title is clause 1's job;
        // order and labels are excluded — DEC-8).
        let content_equal = local.description == candidate.description
            && local.duedate == candidate.duedate
            && local.done == candidate.done
            && local.archived == candidate.archived
            && (local.scheduled == candidate.scheduled || !native_scheduled);
        if !content_equal {
            continue;
        }
        // Clause 3: the window, on the candidate's stamp and — when the
        // task is bound — the bound card's stamp too.
        if !dup_window_contains(candidate.created_at, sig.queued_at, now) {
            continue;
        }
        let bound_member = match (&local.remote, bound_card) {
            (Some(ref_), Some(obs)) => {
                if obs.id != *ref_ || !dup_window_contains(obs.created_at, sig.queued_at, now) {
                    continue;
                }
                Some((obs.id, obs.created_at))
            }
            (Some(_), None) => continue, // conservative: no bound observation
            (None, _) => None,
        };
        // Clause 2 holds by construction: the caller passes only
        // in-scope create signatures (pending or echoed this cycle).
        let satisfied_op = (!sig.echoed_this_cycle).then_some(sig.op);
        return Some(crate::merge::collapse_for_task(
            sig.task,
            bound_member,
            vec![(candidate.id, candidate.created_at)],
            satisfied_op,
        ));
    }
    None
}

/// R-dup — group formation + survivorship for one task's duplicate
/// group (#150, D-5c, DEC-5/DEC-10): the **oldest** member survives (it
/// owns any remote-side history the crash window could not have), an
/// exact stamp tie keeps the **bound** card (no rebind churn for an
/// undecidable order), and every other member is doomed. Deterministic
/// under candidate arrival order — the fold's inputs carry their own
/// stamps, not their positions.
///
/// A candidate whose ref **equals** the bound member's ref is a
/// structural no-op (#856): it is dropped from the group before
/// survivorship, so the bound member survives, `rebind` stays false,
/// and `doomed` is empty — the stamp-based oldest-survivor rule (DEC-5)
/// applies to *distinct* cards only, never to a rewind of the task's
/// own binding.
///
/// # Panics
///
/// Never with a non-empty group (the pipeline only forms verdicts over
/// observed members); an empty `candidates` without `bound` has no
/// survivor and panics — a caller contract, not an input-validation
/// surface.
#[must_use]
pub fn collapse_for_task(
    task: TaskId,
    bound: Option<(RemoteCardRef, DateTime<Utc>)>,
    candidates: Vec<(RemoteCardRef, DateTime<Utc>)>,
    satisfied_op: Option<OpId>,
) -> DuplicateCollapse {
    // (ref, stamp, is_bound): on equal stamps the bound member sorts first.
    // Same-ref candidates are dropped pre-fold (#856): they carry no
    // duplication to resolve, and letting one win on an older stamp would
    // rebind the task to the ref it is already bound to, rewinding
    // `remote_seen`.
    let mut members: Vec<(RemoteCardRef, DateTime<Utc>, bool)> = candidates
        .into_iter()
        .filter(|(ref_, _)| {
            bound
                .as_ref()
                .is_none_or(|(bound_ref, _)| ref_ != bound_ref)
        })
        .map(|(ref_, stamp)| (ref_, stamp, false))
        .collect();
    if let Some((ref_, stamp)) = bound {
        members.push((ref_, stamp, true));
    }
    let &(survivor, _, survivor_is_bound) = members
        .iter()
        // `(stamp, !is_bound)`: on an exact stamp tie the bound member
        // sorts first (DEC-5 — no rebind churn for an undecidable order).
        .min_by(|a, b| (a.1, !a.2).cmp(&(b.1, !b.2)))
        .expect("a collapse group has at least one member");
    let doomed: Vec<RemoteCardRef> = members
        .iter()
        .filter(|(ref_, _, _)| *ref_ != survivor)
        .map(|(ref_, _, _)| *ref_)
        .collect();
    tracing::debug!(
        rule = RULE_R_DUP,
        task_id = ?task,
        survivor = ?survivor,
        doomed = doomed.len(),
        satisfied_op = ?satisfied_op,
        "crash-window duplicate collapse formed"
    );
    DuplicateCollapse {
        task,
        survivor,
        rebind: !survivor_is_bound,
        doomed,
        satisfied_op,
    }
}

/// R-dup — rebinds the local task to the surviving older card: the
/// binding trio writes (ref, `remote_seen`, baseline refresh — D-1c's
/// every-adoption-point rule) and **nothing else**. Content equality
/// was clause 4's job; the survivor's labels/order land via the next
/// pull's R4 compare, where a tie keeps local (the pushed truth).
#[must_use]
pub fn rebind_task_to_survivor(local: &Task, survivor: &RemoteTask) -> Task {
    let mut rebinded = local.clone();
    rebinded.remote = Some(survivor.id);
    rebinded.remote_seen = Some(survivor.last_modified);
    rebinded.remote_baseline = Some(crate::entities::RemoteTaskBaseline::of(survivor));
    tracing::debug!(
        rule = RULE_R_DUP,
        task_id = ?local.id,
        survivor = ?survivor.id,
        remote_seen = ?survivor.last_modified,
        "task rebound to the surviving card"
    );
    rebinded
}

/// The fold-time series dedup's rule tag (§3.6, D-C7): one traced fact
/// per applied collapse, never a broadcast — the spawn race is ours.
pub(crate) const RULE_R_RECUR_DUP: &str = "R-recur-dup";

/// One series-twin group's verdict (§3.6, D-C7): the older-created task
/// survives, every other member of the group is doomed (neutralized as
/// a ref-less tombstone by the applying pass).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeriesTwinCollapse {
    /// The group's survivor — the minimum `TaskId`, and v7 ids are
    /// time-ordered, so the minimum is the older-created task.
    pub survivor: TaskId,
    /// Every non-survivor member, ascending.
    pub doomed: Vec<TaskId>,
}

/// The fold-time dedup predicate (§3.6, property 7): groups live, open,
/// recur-bearing tasks by `(rule.series, reference local date)`; any
/// group with ≥ 2 members is a spawn race. Pure, total, injected data
/// only. The reference date derives through [`crate::recur::
/// roll_reference_date`] — the roll's exact derivation, one date
/// vocabulary — and a dateless task is unkeyed: it joins no group and
/// can never trigger. Output is group-key ascending, deterministic
/// under input order.
#[must_use]
pub fn detect_series_twins(
    tasks: &BTreeMap<TaskId, Task>,
    day: crate::days::DayCalendar,
) -> Vec<SeriesTwinCollapse> {
    use std::collections::BTreeMap as Groups;
    let mut groups: Groups<(crate::ids::SeriesId, chrono::NaiveDate), Vec<TaskId>> = Groups::new();
    for (id, task) in tasks {
        // Structural membership only: live, open, recur-bearing. A done
        // task is a settled occurrence; a tombstoned one no longer
        // exists — neither is ever a twin candidate (D-5's false-
        // positive class, kept out structurally).
        if !task.is_live() || task.done.is_some() {
            continue;
        }
        let Some(rule) = &task.recur else {
            continue;
        };
        let Some(date) = crate::recur::roll_reference_date(task, day) else {
            continue; // dateless: unkeyed (never groupable)
        };
        groups.entry((rule.series, date)).or_default().push(*id);
    }
    groups
        .into_values()
        .filter_map(|mut members| {
            if members.len() < 2 {
                return None;
            }
            members.sort_unstable();
            let survivor = members[0];
            let doomed = members[1..].to_vec();
            Some(SeriesTwinCollapse { survivor, doomed })
        })
        .collect()
}

/// The fold-time series dedup's survivor merge (§3.6): the survivor
/// absorbs the doomed twin field-wise under LWW clocks (ties to the
/// doomed row — the pair-merge's read-result convention), label
/// memberships OR-set fold key-by-key — and keeps its own identity and
/// binding trio: the first spawn owns any remote history the race
/// window could not have (D-5c).
#[must_use]
pub fn series_survivor_merge(survivor: &Task, doomed: &Task) -> Task {
    let mut merged =
        crate::reconcile::merge_task_pair(survivor, doomed, crate::reconcile::DeletedDuel::Absorb);
    // `merge_task_pair` fixes the binding from its *bound* argument (the
    // doomed row here); the survivor's own remote history persists.
    merged.remote = survivor.remote;
    merged.remote_seen = survivor.remote_seen;
    merged.remote_baseline.clone_from(&survivor.remote_baseline);
    merged
}

/// R9a/R9b — unconditional echo adoption after a create/update push. The
/// server normalizes what we just wrote, so values are taken from the
/// echo as-is (NOT LWW) and clocks advance to
/// `max(local, echo.last_modified)` — a seconds-resolution echo can never
/// be "newer" than the just-made local edit, yet its normalization must
/// land.
#[must_use]
pub fn adopt_task_after_push(
    local: &Task,
    echo: &RemoteTask,
    ctx: &RemoteIndex,
    native_scheduled: bool,
) -> Task {
    let lm = echo.last_modified;
    tracing::trace!(
        task_id = ?local.id,
        card = ?echo.id,
        echo_ts = ?lm,
        title = %echo.title,
        "task echo entry"
    );
    let stack_fallback = resolve_local_stack(ctx, echo.id.board, echo.stack).is_none();
    tracing::debug!(
        rule = RULE_R9,
        task_id = ?local.id,
        stack_fallback,
        "task echo adopted"
    );
    // The echo-path half of D-V2's invariant: while the flag is false,
    // the echo's `startdate` is null *because our own capability-gated
    // write sent null* — adopting it (with its clock advanced) would
    // clobber local `scheduled` on every full-send card push echo.
    // The echo-path clobber hazard: value and clock both keep the
    // local truth while the flag is false.
    let (echo_scheduled, echo_scheduled_clock) = if native_scheduled {
        (echo.scheduled, max_ts(local.clocks.scheduled, lm))
    } else {
        (local.scheduled, local.clocks.scheduled)
    };
    Task {
        id: local.id,
        remote: Some(echo.id),
        title: echo.title.clone(),
        description: echo.description.clone(),
        duedate: echo.duedate,
        scheduled: echo_scheduled,
        done: echo.done,
        stack: resolve_local_stack(ctx, echo.id.board, echo.stack).unwrap_or(local.stack),
        order: echo.order,
        // The echo is our own PUT's response: its label set is a whole
        // live-set observation, translated never to forget a removal
        // (the no-flap rule, #129).
        label_memberships: adopt_echo_memberships(
            &local.label_memberships,
            &map_remote_labels(ctx, echo.id.board, &echo.labels),
            lm,
        ),
        effort: None,
        importance: None,
        urgency: None,
        recur: None,
        kind: crate::entities::TaskKind::Standard,

        archived: echo.archived,
        deleted: false,
        clocks: crate::entities::TaskClocks {
            title: max_ts(local.clocks.title, lm),
            description: max_ts(local.clocks.description, lm),
            duedate: max_ts(local.clocks.duedate, lm),
            scheduled: echo_scheduled_clock,
            done: max_ts(local.clocks.done, lm),
            position: max_ts(local.clocks.position, lm),
            effort: max_ts(local.clocks.effort, lm),
            importance: max_ts(local.clocks.importance, lm),
            urgency: max_ts(local.clocks.urgency, lm),
            recur: max_ts(local.clocks.recur, lm),
            kind: max_ts(local.clocks.kind, lm),
            archived: max_ts(local.clocks.archived, lm),
            deleted: max_ts(local.clocks.deleted, lm),
        },
        // Push-echo adoption: the echo is our own write coming back —
        // authorship is carried through unchanged (the paired-write
        // rule's echo leg).
        authors: local.authors,
        remote_seen: Some(lm),
        // The server-normalized echo values are the next pull's diff
        // reference (the baseline-drift guard, design §5).
        remote_baseline: Some(RemoteTaskBaseline::of(echo)),
    }
}

/// R9c — the delete push was accepted: finalize the tombstone, clear the
/// remote binding. The next pull cannot resurrect: the tombstone clock is
/// `>=` any stale listing entry (cache-lag safe by construction).
#[must_use]
pub fn finalize_pushed_task_delete(local: &Task) -> Task {
    tracing::trace!(task_id = ?local.id, "task delete finalize entry");
    let mut finalized = local.clone();
    finalized.deleted = true;
    finalized.remote = None;
    finalized.remote_seen = None;
    finalized.remote_baseline = None;
    tracing::debug!(rule = RULE_R9, task_id = ?local.id, "pushed task delete finalized");
    finalized
}

/// R6 — merge a bound stack against a changed remote entry. The remote
/// `deleted_at` is a timestamped fact and LWWs against the local
/// tombstone clock exactly like the card `deleted` field (R5).
#[must_use]
pub fn merge_stack(local: &Stack, remote: &RemoteStack) -> Stack {
    let ts_r = remote.last_modified;
    tracing::trace!(
        stack_id = ?local.id,
        stack = ?remote.id,
        remote_ts = ?ts_r,
        remote_seen = ?local.remote_seen,
        title = %local.title,
        "stack merge entry"
    );
    let mut merged = local.clone();

    let title_remote_wins =
        authored_remote_wins(ts_r, None, local.clocks.title, local.authors.title);
    if title_remote_wins {
        merged.title.clone_from(&remote.title);
        merged.clocks.title = ts_r;
        merged.authors.title = None;
    }
    let order_remote_wins =
        authored_remote_wins(ts_r, None, local.clocks.order, local.authors.order);
    if order_remote_wins {
        merged.order = remote.order;
        merged.clocks.order = ts_r;
        merged.authors.order = None;
    }
    // No local archived commands yet: adopt remote content on change.
    merged.archived = remote.archived;

    // The local side defends with its latest local activity: a rename
    // newer than the remote delete stamp keeps the stack live (worked
    // example 5), while an untouched stack loses to the delete.
    let local_latest = max_ts(
        max_ts(local.clocks.title, local.clocks.order),
        local.clocks.deleted,
    );
    let (remote_delete_wins, resurrected) = apply_remote_soft_delete(
        &mut merged.deleted,
        &mut merged.clocks.deleted,
        &mut merged.authors.deleted,
        local_latest,
        local.deleted,
        local.clocks.deleted,
        remote.deleted_at,
        ts_r,
    );

    tracing::debug!(
        rule = RULE_R6,
        stack_id = ?local.id,
        remote_ts = ?ts_r,
        title_remote_wins,
        order_remote_wins,
        remote_delete_wins,
        resurrected,
        "stack field verdicts"
    );

    merged.remote = Some(remote.id);
    merged.remote_seen = Some(ts_r);
    merged
}

/// R5/R6 soft-delete defense shared by stacks and labels: decide the
/// tombstone outcome from the local side's latest activity, the remote
/// soft-delete stamp, and the remote entity stamp. Returns `None` when
/// the local `deleted` flag and clock must stay untouched; otherwise the
/// new `(deleted, deleted-clock)` pair.
fn soft_delete_verdict(
    local_latest: DateTime<Utc>,
    local_deleted: bool,
    local_deleted_clock: DateTime<Utc>,
    remote_deleted_at: Option<DateTime<Utc>>,
    ts_r: DateTime<Utc>,
) -> Option<(bool, DateTime<Utc>)> {
    match remote_deleted_at {
        Some(deleted_at) if remote_wins(deleted_at, local_latest) => Some((true, deleted_at)),
        _ if local_deleted && remote_wins(ts_r, local_deleted_clock) => Some((false, ts_r)),
        _ => None,
    }
}

/// Applies the [`soft_delete_verdict`] outcome to the merged entity's
/// `deleted` flag and clock, and expands it into the two verdict facts
/// the R6 debug events report: `(remote_delete_wins, resurrected)`.
#[allow(clippy::too_many_arguments)] // one field's full duel inputs, in entity order
fn apply_remote_soft_delete(
    merged_deleted: &mut bool,
    merged_deleted_clock: &mut DateTime<Utc>,
    merged_deleted_author: &mut Option<crate::ids::AuthorId>,
    local_latest: DateTime<Utc>,
    local_deleted: bool,
    local_deleted_clock: DateTime<Utc>,
    remote_deleted_at: Option<DateTime<Utc>>,
    ts_r: DateTime<Utc>,
) -> (bool, bool) {
    match soft_delete_verdict(
        local_latest,
        local_deleted,
        local_deleted_clock,
        remote_deleted_at,
        ts_r,
    ) {
        Some((deleted, clock)) => {
            *merged_deleted = deleted;
            *merged_deleted_clock = clock;
            // The verdict's stamp is the remote observation (the
            // authorless lane): the tombstone/resurrection clock never
            // moves without its author slot clearing.
            *merged_deleted_author = None;
            (deleted, !deleted)
        }
        None => (false, false),
    }
}

/// R1 for stacks: adopt a remotely-created stack under a fresh local id.
#[must_use]
pub fn adopt_remote_stack(remote: &RemoteStack, id: StackId, board: crate::ids::BoardId) -> Stack {
    tracing::trace!(
        stack_id = ?id,
        stack = ?remote.id,
        board_id = ?board,
        remote_ts = ?remote.last_modified,
        title = %remote.title,
        "stack adopt entry"
    );
    tracing::debug!(
        rule = RULE_R1,
        stack_id = ?id,
        adopted_tombstoned = remote.deleted_at.is_some(),
        "stack adopted"
    );
    Stack {
        id,
        remote: Some(remote.id),
        board,
        title: remote.title.clone(),
        order: remote.order,
        archived: remote.archived,
        deleted: remote.deleted_at.is_some(),
        clocks: crate::entities::StackClocks {
            title: remote.last_modified,
            order: remote.last_modified,
            deleted: remote.deleted_at.unwrap_or(remote.last_modified),
        },
        authors: crate::entities::StackAuthors::default(),
        remote_seen: Some(remote.last_modified),
    }
}

/// R9a for stacks: unconditional echo adoption after create/rename push.
#[must_use]
pub fn adopt_stack_after_push(local: &Stack, echo: &RemoteStack) -> Stack {
    let lm = echo.last_modified;
    tracing::trace!(
        stack_id = ?local.id,
        stack = ?echo.id,
        echo_ts = ?lm,
        title = %echo.title,
        "stack echo entry"
    );
    tracing::debug!(rule = RULE_R9, stack_id = ?local.id, "stack echo adopted");
    Stack {
        id: local.id,
        remote: Some(echo.id),
        board: local.board,
        title: echo.title.clone(),
        order: echo.order,
        archived: echo.archived,
        deleted: false,
        clocks: crate::entities::StackClocks {
            title: max_ts(local.clocks.title, lm),
            order: max_ts(local.clocks.order, lm),
            deleted: max_ts(local.clocks.deleted, lm),
        },
        // Push-echo adoption: authorship carried through unchanged.
        authors: local.authors,
        remote_seen: Some(lm),
    }
}

/// R6 — merge a bound label against a changed remote entry.
#[must_use]
pub fn merge_label(local: &Label, remote: &RemoteLabel) -> Label {
    let ts_r = remote.last_modified;
    tracing::trace!(
        label_id = ?local.id,
        label = ?remote.id,
        remote_ts = ?ts_r,
        remote_seen = ?local.remote_seen,
        title = %local.title,
        "label merge entry"
    );
    let mut merged = local.clone();

    let title_remote_wins =
        authored_remote_wins(ts_r, None, local.clocks.title, local.authors.title);
    if title_remote_wins {
        merged.title.clone_from(&remote.title);
        merged.clocks.title = ts_r;
        merged.authors.title = None;
    }
    let color_remote_wins =
        authored_remote_wins(ts_r, None, local.clocks.color, local.authors.color);
    if color_remote_wins {
        merged.color = crate::entities::Color::new(remote.color.clone());
        merged.clocks.color = ts_r;
        merged.authors.color = None;
    }

    // Same defense as stacks: the latest local activity beats an older
    // remote soft delete.
    let local_latest = max_ts(
        max_ts(local.clocks.title, local.clocks.color),
        local.clocks.deleted,
    );
    let (remote_delete_wins, resurrected) = apply_remote_soft_delete(
        &mut merged.deleted,
        &mut merged.clocks.deleted,
        &mut merged.authors.deleted,
        local_latest,
        local.deleted,
        local.clocks.deleted,
        remote.deleted_at,
        ts_r,
    );

    tracing::debug!(
        rule = RULE_R6,
        label_id = ?local.id,
        remote_ts = ?ts_r,
        title_remote_wins,
        color_remote_wins,
        remote_delete_wins,
        resurrected,
        "label field verdicts"
    );

    merged.remote = Some(remote.id);
    merged.remote_seen = Some(ts_r);
    merged
}

/// R1 for labels: adopt a remotely-created label under a fresh local id.
#[must_use]
pub fn adopt_remote_label(remote: &RemoteLabel, id: LabelId, board: crate::ids::BoardId) -> Label {
    tracing::trace!(
        label_id = ?id,
        label = ?remote.id,
        board_id = ?board,
        remote_ts = ?remote.last_modified,
        title = %remote.title,
        "label adopt entry"
    );
    tracing::debug!(rule = RULE_R1, label_id = ?id, "label adopted");
    Label {
        id,
        remote: Some(remote.id),
        board,
        title: remote.title.clone(),
        color: crate::entities::Color::new(remote.color.clone()),
        deleted: remote.deleted_at.is_some(),
        clocks: crate::entities::LabelClocks {
            title: remote.last_modified,
            color: remote.last_modified,
            deleted: remote.deleted_at.unwrap_or(remote.last_modified),
        },
        authors: crate::entities::LabelAuthors::default(),
        remote_seen: Some(remote.last_modified),
    }
}

/// R9a for labels: unconditional echo adoption after create/update push.
#[must_use]
pub fn adopt_label_after_push(local: &Label, echo: &RemoteLabel) -> Label {
    let lm = echo.last_modified;
    tracing::trace!(
        label_id = ?local.id,
        label = ?echo.id,
        echo_ts = ?lm,
        title = %echo.title,
        "label echo entry"
    );
    tracing::debug!(rule = RULE_R9, label_id = ?local.id, "label echo adopted");
    Label {
        id: local.id,
        remote: Some(echo.id),
        board: local.board,
        title: echo.title.clone(),
        color: crate::entities::Color::new(echo.color.clone()),
        deleted: false,
        clocks: crate::entities::LabelClocks {
            title: max_ts(local.clocks.title, lm),
            color: max_ts(local.clocks.color, lm),
            deleted: max_ts(local.clocks.deleted, lm),
        },
        // Push-echo adoption: authorship carried through unchanged.
        authors: local.authors,
        remote_seen: Some(lm),
    }
}

/// R6 for boards, whole-entity: adopt changed remote board content
/// whenever it is strictly newer than `remote_seen`. Every editable
/// field then defends its local write through [`merge_board`]'s
/// per-field verdicts (ADR 0004, 2026-10-18 amendment).
///
/// Callers of board pulls go through [`merge_board`], which wraps this
/// result with the field-wise title defense (`BoardClocks.title`); this
/// function alone is the freshness gate every board field shares.
#[must_use]
pub fn adopt_board_if_newer(local: &Board, remote: &RemoteBoard) -> Board {
    tracing::trace!(
        board_id = ?local.id,
        remote_board = ?remote.id,
        remote_ts = ?remote.last_modified,
        remote_seen = ?local.remote_seen,
        title = %local.title,
        "board freshness-gate entry"
    );
    let fresher = remote_wins(
        remote.last_modified,
        local.remote_seen.unwrap_or_else(utc_min),
    );
    if !fresher {
        tracing::debug!(rule = RULE_R6, board_id = ?local.id, outcome = "kept_not_newer", "board kept, remote not newer");
        return local.clone();
    }
    tracing::debug!(rule = RULE_R6, board_id = ?local.id, outcome = "adopted", "board adopted");
    Board {
        id: local.id,
        // The binding is identity, not content: the merge never changes
        // *which* remote board (and owning connector) a local board is
        // bound to — the snapshot came from that very board.
        remote: local.remote.clone(),
        title: remote.title.clone(),
        color: crate::entities::Color::new(remote.color.clone()),
        archived: remote.archived,
        deleted: remote.deleted_at.is_some(),
        clocks: crate::entities::BoardClocks {
            title: remote.last_modified,
            color: remote.last_modified,
            archived: remote.last_modified,
            deleted: remote.last_modified,
        },
        authors: crate::entities::BoardAuthors::default(),
        remote_seen: Some(remote.last_modified),
    }
}

/// R6 for boards, title-wise: the whole-entity freshness gate and every
/// field of [`adopt_board_if_newer`], except the title, which is
/// field-wise by the [`merge_stack`] rule — a local rename keeps its
/// title until a strictly newer remote write lands (never-renamed boards
/// carry the epoch clock, so they behave exactly as before).
#[must_use]
pub fn merge_board(local: &Board, remote: &RemoteBoard) -> Board {
    let ts_r = remote.last_modified;
    tracing::trace!(
        board_id = ?local.id,
        remote_board = ?remote.id,
        remote_ts = ?ts_r,
        title = %local.title,
        "board merge entry"
    );
    let mut merged = adopt_board_if_newer(local, remote);

    // Per-field LWW verdicts (the 2026-10-18 amendment): each editable
    // field keeps its local value unless the remote stamp is strictly
    // newer. Epoch clocks (never locally written) always lose — pre-clock
    // rows keep the remote-wins behavior bit-for-bit.
    let title_wins = authored_remote_wins(ts_r, None, local.clocks.title, local.authors.title);
    if !title_wins {
        merged.title.clone_from(&local.title);
        merged.clocks.title = local.clocks.title;
        merged.authors.title = local.authors.title;
    }
    let color_wins = authored_remote_wins(ts_r, None, local.clocks.color, local.authors.color);
    if !color_wins {
        merged.color = local.color.clone();
        merged.clocks.color = local.clocks.color;
        merged.authors.color = local.authors.color;
    }
    let archived_wins =
        authored_remote_wins(ts_r, None, local.clocks.archived, local.authors.archived);
    if !archived_wins {
        merged.archived = local.archived;
        merged.clocks.archived = local.clocks.archived;
        merged.authors.archived = local.authors.archived;
    }

    // The tombstone defense: a locally-deleted board is never resurrected
    // by pulled live content (no restore verb exists); a strictly newer
    // remote delete stamp only advances the tombstone's clock (clearing
    // its author slot — the stamp is the authorless observation).
    if local.deleted {
        let remote_deleted_at = remote.deleted_at.unwrap_or(ts_r);
        merged.deleted = true;
        merged.clocks.deleted = max_ts(local.clocks.deleted, remote_deleted_at);
        if remote_deleted_at > local.clocks.deleted {
            merged.authors.deleted = None;
        } else {
            merged.authors.deleted = local.authors.deleted;
        }
    }

    tracing::debug!(
        rule = RULE_R6,
        board_id = ?local.id,
        remote_ts = ?ts_r,
        title_wins,
        color_wins,
        archived_wins,
        local_tombstone_stands = local.deleted,
        "board field verdicts"
    );
    merged
}

/// R9a for boards: unconditional echo adoption after a rename push
/// (mirrors [`adopt_stack_after_push`]).
#[must_use]
pub fn adopt_board_after_push(local: &Board, echo: &RemoteBoard) -> Board {
    let lm = echo.last_modified;
    tracing::trace!(
        board_id = ?local.id,
        remote_board = ?echo.id,
        echo_ts = ?lm,
        title = %echo.title,
        "board echo entry"
    );
    tracing::debug!(rule = RULE_R9, board_id = ?local.id, "board echo adopted");
    Board {
        id: local.id,
        // Binding preservation, same rule as the pull merges: an echo is
        // this board's own write coming back.
        remote: local.remote.clone(),
        title: echo.title.clone(),
        color: crate::entities::Color::new(echo.color.clone()),
        archived: echo.archived,
        deleted: false,
        clocks: crate::entities::BoardClocks {
            title: max_ts(local.clocks.title, lm),
            color: max_ts(local.clocks.color, lm),
            archived: max_ts(local.clocks.archived, lm),
            deleted: max_ts(local.clocks.deleted, lm),
        },
        // Push-echo adoption: authorship carried through unchanged.
        authors: local.authors,
        remote_seen: Some(lm),
    }
}

/// R9c for boards: the delete push was accepted — the tombstone stands
/// (a delete echo must never adopt `deleted: false`), the deleted clock
/// advances to `max(local, echo.last_modified)`, and the binding clears.
/// The next pull cannot resurrect (the deleted-clock defense, D7/R1
/// guard). Never reuse [`adopt_board_after_push`] for a delete.
#[must_use]
pub fn adopt_board_after_delete_push(local: &Board, echo: &RemoteBoard) -> Board {
    let lm = echo.last_modified;
    tracing::trace!(
        board_id = ?local.id,
        remote_board = ?echo.id,
        echo_ts = ?lm,
        "board delete echo entry"
    );
    tracing::debug!(rule = RULE_R9, board_id = ?local.id, "board delete echo adopted");
    Board {
        id: local.id,
        remote: None,
        title: echo.title.clone(),
        color: crate::entities::Color::new(echo.color.clone()),
        archived: echo.archived,
        deleted: true,
        clocks: crate::entities::BoardClocks {
            title: max_ts(local.clocks.title, lm),
            color: max_ts(local.clocks.color, lm),
            archived: max_ts(local.clocks.archived, lm),
            deleted: max_ts(local.clocks.deleted, lm),
        },
        // Push-echo adoption: authorship carried through unchanged.
        authors: local.authors,
        remote_seen: Some(lm),
    }
}

/// R1 for boards: adopt a remotely-created board under a fresh local id.
#[must_use]
pub fn adopt_remote_board(
    remote: &RemoteBoard,
    connector: crate::ids::ConnectorId,
    id: crate::ids::BoardId,
) -> Board {
    tracing::trace!(
        board_id = ?id,
        connector = %connector,
        remote_board = ?remote.id,
        remote_ts = ?remote.last_modified,
        title = %remote.title,
        "board adopt entry"
    );
    tracing::debug!(rule = RULE_R1, board_id = ?id, "board adopted");
    Board {
        id,
        remote: Some(crate::ids::RemoteBoardBinding {
            connector,
            board: remote.id,
        }),
        title: remote.title.clone(),
        color: crate::entities::Color::new(remote.color.clone()),
        archived: remote.archived,
        deleted: remote.deleted_at.is_some(),
        clocks: crate::entities::BoardClocks {
            title: remote.last_modified,
            color: remote.last_modified,
            archived: remote.last_modified,
            deleted: remote.last_modified,
        },
        authors: crate::entities::BoardAuthors::default(),
        remote_seen: Some(remote.last_modified),
    }
}

/// R3/R6 for boards — observed remote absence of a bound board (or a
/// local rename push that must be finalized): tombstone it.
#[must_use]
pub fn tombstone_board(local: &Board, _observed_at: DateTime<Utc>) -> Board {
    tracing::trace!(board_id = ?local.id, "board tombstone entry");
    let mut b = local.clone();
    b.deleted = true;
    b.remote = None;
    b.remote_seen = None;
    tracing::debug!(rule = RULE_R3, board_id = ?local.id, "board tombstoned");
    b
}

/// R3/R6 for stacks — observed remote absence of a bound stack (or a
/// local delete push that must be finalized): tombstone it. The
/// tombstone's write time never moves backwards; the remote binding is
/// cleared.
#[must_use]
pub fn tombstone_stack(local: &Stack, observed_at: DateTime<Utc>) -> Stack {
    tracing::trace!(stack_id = ?local.id, observed_at = ?observed_at, "stack tombstone entry");
    let mut s = local.clone();
    s.deleted = true;
    s.clocks.deleted = max_ts(local.clocks.deleted, observed_at);
    // The stamp is the authorless observation: the slot clears with it.
    if observed_at > local.clocks.deleted {
        s.authors.deleted = None;
    }
    s.remote = None;
    s.remote_seen = None;
    tracing::debug!(
        rule = RULE_R3,
        stack_id = ?local.id,
        deleted_clock = ?s.clocks.deleted,
        "stack tombstoned"
    );
    s
}

/// R3/R6 for labels — observed remote absence of a bound label (or a
/// local delete push that must be finalized): tombstone it. The
/// tombstone's write time never moves backwards; the remote binding is
/// cleared.
#[must_use]
pub fn tombstone_label(local: &Label, observed_at: DateTime<Utc>) -> Label {
    tracing::trace!(label_id = ?local.id, observed_at = ?observed_at, "label tombstone entry");
    let mut l = local.clone();
    l.deleted = true;
    l.clocks.deleted = max_ts(local.clocks.deleted, observed_at);
    // The stamp is the authorless observation: the slot clears with it.
    if observed_at > local.clocks.deleted {
        l.authors.deleted = None;
    }
    l.remote = None;
    l.remote_seen = None;
    tracing::debug!(
        rule = RULE_R3,
        label_id = ?local.id,
        deleted_clock = ?l.clocks.deleted,
        "label tombstoned"
    );
    l
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::merge_testutil::*;
    use crate::reminders::Insistence;
    use crate::test_support;
    use proptest::prelude::*;
    use std::collections::BTreeSet;

    fn ts_millis(secs: i64) -> i64 {
        secs
    }

    /// A local board row in `merge_testutil`'s fixture shape.
    fn local_board() -> Board {
        crate::merge_testutil::base_board()
    }

    #[test]
    fn every_board_merge_path_preserves_a_non_default_binding_tag() {
        // The binding is identity: a board tagged for a connector that is
        // not the default keeps that tag through every merge path — none
        // of them re-mints (D-8's preserve rule).
        let tag = crate::ids::ConnectorId::from("work");
        let binding = crate::ids::RemoteBoardBinding {
            connector: tag,
            board: board(REMOTE_BOARD_NUM),
        };
        let mut local = local_board();
        local.remote = Some(binding.clone());

        let remote = remote_board(REMOTE_BOARD_NUM, BASE + 120);
        assert_eq!(
            adopt_board_if_newer(&local, &remote).remote,
            Some(binding.clone())
        );
        assert_eq!(merge_board(&local, &remote).remote, Some(binding.clone()));
        assert_eq!(
            adopt_board_after_push(&local, &remote).remote,
            Some(binding.clone())
        );
        // The delete push is the one path that *clears* (finalize): its
        // clearing is asserted by its own test above.
    }

    #[test]
    fn scheduled_merges_per_field_lww_both_directions() {
        // D-F2 branch A: `scheduled` rides the native `startdate` slot,
        // so its verdict is duedate's twin — remote strictly newer
        // adopts, local strictly newer stands (entity-stamp basis).
        let ctx = RemoteIndex::default();

        // Remote newer ⇒ adopt remote value, stamp ts_r.
        let mut local = bound_task(1);
        local.scheduled = Some(ts(BASE - 120));
        local.clocks.scheduled = ts(BASE - 120);
        let mut remote = remote_task(1, 1, BASE + 300);
        remote.scheduled = Some(ts(BASE + 240));
        let merged = merge_task(&local, &remote, &ctx, true);
        assert_eq!(merged.scheduled, Some(ts(BASE + 240)));
        assert_eq!(merged.clocks.scheduled, ts(BASE + 300));

        // Local newer ⇒ local stands.
        let mut local = bound_task(1);
        local.scheduled = Some(ts(BASE + 400));
        local.clocks.scheduled = ts(BASE + 400);
        let mut remote = remote_task(1, 1, BASE + 300);
        remote.scheduled = Some(ts(BASE + 240));
        let merged = merge_task(&local, &remote, &ctx, true);
        assert_eq!(merged.scheduled, Some(ts(BASE + 400)));
        assert_eq!(merged.clocks.scheduled, ts(BASE + 400));
    }

    #[test]
    fn adopt_remote_task_carries_scheduled_with_the_entity_stamp() {
        let mut remote = remote_task(1, 1, BASE + 300);
        remote.scheduled = Some(ts(BASE + 60));
        let mut ctx = RemoteIndex::default();
        ctx.stack_by_ref
            .insert(stack_ref(1), StackId::from(uuid::Uuid::from_u128(701)));
        let id = TaskId::from(uuid::Uuid::from_u128(77));
        let adopted = adopt_remote_task(&remote, id, &ctx).expect("stack resolves");
        assert_eq!(adopted.scheduled, Some(ts(BASE + 60)));
        assert_eq!(adopted.clocks.scheduled, ts(BASE + 300));
    }

    #[test]
    fn adopt_task_after_push_takes_the_echo_value_with_the_max_clock() {
        let ctx = RemoteIndex::default();
        let mut local = bound_task(1);
        local.scheduled = Some(ts(BASE - 120));
        local.clocks.scheduled = ts(BASE - 120);
        let mut echo = remote_task(1, 1, BASE + 300);
        echo.scheduled = Some(ts(BASE - 120)); // server normalization echo
        let adopted = adopt_task_after_push(&local, &echo, &ctx, true);
        assert_eq!(adopted.scheduled, Some(ts(BASE - 120)));
        assert_eq!(
            adopted.clocks.scheduled,
            ts(BASE + 300),
            "clock advances to max(local, echo stamp)"
        );
    }

    #[test]
    fn the_echo_kind_clock_is_the_kind_clock_not_a_sibling_clock() {
        // The kind's clock slot mirrors its own field (issue #492): a
        // kind write newer than the echo stamp survives adoption with
        // its local stamp, while the recur sibling — edited *earlier*
        // here — advances to the echo stamp. Deriving the kind clock
        // from `clocks.recur` (the review-pass bug) would push the kind
        // clock past the document's write and silently lose the mark
        // at the next fold.
        let ctx = RemoteIndex::default();
        let mut local = bound_task(1);
        local.kind = crate::entities::TaskKind::Tracker;
        local.clocks.kind = ts(BASE + 400); // newer than the echo stamp
        local.clocks.recur = ts(BASE - 1); // an older sibling write
        let echo = remote_task(1, 1, BASE + 300);
        let adopted = adopt_task_after_push(&local, &echo, &ctx, true);
        assert_eq!(
            adopted.clocks.kind,
            ts(BASE + 400),
            "the kind clock keeps its own newer local stamp"
        );
        assert_eq!(adopted.clocks.recur, ts(BASE + 300));
    }

    #[test]
    fn disjoint_field_edits_both_survive() {
        let mut local = bound_task(1);
        local.title = "edited locally".into();
        local.clocks.title = ts(BASE + 330); // 10:05:30
        let mut remote = remote_task(1, 1, ts_millis(BASE + 180)); // 10:03:00
        remote.description = "edited remotely".into();

        let ctx = RemoteIndex::default();
        let merged = merge_task(&local, &remote, &ctx, true);

        assert_eq!(merged.title, "edited locally");
        assert_eq!(merged.description, "edited remotely");
    }

    #[test]
    fn granularity_trap_closed_remote_touch_keeps_local_title() {
        let mut local = bound_task(1);
        local.title = "edited locally".into();
        local.clocks.title = ts(BASE + 330); // 10:05:30
        // The remote's previous observation establishes the baseline; the
        // new write touches only the description.
        let previous = remote_task(1, 1, BASE + 180);
        let local = with_baseline(local, &previous);
        let mut remote = remote_task(1, 1, BASE + 360); // 10:06:00
        remote.description = "edited remotely".into();

        let ctx = RemoteIndex::default();
        let merged = merge_task(&local, &remote, &ctx, true);

        // The description applies (changed + newer); the title the remote
        // did not touch keeps the local value AND its local clock (#128).
        assert_eq!(merged.title, "edited locally");
        assert_eq!(merged.clocks.title, ts(BASE + 330));
        assert_eq!(merged.description, "edited remotely");
        assert_eq!(merged.clocks.description, ts(BASE + 360));
        assert_eq!(merged.remote_seen, Some(ts(BASE + 360)));
        assert_eq!(merged.remote_baseline, Some(baseline_of(&remote)));
    }

    #[test]
    fn an_unchanged_remote_applies_nothing_but_still_observes() {
        let mut local = bound_task(1);
        local.title = "edited locally".into();
        local.clocks.title = ts(BASE + 330);
        local.order = 42;
        local.archived = true;
        // Baseline equals the incoming snapshot in every covered field.
        let mut remote = remote_task(1, 1, BASE + 360);
        remote.order = 42;
        remote.archived = true;
        let local = with_baseline(local, &remote);

        let ctx = RemoteIndex::default();
        let merged = merge_task(&local, &remote, &ctx, true);

        // Observation without adoption: every value and every clock keep
        // local; only the observation facts advance.
        assert_eq!(merged.title, "edited locally");
        assert_eq!(merged.clocks.title, ts(BASE + 330));
        assert_eq!(merged.order, 42);
        assert_eq!(merged.clocks.position, ts(BASE));
        assert!(merged.archived);
        assert_eq!(merged.clocks.archived, ts(BASE));
        assert_eq!(merged.remote_seen, Some(ts(BASE + 360)));
        assert_eq!(merged.remote_baseline, Some(baseline_of(&remote)));
    }

    #[test]
    fn missing_baseline_falls_back_then_converges() {
        let mut local = bound_task(1);
        local.title = "edited locally".into();
        local.clocks.title = ts(BASE + 330);
        let remote = remote_task(1, 1, BASE + 360); // unchanged title, newer stamp

        let ctx = RemoteIndex::default();
        let first = merge_task(&local, &remote, &ctx, true);

        // The fallback cycle is bit-for-bit today's blanket LWW...
        assert_eq!(first.title, remote.title);
        assert_eq!(first.clocks.title, ts(BASE + 360));
        // ...and it establishes the record.
        assert_eq!(first.remote_baseline, Some(baseline_of(&remote)));

        // The second cycle with the same snapshot is a fixpoint.
        let second = merge_task(&first, &remote, &ctx, true);
        assert_eq!(second, first);
    }

    #[test]
    fn the_changed_field_diff_flags_a_field_exactly_when_it_differs_from_the_baseline() {
        // The diff predicate itself (ADR 0004's remote baseline, #128):
        // one bool per covered field, true iff the incoming snapshot's
        // value differs from the last observed one — in both directions,
        // because an inverted bool breaks the gate on either side.
        let previous = remote_task(1, 1, BASE + 180);
        let mut changed = remote_task(1, 1, BASE + 360);
        changed.title = "renamed remotely".into();
        changed.duedate = Some(ts(BASE + 240));

        let diff = diff_baseline(&baseline_of(&previous), &changed);
        assert!(diff.title, "a renamed title differs from the baseline");
        assert!(
            diff.duedate,
            "a newly set due date differs from the baseline"
        );
        // The untouched fields stay false: only the delta is flagged.
        assert!(!diff.description);
        assert!(!diff.scheduled);
        assert!(!diff.done);
        assert!(!diff.position);
        assert!(!diff.labels);
        assert!(!diff.archived);

        // The same snapshot as the baseline flags nothing at all.
        let unchanged = diff_baseline(&baseline_of(&previous), &previous);
        assert!(!unchanged.title);
        assert!(!unchanged.description);
        assert!(!unchanged.duedate);
        assert!(!unchanged.scheduled);
        assert!(!unchanged.done);
        assert!(!unchanged.position);
        assert!(!unchanged.labels);
        assert!(!unchanged.archived);
    }

    #[test]
    fn apply_label_events_reports_the_mapped_event_counts() {
        // The documented return contract (the R4 verdict log's inputs):
        // one mapped add and one mapped removal report (1, 1) — the
        // counts count the events that resolved to a local label.
        let local_add = LabelId::from(uuid::Uuid::from_u128(500));
        let local_removed = LabelId::from(uuid::Uuid::from_u128(501));
        let rl_add = RemoteLabelId::deck(11);
        let rl_removed = RemoteLabelId::deck(12);
        let mut ctx = RemoteIndex::default();
        for (rl, local) in [(rl_add, local_add), (rl_removed, local_removed)] {
            ctx.label_by_ref.insert(
                crate::ids::RemoteLabelRef {
                    board: board(REMOTE_BOARD_NUM),
                    label: rl,
                },
                local,
            );
        }

        // The observed snapshot carried `rl_removed`; the incoming one
        // replaced it with `rl_add`.
        let mut previous = remote_task(1, 1, BASE + 180);
        previous.labels = BTreeSet::from([rl_removed]);
        let mut remote = remote_task(1, 1, BASE + 360);
        remote.labels = BTreeSet::from([rl_add]);

        let mut merged = with_baseline(bound_task(1), &previous);
        let baseline = merged.remote_baseline.clone();
        let (adds, removes) = apply_label_events(
            &mut merged,
            baseline.as_ref(),
            &remote,
            &ctx,
            ts(BASE + 360),
        );
        assert_eq!(adds, 1, "the one mapped add is counted");
        assert_eq!(removes, 1, "the one mapped removal is counted");
        // The memberships themselves went through the outcome table.
        assert_eq!(
            merged.label_memberships.get(&local_add),
            Some(&MembershipState::Added { at: ts(BASE + 360) })
        );
        assert_eq!(
            merged.label_memberships.get(&local_removed),
            Some(&MembershipState::Removed { at: ts(BASE + 360) })
        );
    }

    #[test]
    fn adopt_remote_task_establishes_the_baseline() {
        let mut remote = remote_task(1, 1, BASE + 60);
        remote.labels = BTreeSet::from([RemoteLabelId::deck(7)]);
        let id = TaskId::from(uuid::Uuid::from_u128(9));
        let mut ctx = RemoteIndex::default();
        ctx.stack_by_ref
            .insert(stack_ref(1), StackId::from(uuid::Uuid::from_u128(900)));

        let adopted = adopt_remote_task(&remote, id, &ctx).expect("stack resolves");

        assert_eq!(adopted.remote_baseline, Some(baseline_of(&remote)));
    }

    #[test]
    fn adopt_task_after_push_baseline_holds_the_normalized_echo() {
        let ctx = RemoteIndex::default();
        let local = bound_task(1);
        let mut echo = remote_task(1, 1, BASE + 300);
        echo.title = "  card 1  ".into(); // server-side normalization

        let adopted = adopt_task_after_push(&local, &echo, &ctx, true);

        // The echo's *normalized* values are the next pull's diff
        // reference — the baseline-drift guard (design §5).
        assert_eq!(adopted.remote_baseline, Some(baseline_of(&echo)));
        assert_eq!(
            adopted.remote_baseline.as_ref().map(|b| b.title.as_str()),
            Some("  card 1  ")
        );
    }

    #[test]
    fn tombstone_task_clears_the_baseline() {
        let mut remote = remote_task(1, 1, BASE + 60);
        remote.title = "observed".into();
        let local = with_baseline(bound_task(1), &remote);

        let tombstoned = tombstone_task(&local, ts(BASE + 120));

        assert_eq!(tombstoned.remote_baseline, None);
        assert_eq!(tombstoned.remote, None);
    }

    #[test]
    fn finalize_pushed_task_delete_clears_the_baseline() {
        let local = with_baseline(bound_task(1), &remote_task(1, 1, BASE + 60));

        let finalized = finalize_pushed_task_delete(&local);

        assert_eq!(finalized.remote_baseline, None);
        assert!(finalized.remote.is_none());
    }

    // ---- D-3a: `has_unsynced_work` (#130) --------------------------

    fn rules_map(
        rules: &[crate::reminders::ReminderRule],
    ) -> std::collections::BTreeMap<crate::ids::ReminderRuleId, crate::reminders::ReminderRule>
    {
        rules.iter().map(|rule| (rule.id, rule.clone())).collect()
    }

    fn no_rules()
    -> std::collections::BTreeMap<crate::ids::ReminderRuleId, crate::reminders::ReminderRule> {
        std::collections::BTreeMap::new()
    }

    /// The echo-shaped fixture: every stamp at or below `remote_seen`
    /// (a drained push's echo maxes the clocks and the membership
    /// stamps there) — the 99%-path input, stated as data.
    fn synced_task() -> Task {
        let mut task = bound_task(1);
        task.label_memberships.insert(
            LabelId::from(uuid::Uuid::from_u128(500)),
            crate::entities::MembershipState::Added { at: ts(BASE) },
        );
        task
    }

    #[test]
    fn a_fresh_field_clock_counts_as_unsynced_work() {
        let mut task = synced_task();
        task.clocks.title = ts(BASE + 60);

        assert!(has_unsynced_work(&task, &no_rules()));
    }

    #[test]
    fn a_fresh_added_membership_counts_as_unsynced_work() {
        let mut task = synced_task();
        task.label_memberships.insert(
            LabelId::from(uuid::Uuid::from_u128(501)),
            crate::entities::MembershipState::Added { at: ts(BASE + 60) },
        );

        assert!(has_unsynced_work(&task, &no_rules()));
    }

    #[test]
    fn a_fresh_removed_membership_counts_as_unsynced_work() {
        // The removal-is-work pin: the OR-set verbs stamp only the
        // membership, never `clocks.labels` — a removal the server has
        // not seen is exactly the work this predicate exists to see.
        let mut task = synced_task();
        task.clocks.title = ts(BASE); // all field clocks at `remote_seen`
        task.label_memberships.insert(
            LabelId::from(uuid::Uuid::from_u128(501)),
            crate::entities::MembershipState::Removed { at: ts(BASE + 60) },
        );

        assert!(has_unsynced_work(&task, &no_rules()));
    }

    #[test]
    fn a_fresh_reminder_rule_counts_as_unsynced_work() {
        let task = synced_task();
        let rule = crate::reminders::ReminderRule {
            insistence: Insistence::Normal,
            id: crate::ids::ReminderRuleId::from(uuid::Uuid::from_u128(10)),
            task: task.id,
            kind: crate::reminders::ReminderKind::DueOffset(
                crate::reminders::ReminderOffset::at_due(),
            ),
            created_at: ts(BASE + 60),
            updated_at: ts(BASE + 60),
            by: None,
        };

        assert!(has_unsynced_work(&task, &rules_map(&[rule])));
    }

    #[test]
    fn a_fully_synced_task_holds_no_unsynced_work() {
        let task = synced_task();

        assert!(!has_unsynced_work(&task, &no_rules()));
    }

    #[test]
    fn synced_fields_with_one_fresh_membership_hold_unsynced_work() {
        let mut task = synced_task();
        task.label_memberships.insert(
            LabelId::from(uuid::Uuid::from_u128(501)),
            crate::entities::MembershipState::Added { at: ts(BASE + 60) },
        );

        assert!(has_unsynced_work(&task, &no_rules()));
    }

    #[test]
    fn another_tasks_reminder_rules_do_not_leak_into_the_predicate() {
        let task = synced_task();
        let mut rule = crate::reminders::ReminderRule {
            insistence: Insistence::Normal,
            id: crate::ids::ReminderRuleId::from(uuid::Uuid::from_u128(10)),
            task: TaskId::from(uuid::Uuid::from_u128(2)),
            kind: crate::reminders::ReminderKind::DueOffset(
                crate::reminders::ReminderOffset::at_due(),
            ),
            created_at: ts(BASE + 60),
            updated_at: ts(BASE + 60),
            by: None,
        };
        rule.task = TaskId::from(uuid::Uuid::from_u128(999));

        assert!(!has_unsynced_work(&task, &rules_map(&[rule])));
    }

    #[test]
    fn a_missing_remote_seen_falls_back_to_the_epoch_resurrect_biased() {
        let mut task = synced_task();
        task.remote_seen = None;

        assert!(has_unsynced_work(&task, &no_rules()));
    }

    // ---- mutation-survivor kills (#1607) ------------------------------

    #[test]
    fn membership_add_wins_the_tie_against_a_removal() {
        use crate::entities::MembershipState;
        // Row 3: a removal beats an add only when strictly newer — an
        // equal-stamped removal never lands (the add stands, its clock).
        let merged = merge_membership(
            MembershipState::Added { at: ts(BASE) },
            MembershipState::Removed { at: ts(BASE) },
        );
        assert_eq!(
            merged,
            MembershipState::Added { at: ts(BASE) },
            "a removal at an equal stamp never lands"
        );
        // Row 4: an add at an equal stamp resurrects a removal
        // (add-wins-on-tie).
        let merged = merge_membership(
            MembershipState::Removed { at: ts(BASE) },
            MembershipState::Added { at: ts(BASE) },
        );
        assert_eq!(
            merged,
            MembershipState::Added { at: ts(BASE) },
            "an add at an equal stamp resurrects"
        );
        // The stale re-add stays dead (row 4's else leg, for contrast).
        let merged = merge_membership(
            MembershipState::Removed { at: ts(BASE + 100) },
            MembershipState::Added { at: ts(BASE) },
        );
        assert_eq!(merged, MembershipState::Removed { at: ts(BASE + 100) });
    }

    #[test]
    fn a_rule_stamped_exactly_at_remote_seen_is_not_unsynced_work() {
        // `rule_work` counts only rules strictly newer than the observed
        // snapshot: a rule the cycle already saw is settled work.
        let task = synced_task();
        let rule = crate::reminders::ReminderRule {
            insistence: Insistence::Normal,
            id: crate::ids::ReminderRuleId::from(uuid::Uuid::from_u128(10)),
            task: task.id,
            kind: crate::reminders::ReminderKind::DueOffset(
                crate::reminders::ReminderOffset::at_due(),
            ),
            created_at: ts(BASE),
            updated_at: ts(BASE),
            by: None,
        };
        assert!(!has_unsynced_work(&task, &rules_map(&[rule])));
    }

    #[test]
    fn an_equal_tuple_habit_tombstone_is_not_reapplied() {
        // The tombstone duel is a strict `(clock, by)` outrank: a
        // tombstone equal to the live local's deleted tuple changes
        // nothing — a live local is never demoted by a stamp it holds.
        let board = crate::ids::BoardId::from(uuid::Uuid::from_u128(800));
        let local = crate::habit::Habit {
            id: crate::ids::HabitId::from_uuid(uuid::Uuid::from_u128(601)),
            board,
            title: "habit".into(),
            description: String::new(),
            target: crate::habit::HabitTarget::PerDay(crate::habit::NonZeroCount::new(3).unwrap()),
            order: 0,
            anchor_time: None,
            anchor_day: None,
            paused_until: None,
            scheduled_days: None,
            reminder: None,
            clocks: crate::habit::HabitClocks::all(ts(500)),
            continued_from: None,
            deleted: false,
            by: None,
            pause_span: None,
        };
        let mut state = crate::habit::HabitState {
            habits: [(local.id, local.clone())].into_iter().collect(),
            time_log: std::collections::BTreeMap::default(),
            events: std::collections::BTreeMap::default(),
        };
        let rows = [(
            local.id.as_uuid().to_string(),
            crate::appdata::HabitRecord::Tombstone {
                clock: ts(500),
                by: None,
            },
        )]
        .into_iter()
        .collect();
        let changes = fold_habits(&mut state, &rows, board);
        assert!(changes.upserts.is_empty(), "an equal tuple never lands");
        assert!(!state.habits[&local.id].deleted, "the local stays live");
    }

    #[test]
    fn merge_board_delete_stamp_clears_the_author_slot_only_when_strictly_newer() {
        let author = crate::ids::AuthorId::from_uuid(uuid::Uuid::from_u128(9));
        let mut local = local_board();
        local.deleted = true;
        local.clocks.deleted = ts(BASE + 300);
        local.authors.deleted = Some(author);

        // Strictly newer remote delete stamp: the slot clears.
        let mut newer = remote_board(REMOTE_BOARD_NUM, BASE + 360);
        newer.deleted_at = Some(ts(BASE + 360));
        let merged = merge_board(&local, &newer);
        assert!(merged.deleted);
        assert_eq!(merged.clocks.deleted, ts(BASE + 360));
        assert_eq!(merged.authors.deleted, None, "a newer stamp is authorless");

        // Equal stamp: the observation adds nothing; the slot stays.
        let mut equal = remote_board(REMOTE_BOARD_NUM, BASE + 360);
        equal.deleted_at = Some(ts(BASE + 300));
        let merged = merge_board(&local, &equal);
        assert!(merged.deleted);
        assert_eq!(merged.clocks.deleted, ts(BASE + 300));
        assert_eq!(
            merged.authors.deleted,
            Some(author),
            "an equal stamp keeps the slot"
        );

        // Older remote activity: the local tombstone stands untouched.
        let mut older = remote_board(REMOTE_BOARD_NUM, BASE + 120);
        older.deleted_at = Some(ts(BASE + 120));
        let merged = merge_board(&local, &older);
        assert!(merged.deleted);
        assert_eq!(merged.clocks.deleted, ts(BASE + 300));
        assert_eq!(merged.authors.deleted, Some(author));
    }

    #[test]
    fn tombstone_stack_clears_the_author_slot_only_on_a_strictly_newer_observation() {
        let author = crate::ids::AuthorId::from_uuid(uuid::Uuid::from_u128(9));
        let mut local = local_stack();
        local.clocks.deleted = ts(BASE + 60);
        local.authors.deleted = Some(author);

        // Newer observation: stamp advances, slot clears.
        let tombstoned = tombstone_stack(&local, ts(BASE + 120));
        assert!(tombstoned.deleted);
        assert_eq!(tombstoned.clocks.deleted, ts(BASE + 120));
        assert_eq!(tombstoned.authors.deleted, None);

        // Equal observation: the clock may not move backwards, the
        // slot keeps its author.
        let tombstoned = tombstone_stack(&local, ts(BASE + 60));
        assert!(tombstoned.deleted);
        assert_eq!(tombstoned.clocks.deleted, ts(BASE + 60));
        assert_eq!(tombstoned.authors.deleted, Some(author));

        // Older observation: nothing moves.
        let tombstoned = tombstone_stack(&local, ts(BASE));
        assert!(tombstoned.deleted);
        assert_eq!(tombstoned.clocks.deleted, ts(BASE + 60));
        assert_eq!(tombstoned.authors.deleted, Some(author));
        assert_eq!(tombstoned.remote, None, "the binding clears either way");
    }

    #[test]
    fn tombstone_label_clears_the_author_slot_only_on_a_strictly_newer_observation() {
        let author = crate::ids::AuthorId::from_uuid(uuid::Uuid::from_u128(9));
        let mut local = bound_label(3);
        local.clocks.deleted = ts(BASE + 60);
        local.authors.deleted = Some(author);

        let tombstoned = tombstone_label(&local, ts(BASE + 120));
        assert!(tombstoned.deleted);
        assert_eq!(tombstoned.clocks.deleted, ts(BASE + 120));
        assert_eq!(tombstoned.authors.deleted, None);

        let tombstoned = tombstone_label(&local, ts(BASE + 60));
        assert!(tombstoned.deleted);
        assert_eq!(tombstoned.clocks.deleted, ts(BASE + 60));
        assert_eq!(tombstoned.authors.deleted, Some(author));

        let tombstoned = tombstone_label(&local, ts(BASE));
        assert!(tombstoned.deleted);
        assert_eq!(tombstoned.clocks.deleted, ts(BASE + 60));
        assert_eq!(tombstoned.authors.deleted, Some(author));
        assert_eq!(tombstoned.remote, None);
    }

    #[test]
    fn the_remote_baseline_gates_unchanged_description_adoption() {
        // The changed-field gate: a description identical to the last
        // observed snapshot does not re-apply, one that differs does.
        let ctx = RemoteIndex::default();
        let remote_old = remote_task(1, 1, BASE + 300);
        let local = with_baseline(bound_task(1), &remote_old);

        let mut changed = remote_old.clone();
        changed.description = "changed description".into();
        let merged = merge_task(&local, &changed, &ctx, true);
        assert_eq!(merged.description, "changed description");

        // Same remote content again: nothing re-applies.
        let merged = merge_task(&merged, &remote_old, &ctx, true);
        assert_eq!(merged.description, "changed description");
    }

    #[test]
    fn the_remote_baseline_gates_unchanged_scheduled_adoption() {
        let ctx = RemoteIndex::default();
        let remote_old = remote_task(1, 1, BASE + 300);
        let mut local = with_baseline(bound_task(1), &remote_old);
        local.clocks.scheduled = ts(BASE - 120);

        let mut changed = remote_old.clone();
        changed.scheduled = Some(ts(BASE + 240));
        let merged = merge_task(&local, &changed, &ctx, true);
        assert_eq!(merged.scheduled, Some(ts(BASE + 240)));

        // The identical value again: the gate blocks the re-application
        // (the value and its clock hold unchanged).
        let settled = merge_task(&merged, &changed, &ctx, true);
        assert_eq!(settled.scheduled, Some(ts(BASE + 240)));
        assert_eq!(settled.clocks.scheduled, ts(BASE + 300));
    }

    #[test]
    fn the_guard_copies_the_local_importance_and_urgency_verbatim() {
        let mut local = bound_task(1);
        local.importance = Some(crate::entities::Importance::High);
        local.clocks.importance = ts(BASE + 400);
        local.urgency = Some(crate::entities::Urgency::High);
        local.clocks.urgency = ts(BASE + 400);
        let mut merged = local.clone();
        // The fold arrives after the other fields' adoption has already
        // run on `merged`: simulate it by pre-applying the document's
        // values, so the guard's copy-over is the only thing that can
        // restore the local ones.
        merged.importance = Some(crate::entities::Importance::Low);
        merged.clocks.importance = ts(BASE + 500);
        merged.urgency = Some(crate::entities::Urgency::Low);
        merged.clocks.urgency = ts(BASE + 500);
        let entry = TaskEntry {
            fields: [
                (
                    "importance".to_owned(),
                    fw(
                        ModeledValue::Importance(Some(crate::entities::Importance::Low)),
                        BASE + 500,
                    ),
                ),
                (
                    "urgency".to_owned(),
                    fw(
                        ModeledValue::Urgency(Some(crate::entities::Urgency::Low)),
                        BASE + 500,
                    ),
                ),
            ]
            .into(),
            unmodeled: std::collections::BTreeMap::new(),
        };
        let intent = PendingTaskIntent {
            importance: true,
            urgency: true,
            ..PendingTaskIntent::default()
        };
        fold_task_app_data(&mut merged, &local, &entry, intent, false);
        assert_eq!(merged.importance, Some(crate::entities::Importance::High));
        assert_eq!(
            merged.clocks.importance,
            ts(BASE + 400),
            "the local clock copies too"
        );
        assert_eq!(merged.urgency, Some(crate::entities::Urgency::High));
        assert_eq!(merged.clocks.urgency, ts(BASE + 400));
    }

    proptest! {
        #![proptest_config(proptest::test_runner::Config::with_cases(256))]

        /// The design's one-sentence property: the predicate is monotone
        /// in "work newer than `remote_seen`" — shifting every work stamp
        /// strictly below the observation flips it `false`, and raising
        /// any single work stamp strictly above flips it back `true`.
        #[test]
        fn unsynced_work_is_monotone_in_work_newer_than_remote_seen(
            task in crate::test_support::task_strategy(),
            seen_secs in 0_i64..1_000,
        ) {
            let seen = ts(seen_secs);
            let below = seen - chrono::Duration::seconds(1);
            let above = seen + chrono::Duration::seconds(1);

            // The all-below baseline: no work anywhere, `deleted`'s clock
            // excluded from the clause set by construction (never read).
            let mut settled = task;
            settled.remote_seen = Some(seen);
            settled.clocks = crate::entities::TaskClocks {
                title: below,
                description: below,
                duedate: below,
                scheduled: below,
                done: below,
                position: below,
                effort: below,
                importance: below,
                urgency: below,
                recur: below,
                kind: below,
                archived: below,
                deleted: below,
            };
            settled.label_memberships = settled
                .label_memberships
                .into_keys()
                .map(|label| (label, crate::entities::MembershipState::Added { at: below }))
                .collect();
            prop_assert!(!has_unsynced_work(&settled, &no_rules()));

            // Raising any single work stamp strictly above flips true.
            let mut field = settled.clone();
            field.clocks.position = above;
            prop_assert!(has_unsynced_work(&field, &no_rules()));

            let mut membership = settled.clone();
            let label = LabelId::from(uuid::Uuid::from_u128(777));
            membership
                .label_memberships
                .insert(label, crate::entities::MembershipState::Removed { at: above });
            prop_assert!(has_unsynced_work(&membership, &no_rules()));

            let rule_task = settled;
            let rule = crate::reminders::ReminderRule {
                insistence: Insistence::Normal,
                id: crate::ids::ReminderRuleId::from(uuid::Uuid::from_u128(10)),
                task: rule_task.id,
                kind: crate::reminders::ReminderKind::DueOffset(crate::reminders::ReminderOffset::at_due()),
                created_at: above,
                updated_at: above,
            by: None,
            };
            prop_assert!(has_unsynced_work(&rule_task, &rules_map(&[rule])));
        }
    }

    #[test]
    fn a_baseline_never_shields_a_tombstone_from_resurrection() {
        let mut local = bound_task(1);
        local.deleted = true;
        local.clocks.deleted = ts(BASE + 300);
        let previous = remote_task(1, 1, BASE + 180);
        let local = with_baseline(local, &previous);
        let remote = remote_task(1, 1, BASE + 360);

        let ctx = RemoteIndex::default();
        let merged = merge_task(&local, &remote, &ctx, true);

        assert!(!merged.deleted, "newer remote edit resurrects");
        assert_eq!(merged.remote, Some(card_ref(1, 1)));
        assert_eq!(merged.remote_baseline, Some(baseline_of(&remote)));
    }

    #[test]
    fn position_diffs_as_one_composite_against_the_baseline() {
        let mut ctx = RemoteIndex::default();
        let local = with_baseline(bound_task(1), &remote_task(1, 1, BASE + 180));
        ctx.stack_by_ref.insert(stack_ref(1), local.stack);

        // The remote only retitled the card: the untouched position keeps
        // local even though ts_r beats the position clock.
        let mut title_touch = remote_task(1, 1, BASE + 360);
        title_touch.title = "moved on".into();
        let merged = merge_task(&local, &title_touch, &ctx, true);
        assert_eq!(merged.title, "moved on");
        assert_eq!(merged.order, local.order);
        assert_eq!(merged.clocks.position, ts(BASE));

        // The remote moved the card: the whole composite applies.
        let mut moved = remote_task(1, 1, BASE + 360);
        moved.order = 77;
        let merged = merge_task(&local, &moved, &ctx, true);
        assert_eq!(merged.order, 77);
        assert_eq!(merged.clocks.position, ts(BASE + 360));
    }

    #[test]
    fn an_unchanged_remote_label_set_emits_no_membership_events() {
        let mut previous = remote_task(1, 1, BASE + 180);
        previous.labels = BTreeSet::from([RemoteLabelId::deck(7)]);
        let mut local = bound_task(1);
        local.label_memberships.insert(
            LabelId::from(uuid::Uuid::from_u128(600)),
            crate::entities::MembershipState::Added { at: ts(BASE + 200) },
        );
        let local = with_baseline(local, &previous);

        let ctx = RemoteIndex::default();

        // Same set as the baseline: no events — the whole map (including
        // the membership's own stamp) is byte-identical despite ts_r.
        let merged = merge_task(&local, &previous, &ctx, true);
        assert_eq!(merged.label_memberships, local.label_memberships);
    }

    #[test]
    fn a_changed_remote_set_tombstones_displaced_local_members_without_a_baseline() {
        let mut previous = remote_task(1, 1, BASE + 180);
        previous.labels = BTreeSet::from([RemoteLabelId::deck(7)]);
        let mut local = bound_task(1);
        local.label_memberships.insert(
            LabelId::from(uuid::Uuid::from_u128(600)),
            crate::entities::MembershipState::Added { at: ts(BASE + 200) },
        );
        local.label_memberships.insert(
            LabelId::from(uuid::Uuid::from_u128(601)),
            crate::entities::MembershipState::Removed { at: ts(BASE + 150) },
        );

        let ctx = RemoteIndex::default();

        // A different set applies: the mapped live set here is empty
        // (unmapped remote labels are skipped), so the local `Added`
        // member is tombstoned — never dropped — and the existing
        // tombstone keeps its older stamp.
        let mut changed = remote_task(1, 1, BASE + 360);
        changed.labels = BTreeSet::from([RemoteLabelId::deck(8)]);
        let merged = merge_task(&local, &changed, &ctx, true);
        assert!(
            merged.live_labels().is_empty(),
            "unmapped remote labels drop"
        );
        assert_eq!(
            merged.label_memberships[&LabelId::from(uuid::Uuid::from_u128(600))],
            crate::entities::MembershipState::Removed { at: ts(BASE + 360) }
        );
        assert_eq!(
            merged.label_memberships[&LabelId::from(uuid::Uuid::from_u128(601))],
            crate::entities::MembershipState::Removed { at: ts(BASE + 150) }
        );
    }

    // ---- the baseline-diff label events (the OR-set R7, #129) --------

    /// A ctx that maps remote labels 7 and 8 on the fixture board to the
    /// given local ids.
    fn label_ctx(x: LabelId, y: LabelId) -> RemoteIndex {
        let mut ctx = RemoteIndex::default();
        ctx.label_by_ref.insert(
            crate::ids::RemoteLabelRef {
                board: board(REMOTE_BOARD_NUM),
                label: RemoteLabelId::deck(7),
            },
            x,
        );
        ctx.label_by_ref.insert(
            crate::ids::RemoteLabelRef {
                board: board(REMOTE_BOARD_NUM),
                label: RemoteLabelId::deck(8),
            },
            y,
        );
        ctx
    }

    fn label_id_n(n: u128) -> LabelId {
        LabelId::from(uuid::Uuid::from_u128(n))
    }

    #[test]
    fn concurrent_two_device_label_adds_both_survive() {
        let mut previous = remote_task(1, 1, BASE + 180);
        previous.labels = BTreeSet::from([RemoteLabelId::deck(7)]);
        let mut local = bound_task(1);
        local.label_memberships.insert(
            label_id_n(600),
            crate::entities::MembershipState::Added { at: ts(BASE + 200) },
        );
        let local = with_baseline(local, &previous);

        let ctx = label_ctx(label_id_n(600), label_id_n(601));
        // The remote (another device) attached label 8 alongside 7.
        let mut remote = remote_task(1, 1, BASE + 360);
        remote.labels = BTreeSet::from([RemoteLabelId::deck(7), RemoteLabelId::deck(8)]);

        let merged = merge_task(&local, &remote, &ctx, true);

        assert_eq!(
            merged.live_labels(),
            BTreeSet::from([label_id_n(600), label_id_n(601)]),
            "both concurrent adds survive"
        );
        assert_eq!(
            merged.label_memberships[&label_id_n(600)],
            crate::entities::MembershipState::Added { at: ts(BASE + 200) },
            "the local add sees no event (7 equals the baseline) and keeps its stamp"
        );
        assert_eq!(
            merged.label_memberships[&label_id_n(601)],
            crate::entities::MembershipState::Added { at: ts(BASE + 360) },
            "the observed remote add lands stamped ts_r"
        );
    }

    #[test]
    fn a_remote_label_removal_wins_only_when_strictly_newer() {
        let mut previous = remote_task(1, 1, BASE + 180);
        previous.labels = BTreeSet::from([RemoteLabelId::deck(7)]);
        let ctx = label_ctx(label_id_n(600), label_id_n(601));
        let mut remote = remote_task(1, 1, BASE + 360);
        remote.labels = BTreeSet::new();

        // Local add older than the remote removal: removed.
        let mut local = bound_task(1);
        local.label_memberships.insert(
            label_id_n(600),
            crate::entities::MembershipState::Added { at: ts(BASE + 200) },
        );
        let local = with_baseline(local, &previous);
        let merged = merge_task(&local, &remote, &ctx, true);
        assert_eq!(
            merged.label_memberships[&label_id_n(600)],
            crate::entities::MembershipState::Removed { at: ts(BASE + 360) }
        );

        // Local add newer than the removal: the add stands, stamp kept.
        let mut local = bound_task(1);
        local.label_memberships.insert(
            label_id_n(600),
            crate::entities::MembershipState::Added { at: ts(BASE + 500) },
        );
        let local = with_baseline(local, &previous);
        let merged = merge_task(&local, &remote, &ctx, true);
        assert_eq!(
            merged.label_memberships[&label_id_n(600)],
            crate::entities::MembershipState::Added { at: ts(BASE + 500) }
        );
    }

    // ---- the echo translation (R9a/R9b labels, #129) ------------------

    #[test]
    fn the_echo_restamps_present_ids_and_tombstones_missing_ones() {
        let ctx = RemoteIndex::default();
        let mut local = bound_task(1);
        // X: added locally at 100 — echo-present, restamped to lm.
        // Y: added locally at 200 — missing from the echo: the server
        //    confirmed the removal. Tombstoned at max(200, lm).
        // Z: removed locally at 150 — missing from the echo: the
        //    tombstone stands with the advanced clock.
        local.label_memberships.insert(
            label_id_n(600),
            crate::entities::MembershipState::Added { at: ts(BASE + 100) },
        );
        local.label_memberships.insert(
            label_id_n(601),
            crate::entities::MembershipState::Added { at: ts(BASE + 200) },
        );
        local.label_memberships.insert(
            label_id_n(602),
            crate::entities::MembershipState::Removed { at: ts(BASE + 150) },
        );

        // An echo with no labels at all: only X's restamp is observable
        // in the live set; every entry is missing and advances to lm.
        let echo = remote_task(1, 1, BASE + 360);
        let adopted = adopt_task_after_push(&local, &echo, &ctx, true);
        assert!(
            adopted.live_labels().is_empty(),
            "X's confirmation removed it"
        );
        for id in [600, 601, 602] {
            assert_eq!(
                adopted.label_memberships[&label_id_n(id)],
                crate::entities::MembershipState::Removed { at: ts(BASE + 360) },
                "missing ids are tombstoned at max(local stamp, lm), never dropped"
            );
        }

        // An echo that still lists a locally-removed id (cache-lag or
        // another device's add riding our push): the outcome table
        // decides — lm >= the tombstone's stamp lands the re-add.
        let mut echo = remote_task(1, 1, BASE + 360);
        let mut ctx = ctx;
        ctx.label_by_ref.insert(
            crate::ids::RemoteLabelRef {
                board: board(REMOTE_BOARD_NUM),
                label: RemoteLabelId::deck(7),
            },
            label_id_n(602),
        );
        echo.labels = BTreeSet::from([RemoteLabelId::deck(7)]);
        let adopted = adopt_task_after_push(&local, &echo, &ctx, true);
        assert_eq!(
            adopted.label_memberships[&label_id_n(602)],
            crate::entities::MembershipState::Added { at: ts(BASE + 360) },
            "an echo presence at lm >= the tombstone re-adds"
        );
    }

    #[test]
    fn the_echo_round_trip_converges_after_a_cache_lagged_pull() {
        // assign → echo → unchanged pull ⇒ no spurious events; then the
        // unassign path: unassign → cache-lagged echo (label still
        // present, stale stamp) → next pull's fresh ts_r converges to
        // removed (the design §5 drift-mitigation property, labels ed.).
        let mut ctx = RemoteIndex::default();
        ctx.label_by_ref.insert(
            crate::ids::RemoteLabelRef {
                board: board(REMOTE_BOARD_NUM),
                label: RemoteLabelId::deck(7),
            },
            label_id_n(600),
        );
        let mut local = bound_task(1);
        local.label_memberships.insert(
            label_id_n(600),
            crate::entities::MembershipState::Added { at: ts(BASE) },
        );

        let mut echo = remote_task(1, 1, BASE + 60);
        echo.labels = BTreeSet::from([RemoteLabelId::deck(7)]);
        let adopted = adopt_task_after_push(&local, &echo, &ctx, true);
        assert_eq!(
            adopted.label_memberships[&label_id_n(600)],
            crate::entities::MembershipState::Added { at: ts(BASE + 60) }
        );

        // The next pull shows exactly the echoed set: no event fires.
        let remote2 = echo.clone();
        let merged = merge_task(&adopted, &remote2, &ctx, true);
        assert_eq!(
            merged.label_memberships[&label_id_n(600)],
            crate::entities::MembershipState::Added { at: ts(BASE + 60) }
        );

        // Local unassign at 100; the push's echo is cache-lagged (still
        // lists the label with a stale BASE+90 stamp, older than the
        // tombstone): the table keeps the removal.
        let mut unassigned = adopted.clone();
        unassigned.label_memberships.insert(
            label_id_n(600),
            crate::entities::MembershipState::Removed { at: ts(BASE + 100) },
        );
        let mut lagged = echo.clone();
        lagged.last_modified = ts(BASE + 90);
        let after_lag = adopt_task_after_push(&unassigned, &lagged, &ctx, true);
        assert_eq!(
            after_lag.label_memberships[&label_id_n(600)],
            crate::entities::MembershipState::Removed { at: ts(BASE + 100) },
            "the stale echo cannot resurrect behind the tombstone"
        );

        // The next pull's fresh snapshot confirms the removal with a
        // newer ts_r: the baseline diff emits the removal event and the
        // tombstone advances — converged.
        let mut confirmed = echo.clone();
        confirmed.last_modified = ts(BASE + 120);
        confirmed.labels = BTreeSet::new();
        let converged = merge_task(&after_lag, &confirmed, &ctx, true);
        assert_eq!(
            converged.label_memberships[&label_id_n(600)],
            crate::entities::MembershipState::Removed { at: ts(BASE + 120) }
        );
    }

    #[test]
    fn adopted_tasks_carry_added_membership_maps() {
        let mut remote = remote_task(1, 1, BASE + 300);
        let mut ctx = RemoteIndex::default();
        ctx.stack_by_ref
            .insert(stack_ref(1), StackId::from(uuid::Uuid::from_u128(900)));
        ctx.label_by_ref.insert(
            crate::ids::RemoteLabelRef {
                board: board(REMOTE_BOARD_NUM),
                label: RemoteLabelId::deck(5),
            },
            label_id_n(700),
        );
        remote.labels = BTreeSet::from([RemoteLabelId::deck(5)]);

        let adopted = adopt_remote_task(&remote, TaskId::from(uuid::Uuid::from_u128(77)), &ctx)
            .expect("stack resolves");
        assert_eq!(
            adopted.label_memberships[&label_id_n(700)],
            crate::entities::MembershipState::Added { at: ts(BASE + 300) },
            "a fresh adoption stamps every mapped id with the entity stamp"
        );
    }

    #[test]
    fn the_missing_baseline_fallback_reproduces_the_wholesale_replacement() {
        // No baseline: the live set after the cycle equals the mapped
        // remote set exactly; displaced members are tombstoned, never
        // dropped; existing tombstones stay.
        let mut local = bound_task(1);
        local.label_memberships.insert(
            label_id_n(600),
            crate::entities::MembershipState::Added { at: ts(BASE + 100) },
        );
        local.label_memberships.insert(
            label_id_n(602),
            crate::entities::MembershipState::Added { at: ts(BASE + 200) },
        );
        local.label_memberships.insert(
            label_id_n(603),
            crate::entities::MembershipState::Removed { at: ts(BASE + 150) },
        );

        let ctx = label_ctx(label_id_n(600), label_id_n(601));
        let mut remote = remote_task(1, 1, BASE + 360);
        remote.labels = BTreeSet::from([RemoteLabelId::deck(7), RemoteLabelId::deck(8)]);

        let merged = merge_task(&local, &remote, &ctx, true);

        assert_eq!(
            merged.live_labels(),
            BTreeSet::from([label_id_n(600), label_id_n(601)]),
            "the live set is the mapped remote set"
        );
        assert_eq!(
            merged.label_memberships[&label_id_n(602)],
            crate::entities::MembershipState::Removed { at: ts(BASE + 360) },
            "the displaced member is remembered, not dropped"
        );
        assert_eq!(
            merged.label_memberships[&label_id_n(603)],
            crate::entities::MembershipState::Removed { at: ts(BASE + 150) },
            "an existing tombstone keeps its older stamp"
        );
    }

    #[test]
    fn an_unmapped_remote_add_creates_no_membership() {
        let mut previous = remote_task(1, 1, BASE + 180);
        previous.labels = BTreeSet::new();
        let local = with_baseline(bound_task(1), &previous);

        let mut remote = remote_task(1, 1, BASE + 360);
        remote.labels = BTreeSet::from([RemoteLabelId::deck(42)]); // unmapped

        let merged = merge_task(&local, &remote, &RemoteIndex::default(), true);
        assert!(
            merged.label_memberships.is_empty(),
            "unmapped adds are skipped (dominance in its quiet form)"
        );
    }

    #[test]
    fn the_scheduled_lane_gate_stays_conjunctive_with_the_diff() {
        let mut previous = remote_task(1, 1, BASE + 180);
        previous.scheduled = Some(ts(BASE - 120));
        let mut local = bound_task(1);
        local.scheduled = Some(ts(BASE + 100)); // a native local edit
        local.clocks.scheduled = ts(BASE + 300);
        let local = with_baseline(local, &previous);

        let ctx = RemoteIndex::default();
        let mut remote = remote_task(1, 1, BASE + 360);
        remote.scheduled = Some(ts(BASE - 120)); // equals the baseline: unchanged

        // Lane open, field unchanged: nothing applies.
        let merged = merge_task(&local, &remote, &ctx, true);
        assert_eq!(merged.scheduled, Some(ts(BASE + 100)));
        assert_eq!(merged.clocks.scheduled, ts(BASE + 300));

        // Lane open, field changed, stamp newer: applies.
        let mut changed = remote_task(1, 1, BASE + 360);
        changed.scheduled = Some(ts(BASE + 90));
        let merged = merge_task(&local, &changed, &ctx, true);
        assert_eq!(merged.scheduled, Some(ts(BASE + 90)));
        assert_eq!(merged.clocks.scheduled, ts(BASE + 360));

        // Lane closed (D-V2): even a changed value never applies.
        let merged = merge_task(&local, &changed, &ctx, false);
        assert_eq!(merged.scheduled, Some(ts(BASE + 100)));
        assert_eq!(merged.clocks.scheduled, ts(BASE + 300));
    }

    #[test]
    fn tie_keeps_local_every_field() {
        let mut local = bound_task(1);
        local.title = "local title".into();
        local.description = "local description".into();
        local.order = 42;
        local.archived = true;
        let mut remote = remote_task(1, 1, BASE); // ts_r == every clock
        remote.title = "remote title".into();
        remote.description = "remote description".into();
        remote.order = 99;
        remote.archived = false;

        let ctx = RemoteIndex::default();
        let merged = merge_task(&local, &remote, &ctx, true);

        assert_eq!(merged.title, "local title");
        assert_eq!(merged.description, "local description");
        assert_eq!(merged.order, 42);
        assert!(merged.archived);
    }

    #[test]
    fn tombstone_never_moves_an_existing_tombstone_clock_backwards() {
        let mut local = bound_task(1);
        local.deleted = true;
        local.clocks.deleted = ts(BASE + 7_200); // tombstoned earlier offline

        let reobserved = tombstone_task(&local, ts(BASE));
        assert_eq!(
            reobserved.clocks.deleted,
            ts(BASE + 7_200),
            "re-observation must not decrease the tombstone clock"
        );
    }

    #[test]
    fn newer_remote_edit_resurrects_local_tombstone() {
        let mut local = bound_task(1);
        local.deleted = true;
        local.clocks.deleted = ts(BASE + 300); // delete at 10:05
        let remote = remote_task(1, 1, BASE + 360); // remote edit at 10:06

        let ctx = RemoteIndex::default();
        let merged = merge_task(&local, &remote, &ctx, true);

        assert!(!merged.deleted, "newer remote edit resurrects");
        assert_eq!(merged.remote, Some(card_ref(1, 1)));
    }

    #[test]
    fn older_remote_edit_keeps_tombstone() {
        let mut local = bound_task(1);
        local.deleted = true;
        local.clocks.deleted = ts(BASE + 300); // delete at 10:05
        let remote = remote_task(1, 1, BASE + 180); // remote edit at 10:03

        let ctx = RemoteIndex::default();
        let merged = merge_task(&local, &remote, &ctx, true);

        assert!(merged.deleted, "older remote edit cannot resurrect");
    }

    #[test]
    fn newer_local_rename_beats_older_stack_delete() {
        let mut local = local_stack();
        local.title = "renamed".into();
        local.clocks.title = ts(BASE + 480); // 10:08
        let mut remote = remote_stack(1, BASE + 420); // 10:07
        remote.deleted_at = Some(ts(BASE + 420));

        let merged = merge_stack(&local, &remote);
        assert!(!merged.deleted, "rename is newer than the soft delete");
        assert_eq!(merged.title, "renamed");
    }

    #[test]
    fn newer_remote_edit_resurrects_locally_tombstoned_stack_and_label() {
        let mut stack = local_stack();
        stack.deleted = true;
        stack.clocks.deleted = ts(BASE + 300);
        let resurrected = merge_stack(&stack, &remote_stack(1, BASE + 360));
        assert!(!resurrected.deleted, "stack: newer remote edit resurrects");

        let mut label = bound_label(1);
        label.deleted = true;
        label.clocks.deleted = ts(BASE + 300);
        let label_revived = merge_label(&label, &remote_label(1, BASE + 360));
        assert!(
            !label_revived.deleted,
            "label: newer remote edit resurrects"
        );
    }

    #[test]
    fn older_remote_edit_keeps_local_stack_and_label_tombstones() {
        let mut stack = local_stack();
        stack.deleted = true;
        stack.clocks.deleted = ts(BASE + 300);
        assert!(merge_stack(&stack, &remote_stack(1, BASE + 60)).deleted);

        let mut label = bound_label(1);
        label.deleted = true;
        label.clocks.deleted = ts(BASE + 300);
        assert!(merge_label(&label, &remote_label(1, BASE + 60)).deleted);
    }

    #[test]
    fn remote_task_with_unmapped_stack_is_not_adopted() {
        // The single unmapped-stack strategy: adoption is deferred (None)
        // instead of fabricating a dangling stack binding.
        let remote = remote_task(1, 9, BASE + 60);
        let adopted = adopt_remote_task(
            &remote,
            TaskId::from(uuid::Uuid::from_u128(778)),
            &RemoteIndex::default(),
        );
        assert!(adopted.is_none());
    }

    #[test]
    fn new_remote_task_adopts_with_resolved_labels() {
        let label_id = LabelId::from(uuid::Uuid::from_u128(700));
        let mut label_map = RemoteIndex::default();
        label_map
            .stack_by_ref
            .insert(stack_ref(1), StackId::from(uuid::Uuid::from_u128(701)));
        label_map.label_by_ref.insert(
            crate::ids::RemoteLabelRef {
                board: board(REMOTE_BOARD_NUM),
                label: crate::ids::RemoteLabelId::deck(5),
            },
            label_id,
        );

        let mut remote = remote_task(1, 9, BASE + 60);
        remote.labels.insert(crate::ids::RemoteLabelId::deck(5));

        let state = base_state(bound_task(1));
        // The index for the merge comes from the state; the label binding
        // arrives through the pipeline after label adoption. Simulate the
        // post-adoption index by merging directly with the extended map.
        let adopted = adopt_remote_task(
            &remote,
            TaskId::from(uuid::Uuid::from_u128(777)),
            &label_map,
        )
        .expect("mapped stack adopts");
        assert_eq!(adopted.live_labels(), BTreeSet::from([label_id]));
        assert_eq!(adopted.clocks.title, remote.last_modified);
        assert_eq!(adopted.remote_seen, Some(remote.last_modified));
        assert!(!adopted.deleted);
        let _ = state;
    }

    #[test]
    fn merge_label_adopts_newer_title_and_color() {
        let merged = merge_label(&bound_label(1), &remote_label(1, BASE + 60));
        assert_eq!(merged.title, "label 1 renamed");
        assert_eq!(merged.color.as_str(), "0000ff");
        assert_eq!(merged.clocks.title, ts(BASE + 60));
        assert!(!merged.deleted);
    }

    #[test]
    fn merge_label_tie_keeps_local() {
        let merged = merge_label(&bound_label(1), &remote_label(1, BASE));
        assert_eq!(merged.title, "label 1");
        assert_eq!(merged.color.as_str(), "00ff00");
    }

    #[test]
    fn newer_local_label_edit_beats_older_remote_delete() {
        let mut local = bound_label(1);
        local.title = "renamed locally".into();
        local.clocks.title = ts(BASE + 480);
        let mut remote = remote_label(1, BASE + 420);
        remote.deleted_at = Some(ts(BASE + 420));

        let merged = merge_label(&local, &remote);
        assert!(!merged.deleted);
        assert_eq!(merged.title, "renamed locally");
    }

    #[test]
    fn newer_remote_label_delete_beats_older_local_edit() {
        let mut local = bound_label(1);
        local.title = "renamed locally".into();
        local.clocks.title = ts(BASE + 300);
        let mut remote = remote_label(1, BASE + 420);
        remote.deleted_at = Some(ts(BASE + 420));

        let merged = merge_label(&local, &remote);
        assert!(merged.deleted);
        assert_eq!(merged.clocks.deleted, ts(BASE + 420));
    }

    #[test]
    fn merge_board_adopts_a_remote_newer_title() {
        let mut local = local_board();
        local.clocks.title = ts(BASE + 60); // a local rename
        let remote = remote_board(REMOTE_BOARD_NUM, BASE + 120);
        let merged = merge_board(&local, &remote);
        assert_eq!(merged.title, remote.title.clone());
        assert_eq!(merged.clocks.title, ts(BASE + 120));
    }

    #[test]
    fn merge_board_keeps_a_local_newer_title() {
        let mut local = local_board();
        local.title = "locally renamed".into();
        local.clocks.title = ts(BASE + 600);
        let remote = remote_board(REMOTE_BOARD_NUM, BASE + 120);
        let merged = merge_board(&local, &remote);
        assert_eq!(merged.title, "locally renamed");
        assert_eq!(merged.clocks.title, ts(BASE + 600));
        // The freshness gate still advances the observation stamp.
        assert_eq!(merged.remote_seen, Some(ts(BASE + 120)));
    }

    #[test]
    fn merge_board_epoch_local_title_always_loses() {
        // A never-locally-renamed board carries the epoch clock and
        // behaves exactly like the pre-clock remote-wins adoption.
        let mut local = local_board();
        local.clocks.title = crate::entities::BoardClocks::epoch();
        assert_eq!(local.clocks.title, crate::entities::BoardClocks::epoch());
        let mut remote = remote_board(REMOTE_BOARD_NUM, BASE + 120);
        remote.title = "remote title".into();
        let merged = merge_board(&local, &remote);
        assert_eq!(merged.title, "remote title");
        assert_eq!(merged.clocks.title, ts(BASE + 120));
    }

    #[test]
    fn adopt_board_after_push_takes_the_echo_title_and_stamp() {
        let mut local = local_board();
        local.title = "renamed".into();
        local.clocks.title = ts(BASE + 60);
        let echo = remote_board(REMOTE_BOARD_NUM, BASE + 120);
        let merged = adopt_board_after_push(&local, &echo);
        assert_eq!(merged.title, echo.title.clone());
        assert_eq!(merged.clocks.title, ts(BASE + 120));
        assert_eq!(merged.remote_seen, Some(ts(BASE + 120)));
        assert!(merged.remote.is_some());
        assert!(!merged.deleted);
    }

    #[test]
    fn adopt_board_if_newer_adopts_when_newer_and_keeps_local_on_tie() {
        let local = base_state(bound_task(1))
            .boards
            .values()
            .next()
            .unwrap()
            .clone();

        let merged = adopt_board_if_newer(&local, &remote_board(REMOTE_BOARD_NUM, BASE + 60));
        assert_eq!(merged.title, "board 77");

        let tie = adopt_board_if_newer(&local, &remote_board(REMOTE_BOARD_NUM, BASE));
        assert_eq!(tie, local, "tie keeps local");
    }

    #[test]
    fn adopt_board_if_newer_treats_missing_remote_seen_as_oldest() {
        let mut local = base_state(bound_task(1))
            .boards
            .values()
            .next()
            .unwrap()
            .clone();
        local.remote_seen = None;

        let merged = adopt_board_if_newer(&local, &remote_board(REMOTE_BOARD_NUM, 0));
        assert_eq!(merged.title, "board 77");
        assert_eq!(merged.remote_seen, Some(ts(0)));
    }

    #[test]
    fn adopt_remote_board_stamps_remote_content() {
        let id = crate::ids::BoardId::from(uuid::Uuid::from_u128(1234));
        let adopted = adopt_remote_board(
            &remote_board(99, BASE + 5),
            crate::test_support::test_connector(),
            id,
        );
        assert_eq!(adopted.id, id);
        assert_eq!(
            adopted.remote,
            crate::test_support::test_binding(board(99)),
            "the adopt-new mint carries the passed connector tag"
        );
        assert_eq!(adopted.remote_seen, Some(ts(BASE + 5)));
        assert!(!adopted.deleted);
    }

    #[test]
    fn adopt_remote_stack_binds_board_and_stamps_clocks() {
        let id = StackId::from(uuid::Uuid::from_u128(4321));
        let board_id = crate::ids::BoardId::from(uuid::Uuid::from_u128(800));
        let adopted = adopt_remote_stack(&remote_stack(3, BASE + 5), id, board_id);
        assert_eq!(adopted.remote, Some(stack_ref(3)));
        assert_eq!(adopted.board, board_id);
        assert_eq!(adopted.clocks.title, ts(BASE + 5));
        assert!(!adopted.deleted);

        let mut deleted = remote_stack(3, BASE + 5);
        deleted.deleted_at = Some(ts(BASE + 5));
        let tombstone = adopt_remote_stack(&deleted, id, board_id);
        assert!(tombstone.deleted);
    }

    #[test]
    fn adopt_stack_after_push_is_unconditional() {
        let mut local = local_stack();
        local.remote = None;
        local.title = "  padded  ".into();
        let mut echo = remote_stack(1, BASE + 60);
        echo.title = "padded".into();

        let merged = adopt_stack_after_push(&local, &echo);
        assert_eq!(merged.title, "padded");
        assert_eq!(merged.remote, Some(stack_ref(1)));
        assert_eq!(merged.clocks.title, echo.last_modified);
    }

    #[test]
    fn adopt_label_after_push_is_unconditional() {
        let mut local = bound_label(1);
        local.remote = None;
        let mut echo = remote_label(1, BASE + 60);
        echo.title = "normalized".into();

        let merged = adopt_label_after_push(&local, &echo);
        assert_eq!(merged.title, "normalized");
        assert_eq!(merged.remote, Some(echo.id));
        assert_eq!(merged.clocks.title, echo.last_modified);
        assert!(!merged.deleted);
    }

    #[test]
    fn finalize_pushed_task_delete_clears_binding() {
        let mut local = bound_task(1);
        local.deleted = true;
        let finalized = finalize_pushed_task_delete(&local);
        assert!(finalized.deleted);
        assert!(finalized.remote.is_none());
        assert!(finalized.remote_seen.is_none());
        assert_eq!(finalized.title, local.title, "content is kept");
    }

    #[test]
    fn merge_task_adopts_position_through_the_stack_index() {
        let mut local = bound_task(1);
        local.order = 42;
        let mut ctx = RemoteIndex::default();
        ctx.stack_by_ref.insert(stack_ref(1), local.stack);

        let mut remote = remote_task(1, 1, BASE + 60);
        remote.order = 77;

        let merged = merge_task(&local, &remote, &ctx, true);
        assert_eq!(
            merged.stack, local.stack,
            "remote stack maps to the local one"
        );
        assert_eq!(merged.order, 77, "position adopted as one unit");
        assert_eq!(merged.clocks.position, ts(BASE + 60));

        // Unmapped remote stack: the composite position is kept as a unit.
        let mut unmapped = RemoteIndex::default();
        unmapped
            .stack_by_ref
            .insert(stack_ref(9), StackId::from(uuid::Uuid::from_u128(5)));
        let kept = merge_task(&local, &remote, &unmapped, true);
        assert_eq!(kept.stack, local.stack);
        assert_eq!(kept.order, 42, "unmapped stack keeps the whole position");
    }

    #[test]
    fn merge_board_field_verdicts_are_independent() {
        // A newer remote write on the title must not lose a newer local
        // color/archived edit, and vice versa (the 2026-10-18 amendment:
        // boards complete the per-field merge).
        let mut local = local_board();
        local.color = crate::entities::Color::new("123456");
        local.clocks.color = ts(BASE + 480); // local color edit at 10:08
        local.archived = true;
        local.clocks.archived = ts(BASE + 490);
        // The title clock is older than the remote stamp below.
        local.clocks.title = ts(BASE + 60);
        let mut remote = remote_board(REMOTE_BOARD_NUM, BASE + 420); // 10:07
        remote.title = "remote title".into();

        let merged = merge_board(&local, &remote);
        assert_eq!(merged.title, "remote title", "older local title loses");
        assert_eq!(merged.clocks.title, ts(BASE + 420));
        assert_eq!(merged.color.as_str(), "123456", "newer local color stands");
        assert_eq!(merged.clocks.color, ts(BASE + 480));
        assert!(merged.archived, "newer local archived stands");
        assert_eq!(merged.clocks.archived, ts(BASE + 490));
    }

    #[test]
    fn merge_board_epoch_clocks_lose_to_any_remote_stamp() {
        let local = local_board(); // every clock at BASE
        let mut remote = remote_board(REMOTE_BOARD_NUM, BASE + 1);
        remote.color = "00ff00".into();
        remote.archived = true;
        let merged = merge_board(&local, &remote);
        assert_eq!(merged.color.as_str(), "00ff00");
        assert!(merged.archived);
        assert_eq!(merged.clocks.color, ts(BASE + 1));
    }

    #[test]
    fn merge_board_tombstone_stands_against_a_pulled_live_board() {
        // The D7 resurrection guard: a locally-deleted board is never
        // resurrected by pulled live content (no restore verb exists).
        let mut local = local_board();
        local.deleted = true;
        local.clocks.deleted = ts(BASE + 300);
        let remote = remote_board(REMOTE_BOARD_NUM, BASE + 360); // strictly newer live pull
        let merged = merge_board(&local, &remote);
        assert!(merged.deleted, "the tombstone stands");
        assert_eq!(merged.clocks.deleted, ts(BASE + 360), "the stamp advances");

        let older = remote_board(REMOTE_BOARD_NUM, BASE + 120);
        let kept = merge_board(&local, &older);
        assert!(kept.deleted);
        assert_eq!(
            kept.clocks.deleted,
            ts(BASE + 300),
            "an older remote write cannot move the tombstone"
        );
    }

    #[test]
    fn adopt_board_after_push_advances_all_four_clocks() {
        let mut local = local_board();
        local.clocks = crate::entities::BoardClocks {
            title: ts(BASE + 60),
            color: ts(BASE + 60),
            archived: ts(BASE + 60),
            deleted: ts(BASE + 60),
        };
        let echo = remote_board(REMOTE_BOARD_NUM, BASE + 120);
        let merged = adopt_board_after_push(&local, &echo);
        assert_eq!(merged.clocks.title, ts(BASE + 120));
        assert_eq!(merged.clocks.color, ts(BASE + 120));
        assert_eq!(merged.clocks.archived, ts(BASE + 120));
        assert_eq!(merged.clocks.deleted, ts(BASE + 120));
    }

    #[test]
    fn adopt_board_after_delete_push_keeps_the_tombstone_and_clears_the_binding() {
        let mut local = local_board();
        local.deleted = true;
        local.clocks.deleted = ts(BASE + 60);
        local.remote = crate::test_support::test_binding(board(REMOTE_BOARD_NUM));
        let echo = remote_board(REMOTE_BOARD_NUM, BASE + 120);
        let finalized = adopt_board_after_delete_push(&local, &echo);
        assert!(finalized.deleted, "a delete echo must never un-delete");
        assert_eq!(finalized.clocks.deleted, ts(BASE + 120));
        assert!(
            finalized.remote.is_none(),
            "the binding clears on confirmation"
        );
        assert_eq!(finalized.remote_seen, Some(ts(BASE + 120)));
    }

    // ---- chunk 4: the native-scheduled gates (D5 flag-arm matrix) ------

    #[test]
    fn merge_task_scheduled_verdict_runs_only_while_native() {
        // The `true` arm is the pre-chunk pin: the remote stamp adopts.
        let mut local = bound_task(1);
        local.clocks.scheduled = ts(BASE - 120);
        let mut remote = remote_task(1, 1, BASE + 300);
        remote.scheduled = Some(ts(BASE + 240));
        let merged = merge_task(&local, &remote, &ctx_of(), true);
        assert_eq!(merged.scheduled, Some(ts(BASE + 240)));

        // The `false` arm: the always-absent remote value must never
        // clobber local state via "remote wins, value null".
        let mut local = bound_task(1);
        local.scheduled = Some(ts(BASE + 100));
        local.clocks.scheduled = ts(BASE + 100);
        let remote = remote_task(1, 1, BASE + 300); // scheduled: None, stamp newer
        let merged = merge_task(&local, &remote, &ctx_of(), false);
        assert_eq!(merged.scheduled, Some(ts(BASE + 100)));
        assert_eq!(merged.clocks.scheduled, ts(BASE + 100));
    }

    #[test]
    fn adopt_task_after_push_keeps_local_scheduled_while_not_native() {
        let ctx = RemoteIndex::default();
        let mut local = bound_task(1);
        local.scheduled = Some(ts(BASE + 100));
        local.clocks.scheduled = ts(BASE + 100);
        // Our capability-gated write sent null: the echo carries None
        // with a newer stamp — adopting it would clobber the local value.
        let mut echo = remote_task(1, 1, BASE + 300);
        echo.scheduled = None;
        let adopted = adopt_task_after_push(&local, &echo, &ctx, false);
        assert_eq!(adopted.scheduled, Some(ts(BASE + 100)));
        assert_eq!(
            adopted.clocks.scheduled,
            ts(BASE + 100),
            "the clock keeps the local truth too (a later fold must see it)"
        );
        // The `true` arm: the server's normalization lands (existing pin's shape).
        let mut echo = remote_task(1, 1, BASE + 300);
        echo.scheduled = Some(ts(BASE - 120));
        let adopted = adopt_task_after_push(&local, &echo, &ctx, true);
        assert_eq!(adopted.scheduled, Some(ts(BASE - 120)));
        assert_eq!(adopted.clocks.scheduled, ts(BASE + 300));
    }

    fn ctx_of() -> RemoteIndex {
        RemoteIndex::default()
    }

    // ---- chunk 4: the sidecar fold primitives -------------------------

    use crate::appdata::{ModeledValue, RuleEntry, RulesEntry, TaskEntry, TaskFieldWrite};
    use crate::pipeline::PendingTaskIntent;

    fn fw(value: ModeledValue, clock_secs: i64) -> TaskFieldWrite {
        TaskFieldWrite {
            value,
            clock: ts(clock_secs),
            by: None,
        }
    }

    fn rules_entry(entries: &[(&str, RuleEntry)]) -> RulesEntry {
        RulesEntry {
            rules: entries
                .iter()
                .map(|(k, e)| ((*k).to_owned(), e.clone()))
                .collect(),
            unknown: std::collections::BTreeMap::new(),
        }
    }

    fn rule_with_clock(updated_secs: i64) -> crate::reminders::ReminderRule {
        crate::reminders::ReminderRule {
            insistence: Insistence::Normal,
            id: crate::ids::ReminderRuleId::from(uuid::Uuid::from_u128(10)),
            task: TaskId::from(uuid::Uuid::from_u128(1)),
            kind: crate::reminders::ReminderKind::DueOffset(
                crate::reminders::ReminderOffset::at_due(),
            ),
            created_at: ts(BASE + 100),
            updated_at: ts(updated_secs),
            by: None,
        }
    }

    #[test]
    fn fold_adopts_newer_document_values_with_the_embedded_clock() {
        let mut merged = bound_task(1);
        let local = bound_task(1);
        let entry = TaskEntry {
            fields: [
                (
                    "effort".to_owned(),
                    fw(
                        ModeledValue::Effort(Some(crate::entities::Effort::new(900))),
                        BASE + 500,
                    ),
                ),
                (
                    "importance".to_owned(),
                    fw(
                        ModeledValue::Importance(Some(crate::entities::Importance::High)),
                        BASE + 500,
                    ),
                ),
            ]
            .into(),
            unmodeled: std::collections::BTreeMap::new(),
        };
        fold_task_app_data(
            &mut merged,
            &local,
            &entry,
            PendingTaskIntent::default(),
            false,
        );
        assert_eq!(merged.effort, Some(crate::entities::Effort::new(900)));
        assert_eq!(merged.clocks.effort, ts(BASE + 500));
        assert_eq!(merged.importance, Some(crate::entities::Importance::High));
        assert_eq!(merged.clocks.importance, ts(BASE + 500));
        // Untouched native fields stay put.
        assert_eq!(merged.title, local.title);
    }

    #[test]
    fn fold_keeps_newer_local_values_and_ties_lose_to_the_document() {
        let mut local = bound_task(1);
        local.urgency = Some(crate::entities::Urgency::High);
        local.clocks.urgency = ts(BASE + 600);
        let mut merged = local.clone();
        // Document older than local: local stands.
        let entry = TaskEntry {
            fields: [(
                "urgency".to_owned(),
                fw(
                    ModeledValue::Urgency(Some(crate::entities::Urgency::Low)),
                    BASE + 500,
                ),
            )]
            .into(),
            unmodeled: std::collections::BTreeMap::new(),
        };
        fold_task_app_data(
            &mut merged,
            &local,
            &entry,
            PendingTaskIntent::default(),
            false,
        );
        assert_eq!(merged.urgency, Some(crate::entities::Urgency::High));
        assert_eq!(merged.clocks.urgency, ts(BASE + 600));

        // Tie: the document wins (the fold's input is a read result).
        let entry_tie = TaskEntry {
            fields: [(
                "urgency".to_owned(),
                fw(
                    ModeledValue::Urgency(Some(crate::entities::Urgency::Low)),
                    BASE + 600,
                ),
            )]
            .into(),
            unmodeled: std::collections::BTreeMap::new(),
        };
        fold_task_app_data(
            &mut merged,
            &local,
            &entry_tie,
            PendingTaskIntent::default(),
            false,
        );
        assert_eq!(merged.urgency, Some(crate::entities::Urgency::Low));
        assert_eq!(merged.clocks.urgency, ts(BASE + 600));
    }

    #[test]
    fn fold_treats_a_cleared_field_as_an_ordinary_write() {
        let mut merged = bound_task(1);
        let mut local = bound_task(1);
        local.effort = Some(crate::entities::Effort::new(5));
        local.clocks.effort = ts(BASE + 100);
        let entry = TaskEntry {
            fields: [(
                "effort".to_owned(),
                fw(ModeledValue::Effort(None), BASE + 500),
            )]
            .into(),
            unmodeled: std::collections::BTreeMap::new(),
        };
        fold_task_app_data(
            &mut merged,
            &local,
            &entry,
            PendingTaskIntent::default(),
            false,
        );
        assert_eq!(merged.effort, None, "null is a cleared-field write");
        assert_eq!(merged.clocks.effort, ts(BASE + 500));

        // An older clear never deletes a newer local value.
        let older = TaskEntry {
            fields: [(
                "effort".to_owned(),
                fw(ModeledValue::Effort(None), BASE + 50),
            )]
            .into(),
            unmodeled: std::collections::BTreeMap::new(),
        };
        fold_task_app_data(
            &mut merged,
            &local,
            &older,
            PendingTaskIntent::default(),
            false,
        );
        assert_eq!(merged.effort, None, "already cleared");
    }

    #[test]
    fn fold_skips_the_scheduled_key_while_the_connector_owns_it() {
        let mut local = bound_task(1);
        local.scheduled = Some(ts(BASE + 100));
        local.clocks.scheduled = ts(BASE + 100);
        let mut merged = local.clone();
        let entry = TaskEntry {
            fields: [(
                "scheduled".to_owned(),
                fw(ModeledValue::Scheduled(Some(ts(BASE + 900))), BASE + 500),
            )]
            .into(),
            unmodeled: std::collections::BTreeMap::new(),
        };
        fold_task_app_data(
            &mut merged,
            &local,
            &entry,
            PendingTaskIntent::default(),
            true,
        );
        assert_eq!(
            merged.scheduled,
            Some(ts(BASE + 100)),
            "native ownership blocks the fold"
        );
        assert_eq!(merged.clocks.scheduled, ts(BASE + 100));
        // While the flag is false, the same document folds.
        fold_task_app_data(
            &mut merged,
            &local,
            &entry,
            PendingTaskIntent::default(),
            false,
        );
        assert_eq!(merged.scheduled, Some(ts(BASE + 900)));
    }

    #[test]
    fn fold_guard_copies_the_value_and_the_embedded_clock() {
        let mut local = bound_task(1);
        local.effort = Some(crate::entities::Effort::new(7));
        local.clocks.effort = ts(BASE + 400);
        let mut merged = local.clone();
        let entry = TaskEntry {
            fields: [(
                "effort".to_owned(),
                fw(
                    ModeledValue::Effort(Some(crate::entities::Effort::new(900))),
                    BASE + 500,
                ),
            )]
            .into(),
            unmodeled: std::collections::BTreeMap::new(),
        };
        let intent = PendingTaskIntent {
            effort: true,
            ..PendingTaskIntent::default()
        };
        fold_task_app_data(&mut merged, &local, &entry, intent, false);
        assert_eq!(merged.effort, Some(crate::entities::Effort::new(7)));
        assert_eq!(merged.clocks.effort, ts(BASE + 400), "the clock copies too");
    }

    #[test]
    fn fold_absence_writes_nothing_and_the_card_stamp_is_never_read() {
        let mut merged = bound_task(1);
        let mut local = bound_task(1);
        local.effort = Some(crate::entities::Effort::new(3));
        local.clocks.effort = ts(BASE + 300);
        local.remote_seen = Some(ts(9_000));
        // An entry with no modeled keys: nothing folds.
        let entry = TaskEntry::default();
        let before = merged.clone();
        fold_task_app_data(
            &mut merged,
            &local,
            &entry,
            PendingTaskIntent::default(),
            false,
        );
        assert_eq!(merged, before, "absence is not deletion; nothing writes");
    }

    #[test]
    fn fold_guarded_scheduled_copies_local_over_a_newer_document_write() {
        // The scheduled lane guard: while a post-read UpdateAppData op
        // is queued, the fold result takes the local value + clock even
        // though the document's clock is newer.
        let mut local = bound_task(1);
        local.scheduled = Some(ts(BASE + 800));
        local.clocks.scheduled = ts(BASE + 800);
        let mut merged = local.clone();
        let entry = TaskEntry {
            fields: [(
                "scheduled".to_owned(),
                fw(ModeledValue::Scheduled(Some(ts(BASE + 100))), BASE + 900),
            )]
            .into(),
            unmodeled: std::collections::BTreeMap::new(),
        };
        let intent = PendingTaskIntent {
            scheduled: true,
            ..PendingTaskIntent::default()
        };
        fold_task_app_data(&mut merged, &local, &entry, intent, false);
        assert_eq!(merged.scheduled, Some(ts(BASE + 800)));
        assert_eq!(merged.clocks.scheduled, ts(BASE + 800));
    }

    #[test]
    fn rules_fold_adopts_and_updates_by_the_embedded_clock() {
        let mut rules = std::collections::BTreeMap::new();
        let existing = rule_with_clock(BASE + 100);
        rules.insert(existing.id, existing.clone());
        let new_id = crate::ids::ReminderRuleId::from(uuid::Uuid::from_u128(11));
        let entry = rules_entry(&[
            (
                "00000000-0000-0000-0000-00000000000a",
                RuleEntry::Rule {
                    insistence: Insistence::Normal,
                    kind: crate::reminders::ReminderKind::DueOffset(
                        crate::reminders::ReminderOffset::before(
                            chrono::TimeDelta::try_minutes(-30).unwrap(),
                        )
                        .unwrap(),
                    ),
                    created: ts(BASE + 100),
                    clock: ts(BASE + 500),
                    by: None,
                },
            ),
            (
                "00000000-0000-0000-0000-00000000000b",
                RuleEntry::Rule {
                    insistence: Insistence::Normal,
                    kind: crate::reminders::ReminderKind::DueOffset(
                        crate::reminders::ReminderOffset::at_due(),
                    ),
                    created: ts(BASE + 400),
                    clock: ts(BASE + 400),
                    by: None,
                },
            ),
        ]);
        let task = TaskId::from(uuid::Uuid::from_u128(1));
        let changes = fold_reminder_rules(&mut rules, task, &entry, false);
        assert_eq!(changes.upserts.len(), 2);
        assert_eq!(changes.deletes, Vec::new());
        // Update: the offset and the clock landed.
        let updated = &rules[&existing.id];
        assert_eq!(
            updated.kind,
            crate::reminders::ReminderKind::DueOffset(
                crate::reminders::ReminderOffset::before(
                    chrono::TimeDelta::try_minutes(-30).unwrap()
                )
                .unwrap()
            )
        );
        assert_eq!(updated.updated_at, ts(BASE + 500));
        // Adopt: the document's UUID verbatim.
        assert!(rules.contains_key(&new_id));
        assert_eq!(rules[&new_id].task, task);
        assert_eq!(rules[&new_id].updated_at, ts(BASE + 400));
    }

    #[test]
    fn rules_fold_carries_the_at_kind_and_repoints_moved_at_rules() {
        // Adopt: an unknown uuid arms with the document's At kind.
        let mut rules = std::collections::BTreeMap::new();
        let adopted_id = crate::ids::ReminderRuleId::from(uuid::Uuid::from_u128(12));
        let at_instant = crate::reminders::AtInstant::whole_second(ts(BASE + 900)).unwrap();
        let entry = rules_entry(&[(
            "00000000-0000-0000-0000-00000000000c",
            RuleEntry::Rule {
                insistence: Insistence::Normal,
                kind: crate::reminders::ReminderKind::At(at_instant),
                created: ts(BASE + 400),
                clock: ts(BASE + 400),
                by: None,
            },
        )]);
        let task = TaskId::from(uuid::Uuid::from_u128(1));
        let changes = fold_reminder_rules(&mut rules, task, &entry, false);
        assert_eq!(changes.upserts.len(), 1);
        assert_eq!(
            rules[&adopted_id].kind,
            crate::reminders::ReminderKind::At(at_instant)
        );
        assert_eq!(rules[&adopted_id].task, task);
        // A moved card re-points the At rule: the recent cross-board
        // fold semantics hold for the absolute-instant kind too.
        let new_task = TaskId::from(uuid::Uuid::from_u128(2));
        let repoint = rules_entry(&[(
            "00000000-0000-0000-0000-00000000000c",
            RuleEntry::Rule {
                insistence: Insistence::Normal,
                kind: crate::reminders::ReminderKind::At(
                    crate::reminders::AtInstant::whole_second(ts(BASE + 950)).unwrap(),
                ),
                created: ts(BASE + 400),
                clock: ts(BASE + 500),
                by: None,
            },
        )]);
        let changes = fold_reminder_rules(&mut rules, new_task, &repoint, false);
        assert_eq!(changes.upserts.len(), 1, "the newer clock updates");
        assert_eq!(
            rules[&adopted_id].task, new_task,
            "the rule follows the folding card"
        );
        assert_eq!(
            rules[&adopted_id].kind,
            crate::reminders::ReminderKind::At(
                crate::reminders::AtInstant::whole_second(ts(BASE + 950)).unwrap()
            ),
            "the update lands the kind"
        );
    }

    #[test]
    fn rules_fold_carries_insistence() {
        // Adopt: an unknown uuid arms with the document's level.
        let mut rules = std::collections::BTreeMap::new();
        let adopted_id = crate::ids::ReminderRuleId::from(uuid::Uuid::from_u128(11));
        let entry = rules_entry(&[(
            "00000000-0000-0000-0000-00000000000b",
            RuleEntry::Rule {
                insistence: Insistence::Alarm,
                kind: crate::reminders::ReminderKind::DueOffset(
                    crate::reminders::ReminderOffset::at_due(),
                ),
                created: ts(BASE + 400),
                clock: ts(BASE + 400),
                by: None,
            },
        )]);
        let task = TaskId::from(uuid::Uuid::from_u128(1));
        let changes = fold_reminder_rules(&mut rules, task, &entry, false);
        assert_eq!(changes.upserts.len(), 1);
        assert_eq!(rules[&adopted_id].insistence, Insistence::Alarm);
        // Clock-gated update: a newer document entry overwrites the
        // local row's level.
        let mut local = rule_with_clock(BASE + 100);
        local.insistence = Insistence::Normal;
        let local_id = local.id;
        let mut rules = std::collections::BTreeMap::new();
        rules.insert(local_id, local);
        let newer = rules_entry(&[(
            "00000000-0000-0000-0000-00000000000a",
            RuleEntry::Rule {
                insistence: Insistence::Alarm,
                kind: crate::reminders::ReminderKind::DueOffset(
                    crate::reminders::ReminderOffset::at_due(),
                ),
                created: ts(BASE + 100),
                clock: ts(BASE + 500),
                by: None,
            },
        )]);
        let changes = fold_reminder_rules(&mut rules, task, &newer, false);
        assert_eq!(changes.upserts.len(), 1);
        assert_eq!(rules[&local_id].insistence, Insistence::Alarm);
        // Clock-older: the local level stands.
        let mut local = rule_with_clock(BASE + 600);
        local.insistence = Insistence::Alarm;
        let local_id = local.id;
        let mut rules = std::collections::BTreeMap::new();
        rules.insert(local_id, local);
        let older = rules_entry(&[(
            "00000000-0000-0000-0000-00000000000a",
            RuleEntry::Rule {
                insistence: Insistence::Normal,
                kind: crate::reminders::ReminderKind::DueOffset(
                    crate::reminders::ReminderOffset::at_due(),
                ),
                created: ts(BASE + 100),
                clock: ts(BASE + 500),
                by: None,
            },
        )]);
        let changes = fold_reminder_rules(&mut rules, task, &older, false);
        assert_eq!(changes.upserts, Vec::new());
        assert_eq!(rules[&local_id].insistence, Insistence::Alarm);
    }

    #[test]
    fn rules_fold_lets_a_newer_local_rule_stand() {
        let mut rules = std::collections::BTreeMap::new();
        let existing = rule_with_clock(BASE + 600);
        rules.insert(existing.id, existing.clone());
        let entry = rules_entry(&[(
            "00000000-0000-0000-0000-00000000000a",
            RuleEntry::Rule {
                insistence: Insistence::Normal,
                kind: crate::reminders::ReminderKind::DueOffset(
                    crate::reminders::ReminderOffset::at_due(),
                ),
                created: ts(BASE + 100),
                clock: ts(BASE + 500),
                by: None,
            },
        )]);
        let changes = fold_reminder_rules(
            &mut rules,
            TaskId::from(uuid::Uuid::from_u128(1)),
            &entry,
            false,
        );
        assert_eq!(changes.upserts, Vec::new());
        assert_eq!(rules[&existing.id].updated_at, ts(BASE + 600));
    }

    #[test]
    fn a_document_wins_rule_fold_repoints_a_rule_stuck_on_the_old_task() {
        // The cross-board move repair (#350): the mover's rule UUIDs are
        // attached to the old (tombstoned) task; when the migrated
        // document entry wins the fold under the adopted card's task,
        // the rule follows the folding card's task (D-S9: the document's
        // card key is the rule's remote scoping).
        let old_task = TaskId::from(uuid::Uuid::from_u128(1));
        let new_task = TaskId::from(uuid::Uuid::from_u128(2));
        let mut local = rule_with_clock(BASE + 100);
        local.task = old_task;
        let mut rules = std::collections::BTreeMap::new();
        rules.insert(local.id, local.clone());
        let entry = rules_entry(&[(
            "00000000-0000-0000-0000-00000000000a",
            RuleEntry::Rule {
                insistence: Insistence::Alarm,
                kind: crate::reminders::ReminderKind::DueOffset(
                    crate::reminders::ReminderOffset::before(
                        chrono::TimeDelta::try_minutes(-30).unwrap(),
                    )
                    .unwrap(),
                ),
                created: ts(BASE + 100),
                clock: ts(BASE + 500),
                by: None,
            },
        )]);
        let changes = fold_reminder_rules(&mut rules, new_task, &entry, false);
        assert_eq!(changes.upserts.len(), 1);
        let repointed = &rules[&local.id];
        assert_eq!(
            repointed.task, new_task,
            "the rule follows the folding card's task"
        );
        assert_eq!(
            repointed.kind,
            crate::reminders::ReminderKind::DueOffset(
                crate::reminders::ReminderOffset::before(
                    chrono::TimeDelta::try_minutes(-30).unwrap()
                )
                .unwrap()
            )
        );
        assert_eq!(repointed.insistence, Insistence::Alarm);
        assert_eq!(repointed.updated_at, ts(BASE + 500));
        // The clock-loses arm keeps the old task: no re-point when the
        // local rule stands.
        let mut stands = rule_with_clock(BASE + 600);
        stands.task = old_task;
        let mut rules = std::collections::BTreeMap::new();
        rules.insert(stands.id, stands.clone());
        let changes = fold_reminder_rules(&mut rules, new_task, &entry, false);
        assert_eq!(changes.upserts, Vec::new());
        assert_eq!(rules[&stands.id].task, old_task);
    }

    #[test]
    fn rules_fold_tombstones_only_strictly_newer() {
        let mut rules = std::collections::BTreeMap::new();
        let existing = rule_with_clock(BASE + 500);
        rules.insert(existing.id, existing.clone());
        // Equal clock: the tombstone does not win (re-create after delete).
        let entry = rules_entry(&[(
            "00000000-0000-0000-0000-00000000000a",
            RuleEntry::Tombstone {
                clock: ts(BASE + 500),
                by: None,
            },
        )]);
        let changes = fold_reminder_rules(
            &mut rules,
            TaskId::from(uuid::Uuid::from_u128(1)),
            &entry,
            false,
        );
        assert_eq!(changes.deletes, Vec::new());
        assert!(rules.contains_key(&existing.id));
        // Strictly newer: gone.
        let newer = rules_entry(&[(
            "00000000-0000-0000-0000-00000000000a",
            RuleEntry::Tombstone {
                clock: ts(BASE + 501),
                by: None,
            },
        )]);
        let changes = fold_reminder_rules(
            &mut rules,
            TaskId::from(uuid::Uuid::from_u128(1)),
            &newer,
            false,
        );
        assert_eq!(changes.deletes, vec![existing.id]);
        assert!(!rules.contains_key(&existing.id));
        // A tombstone for a rule this device never had leaves no trace.
        let stranger = rules_entry(&[(
            "00000000-0000-0000-0000-00000000000c",
            RuleEntry::Tombstone {
                clock: ts(BASE + 999),
                by: None,
            },
        )]);
        let changes = fold_reminder_rules(
            &mut rules,
            TaskId::from(uuid::Uuid::from_u128(1)),
            &stranger,
            false,
        );
        assert_eq!(changes.deletes, Vec::new());
        assert_eq!(rules.len(), 0);
    }

    #[test]
    fn rules_fold_skips_verbatim_and_unparseable_keys() {
        let mut rules = std::collections::BTreeMap::new();
        let entry = rules_entry(&[
            (
                "not-a-uuid",
                RuleEntry::Tombstone {
                    clock: ts(BASE + 999),
                    by: None,
                },
            ),
            (
                "not-a-uuid-either",
                RuleEntry::Rule {
                    insistence: Insistence::Normal,
                    kind: crate::reminders::ReminderKind::DueOffset(
                        crate::reminders::ReminderOffset::at_due(),
                    ),
                    created: ts(BASE + 1),
                    clock: ts(BASE + 2),
                    by: None,
                },
            ),
            (
                "00000000-0000-0000-0000-00000000000d",
                RuleEntry::Verbatim(serde_json::json!({ "future": true })),
            ),
        ]);
        let changes = fold_reminder_rules(
            &mut rules,
            TaskId::from(uuid::Uuid::from_u128(1)),
            &entry,
            false,
        );
        assert_eq!(changes, crate::merge::RuleFoldChanges::default());
    }

    #[test]
    fn rules_fold_guarded_skip_equals_copy_over() {
        // D-S6's collapse: for an adopt+update+tombstone triple, the
        // protected skip must leave exactly the copy-over end state.
        let local_a = rule_with_clock(100); // update target
        let mut rules = std::collections::BTreeMap::new();
        rules.insert(local_a.id, local_a.clone());
        let entry = rules_entry(&[
            (
                "00000000-0000-0000-0000-00000000000a",
                RuleEntry::Rule {
                    insistence: Insistence::Normal,
                    kind: crate::reminders::ReminderKind::DueOffset(
                        crate::reminders::ReminderOffset::at_due(),
                    ),
                    created: ts(BASE + 100),
                    clock: ts(BASE + 900),
                    by: None,
                },
            ),
            (
                "00000000-0000-0000-0000-00000000000b",
                RuleEntry::Rule {
                    insistence: Insistence::Normal,
                    kind: crate::reminders::ReminderKind::DueOffset(
                        crate::reminders::ReminderOffset::at_due(),
                    ),
                    created: ts(BASE + 1),
                    clock: ts(BASE + 1),
                    by: None,
                },
            ),
            (
                "00000000-0000-0000-0000-00000000000a-x",
                RuleEntry::Tombstone {
                    clock: ts(BASE + 900),
                    by: None,
                },
            ),
        ]);
        let mut skipped = rules.clone();
        let changes = fold_reminder_rules(
            &mut skipped,
            TaskId::from(uuid::Uuid::from_u128(1)),
            &entry,
            true,
        );
        assert_eq!(changes, crate::merge::RuleFoldChanges::default());
        assert_eq!(skipped, rules, "skip == nothing happened");
    }

    proptest! {
        #![proptest_config(proptest::test_runner::Config::with_cases(256))]

        #[test]
        fn merge_never_decreases_field_clocks(
            local_ts in 0_i64..10_000,
            remote_ts in 0_i64..10_000,
            card in 1_u64..100,
        ) {
            let mut local = bound_task(card);
            local.clocks = clocks_at(local_ts);
            let remote = remote_task(1, card, remote_ts);

            let ctx = RemoteIndex::default();
            let merged = merge_task(&local, &remote, &ctx, true);

            prop_assert!(merged.clocks.title >= local.clocks.title);
            prop_assert!(merged.clocks.description >= local.clocks.description);
            prop_assert!(merged.clocks.duedate >= local.clocks.duedate);
            prop_assert!(merged.clocks.done >= local.clocks.done);
            prop_assert!(merged.clocks.position >= local.clocks.position);
            prop_assert!(merged.clocks.archived >= local.clocks.archived);
            prop_assert!(merged.clocks.deleted >= local.clocks.deleted);
        }

        #[test]
        fn merge_is_total_and_strictly_newer_wins(
            local_title_clock in 0_i64..10_000,
            remote_ts in 0_i64..10_000,
            card in 1_u64..100,
            local_title in "[a-z]{0,16}",
            remote_title in "[a-z]{0,16}",
        ) {
            let mut local = bound_task(card);
            local.title = local_title.clone();
            local.clocks.title = ts(local_title_clock);
            let mut remote = remote_task(1, card, remote_ts);
            remote.title = remote_title.clone();

            let ctx = RemoteIndex::default();
            let merged = merge_task(&local, &remote, &ctx, true);
            // Total: no panic. Tie-break: strict `>` — equal timestamps keep
            // the local value (this kills `>=` mutants).
            let expected = if remote_ts > local_title_clock {
                remote_title
            } else {
                local_title
            };
            prop_assert_eq!(merged.title.clone(), expected);

            // Idempotence: merging again with the same remote changes nothing.
            let again = merge_task(&merged, &remote, &ctx, true);
            prop_assert_eq!(again, merged);
        }

        #[test]
        fn merge_clocks_are_total_monotone_and_idempotent_at_extremes(
            local_secs in test_support::adversarial_timestamp_seconds(),
            remote_secs in test_support::adversarial_timestamp_seconds(),
            card in 1_u64..100,
        ) {
            // #303: the bounded props above never approach chrono's
            // representable bounds; the same three properties re-asserted
            // where plain `+` would panic.
            let mut local = bound_task(card);
            local.title = "local title".into();
            local.clocks = clocks_at(local_secs);
            let mut remote = remote_task(1, card, remote_secs);
            remote.title = "remote title".into();

            let ctx = RemoteIndex::default();
            let merged = merge_task(&local, &remote, &ctx, true);

            prop_assert!(merged.clocks.title >= local.clocks.title);
            prop_assert!(merged.clocks.description >= local.clocks.description);
            prop_assert!(merged.clocks.duedate >= local.clocks.duedate);
            prop_assert!(merged.clocks.done >= local.clocks.done);
            prop_assert!(merged.clocks.position >= local.clocks.position);
            prop_assert!(merged.clocks.archived >= local.clocks.archived);
            prop_assert!(merged.clocks.deleted >= local.clocks.deleted);

            let expected_title = if remote_secs > local_secs {
                "remote title"
            } else {
                "local title"
            };
            prop_assert_eq!(merged.title.clone(), expected_title, "strict-newer-wins tie-break");

            let again = merge_task(&merged, &remote, &ctx, true);
            prop_assert_eq!(again, merged, "idempotent at the extremes");
        }

        #[test]
        fn membership_merge_is_commutative_and_idempotent(
            l in crate::test_support::membership_state_strategy(),
            r in crate::test_support::membership_state_strategy(),
        ) {
            prop_assert_eq!(crate::merge::merge_membership(l, r), crate::merge::merge_membership(r, l), "commutative");
            prop_assert_eq!(crate::merge::merge_membership(l, l), l, "idempotent");
        }

        #[test]
        fn a_removal_lands_exactly_when_strictly_newer(
            add_secs in 0_i64..10_000,
            remove_secs in 0_i64..10_000,
        ) {
            let added = crate::entities::MembershipState::Added { at: ts(add_secs) };
            let event = crate::entities::MembershipState::Removed { at: ts(remove_secs) };
            let merged = crate::merge::merge_membership(added, event);
            let removed = matches!(merged, crate::entities::MembershipState::Removed { .. });
            prop_assert_eq!(removed, remove_secs > add_secs);
        }

        #[test]
        fn a_stale_re_add_cannot_resurrect_behind_a_tombstone(
            remove_secs in 0_i64..10_000,
            add_secs in 0_i64..10_000,
            events in 2..6usize,
        ) {
            proptest::prop_assume!(add_secs < remove_secs, "the re-add must be stale");
            let mut state = crate::entities::MembershipState::Removed { at: ts(remove_secs) };
            for _ in 0..events {
                state = crate::merge::merge_membership(
                    state,
                    crate::entities::MembershipState::Added { at: ts(add_secs) },
                );
                let resurrected =
                    matches!(state, crate::entities::MembershipState::Added { .. });
                prop_assert!(!resurrected, "every stale re-add stays behind the tombstone");
            }
        }

        #[test]
        fn fold_never_decreases_app_clocks_and_the_guard_dominates(
            doc_secs in 0_i64..10_000,
            local_secs in 0_i64..10_000,
            guarded in proptest::bool::ANY,
            effort in proptest::option::of(0_u64..1_000_000),
        ) {
            let mut local = bound_task(1);
            local.clocks.effort = ts(local_secs);
            let entry = TaskEntry {
                fields: [(
                    "effort".to_owned(),
                    fw(ModeledValue::Effort(effort.map(crate::entities::Effort::new)), doc_secs),
                )]
                .into(),
                unmodeled: std::collections::BTreeMap::new(),
            };
            let intent = PendingTaskIntent {
                effort: guarded,
                ..PendingTaskIntent::default()
            };
            let mut merged = local.clone();
            fold_task_app_data(&mut merged, &local, &entry, intent, false);
            prop_assert!(merged.clocks.effort >= local.clocks.effort);
            if guarded || doc_secs < local_secs {
                prop_assert_eq!(merged.effort, local.effort);
                prop_assert_eq!(merged.clocks.effort, local.clocks.effort);
            } else {
                prop_assert_eq!(merged.effort, effort.map(crate::entities::Effort::new));
                prop_assert_eq!(merged.clocks.effort, ts(doc_secs));
            }
        }
    }

    // ---- chunk B: the dismissals fold (design D-4/D-9) ----------------

    use crate::appdata::{DismissalEntry, DismissalsEntry, dismissal_wire_key};
    use crate::reminders::{ReminderDismissal, ReminderRef};

    fn dismissals_entry(entries: &[(&str, DismissalEntry)]) -> DismissalsEntry {
        DismissalsEntry {
            dismissals: entries
                .iter()
                .map(|(k, e)| ((*k).to_owned(), e.clone()))
                .collect(),
            unknown: std::collections::BTreeMap::new(),
        }
    }

    #[test]
    fn dismissals_fold_adopts_rows_and_replays_are_no_ops() {
        let mut dismissals = BTreeSet::new();
        let key = dismissal_wire_key(
            crate::ids::ReminderRuleId::from(uuid::Uuid::from_u128(0xa)),
            ts(BASE + 100),
        );
        let entry = dismissals_entry(&[(
            &key,
            DismissalEntry::Dismissed {
                dismissed_at: ts(BASE + 110),
                by: None,
            },
        )]);
        let folded = fold_reminder_dismissals(&mut dismissals, &entry);
        assert_eq!(folded.len(), 1);
        assert_eq!(
            folded[0],
            ReminderDismissal {
                reminder: ReminderRef::Rule(crate::ids::ReminderRuleId::from(
                    uuid::Uuid::from_u128(0xa)
                )),
                occurrence: ts(BASE + 100),
                dismissed_at: ts(BASE + 110),
            }
        );
        // The replayed row (the next cycle re-folds the same document)
        // is the accepted no-op.
        let replayed = fold_reminder_dismissals(&mut dismissals, &entry);
        assert_eq!(replayed, Vec::new());
        assert_eq!(dismissals.len(), 1);
    }

    #[test]
    fn dismissals_fold_ignores_verbatim_and_unmodeled_keys() {
        let mut dismissals = BTreeSet::new();
        let entry = dismissals_entry(&[
            (
                "default:00000000-0000-0000-0000-000000000009|2026-04-01T08:00:00+00:00",
                DismissalEntry::Dismissed {
                    dismissed_at: ts(BASE + 1),
                    by: None,
                },
            ),
            (
                "alarm:00000000-0000-0000-0000-000000000009|2026-04-01T08:00:00+00:00",
                DismissalEntry::Dismissed {
                    dismissed_at: ts(BASE + 2),
                    by: None,
                },
            ),
            (
                "future-shape",
                DismissalEntry::Verbatim(serde_json::json!(1)),
            ),
            (
                "garbage",
                DismissalEntry::Dismissed {
                    dismissed_at: ts(BASE),
                    by: None,
                },
            ),
        ]);
        let folded = fold_reminder_dismissals(&mut dismissals, &entry);
        assert_eq!(folded, Vec::new());
        assert!(dismissals.is_empty());
    }

    // ---- #588: the break folds -----------------------------------------

    fn break_rule_row(raw: u128, board: u128) -> crate::reminders::BreakRule {
        crate::reminders::BreakRule {
            id: crate::ids::BreakRuleId::from(uuid::Uuid::from_u128(raw)),
            board: crate::ids::BoardId::from(uuid::Uuid::from_u128(board)),
            label: "time for a break".to_owned(),
            threshold: crate::tracking::WorkThreshold::try_new(
                chrono::TimeDelta::try_seconds(1_500).unwrap(),
            )
            .unwrap(),
            insistence: crate::reminders::Insistence::Normal,
            created_at: ts(BASE),
            by: None,
        }
    }

    fn break_rule_entry(
        label: &str,
        created: chrono::DateTime<Utc>,
        clock: chrono::DateTime<Utc>,
    ) -> crate::appdata::BreakRuleEntry {
        crate::appdata::BreakRuleEntry::Rule {
            label: label.to_owned(),
            threshold: crate::tracking::WorkThreshold::try_new(
                chrono::TimeDelta::try_seconds(1_500).unwrap(),
            )
            .unwrap(),
            created,
            clock,
            insistence: crate::reminders::Insistence::Alarm,
            by: None,
        }
    }

    #[test]
    fn fold_break_rules_adopts_stamps_and_lwws() {
        let board = crate::ids::BoardId::from(uuid::Uuid::from_u128(700));
        let mut break_rules = BTreeMap::new();
        let local = break_rule_row(1, 700);
        break_rules.insert(local.id, local.clone());
        let older = break_rule_row(3, 700);
        break_rules.insert(older.id, older);
        let foreign_uuid = uuid::Uuid::from_u128(2);
        let rows = BTreeMap::from([
            // Newer doc row overwrites, the doc's created wins.
            (
                local.id.as_uuid().to_string(),
                break_rule_entry("doc label", ts(BASE + 5), ts(BASE + 10)),
            ),
            // Unknown UUID adopts with the fold-stamped board.
            (
                foreign_uuid.to_string(),
                break_rule_entry("adopted", ts(BASE + 5), ts(BASE + 10)),
            ),
            // Older row leaves local standing.
            (
                crate::ids::BreakRuleId::from(uuid::Uuid::from_u128(3))
                    .as_uuid()
                    .to_string(),
                break_rule_entry("old", ts(BASE + 1), ts(BASE - 1)),
            ),
        ]);
        let changes = fold_break_rules(&mut break_rules, &rows, board);
        assert_eq!(changes.upserts.len(), 2, "the older row folds nothing");
        assert_eq!(changes.deletes, Vec::new());
        let updated = &break_rules[&local.id];
        assert_eq!(updated.label, "doc label");
        assert_eq!(updated.created_at, ts(BASE + 5));
        assert_eq!(updated.insistence, crate::reminders::Insistence::Alarm);
        let adopted = &break_rules[&crate::ids::BreakRuleId::from(foreign_uuid)];
        assert_eq!(
            adopted.board, board,
            "the fold stamps the locally-bound board"
        );
        assert_eq!(
            adopted.created_at,
            ts(BASE + 5),
            "the row's created stamps the adopt"
        );
        // Pull-side full-tuple tie: local keeps (D-3's unified strict
        // duel — both legs authorless at the same clock keeps local).
        let tie_row = BTreeMap::from([(
            crate::ids::BreakRuleId::from(uuid::Uuid::from_u128(4))
                .as_uuid()
                .to_string(),
            break_rule_entry("tie", ts(BASE + 7), ts(BASE)),
        )]);
        let mut locals = BTreeMap::from([(
            crate::ids::BreakRuleId::from(uuid::Uuid::from_u128(4)),
            break_rule_row(4, 700),
        )]);
        let changes = fold_break_rules(&mut locals, &tie_row, board);
        assert_eq!(changes.upserts.len(), 0);
        assert_eq!(
            locals[&crate::ids::BreakRuleId::from(uuid::Uuid::from_u128(4))].label,
            "time for a break"
        );
    }

    #[test]
    fn fold_break_rules_tombstone_removes_iff_strictly_newer() {
        let board = crate::ids::BoardId::from(uuid::Uuid::from_u128(700));
        let local = break_rule_row(5, 700);
        let mut break_rules = BTreeMap::from([(local.id, local.clone())]);
        // Equal-clock tombstone does not remove (strictly newer only).
        let rows = BTreeMap::from([(
            local.id.as_uuid().to_string(),
            crate::appdata::BreakRuleEntry::Tombstone {
                clock: ts(BASE),
                by: None,
            },
        )]);
        let changes = fold_break_rules(&mut break_rules, &rows, board);
        assert_eq!(changes.deletes, Vec::new());
        assert!(break_rules.contains_key(&local.id));
        // Strictly newer removes.
        let rows = BTreeMap::from([(
            local.id.as_uuid().to_string(),
            crate::appdata::BreakRuleEntry::Tombstone {
                clock: ts(BASE + 1),
                by: None,
            },
        )]);
        let changes = fold_break_rules(&mut break_rules, &rows, board);
        assert_eq!(changes.deletes, vec![local.id]);
        // A tombstone for an unknown id leaves no trace.
        let rows = BTreeMap::from([(
            crate::ids::BreakRuleId::from(uuid::Uuid::from_u128(99))
                .as_uuid()
                .to_string(),
            crate::appdata::BreakRuleEntry::Tombstone {
                clock: ts(BASE + 1),
                by: None,
            },
        )]);
        let changes = fold_break_rules(&mut break_rules, &rows, board);
        assert_eq!(changes.deletes, Vec::new());
    }

    #[test]
    fn fold_break_rules_verbatim_and_bad_keys_never_fold() {
        let board = crate::ids::BoardId::from(uuid::Uuid::from_u128(700));
        let mut break_rules = BTreeMap::new();
        let rows = BTreeMap::from([
            (
                "future-shape".to_owned(),
                crate::appdata::BreakRuleEntry::Verbatim(serde_json::json!({ "fancy": true })),
            ),
            (
                "not-a-uuid".to_owned(),
                break_rule_entry("ghost", ts(BASE), ts(BASE)),
            ),
        ]);
        let changes = fold_break_rules(&mut break_rules, &rows, board);
        assert_eq!(changes.upserts, Vec::new());
        assert!(break_rules.is_empty());
    }

    #[test]
    fn fold_break_dismissals_imports_first_write_wins() {
        let rule = crate::ids::BreakRuleId::from(uuid::Uuid::from_u128(0xb));
        let key = crate::appdata::break_dismissal_wire_key(rule, ts(BASE + 100));
        let entry = dismissals_entry(&[(
            &key,
            DismissalEntry::Dismissed {
                dismissed_at: ts(BASE + 110),
                by: None,
            },
        )]);
        let mut dismissals = BTreeSet::new();
        let folded = fold_break_dismissals(&mut dismissals, &entry);
        assert_eq!(folded.len(), 1);
        assert_eq!(
            folded[0],
            ReminderDismissal {
                reminder: ReminderRef::Break(rule),
                occurrence: ts(BASE + 100),
                dismissed_at: ts(BASE + 110),
            }
        );
        // The replayed fold is the accepted no-op (first-write-wins).
        let replayed = fold_break_dismissals(&mut dismissals, &entry);
        assert_eq!(replayed, Vec::new());
        assert_eq!(dismissals.len(), 1);
    }

    #[test]
    fn fold_break_dismissals_ignores_unparseable_keys_without_dropping() {
        let mut dismissals = BTreeSet::new();
        let entry = dismissals_entry(&[
            // Bare rule grammar: the other family's lane.
            (
                &dismissal_wire_key(
                    crate::ids::ReminderRuleId::from(uuid::Uuid::from_u128(0xc)),
                    ts(BASE + 1),
                ),
                DismissalEntry::Dismissed {
                    dismissed_at: ts(BASE + 1),
                    by: None,
                },
            ),
            (
                "default:00000000-0000-0000-0000-000000000009|2026-04-01T08:00:00+00:00",
                DismissalEntry::Dismissed {
                    dismissed_at: ts(BASE + 2),
                    by: None,
                },
            ),
            (
                "alarm:00000000-0000-0000-0000-000000000009|2026-04-01T08:00:00+00:00",
                DismissalEntry::Dismissed {
                    dismissed_at: ts(BASE + 3),
                    by: None,
                },
            ),
            (
                "break:garbage|2026-04-01T08:00:00+00:00",
                DismissalEntry::Dismissed {
                    dismissed_at: ts(BASE + 4),
                    by: None,
                },
            ),
            (
                "future-shape",
                DismissalEntry::Verbatim(serde_json::json!(1)),
            ),
        ]);
        let folded = fold_break_dismissals(&mut dismissals, &entry);
        assert_eq!(folded, Vec::new());
        assert!(dismissals.is_empty());
    }

    #[test]
    fn orphan_break_dismissals_fold_and_are_inert() {
        // No rule-existence check: the row imports although no device
        // carries the rule (the D-9 fold-order property) — a rule
        // adopted in a later cycle is immediately suppressed.
        let rule = crate::ids::BreakRuleId::from(uuid::Uuid::from_u128(0xd));
        let key = crate::appdata::break_dismissal_wire_key(rule, ts(BASE + 100));
        let entry = dismissals_entry(&[(
            &key,
            DismissalEntry::Dismissed {
                dismissed_at: ts(BASE + 110),
                by: None,
            },
        )]);
        let mut dismissals = BTreeSet::new();
        let folded = fold_break_dismissals(&mut dismissals, &entry);
        assert_eq!(folded.len(), 1);
        assert!(
            dismissals
                .iter()
                .any(|d| d.reminder == ReminderRef::Break(rule)),
            "the orphan fact imports"
        );
        // Analytic inertness: the evaluator never fires it.
        let state = crate::reminders::ReminderState {
            dismissals: dismissals.clone(),
            ..Default::default()
        };
        assert!(state.is_dismissed(&ReminderRef::Break(rule), &ts(BASE + 100)));
    }

    // ---- DR-4/S: the skew interleaving pins (D-4b, #133) ---------------

    /// S1 — audit skew interleaving (i)-residual, the echo shadow. Real
    /// time: the local title edit lands at 10:05:00, the push echo comes
    /// back from a server whose clock is 30 s fast and stamps BASE+330
    /// for a BASE+300 edit, a second local edit lands at 10:05:10, and a
    /// web edit that *really happened at 10:05:05* — before that second
    /// edit — is stamped BASE+335 by the fast server. Stamp order is the
    /// only order the algebra sees, so the real-time-earlier web write
    /// wins the second edit's field. Accepted-by-design loss class (audit
    /// F11-02, P2): D-4c's Δ-band guard does *not* cover this interleaving
    /// (it arbitrates only the resurrect comparisons), so this residue
    /// survives even a triggered guard — permanent debt. Self-healing
    /// bound: the next local title edit re-wins (audit §skew (b)).
    /// `currently_pins_`: a changed policy must consciously rename, not
    /// silently pass.
    #[test]
    fn remote_stamp_beats_newer_local_edit_currently_pins_skew_echo_shadow_residual() {
        let ctx = RemoteIndex::default();

        // First local edit at real 10:05:00.
        let mut edited = bound_task(1);
        edited.title = "edited once".into();
        edited.clocks.title = ts(BASE + 300);

        // The push echo: the 30 s-fast server stamps BASE + 330; echo
        // adoption inflates the title clock past the real horizon — C4's
        // `max`, the skew window's opening.
        let echo = remote_task(1, 1, BASE + 330);
        let after_echo = adopt_task_after_push(&edited, &echo, &ctx, true);
        assert_eq!(after_echo.clocks.title, ts(BASE + 330));

        // Second local edit at real 10:05:10: the engine stamps its
        // honest `now` (BASE + 310), below the echo-inflated horizon —
        // local commands stamp unconditionally, no max.
        let mut edited_twice = after_echo;
        edited_twice.title = "edited twice".into();
        edited_twice.clocks.title = ts(BASE + 310);

        // A web edit really made at 10:05:05 (before the second edit),
        // stamped BASE + 335 by the 30 s-fast server. A distinct title so
        // the winner's provenance is unambiguous.
        let mut remote = remote_task(1, 1, BASE + 335);
        remote.title = "edited on the web".into();

        let merged = merge_task(&edited_twice, &remote, &ctx, true);
        assert_eq!(merged.title, "edited on the web");
        assert_eq!(merged.clocks.title, ts(BASE + 335));
    }

    /// S2 — audit skew interleaving (ii), the resurrect flip, both
    /// directions. The R5 comparison (`ts_r > clocks.deleted`) is correct
    /// given honest clocks — `newer_remote_edit_resurrects_local_tombstone`
    /// / `older_remote_edit_keeps_tombstone` pin exactly that — so this
    /// pin shows the same comparison under lying stamps; it doubles as
    /// the acceptance oracle D-4c's Δ-band guard (act A's direction only)
    /// would be measured against.
    #[test]
    fn resurrect_flip_under_skewed_stamps_currently_pins_skew_resurrect_flip() {
        let ctx = RemoteIndex::default();

        // Act A — server fast ⇒ wrongly resurrects. Real time: the card
        // is deleted at 10:06:00 (honest engine stamp, C3) and a remote
        // write really happened at 10:05:50 — *before* the delete; the
        // 30 s-fast server stamps it BASE + 380 (10:06:20), past the
        // tombstone. The resurrect then stamps the tombstone clock with
        // the lying value, compounding the skew for the next comparison
        // (pipeline-side, the pending DeleteTask re-push is dropped —
        // out of scope here).
        let mut deleted = bound_task(1);
        deleted.deleted = true;
        deleted.clocks.deleted = ts(BASE + 360);
        let remote = remote_task(1, 1, BASE + 380);
        let merged = merge_task(&deleted, &remote, &ctx, true);
        assert!(!merged.deleted, "the server-fast stamp resurrects");
        assert_eq!(merged.clocks.deleted, ts(BASE + 380));
        assert_eq!(merged.remote, Some(card_ref(1, 1)));

        // Act B — local fast ⇒ stale tombstone shields itself. The local
        // clock is 60 s fast: the real 10:06:00 delete is stamped
        // 10:07:00. A genuinely fresher remote edit at real 10:06:30
        // carries the honest server stamp BASE + 390 — below the lying
        // tombstone clock, so the delete stands even though the remote
        // change is newer in real time. Bounded self-healing: the change
        // is observed and can land once server stamps pass 10:07:00.
        let mut deleted = bound_task(1);
        deleted.deleted = true;
        deleted.clocks.deleted = ts(BASE + 420);
        let remote = remote_task(1, 1, BASE + 390);
        let merged = merge_task(&deleted, &remote, &ctx, true);
        assert!(merged.deleted, "the local-fast tombstone shields itself");
        assert_eq!(merged.clocks.deleted, ts(BASE + 420));
        assert_eq!(merged.remote_seen, Some(ts(BASE + 390)));
    }

    /// S3 — audit skew interleaving (iii), the seconds tie. Contract, not
    /// debt: ADR 0004's explicit tie-break (strict `>` in `remote_wins`,
    /// ties keep local) interacting with Deck's documented whole-second
    /// wire resolution — the push truncates the engine's sub-second
    /// `Utc::now()`. Real time: local edit at 10:05:30.400, remote write
    /// genuinely later at 10:05:30.900, truncated to the same wire stamp
    /// ⇒ tie ⇒ local stands. The direction is consistently local-favoring
    /// (safe-leaning); changing it is a deliberate ADR amendment, not
    /// tolerated debt.
    #[test]
    fn same_second_remote_write_loses_to_sub_second_local_edit() {
        let ctx = RemoteIndex::default();

        let mut local = bound_task(1);
        local.title = "edited locally".into();
        local.clocks.title = ts(BASE + 330) + chrono::TimeDelta::try_milliseconds(400).unwrap();

        // The remote write at 10:05:30.900, wire-truncated to 10:05:30.
        let remote = remote_task(1, 1, BASE + 330);

        let merged = merge_task(&local, &remote, &ctx, true);
        assert_eq!(merged.title, "edited locally");
        assert_eq!(
            merged.clocks.title,
            ts(BASE + 330) + chrono::TimeDelta::try_milliseconds(400).unwrap()
        );
    }

    // ---- the remote baseline: blind-spot pin and property catalogue ----

    use crate::entities::RemoteTaskBaseline;

    /// The one field the gate cannot see (D-1d): a remote write that
    /// exactly restores the baseline value is indistinguishable from "no
    /// change" and does not land while a local edit holds the field.
    /// Deterministic and bounded — the next genuine remote change to the
    /// field lands it — and accepted as residue in ADR 0004's amendment.
    /// If the policy ever changes, this pin must be consciously renamed.
    #[test]
    fn remote_revert_to_the_baseline_value_stays_hidden_currently_pins_baseline_revert_blind_spot()
    {
        let mut local = bound_task(1);
        local.title = "edited locally".into();
        local.clocks.title = ts(BASE + 330); // 10:05:30
        let previous = remote_task(1, 1, BASE + 180);
        let local = with_baseline(local, &previous);

        // The remote reverts to exactly the baseline's title, newest stamp.
        let mut remote = remote_task(1, 1, BASE + 360);
        remote.title = previous.title.clone();

        let ctx = RemoteIndex::default();
        let merged = merge_task(&local, &remote, &ctx, true);

        assert_eq!(merged.title, "edited locally", "the revert does not land");
        assert_eq!(merged.clocks.title, ts(BASE + 330));
        // The observation still happened.
        assert_eq!(merged.remote_seen, Some(ts(BASE + 360)));
        assert_eq!(merged.remote_baseline, Some(baseline_of(&remote)));
    }

    /// A `RemoteTask` standing in for the incoming snapshot: fields
    /// derived from a baseline (the untouched subset copies it verbatim),
    /// plus the bookkeeping the baseline does not carry.
    #[allow(clippy::too_many_arguments)] // one argument per perturbed field
    fn remote_from_baseline(
        baseline: &RemoteTaskBaseline,
        touched: &Touched,
        title: String,
        description: String,
        duedate: Option<DateTime<Utc>>,
        scheduled: Option<DateTime<Utc>>,
        done: Option<DateTime<Utc>>,
        order: i64,
        label_num: u64,
        archived: bool,
        stack_num: u64,
        stamp_secs: i64,
        card: u64,
    ) -> RemoteTask {
        let (t, d, du, sc, dn, o, labels, arc, stack) = if touched.nothing {
            (
                baseline.title.clone(),
                baseline.description.clone(),
                baseline.duedate,
                baseline.scheduled,
                baseline.done,
                baseline.order,
                baseline.labels.clone(),
                baseline.archived,
                baseline.stack,
            )
        } else {
            (
                if touched.title {
                    title
                } else {
                    baseline.title.clone()
                },
                if touched.description {
                    description
                } else {
                    baseline.description.clone()
                },
                if touched.duedate {
                    duedate
                } else {
                    baseline.duedate
                },
                if touched.scheduled {
                    scheduled
                } else {
                    baseline.scheduled
                },
                if touched.done { done } else { baseline.done },
                if touched.position {
                    order
                } else {
                    baseline.order
                },
                if touched.labels {
                    BTreeSet::from([crate::ids::RemoteLabelId::deck(label_num)])
                } else {
                    baseline.labels.clone()
                },
                if touched.archived {
                    archived
                } else {
                    baseline.archived
                },
                if touched.position {
                    crate::ids::RemoteStackId::deck(stack_num)
                } else {
                    baseline.stack
                },
            )
        };
        RemoteTask {
            id: card_ref(1, card),
            title: t,
            description: d,
            duedate: du,
            scheduled: sc,
            done: dn,
            stack,
            order: o,
            labels,
            archived: arc,
            last_modified: ts(stamp_secs),
            created_at: ts(stamp_secs),
        }
    }

    /// Which baseline-covered fields the generated remote perturbed.
    /// The bool fields ARE the data — one flag per covered field.
    #[allow(clippy::struct_excessive_bools)]
    #[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
    struct Touched {
        nothing: bool,
        title: bool,
        description: bool,
        duedate: bool,
        scheduled: bool,
        done: bool,
        position: bool,
        labels: bool,
        archived: bool,
    }

    /// P-G1's assertion shape, shared with P-G3's perturbation variant:
    /// outside `touched` the merge keeps local values AND local clocks;
    /// inside, the remote value lands iff it wins the field's LWW
    /// comparison (scheduled additionally behind its lane gate); the
    /// observation facts advance unconditionally; no clock decreases.
    #[allow(clippy::too_many_arguments)]
    fn assert_baseline_gate(
        local: &Task,
        remote: &RemoteTask,
        merged: &Task,
        touched: Touched,
        native_scheduled: bool,
    ) {
        let ts_r = remote.last_modified;
        let wins = |clock: chrono::DateTime<Utc>| ts_r > clock;

        let (title_wins, description_wins) = if touched.nothing {
            (false, false)
        } else {
            (touched.title, touched.description)
        };
        // Outside the touched set (or untouched): local value + clock.
        if !title_wins || !wins(local.clocks.title) {
            assert_eq!(&merged.title, &local.title);
            assert_eq!(merged.clocks.title, local.clocks.title);
        } else {
            assert_eq!(&merged.title, &remote.title);
            assert_eq!(merged.clocks.title, ts_r);
        }
        if !description_wins || !wins(local.clocks.description) {
            assert_eq!(&merged.description, &local.description);
            assert_eq!(merged.clocks.description, local.clocks.description);
        } else {
            assert_eq!(&merged.description, &remote.description);
            assert_eq!(merged.clocks.description, ts_r);
        }
        let duedate_touched = !touched.nothing && touched.duedate;
        if !duedate_touched {
            assert_eq!(merged.duedate, local.duedate);
            assert_eq!(merged.clocks.duedate, local.clocks.duedate);
        } else if wins(local.clocks.duedate) {
            assert_eq!(merged.duedate, remote.duedate);
            assert_eq!(merged.clocks.duedate, ts_r);
        } else {
            assert_eq!(merged.duedate, local.duedate);
            assert_eq!(merged.clocks.duedate, local.clocks.duedate);
        }
        let scheduled_touched = !touched.nothing && touched.scheduled;
        if !scheduled_touched || !native_scheduled || !wins(local.clocks.scheduled) {
            assert_eq!(merged.scheduled, local.scheduled);
            assert_eq!(merged.clocks.scheduled, local.clocks.scheduled);
        } else {
            assert_eq!(merged.scheduled, remote.scheduled);
            assert_eq!(merged.clocks.scheduled, ts_r);
        }
        let done_touched = !touched.nothing && touched.done;
        if !done_touched {
            assert_eq!(merged.done, local.done);
            assert_eq!(merged.clocks.done, local.clocks.done);
        } else if wins(local.clocks.done) {
            assert_eq!(merged.done, remote.done);
            assert_eq!(merged.clocks.done, ts_r);
        } else {
            assert_eq!(merged.done, local.done);
            assert_eq!(merged.clocks.done, local.clocks.done);
        }
        // The composite keeps local as a unit either way: untouched, or
        // touched-but-suppressed because the property's ctx maps no stack
        // (R8's unit semantics dominate in both branches).
        assert_eq!(merged.stack, local.stack);
        assert_eq!(merged.order, local.order);
        assert_eq!(merged.clocks.position, local.clocks.position);
        // Labels are per-membership OR-set state: an unchanged remote set
        // emits no events; a changed set diffs against the baseline in
        // remote vocabulary and maps each id through the property's ctx
        // — which resolves nothing, so no event applies and the map is
        // byte-identical either way (unmapped ids are skipped, dominance
        // in its quiet form).
        assert_eq!(&merged.label_memberships, &local.label_memberships);
        let archived_touched = !touched.nothing && touched.archived;
        if !archived_touched {
            assert_eq!(merged.archived, local.archived);
            assert_eq!(merged.clocks.archived, local.clocks.archived);
        } else if wins(local.clocks.archived) {
            assert_eq!(merged.archived, remote.archived);
            assert_eq!(merged.clocks.archived, ts_r);
        } else {
            assert_eq!(merged.archived, local.archived);
            assert_eq!(merged.clocks.archived, local.clocks.archived);
        }

        // The observation facts advance unconditionally.
        assert_eq!(merged.remote_seen, Some(ts_r));
        assert_eq!(merged.remote_baseline, Some(RemoteTaskBaseline::of(remote)));

        // An unapplied observation advances nothing: no clock decreases.
        assert!(merged.clocks.title >= local.clocks.title);
        assert!(merged.clocks.description >= local.clocks.description);
        assert!(merged.clocks.duedate >= local.clocks.duedate);
        assert!(merged.clocks.scheduled >= local.clocks.scheduled);
        assert!(merged.clocks.done >= local.clocks.done);
        assert!(merged.clocks.position >= local.clocks.position);
        assert!(merged.clocks.archived >= local.clocks.archived);
    }

    proptest! {
        #![proptest_config(proptest::test_runner::Config::with_cases(256))]

        /// P-G1 — the acceptance property: fields outside the diff's
        /// touched set keep local values AND clocks; fields inside apply
        /// exactly under the (conjunctive) gate.
        #[test]
        fn baseline_gate_is_per_field_anti_clobber(
            local in crate::test_support::task_strategy(),
            baseline in crate::test_support::remote_task_baseline_strategy(),
            touched_title in proptest::bool::ANY,
            touched_description in proptest::bool::ANY,
            touched_duedate in proptest::bool::ANY,
            touched_scheduled in proptest::bool::ANY,
            touched_done in proptest::bool::ANY,
            touched_position in proptest::bool::ANY,
            touched_labels in proptest::bool::ANY,
            touched_archived in proptest::bool::ANY,
            title in "[a-z]{0,16}",
            description in "[a-z]{0,16}",
            duedate in proptest::option::of(0_i64..10_000),
            scheduled in proptest::option::of(0_i64..10_000),
            done in proptest::option::of(0_i64..10_000),
            order in -1_000_i64..=1_000,
            label_num in 1_u64..100,
            archived in proptest::bool::ANY,
            stack_num in 1_u64..100,
            stamp_secs in 0_i64..10_000,
            native_scheduled in proptest::bool::ANY,
        ) {
            let touched = Touched {
                nothing: false,
                title: touched_title,
                description: touched_description,
                duedate: touched_duedate,
                scheduled: touched_scheduled,
                done: touched_done,
                position: touched_position,
                labels: touched_labels,
                archived: touched_archived,
            };
            let remote = remote_from_baseline(
                &baseline, &touched, title, description,
                duedate.map(ts), scheduled.map(ts), done.map(ts),
                order, label_num, archived, stack_num, stamp_secs,
                1,
            );
            let mut local = local;
            local.remote_baseline = Some(baseline);

            let ctx = RemoteIndex::default();
            let merged = merge_task(&local, &remote, &ctx, native_scheduled);

            assert_baseline_gate(&local, &remote, &merged, touched, native_scheduled);
        }

        /// P-G2 — the baseline path is idempotent: re-merging the merged
        /// task with the same snapshot is a fixpoint.
        #[test]
        fn baseline_merge_is_idempotent(
            local in crate::test_support::task_strategy(),
            baseline in crate::test_support::remote_task_baseline_strategy(),
            touched_title in proptest::bool::ANY,
            touched_description in proptest::bool::ANY,
            touched_duedate in proptest::bool::ANY,
            touched_scheduled in proptest::bool::ANY,
            touched_done in proptest::bool::ANY,
            touched_position in proptest::bool::ANY,
            touched_labels in proptest::bool::ANY,
            touched_archived in proptest::bool::ANY,
            title in "[a-z]{0,16}",
            description in "[a-z]{0,16}",
            duedate in proptest::option::of(0_i64..10_000),
            scheduled in proptest::option::of(0_i64..10_000),
            done in proptest::option::of(0_i64..10_000),
            order in -1_000_i64..=1_000,
            label_num in 1_u64..100,
            archived in proptest::bool::ANY,
            stack_num in 1_u64..100,
            stamp_secs in 0_i64..10_000,
            native_scheduled in proptest::bool::ANY,
        ) {
            let touched = Touched {
                nothing: false,
                title: touched_title,
                description: touched_description,
                duedate: touched_duedate,
                scheduled: touched_scheduled,
                done: touched_done,
                position: touched_position,
                labels: touched_labels,
                archived: touched_archived,
            };
            let remote = remote_from_baseline(
                &baseline, &touched, title, description,
                duedate.map(ts), scheduled.map(ts), done.map(ts),
                order, label_num, archived, stack_num, stamp_secs,
                1,
            );
            let mut local = local;
            local.remote_baseline = Some(baseline);

            let ctx = RemoteIndex::default();
            let once = merge_task(&local, &remote, &ctx, native_scheduled);
            let twice = merge_task(&once, &remote, &ctx, native_scheduled);
            prop_assert_eq!(twice, once);
        }

        /// P-G3 — the echo round trip (design §5's drift risk): a pull
        /// carrying exactly the echoed values leaves no spurious diff,
        /// and a later genuine diff reads against the echo reference.
        #[test]
        fn push_echo_pull_leaves_no_spurious_diff(
            local in crate::test_support::task_strategy(),
            echo in crate::test_support::remote_task_strategy(),
            pull_secs in 0_i64..10_000,
            perturb in proptest::bool::ANY,
            perturbed_title in "[a-z]{0,16}",
            native_scheduled in proptest::bool::ANY,
        ) {
            // The echo adoption needs a mapped stack; map the echo's.
            let local_stack = crate::ids::StackId::from(uuid::Uuid::from_u128(900));
            let mut ctx = RemoteIndex::default();
            ctx.stack_by_ref
                .insert(
                    crate::ids::RemoteStackRef {
                        board: echo.id.board,
                        stack: echo.id.stack,
                    },
                    local_stack,
                );

            let adopted = adopt_task_after_push(&local, &echo, &ctx, native_scheduled);

            // The next pull shows the same values with a newer stamp.
            let mut remote2 = echo.clone();
            remote2.last_modified = ts(pull_secs);
            let touched = if perturb {
                remote2.title = perturbed_title;
                Touched { nothing: false, title: true, ..Touched::default() }
            } else {
                Touched { nothing: true, ..Touched::default() }
            };

            let merged = merge_task(&adopted, &remote2, &ctx, native_scheduled);

            assert_baseline_gate(&adopted, &remote2, &merged, touched, native_scheduled);
        }
    }
}

#[cfg(test)]
mod stamp_survival_tests {
    //! The compile-forced None-carriage's binding proof (the
    //! dispatcher's condition on the production fold arms): an incoming
    //! wire record that carries NO stamp/span legs (chunk-1 records)
    //! must not wipe a local row's stored stamps or pause span — an
    //! old-wire peer syncing to this device leaves them untouched. The
    //! `Some(local)` arms assign field-by-field and never mention the
    //! new fields; these tests pin that.

    use super::*;
    use crate::ids::{AuthorId, TaskId};

    fn ts(secs: i64) -> chrono::DateTime<chrono::Utc> {
        chrono::TimeZone::timestamp_opt(&chrono::Utc, secs, 0)
            .single()
            .expect("instant")
    }

    fn author() -> AuthorId {
        AuthorId::from_uuid(uuid::Uuid::from_u128(0x7))
    }

    /// The graduated chunk-1 pin, amended in place per plan C3-4 (the
    /// "wire has no legs" fact retired by the D12 carriage; renamed from
    /// `a_wire_record_without_stamp_legs_never_wipes_local_stamps`): a
    /// stamp leg the remote LOSES never wipes the local stamp, while a
    /// leg the remote WINS adopts the winner's stamp — an old-format
    /// winner's row write genuinely is the field's last write, so
    /// materializing its rank is honest, not a wipe (the won-leg-less
    /// materialization is pinned by `per_field_fold_tests::
    /// fold_a_won_leg_from_a_leg_less_record_materializes_the_row_
    /// write_rank`).
    #[test]
    fn a_stamp_leg_the_remote_loses_never_wipes_the_local_stamp() {
        let task = TaskId::from(uuid::Uuid::from_u128(0x1281));
        let entry_id = crate::ids::TimeEntryId::from(uuid::Uuid::from_u128(0xE07));
        let stamp = crate::tracking::FieldStamp {
            clock: ts(5_000),
            by: Some(author()),
        };
        let mut tracking = crate::tracking::TrackingState {
            entries: [(
                entry_id,
                crate::tracking::TimeEntry {
                    id: entry_id,
                    task,
                    task_title: "local".into(),
                    start: ts(1_000),
                    end: Some(ts(2_000)),
                    created_at: ts(1_000),
                    updated_at: ts(3_000),
                    kind: crate::tracking::TimeEntryKind::Work,
                    by: Some(author()),
                    start_stamp: Some(stamp.clone()),
                    end_stamp: Some(stamp.clone()),
                },
            )]
            .into_iter()
            .collect(),
        };
        // A newer wire row whose start leg's stamp LOSES to the local
        // one (the remote adopted an older start write) while the row
        // clock wins — the D13 walk-1 shape.
        let rows = [(
            entry_id.as_uuid().to_string(),
            crate::appdata::TimeEntryRecord::Entry {
                task: Some("1281".to_owned()),
                title: "remote title".to_owned(),
                start: ts(500),
                end: Some(ts(7_000)),
                created: ts(6_000),
                clock: ts(8_000),
                kind: crate::tracking::TimeEntryKind::Work,
                by: Some(author()),
                start_stamp: Some(crate::appdata::StampRecord {
                    clock: ts(500),
                    by: Some(author()),
                }),
                end_stamp: Some(crate::appdata::StampRecord {
                    clock: ts(8_000),
                    by: Some(author()),
                }),
            },
        )]
        .into_iter()
        .collect();
        let cards = [("1281".to_owned(), task)].into_iter().collect();
        fold_time_entries(&mut tracking, &rows, &cards);

        let local = &tracking.entries[&entry_id];
        assert_eq!(local.task_title, "remote title", "the row duel won");
        assert_eq!(local.updated_at, ts(8_000), "the newer clock won");
        assert_eq!(local.start, ts(1_000), "the lost leg keeps the local value");
        assert_eq!(
            local.start_stamp,
            Some(stamp),
            "the lost leg keeps the local stamp"
        );
        assert_eq!(local.end, Some(ts(7_000)), "the won leg adopts the value");
        assert_eq!(
            local.end_stamp,
            Some(crate::tracking::FieldStamp {
                clock: ts(8_000),
                by: Some(author()),
            }),
            "the won leg adopts the winner's stamp"
        );
    }

    /// The habit twin, extended per plan C3-4/f15 (the chunk-1 fixture
    /// flipped to a LOST row: the span adopts only with the won row
    /// duel, so a lost row — span leg absent (`None`) or present —
    /// never wipes or replaces the local span; a won row adopts the
    /// triple wholesale, pinned by the two wire-leg variants below).
    #[test]
    fn a_wire_record_without_span_legs_never_wipes_the_local_pause_span() {
        let habit_id = crate::ids::HabitId::from(uuid::Uuid::from_u128(0x606));
        let board = crate::ids::BoardId::from(uuid::Uuid::from_u128(0x603));
        let target = crate::habit::HabitTarget::PerDay(crate::habit::NonZeroCount::new(3).unwrap());
        let span = crate::habit::PauseSpan {
            from: ts(1_700_000_000),
            until: ts(1_700_086_400),
        };
        let mut habits = crate::habit::HabitState::default();
        habits.habits.insert(
            habit_id,
            super::per_field_fold_tests::habit_fixture(
                habit_id,
                board,
                3_000,
                Some(chrono::NaiveDate::from_ymd_opt(2026, 11, 20).expect("date")),
                Some(span.clone()),
                Some(author()),
            ),
        );
        // An OLDER wire row (the effective clock loses the duel), and a
        // span-less one: nothing adopts, the local pause stays intact.
        let rows = [(
            habit_id.as_uuid().to_string(),
            crate::appdata::HabitRecord::Live {
                title: "remote title".to_owned(),
                description: String::new(),
                target,
                order: 1,
                anchor_time: None,
                anchor_day: None,
                paused_until: None,
                scheduled_days: None,
                reminder: None,
                clocks: crate::habit::HabitClocks::all(ts(2_000)),
                continued_from: None,
                by: Some(author()),
                pause_span: None,
            },
        )]
        .into_iter()
        .collect();
        fold_habits(&mut habits, &rows, board);

        let local = &habits.habits[&habit_id];
        assert_eq!(local.title, "shared", "the lost row is inert");
        assert_eq!(
            local.pause_span,
            Some(span),
            "the lost span-less row never wipes the local pause span"
        );
        assert_eq!(
            local.paused_until,
            Some(chrono::NaiveDate::from_ymd_opt(2026, 11, 20).expect("date")),
            "the lost row never touches the through-date"
        );
        assert_eq!(
            local.clocks.title,
            ts(3_000),
            "the lost row never bumps the clocks"
        );
    }

    /// f15's wire-leg variant: a LOST row that CARRIES a span leg also
    /// never wipes or replaces the local span (the span is row-level
    /// carriage — it moves only with a won row duel).
    #[test]
    fn a_lost_row_with_a_pause_span_leg_never_wipes_the_local_span() {
        let habit_id = crate::ids::HabitId::from(uuid::Uuid::from_u128(0x607));
        let board = crate::ids::BoardId::from(uuid::Uuid::from_u128(0x603));
        let target = crate::habit::HabitTarget::PerDay(crate::habit::NonZeroCount::new(3).unwrap());
        let local_span = crate::habit::PauseSpan {
            from: ts(1_700_000_000),
            until: ts(1_700_086_400),
        };
        let remote_span = crate::habit::PauseSpan {
            from: ts(1_600_000_000),
            until: ts(1_600_086_400),
        };
        let mut habits = crate::habit::HabitState::default();
        habits.habits.insert(
            habit_id,
            super::per_field_fold_tests::habit_fixture(
                habit_id,
                board,
                3_000,
                Some(chrono::NaiveDate::from_ymd_opt(2026, 11, 20).expect("date")),
                Some(local_span.clone()),
                Some(author()),
            ),
        );
        let rows = [(
            habit_id.as_uuid().to_string(),
            crate::appdata::HabitRecord::Live {
                title: "remote title".to_owned(),
                description: String::new(),
                target,
                order: 1,
                anchor_time: None,
                anchor_day: None,
                paused_until: Some(chrono::NaiveDate::from_ymd_opt(2026, 11, 1).expect("date")),
                scheduled_days: None,
                reminder: None,
                clocks: crate::habit::HabitClocks::all(ts(2_000)),
                continued_from: None,
                by: Some(author()),
                pause_span: Some(remote_span),
            },
        )]
        .into_iter()
        .collect();
        fold_habits(&mut habits, &rows, board);

        let local = &habits.habits[&habit_id];
        assert_eq!(local.title, "shared", "the lost row is inert");
        assert_eq!(
            local.pause_span,
            Some(local_span),
            "the lost row's own span leg never replaces the local span"
        );
    }

    /// f15's wire-leg variant: a WON row adopts the pause triple
    /// wholesale — span, through-date, and the pause clock leg land
    /// together from the row (all-or-none by construction).
    #[test]
    fn a_won_row_adopts_the_pause_triple_wholesale() {
        let habit_id = crate::ids::HabitId::from(uuid::Uuid::from_u128(0x608));
        let board = crate::ids::BoardId::from(uuid::Uuid::from_u128(0x603));
        let target = crate::habit::HabitTarget::PerDay(crate::habit::NonZeroCount::new(3).unwrap());
        let mut habits = crate::habit::HabitState::default();
        habits.habits.insert(
            habit_id,
            super::per_field_fold_tests::habit_fixture(
                habit_id,
                board,
                1_000,
                Some(chrono::NaiveDate::from_ymd_opt(2026, 11, 20).expect("date")),
                Some(crate::habit::PauseSpan {
                    from: ts(1_700_000_000),
                    until: ts(1_700_086_400),
                }),
                Some(author()),
            ),
        );
        let remote_span = crate::habit::PauseSpan {
            from: ts(1_800_000_000),
            until: ts(1_800_172_800),
        };
        let rows = [(
            habit_id.as_uuid().to_string(),
            crate::appdata::HabitRecord::Live {
                title: "remote title".to_owned(),
                description: String::new(),
                target,
                order: 1,
                anchor_time: None,
                anchor_day: None,
                paused_until: Some(chrono::NaiveDate::from_ymd_opt(2026, 12, 24).expect("date")),
                scheduled_days: None,
                reminder: None,
                clocks: crate::habit::HabitClocks::all(ts(3_000)),
                continued_from: None,
                by: Some(author()),
                pause_span: Some(remote_span),
            },
        )]
        .into_iter()
        .collect();
        fold_habits(&mut habits, &rows, board);

        let local = &habits.habits[&habit_id];
        assert_eq!(local.title, "remote title", "the won row adopts");
        assert_eq!(
            local.pause_span,
            Some(crate::habit::PauseSpan {
                from: ts(1_800_000_000),
                until: ts(1_800_172_800),
            }),
            "the row's own span rides the won duel"
        );
        assert_eq!(
            local.paused_until,
            Some(chrono::NaiveDate::from_ymd_opt(2026, 12, 24).expect("date")),
            "the row's own through-date rides with it"
        );
        assert_eq!(
            local.clocks.paused_until,
            ts(3_000),
            "the ONE pause clock leg lands with the triple"
        );
    }
}

#[cfg(test)]
mod per_field_fold_tests {
    //! The per-field fold law (the time-storage unification's D13,
    //! plan C3-3) and the pause-triple carriage (D20, plan C3-5):
    //! value AND stamp adopt together on a won leg, a lost leg keeps
    //! the local value and stamp, the adopted rank materializes even
    //! when it was synthesized from the row write, and `updated_at`
    //! stays the max (the legacy clock keeps ranking for old readers).
    //! The proptests pin two-device convergence, the old-format
    //! equivalence to the whole-row law, and the `updated_at` max law.

    use super::*;
    use crate::appdata::{HabitRecord, StampRecord, TimeEntryRecord};
    use crate::habit::{Habit, HabitClocks, HabitState, HabitTarget, NonZeroCount, PauseSpan};
    use crate::ids::{AuthorId, BoardId, HabitId, TimeEntryId};
    use crate::merge_testutil::bound_task;
    use crate::tracking::{FieldStamp, TimeEntry, TimeEntryKind};
    use chrono::TimeZone;
    use proptest::prelude::*;
    use std::collections::{BTreeMap, BTreeSet};

    fn ts(secs: i64) -> chrono::DateTime<chrono::Utc> {
        chrono::Utc.timestamp_opt(secs, 0).unwrap()
    }

    fn author_a() -> AuthorId {
        AuthorId::from_uuid(uuid::Uuid::from_u128(0xAA))
    }

    fn author_b() -> AuthorId {
        AuthorId::from_uuid(uuid::Uuid::from_u128(0xBB))
    }

    // The Option mirrors the row fields' own type exactly (every call
    // site is a `Some` today, but the helper is the field's shape).
    #[allow(clippy::unnecessary_wraps)]
    fn stamp(clock: i64, by: AuthorId) -> Option<FieldStamp> {
        Some(FieldStamp {
            clock: ts(clock),
            by: Some(by),
        })
    }

    #[allow(clippy::unnecessary_wraps)]
    fn wire_stamp(clock: i64, by: Option<AuthorId>) -> Option<StampRecord> {
        Some(StampRecord {
            clock: ts(clock),
            by,
        })
    }

    fn cards_map() -> BTreeMap<String, crate::ids::TaskId> {
        BTreeMap::from([("412".to_owned(), bound_task(412).id)])
    }

    fn entry_id(raw: u128) -> TimeEntryId {
        TimeEntryId::from(uuid::Uuid::from_u128(raw))
    }

    fn habit_time_id(raw: u128) -> crate::ids::HabitTimeEntryId {
        crate::ids::HabitTimeEntryId::from(uuid::Uuid::from_u128(raw))
    }

    /// A wire row bound to card 412. `None` stamps = the leg-less old
    /// format.
    #[allow(clippy::too_many_arguments)]
    fn wire_row(
        title: &str,
        start: i64,
        end: Option<i64>,
        created: i64,
        clock: i64,
        by: Option<AuthorId>,
        start_stamp: Option<StampRecord>,
        end_stamp: Option<StampRecord>,
    ) -> TimeEntryRecord {
        TimeEntryRecord::Entry {
            task: Some("412".to_owned()),
            title: title.to_owned(),
            start: ts(start),
            end: end.map(ts),
            created: ts(created),
            clock: ts(clock),
            kind: TimeEntryKind::Work,
            by,
            start_stamp,
            end_stamp,
        }
    }

    /// A local entry with explicit stored stamps.
    #[allow(clippy::too_many_arguments)]
    fn local_entry(
        raw: u128,
        title: &str,
        start: i64,
        end: Option<i64>,
        created: i64,
        updated: i64,
        by: Option<AuthorId>,
        start_stamp: Option<FieldStamp>,
        end_stamp: Option<FieldStamp>,
    ) -> TimeEntry {
        TimeEntry {
            id: entry_id(raw),
            task: bound_task(412).id,
            task_title: title.to_owned(),
            start: ts(start),
            end: end.map(ts),
            created_at: ts(created),
            updated_at: ts(updated),
            kind: TimeEntryKind::Work,
            by,
            start_stamp,
            end_stamp,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn habit_time_entry(
        raw: u128,
        habit: HabitId,
        start: i64,
        end: Option<i64>,
        created: i64,
        updated: i64,
        by: Option<AuthorId>,
        start_stamp: Option<FieldStamp>,
        end_stamp: Option<FieldStamp>,
    ) -> crate::habit_time::HabitTimeEntry {
        crate::habit_time::HabitTimeEntry {
            id: habit_time_id(raw),
            habit,
            habit_title: "shared".to_owned(),
            start: ts(start),
            end: end.map(ts),
            created_at: ts(created),
            updated_at: ts(updated),
            by,
            start_stamp,
            end_stamp,
        }
    }

    fn tracking_of(entries: impl IntoIterator<Item = TimeEntry>) -> crate::tracking::TrackingState {
        crate::tracking::TrackingState {
            entries: entries
                .into_iter()
                .map(|e| (e.id, e))
                .collect::<BTreeMap<_, _>>(),
        }
    }

    #[test]
    fn fold_adopts_value_and_stamp_together_on_a_won_leg() {
        let cards = cards_map();
        let mut tracking = tracking_of([local_entry(
            0xE1,
            "local",
            1_000,
            Some(2_000),
            1_000,
            1_000,
            Some(author_a()),
            stamp(1_000, author_a()),
            stamp(1_000, author_a()),
        )]);
        // The remote row wins the row duel AND both legs' stamp duels.
        let rows = BTreeMap::from([(
            entry_id(0xE1).as_uuid().to_string(),
            wire_row(
                "remote",
                5_000,
                Some(6_000),
                1_000,
                3_000,
                Some(author_b()),
                wire_stamp(3_000, Some(author_b())),
                wire_stamp(3_000, Some(author_b())),
            ),
        )]);
        fold_time_entries(&mut tracking, &rows, &cards);

        let local = &tracking.entries[&entry_id(0xE1)];
        assert_eq!(local.start, ts(5_000), "the won leg's value lands");
        assert_eq!(
            local.start_stamp,
            stamp(3_000, author_b()),
            "the won leg's stamp lands with the value"
        );
        assert_eq!(local.end, Some(ts(6_000)));
        assert_eq!(local.end_stamp, stamp(3_000, author_b()));
        assert_eq!(
            local.updated_at,
            ts(3_000),
            "the legacy clock takes the max"
        );
    }

    #[test]
    fn fold_a_lost_leg_keeps_the_local_value_and_stamp() {
        let cards = cards_map();
        let mut tracking = tracking_of([local_entry(
            0xE1,
            "local",
            1_000,
            Some(2_000),
            1_000,
            1_000,
            Some(author_a()),
            stamp(1_000, author_a()),
            stamp(1_000, author_a()),
        )]);
        // The row duel is won by the newer clock, but the start leg's
        // stored stamp is older than the local one: only the end leg
        // adopts; the start leg keeps the local value AND stamp.
        let rows = BTreeMap::from([(
            entry_id(0xE1).as_uuid().to_string(),
            wire_row(
                "remote",
                500,
                Some(6_000),
                1_000,
                3_000,
                Some(author_b()),
                wire_stamp(500, Some(author_b())),
                wire_stamp(3_000, Some(author_b())),
            ),
        )]);
        fold_time_entries(&mut tracking, &rows, &cards);

        let local = &tracking.entries[&entry_id(0xE1)];
        assert_eq!(local.task_title, "remote", "the row-level fields adopt");
        assert_eq!(local.start, ts(1_000), "the lost leg keeps the local value");
        assert_eq!(
            local.start_stamp,
            stamp(1_000, author_a()),
            "the lost leg keeps the local stamp"
        );
        assert_eq!(local.end, Some(ts(6_000)), "the won leg adopts");
        assert_eq!(local.end_stamp, stamp(3_000, author_b()));
        assert_eq!(local.updated_at, ts(3_000));
    }

    /// D13 walk 1, new-vs-new with stored stamps: A adjusts the start
    /// (stamp `(2000, A)`), B stops (stamp `(3000, B)`), and both
    /// mutations survive.
    #[test]
    fn fold_start_adjust_vs_stop_both_mutations_survive() {
        let cards = cards_map();
        let mut tracking = tracking_of([local_entry(
            0xE1,
            "shared",
            1_500,
            None,
            1_000,
            2_000,
            Some(author_a()),
            stamp(2_000, author_a()),
            stamp(1_000, author_a()),
        )]);
        // B's row (the emitter law, hand-built): B still holds the
        // pre-adjust start with its mint stamp; B stopped at 3000.
        let rows = BTreeMap::from([(
            entry_id(0xE1).as_uuid().to_string(),
            wire_row(
                "shared",
                1_000,
                Some(3_000),
                1_000,
                3_000,
                Some(author_a()),
                wire_stamp(1_000, Some(author_a())),
                wire_stamp(3_000, Some(author_b())),
            ),
        )]);
        fold_time_entries(&mut tracking, &rows, &cards);

        let local = &tracking.entries[&entry_id(0xE1)];
        assert_eq!(
            local.start,
            ts(1_500),
            "A's start adjust survives (B's start stamp is older)"
        );
        assert_eq!(
            local.start_stamp,
            stamp(2_000, author_a()),
            "A's adjust rank survives"
        );
        assert_eq!(
            local.end,
            Some(ts(3_000)),
            "B's stop lands (its end stamp is newer)"
        );
        assert_eq!(local.end_stamp, stamp(3_000, author_b()));
        assert_eq!(local.updated_at, ts(3_000));
    }

    /// D13 walk 1's reporting leg: a start-leg win from a row the row
    /// duel LOST still reports the upsert (the fold's typed return
    /// contract — the persisted upsert rides the batch even when the
    /// row-level rank stayed local), and the reported clone carries the
    /// max rank (never the losing row's older clock).
    #[test]
    fn fold_a_won_start_leg_from_a_lost_row_still_reports_the_upsert() {
        let cards = cards_map();
        // A leg-less local entry (its effective stamps are the row
        // write's `(updated_at, by)`), last written at 3000 by A.
        let mut tracking = tracking_of([local_entry(
            0xE5,
            "shared",
            1_000,
            Some(2_000),
            1_000,
            3_000,
            Some(author_a()),
            None,
            None,
        )]);
        // An OLDER wire row (the duel loses) carrying a NEWER start
        // leg: the leg adopts even though the row's rank stayed local.
        let rows = BTreeMap::from([(
            entry_id(0xE5).as_uuid().to_string(),
            wire_row(
                "remote",
                900,
                Some(2_000),
                1_000,
                2_000,
                Some(author_a()),
                wire_stamp(3_500, Some(author_a())),
                wire_stamp(1_000, Some(author_a())),
            ),
        )]);
        let changes = fold_time_entries(&mut tracking, &rows, &cards);

        let local = &tracking.entries[&entry_id(0xE5)];
        assert_eq!(
            local.task_title, "shared",
            "the lost row's title never lands"
        );
        assert_eq!(local.start, ts(900), "the won start leg adopts the value");
        assert_eq!(
            local.start_stamp,
            stamp(3_500, author_a()),
            "the won leg adopts its stamp"
        );
        assert_eq!(
            local.end,
            Some(ts(2_000)),
            "the lost end leg keeps the local value"
        );
        assert_eq!(
            local.updated_at,
            ts(3_000),
            "the losing row's older clock never lowers the rank"
        );
        let [upserted] = &changes.upserts[..] else {
            panic!(
                "the leg-only adoption still reports the upsert, got {:?}",
                changes.upserts
            );
        };
        assert_eq!(upserted.id, entry_id(0xE5));
        assert_eq!(upserted.start, ts(900));
        assert_eq!(upserted.start_stamp, stamp(3_500, author_a()));
        assert_eq!(
            upserted.updated_at,
            ts(3_000),
            "the reported upsert carries the max rank"
        );
    }

    /// The habit-log twin of the reporting leg: a start-leg win from a
    /// row the row duel lost still reports the upsert, carrying the
    /// max rank.
    #[test]
    fn fold_habit_time_a_won_start_leg_from_a_lost_row_still_reports_the_upsert() {
        let habit_id = HabitId::from(uuid::Uuid::from_u128(0x42));
        let board = BoardId::from(uuid::Uuid::from_u128(0xB0));
        let mut habits = HabitState::default();
        habits.habits.insert(
            habit_id,
            habit_fixture(habit_id, board, 1_000, None, None, Some(author_a())),
        );
        let raw = 0xEA_u128;
        habits.time_log.insert(
            habit_time_id(raw),
            habit_time_entry(
                raw,
                habit_id,
                1_000,
                Some(2_000),
                1_000,
                3_000,
                Some(author_a()),
                None,
                None,
            ),
        );
        let rows = BTreeMap::from([(
            habit_time_id(raw).as_uuid().to_string(),
            crate::appdata::HabitTimeRecord::Entry {
                habit: habit_id.as_uuid().to_string(),
                title: "remote".to_owned(),
                start: ts(900),
                end: Some(ts(2_000)),
                created: ts(1_000),
                clock: ts(2_000),
                by: Some(author_a()),
                start_stamp: wire_stamp(3_500, Some(author_a())),
                end_stamp: wire_stamp(1_000, Some(author_a())),
            },
        )]);
        let changes = fold_habit_time_entries(&mut habits, &rows);

        let local = &habits.time_log[&habit_time_id(raw)];
        assert_eq!(
            local.habit_title, "shared",
            "the lost row's title never lands"
        );
        assert_eq!(local.start, ts(900), "the won start leg adopts the value");
        assert_eq!(
            local.start_stamp,
            stamp(3_500, author_a()),
            "the won leg adopts its stamp"
        );
        let [upserted] = &changes.upserts[..] else {
            panic!(
                "the leg-only adoption still reports the upsert, got {:?}",
                changes.upserts
            );
        };
        assert_eq!(upserted.id, habit_time_id(raw));
        assert_eq!(upserted.start, ts(900));
        assert_eq!(upserted.start_stamp, stamp(3_500, author_a()));
        assert_eq!(
            upserted.updated_at,
            ts(3_000),
            "the reported upsert carries the max rank"
        );
    }

    /// D13 walk 1's convergence: folding in either order lands both
    /// devices on the same values, stamps, and clocks.
    #[test]
    fn fold_start_adjust_vs_stop_converges_from_both_fold_orders() {
        let cards = cards_map();
        // Device A: start adjusted at 2000 (as the walk above).
        let a_row = local_entry(
            0xE1,
            "shared",
            1_500,
            None,
            1_000,
            2_000,
            Some(author_a()),
            stamp(2_000, author_a()),
            stamp(1_000, author_a()),
        );
        // Device B: pre-adjust start, stopped at 3000.
        let b_row = local_entry(
            0xE1,
            "shared",
            1_000,
            Some(3_000),
            1_000,
            3_000,
            Some(author_a()),
            stamp(1_000, author_a()),
            stamp(3_000, author_b()),
        );
        let mut on_a = tracking_of([a_row.clone()]);
        let mut on_b = tracking_of([b_row.clone()]);
        fold_time_entries(
            &mut on_a,
            &BTreeMap::from([(entry_id(0xE1).as_uuid().to_string(), wire_row_of(&b_row))]),
            &cards,
        );
        fold_time_entries(
            &mut on_b,
            &BTreeMap::from([(entry_id(0xE1).as_uuid().to_string(), wire_row_of(&a_row))]),
            &cards,
        );

        let (x, y) = (
            &on_a.entries[&entry_id(0xE1)],
            &on_b.entries[&entry_id(0xE1)],
        );
        assert_eq!(x.start, y.start);
        assert_eq!(x.start_stamp, y.start_stamp);
        assert_eq!(x.end, y.end);
        assert_eq!(x.end_stamp, y.end_stamp);
        assert_eq!(x.updated_at, y.updated_at);
        assert_eq!(x.start, ts(1_500), "A's adjust survived on both devices");
        assert_eq!(x.end, Some(ts(3_000)), "B's stop landed on both devices");
    }

    /// D13 walk 2, hand-built wire rows (`end: null` + a fresh end
    /// stamp — expressible on today's wire without chunk 2's verbs):
    /// a stop newer than the reopen closes the entry.
    #[test]
    fn fold_stop_newer_than_reopen_leaves_closed() {
        let cards = cards_map();
        let mut tracking = tracking_of([local_entry(
            0xE1,
            "shared",
            1_000,
            None,
            1_000,
            2_000,
            Some(author_a()),
            stamp(1_000, author_a()),
            stamp(2_000, author_a()),
        )]);
        // B stopped at 3000 — newer than A's reopen stamp (2000).
        let rows = BTreeMap::from([(
            entry_id(0xE1).as_uuid().to_string(),
            wire_row(
                "shared",
                1_000,
                Some(3_000),
                1_000,
                3_000,
                Some(author_a()),
                wire_stamp(1_000, Some(author_a())),
                wire_stamp(3_000, Some(author_b())),
            ),
        )]);
        fold_time_entries(&mut tracking, &rows, &cards);
        let local = &tracking.entries[&entry_id(0xE1)];
        assert_eq!(local.end, Some(ts(3_000)), "the newer stop closes");
        assert_eq!(local.end_stamp, stamp(3_000, author_b()));
    }

    /// D13 walk 2's other clock order: a reopen newer than the stop
    /// leaves the entry running (the tombstone-per-field shape).
    #[test]
    fn fold_reopen_newer_than_stop_leaves_running() {
        let cards = cards_map();
        let mut tracking = tracking_of([local_entry(
            0xE1,
            "shared",
            1_000,
            Some(3_000),
            1_000,
            3_000,
            Some(author_a()),
            stamp(1_000, author_a()),
            stamp(3_000, author_b()),
        )]);
        // A's reopen row: end = null with a FRESH end stamp (4000, A).
        let rows = BTreeMap::from([(
            entry_id(0xE1).as_uuid().to_string(),
            wire_row(
                "shared",
                1_000,
                None,
                1_000,
                4_000,
                Some(author_a()),
                wire_stamp(1_000, Some(author_a())),
                wire_stamp(4_000, Some(author_a())),
            ),
        )]);
        fold_time_entries(&mut tracking, &rows, &cards);
        let local = &tracking.entries[&entry_id(0xE1)];
        assert_eq!(local.end, None, "the newer reopen leaves it running");
        assert_eq!(local.end_stamp, stamp(4_000, author_a()));
        assert_eq!(local.updated_at, ts(4_000));
    }

    /// D13 walk 2's convergence from both fold orders.
    #[test]
    fn fold_reopen_duel_converges_from_both_fold_orders() {
        let cards = cards_map();
        // A reopens at 4000; B stops at 3000.
        let a_row = local_entry(
            0xE1,
            "shared",
            1_000,
            None,
            1_000,
            4_000,
            Some(author_a()),
            stamp(1_000, author_a()),
            stamp(4_000, author_a()),
        );
        let b_row = local_entry(
            0xE1,
            "shared",
            1_000,
            Some(3_000),
            1_000,
            3_000,
            Some(author_a()),
            stamp(1_000, author_a()),
            stamp(3_000, author_b()),
        );
        let mut on_a = tracking_of([a_row.clone()]);
        let mut on_b = tracking_of([b_row.clone()]);
        fold_time_entries(
            &mut on_a,
            &BTreeMap::from([(entry_id(0xE1).as_uuid().to_string(), wire_row_of(&b_row))]),
            &cards,
        );
        fold_time_entries(
            &mut on_b,
            &BTreeMap::from([(entry_id(0xE1).as_uuid().to_string(), wire_row_of(&a_row))]),
            &cards,
        );
        let (x, y) = (
            &on_a.entries[&entry_id(0xE1)],
            &on_b.entries[&entry_id(0xE1)],
        );
        assert_eq!(x.end, y.end);
        assert_eq!(x.end_stamp, y.end_stamp);
        assert_eq!(x.updated_at, y.updated_at);
        assert_eq!(x.end, None, "the newer reopen stands on both devices");
    }

    /// The materialization law: a leg adopted from a LEG-LESS record
    /// (an old-format winner) materializes the row write's rank — a
    /// `None` left behind would re-rank the leg at the next unrelated
    /// `updated_at` bump.
    #[test]
    fn fold_a_won_leg_from_a_leg_less_record_materializes_the_row_write_rank() {
        let cards = cards_map();
        let mut tracking = tracking_of([local_entry(
            0xE1,
            "local",
            1_000,
            Some(2_000),
            1_000,
            1_000,
            Some(author_a()),
            stamp(1_000, author_a()),
            stamp(1_000, author_a()),
        )]);
        // A newer old-format row (no stamp legs): the synthesized rank
        // (clock, by) wins both legs and MATERIALIZES.
        let rows = BTreeMap::from([(
            entry_id(0xE1).as_uuid().to_string(),
            wire_row(
                "remote",
                5_000,
                Some(6_000),
                1_000,
                3_000,
                Some(author_b()),
                None,
                None,
            ),
        )]);
        fold_time_entries(&mut tracking, &rows, &cards);

        let local = &tracking.entries[&entry_id(0xE1)];
        assert_eq!(local.start, ts(5_000));
        assert_eq!(
            local.start_stamp,
            Some(FieldStamp {
                clock: ts(3_000),
                by: Some(author_b()),
            }),
            "the synthesized rank materializes as Some(FieldStamp)"
        );
        assert_eq!(
            local.end_stamp,
            Some(FieldStamp {
                clock: ts(3_000),
                by: Some(author_b()),
            }),
            "the end leg materializes too"
        );
    }

    /// The legacy-clock law: after any fold, `updated_at` is the max of
    /// the row clock and every (kept or adopted) effective stamp clock,
    /// so old readers keep ranking.
    #[test]
    fn fold_updated_at_is_the_max_of_the_row_clock_and_local_stamps() {
        let cards = cards_map();
        // Local: start stamped at 1000, end stamped at 5000 (the row's
        // last write), updated_at 5000.
        let mut tracking = tracking_of([local_entry(
            0xE1,
            "local",
            1_000,
            Some(2_000),
            1_000,
            5_000,
            Some(author_a()),
            stamp(1_000, author_a()),
            stamp(5_000, author_a()),
        )]);
        // An older row (the row duel is lost) whose start leg still
        // wins its stamp duel: adopted stamp (3000, B).
        let rows = BTreeMap::from([(
            entry_id(0xE1).as_uuid().to_string(),
            wire_row(
                "remote",
                500,
                Some(2_000),
                1_000,
                4_000,
                Some(author_b()),
                wire_stamp(3_000, Some(author_b())),
                wire_stamp(1_000, Some(author_b())),
            ),
        )]);
        fold_time_entries(&mut tracking, &rows, &cards);

        let local = &tracking.entries[&entry_id(0xE1)];
        assert_eq!(
            local.start_stamp,
            stamp(3_000, author_b()),
            "the won start leg adopted in the lost-row arm"
        );
        let max_leg = local
            .effective_start_stamp()
            .clock
            .max(local.effective_end_stamp().clock)
            .max(ts(4_000));
        assert_eq!(
            local.updated_at, max_leg,
            "updated_at is the max of the row clock and the stamps"
        );
        assert_eq!(local.updated_at, ts(5_000));
    }

    // ---- The pause-triple carriage (D20, plan C3-5) -------------------

    /// The shared habit fixture (one builder — the twin tests in
    /// `stamp_survival_tests` reuse it instead of hand-built literals,
    /// the Sonar-CPD law the chunk-2 refactor set).
    pub(super) fn habit_fixture(
        id: HabitId,
        board: BoardId,
        clock: i64,
        paused_until: Option<chrono::NaiveDate>,
        span: Option<PauseSpan>,
        by: Option<AuthorId>,
    ) -> Habit {
        Habit {
            id,
            board,
            title: "shared".to_owned(),
            description: String::new(),
            target: HabitTarget::PerDay(NonZeroCount::new(3).unwrap()),
            order: 0,
            anchor_time: None,
            anchor_day: None,
            scheduled_days: None,
            reminder: None,
            clocks: HabitClocks::all(ts(clock)),
            continued_from: None,
            deleted: false,
            by,
            paused_until,
            pause_span: span,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn habit_row(
        title: &str,
        clock: i64,
        paused_until: Option<chrono::NaiveDate>,
        span: Option<PauseSpan>,
        by: Option<AuthorId>,
    ) -> HabitRecord {
        HabitRecord::Live {
            title: title.to_owned(),
            description: String::new(),
            target: HabitTarget::PerDay(NonZeroCount::new(3).unwrap()),
            order: 0,
            anchor_time: None,
            anchor_day: None,
            paused_until,
            scheduled_days: None,
            reminder: None,
            clocks: HabitClocks::all(ts(clock)),
            continued_from: None,
            pause_span: span,
            by,
        }
    }

    // The Options mirror the row fields' own types (the `None` case is
    // expressed by omitting the leg, not by a variant here).
    #[allow(clippy::unnecessary_wraps)]
    fn span(from: i64, until: i64) -> Option<PauseSpan> {
        Some(PauseSpan {
            from: ts(from),
            until: ts(until),
        })
    }

    #[allow(clippy::unnecessary_wraps)]
    fn date(y: i32, m: u32, d: u32) -> Option<chrono::NaiveDate> {
        Some(chrono::NaiveDate::from_ymd_opt(y, m, d).expect("date"))
    }

    /// The triple adopts all-or-none: a won row carrying a span but NO
    /// through-date (a foreign-writer partial pair) lands the row's own
    /// legs verbatim — the fold never mixes the row's span with the
    /// local date (or vice versa).
    #[test]
    fn fold_habits_pause_triple_adopts_together_or_not_at_all() {
        let board = BoardId::from(uuid::Uuid::from_u128(0xB0));
        let habit_id = HabitId::from(uuid::Uuid::from_u128(0x42));
        let mut habits = HabitState::default();
        habits.habits.insert(
            habit_id,
            habit_fixture(
                habit_id,
                board,
                1_000,
                date(2026, 11, 20),
                None,
                Some(author_a()),
            ),
        );
        let rows = BTreeMap::from([(
            habit_id.as_uuid().to_string(),
            habit_row("remote", 3_000, None, span(2_500, 2_900), Some(author_b())),
        )]);
        fold_habits(&mut habits, &rows, board);

        let local = &habits.habits[&habit_id];
        assert_eq!(
            local.pause_span,
            span(2_500, 2_900),
            "the row's span landed"
        );
        assert_eq!(
            local.paused_until, None,
            "the row's missing date landed with it — no mixing with the local date"
        );
        assert_eq!(
            local.clocks.paused_until,
            ts(3_000),
            "the ONE clock leg rode the row"
        );
    }

    /// The D-e6.4 fallback agreement: a span-less wire row that WINS
    /// the row duel keeps a date-paused local paused — through the
    /// ROW's own date (the span adopts `None` only with the won duel,
    /// and the row's date rides it). The fold never normalizes.
    #[test]
    fn fold_habits_span_less_wire_row_keeps_a_date_paused_local_paused() {
        let board = BoardId::from(uuid::Uuid::from_u128(0xB0));
        let habit_id = HabitId::from(uuid::Uuid::from_u128(0x42));
        let mut habits = HabitState::default();
        habits.habits.insert(
            habit_id,
            habit_fixture(
                habit_id,
                board,
                1_000,
                date(2026, 11, 20),
                None,
                Some(author_a()),
            ),
        );
        // A newer span-less row whose own through-date is later.
        let rows = BTreeMap::from([(
            habit_id.as_uuid().to_string(),
            habit_row("remote", 3_000, date(2026, 12, 24), None, Some(author_b())),
        )]);
        fold_habits(&mut habits, &rows, board);

        let local = &habits.habits[&habit_id];
        assert_eq!(
            local.paused_until,
            date(2026, 12, 24),
            "the row's own date rides the won duel"
        );
        assert_eq!(
            local.pause_span, None,
            "the span adopts None with the won row duel only"
        );
        assert_eq!(
            local.clocks.paused_until,
            ts(3_000),
            "still paused through the row's date — never un-paused to nothing"
        );
    }

    /// The documented F-7 loss pinned as today's deterministic winner:
    /// a newer whole-row edit (pause-less) wipes the pause; an older
    /// edit leaves it standing. Whole-row law unchanged.
    #[test]
    fn fold_habits_pause_vs_edit_whole_row_law_unchanged() {
        let board = BoardId::from(uuid::Uuid::from_u128(0xB0));
        let habit_id = HabitId::from(uuid::Uuid::from_u128(0x42));
        // Newer pause-less edit wins wholesale: the pause is wiped.
        let mut habits = HabitState::default();
        habits.habits.insert(
            habit_id,
            habit_fixture(
                habit_id,
                board,
                1_000,
                date(2026, 11, 20),
                span(1_100, 1_200),
                Some(author_a()),
            ),
        );
        let rows = BTreeMap::from([(
            habit_id.as_uuid().to_string(),
            habit_row("edited remotely", 3_000, None, None, Some(author_b())),
        )]);
        fold_habits(&mut habits, &rows, board);
        let local = &habits.habits[&habit_id];
        assert_eq!(local.title, "edited remotely");
        assert_eq!(local.pause_span, None, "the newer write wins wholesale");
        assert_eq!(local.paused_until, None);

        // The older edit loses: the pause stands untouched.
        let mut habits = HabitState::default();
        habits.habits.insert(
            habit_id,
            habit_fixture(
                habit_id,
                board,
                3_000,
                date(2026, 11, 20),
                span(1_100, 1_200),
                Some(author_a()),
            ),
        );
        let rows = BTreeMap::from([(
            habit_id.as_uuid().to_string(),
            habit_row("edited remotely", 1_000, None, None, Some(author_b())),
        )]);
        fold_habits(&mut habits, &rows, board);
        let local = &habits.habits[&habit_id];
        assert_eq!(local.title, "shared", "the older row never adopts");
        assert_eq!(local.pause_span, span(1_100, 1_200));
        assert_eq!(local.paused_until, date(2026, 11, 20));
    }

    /// The D20 extend-vs-cancel walk: the newer write wins wholesale
    /// (cancel newer means the pause ends), convergent from both fold
    /// orders.
    #[test]
    fn fold_habits_extend_vs_cancel_newer_write_wins_wholesale() {
        let board = BoardId::from(uuid::Uuid::from_u128(0xB0));
        let habit_id = HabitId::from(uuid::Uuid::from_u128(0x42));
        // A extends at 2000 (span 2000..2900, through-day Dec 10);
        // B cancels at 3000 (the triple clears).
        let extend_row = habit_fixture(
            habit_id,
            board,
            2_000,
            date(2026, 12, 10),
            span(2_000, 2_900),
            Some(author_a()),
        );
        let cancel_row = habit_fixture(habit_id, board, 3_000, None, None, Some(author_b()));
        let mut on_a = HabitState::default();
        on_a.habits.insert(habit_id, extend_row.clone());
        let mut on_b = HabitState::default();
        on_b.habits.insert(habit_id, cancel_row.clone());
        fold_habits(
            &mut on_a,
            &BTreeMap::from([(habit_id.as_uuid().to_string(), habit_row_of(&cancel_row))]),
            board,
        );
        fold_habits(
            &mut on_b,
            &BTreeMap::from([(habit_id.as_uuid().to_string(), habit_row_of(&extend_row))]),
            board,
        );
        let (x, y) = (&on_a.habits[&habit_id], &on_b.habits[&habit_id]);
        assert_eq!(x.pause_span, y.pause_span);
        assert_eq!(x.paused_until, y.paused_until);
        assert_eq!(x.clocks.paused_until, y.clocks.paused_until);
        assert_eq!(
            (x.pause_span.clone(), x.paused_until, x.clocks.paused_until),
            (None, None, ts(3_000)),
            "B's newer cancel stands on both devices"
        );
    }

    /// The reverse-clock twin: the extension's write is newer, so it
    /// stands; still convergent both ways.
    #[test]
    fn fold_habits_cancel_vs_extend_reverse_clock_extension_stands() {
        let board = BoardId::from(uuid::Uuid::from_u128(0xB0));
        let habit_id = HabitId::from(uuid::Uuid::from_u128(0x42));
        // A extends at 4000; B cancels at 3000.
        let extend_row = habit_fixture(
            habit_id,
            board,
            4_000,
            date(2026, 12, 10),
            span(4_000, 4_900),
            Some(author_a()),
        );
        let cancel_row = habit_fixture(habit_id, board, 3_000, None, None, Some(author_b()));
        let mut on_a = HabitState::default();
        on_a.habits.insert(habit_id, extend_row.clone());
        let mut on_b = HabitState::default();
        on_b.habits.insert(habit_id, cancel_row.clone());
        fold_habits(
            &mut on_a,
            &BTreeMap::from([(habit_id.as_uuid().to_string(), habit_row_of(&cancel_row))]),
            board,
        );
        fold_habits(
            &mut on_b,
            &BTreeMap::from([(habit_id.as_uuid().to_string(), habit_row_of(&extend_row))]),
            board,
        );
        let (x, y) = (&on_a.habits[&habit_id], &on_b.habits[&habit_id]);
        assert_eq!(x.pause_span, y.pause_span);
        assert_eq!(x.paused_until, y.paused_until);
        assert_eq!(
            (x.pause_span.clone(), x.paused_until, x.clocks.paused_until),
            (span(4_000, 4_900), date(2026, 12, 10), ts(4_000)),
            "A's newer extension stands on both devices"
        );
    }

    /// The habit-time family twin of the start-adjust-vs-stop walk:
    /// the shared duel helper's algebra rides the second fold.
    #[test]
    fn fold_habit_time_start_adjust_vs_stop_both_mutations_survive() {
        let habit_id = HabitId::from(uuid::Uuid::from_u128(0x42));
        let board = BoardId::from(uuid::Uuid::from_u128(0xB0));
        let mut habits = HabitState::default();
        habits.habits.insert(
            habit_id,
            habit_fixture(habit_id, board, 1_000, None, None, Some(author_a())),
        );
        let raw = 0xE9_u128;
        habits.time_log.insert(
            habit_time_id(raw),
            habit_time_entry(
                raw,
                habit_id,
                1_500,
                None,
                1_000,
                2_000,
                Some(author_a()),
                stamp(2_000, author_a()),
                stamp(1_000, author_a()),
            ),
        );
        // B's row: pre-adjust start, stopped at 3000.
        let rows = BTreeMap::from([(
            habit_time_id(raw).as_uuid().to_string(),
            crate::appdata::HabitTimeRecord::Entry {
                habit: habit_id.as_uuid().to_string(),
                title: "shared".to_owned(),
                start: ts(1_000),
                end: Some(ts(3_000)),
                created: ts(1_000),
                clock: ts(3_000),
                by: Some(author_a()),
                start_stamp: wire_stamp(1_000, Some(author_a())),
                end_stamp: wire_stamp(3_000, Some(author_b())),
            },
        )]);
        fold_habit_time_entries(&mut habits, &rows);

        let local = &habits.time_log[&habit_time_id(raw)];
        assert_eq!(local.start, ts(1_500), "A's adjust survives");
        assert_eq!(local.start_stamp, stamp(2_000, author_a()));
        assert_eq!(local.end, Some(ts(3_000)), "B's stop lands");
        assert_eq!(local.end_stamp, stamp(3_000, author_b()));
        assert_eq!(local.updated_at, ts(3_000));
    }

    // ---- Two-device exchange helpers ---------------------------------

    /// The emitter-law wire rows the exchanges pass (hand-built — the
    /// emitters need task/habit tables the model does not carry).
    fn wire_row_of(entry: &TimeEntry) -> TimeEntryRecord {
        TimeEntryRecord::Entry {
            task: Some("412".to_owned()),
            title: entry.task_title.clone(),
            start: entry.start,
            end: entry.end,
            created: entry.created_at,
            clock: entry.updated_at,
            kind: entry.kind,
            by: entry.by,
            start_stamp: Some(StampRecord::from(entry.effective_start_stamp())),
            end_stamp: Some(StampRecord::from(entry.effective_end_stamp())),
        }
    }

    fn habit_row_of(habit: &Habit) -> HabitRecord {
        HabitRecord::Live {
            title: habit.title.clone(),
            description: habit.description.clone(),
            target: habit.target,
            order: habit.order,
            anchor_time: habit.anchor_time,
            anchor_day: habit.anchor_day,
            paused_until: habit.paused_until,
            scheduled_days: habit.scheduled_days,
            reminder: habit.reminder,
            clocks: habit.clocks,
            continued_from: habit.continued_from,
            pause_span: habit.pause_span.clone(),
            by: habit.by,
        }
    }

    fn habit_time_wire_row_of(
        entry: &crate::habit_time::HabitTimeEntry,
    ) -> (String, crate::appdata::HabitTimeRecord) {
        (
            entry.id.as_uuid().to_string(),
            crate::appdata::HabitTimeRecord::Entry {
                habit: entry.habit.as_uuid().to_string(),
                title: entry.habit_title.clone(),
                start: entry.start,
                end: entry.end,
                created: entry.created_at,
                clock: entry.updated_at,
                by: entry.by,
                start_stamp: Some(StampRecord::from(entry.effective_start_stamp())),
                end_stamp: Some(StampRecord::from(entry.effective_end_stamp())),
            },
        )
    }

    // ---- The two-device model (D13's walks, randomized) --------------

    /// One planner-shaped write (C3-7's law, hand-modeled): the moved
    /// leg stamps `(now, author)`, `updated_at = now`, the other legs
    /// keep theirs. `HabitTimeEntry` shares the law field-for-field.
    #[derive(Debug, Clone, Copy)]
    enum EntryOp {
        /// Start-only adjust: `start = <absolute instant>`.
        AdjustStart { start: i64 },
        /// End-only adjust: `end = Some(<absolute instant>)`.
        AdjustEnd { end: i64 },
        /// Stop: `end = now`.
        Stop,
        /// Reopen (chunk 2's verb, hand-modeled): `end = None`, fresh
        /// end stamp.
        Reopen,
    }

    fn apply_entry_op(entry: &TimeEntry, op: EntryOp, now: i64, by: AuthorId) -> TimeEntry {
        let mut out = entry.clone();
        match op {
            EntryOp::AdjustStart { start } => {
                out.start = ts(start);
                out.start_stamp = Some(FieldStamp {
                    clock: ts(now),
                    by: Some(by),
                });
            }
            EntryOp::AdjustEnd { end } => {
                out.end = Some(ts(end));
                out.end_stamp = Some(FieldStamp {
                    clock: ts(now),
                    by: Some(by),
                });
            }
            EntryOp::Stop => {
                out.end = Some(ts(now));
                out.end_stamp = Some(FieldStamp {
                    clock: ts(now),
                    by: Some(by),
                });
            }
            EntryOp::Reopen => {
                out.end = None;
                out.end_stamp = Some(FieldStamp {
                    clock: ts(now),
                    by: Some(by),
                });
            }
        }
        out.updated_at = ts(now);
        out
    }

    fn apply_habit_time_op(
        entry: &crate::habit_time::HabitTimeEntry,
        op: EntryOp,
        now: i64,
        by: AuthorId,
    ) -> crate::habit_time::HabitTimeEntry {
        let mut out = entry.clone();
        match op {
            EntryOp::AdjustStart { start } => {
                out.start = ts(start);
                out.start_stamp = Some(FieldStamp {
                    clock: ts(now),
                    by: Some(by),
                });
            }
            EntryOp::AdjustEnd { end } => {
                out.end = Some(ts(end));
                out.end_stamp = Some(FieldStamp {
                    clock: ts(now),
                    by: Some(by),
                });
            }
            EntryOp::Stop => {
                out.end = Some(ts(now));
                out.end_stamp = Some(FieldStamp {
                    clock: ts(now),
                    by: Some(by),
                });
            }
            EntryOp::Reopen => {
                out.end = None;
                out.end_stamp = Some(FieldStamp {
                    clock: ts(now),
                    by: Some(by),
                });
            }
        }
        out.updated_at = ts(now);
        out
    }

    /// 0..=6 ops per device, each on a random entry of three, with a
    /// strictly increasing per-device `now`.
    fn entry_ops_strategy() -> impl proptest::strategy::Strategy<Value = Vec<(u128, EntryOp, i64)>>
    {
        proptest::collection::vec(
            (
                0_u128..3,
                proptest::prop_oneof![
                    (2_000_i64..=200_000).prop_map(|s| EntryOp::AdjustStart { start: s }),
                    (2_000_i64..=200_000).prop_map(|s| EntryOp::AdjustEnd { end: s }),
                    Just(EntryOp::Stop),
                    Just(EntryOp::Reopen),
                ],
                1_i64..=300,
            ),
            0..=6,
        )
        .prop_map(|ops| {
            let mut now = 2_000_i64;
            ops.into_iter()
                .map(|(entry, op, step)| {
                    now += step;
                    (entry, op, now)
                })
                .collect()
        })
    }

    fn minted_entries() -> BTreeMap<TimeEntryId, TimeEntry> {
        (0xE1..=0xE3_u128)
            .map(|raw| {
                (
                    entry_id(raw),
                    TimeEntry {
                        id: entry_id(raw),
                        task: bound_task(412).id,
                        task_title: "shared".to_owned(),
                        start: ts(1_000),
                        end: None,
                        created_at: ts(1_000),
                        updated_at: ts(1_000),
                        kind: TimeEntryKind::Work,
                        by: Some(author_a()),
                        start_stamp: stamp(1_000, author_a()),
                        end_stamp: stamp(1_000, author_a()),
                    },
                )
            })
            .collect()
    }

    fn visit_order(ids: &[TimeEntryId], keys: &[u64]) -> Vec<TimeEntryId> {
        let mut visit = ids.to_vec();
        visit.sort_by_key(|id| {
            let ordinal = (id.as_uuid().as_u128() - 0xE1) as usize;
            keys[ordinal % keys.len()]
        });
        visit
    }

    /// One full exchange (both directions, per-row visit orders from
    /// the generated keys), one round. The fold is per-key
    /// independent; the varying visit order pins the
    /// order-independence the walk claims.
    fn exchange_entries(
        a: &mut crate::tracking::TrackingState,
        b: &mut crate::tracking::TrackingState,
        keys: &[u64],
        cards: &BTreeMap<String, crate::ids::TaskId>,
    ) {
        let ids: Vec<TimeEntryId> = a.entries.keys().copied().collect();
        let b_rows: BTreeMap<String, TimeEntryRecord> = b
            .entries
            .values()
            .map(|e| (e.id.as_uuid().to_string(), wire_row_of(e)))
            .collect();
        for id in visit_order(&ids, keys) {
            let single = BTreeMap::from([(
                id.as_uuid().to_string(),
                b_rows[&id.as_uuid().to_string()].clone(),
            )]);
            fold_time_entries(a, &single, cards);
        }
        let a_rows: BTreeMap<String, TimeEntryRecord> = a
            .entries
            .values()
            .map(|e| (e.id.as_uuid().to_string(), wire_row_of(e)))
            .collect();
        for id in visit_order(&ids, keys) {
            let single = BTreeMap::from([(
                id.as_uuid().to_string(),
                a_rows[&id.as_uuid().to_string()].clone(),
            )]);
            fold_time_entries(b, &single, cards);
        }
    }

    /// Two minted devices after their own planner-shaped op sequences
    /// and two full exchanges (the shared prologue of the entry-family
    /// convergence proptests — one builder, not twin prologues, the
    /// Sonar-CPD law the chunk-2 refactor set).
    fn exchanged_devices(
        a_ops: Vec<(u128, EntryOp, i64)>,
        b_ops: Vec<(u128, EntryOp, i64)>,
        keys: &[u64],
        cards: &BTreeMap<String, crate::ids::TaskId>,
    ) -> (
        crate::tracking::TrackingState,
        crate::tracking::TrackingState,
    ) {
        let mut a = crate::tracking::TrackingState {
            entries: minted_entries(),
        };
        let mut b = crate::tracking::TrackingState {
            entries: minted_entries(),
        };
        for (entry, op, now) in a_ops {
            let id = entry_id(0xE1 + entry);
            let next = apply_entry_op(&a.entries[&id], op, now, author_a());
            a.entries.insert(id, next);
        }
        for (entry, op, now) in b_ops {
            let id = entry_id(0xE1 + entry);
            let next = apply_entry_op(&b.entries[&id], op, now, author_b());
            b.entries.insert(id, next);
        }
        exchange_entries(&mut a, &mut b, keys, cards);
        exchange_entries(&mut a, &mut b, keys, cards);
        (a, b)
    }

    /// The per-field convergence invariant's tuple (D13's walk): every
    /// leg's value AND rank, the legacy clock, kind, and author slot.
    type ConvergedRow = (
        chrono::DateTime<chrono::Utc>,
        Option<FieldStamp>,
        Option<chrono::DateTime<chrono::Utc>>,
        Option<FieldStamp>,
        chrono::DateTime<chrono::Utc>,
        TimeEntryKind,
        Option<AuthorId>,
    );

    fn converged_fields(entry: &TimeEntry) -> ConvergedRow {
        (
            entry.start,
            entry.start_stamp.clone(),
            entry.end,
            entry.end_stamp.clone(),
            entry.updated_at,
            entry.kind,
            entry.by,
        )
    }

    /// One planner-shaped habit write (the pause mint's engine law is
    /// chunk 2's; the FOLD sees only the row it produces).
    #[derive(Debug, Clone, Copy)]
    enum HabitOp {
        /// Pause: the span covers `now..now+days`, the through-date is
        /// the picked day, the ONE clock leg bumps.
        Pause { days: i64, picked: (i32, u32, u32) },
        /// Cancel/resume: the triple clears, the clock leg bumps.
        Cancel,
        /// An unrelated field edit: bumps the title clock only.
        Edit,
    }

    fn apply_habit_op(state: &mut HabitState, id: HabitId, op: HabitOp, now: i64, by: AuthorId) {
        let habit = state.habits.get_mut(&id).expect("the minted habit");
        // Every write carries the acting device's author in the row's
        // `by` slot (the fold duel's identity law: equal clocks with an
        // equal by are the documented identity-neutral tie, so a model
        // whose devices write without their author would manufacture
        // divergence the real writers cannot).
        habit.by = Some(by);
        match op {
            HabitOp::Pause { days, picked } => {
                habit.pause_span = Some(PauseSpan {
                    from: ts(now),
                    until: ts(now + days * 86_400),
                });
                habit.paused_until = chrono::NaiveDate::from_ymd_opt(picked.0, picked.1, picked.2);
                habit.clocks.paused_until = ts(now);
            }
            HabitOp::Cancel => {
                habit.pause_span = None;
                habit.paused_until = None;
                habit.clocks.paused_until = ts(now);
            }
            HabitOp::Edit => {
                habit.title = format!("edited at {now}");
                habit.clocks.title = ts(now);
            }
        }
    }

    fn habit_ops_strategy() -> impl proptest::strategy::Strategy<Value = Vec<(u128, HabitOp, i64)>>
    {
        proptest::collection::vec(
            (
                0_u128..2,
                proptest::prop_oneof![
                    (1_i64..=10).prop_map(|days| HabitOp::Pause {
                        days,
                        picked: (2026, 12, 24)
                    }),
                    (2_i64..=20).prop_map(|days| HabitOp::Pause {
                        days,
                        picked: (2026, 11, 30)
                    }),
                    Just(HabitOp::Cancel),
                    Just(HabitOp::Edit),
                ],
                1_i64..=300,
            ),
            0..=6,
        )
        .prop_map(|ops| {
            let mut now = 2_000_i64;
            ops.into_iter()
                .map(|(habit, op, step)| {
                    now += step;
                    (habit, op, now)
                })
                .collect()
        })
    }

    /// A pre-round writer's op: bumps the clocks but never stamps
    /// (the stamps are chunk 3's planner law).
    #[derive(Debug, Clone, Copy)]
    enum OldOp {
        AdjustStart { start: i64 },
        AdjustEnd { end: i64 },
        Stop,
        Reopen,
    }

    fn apply_old_op(entry: &TimeEntry, op: OldOp, now: i64) -> TimeEntry {
        let mut out = entry.clone();
        match op {
            OldOp::AdjustStart { start } => out.start = ts(start),
            OldOp::AdjustEnd { end } => out.end = Some(ts(end)),
            OldOp::Stop => out.end = Some(ts(now)),
            OldOp::Reopen => out.end = None,
        }
        out.updated_at = ts(now);
        out
    }

    fn old_ops_strategy() -> impl proptest::strategy::Strategy<Value = Vec<(u128, OldOp, i64)>> {
        proptest::collection::vec(
            (
                0_u128..3,
                proptest::prop_oneof![
                    (2_000_i64..=200_000).prop_map(|s| OldOp::AdjustStart { start: s }),
                    (2_000_i64..=200_000).prop_map(|s| OldOp::AdjustEnd { end: s }),
                    Just(OldOp::Stop),
                    Just(OldOp::Reopen),
                ],
                1_i64..=300,
            ),
            0..=6,
        )
        .prop_map(|ops| {
            let mut now = 2_000_i64;
            ops.into_iter()
                .map(|(entry, op, step)| {
                    now += step;
                    (entry, op, now)
                })
                .collect()
        })
    }

    /// The OLD emitter's row shape: no stamp legs at all (chunk 1).
    fn old_emitter_row(entry: &TimeEntry) -> (String, TimeEntryRecord) {
        (
            entry.id.as_uuid().to_string(),
            TimeEntryRecord::Entry {
                task: Some("412".to_owned()),
                title: entry.task_title.clone(),
                start: entry.start,
                end: entry.end,
                created: entry.created_at,
                clock: entry.updated_at,
                kind: entry.kind,
                by: entry.by,
                start_stamp: None,
                end_stamp: None,
            },
        )
    }

    /// The reference whole-row walk (the pre-round fold, verbatim):
    /// adopt-all-or-nothing on the `(clock, by)` tuple, `updated_at`
    /// takes the max in the won arm, orphans import with `None` stamps.
    fn reference_fold(
        local: &mut crate::tracking::TrackingState,
        rows: &BTreeMap<String, TimeEntryRecord>,
        cards: &BTreeMap<String, crate::ids::TaskId>,
    ) {
        for (key, row) in rows {
            let TimeEntryRecord::Entry {
                task: Some(task_card),
                title,
                start,
                end,
                created,
                clock,
                kind,
                by,
                ..
            } = row
            else {
                continue;
            };
            let Ok(uuid) = uuid::Uuid::parse_str(key) else {
                continue;
            };
            let Some(&task_id) = cards.get(task_card) else {
                continue;
            };
            let id = TimeEntryId::from(uuid);
            match local.entries.get_mut(&id) {
                Some(local_row) if (*clock, *by) > (local_row.updated_at, local_row.by) => {
                    local_row.task = task_id;
                    local_row.task_title.clone_from(title);
                    local_row.start = *start;
                    local_row.end = *end;
                    local_row.kind = *kind;
                    local_row.by = *by;
                    local_row.updated_at = std::cmp::max(local_row.updated_at, *clock);
                }
                Some(_) => {}
                None => {
                    local.entries.insert(
                        id,
                        TimeEntry {
                            id,
                            task: task_id,
                            task_title: title.clone(),
                            start: *start,
                            end: *end,
                            created_at: *created,
                            updated_at: *clock,
                            kind: *kind,
                            by: *by,
                            start_stamp: None,
                            end_stamp: None,
                        },
                    );
                }
            }
        }
    }

    proptest! {
        #![proptest_config(crate::test_support::proptest_config(64))]

        /// D13's per-field convergence: two devices apply random
        /// planner-shaped op sequences, exchange twice in both
        /// directions (row visits shuffled), and every entry either
        /// knows converges to equal `(start, start_stamp, end,
        /// end_stamp, updated_at, kind, by)`.
        #[test]
        fn proptest_time_entry_per_field_folds_converge(
            a_ops in entry_ops_strategy(),
            b_ops in entry_ops_strategy(),
            keys in proptest::collection::vec(any::<u64>(), 3),
        ) {
            let cards = cards_map();
            let (a, b) = exchanged_devices(a_ops, b_ops, &keys, &cards);

            let ids: BTreeSet<TimeEntryId> =
                a.entries.keys().chain(b.entries.keys()).copied().collect();
            for id in ids {
                let (x, y) = (&a.entries[&id], &b.entries[&id]);
                prop_assert_eq!(converged_fields(x), converged_fields(y));
            }
        }

        /// The characterization: stamp-less documents (old-format rows
        /// on both sides) fold with the same winners and values as a
        /// reference whole-row implementation — the per-field duels
        /// degenerate to the whole-row law bit-for-bit; the only delta
        /// is the materialized `Some` stamps, excluded from the
        /// comparison deliberately. Also converges across visit
        /// orders.
        #[test]
        fn proptest_old_format_documents_fold_as_the_whole_row_law(
            local_ops in old_ops_strategy(),
            remote_ops in old_ops_strategy(),
            keys in proptest::collection::vec(any::<u64>(), 3),
        ) {
            let cards = cards_map();
            // Two pre-round devices: stamp-less rows, unstamped ops,
            // the old emitter shape.
            let mut local = crate::tracking::TrackingState { entries: minted_entries() };
            for row in local.entries.values_mut() {
                row.start_stamp = None;
                row.end_stamp = None;
            }
            for (entry, op, now) in local_ops {
                let id = entry_id(0xE1 + entry);
                let next = apply_old_op(&local.entries[&id], op, now);
                local.entries.insert(id, next);
            }
            let mut remote = crate::tracking::TrackingState { entries: minted_entries() };
            for row in remote.entries.values_mut() {
                row.start_stamp = None;
                row.end_stamp = None;
            }
            for (entry, op, now) in remote_ops {
                let id = entry_id(0xE1 + entry);
                let next = apply_old_op(&remote.entries[&id], op, now);
                remote.entries.insert(id, next);
            }
            let remote_rows: BTreeMap<String, TimeEntryRecord> = remote
                .entries
                .values()
                .map(old_emitter_row)
                .collect();

            // The reference whole-row walk over a copy.
            let mut reference = crate::tracking::TrackingState {
                entries: local.entries.clone(),
            };
            reference_fold(&mut reference, &remote_rows, &cards);
            // The real fold over the same starting state.
            let mut real = crate::tracking::TrackingState {
                entries: local.entries.clone(),
            };
            fold_time_entries(&mut real, &remote_rows, &cards);
            prop_assert_eq!(real.entries.len(), reference.entries.len());
            for (id, expected) in &reference.entries {
                let actual = &real.entries[id];
                prop_assert_eq!(actual.start, expected.start);
                prop_assert_eq!(actual.end, expected.end);
                prop_assert_eq!(actual.updated_at, expected.updated_at);
                prop_assert_eq!(actual.kind, expected.kind);
                prop_assert_eq!(actual.by, expected.by);
                prop_assert_eq!(actual.task_title.clone(), expected.task_title.clone());
                prop_assert_eq!(actual.task, expected.task);
            }

            // Convergence across visit orders: folding in a second
            // order lands the same state.
            let ids: Vec<TimeEntryId> = remote.entries.keys().copied().collect();
            let mut reordered = crate::tracking::TrackingState {
                entries: local.entries.clone(),
            };
            for id in visit_order(&ids, &keys) {
                let (key, row) = old_emitter_row(&remote.entries[&id]);
                let single = BTreeMap::from([(key, row)]);
                fold_time_entries(&mut reordered, &single, &cards);
            }
            prop_assert_eq!(reordered.entries.len(), real.entries.len());
            for id in real.entries.keys() {
                prop_assert_eq!(
                    converged_fields(&reordered.entries[id]),
                    converged_fields(&real.entries[id])
                );
            }
        }

        /// The legacy-clock tripwire: after any fold, on every row,
        /// `updated_at == max(effective stamp clocks)` — an arm that
        /// adopts a stamp newer than the row clock without bumping
        /// `updated_at` breaks the ranking old readers depend on.
        #[test]
        fn proptest_updated_at_equals_the_max_effective_stamp_clock(
            a_ops in entry_ops_strategy(),
            b_ops in entry_ops_strategy(),
            keys in proptest::collection::vec(any::<u64>(), 3),
        ) {
            let cards = cards_map();
            let (a, b) = exchanged_devices(a_ops, b_ops, &keys, &cards);
            for entry in a.entries.values().chain(b.entries.values()) {
                let max_leg = entry
                    .effective_start_stamp()
                    .clock
                    .max(entry.effective_end_stamp().clock);
                prop_assert_eq!(
                    entry.updated_at, max_leg,
                    "the legacy clock must equal the max stamp clock after any fold"
                );
            }
        }

        /// D20's pause-triple convergence: extend/cancel/re-pause
        /// sequences on two devices converge to one triple + date +
        /// clock per habit, from either fold order.
        #[test]
        fn proptest_habit_pause_triple_folds_converge(
            a_ops in habit_ops_strategy(),
            b_ops in habit_ops_strategy(),
        ) {
            let board = BoardId::from(uuid::Uuid::from_u128(0xB0));
            let ids = [
                HabitId::from(uuid::Uuid::from_u128(0x42)),
                HabitId::from(uuid::Uuid::from_u128(0x43)),
            ];
            let mint = || {
                let mut state = HabitState::default();
                for id in ids {
                    state.habits.insert(
                        id,
                        habit_fixture(id, board, 1_000, None, None, Some(author_a())),
                    );
                }
                state
            };
            let mut a = mint();
            let mut b = mint();
            for (habit, op, now) in a_ops {
                apply_habit_op(&mut a, ids[habit as usize], op, now, author_a());
            }
            for (habit, op, now) in b_ops {
                apply_habit_op(&mut b, ids[habit as usize], op, now, author_b());
            }
            // Two exchange rounds, both directions.
            for _ in 0..2 {
                let a_rows: BTreeMap<String, HabitRecord> = a
                    .habits
                    .values()
                    .map(|h| (h.id.as_uuid().to_string(), habit_row_of(h)))
                    .collect();
                fold_habits(&mut b, &a_rows, board);
                let b_rows: BTreeMap<String, HabitRecord> = b
                    .habits
                    .values()
                    .map(|h| (h.id.as_uuid().to_string(), habit_row_of(h)))
                    .collect();
                fold_habits(&mut a, &b_rows, board);
            }
            for id in ids {
                let (x, y) = (&a.habits[&id], &b.habits[&id]);
                prop_assert_eq!(x.pause_span.clone(), y.pause_span.clone());
                prop_assert_eq!(x.paused_until, y.paused_until);
                prop_assert_eq!(x.clocks.paused_until, y.clocks.paused_until);
            }
        }

        /// The habit-time family twin of the per-field convergence
        /// property (a separate fold function, a separate property).
        #[test]
        fn proptest_habit_time_per_field_folds_converge(
            a_ops in entry_ops_strategy(),
            b_ops in entry_ops_strategy(),
            keys in proptest::collection::vec(any::<u64>(), 3),
        ) {
            let ids: Vec<crate::ids::HabitTimeEntryId> =
                (0xE9..=0xEB_u128).map(habit_time_id).collect();
            let habit_id = HabitId::from(uuid::Uuid::from_u128(0x42));
            let board = BoardId::from(uuid::Uuid::from_u128(0xB0));
            let mint = || {
                let mut state = HabitState::default();
                state.habits.insert(
                    habit_id,
                    habit_fixture(habit_id, board, 1_000, None, None, Some(author_a())),
                );
                for raw in 0xE9..=0xEB_u128 {
                    state.time_log.insert(
                        habit_time_id(raw),
                        habit_time_entry(
                            raw,
                            habit_id,
                            1_000,
                            None,
                            1_000,
                            1_000,
                            Some(author_a()),
                            stamp(1_000, author_a()),
                            stamp(1_000, author_a()),
                        ),
                    );
                }
                state
            };
            let mut a = mint();
            let mut b = mint();
            for (entry, op, now) in a_ops {
                let id = ids[entry as usize];
                let next = apply_habit_time_op(&a.time_log[&id], op, now, author_a());
                a.time_log.insert(id, next);
            }
            for (entry, op, now) in b_ops {
                let id = ids[entry as usize];
                let next = apply_habit_time_op(&b.time_log[&id], op, now, author_b());
                b.time_log.insert(id, next);
            }
            for _ in 0..2 {
                let ids_sorted: Vec<crate::ids::HabitTimeEntryId> = {
                    let mut v = ids.clone();
                    v.sort_by_key(|id| {
                        let ordinal = (id.as_uuid().as_u128() - 0xE9) as usize;
                        keys[ordinal % keys.len()]
                    });
                    v
                };
                let b_rows: BTreeMap<String, crate::appdata::HabitTimeRecord> = b
                    .time_log
                    .values()
                    .map(habit_time_wire_row_of)
                    .collect();
                for id in &ids_sorted {
                    let single = BTreeMap::from([(
                        id.as_uuid().to_string(),
                        b_rows[&id.as_uuid().to_string()].clone(),
                    )]);
                    fold_habit_time_entries(&mut a, &single);
                }
                let a_rows: BTreeMap<String, crate::appdata::HabitTimeRecord> = a
                    .time_log
                    .values()
                    .map(habit_time_wire_row_of)
                    .collect();
                for id in &ids_sorted {
                    let single = BTreeMap::from([(
                        id.as_uuid().to_string(),
                        a_rows[&id.as_uuid().to_string()].clone(),
                    )]);
                    fold_habit_time_entries(&mut b, &single);
                }
            }
            for id in &ids {
                let (x, y) = (&a.time_log[id], &b.time_log[id]);
                prop_assert_eq!(x.start, y.start);
                prop_assert_eq!(x.start_stamp.clone(), y.start_stamp.clone());
                prop_assert_eq!(x.end, y.end);
                prop_assert_eq!(x.end_stamp.clone(), y.end_stamp.clone());
                prop_assert_eq!(x.updated_at, y.updated_at);
                prop_assert_eq!(x.by, y.by);
            }
        }
    }
}

#[cfg(test)]
mod duplicate_reconcile_tests {
    //! R-dup's clause pins (#150, T-5/T-6/T-8): each detection clause
    //! independently, its near-miss negatives, the survivorship rules,
    //! and the structural no-op property.

    use super::*;
    use crate::entities::TaskClocks;
    use crate::merge_testutil::*;
    use proptest::prelude::*;

    use uuid::Uuid;

    fn dup_task(title: &str, bound_card: Option<u64>) -> Task {
        let id = TaskId::from(Uuid::from_u128(500));
        Task {
            id,
            remote: bound_card.map(|card| card_ref(1, card)),
            title: title.into(),
            description: String::new(),
            duedate: None,
            scheduled: None,
            done: None,
            stack: local_stack().id,
            order: 0,
            label_memberships: BTreeMap::new(),
            effort: None,
            importance: None,
            urgency: None,
            recur: None,
            kind: crate::entities::TaskKind::Standard,
            archived: false,
            deleted: false,
            clocks: TaskClocks {
                title: ts(BASE),
                description: ts(BASE),
                duedate: ts(BASE),
                scheduled: ts(BASE),
                done: ts(BASE),
                position: ts(BASE),
                effort: ts(BASE),
                importance: ts(BASE),
                urgency: ts(BASE),
                recur: ts(BASE),
                kind: ts(BASE),
                archived: ts(BASE),
                deleted: ts(BASE),
            },
            authors: crate::entities::TaskAuthors::default(),
            remote_seen: bound_card.map(|_| ts(BASE)),
            remote_baseline: None,
        }
    }

    fn dup_stacks() -> BTreeMap<StackId, Stack> {
        let mut stacks = BTreeMap::new();
        stacks.insert(local_stack().id, local_stack());
        stacks
    }

    fn sig(queued_at: i64, echoed: bool) -> CreateSignature {
        CreateSignature {
            task: TaskId::from(Uuid::from_u128(500)),
            op: OpId(Uuid::from_u128(600)),
            queued_at: ts(queued_at),
            echoed_this_cycle: echoed,
        }
    }

    fn candidate(stack: u64, card: u64, created_at: i64) -> RemoteTask {
        let mut task = remote_task(stack, card, created_at);
        task.id = card_ref(stack, card);
        task.title = "local draft".into();
        task.created_at = ts(created_at);
        task
    }

    fn detect(
        candidate: &RemoteTask,
        bound_card: Option<&RemoteTask>,
        creates: &[CreateSignature],
        now: i64,
    ) -> Option<DuplicateCollapse> {
        let mut tasks = BTreeMap::new();
        let local = dup_task("local draft", bound_card.and_then(|b| b.id.card.as_deck()));
        tasks.insert(local.id, local);
        detect_crash_window_duplicates(
            candidate,
            bound_card,
            &tasks,
            &dup_stacks(),
            creates,
            ts(now),
            true,
        )
    }

    const QUEUED: i64 = BASE;
    const NOW: i64 = BASE + 30;

    // ---- T-5a: clause 1 — same title, same resolved stack ------------

    #[test]
    fn same_title_on_a_different_stack_is_not_ours() {
        let c = candidate(2, 900, QUEUED + 10);
        assert!(detect(&c, None, &[sig(QUEUED, false)], NOW).is_none());
    }

    #[test]
    fn an_unmapped_local_stack_fails_clause_1() {
        let mut tasks = BTreeMap::new();
        let mut local = dup_task("local draft", None);
        let orphan = StackId::from(Uuid::from_u128(901));
        local.stack = orphan;
        tasks.insert(local.id, local);
        let mut stacks = BTreeMap::new();
        let mut orphan_stack = local_stack();
        orphan_stack.id = orphan;
        orphan_stack.remote = None;
        stacks.insert(orphan, orphan_stack);
        let c = candidate(1, 900, QUEUED + 10);
        assert!(
            detect_crash_window_duplicates(
                &c,
                None,
                &tasks,
                &stacks,
                &[sig(QUEUED, false)],
                ts(NOW),
                true
            )
            .is_none()
        );
    }

    // ---- T-5b: clause 2 — no create signature, no collapse -----------

    #[test]
    fn a_strangers_twin_card_without_our_create_is_adopted_not_collapsed() {
        let c = candidate(1, 900, QUEUED + 10);
        assert!(detect(&c, None, &[], NOW).is_none());
    }

    // ---- T-5c: clause 3 — the window ----------------------------------

    #[test]
    fn a_same_titled_card_created_before_the_window_is_not_ours() {
        let c = candidate(1, 900, QUEUED - 61);
        assert!(detect(&c, None, &[sig(QUEUED, false)], NOW).is_none());
    }

    #[test]
    fn a_stamp_beyond_the_skew_tolerated_upper_bound_is_not_ours() {
        let c = candidate(1, 900, NOW + 61);
        assert!(detect(&c, None, &[sig(QUEUED, false)], NOW).is_none());
    }

    #[test]
    fn a_bound_card_outside_the_window_fails_clause_3() {
        let bound = candidate(1, 800, QUEUED - 120); // the crash-window bound card would never be this old
        let c = candidate(1, 900, QUEUED + 10);
        assert!(detect(&c, Some(&bound), &[sig(QUEUED, true)], NOW).is_none());
    }

    // ---- T-5d: clause 4 — byte-ours content ---------------------------

    #[test]
    fn a_description_mismatch_rejects() {
        let mut c = candidate(1, 900, QUEUED + 10);
        c.description = "not ours".into();
        assert!(detect(&c, None, &[sig(QUEUED, false)], NOW).is_none());
    }

    #[test]
    fn a_duedate_mismatch_rejects() {
        let mut c = candidate(1, 900, QUEUED + 10);
        c.duedate = Some(ts(BASE + 9_000));
        assert!(detect(&c, None, &[sig(QUEUED, false)], NOW).is_none());
    }

    #[test]
    fn a_scheduled_mismatch_rejects_only_on_the_native_lane() {
        let mut c = candidate(1, 900, QUEUED + 10);
        c.scheduled = Some(ts(BASE + 9_000));
        // Native lane on: the create carried startdate, so a mismatch
        // is a real content difference.
        assert!(detect(&c, None, &[sig(QUEUED, false)], NOW).is_none());
        // Conservative lane off: the create never sent the field, so
        // the local value must not reject.
        let mut tasks = BTreeMap::new();
        let local = dup_task("local draft", None);
        tasks.insert(local.id, local);
        assert!(
            detect_crash_window_duplicates(
                &c,
                None,
                &tasks,
                &dup_stacks(),
                &[sig(QUEUED, false)],
                ts(NOW),
                false
            )
            .is_some()
        );
    }

    // ---- T-5e: the positive, both arms --------------------------------

    #[test]
    fn the_pending_arm_collapses_the_older_unbound_candidate() {
        let c = candidate(1, 900, QUEUED + 10);
        let collapse = detect(&c, None, &[sig(QUEUED, false)], NOW).expect("ours");
        assert_eq!(collapse.task, TaskId::from(Uuid::from_u128(500)));
        assert_eq!(collapse.survivor, c.id);
        assert!(collapse.rebind, "the unbound survivor means a rebind");
        assert!(collapse.doomed.is_empty(), "no bound card to doom");
        assert_eq!(collapse.satisfied_op, Some(OpId(Uuid::from_u128(600))));
    }

    #[test]
    fn the_echo_arm_dooms_the_bound_newer_card() {
        // Bound card B (created by the replay POST, newer), candidate A
        // (the first POST's card, older).
        let bound = candidate(1, 800, QUEUED + 20);
        let a = candidate(1, 900, QUEUED + 10);
        let collapse = detect(&a, Some(&bound), &[sig(QUEUED, true)], NOW).expect("ours");
        assert_eq!(collapse.survivor, a.id, "the older first POST survives");
        assert!(collapse.rebind);
        assert_eq!(collapse.doomed, vec![bound.id]);
        assert_eq!(
            collapse.satisfied_op, None,
            "the echo arm already completed"
        );
    }

    // ---- T-6: survivorship ---------------------------------------------

    #[test]
    fn an_exact_stamp_tie_keeps_the_bound_card() {
        let bound = candidate(1, 800, QUEUED + 10);
        let c = candidate(1, 900, QUEUED + 10);
        let collapse = detect(&c, Some(&bound), &[sig(QUEUED, true)], NOW).expect("ours");
        assert_eq!(collapse.survivor, bound.id, "tie ⇒ the bound card");
        assert!(!collapse.rebind);
        assert_eq!(collapse.doomed, vec![c.id]);
    }

    #[test]
    fn survivorship_is_order_independent() {
        let bound = candidate(1, 800, QUEUED + 10);
        let a = candidate(1, 900, QUEUED + 5);
        let b = candidate(1, 901, QUEUED + 20);
        let satisfied = Some(OpId(Uuid::from_u128(600)));
        let one = collapse_for_task(
            TaskId::from(Uuid::from_u128(500)),
            Some((bound.id, bound.created_at)),
            vec![(a.id, a.created_at), (b.id, b.created_at)],
            satisfied,
        );
        let two = collapse_for_task(
            TaskId::from(Uuid::from_u128(500)),
            Some((bound.id, bound.created_at)),
            vec![(b.id, b.created_at), (a.id, a.created_at)],
            satisfied,
        );
        assert_eq!(one, two, "arrival order must not decide survivorship");
        assert_eq!(one.survivor, a.id, "the oldest member survives");
        assert!(one.rebind);
        let mut doomed = one.doomed.clone();
        doomed.sort();
        assert_eq!(doomed, vec![bound.id, b.id]);
        assert_eq!(
            one.doomed,
            vec![b.id, bound.id],
            "doom order follows the member order"
        );
    }

    #[test]
    fn a_multi_orphan_group_collapses_to_one_survivor() {
        let bound = candidate(1, 800, QUEUED + 20);
        let a = candidate(1, 900, QUEUED + 5);
        let b = candidate(1, 901, QUEUED + 10);
        let collapse = collapse_for_task(
            TaskId::from(Uuid::from_u128(500)),
            Some((bound.id, bound.created_at)),
            vec![(a.id, a.created_at), (b.id, b.created_at)],
            Some(OpId(Uuid::from_u128(600))),
        );
        assert_eq!(collapse.survivor, a.id);
        assert_eq!(collapse.doomed.len(), 2);
        assert_eq!(collapse.satisfied_op, Some(OpId(Uuid::from_u128(600))));
    }

    // ---- the rebind helper ---------------------------------------------

    #[test]
    fn the_rebind_writes_the_binding_trio_and_nothing_else() {
        let mut local = dup_task("local draft", Some(800));
        local.title = "kept local title".into();
        let before = local.clone();
        let survivor = candidate(1, 900, QUEUED + 10);
        let rebinded = rebind_task_to_survivor(&local, &survivor);
        assert_eq!(rebinded.remote, Some(survivor.id));
        assert_eq!(rebinded.remote_seen, Some(survivor.last_modified));
        assert_eq!(
            rebinded.remote_baseline,
            Some(crate::entities::RemoteTaskBaseline::of(&survivor))
        );
        assert_eq!(rebinded.title, before.title);
        assert_eq!(rebinded.clocks, before.clocks);
        assert_eq!(rebinded.stack, before.stack);
        assert_eq!(rebinded.order, before.order);
        assert_eq!(rebinded.label_memberships, before.label_memberships);
    }

    // ---- T-8: the structural no-op + survivor total order --------------

    proptest! {
        #![proptest_config(proptest::test_runner::Config::with_cases(256))]

        #[test]
        fn an_empty_create_scope_is_a_structural_no_op(
            candidate in crate::test_support::remote_task_strategy(),
            bound in crate::test_support::remote_task_strategy(),
            now in crate::test_support::timestamp_strategy(),
        ) {
            // No signatures in scope ⇒ the pass cannot fire, whatever
            // the candidate looks like ("trigger only on observed
            // duplicate" is structural, not configured).
            let tasks = BTreeMap::new();
            let stacks = BTreeMap::new();
            prop_assert!(detect_crash_window_duplicates(
                &candidate, Some(&bound), &tasks, &stacks, &[], now, true
            )
            .is_none());
        }

        #[test]
        fn the_oldest_member_survives_and_a_tie_keeps_the_bound_card(
            s1 in crate::test_support::timestamp_strategy(),
            s2 in crate::test_support::timestamp_strategy(),
            b1 in 1_u64..1_000_000,
            b2 in 1_u64..1_000_000,
        ) {
            // Premise (#682): a collapse group's members are distinct
            // cards. Drawing `b1`/`b2` independently let `b1 == b2`
            // produce a degenerate group whose candidate ref *is* the
            // bound ref — `doomed` is legitimately empty there, so the
            // shape expectation failed without any production
            // nondeterminism (the DEC-5 `(stamp, !is_bound)` tie-break
            // is deterministic; the degenerate shape is pinned by
            // `a_same_ref_candidate_is_a_structural_no_op` below — the
            // C5-era name; refreshed 2026-11-22 (#892: the
            // byte-identical window closed when later rounds touched
            // this file). The shift maps `b2` onto `1..=1_000_000 \ {b1}`
            // distribution-preservingly, so the collision shape can no
            // longer be drawn; the original failing seed stays in
            // `proptest-regressions/merge.txt` as the record of the
            // discovery (green here — the shift makes its drawn ref
            // distinct).
            let cand_ref = if b2 >= b1 { b2 + 1 } else { b2 };
            let bound = (card_ref(1, b1), s1);
            let cand = (card_ref(1, cand_ref), s2);
            let collapse = collapse_for_task(
                TaskId::from(Uuid::from_u128(1)),
                Some(bound),
                vec![cand],
                None,
            );
            let expected_survivor = if (cand.1, false) < (bound.1, false) { cand.0 } else { bound.0 };
            prop_assert_eq!(collapse.survivor, expected_survivor);
            prop_assert_eq!(collapse.rebind, expected_survivor == cand.0);
            prop_assert_eq!(collapse.doomed.len(), 1);
        }
    }

    /// The degenerate same-ref shape (#682's diagnosis, backlog #856):
    /// a collapse candidate whose ref equals the bound member's ref is
    /// a **structural no-op** — the candidate is dropped from the group
    /// before survivorship, so the bound member survives, `rebind` is
    /// false, and `doomed` stays empty regardless of the candidate's
    /// stamp. This forbids the #856 rewind (an older same-ref candidate
    /// rolling `remote_seen` backwards via the rebind path). The
    /// proptest above excludes the shape at the premise level; this
    /// unit test pins the contract at the `collapse_for_task` boundary.
    #[test]
    fn a_same_ref_candidate_is_a_structural_no_op() {
        let bound = (card_ref(1, 42), crate::merge_testutil::ts(1_000));
        let same_ref = card_ref(1, 42);

        // Older same-ref candidate: dropped — bound survives, no
        // rebind, doomed empty (the #856 rewind is forbidden).
        let older = collapse_for_task(
            TaskId::from(Uuid::from_u128(1)),
            Some(bound),
            vec![(same_ref, crate::merge_testutil::ts(500))],
            None,
        );
        assert_eq!(older.survivor, bound.0);
        assert!(!older.rebind);
        assert_eq!(older.doomed, []);

        // Exact stamp tie: no rebind churn, doomed stays empty.
        let tied = collapse_for_task(
            TaskId::from(Uuid::from_u128(1)),
            Some(bound),
            vec![(same_ref, crate::merge_testutil::ts(1_000))],
            None,
        );
        assert_eq!(tied.survivor, bound.0);
        assert!(!tied.rebind);
        assert_eq!(tied.doomed, []);

        // Newer same-ref candidate: bound survives, doomed stays empty.
        let newer = collapse_for_task(
            TaskId::from(Uuid::from_u128(1)),
            Some(bound),
            vec![(same_ref, crate::merge_testutil::ts(2_000))],
            None,
        );
        assert_eq!(newer.survivor, bound.0);
        assert!(!newer.rebind);
        assert_eq!(newer.doomed, []);

        // Multiple same-ref candidates: all dropped, same verdict (D3).
        let multi = collapse_for_task(
            TaskId::from(Uuid::from_u128(1)),
            Some(bound),
            vec![
                (same_ref, crate::merge_testutil::ts(500)),
                (same_ref, crate::merge_testutil::ts(1_500)),
            ],
            None,
        );
        assert_eq!(multi.survivor, bound.0);
        assert!(!multi.rebind);
        assert_eq!(multi.doomed, []);
    }

    /// D7 invariant: across a collapse *sequence* mixing same-ref and
    /// distinct-ref candidates, no same-ref-bearing collapse can rewind
    /// the binding — each yields `rebind == false` and an empty `doomed`
    /// — while the distinct-ref collapse in the middle still rebinds
    /// (routing sanity). Typed outcomes only.
    #[test]
    fn a_collapse_sequence_never_rewinds_through_a_same_ref_group() {
        let task = TaskId::from(Uuid::from_u128(1));
        let bound = (card_ref(1, 42), crate::merge_testutil::ts(1_000));
        let same_ref = card_ref(1, 42);
        let distinct = card_ref(1, 43);

        // 1. same-ref (older stamp) — no rewind.
        let first = collapse_for_task(
            task,
            Some(bound),
            vec![(same_ref, crate::merge_testutil::ts(500))],
            None,
        );
        assert_eq!(first.survivor, bound.0);
        assert!(!first.rebind);
        assert_eq!(first.doomed, []);

        // 2. distinct-ref (older stamp) — the legitimate rebind fires.
        let second = collapse_for_task(
            task,
            Some(bound),
            vec![(distinct, crate::merge_testutil::ts(500))],
            None,
        );
        assert_eq!(second.survivor, distinct);
        assert!(second.rebind);
        assert_eq!(second.doomed, [bound.0]);

        // 3. same-ref again (newer stamp) — no rewind.
        let third = collapse_for_task(
            task,
            Some(bound),
            vec![(same_ref, crate::merge_testutil::ts(2_000))],
            None,
        );
        assert_eq!(third.survivor, bound.0);
        assert!(!third.rebind);
        assert_eq!(third.doomed, []);
    }

    // ---- DR-5/2: the time-entries fold (D-T12/D-13) -----------------

    use crate::appdata::TimeEntryRecord;

    fn entry_row(task: &str, clock: i64) -> TimeEntryRecord {
        entry_row_with_kind(task, clock, crate::tracking::TimeEntryKind::Work)
    }

    fn entry_row_with_kind(
        task: &str,
        clock: i64,
        kind: crate::tracking::TimeEntryKind,
    ) -> TimeEntryRecord {
        TimeEntryRecord::Entry {
            task: Some(task.to_owned()),
            title: "wire title".to_owned(),
            start: crate::merge_testutil::ts(clock - 1_000),
            end: None,
            created: crate::merge_testutil::ts(clock - 2_000),
            clock: crate::merge_testutil::ts(clock),
            kind,
            by: None,
            start_stamp: None,
            end_stamp: None,
        }
    }

    #[test]
    fn lww_overwrite_carries_kind_and_adopted_row_carries_kind() {
        let cards = std::collections::BTreeMap::from([(
            "412".to_owned(),
            crate::merge_testutil::bound_task(412).id,
        )]);
        // Adoption: an unknown UUID adopts the row with its kind.
        let mut tracking = crate::tracking::TrackingState::default();
        let rows = std::collections::BTreeMap::from([(
            uuid::Uuid::from_u128(21).to_string(),
            entry_row_with_kind(
                "412",
                crate::merge_testutil::BASE + 500,
                crate::tracking::TimeEntryKind::Respite,
            ),
        )]);
        let changes = fold_time_entries(&mut tracking, &rows, &cards);
        assert_eq!(changes.upserts.len(), 1);
        assert_eq!(
            changes.upserts[0].kind,
            crate::tracking::TimeEntryKind::Respite,
            "the adopted row carries the wire kind"
        );
        // LWW overwrite: a newer wire row replaces the local kind.
        let local_id = crate::ids::TimeEntryId::from(uuid::Uuid::from_u128(21));
        let local = tracking.entries.get_mut(&local_id).unwrap();
        local.kind = crate::tracking::TimeEntryKind::Work;
        let newer = entry_row_with_kind(
            "412",
            crate::merge_testutil::BASE + 900,
            crate::tracking::TimeEntryKind::Respite,
        );
        let rows =
            std::collections::BTreeMap::from([(uuid::Uuid::from_u128(21).to_string(), newer)]);
        let changes = fold_time_entries(&mut tracking, &rows, &cards);
        assert_eq!(changes.upserts.len(), 1);
        assert_eq!(
            changes.upserts[0].kind,
            crate::tracking::TimeEntryKind::Respite,
            "the overwrite copies the wire kind"
        );
    }

    #[test]
    fn kind_participates_in_clock_competition_only() {
        // The kind is payload, not competition data: two rows at the
        // same clock resolve by the tie rule (doc wins), and a kind-only
        // difference at an older clock loses to local standing.
        let cards = std::collections::BTreeMap::from([(
            "412".to_owned(),
            crate::merge_testutil::bound_task(412).id,
        )]);
        let mut tracking = crate::tracking::TrackingState::default();
        let rows = std::collections::BTreeMap::from([(
            uuid::Uuid::from_u128(31).to_string(),
            entry_row_with_kind(
                "412",
                crate::merge_testutil::BASE + 500,
                crate::tracking::TimeEntryKind::Respite,
            ),
        )]);
        let _ = fold_time_entries(&mut tracking, &rows, &cards);
        let local_id = crate::ids::TimeEntryId::from(uuid::Uuid::from_u128(31));
        tracking.entries.get_mut(&local_id).unwrap().updated_at =
            crate::merge_testutil::ts(crate::merge_testutil::BASE + 900);
        // Older wire row with a different kind: local stands (kind is
        // not a clock).
        let older = entry_row_with_kind(
            "412",
            crate::merge_testutil::BASE + 100,
            crate::tracking::TimeEntryKind::Work,
        );
        let rows =
            std::collections::BTreeMap::from([(uuid::Uuid::from_u128(31).to_string(), older)]);
        let changes = fold_time_entries(&mut tracking, &rows, &cards);
        assert!(changes.upserts.is_empty(), "local stands");
        assert_eq!(
            tracking.entries[&local_id].kind,
            crate::tracking::TimeEntryKind::Respite,
            "an older wire row never overwrites the local kind"
        );
    }

    #[test]
    fn fold_time_entries_imports_updates_and_tombstones_by_the_clock() {
        let mut tracking = crate::tracking::TrackingState::default();
        let local_id = crate::ids::TimeEntryId::from(uuid::Uuid::from_u128(1));
        let adjusted = crate::tracking::TimeEntry {
            id: local_id,
            task: crate::merge_testutil::bound_task(1).id,
            task_title: "local title".to_owned(),
            start: crate::merge_testutil::ts(100),
            end: Some(crate::merge_testutil::ts(200)),
            created_at: crate::merge_testutil::ts(50),
            updated_at: crate::merge_testutil::ts(BASE + 300),
            kind: crate::tracking::TimeEntryKind::Work,
            by: None,
            start_stamp: None,
            end_stamp: None,
        };
        tracking.entries.insert(local_id, adjusted.clone());
        let cards = std::collections::BTreeMap::from([(
            "1".to_owned(),
            crate::merge_testutil::bound_task(1).id,
        )]);
        // The adopt-then-tombstone journey uses two distinct rows in two
        // passes (one map cannot carry both for one key) — the fold call
        // below runs twice, the second seeing the tombstone map.
        let adopt_rows = std::collections::BTreeMap::from([
            // Adopt an unknown UUID.
            (
                uuid::Uuid::from_u128(2).to_string(),
                entry_row("1", BASE + 500),
            ),
            // Tie on the clock: the full tuple ties (both authorless),
            // so the unified strict duel keeps local (D-3).
            (local_id.as_uuid().to_string(), entry_row("1", BASE + 300)),
        ]);
        let rows = std::collections::BTreeMap::from([
            // A strictly newer tombstone removes the adopted row.
            (
                uuid::Uuid::from_u128(2).to_string(),
                TimeEntryRecord::Tombstone {
                    clock: crate::merge_testutil::ts(BASE + 600),
                    by: None,
                },
            ),
            // An older tombstone leaves the re-created row standing.
            (
                local_id.as_uuid().to_string(),
                TimeEntryRecord::Tombstone {
                    clock: crate::merge_testutil::ts(BASE + 100),
                    by: None,
                },
            ),
            // A tombstone for a locally-unknown id leaves no trace.
            (
                uuid::Uuid::from_u128(3).to_string(),
                TimeEntryRecord::Tombstone {
                    clock: crate::merge_testutil::ts(BASE + 900),
                    by: None,
                },
            ),
            // Verbatim, null-task, and unresolvable-card rows skip.
            (
                "not-a-uuid".to_owned(),
                TimeEntryRecord::Verbatim(serde_json::json!(1)),
            ),
            (
                uuid::Uuid::from_u128(4).to_string(),
                TimeEntryRecord::Entry {
                    task: None,
                    title: "x".to_owned(),
                    start: crate::merge_testutil::ts(1),
                    end: None,
                    created: crate::merge_testutil::ts(1),
                    clock: crate::merge_testutil::ts(BASE + 900),
                    kind: crate::tracking::TimeEntryKind::Work,
                    by: None,
                    start_stamp: None,
                    end_stamp: None,
                },
            ),
            (
                uuid::Uuid::from_u128(5).to_string(),
                entry_row("999", BASE + 900),
            ),
        ]);
        let adopted = fold_time_entries(&mut tracking, &adopt_rows, &cards);
        assert_eq!(tracking.entries.len(), 2, "the unknown UUID adopted");
        // One upsert: the unknown UUID only — the full-tuple tie keeps
        // local and reports nothing (D-3's unified strict duel).
        assert_eq!(adopted.upserts.len(), 1);
        let changes = fold_time_entries(&mut tracking, &rows, &cards);
        assert_eq!(tracking.entries.len(), 1);
        let local = &tracking.entries[&local_id];
        assert_eq!(
            local.task_title, "local title",
            "the full-tuple tie keeps local (D-3's unified strict duel)"
        );
        assert_eq!(local.updated_at, crate::merge_testutil::ts(BASE + 300));
        // Deletes: only the adopted row, only by its strictly newer stone.
        assert_eq!(
            changes.deletes,
            vec![crate::ids::TimeEntryId::from(uuid::Uuid::from_u128(2))]
        );
        assert!(
            !adopted.upserts.iter().any(|upsert| upsert.id == local_id),
            "the full-tuple tie reports nothing (local keeps, D-3)"
        );
        assert!(
            changes.upserts.iter().all(|upsert| upsert.id == local_id),
            "the older tombstone and the skips report nothing"
        );
    }

    // ---- DR-6/3: the recur fold arm + the series-twin dedup ----------

    use crate::appdata::{ModeledValue, TaskEntry, TaskFieldWrite};
    use crate::pipeline::PendingTaskIntent;

    fn fw(value: ModeledValue, clock_secs: i64) -> TaskFieldWrite {
        TaskFieldWrite {
            value,
            clock: ts(clock_secs),
            by: None,
        }
    }

    fn recur_rule(series_seed: u128) -> crate::recur::RecurRule {
        crate::recur::RecurRule {
            series: crate::ids::SeriesId::from_uuid(uuid::Uuid::from_u128(series_seed)),
            anchor: chrono::NaiveDate::from_ymd_opt(1970, 1, 1).unwrap(),
            pattern: crate::recur::RecurPattern::Daily {
                every: crate::recur::EveryDays::new(1).unwrap(),
            },
            bound: crate::recur::RecurBound::None,
            continued_from: None,
            paused_until: None,
            pause_span: None,
        }
    }

    /// UTC-midnight window calendar: `ts(secs)` instants land on plain
    /// 1970 dates, so fixtures read as `(day, hour)` pairs.
    fn day_utc() -> crate::days::DayCalendar {
        crate::days::DayCalendar {
            day_start_time: chrono::NaiveTime::MIN,
            offset: chrono::FixedOffset::east_opt(0).unwrap(),
        }
    }

    /// A twin candidate: id `id_seed` (v7 order = u128 order), the
    /// series' rule, scheduled at `day` 1970-01-02 (or dateless), open
    /// or done, live or tombstoned.
    fn twin(
        id_seed: u128,
        series_seed: u128,
        scheduled: Option<i64>,
        done: bool,
        deleted: bool,
    ) -> Task {
        let mut task = crate::merge_testutil::bound_task(0);
        task.id = TaskId::from(uuid::Uuid::from_u128(id_seed));
        task.remote = None;
        task.recur = Some(recur_rule(series_seed));
        task.scheduled = scheduled.map(ts);
        task.done = done.then(|| ts(BASE + 100));
        task.deleted = deleted;
        task
    }

    const DAY1: i64 = 86_400; // 1970-01-02, UTC
    const DAY2: i64 = 2 * 86_400;

    #[test]
    fn fold_adopts_a_newer_document_recur_rule_and_clear() {
        let mut merged = bound_task(1);
        let local = bound_task(1);
        let rule = recur_rule(7);
        let entry = TaskEntry {
            fields: [(
                "recur".to_owned(),
                fw(ModeledValue::Recur(Some(rule.clone())), BASE + 500),
            )]
            .into(),
            unmodeled: std::collections::BTreeMap::new(),
        };
        fold_task_app_data(
            &mut merged,
            &local,
            &entry,
            PendingTaskIntent::default(),
            false,
        );
        assert_eq!(merged.recur, Some(rule));
        assert_eq!(merged.clocks.recur, ts(BASE + 500));

        // A `null` write with a newer clock is the typed clear — an
        // ordinary write competing by the same rule.
        let local = merged.clone();
        let entry = TaskEntry {
            fields: [(
                "recur".to_owned(),
                fw(ModeledValue::Recur(None), BASE + 600),
            )]
            .into(),
            unmodeled: std::collections::BTreeMap::new(),
        };
        fold_task_app_data(
            &mut merged,
            &local,
            &entry,
            PendingTaskIntent::default(),
            false,
        );
        assert_eq!(merged.recur, None);
        assert_eq!(merged.clocks.recur, ts(BASE + 600));
    }

    #[test]
    fn fold_keeps_a_newer_local_recur_rule() {
        let mut local = bound_task(1);
        local.recur = Some(recur_rule(7));
        local.clocks.recur = ts(BASE + 600);
        let mut merged = local.clone();
        let entry = TaskEntry {
            fields: [(
                "recur".to_owned(),
                fw(ModeledValue::Recur(Some(recur_rule(8))), BASE + 500),
            )]
            .into(),
            unmodeled: std::collections::BTreeMap::new(),
        };
        fold_task_app_data(
            &mut merged,
            &local,
            &entry,
            PendingTaskIntent::default(),
            false,
        );
        assert_eq!(merged.recur, Some(recur_rule(7)));
        assert_eq!(merged.clocks.recur, ts(BASE + 600));
    }

    #[test]
    fn fold_guarded_recur_copies_local_value_and_clock() {
        let mut local = bound_task(1);
        local.recur = Some(recur_rule(7));
        local.clocks.recur = ts(BASE + 400);
        let mut merged = local.clone();
        let entry = TaskEntry {
            fields: [(
                "recur".to_owned(),
                fw(ModeledValue::Recur(Some(recur_rule(8))), BASE + 900),
            )]
            .into(),
            unmodeled: std::collections::BTreeMap::new(),
        };
        let intent = PendingTaskIntent {
            recur: true,
            ..PendingTaskIntent::default()
        };
        fold_task_app_data(&mut merged, &local, &entry, intent, false);
        assert_eq!(merged.recur, Some(recur_rule(7)));
        assert_eq!(merged.clocks.recur, ts(BASE + 400), "the clock copies too");
    }

    // ---- The tracker task kind fold (#492) ----------------------------

    fn kind_write(kind: Option<crate::entities::TaskKind>, clock_secs: i64) -> TaskEntry {
        TaskEntry {
            fields: [("kind".to_owned(), fw(ModeledValue::Kind(kind), clock_secs))].into(),
            unmodeled: std::collections::BTreeMap::new(),
        }
    }

    #[test]
    fn fold_adopts_newer_document_kind() {
        let mut merged = bound_task(1);
        let local = bound_task(1);
        let entry = kind_write(Some(crate::entities::TaskKind::Tracker), BASE + 500);
        fold_task_app_data(
            &mut merged,
            &local,
            &entry,
            PendingTaskIntent::default(),
            false,
        );
        assert_eq!(merged.kind, crate::entities::TaskKind::Tracker);
        assert_eq!(merged.clocks.kind, ts(BASE + 500));
    }

    #[test]
    fn fold_guard_protects_a_pending_kind_write() {
        let mut local = bound_task(1);
        local.kind = crate::entities::TaskKind::Tracker;
        local.clocks.kind = ts(BASE + 400);
        let mut merged = local.clone();
        // A newer document write the flush cycle never saw must not
        // clobber the queued kind edit.
        let entry = kind_write(Some(crate::entities::TaskKind::Standard), BASE + 900);
        let intent = PendingTaskIntent {
            kind: true,
            ..PendingTaskIntent::default()
        };
        fold_task_app_data(&mut merged, &local, &entry, intent, false);
        assert_eq!(merged.kind, crate::entities::TaskKind::Tracker);
        assert_eq!(merged.clocks.kind, ts(BASE + 400), "the clock copies too");
    }

    #[test]
    fn older_document_kind_loses_the_clock_race() {
        let mut local = bound_task(1);
        local.kind = crate::entities::TaskKind::Tracker;
        local.clocks.kind = ts(BASE + 600);
        let mut merged = local.clone();
        let entry = kind_write(Some(crate::entities::TaskKind::Standard), BASE + 500);
        fold_task_app_data(
            &mut merged,
            &local,
            &entry,
            PendingTaskIntent::default(),
            false,
        );
        assert_eq!(merged.kind, crate::entities::TaskKind::Tracker);
        assert_eq!(merged.clocks.kind, ts(BASE + 600));
    }

    #[test]
    fn a_pre_kind_document_folds_as_standard() {
        // A document without the `kind` key never writes the field:
        // absence is not deletion, and a local tracker keeps its kind.
        let mut local = bound_task(1);
        local.kind = crate::entities::TaskKind::Tracker;
        local.clocks.kind = ts(BASE + 100);
        let mut merged = local.clone();
        let entry = TaskEntry {
            fields: [(
                "effort".to_owned(),
                fw(
                    ModeledValue::Effort(Some(crate::entities::Effort::new(1))),
                    BASE + 900,
                ),
            )]
            .into(),
            unmodeled: std::collections::BTreeMap::new(),
        };
        fold_task_app_data(
            &mut merged,
            &local,
            &entry,
            PendingTaskIntent::default(),
            false,
        );
        assert_eq!(merged.kind, crate::entities::TaskKind::Tracker);
        assert_eq!(merged.clocks.kind, ts(BASE + 100));
    }

    #[test]
    fn fold_recur_absence_never_resurrects_a_locally_cleared_rule() {
        // A truncated view (the recur key missing) writes nothing: a
        // locally cleared rule stays cleared.
        let mut local = bound_task(1);
        local.recur = Some(recur_rule(7));
        local.clocks.recur = ts(BASE + 100);
        let mut merged = local.clone();
        let entry = TaskEntry {
            fields: [(
                "effort".to_owned(),
                fw(
                    ModeledValue::Effort(Some(crate::entities::Effort::new(1))),
                    BASE + 900,
                ),
            )]
            .into(),
            unmodeled: std::collections::BTreeMap::new(),
        };
        fold_task_app_data(
            &mut merged,
            &local,
            &entry,
            PendingTaskIntent::default(),
            false,
        );
        assert_eq!(merged.recur, Some(recur_rule(7)));
        assert_eq!(merged.clocks.recur, ts(BASE + 100));
    }

    #[test]
    fn series_twins_same_series_same_date_collapse_older_id_survives() {
        let tasks = BTreeMap::from([
            (
                TaskId::from(uuid::Uuid::from_u128(10)),
                twin(10, 1, Some(DAY1), false, false),
            ),
            (
                TaskId::from(uuid::Uuid::from_u128(5)),
                twin(5, 1, Some(DAY1), false, false),
            ),
        ]);
        let verdicts = detect_series_twins(&tasks, day_utc());
        assert_eq!(
            verdicts,
            vec![SeriesTwinCollapse {
                survivor: TaskId::from(uuid::Uuid::from_u128(5)),
                doomed: vec![TaskId::from(uuid::Uuid::from_u128(10))],
            }]
        );
    }

    #[test]
    fn series_twin_near_misses_never_trigger() {
        let id = |n: u128| TaskId::from(uuid::Uuid::from_u128(n));
        // Same series, different dates (the reopen-while-successor-lives
        // shape): no verdict.
        let tasks = BTreeMap::from([
            (id(1), twin(1, 1, Some(DAY1), false, false)),
            (id(2), twin(2, 1, Some(DAY2), false, false)),
        ]);
        assert_eq!(detect_series_twins(&tasks, day_utc()), Vec::new());
        // Same date, different series: no verdict.
        let tasks = BTreeMap::from([
            (id(1), twin(1, 1, Some(DAY1), false, false)),
            (id(2), twin(2, 2, Some(DAY1), false, false)),
        ]);
        assert_eq!(detect_series_twins(&tasks, day_utc()), Vec::new());
        // One done member: no verdict.
        let tasks = BTreeMap::from([
            (id(1), twin(1, 1, Some(DAY1), false, false)),
            (id(2), twin(2, 1, Some(DAY1), true, false)),
        ]);
        assert_eq!(detect_series_twins(&tasks, day_utc()), Vec::new());
        // One tombstoned member: no verdict.
        let tasks = BTreeMap::from([
            (id(1), twin(1, 1, Some(DAY1), false, false)),
            (id(2), twin(2, 1, Some(DAY1), false, true)),
        ]);
        assert_eq!(detect_series_twins(&tasks, day_utc()), Vec::new());
        // Both dateless (unkeyed): no verdict.
        let tasks = BTreeMap::from([
            (id(1), twin(1, 1, None, false, false)),
            (id(2), twin(2, 1, None, false, false)),
        ]);
        assert_eq!(detect_series_twins(&tasks, day_utc()), Vec::new());
        // A plain non-recur task with the same title-ish shape: never.
        let mut plain = twin(3, 1, Some(DAY1), false, false);
        plain.recur = None;
        let tasks = BTreeMap::from([
            (id(1), twin(1, 1, Some(DAY1), false, false)),
            (id(3), plain),
        ]);
        assert_eq!(detect_series_twins(&tasks, day_utc()), Vec::new());
    }

    /// A duedate-only twin shares the key through the roll's exact
    /// derivation (scheduled-else-duedate) — a mutant reading only
    /// `scheduled` fails here.
    #[test]
    fn series_twin_key_reads_duedate_when_scheduled_is_absent() {
        let id = |n: u128| TaskId::from(uuid::Uuid::from_u128(n));
        let mut a = twin(1, 1, None, false, false);
        let mut b = twin(2, 1, None, false, false);
        a.duedate = Some(ts(DAY1));
        b.duedate = Some(ts(DAY1));
        let tasks = BTreeMap::from([(id(1), a), (id(2), b)]);
        assert_eq!(detect_series_twins(&tasks, day_utc()).len(), 1);
    }

    proptest! {
        #![proptest_config(crate::test_support::proptest_config(256))]

        /// Property 7, no-twin half: whenever no two open live recur
        /// tasks share `(series, date)`, the predicate returns nothing —
        /// for arbitrary mixes of done, tombstoned, dateless, and
        /// non-recur rows. Dates are unique per row by construction, so
        /// no group can reach size 2 whatever the series ids do.
        #[test]
        fn detect_series_twins_is_a_noop_without_a_twin(
            rules in proptest::collection::vec(crate::test_support::recur_rule_strategy(), 1..5),
            times_of_day in proptest::collection::vec(0_u32..86_400, 1..5),
            flags in proptest::collection::vec((proptest::bool::ANY, proptest::bool::ANY), 1..5),
        ) {
            let tasks: BTreeMap<TaskId, Task> = rules
                .into_iter()
                .zip(times_of_day)
                .zip(flags)
                .enumerate()
                .map(|(index, ((rule, seconds), (done, deleted)))| {
                    let date = chrono::NaiveDate::from_ymd_opt(2026, 1, 1)
                        .unwrap()
                        .checked_add_signed(
                            chrono::TimeDelta::try_days(i64::try_from(index).unwrap()).unwrap(),
                        )
                        .unwrap();
                    let instant = day_utc().instant(
                        date,
                        chrono::NaiveTime::MIN
                            + chrono::TimeDelta::try_seconds(i64::from(seconds)).unwrap(),
                    );
                    let mut task = crate::merge_testutil::bound_task(0);
                    task.id =
                        TaskId::from(uuid::Uuid::from_u128(u128::try_from(index).unwrap() + 1));
                    task.remote = None;
                    task.recur = Some(rule);
                    task.scheduled = Some(instant);
                    task.done = done.then(|| ts(BASE));
                    task.deleted = deleted;
                    (task.id, task)
                })
                .collect();
            prop_assert_eq!(detect_series_twins(&tasks, day_utc()), Vec::new());
        }

        /// Property 7, permutation half: twin groups of arbitrary size,
        /// shuffled in the input map — the verdict set is identical
        /// every shuffle; the survivor is the minimum id, the doomed
        /// list the rest ascending.
        #[test]
        fn series_twin_survivorship_is_permutation_invariant(
            group_seeds in proptest::collection::vec(any::<u128>(), 1..4),
            sizes in proptest::collection::vec(2_u32..5_u32, 1..4),
            shuffle in proptest::collection::vec(any::<u64>(), 24),
        ) {
            let date = chrono::NaiveDate::from_ymd_opt(2026, 5, 4).unwrap();
            let instant = day_utc().instant(date, chrono::NaiveTime::MIN);
            let mut members: Vec<Task> = Vec::new();
            let mut id_seed: u128 = 1;
            for (group, size) in group_seeds.into_iter().zip(sizes) {
                for _ in 0..size {
                    let mut task = twin(id_seed, group, Some(DAY1), false, false);
                    task.scheduled = Some(instant);
                    members.push(task);
                    id_seed += 1;
                }
            }
            // Deterministic shuffle: stable sort by the generated keys.
            let mut order: Vec<usize> = (0..members.len()).collect();
            order.sort_by_key(|&i| shuffle[i % shuffle.len()]);
            let shuffled: BTreeMap<TaskId, Task> =
                order.iter().map(|&i| (members[i].id, members[i].clone())).collect();
            let verdicts = detect_series_twins(&shuffled, day_utc());
            let sorted: BTreeMap<TaskId, Task> =
                members.iter().map(|t| (t.id, t.clone())).collect();
            prop_assert_eq!(&verdicts, &detect_series_twins(&sorted, day_utc()));
            for verdict in &verdicts {
                prop_assert!(verdict.doomed.windows(2).all(|w| w[0] < w[1]));
                prop_assert!(verdict.survivor < verdict.doomed[0]);
            }
        }
    }

    #[test]
    fn series_survivor_merge_keeps_identity_and_binding_and_lwws_fields() {
        let mut survivor = twin(1, 1, Some(DAY1), false, false);
        survivor.remote = Some(crate::merge_testutil::card_ref(1, 50));
        survivor.remote_seen = Some(ts(BASE));
        survivor.remote_baseline = Some(crate::entities::RemoteTaskBaseline::of(
            &crate::merge_testutil::remote_task(1, 50, BASE),
        ));
        survivor.effort = Some(crate::entities::Effort::new(3));
        survivor.clocks.effort = ts(BASE + 600); // survivor's newer effort wins
        let mut doomed = twin(2, 1, Some(DAY1), false, false);
        doomed.remote = Some(crate::merge_testutil::card_ref(1, 51));
        doomed.title = "doomed's newer title".to_owned();
        doomed.clocks.title = ts(BASE + 500); // doomed's newer title wins
        doomed.label_memberships.insert(
            crate::ids::LabelId::from(uuid::Uuid::from_u128(9)),
            crate::entities::MembershipState::Added { at: ts(BASE + 500) },
        );

        let merged = series_survivor_merge(&survivor, &doomed);
        assert_eq!(merged.id, survivor.id);
        assert_eq!(
            merged.remote, survivor.remote,
            "the survivor's card persists"
        );
        assert_eq!(merged.remote_seen, survivor.remote_seen);
        assert_eq!(merged.remote_baseline, survivor.remote_baseline);
        assert_eq!(merged.title, doomed.title);
        assert_eq!(merged.clocks.title, ts(BASE + 500));
        assert_eq!(merged.effort, Some(crate::entities::Effort::new(3)));
        assert_eq!(merged.clocks.effort, ts(BASE + 600));
        assert!(
            matches!(
                merged
                    .label_memberships
                    .get(&crate::ids::LabelId::from(uuid::Uuid::from_u128(9))),
                Some(crate::entities::MembershipState::Added { .. })
            ),
            "the label membership OR-folds onto the survivor"
        );
    }

    #[test]
    fn absorb_keeps_the_undelete_absorbed_even_when_strictly_newer() {
        // The series-twin survivor merge keeps the duplicate-collapse
        // rule on the deleted leg (the Absorb pin at the collapse
        // caller): the doomed twin's strictly newer live row must not
        // resurrect the tombstoned survivor — an absorbed duplicate's
        // undelete is not a liveness fact.
        let survivor = twin(1, 1, Some(DAY1), false, true);
        let mut doomed = twin(2, 1, Some(DAY1), false, false);
        doomed.clocks.deleted = ts(BASE + 500);

        let merged = series_survivor_merge(&survivor, &doomed);
        assert!(
            merged.deleted,
            "an absorbed twin's undelete never resurrects the survivor"
        );
        assert_eq!(merged.clocks.deleted, ts(BASE + 500));
    }
}

#[cfg(test)]
mod habit_fold_tests {
    use super::*;
    use crate::appdata::HabitRecord;
    use crate::habit::{
        Habit, HabitClocks, HabitLogKey, HabitState, HabitTarget, NonZeroCount, WindowStart,
    };
    use crate::ids::{BoardId, HabitId};
    use crate::merge_testutil::BASE;
    use chrono::TimeZone;
    use proptest::prelude::*;

    fn ts(secs: i64) -> chrono::DateTime<chrono::Utc> {
        chrono::Utc.timestamp_opt(secs, 0).unwrap()
    }

    fn habit(raw: u128, board: u128, stamp: i64, deleted: bool) -> Habit {
        Habit {
            id: HabitId::from(uuid::Uuid::from_u128(raw)),
            board: BoardId::from(uuid::Uuid::from_u128(board)),
            title: format!("habit {raw}"),
            description: String::new(),
            target: HabitTarget::PerDay(NonZeroCount::new(3).unwrap()),
            order: 0,
            anchor_time: None,
            anchor_day: None,
            scheduled_days: None,
            reminder: None,
            clocks: HabitClocks::all(ts(stamp)),
            continued_from: None,
            deleted,
            by: None,

            paused_until: None,
            pause_span: None,
        }
    }

    fn live_row(stamp: i64, title: &str) -> HabitRecord {
        HabitRecord::Live {
            title: title.to_owned(),
            description: String::new(),
            pause_span: None,
            target: HabitTarget::PerDay(NonZeroCount::new(3).unwrap()),
            order: 1,
            anchor_time: None,
            anchor_day: None,
            scheduled_days: None,
            reminder: None,
            clocks: HabitClocks::all(ts(stamp)),
            continued_from: None,
            by: None,

            paused_until: None,
        }
    }

    fn key(habit_raw: u128, d: chrono::NaiveDate) -> HabitLogKey {
        HabitLogKey {
            habit: HabitId::from(uuid::Uuid::from_u128(habit_raw)),
            window: WindowStart::of_period(crate::habit::PeriodKind::Day, d),
        }
    }

    fn date(y: i32, m: u32, d: u32) -> chrono::NaiveDate {
        chrono::NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    // ---- chunk 3 (#1766): the board-leg duel + the Moved application ----

    fn board(raw: u128) -> BoardId {
        BoardId::from(uuid::Uuid::from_u128(raw))
    }

    /// Content clocks all at `content`, the placement slot at
    /// `board_stamp` — the two legs a fold duel reads independently.
    fn clocks_with_board(content: i64, board_stamp: i64) -> HabitClocks {
        let mut clocks = HabitClocks::all(ts(content));
        clocks.board = ts(board_stamp);
        clocks
    }

    fn live_row_with(
        content: i64,
        board_stamp: i64,
        title: &str,
        by: Option<crate::ids::AuthorId>,
    ) -> HabitRecord {
        HabitRecord::Live {
            title: title.to_owned(),
            description: String::new(),
            target: HabitTarget::PerDay(NonZeroCount::new(3).unwrap()),
            order: 1,
            anchor_time: None,
            anchor_day: None,
            scheduled_days: None,
            reminder: None,
            clocks: clocks_with_board(content, board_stamp),
            continued_from: None,
            pause_span: None,
            by,
            paused_until: None,
        }
    }

    fn moved_row(to: u128, stamp: i64, by: Option<crate::ids::AuthorId>) -> HabitRecord {
        HabitRecord::Moved {
            to: board(to),
            clock: ts(stamp),
            by,
        }
    }

    fn state_with(local: &Habit) -> HabitState {
        HabitState {
            habits: [(local.id, local.clone())].into_iter().collect(),
            time_log: std::collections::BTreeMap::default(),
            events: std::collections::BTreeMap::default(),
        }
    }

    /// D5.1's won arm: the whole row won AND the board leg won — board,
    /// stamp, and author adopt together.
    #[test]
    fn fold_adopts_board_when_row_board_clock_wins() {
        let local = habit(1, 800, 100, false);
        let mut state = state_with(&local);
        let rows = [(
            local.id.as_uuid().to_string(),
            live_row_with(300, 300, "moved content", Some(author(0xA))),
        )]
        .into_iter()
        .collect();
        let changes = fold_habits(&mut state, &rows, board(900));
        let adopted = &state.habits[&local.id];
        assert_eq!(
            adopted.board,
            board(900),
            "the section's board claim adopts"
        );
        assert_eq!(
            adopted.clocks.board,
            ts(300),
            "the row's placement stamp rides"
        );
        assert_eq!(adopted.by, Some(author(0xA)), "the placement author adopts");
        assert_eq!(adopted.title, "moved content", "the content leg adopts");
        assert_eq!(changes.upserts.len(), 1);
    }

    /// §0b property (a): the row wins the whole-row duel with an epoch
    /// board stamp — the pre-clone stamp survives the wholesale clone's
    /// restore, and the section's board is never claimed.
    #[test]
    fn fold_epoch_board_stamp_never_adopted_over_real_stamp() {
        let mut local = habit(1, 800, 100, false);
        local.clocks.board = ts(300); // a real stamp newer than the content
        let mut state = state_with(&local);
        let rows = [(
            local.id.as_uuid().to_string(),
            live_row_with(200, 0, "newer content", None), // epoch board stamp
        )]
        .into_iter()
        .collect();
        let changes = fold_habits(&mut state, &rows, board(900));
        let adopted = &state.habits[&local.id];
        assert_eq!(adopted.title, "newer content", "the content duel is won");
        assert_eq!(
            adopted.board, local.board,
            "an epoch stamp never claims the section's board"
        );
        assert_eq!(
            adopted.clocks.board,
            ts(300),
            "the clone's epoch stamp never clobbers the real one"
        );
        assert_eq!(changes.upserts.len(), 1);
    }

    /// The lost-arm duel (W-3, the convergence load-bearer): newer
    /// local content wins the whole-row duel, an epoch local stamp
    /// loses to the row's real placement stamp — the habit re-homes
    /// with the unified triple and re-emits WITHOUT adopting the row's
    /// content. Removing the lost-arm duel fails this test.
    #[test]
    fn fold_board_leg_adopts_when_whole_row_loses() {
        let mut local = habit(1, 800, 500, false);
        local.clocks.board = chrono::DateTime::<chrono::Utc>::UNIX_EPOCH;
        let title = local.title.clone();
        let mut state = state_with(&local);
        let rows = [(
            local.id.as_uuid().to_string(),
            live_row_with(200, 300, "older content", Some(author(0xA))),
        )]
        .into_iter()
        .collect();
        let changes = fold_habits(&mut state, &rows, board(900));
        let adopted = &state.habits[&local.id];
        assert_eq!(adopted.title, title, "the older content never adopts");
        assert_eq!(adopted.clocks.title, ts(500), "content clocks stand");
        assert_eq!(
            adopted.board,
            board(900),
            "the strictly newer placement re-homes through the lost arm"
        );
        assert_eq!(adopted.clocks.board, ts(300), "the placement stamp adopts");
        assert_eq!(adopted.by, Some(author(0xA)), "the placement author adopts");
        assert_eq!(changes.upserts.len(), 1, "a re-home must re-emit");
    }

    /// The strict duel: an equal `(clock, by)` tuple never adopts — in
    /// BOTH arms (a tie-flip would silently resurrect old boards).
    #[test]
    fn fold_equal_board_stamp_is_noop() {
        // Won arm: the content leg adopted, the tied board leg kept
        // local's board claim.
        let mut local = habit(1, 800, 100, false);
        local.clocks.board = ts(300);
        local.by = Some(author(0xA));
        let mut state = state_with(&local);
        let rows = [(
            local.id.as_uuid().to_string(),
            live_row_with(200, 300, "newer content", Some(author(0xA))),
        )]
        .into_iter()
        .collect();
        let changes = fold_habits(&mut state, &rows, board(900));
        assert_eq!(
            state.habits[&local.id].board,
            board(800),
            "a tied stamp keeps local's board"
        );
        assert_eq!(state.habits[&local.id].clocks.board, ts(300));
        assert_eq!(changes.upserts.len(), 1, "the content leg adopted");

        // Lost arm: equal tuple on both legs — nothing changes.
        let mut other = habit(2, 800, 500, false);
        other.clocks.board = ts(300);
        other.by = Some(author(0xA));
        let mut state2 = state_with(&other);
        let rows2 = [(
            other.id.as_uuid().to_string(),
            live_row_with(200, 300, "older content", Some(author(0xA))),
        )]
        .into_iter()
        .collect();
        let changes2 = fold_habits(&mut state2, &rows2, board(900));
        assert_is_empty(changes2.upserts);
        assert_eq!(state2.habits[&other.id].board, board(800));
    }

    /// D5.1's pinned migration-safety property: all-epoch fixtures
    /// fold to exactly the pre-chunk-3 outcomes — the epoch stamp is
    /// inert in both duels (an epoch tie never claims a board, never
    /// re-homes).
    #[test]
    fn fold_epoch_board_stamps_are_inert() {
        // Won arm with both stamps at the epoch: content adopts, the
        // board tie keeps local — byte-identical to the pre-chunk-3
        // fold for every observable field but the untouched board.
        let mut local = habit(1, 800, 100, false);
        local.clocks.board = chrono::DateTime::<chrono::Utc>::UNIX_EPOCH;
        let mut state = state_with(&local);
        let rows = [(
            local.id.as_uuid().to_string(),
            live_row_with(200, 0, "newer content", None),
        )]
        .into_iter()
        .collect();
        let changes = fold_habits(&mut state, &rows, board(900));
        let adopted = &state.habits[&local.id];
        assert_eq!(adopted.board, board(800));
        assert_eq!(
            adopted.clocks.board,
            chrono::DateTime::<chrono::Utc>::UNIX_EPOCH
        );
        assert_eq!(adopted.title, "newer content");
        assert_eq!(changes.upserts.len(), 1);

        // Lost arm with both stamps at the epoch: a full no-op.
        let mut other = habit(2, 800, 500, false);
        other.clocks.board = chrono::DateTime::<chrono::Utc>::UNIX_EPOCH;
        let mut state2 = state_with(&other);
        let rows2 = [(
            other.id.as_uuid().to_string(),
            live_row_with(200, 0, "older content", None),
        )]
        .into_iter()
        .collect();
        let changes2 = fold_habits(&mut state2, &rows2, board(900));
        assert_is_empty(changes2.upserts);
        assert_eq!(state2.habits[&other.id].board, board(800));
    }

    /// D5.2: a `Moved` row strictly newer than the local placement
    /// stamp re-homes a live habit — board, stamp, author — and pushes
    /// the upsert (the re-emission that re-homes the row into the
    /// target board's section on this device).
    #[test]
    fn fold_moved_row_rehomes_live_habit_and_reemits() {
        let local = habit(1, 800, 100, false);
        let mut state = state_with(&local);
        let rows = [(
            local.id.as_uuid().to_string(),
            moved_row(900, 300, Some(author(0xA))),
        )]
        .into_iter()
        .collect();
        let changes = fold_habits(&mut state, &rows, board(800));
        let adopted = &state.habits[&local.id];
        assert_eq!(adopted.board, board(900));
        assert_eq!(adopted.clocks.board, ts(300));
        assert_eq!(adopted.by, Some(author(0xA)));
        assert!(adopted.is_live());
        assert_eq!(changes.upserts.len(), 1);
    }

    /// D-H6's symmetry: a `Moved` row for a habit the device does not
    /// hold imports nothing (no orphan materialization).
    #[test]
    fn fold_moved_row_for_unknown_habit_imports_nothing() {
        let mut state = HabitState::default();
        let rows = [(
            uuid::Uuid::from_u128(0xF1).to_string(),
            moved_row(900, 300, Some(author(0xA))),
        )]
        .into_iter()
        .collect();
        let changes = fold_habits(&mut state, &rows, board(800));
        assert_is_empty(changes.upserts);
        assert!(state.habits.is_empty(), "no orphan materialization");
    }

    /// The liveness gate: delete dominates a concurrent move — a
    /// tombstoned local ignores the row entirely.
    #[test]
    fn fold_moved_row_for_tombstoned_habit_imports_nothing() {
        let local = habit(1, 800, 100, true);
        let mut state = state_with(&local);
        let rows = [(
            local.id.as_uuid().to_string(),
            moved_row(900, 300, Some(author(0xA))),
        )]
        .into_iter()
        .collect();
        let changes = fold_habits(&mut state, &rows, board(800));
        assert_is_empty(changes.upserts);
        assert!(state.habits[&local.id].deleted);
        assert_eq!(state.habits[&local.id].board, board(800));
    }

    /// A peer's re-derived `Moved` arriving after local adoption —
    /// equal or older stamp — is a no-op; the tied leg is also the
    /// mover's own `Moved` self-fold.
    #[test]
    fn fold_moved_row_older_than_local_board_stamp_is_noop() {
        let mut local = habit(1, 900, 100, false);
        local.clocks.board = ts(300);
        local.by = Some(author(0xA));
        let mut state = state_with(&local);
        let older = [(
            local.id.as_uuid().to_string(),
            moved_row(900, 200, Some(author(0xA))),
        )]
        .into_iter()
        .collect();
        let changes = fold_habits(&mut state, &older, board(900));
        assert!(changes.upserts.is_empty(), "an older stamp is a no-op");
        let tied = [(
            local.id.as_uuid().to_string(),
            moved_row(900, 300, Some(author(0xA))),
        )]
        .into_iter()
        .collect();
        let changes = fold_habits(&mut state, &tied, board(900));
        assert!(
            changes.upserts.is_empty(),
            "a tie keeps local (the self-fold)"
        );
        assert_eq!(state.habits[&local.id].board, board(900));
        assert_eq!(state.habits[&local.id].clocks.board, ts(300));
    }

    /// W-4's no-validation law: the fold has no boards table in reach,
    /// and a locally absent/unknown target board adopts anyway — the
    /// sender's planner validated at command time; refusing would
    /// strand the habit on exactly the devices whose target row is
    /// stale.
    #[test]
    fn fold_moved_to_locally_dead_board_adopts_unconditionally() {
        let local = habit(1, 800, 100, false);
        let mut state = state_with(&local);
        let rows = [(local.id.as_uuid().to_string(), moved_row(0xDEAD, 300, None))]
            .into_iter()
            .collect();
        let changes = fold_habits(&mut state, &rows, board(800));
        assert_eq!(
            state.habits[&local.id].board,
            board(0xDEAD),
            "the adoption never validates the target"
        );
        assert_eq!(changes.upserts.len(), 1);
    }

    /// §0b property (b): the re-emission section choice follows
    /// `local.board` AFTER the fold pass — the flush's `habits_for`
    /// reads the post-fold board, so the moved habit re-emits under the
    /// target board, never the source.
    #[test]
    fn reemission_section_follows_post_fold_board() {
        let local = habit(1, 800, 100, false);
        let mut state = state_with(&local);
        let rows = [(local.id.as_uuid().to_string(), moved_row(900, 300, None))]
            .into_iter()
            .collect();
        fold_habits(&mut state, &rows, board(800));
        let key = local.id.as_uuid().to_string();
        let source = crate::appdata::habits_for(&state.habits, board(800), None);
        let target = crate::appdata::habits_for(&state.habits, board(900), None);
        assert!(!source.contains_key(&key), "the source section excludes it");
        assert!(
            matches!(target.get(&key), Some(HabitRecord::Live { .. })),
            "the target section re-emits it as a live row"
        );
    }

    // ---- chunk 3 convergence walks (§0b orderings) ----------------------

    /// The shared pre-partition author: the habit synced before the
    /// devices split, so both hold the same `by` — the precondition
    /// that makes the converged author leg well-defined under the
    /// duel law (the walk's wire facts all carry it).
    const SHARED_AUTHOR: u128 = 0xA;
    const B1: u128 = 0xB1;
    const B2: u128 = 0xB2;

    /// The pre-partition habit, identical on both devices.
    fn seeded(raw: u128, title: &str) -> Habit {
        let mut seeded = habit(raw, B1, 100, false);
        seeded.title = title.to_owned();
        seeded.by = Some(author(SHARED_AUTHOR));
        seeded
    }

    /// The planner's move leg (D2.2): board flips, board + order
    /// stamps, appended order.
    fn apply_move(habit: &mut Habit, to: BoardId, stamp: i64, order: i64) {
        habit.board = to;
        habit.clocks.board = ts(stamp);
        habit.order = order;
        habit.clocks.order = ts(stamp);
    }

    fn apply_title_edit(habit: &mut Habit, title: &str, stamp: i64) {
        habit.title = title.to_owned();
        habit.clocks.title = ts(stamp);
    }

    /// The emitter facts for one device: for each board, the section
    /// rows its state emits — `habits_for` plus the derived `Moved`
    /// rows (the base gate is not under test here; every key counts as
    /// resident, the at-least-once re-emission posture).
    fn sections_of(
        state: &HabitState,
    ) -> std::collections::BTreeMap<u128, std::collections::BTreeMap<String, HabitRecord>> {
        let resident: std::collections::BTreeSet<String> = state
            .habits
            .keys()
            .map(|id| id.as_uuid().to_string())
            .collect();
        [B1, B2]
            .into_iter()
            .map(|raw| {
                let board = board(raw);
                let mut rows = crate::appdata::habits_for(&state.habits, board, None);
                rows.extend(crate::appdata::moved_habit_records_for(
                    &state.habits,
                    board,
                    &resident,
                    None,
                ));
                (raw, rows)
            })
            .collect()
    }

    /// One device folds the other's two sections in `first`-first order.
    fn fold_other(state: &mut HabitState, other: &HabitState, first: u128) {
        let sections = sections_of(other);
        for raw in [first, if first == B1 { B2 } else { B1 }] {
            fold_habits(state, &sections[&raw], board(raw));
        }
    }

    fn assert_converged(a: &Habit, b: &Habit) {
        assert_eq!(a.board, b.board, "board converges");
        assert_eq!(a.title, b.title, "title converges");
        assert_eq!(a.order, b.order, "order converges (the whole-row winner's)");
        assert_eq!(
            a.clocks.board, b.clocks.board,
            "the placement stamp converges"
        );
        assert_eq!(a.deleted, b.deleted, "liveness converges");
        assert_eq!(a.by, b.by, "the author leg converges");
    }

    /// §0b ordering 1, the walk's step-1-consistent relation (`mB >
    /// mA`): A moves H to B2 at mA; B edits the title at mB; each
    /// folds the other's B1 section first. Both devices end on B2 with
    /// the placement stamp mA, B's title, order equality across
    /// devices (the delivered whole-row outcome — NOT the walk's "A's
    /// appended order" line, the §3/Q-1 deviation), and the re-emission
    /// section choice follows the post-fold board.
    #[test]
    fn convergence_a_moves_b_edits_title_b1_first() {
        let move_stamp = 1_000;
        let edit_stamp = 2_000;
        let mut a = seeded(1, "h");
        apply_move(&mut a, board(B2), move_stamp, 77);
        let mut b = seeded(1, "h");
        apply_title_edit(&mut b, "renamed by b", edit_stamp);
        b.clocks.board = chrono::DateTime::<chrono::Utc>::UNIX_EPOCH;

        let mut a_state = state_with(&a);
        let mut b_state = state_with(&b);
        // Ordering 1: the other's B1 section first.
        fold_other(&mut a_state, &b_state, B1);
        fold_other(&mut b_state, &a_state, B1);

        let id = a.id;
        assert_converged(&a_state.habits[&id], &b_state.habits[&id]);
        assert_eq!(a_state.habits[&id].board, board(B2));
        assert_eq!(a_state.habits[&id].clocks.board, ts(move_stamp));
        assert_eq!(
            a_state.habits[&id].title, "renamed by b",
            "B's title propagates"
        );

        // The re-emission section choice follows the post-fold board:
        // the source section carries only the derived move fact (W-5's
        // derivation), no content re-emit; the live row emits under the
        // target board.
        let key = id.as_uuid().to_string();
        let a_sections = sections_of(&a_state);
        assert!(
            !a_sections[&B1]
                .values()
                .any(|row| matches!(row, HabitRecord::Live { .. })),
            "the source section never re-emits content"
        );
        let Some(HabitRecord::Moved { to, .. }) = a_sections[&B1].get(&key) else {
            panic!("the source section carries the derived move fact");
        };
        assert_eq!(*to, board(B2), "the fact names the target board");
        assert!(
            matches!(a_sections[&B2].get(&key), Some(HabitRecord::Live { .. })),
            "the target section re-emits the live row"
        );
    }

    /// §0b ordering 2: B folds the target section first and re-homes
    /// through the **lost-arm** leg duel (its newer content wins the
    /// whole-row duel); the later `Moved` is a no-op. The intermediate
    /// assertion is the specified behaviour of that fold pass —
    /// without the lost-arm duel B would still sit on B1 there.
    #[test]
    fn convergence_b2_section_first() {
        let move_stamp = 1_000;
        let edit_stamp = 2_000;
        let mut a = seeded(1, "h");
        apply_move(&mut a, board(B2), move_stamp, 77);
        let mut b = seeded(1, "h");
        apply_title_edit(&mut b, "renamed by b", edit_stamp);
        b.clocks.board = chrono::DateTime::<chrono::Utc>::UNIX_EPOCH;

        let mut a_state = state_with(&a);
        let mut b_state = state_with(&b);
        let id = a.id;

        // B folds A's B2 (target) section first: the whole-row duel is
        // lost (mA < mB) but the placement leg wins.
        let a_sections = sections_of(&a_state);
        fold_habits(&mut b_state, &a_sections[&B2], board(B2));
        assert_eq!(
            b_state.habits[&id].board,
            board(B2),
            "the lost-arm leg duel re-homes"
        );
        assert_eq!(b_state.habits[&id].clocks.board, ts(move_stamp));
        assert_eq!(
            b_state.habits[&id].title, "renamed by b",
            "the content leg stays local's newer edit"
        );

        // The `Moved` arrives later: already adopted — a no-op.
        let before = b_state.habits[&id].clone();
        fold_habits(&mut b_state, &a_sections[&B1], board(B1));
        assert_eq!(b_state.habits[&id], before);

        // A's exchange completes the walk; the end state converges.
        fold_other(&mut a_state, &b_state, B1);
        assert_converged(&a_state.habits[&id], &b_state.habits[&id]);
    }

    /// §0b ordering 3: a fresh device folds B1 fully, then B2 — the
    /// transient wrong-board adoption (B1's stale row) resolves within
    /// one pass of the two folds.
    #[test]
    fn convergence_fresh_device_b1_then_b2() {
        let move_stamp = 1_000;
        let edit_stamp = 2_000;
        let mut a = seeded(1, "h");
        apply_move(&mut a, board(B2), move_stamp, 77);
        let mut b = seeded(1, "h");
        apply_title_edit(&mut b, "renamed by b", edit_stamp);
        b.clocks.board = chrono::DateTime::<chrono::Utc>::UNIX_EPOCH;

        let mut fresh = HabitState::default();
        let a_sections = sections_of(&state_with(&a));
        let b_sections = sections_of(&state_with(&b));
        // B1 fully (both peers' B1 facts — the stale row wins B1's
        // union: mB > mA; the Moved rides the same pass), then B2.
        fold_habits(&mut fresh, &b_sections[&B1], board(B1));
        assert_eq!(
            fresh.habits[&a.id].board,
            board(B1),
            "the transient adoption"
        );
        fold_habits(&mut fresh, &a_sections[&B1], board(B1));
        fold_habits(&mut fresh, &a_sections[&B2], board(B2));
        let adopted = &fresh.habits[&a.id];
        assert_eq!(adopted.board, board(B2), "the transient resolves in-pass");
        assert_eq!(adopted.clocks.board, ts(move_stamp));
        assert_eq!(adopted.title, "renamed by b", "B's title survives the pass");
        assert_eq!(adopted.by, Some(author(SHARED_AUTHOR)));

        // The reference devices still converge to the same end state.
        let mut a_state = state_with(&a);
        let mut b_state = state_with(&b);
        fold_other(&mut a_state, &b_state, B1);
        fold_other(&mut b_state, &a_state, B1);
        assert_converged(&fresh.habits[&a.id], &a_state.habits[&a.id]);
        assert_converged(&fresh.habits[&a.id], &b_state.habits[&a.id]);
    }

    /// The `mB < mA` relation pins the documented whole-row
    /// granularity family explicitly: B's older title edit is clobbered
    /// by A's wholesale row while A's appended order survives — the
    /// same loss class a newer reorder inflicts on a concurrent title
    /// edit today (the §3/Q-1 delivered law, not a new class).
    #[test]
    fn convergence_title_edit_older_than_move_loses_content_leg() {
        let edit_stamp = 1_000;
        let move_stamp = 2_000;
        let mut a = seeded(1, "h");
        apply_move(&mut a, board(B2), move_stamp, 77);
        let mut b = seeded(1, "h");
        apply_title_edit(&mut b, "older rename", edit_stamp);
        b.clocks.board = chrono::DateTime::<chrono::Utc>::UNIX_EPOCH;

        let mut a_state = state_with(&a);
        let mut b_state = state_with(&b);
        fold_other(&mut a_state, &b_state, B1);
        fold_other(&mut b_state, &a_state, B1);

        let id = a.id;
        assert_converged(&a_state.habits[&id], &b_state.habits[&id]);
        assert_eq!(a_state.habits[&id].board, board(B2));
        assert_eq!(a_state.habits[&id].clocks.board, ts(move_stamp));
        assert_eq!(
            a_state.habits[&id].title, "h",
            "the older rename is clobbered by the wholesale row (the family)"
        );
        assert_eq!(a_state.habits[&id].order, 77, "the appended order survives");
    }

    /// One device's op sequence: 1–3 ops with strictly increasing
    /// per-device stamps on the given parity (cross-device clock ties
    /// excluded by construction — see the property's doc), each op a
    /// move or a title edit applied to every habit the device holds.
    fn op_seq(parity: i64) -> impl Strategy<Value = Vec<(bool, i64)>> {
        proptest::collection::vec((proptest::bool::ANY, 60i64..=900), 1..=3).prop_map(move |ops| {
            let mut last = -2i64;
            ops.into_iter()
                .map(|(is_move, raw)| {
                    let slot = raw.max(last + 2);
                    last = slot;
                    (is_move, slot * 2 + parity)
                })
                .collect()
        })
    }

    fn apply_ops(state: &mut HabitState, ops: &[(bool, i64)]) {
        for (is_move, stamp) in ops {
            for habit in state.habits.values_mut() {
                if *is_move {
                    let to = if habit.board == board(B1) {
                        board(B2)
                    } else {
                        board(B1)
                    };
                    apply_move(habit, to, *stamp, habit.order + 7);
                } else {
                    apply_title_edit(habit, &format!("{}@{}", habit.title, stamp), *stamp);
                }
            }
        }
    }

    proptest! {
        #![proptest_config(crate::test_support::proptest_config(256))]

        /// The chunk-3 convergence property: arbitrary per-device
        /// monotone Move/TitleEdit sequences over 1–2 habits, shuffled
        /// section fold orders, two exchange rounds so post-fold
        /// re-emissions fold — both devices end with equal `board`, `title`,
        /// `order`, `clocks.board`, `deleted`, and `by` for every habit;
        /// `clocks.board` equals the max minted move stamp; no habit known
        /// pre-exchange is lost. Per-device stamps are parity-disjoint, so
        /// no cross-device clock tie arises: cross-device ties are the
        /// documented ties-keep-local family (pinned by the unit tests)
        /// whose placement leg has no author tiebreak under the
        /// shared-author fixture — excluded by construction here, exactly
        /// like the §0b walk's distinct-stamp orderings.
        #[test]
        fn proptest_fold_habits_board_adoption_converges(
            (habit_count, a_ops, b_ops, a_r1, b_r1, a_r2, b_r2) in (
                1u32..=2,
                op_seq(1),
                op_seq(0),
                proptest::bool::ANY,
                proptest::bool::ANY,
                proptest::bool::ANY,
                proptest::bool::ANY,
            ),
        ) {
        let mut devices = [HabitState::default(), HabitState::default()];
        for raw in 1..=u128::from(habit_count) {
            let seeded = seeded(raw, &format!("h{raw}"));
            for device in &mut devices {
                device.habits.insert(seeded.id, seeded.clone());
            }
        }
        let mut max_move_stamp = 100; // the seed's placement stamp
        for (device, ops) in [(0usize, &a_ops), (1usize, &b_ops)] {
            for (is_move, stamp) in ops {
                if *is_move {
                    max_move_stamp = max_move_stamp.max(*stamp);
                }
                apply_ops(&mut devices[device], &[(*is_move, *stamp)]);
            }
        }
        // Two exchange rounds; each device folds the other's sections.
        for (a_first, b_first) in [(a_r1, b_r1), (a_r2, b_r2)] {
            let b_snapshot = devices[1].clone();
            fold_other(&mut devices[0], &b_snapshot, if a_first { B1 } else { B2 });
            let a_snapshot = devices[0].clone();
            fold_other(&mut devices[1], &a_snapshot, if b_first { B1 } else { B2 });
        }
        for raw in 1..=u128::from(habit_count) {
            let id = crate::ids::HabitId::from(uuid::Uuid::from_u128(raw));
            let (a, b) = (&devices[0].habits[&id], &devices[1].habits[&id]);
            assert_converged(a, b);
            prop_assert_eq!(
                a.clocks.board,
                ts(max_move_stamp),
                "the placement stamp is the max minted move stamp"
            );
        }
        }
    }
    #[test]
    fn fold_habits_adopts_wholesale_only_when_strictly_newer() {
        let local = habit(1, 800, 100, false);
        let mut state = HabitState {
            habits: [(local.id, local.clone())].into_iter().collect(),
            time_log: std::collections::BTreeMap::default(),
            events: std::collections::BTreeMap::default(),
        };
        let board = BoardId::from(uuid::Uuid::from_u128(800));
        // Equal effective clock: local stands.
        let rows = [(
            local.id.as_uuid().to_string(),
            live_row(100, "same instant"),
        )]
        .into_iter()
        .collect();
        let changes = fold_habits(&mut state, &rows, board);
        assert!(changes.upserts.is_empty(), "local stands");
        assert_eq!(state.habits[&local.id].title, local.title);
        // Strictly newer: the row wins wholesale (order included).
        let rows = [(
            local.id.as_uuid().to_string(),
            live_row(200, "renamed remotely"),
        )]
        .into_iter()
        .collect();
        let changes = fold_habits(&mut state, &rows, board);
        assert_eq!(changes.upserts.len(), 1);
        let adopted = &state.habits[&local.id];
        assert_eq!(adopted.title, "renamed remotely");
        assert_eq!(adopted.order, 1, "the whole row adopts, clocks included");
        assert_eq!(adopted.clocks.title, ts(200));
    }

    #[test]
    fn fold_habits_adopts_the_description_and_anchor_day_fields() {
        let local = habit(1, 800, 100, false);
        let board = BoardId::from(uuid::Uuid::from_u128(800));
        let id = local.id;
        // A strictly-newer row differing ONLY in the two new fields:
        // the newer anchor-day clock wins the duel (the new slots are
        // competition data, not display garnish).
        let mut state = HabitState {
            habits: [(id, local.clone())].into_iter().collect(),
            time_log: std::collections::BTreeMap::default(),
            events: std::collections::BTreeMap::default(),
        };
        let mut clocks = HabitClocks::all(ts(100));
        clocks.description = ts(300);
        clocks.anchor_day = ts(300);
        let rows = [(
            id.as_uuid().to_string(),
            HabitRecord::Live {
                title: local.title.clone(),
                description: "remote notes".to_owned(),
                target: local.target,
                order: local.order,
                anchor_time: local.anchor_time,
                anchor_day: Some(crate::habit::AnchorDay::Weekday(chrono::Weekday::Wed)),
                scheduled_days: None,
                reminder: None,
                clocks,
                continued_from: None,
                by: None,

                paused_until: None,
                pause_span: None,
            },
        )]
        .into_iter()
        .collect();
        let changes = fold_habits(&mut state, &rows, board);
        assert_eq!(changes.upserts.len(), 1, "the newer slots win the duel");
        let adopted = &state.habits[&id];
        assert_eq!(adopted.description, "remote notes");
        assert_eq!(
            adopted.anchor_day,
            Some(crate::habit::AnchorDay::Weekday(chrono::Weekday::Wed))
        );
        assert_eq!(adopted.clocks.description, ts(300));

        // An equal-clock tie keeps local (the tuple-duel law extends).
        let mut state = HabitState {
            habits: [(id, local.clone())].into_iter().collect(),
            time_log: std::collections::BTreeMap::default(),
            events: std::collections::BTreeMap::default(),
        };
        let rows = [(
            id.as_uuid().to_string(),
            HabitRecord::Live {
                title: local.title.clone(),
                description: "tie breaker must not adopt".to_owned(),
                target: local.target,
                order: local.order,
                anchor_time: local.anchor_time,
                anchor_day: None,
                scheduled_days: None,
                reminder: None,
                clocks: HabitClocks::all(ts(100)),
                continued_from: None,
                by: None,

                paused_until: None,
                pause_span: None,
            },
        )]
        .into_iter()
        .collect();
        let changes = fold_habits(&mut state, &rows, board);
        assert!(changes.upserts.is_empty(), "local stands at the tie");
        assert_eq!(state.habits[&id].description, "");
    }

    #[test]
    fn an_unknown_habit_adopts_with_the_document_board_stamped() {
        let mut state = HabitState::default();
        let remote_habit = habit(2, 999, 100, false); // a foreign board on the wire row
        let rows = [(
            remote_habit.id.as_uuid().to_string(),
            live_row(100, "roamed"),
        )]
        .into_iter()
        .collect();
        let board = BoardId::from(uuid::Uuid::from_u128(800));
        let changes = fold_habits(&mut state, &rows, board);
        assert_eq!(changes.upserts.len(), 1);
        assert_eq!(
            state.habits[&remote_habit.id].board, board,
            "the fold stamps the locally-bound board"
        );
    }

    #[test]
    fn tombstones_follow_the_strictly_newer_live_only_rule() {
        let local = habit(1, 800, 100, false);
        let board = BoardId::from(uuid::Uuid::from_u128(800));
        let uuid_text = local.id.as_uuid().to_string();
        // Newer tombstone over a live habit: deleted, stamped.
        let mut state = HabitState {
            habits: [(local.id, local.clone())].into_iter().collect(),
            time_log: std::collections::BTreeMap::default(),
            events: std::collections::BTreeMap::default(),
        };
        let rows = [(
            uuid_text.clone(),
            crate::appdata::HabitRecord::Tombstone {
                clock: ts(300),
                by: None,
            },
        )]
        .into_iter()
        .collect();
        let changes = fold_habits(&mut state, &rows, board);
        assert_eq!(changes.upserts.len(), 1);
        assert!(state.habits[&local.id].deleted);
        assert_eq!(state.habits[&local.id].clocks.deleted, ts(300));
        // An older tombstone over the same: nothing.
        let mut state = HabitState {
            habits: [(local.id, habit(1, 800, 500, false))]
                .into_iter()
                .collect(),
            time_log: std::collections::BTreeMap::default(),
            events: std::collections::BTreeMap::default(),
        };
        let rows = [(
            uuid_text.clone(),
            crate::appdata::HabitRecord::Tombstone {
                clock: ts(300),
                by: None,
            },
        )]
        .into_iter()
        .collect();
        let changes = fold_habits(&mut state, &rows, board);
        assert!(changes.upserts.is_empty(), "local stands");
        assert!(!state.habits[&local.id].deleted);
        // An already-deleted local never re-stamps.
        let mut state = HabitState {
            habits: [(local.id, habit(1, 800, 100, true))].into_iter().collect(),
            time_log: std::collections::BTreeMap::default(),
            events: std::collections::BTreeMap::default(),
        };
        let rows = [(
            uuid_text.clone(),
            crate::appdata::HabitRecord::Tombstone {
                clock: ts(900),
                by: None,
            },
        )]
        .into_iter()
        .collect();
        let changes = fold_habits(&mut state, &rows, board);
        assert!(changes.upserts.is_empty(), "local stands");
        assert_eq!(state.habits[&local.id].clocks.deleted, ts(100));
        // An unknown habit's tombstone materializes no shell.
        let mut state = HabitState::default();
        let changes = fold_habits(&mut state, &rows, board);
        assert!(changes.upserts.is_empty(), "local stands");
        assert!(state.habits.is_empty());
    }

    #[test]
    fn a_newer_live_row_resurrects_a_locally_deleted_habit() {
        // The union's resurrection-safe property (T-3), fold side: the
        // wire emits `Live` only for a live habit, so a strictly-newer
        // Live row over a deleted local adopts wholesale — deleted
        // included.
        let local = habit(1, 800, 100, true);
        let mut state = HabitState {
            habits: [(local.id, local)].into_iter().collect(),
            time_log: std::collections::BTreeMap::default(),
            events: std::collections::BTreeMap::default(),
        };
        let board = BoardId::from(uuid::Uuid::from_u128(800));
        let id = state.habits.keys().copied().next().unwrap();
        let rows = [(id.as_uuid().to_string(), live_row(300, "back"))]
            .into_iter()
            .collect();
        let changes = fold_habits(&mut state, &rows, board);
        assert_eq!(changes.upserts.len(), 1);
        let adopted = &state.habits[&id];
        assert!(!adopted.deleted, "wholesale adoption resurrects");
        assert_eq!(adopted.title, "back");
        assert_eq!(
            adopted.clocks.deleted,
            ts(300),
            "the row's clocks adopt too"
        );
        // An equal/older Live row leaves the tombstone standing.
        let deleted_local = habit(1, 800, 400, true);
        let mut state = HabitState {
            habits: [(deleted_local.id, deleted_local)].into_iter().collect(),
            time_log: std::collections::BTreeMap::default(),
            events: std::collections::BTreeMap::default(),
        };
        let id = state.habits.keys().copied().next().unwrap();
        let rows = [(id.as_uuid().to_string(), live_row(300, "older"))]
            .into_iter()
            .collect();
        let changes = fold_habits(&mut state, &rows, board);
        assert!(changes.upserts.is_empty(), "local stands");
        assert!(state.habits[&id].deleted);
    }

    /// Test 1 (the S1 headline, the #1094 G-Counter question's
    /// dissolution pin): two devices log the same window once —
    /// the union keeps BOTH facts, the derived count is 2. No
    /// duel, no lost increment.
    #[test]
    fn us5_ac2_two_devices_same_window_log_union_keeps_both() {
        let mut state = HabitState::default();
        let habit_id = crate::ids::HabitId::from(uuid::Uuid::from_u128(0x611));
        let mut rows = BTreeMap::new();
        for (raw, clock) in [(0xAA, 500_i64), (0xBB, 510)] {
            let id = crate::habit_event::HabitEventId::from(uuid::Uuid::from_u128(raw));
            rows.insert(
                id.as_uuid().to_string(),
                crate::appdata::HabitEventRecord::Event {
                    habit: habit_id,
                    kind: crate::habit_event::HabitEventKind::Completion,
                    at: ts(clock),
                    by: None,
                    deleted: None,
                },
            );
        }
        let changes = fold_habit_events(&mut state, &rows);
        assert_eq!(changes.upserts.len(), 2);
        assert_eq!(
            state
                .events
                .values()
                .filter(|e| e.habit == habit_id)
                .count(),
            2,
            "two devices' same-window logs keep both facts"
        );
    }

    /// Test 2 (the UX W-9 token): a completion and a skip mark
    /// from different devices both survive the fold.
    #[test]
    fn us5_s3_union_keeps_mark_and_log() {
        let mut state = HabitState::default();
        let habit_id = crate::ids::HabitId::from(uuid::Uuid::from_u128(0x612));
        let rows: BTreeMap<_, _> = [
            completion_row(0xAA, habit_id, 500),
            mark_row(0xBB, habit_id, 520),
        ]
        .into_iter()
        .collect();
        let changes = fold_habit_events(&mut state, &rows);
        assert_eq!(changes.upserts.len(), 2);
        let kinds: Vec<_> = state
            .events
            .values()
            .map(|e| matches!(e.kind, crate::habit_event::HabitEventKind::Completion))
            .collect();
        assert!(kinds.contains(&true) && kinds.contains(&false));
    }

    /// Test 3: two tombstones for one id — the `(at, by)` max
    /// wins; `None < Some`.
    #[test]
    fn fold_habit_events_tombstone_newest_at_by_wins() {
        let mut state = HabitState::default();
        let habit_id = crate::ids::HabitId::from(uuid::Uuid::from_u128(0x613));
        let id = crate::habit_event::HabitEventId::from(uuid::Uuid::from_u128(0x6131));
        let tombstone = |at: i64, by: Option<crate::ids::AuthorId>| {
            Some(crate::habit_event::HabitEventTombstone { at: ts(at), by })
        };
        let rows = |deleted| {
            BTreeMap::from([(
                id.as_uuid().to_string(),
                crate::appdata::HabitEventRecord::Event {
                    habit: habit_id,
                    kind: crate::habit_event::HabitEventKind::Completion,
                    at: ts(100),
                    by: None,
                    deleted,
                },
            )])
        };
        fold_habit_events(
            &mut state,
            &rows(Some(crate::habit_event::HabitEventTombstone {
                at: ts(400),
                by: None,
            })),
        );
        fold_habit_events(&mut state, &rows(tombstone(500, Some(author(0x11)))));
        let deleted = state.events[&id].deleted.expect("tombstoned");
        assert_eq!((deleted.at, deleted.by), (ts(500), Some(author(0x11))));
        // A strictly-older tombstone never displaces.
        fold_habit_events(&mut state, &rows(tombstone(300, Some(author(0x99)))));
        let deleted = state.events[&id].deleted.expect("still tombstoned");
        assert_eq!(deleted.at, ts(500), "the newest (at, by) tombstone stands");
        // None < Some: a tombstone-less row never displaces (test
        // 5's law, asserted in the same breath as the ordering).
        fold_habit_events(&mut state, &rows(None));
        assert!(state.events[&id].deleted.is_some(), "no resurrection");
    }

    /// Test 4: folding the same rows twice produces zero changes
    /// on the second pass (equal tombstones are identical rows).
    #[test]
    fn fold_habit_events_tombstone_is_idempotent_under_refold() {
        let mut state = HabitState::default();
        let habit_id = crate::ids::HabitId::from(uuid::Uuid::from_u128(0x614));
        let rows: BTreeMap<_, _> = [completion_row(0xAA, habit_id, 500)].into_iter().collect();
        let first = fold_habit_events(&mut state, &rows);
        assert_eq!(first.upserts.len(), 1);
        let second = fold_habit_events(&mut state, &rows);
        assert!(
            second.upserts.is_empty(),
            "identical rows re-fold to nothing"
        );
    }

    /// Test 5: a tombstone-less row for a locally-tombstoned uuid
    /// changes nothing (no resurrection through the wire).
    #[test]
    fn fold_habit_events_never_resurrects_a_tombstoned_event() {
        let mut state = HabitState::default();
        let habit_id = crate::ids::HabitId::from(uuid::Uuid::from_u128(0x615));
        let id = crate::habit_event::HabitEventId::from(uuid::Uuid::from_u128(0x6151));
        let rows = |deleted| {
            BTreeMap::from([(
                id.as_uuid().to_string(),
                crate::appdata::HabitEventRecord::Event {
                    habit: habit_id,
                    kind: crate::habit_event::HabitEventKind::Completion,
                    at: ts(100),
                    by: None,
                    deleted,
                },
            )])
        };
        fold_habit_events(
            &mut state,
            &rows(Some(crate::habit_event::HabitEventTombstone {
                at: ts(400),
                by: None,
            })),
        );
        let changes = fold_habit_events(&mut state, &rows(None));
        assert!(changes.upserts.is_empty(), "the live row adopts nothing");
        assert!(state.events[&id].deleted.is_some());
    }

    /// Test 6 (D-H6): events for an unknown habit fold in and are
    /// persisted — analytically inert, never a fold failure.
    #[test]
    fn fold_habit_events_orphan_facts_import_inertly() {
        let mut state = HabitState::default();
        let orphan = crate::ids::HabitId::from(uuid::Uuid::from_u128(0x616));
        let rows: BTreeMap<_, _> = [completion_row(0xAA, orphan, 500)].into_iter().collect();
        let changes = fold_habit_events(&mut state, &rows);
        assert_eq!(changes.upserts.len(), 1, "the orphan fact persists");
        assert_eq!(state.events.len(), 1);
        // No projection reads it: the fold never touched a habit
        // definition, and nothing else in the state changed (the
        // event map holds exactly the orphan fact).
    }

    /// Test 7: `Verbatim` rows and unparseable keys never fold.
    #[test]
    fn fold_habit_events_verbatim_never_folds() {
        let mut state = HabitState::default();
        let rows: BTreeMap<_, _> = [(
            "not a uuid".to_owned(),
            crate::appdata::HabitEventRecord::Verbatim(serde_json::json!({
                "exotic": {"shape": true}
            })),
        )]
        .into_iter()
        .collect();
        let changes = fold_habit_events(&mut state, &rows);
        assert_is_empty(&changes.upserts);
        assert_is_empty(&state.events);
    }

    #[test]
    fn fold_habit_events_unparseable_key_never_folds() {
        let mut state = HabitState::default();
        let habit_id = crate::ids::HabitId::from(uuid::Uuid::from_u128(0x617));
        let rows: BTreeMap<_, _> = [(
            "00000000-0000-0000-0000-not-a-uuid".to_owned(),
            crate::appdata::HabitEventRecord::Event {
                habit: habit_id,
                kind: crate::habit_event::HabitEventKind::Completion,
                at: ts(500),
                by: None,
                deleted: None,
            },
        )]
        .into_iter()
        .collect();
        let changes = fold_habit_events(&mut state, &rows);
        assert_is_empty(&changes.upserts);
        assert_is_empty(&state.events);
    }

    /// Test 8: same uuid, same tombstone-absence, `at`/`by`
    /// differing (a structurally impossible wire, constructed
    /// here) — no adoption, no panic: identity is the uuid,
    /// nothing else competes. **No clock arbitration anywhere.**
    #[test]
    fn fold_habit_events_has_no_clock_arbitration() {
        let mut state = HabitState::default();
        let habit_id = crate::ids::HabitId::from(uuid::Uuid::from_u128(0x618));
        let rows: BTreeMap<_, _> = [completion_row(0xAA, habit_id, 500)].into_iter().collect();
        fold_habit_events(&mut state, &rows);
        let before = state.events.clone();
        let mut drift = BTreeMap::new();
        let id = crate::habit_event::HabitEventId::from(uuid::Uuid::from_u128(0xAA));
        drift.insert(
            id.as_uuid().to_string(),
            crate::appdata::HabitEventRecord::Event {
                habit: habit_id,
                kind: crate::habit_event::HabitEventKind::Completion,
                at: ts(9_999),
                by: Some(author(0x31)),
                deleted: None,
            },
        );
        let changes = fold_habit_events(&mut state, &drift);
        assert!(changes.upserts.is_empty(), "a differing fact never adopts");
        assert_eq!(state.events, before, "the local fact is untouched");
    }

    /// Test 9 (the cross-chunk determinism pin): the same legacy
    /// row fed through the shim yields the exact ids chunk 3's
    /// remap asserts — the shared recipe's wire twin.
    #[test]
    fn legacy_shim_synthesizes_the_same_ids_as_the_chunk3_remap() {
        let mut state = HabitState::default();
        let habit_raw = uuid::Uuid::from_u128(0x42);
        let habit_id = crate::ids::HabitId::from(habit_raw);
        let d = date(2026, 11, 23);
        let rows: BTreeMap<_, _> = [(
            key(0x42, d).wire_form(),
            crate::appdata::HabitLogRecord::Entry {
                count: 3,
                clock: ts(1_000),
                by: Some(author(0x7)),

                skip: false,
            },
        )]
        .into_iter()
        .collect();
        let _ = fold_legacy_habit_log(&mut state, &rows);
        // The chunk-3 recipe, evaluated here over the same facts —
        // the exact assertion shape the sqlite remap tests carry
        // (`assert_completion_at`'s wire twin).
        for ordinal in 0..3_u32 {
            let id =
                crate::habit_event::legacy_habit_event_id(habit_id, d, ts(1_000), Some(ordinal));
            let event = &state.events[&id];
            assert!(matches!(
                event.kind,
                crate::habit_event::HabitEventKind::Completion
            ));
            assert_eq!(event.at, ts(1_000));
            assert_eq!(event.by, Some(author(0x7)));
        }
        assert_eq!(state.events.len(), 3);
    }

    /// Test 13: the same facts arriving via both sections collapse
    /// to one event set (identical uuids — the shim's re-import
    /// after the events section landed is idempotent).
    #[test]
    fn legacy_shim_refold_after_events_section_is_idempotent() {
        let habit_id = crate::ids::HabitId::from(uuid::Uuid::from_u128(0x619));
        let d = date(2026, 10, 26);
        let mut state = HabitState::default();
        // The fact arrives via the events section.
        let via_events: BTreeMap<_, _> = [(legacy_shim_event(habit_id, d, 1_000))]
            .into_iter()
            .collect();
        let _ = fold_habit_events(&mut state, &via_events);
        // The same fact arrives again via a legacy row.
        let via_legacy: BTreeMap<_, _> = [(
            key(0x619, d).wire_form(),
            crate::appdata::HabitLogRecord::Entry {
                count: 1,
                clock: ts(1_000),
                by: None,

                skip: false,
            },
        )]
        .into_iter()
        .collect();
        let changes = fold_legacy_habit_log(&mut state, &via_legacy);
        assert!(
            changes.upserts.is_empty(),
            "the shim's synthesized id is already present"
        );
        assert_eq!(state.events.len(), 1);
    }

    /// Shared event-row fixture builders (one shape, many tests —
    /// the `SonarCloud` duplication gate).
    fn completion_row(
        raw: u128,
        habit_id: crate::ids::HabitId,
        clock: i64,
    ) -> (String, crate::appdata::HabitEventRecord) {
        event_row(
            raw,
            habit_id,
            crate::habit_event::HabitEventKind::Completion,
            clock,
        )
    }

    fn mark_row(
        raw: u128,
        habit_id: crate::ids::HabitId,
        clock: i64,
    ) -> (String, crate::appdata::HabitEventRecord) {
        event_row(
            raw,
            habit_id,
            crate::habit_event::HabitEventKind::Skip {
                window: crate::habit::WindowStart::from_stored(date(2026, 10, 26)),
            },
            clock,
        )
    }

    fn event_row(
        raw: u128,
        habit_id: crate::ids::HabitId,
        kind: crate::habit_event::HabitEventKind,
        clock: i64,
    ) -> (String, crate::appdata::HabitEventRecord) {
        (
            crate::habit_event::HabitEventId::from(uuid::Uuid::from_u128(raw))
                .as_uuid()
                .to_string(),
            crate::appdata::HabitEventRecord::Event {
                habit: habit_id,
                kind,
                at: ts(clock),
                by: None,
                deleted: None,
            },
        )
    }

    /// The event the shim synthesizes for one legacy completion of
    /// `habit_id` at `clock` (the recipe, used to seed the events
    /// section side of test 13).
    fn legacy_shim_event(
        habit_id: crate::ids::HabitId,
        d: chrono::NaiveDate,
        clock: i64,
    ) -> (String, crate::appdata::HabitEventRecord) {
        let id = crate::habit_event::legacy_habit_event_id(habit_id, d, ts(clock), Some(0));
        (
            id.as_uuid().to_string(),
            crate::appdata::HabitEventRecord::Event {
                habit: habit_id,
                kind: crate::habit_event::HabitEventKind::Completion,
                at: ts(clock),
                by: None,
                deleted: None,
            },
        )
    }

    fn author(hex: u128) -> crate::ids::AuthorId {
        crate::ids::AuthorId::from_uuid(uuid::Uuid::from_u128(hex))
    }

    /// The typed-empty assertion (`clippy::assertions_on_result_states`
    /// prefers a named helper over a bare `assert!` on emptiness).
    fn assert_is_empty<I: IntoIterator>(collection: I) {
        assert!(collection.into_iter().next().is_none());
    }

    /// The legacy shim's fixture: one legacy row shape shared by the
    /// shim tests (the `SonarCloud` duplication gate — one builder, many
    /// cases).
    fn legacy_entry(
        habit_raw: u128,
        d: chrono::NaiveDate,
        count: u32,
        clock: i64,
        skip: bool,
    ) -> (String, crate::appdata::HabitLogRecord) {
        (
            key(habit_raw, d).wire_form(),
            crate::appdata::HabitLogRecord::Entry {
                count,
                clock: ts(clock),
                by: None,

                skip,
            },
        )
    }

    /// Test 10: a count row mints one `Completion` per unit, ordinals
    /// `0..count`, stamped at the row clock (Ruling A1) under the
    /// chunk-3 recipe's ids.
    #[test]
    fn legacy_shim_count_row_mints_ordinal_events_at_row_clock() {
        let mut state = HabitState::default();
        let habit_raw = 9;
        let d = date(2026, 10, 26);
        let rows: BTreeMap<_, _> = [legacy_entry(habit_raw, d, 3, 500, false)]
            .into_iter()
            .collect();
        let changes = fold_legacy_habit_log(&mut state, &rows);
        assert_eq!(changes.upserts.len(), 3);
        for ordinal in 0..3_u32 {
            let id = crate::habit_event::legacy_habit_event_id(
                crate::ids::HabitId::from(uuid::Uuid::from_u128(habit_raw)),
                d,
                ts(500),
                Some(ordinal),
            );
            let event = &state.events[&id];
            assert!(matches!(
                event.kind,
                crate::habit_event::HabitEventKind::Completion
            ));
            assert_eq!(event.at, ts(500), "the event stamps at the row clock (A1)");
            assert!(event.is_live());
        }
    }

    /// Test 11: a skip row mints exactly one mark (no ordinal leg);
    /// a count-0 row mints nothing (row-absence expresses exactly).
    #[test]
    fn legacy_shim_skip_row_mints_one_mark_without_ordinal() {
        let mut state = HabitState::default();
        let d = date(2026, 10, 26);
        let rows: BTreeMap<_, _> = [legacy_entry(9, d, 0, 500, true)].into_iter().collect();
        let changes = fold_legacy_habit_log(&mut state, &rows);
        assert_eq!(changes.upserts.len(), 1);
        let id = crate::habit_event::legacy_habit_event_id(
            crate::ids::HabitId::from(uuid::Uuid::from_u128(9)),
            d,
            ts(500),
            None,
        );
        assert!(matches!(
            state.events[&id].kind,
            crate::habit_event::HabitEventKind::Skip { .. }
        ));
    }

    #[test]
    fn legacy_shim_count0_row_mints_nothing() {
        let mut state = HabitState::default();
        let rows: BTreeMap<_, _> = [legacy_entry(9, date(2026, 10, 26), 0, 500, false)]
            .into_iter()
            .collect();
        let changes = fold_legacy_habit_log(&mut state, &rows);
        assert_is_empty(&changes.upserts);
        assert_is_empty(&state.events);
    }

    /// Test 12: the shim is the legacy section's *reader* only —

    #[test]
    fn both_folds_are_invariant_under_row_order_and_converge() {
        let board = BoardId::from(uuid::Uuid::from_u128(800));
        let a = habit(1, 800, 100, false);
        let b = habit(2, 800, 100, false);
        let row_a = (a.id.as_uuid().to_string(), live_row(300, "a newer"));
        let row_b = (b.id.as_uuid().to_string(), live_row(200, "b newer"));
        let d = date(2026, 10, 26);
        let log_a = legacy_entry(1, d, 5, 400, false);
        let log_b = legacy_entry(2, d, 6, 410, false);
        let fold = |rows: Vec<&(String, HabitRecord)>,
                    logs: Vec<&(String, crate::appdata::HabitLogRecord)>| {
            let mut state = HabitState {
                habits: [(a.id, a.clone()), (b.id, b.clone())].into_iter().collect(),
                time_log: std::collections::BTreeMap::default(),
                events: std::collections::BTreeMap::default(),
            };
            fold_habits(&mut state, &rows.into_iter().cloned().collect(), board);
            fold_legacy_habit_log(&mut state, &logs.into_iter().cloned().collect());
            state
        };
        let one = fold(vec![&row_a, &row_b], vec![&log_a, &log_b]);
        let two = fold(vec![&row_b, &row_a], vec![&log_b, &log_a]);
        assert_eq!(one, two, "the fold totals are order-independent");
    }
    // ---- The habit-time-entries fold (#1305 D-6) --------------------------

    fn habit_time_row(habit: &str, clock: i64) -> crate::appdata::HabitTimeRecord {
        crate::appdata::HabitTimeRecord::Entry {
            habit: habit.to_owned(),
            title: "meditate".to_owned(),
            start: ts(BASE),
            end: Some(ts(BASE + 600)),
            created: ts(BASE - 10),
            clock: ts(clock),
            by: None,
            start_stamp: None,
            end_stamp: None,
        }
    }

    fn local_time_entry(raw: u128, clock: i64) -> crate::habit_time::HabitTimeEntry {
        crate::habit_time::HabitTimeEntry {
            id: crate::ids::HabitTimeEntryId::from(uuid::Uuid::from_u128(raw)),
            habit: HabitId::from(uuid::Uuid::from_u128(10)),
            habit_title: "local title".to_owned(),
            start: ts(BASE),
            end: None,
            created_at: ts(BASE - 10),
            updated_at: ts(clock),
            by: None,
            start_stamp: None,
            end_stamp: None,
        }
    }

    #[test]
    fn fold_habit_time_entries_adopts_updates_and_tombstones_by_the_clock() {
        let known = "00000000-0000-0000-0000-00000000000a";
        let mut state = crate::habit::HabitState::default();
        let local = local_time_entry(0xa, BASE + 100);
        state.time_log.insert(local.id, local.clone());
        let mut rows = BTreeMap::new();
        // A newer peer row updates the local row (title + end stamp).
        rows.insert(known.to_owned(), habit_time_row(known, BASE + 500));
        // An unknown UUID adopts verbatim (orphan import).
        rows.insert(
            "00000000-0000-0000-0000-00000000000b".to_owned(),
            habit_time_row("00000000-0000-0000-0000-000000000009", BASE + 400),
        );
        // A Verbatim row never folds.
        rows.insert(
            "00000000-0000-0000-0000-00000000000c".to_owned(),
            crate::appdata::HabitTimeRecord::Verbatim(serde_json::json!(1)),
        );
        let changes = fold_habit_time_entries(&mut state, &rows);
        assert_eq!(changes.upserts.len(), 2, "the update and the adoption");
        assert_eq!(changes.deletes.len(), 0);
        assert!(
            state
                .time_log
                .contains_key(&crate::ids::HabitTimeEntryId::from(uuid::Uuid::from_u128(
                    0xb
                )))
        );
        let updated = &state.time_log[&local.id];
        assert_eq!(updated.habit_title, "meditate");
        assert_eq!(updated.updated_at, ts(BASE + 500));
        // An older peer row leaves local standing.
        let older = habit_time_row(known, BASE + 200);
        let changes =
            fold_habit_time_entries(&mut state, &BTreeMap::from([(known.to_owned(), older)]));
        assert_eq!(changes.upserts.len(), 0);
        assert_eq!(state.time_log[&local.id].updated_at, ts(BASE + 500));
        // A strictly newer tombstone removes the row.
        let tombstone = crate::appdata::HabitTimeRecord::Tombstone {
            clock: ts(BASE + 900),
            by: None,
        };
        let changes =
            fold_habit_time_entries(&mut state, &BTreeMap::from([(known.to_owned(), tombstone)]));
        assert_eq!(changes.deletes, vec![local.id]);
        assert!(!state.time_log.contains_key(&local.id));
    }

    #[test]
    fn fold_habit_time_entries_skips_unparseable_keys_and_habit_refs() {
        let mut state = crate::habit::HabitState::default();
        let rows = BTreeMap::from([
            (
                "not-a-uuid".to_owned(),
                habit_time_row("00000000-0000-0000-0000-000000000009", BASE),
            ),
            (
                "00000000-0000-0000-0000-00000000000d".to_owned(),
                habit_time_row("also-not-a-uuid", BASE),
            ),
        ]);
        let changes = fold_habit_time_entries(&mut state, &rows);
        assert!(changes.upserts.is_empty() && changes.deletes.is_empty());
        assert!(state.time_log.is_empty());
    }
}

#[cfg(test)]
mod author_duel_tests {
    use super::*;
    use crate::ids::AuthorId;
    use crate::merge_testutil::{BASE, bound_task, remote_task, stack_ref, ts, with_baseline};
    use crate::remote::RemoteIndex;

    fn author(hex: u128) -> AuthorId {
        AuthorId::from_uuid(uuid::Uuid::from_u128(hex))
    }

    /// T-DUEL-0 (the Deck-lane pin): authorless incoming rows behave
    /// bit-identically to pre-F1 — the tuple predicate reduces to the
    /// clock pair, whatever the local slot holds.
    #[test]
    fn authored_remote_wins_reduces_to_remote_wins_for_authorless_rows() {
        let local_author = Some(author(0x0A11));
        for local_slot in [None, local_author] {
            for delta in [-2, -1, 0, 1, 2] {
                let remote_ts = ts(BASE + 600 + delta);
                let local_clock = ts(BASE + 600);
                let expected = remote_wins(remote_ts, local_clock);
                let actual = authored_remote_wins(remote_ts, None, local_clock, local_slot);
                assert_eq!(actual, expected, "delta {delta}");
            }
        }
    }

    /// T-DUEL-1: equal clocks, incoming `Some(a)` vs local `None` —
    /// incoming wins; reverse — local stands. Totality on every reader
    /// is the F1 convergence fix.
    #[test]
    fn equal_clock_some_author_beats_none_and_orders_totally_between_authors() {
        let a = author(0x0A01);
        let b = author(0x0B02);
        let t = ts(BASE);
        assert!(authored_remote_wins(t, Some(a), t, None));
        assert!(!authored_remote_wins(t, None, t, Some(a)));
        assert!(authored_remote_wins(t, Some(b), t, Some(a)));
        assert!(!authored_remote_wins(t, Some(a), t, Some(b)));
        assert!(
            !authored_remote_wins(t, Some(a), t, Some(a)),
            "full tie keeps local"
        );
    }

    /// T-DUEL-3: `None`-vs-`None` at equal clocks keeps each pinned
    /// direction — doc-wins families tie to the document,
    /// strictly-newer families tie to local.
    #[test]
    fn none_vs_none_ties_keep_the_pinned_directions() {
        let t = ts(BASE);
        // D-3's unified strict direction: a full-tuple tie keeps local
        // in BOTH lanes (the pre-slot doc-wins-tie cell flipped with
        // the stored-slot duel).
        assert!(!authored_doc_wins(t, None, t, None));
        assert!(!authored_tombstone_wins(t, None, t, None));
    }

    /// T-DUEL-2 (the convergence law, §3): two devices, equal clocks,
    /// distinct authors, both arrival orders → one winner everywhere.
    /// On A: incoming (t, b) vs local (t, a) — incoming. On B: incoming
    /// (t, a) vs local (t, b) — local stands. Both hold B's row.
    #[test]
    fn equal_clock_distinct_authors_converge_from_both_arrival_orders() {
        let a = author(0x00A1_1000_0001);
        let b = author(0x00B2_2000_0002);
        let t = ts(BASE);
        assert!(authored_doc_wins(t, Some(b), t, Some(a)));
        assert!(!authored_doc_wins(t, Some(a), t, Some(b)));
        assert!(authored_tombstone_wins(t, Some(b), t, Some(a)));
        assert!(!authored_tombstone_wins(t, Some(a), t, Some(b)));
    }

    /// T-ADOPT-1: Deck adoption stamps the winning field's author
    /// `None`; push-echo adoption carries the authors through.
    #[test]
    fn remote_adoption_stamps_none_and_echo_adoption_carries_authors() {
        let a = author(0x00AD_D000_0001);
        // A baseline matching the old snapshot: only the title differs
        // in the new remote, so only the title's field duel fires.
        let old_remote = remote_task(1, 1, BASE - 60);
        let mut local = with_baseline(bound_task(1), &old_remote);
        local.authors.title = Some(a);
        local.clocks.title = ts(BASE - 30);

        // Deck pull, remote strictly newer: clock advances, slot clears.
        let mut ctx = RemoteIndex::default();
        ctx.stack_by_ref.insert(stack_ref(1), local.stack);
        let mut remote = remote_task(1, 1, BASE + 60);
        remote.title = "remote title".into();
        let merged = merge_task(&local, &remote, &ctx, true);
        assert_eq!(merged.clocks.title, ts(BASE + 60));
        assert_eq!(merged.authors.title, None, "Deck adoption clears the slot");

        // Push-echo adoption: authorship carried through unchanged.
        let echoed = adopt_task_after_push(&local, &remote, &ctx, true);
        assert_eq!(echoed.authors, local.authors);
    }

    /// T-DUEL-2 (the convergence law, per sidecar fold family — the
    /// plan's catalogue): two devices stamp *equal* clocks on distinct
    /// contents of the same row key; each folds the other's document
    /// entry. Both must end on the higher author's row — the pre-F1
    /// clock-only duel leaves each writer holding its own row forever
    /// (A adopts B's equal-clock row via the doc-wins `>=`, B adopts
    /// A's; the strict families keep their own — divergence either
    /// way), so every test below fails without the author leg.
    mod sidecar_convergence {
        use super::*;

        fn writers() -> (AuthorId, AuthorId, chrono::DateTime<chrono::Utc>) {
            (
                author(0x00A1_5100_0000_0001),
                author(0x00B2_5200_0000_0002),
                ts(BASE),
            )
        }

        /// The T-ADOPT-1 ranks: writer b < doc author d < reader c, and
        /// two clocks t1 < t2 for the two writes.
        fn band() -> (
            AuthorId,
            AuthorId,
            AuthorId,
            chrono::DateTime<chrono::Utc>,
            chrono::DateTime<chrono::Utc>,
        ) {
            (
                author(0x00B0_B000_0000_0001),
                author(0x00D0_D000_0000_0002),
                author(0x00C0_C000_0000_0003),
                ts(BASE - 60),
                ts(BASE + 60),
            )
        }

        /// Reminder rules: content leg = insistence.
        #[test]
        fn reminder_rules_fold_converges_on_the_higher_author() {
            let (a, b, t) = writers();
            let task = crate::ids::TaskId::from(uuid::Uuid::from_u128(0x501));
            let rule_id = crate::ids::ReminderRuleId::from(uuid::Uuid::from_u128(0x601));
            let rule = |insistence: crate::reminders::Insistence, by: Option<AuthorId>| {
                crate::reminders::ReminderRule {
                    id: rule_id,
                    task,
                    kind: crate::reminders::ReminderKind::DueOffset(
                        crate::reminders::ReminderOffset::before(
                            chrono::TimeDelta::try_seconds(-300).unwrap(),
                        )
                        .unwrap(),
                    ),
                    insistence,
                    created_at: t,
                    updated_at: t,
                    by,
                }
            };
            let doc_row = |insistence: crate::reminders::Insistence,
                           by: Option<AuthorId>|
             -> crate::appdata::RuleEntry {
                crate::appdata::RuleEntry::Rule {
                    kind: crate::reminders::ReminderKind::DueOffset(
                        crate::reminders::ReminderOffset::before(
                            chrono::TimeDelta::try_seconds(-300).unwrap(),
                        )
                        .unwrap(),
                    ),
                    created: t,
                    clock: t,
                    insistence,
                    by,
                }
            };
            let fold = |own: crate::reminders::Insistence,
                        own_author: AuthorId,
                        foreign: crate::reminders::Insistence,
                        foreign_author: AuthorId| {
                let mut rules =
                    std::collections::BTreeMap::from([(rule_id, rule(own, Some(own_author)))]);
                let entry = crate::appdata::RulesEntry {
                    rules: [(
                        rule_id.as_uuid().to_string(),
                        doc_row(foreign, Some(foreign_author)),
                    )]
                    .into_iter()
                    .collect(),
                    unknown: std::collections::BTreeMap::new(),
                };
                fold_reminder_rules(&mut rules, task, &entry, false);
                (rules[&rule_id].insistence, rules[&rule_id].by)
            };
            assert_eq!(
                fold(
                    crate::reminders::Insistence::Normal,
                    a,
                    crate::reminders::Insistence::Alarm,
                    b
                ),
                (crate::reminders::Insistence::Alarm, Some(b)),
                "A folds B's equal-clock row: the higher author's content and slot win"
            );
            assert_eq!(
                fold(
                    crate::reminders::Insistence::Alarm,
                    b,
                    crate::reminders::Insistence::Normal,
                    a
                ),
                (crate::reminders::Insistence::Alarm, Some(b)),
                "B folds A's equal-clock row: its own higher-author row stands"
            );
        }

        /// Break rules: content leg = label.
        #[test]
        fn break_rules_fold_converges_on_the_higher_author() {
            use crate::appdata::BreakRuleEntry;
            let (a, b, t) = writers();
            let break_id = crate::ids::BreakRuleId::from(uuid::Uuid::from_u128(0x602));
            let board = crate::ids::BoardId::from(uuid::Uuid::from_u128(0x603));
            let rule = |label: &str, by: Option<AuthorId>| crate::reminders::BreakRule {
                id: break_id,
                board,
                label: label.to_owned(),
                threshold: crate::tracking::WorkThreshold::try_new(
                    chrono::TimeDelta::try_seconds(1_500).unwrap(),
                )
                .unwrap(),
                insistence: crate::reminders::Insistence::Normal,
                created_at: t,
                by,
            };
            let doc_row = |label: &str, by: Option<AuthorId>| BreakRuleEntry::Rule {
                label: label.to_owned(),
                threshold: crate::tracking::WorkThreshold::try_new(
                    chrono::TimeDelta::try_seconds(1_500).unwrap(),
                )
                .unwrap(),
                created: t,
                clock: t,
                insistence: crate::reminders::Insistence::Normal,
                by,
            };
            let fold =
                |own: &str, own_author: AuthorId, foreign: &str, foreign_author: AuthorId| {
                    let mut rules =
                        std::collections::BTreeMap::from([(break_id, rule(own, Some(own_author)))]);
                    let rows = [(
                        break_id.as_uuid().to_string(),
                        doc_row(foreign, Some(foreign_author)),
                    )]
                    .into_iter()
                    .collect();
                    fold_break_rules(&mut rules, &rows, board);
                    (rules[&break_id].label.clone(), rules[&break_id].by)
                };
            assert_eq!(
                fold("a-break", a, "b-break", b),
                ("b-break".to_owned(), Some(b)),
                "the higher author's content and slot win"
            );
            assert_eq!(
                fold("b-break", b, "a-break", a),
                ("b-break".to_owned(), Some(b)),
                "B's own higher-author row stands"
            );
        }

        /// Time entries: content leg = task title.
        #[test]
        fn time_entries_fold_converges_on_the_higher_author() {
            let (a, b, t) = writers();
            let entry_id = crate::ids::TimeEntryId::from(uuid::Uuid::from_u128(0x604));
            let task = crate::ids::TaskId::from(uuid::Uuid::from_u128(0x501));
            let entry = |title: &str, by: Option<AuthorId>| crate::tracking::TimeEntry {
                id: entry_id,
                task,
                task_title: title.to_owned(),
                start: t,
                end: None,
                created_at: t,
                updated_at: t,
                kind: crate::tracking::TimeEntryKind::Work,
                by,
                start_stamp: None,
                end_stamp: None,
            };
            let doc_row = |title: &str, by: Option<AuthorId>| -> crate::appdata::TimeEntryRecord {
                crate::appdata::TimeEntryRecord::Entry {
                    task: Some("1281".to_owned()),
                    title: title.to_owned(),
                    start: t,
                    end: None,
                    created: t,
                    clock: t,
                    kind: crate::tracking::TimeEntryKind::Work,
                    by,
                    start_stamp: None,
                    end_stamp: None,
                }
            };
            let fold =
                |own: &str, own_author: AuthorId, foreign: &str, foreign_author: AuthorId| {
                    let mut tracking = crate::tracking::TrackingState {
                        entries: [(entry_id, entry(own, Some(own_author)))]
                            .into_iter()
                            .collect(),
                    };
                    let rows = [(
                        entry_id.as_uuid().to_string(),
                        doc_row(foreign, Some(foreign_author)),
                    )]
                    .into_iter()
                    .collect();
                    let cards = [("1281".to_owned(), task)].into_iter().collect();
                    fold_time_entries(&mut tracking, &rows, &cards);
                    (
                        tracking.entries[&entry_id].task_title.clone(),
                        tracking.entries[&entry_id].by,
                    )
                };
            assert_eq!(
                fold("a-title", a, "b-title", b),
                ("b-title".to_owned(), Some(b)),
                "the higher author's content and slot win"
            );
            assert_eq!(
                fold("b-title", b, "a-title", a),
                ("b-title".to_owned(), Some(b)),
                "B's own higher-author row stands"
            );
        }

        /// Habits: content leg = title (the duel runs on the effective clock).
        #[test]
        fn habits_fold_converges_on_the_higher_author() {
            let (a, b, t) = writers();
            let habit_id = crate::ids::HabitId::from(uuid::Uuid::from_u128(0x605));
            let board = crate::ids::BoardId::from(uuid::Uuid::from_u128(0x603));
            let target =
                crate::habit::HabitTarget::PerDay(crate::habit::NonZeroCount::new(3).unwrap());
            let habit = |title: &str, by: Option<AuthorId>| crate::habit::Habit {
                id: habit_id,
                board,
                title: title.to_owned(),
                description: String::new(),
                target,
                order: 0,
                anchor_time: None,
                anchor_day: None,
                scheduled_days: None,
                reminder: None,
                clocks: crate::habit::HabitClocks::all(t),
                continued_from: None,
                deleted: false,
                by,

                paused_until: None,
                pause_span: None,
            };
            let doc_row = |title: &str, by: Option<AuthorId>| crate::appdata::HabitRecord::Live {
                title: title.to_owned(),
                description: String::new(),
                target,
                order: 0,
                anchor_time: None,
                anchor_day: None,
                scheduled_days: None,
                reminder: None,
                clocks: crate::habit::HabitClocks::all(t),
                continued_from: None,
                by,

                paused_until: None,
                pause_span: None,
            };
            let fold =
                |own: &str, own_author: AuthorId, foreign: &str, foreign_author: AuthorId| {
                    let mut state = crate::habit::HabitState {
                        habits: [(habit_id, habit(own, Some(own_author)))]
                            .into_iter()
                            .collect(),
                        time_log: std::collections::BTreeMap::default(),
                        events: std::collections::BTreeMap::default(),
                    };
                    let rows = [(
                        habit_id.as_uuid().to_string(),
                        doc_row(foreign, Some(foreign_author)),
                    )]
                    .into_iter()
                    .collect();
                    fold_habits(&mut state, &rows, board);
                    (
                        state.habits[&habit_id].title.clone(),
                        state.habits[&habit_id].by,
                    )
                };
            assert_eq!(
                fold("a-habit", a, "b-habit", b),
                ("b-habit".to_owned(), Some(b)),
                "the higher author's content and slot win"
            );
            assert_eq!(
                fold("b-habit", b, "a-habit", a),
                ("b-habit".to_owned(), Some(b)),
                "B's own higher-author row stands"
            );
        }

        // T-TIE-1 (the unified direction, design §4.2): a full-tuple
        // tie — the same `(clock, by)` on both legs — keeps local in
        // every fold. The stored slot makes a full tie mean "the same
        // author wrote the same clock twice", and the local row already
        // holds that exact write; the strict direction matches
        // `authored_tombstone_wins` and the inline legs. Red for the
        // three helper-duel folds until `authored_doc_wins` flips
        // strict; the habits/habit-log pair is the canary that the
        // unification does not regress the already-strict legs.

        /// T-TIE-1, reminder rules: full-tuple tie keeps local insistence.
        #[test]
        fn reminder_rules_full_tuple_tie_keeps_local() {
            let (a, _b, t) = writers();
            let task = crate::ids::TaskId::from(uuid::Uuid::from_u128(0x501));
            let rule_id = crate::ids::ReminderRuleId::from(uuid::Uuid::from_u128(0x701));
            let rule = |insistence: crate::reminders::Insistence| crate::reminders::ReminderRule {
                id: rule_id,
                task,
                kind: crate::reminders::ReminderKind::DueOffset(
                    crate::reminders::ReminderOffset::before(
                        chrono::TimeDelta::try_seconds(-300).unwrap(),
                    )
                    .unwrap(),
                ),
                insistence,
                created_at: t,
                updated_at: t,
                by: Some(a),
            };
            let mut rules = std::collections::BTreeMap::from([(
                rule_id,
                rule(crate::reminders::Insistence::Normal),
            )]);
            let entry = crate::appdata::RulesEntry {
                rules: [(
                    rule_id.as_uuid().to_string(),
                    crate::appdata::RuleEntry::Rule {
                        kind: crate::reminders::ReminderKind::DueOffset(
                            crate::reminders::ReminderOffset::before(
                                chrono::TimeDelta::try_seconds(-300).unwrap(),
                            )
                            .unwrap(),
                        ),
                        created: t,
                        clock: t,
                        insistence: crate::reminders::Insistence::Alarm,
                        by: Some(a),
                    },
                )]
                .into_iter()
                .collect(),
                unknown: std::collections::BTreeMap::new(),
            };
            fold_reminder_rules(&mut rules, task, &entry, false);
            assert_eq!(
                rules[&rule_id].insistence,
                crate::reminders::Insistence::Normal,
                "full-tuple tie keeps local"
            );
        }

        /// T-TIE-1, break rules: full-tuple tie keeps local label.
        #[test]
        fn break_rules_full_tuple_tie_keeps_local() {
            use crate::appdata::BreakRuleEntry;
            let (a, _b, t) = writers();
            let break_id = crate::ids::BreakRuleId::from(uuid::Uuid::from_u128(0x702));
            let board = crate::ids::BoardId::from(uuid::Uuid::from_u128(0x603));
            let rule = |label: &str| crate::reminders::BreakRule {
                id: break_id,
                board,
                label: label.to_owned(),
                threshold: crate::tracking::WorkThreshold::try_new(
                    chrono::TimeDelta::try_seconds(1_500).unwrap(),
                )
                .unwrap(),
                insistence: crate::reminders::Insistence::Normal,
                created_at: t,
                by: Some(a),
            };
            let mut rules = std::collections::BTreeMap::from([(break_id, rule("a-break"))]);
            let rows = [(
                break_id.as_uuid().to_string(),
                BreakRuleEntry::Rule {
                    label: "b-break".to_owned(),
                    threshold: crate::tracking::WorkThreshold::try_new(
                        chrono::TimeDelta::try_seconds(1_500).unwrap(),
                    )
                    .unwrap(),
                    created: t,
                    clock: t,
                    insistence: crate::reminders::Insistence::Normal,
                    by: Some(a),
                },
            )]
            .into_iter()
            .collect();
            fold_break_rules(&mut rules, &rows, board);
            assert_eq!(
                rules[&break_id].label, "a-break",
                "full-tuple tie keeps local"
            );
        }

        /// T-TIE-1, time entries: full-tuple tie keeps local title.
        #[test]
        fn time_entries_full_tuple_tie_keeps_local() {
            let (a, _b, t) = writers();
            let entry_id = crate::ids::TimeEntryId::from(uuid::Uuid::from_u128(0x704));
            let task = crate::ids::TaskId::from(uuid::Uuid::from_u128(0x501));
            let entry = |title: &str| crate::tracking::TimeEntry {
                id: entry_id,
                task,
                task_title: title.to_owned(),
                start: t,
                end: None,
                created_at: t,
                updated_at: t,
                kind: crate::tracking::TimeEntryKind::Work,
                by: Some(a),
                start_stamp: None,
                end_stamp: None,
            };
            let mut tracking = crate::tracking::TrackingState {
                entries: [(entry_id, entry("a-title"))].into_iter().collect(),
            };
            let rows = [(
                entry_id.as_uuid().to_string(),
                crate::appdata::TimeEntryRecord::Entry {
                    task: Some("1281".to_owned()),
                    title: "b-title".to_owned(),
                    start: t,
                    end: None,
                    created: t,
                    clock: t,
                    kind: crate::tracking::TimeEntryKind::Work,
                    by: Some(a),
                    start_stamp: None,
                    end_stamp: None,
                },
            )]
            .into_iter()
            .collect();
            let cards = [("1281".to_owned(), task)].into_iter().collect();
            fold_time_entries(&mut tracking, &rows, &cards);
            assert_eq!(
                tracking.entries[&entry_id].task_title, "a-title",
                "full-tuple tie keeps local"
            );
        }

        /// T-TIE-1, habits (already strict — the canary): a full-tuple
        /// tie on the effective clock keeps local title.
        #[test]
        fn habits_full_tuple_tie_keeps_local() {
            let (a, _b, t) = writers();
            let habit_id = crate::ids::HabitId::from(uuid::Uuid::from_u128(0x705));
            let board = crate::ids::BoardId::from(uuid::Uuid::from_u128(0x603));
            let target =
                crate::habit::HabitTarget::PerDay(crate::habit::NonZeroCount::new(3).unwrap());
            let habit = |title: &str| crate::habit::Habit {
                id: habit_id,
                board,
                title: title.to_owned(),
                description: String::new(),
                target,
                order: 0,
                anchor_time: None,
                anchor_day: None,
                scheduled_days: None,
                reminder: None,
                clocks: crate::habit::HabitClocks::all(t),
                continued_from: None,
                deleted: false,
                by: Some(a),

                paused_until: None,
                pause_span: None,
            };
            let mut state = crate::habit::HabitState {
                habits: [(habit_id, habit("a-habit"))].into_iter().collect(),
                time_log: std::collections::BTreeMap::default(),
                events: std::collections::BTreeMap::default(),
            };
            let rows = [(
                habit_id.as_uuid().to_string(),
                crate::appdata::HabitRecord::Live {
                    title: "b-habit".to_owned(),
                    description: String::new(),
                    target,
                    order: 0,
                    anchor_time: None,
                    anchor_day: None,
                    scheduled_days: None,
                    reminder: None,
                    clocks: crate::habit::HabitClocks::all(t),
                    continued_from: None,
                    by: Some(a),

                    paused_until: None,
                    pause_span: None,
                },
            )]
            .into_iter()
            .collect();
            fold_habits(&mut state, &rows, board);
            assert_eq!(
                state.habits[&habit_id].title, "a-habit",
                "full-tuple tie keeps local"
            );
        }

        // T-TIE-1's habit-log canary is retired with the legacy
        // section's `(clock, by)` duel (D-4): the shim's only
        // competition is the tombstone slot, and its tie behavior is
        // pinned by `fold_habit_events_tombstone_is_idempotent_under_refold`.
        // The habits leg above still canaries the unification.

        // T-ADOPT-1 (the amnesia cell, evidence report §4): the
        // reader's adoption must stamp the *document row's* author
        // into the stored slot, so the next cycle's duel (and the next
        // flush) rank on the true writer, never the reader. Cell:
        // writer rank b, doc rank d, reader rank c with b < d < c —
        // the reader adopts D in cycle 1, folds D again in cycle 2,
        // and must converge with the writer on (content, by). Red
        // until the adoption arms stamp `by: *by` and the duel legs
        // read the stored slot.

        /// T-ADOPT-1, reminder rules.
        #[test]
        fn reminder_rules_adoption_stamps_the_document_author() {
            let (b, d, _c, t1, t2) = band();
            let task = crate::ids::TaskId::from(uuid::Uuid::from_u128(0x501));
            let rule_id = crate::ids::ReminderRuleId::from(uuid::Uuid::from_u128(0x801));
            let local = crate::reminders::ReminderRule {
                id: rule_id,
                task,
                kind: crate::reminders::ReminderKind::DueOffset(
                    crate::reminders::ReminderOffset::before(
                        chrono::TimeDelta::try_seconds(-300).unwrap(),
                    )
                    .unwrap(),
                ),
                insistence: crate::reminders::Insistence::Normal,
                created_at: t1,
                updated_at: t1,
                by: Some(b),
            };
            let doc_row = crate::appdata::RuleEntry::Rule {
                kind: crate::reminders::ReminderKind::DueOffset(
                    crate::reminders::ReminderOffset::before(
                        chrono::TimeDelta::try_seconds(-600).unwrap(),
                    )
                    .unwrap(),
                ),
                created: t2,
                clock: t2,
                insistence: crate::reminders::Insistence::Alarm,
                by: Some(d),
            };
            let entry = crate::appdata::RulesEntry {
                rules: [(rule_id.as_uuid().to_string(), doc_row)]
                    .into_iter()
                    .collect(),
                unknown: std::collections::BTreeMap::new(),
            };
            let mut rules = std::collections::BTreeMap::from([(rule_id, local)]);
            fold_reminder_rules(&mut rules, task, &entry, false);
            fold_reminder_rules(&mut rules, task, &entry, false);
            let survivor = &rules[&rule_id];
            assert_eq!(
                (survivor.insistence, survivor.by),
                (crate::reminders::Insistence::Alarm, Some(d)),
                "the reader converges with the writer on (content, by)"
            );
        }

        /// T-ADOPT-1, break rules.
        #[test]
        fn break_rules_adoption_stamps_the_document_author() {
            use crate::appdata::BreakRuleEntry;
            let (b, d, _c, t1, t2) = band();
            let break_id = crate::ids::BreakRuleId::from(uuid::Uuid::from_u128(0x802));
            let board = crate::ids::BoardId::from(uuid::Uuid::from_u128(0x603));
            let local = crate::reminders::BreakRule {
                id: break_id,
                board,
                label: "b-break".to_owned(),
                threshold: crate::tracking::WorkThreshold::try_new(
                    chrono::TimeDelta::try_seconds(1_500).unwrap(),
                )
                .unwrap(),
                insistence: crate::reminders::Insistence::Normal,
                created_at: t1,
                by: Some(b),
            };
            let rows = [(
                break_id.as_uuid().to_string(),
                BreakRuleEntry::Rule {
                    label: "d-break".to_owned(),
                    threshold: crate::tracking::WorkThreshold::try_new(
                        chrono::TimeDelta::try_seconds(1_500).unwrap(),
                    )
                    .unwrap(),
                    created: t2,
                    clock: t2,
                    insistence: crate::reminders::Insistence::Normal,
                    by: Some(d),
                },
            )]
            .into_iter()
            .collect();
            let mut rules = std::collections::BTreeMap::from([(break_id, local)]);
            fold_break_rules(&mut rules, &rows, board);
            fold_break_rules(&mut rules, &rows, board);
            let survivor = &rules[&break_id];
            assert_eq!(
                (survivor.label.as_str(), survivor.by),
                ("d-break", Some(d)),
                "the reader converges with the writer on (content, by)"
            );
        }

        /// T-ADOPT-1, time entries.
        #[test]
        fn time_entries_adoption_stamps_the_document_author() {
            let (b, d, _c, t1, t2) = band();
            let entry_id = crate::ids::TimeEntryId::from(uuid::Uuid::from_u128(0x804));
            let task = crate::ids::TaskId::from(uuid::Uuid::from_u128(0x501));
            let local = crate::tracking::TimeEntry {
                id: entry_id,
                task,
                task_title: "b-title".to_owned(),
                start: t1,
                end: None,
                created_at: t1,
                updated_at: t1,
                kind: crate::tracking::TimeEntryKind::Work,
                by: Some(b),
                start_stamp: None,
                end_stamp: None,
            };
            let rows = [(
                entry_id.as_uuid().to_string(),
                crate::appdata::TimeEntryRecord::Entry {
                    task: Some("1281".to_owned()),
                    title: "d-title".to_owned(),
                    start: t2,
                    end: None,
                    created: t2,
                    clock: t2,
                    kind: crate::tracking::TimeEntryKind::Work,
                    by: Some(d),
                    start_stamp: None,
                    end_stamp: None,
                },
            )]
            .into_iter()
            .collect();
            let cards = [("1281".to_owned(), task)].into_iter().collect();
            let mut tracking = crate::tracking::TrackingState {
                entries: [(entry_id, local)].into_iter().collect(),
            };
            fold_time_entries(&mut tracking, &rows, &cards);
            fold_time_entries(&mut tracking, &rows, &cards);
            let survivor = &tracking.entries[&entry_id];
            assert_eq!(
                (survivor.task_title.as_str(), survivor.by),
                ("d-title", Some(d)),
                "the reader converges with the writer on (content, by)"
            );
        }

        /// T-ADOPT-1, habits.
        #[test]
        fn habits_adoption_stamps_the_document_author() {
            let (b, d, _c, t1, t2) = band();
            let habit_id = crate::ids::HabitId::from(uuid::Uuid::from_u128(0x805));
            let board = crate::ids::BoardId::from(uuid::Uuid::from_u128(0x603));
            let target =
                crate::habit::HabitTarget::PerDay(crate::habit::NonZeroCount::new(3).unwrap());
            let local = crate::habit::Habit {
                id: habit_id,
                board,
                title: "b-habit".to_owned(),
                description: String::new(),
                target,
                order: 0,
                anchor_time: None,
                anchor_day: None,
                scheduled_days: None,
                reminder: None,
                clocks: crate::habit::HabitClocks::all(t1),
                continued_from: None,
                deleted: false,
                by: Some(b),

                paused_until: None,
                pause_span: None,
            };
            let rows = [(
                habit_id.as_uuid().to_string(),
                crate::appdata::HabitRecord::Live {
                    title: "d-habit".to_owned(),
                    description: String::new(),
                    target,
                    order: 7,
                    anchor_time: None,
                    anchor_day: None,
                    scheduled_days: None,
                    reminder: None,
                    clocks: crate::habit::HabitClocks::all(t2),
                    continued_from: None,
                    by: Some(d),

                    paused_until: None,
                    pause_span: None,
                },
            )]
            .into_iter()
            .collect();
            let mut state = crate::habit::HabitState {
                habits: [(habit_id, local)].into_iter().collect(),
                time_log: std::collections::BTreeMap::default(),
                events: std::collections::BTreeMap::default(),
            };
            fold_habits(&mut state, &rows, board);
            fold_habits(&mut state, &rows, board);
            let survivor = &state.habits[&habit_id];
            assert_eq!(
                (survivor.title.as_str(), survivor.order, survivor.by),
                ("d-habit", 7, Some(d)),
                "the reader converges with the writer on (content, by)"
            );
        }

        /// T-ADOPT-1, habit log (re-pointed to the shim, D-6): the
        /// document row's author rides the synthesized event; the
        /// chunk-5 C7 map deletion removed the local duel twin — the
        /// synthesized events ARE the converged facts.
        #[test]
        fn habit_log_adoption_stamps_the_document_author() {
            let (_b, d, _c, _t1, t2) = band();
            let habit_id = crate::ids::HabitId::from(uuid::Uuid::from_u128(0x806));
            let log_key = crate::habit::HabitLogKey::parse_wire_form(
                "00000000-0000-0000-0000-000000000806|2026-01-01",
            )
            .unwrap();
            let rows = [(
                log_key.wire_form(),
                crate::appdata::HabitLogRecord::Entry {
                    count: 5,
                    clock: t2,
                    by: Some(d),

                    skip: false,
                },
            )]
            .into_iter()
            .collect();
            let mut state = crate::habit::HabitState {
                habits: std::collections::BTreeMap::new(),
                time_log: std::collections::BTreeMap::default(),
                events: std::collections::BTreeMap::default(),
            };
            fold_legacy_habit_log(&mut state, &rows);
            fold_legacy_habit_log(&mut state, &rows);
            assert_eq!(state.events.len(), 5, "five ordinals, deterministically");
            for ordinal in 0..5_u32 {
                let id = crate::habit_event::legacy_habit_event_id(
                    habit_id,
                    log_key.window.as_date(),
                    t2,
                    Some(ordinal),
                );
                assert_eq!(
                    state.events[&id].by,
                    Some(d),
                    "the author leg rides the event"
                );
            }
        }
    }
}

// T-PROP-2' (the law, design plan §5): for any multiset of sidecar
// facts the fold is a true `max` over the `(clock, by)` tuple — the
// same survivor `(content, by)` for every arrival permutation, every
// cycle partition, every reader identity inside or outside the
// writers' band, and across restarts (here: the document roundtrip;
// the real SQLite restart permutation runs at the storage-crate
// integration layer, the lowest layer that can express it — the
// domain crate must not depend on storage).
#[cfg(test)]
mod sidecar_convergence_prop {
    use crate::ids::AuthorId;
    use crate::merge_testutil::{BASE, ts};
    use proptest::prelude::*;

    use super::{
        effective_clock, fold_break_rules, fold_habits, fold_reminder_rules, fold_time_entries,
    };

    fn author(hex: u128) -> AuthorId {
        AuthorId::from_uuid(uuid::Uuid::from_u128(hex))
    }

    const POOL: [u128; 6] = [
        0x00A1_5100_0000_0001,
        0x00B2_5200_0000_0002,
        0x00C0_C300_0000_0003,
        0x00D0_D400_0000_0004,
        0x00E0_E500_0000_0005,
        0x00F0_F600_0000_0006,
    ];

    /// One sidecar fact: a writer's `(clock, by, content_index)` row.
    #[derive(Clone, Debug)]
    struct Fact {
        clock: i64,
        by: Option<AuthorId>,
        content: u32,
    }

    impl Fact {
        /// The duel rank — the law's total order.
        fn rank(&self) -> (chrono::DateTime<chrono::Utc>, Option<AuthorId>) {
            (ts(self.clock), self.by)
        }
    }

    fn author_strategy() -> impl Strategy<Value = Option<AuthorId>> {
        prop::option::of(0_usize..6).prop_map(|slot| slot.map(|slot| author(POOL[slot])))
    }

    /// 1-3 writers with pairwise-distinct `(clock, by)` tuples so the
    /// law's max is unambiguous; clocks are equal/unequal at random.
    /// (Documents carry at most one row per key, so the arrival model
    /// is one fact per cycle-document — the realistic partial-section
    /// shape.)
    fn facts_strategy() -> impl Strategy<Value = Vec<Fact>> {
        (1_usize..=3_usize, proptest::bool::ANY)
            .prop_flat_map(|(n, equal_clocks)| {
                prop::collection::vec((0_u32..3, author_strategy()), n).prop_map(move |contents| {
                    let mut facts: Vec<Fact> = contents
                        .into_iter()
                        .enumerate()
                        .map(|(i, (content, by))| Fact {
                            clock: BASE
                                + if equal_clocks {
                                    0
                                } else {
                                    60 * i64::try_from(i).expect("bounded writers")
                                },
                            by,
                            content: content + 1,
                        })
                        .collect();
                    facts.sort_by_key(Fact::rank);
                    facts.dedup_by_key(|fact| fact.rank());
                    facts
                })
            })
            .prop_filter("tuples must be distinct", |facts| {
                let mut ranks: Vec<_> = facts.iter().map(Fact::rank).collect();
                ranks.sort();
                ranks.dedup();
                facts.len() == ranks.len() && !facts.is_empty()
            })
    }

    /// The expected survivor of a fact multiset: the max tuple's
    /// content (the law's oracle).
    fn expected(facts: impl IntoIterator<Item = Fact>) -> Fact {
        facts.into_iter().max_by_key(Fact::rank).expect("nonempty")
    }

    /// The document roundtrip restart: state through the wire shape,
    /// exactly what a restart re-reads.
    fn restart<T>(state: &T) -> T
    where
        T: serde::de::DeserializeOwned + serde::Serialize,
    {
        let wire = serde_json::to_vec(state).expect("state serializes");
        serde_json::from_slice(&wire).expect("state decodes")
    }

    fn map<T, K: Ord, I: IntoIterator<Item = (K, T)>>(rows: I) -> std::collections::BTreeMap<K, T> {
        rows.into_iter().collect()
    }

    proptest! {
        #![proptest_config(proptest::test_runner::Config::with_cases(256))]

        #[test]
        fn sidecar_folds_are_a_true_max_over_the_tuple(
            facts in facts_strategy(),
            cycles in 1_usize..=3,
            seed in 0_usize..=3_usize,
            arrival in prop::collection::vec(0_usize..=2_usize, 3),
        ) {
            let n = facts.len();
            let board = crate::ids::BoardId::from(uuid::Uuid::from_u128(0x603));
            let task = crate::ids::TaskId::from(uuid::Uuid::from_u128(0x501));

            // The reader's seed: its locally-synced survivor of the
            // `seed`-fact prefix (a row per key, so the prefix max —
            // identities inside and outside the writers' band are both
            // generated by the author pool).
            let seed_bound = seed.min(n);
            let seeded = facts[..seed_bound].to_vec();
            // The arrived multiset: one fact per cycle-document (the
            // arrival index picks which).
            let mut arrived = seeded.clone();
            for c in 0..cycles {
                arrived.push(facts[arrival[c] % n].clone());
            }
            let want = expected(arrived);
            let want_by = want.by;
            let want_clock = ts(want.clock);

            // ---- reminder rules ------------------------------------
            {
                let rule_id = crate::ids::ReminderRuleId::from(uuid::Uuid::from_u128(0x901));
                let local = |fact: &Fact| crate::reminders::ReminderRule {
                    id: rule_id,
                    task,
                    kind: crate::reminders::ReminderKind::DueOffset(
                        crate::reminders::ReminderOffset::before(
                            chrono::TimeDelta::try_seconds(-300).unwrap(),
                        )
                        .unwrap(),
                    ),
                    insistence: if fact.content == 1 {
                        crate::reminders::Insistence::Normal
                    } else {
                        crate::reminders::Insistence::Alarm
                    },
                    created_at: ts(fact.clock),
                    updated_at: ts(fact.clock),
                    by: fact.by,
                };
                let doc = |fact: &Fact| {
                    (
                        rule_id.as_uuid().to_string(),
                        crate::appdata::RuleEntry::Rule {
                            kind: crate::reminders::ReminderKind::DueOffset(
                                crate::reminders::ReminderOffset::before(
                                    chrono::TimeDelta::try_seconds(-300).unwrap(),
                                )
                                .unwrap(),
                            ),
                            created: ts(fact.clock),
                            clock: ts(fact.clock),
                            insistence: if fact.content == 1 {
                                crate::reminders::Insistence::Normal
                            } else {
                                crate::reminders::Insistence::Alarm
                            },
                            by: fact.by,
                        },
                    )
                };
                let mut rules = map(seeded.iter().map(|fact| (rule_id, local(fact))));
                for c in 0..cycles {
                    let entry = crate::appdata::RulesEntry {
                        rules: map(std::iter::once(doc(&facts[arrival[c] % n]))),
                        unknown: std::collections::BTreeMap::new(),
                    };
                    fold_reminder_rules(&mut rules, task, &entry, false);
                    rules = restart(&rules);
                }
                let survivor = &rules[&rule_id];
                let want_insistence = if want.content == 1 {
                    crate::reminders::Insistence::Normal
                } else {
                    crate::reminders::Insistence::Alarm
                };
                prop_assert_eq!(survivor.insistence, want_insistence);
                prop_assert_eq!((survivor.by, survivor.updated_at), (want_by, want_clock));
            }

            // ---- break rules ---------------------------------------
            {
                let break_id = crate::ids::BreakRuleId::from(uuid::Uuid::from_u128(0x902));
                let local = |fact: &Fact| crate::reminders::BreakRule {
                    id: break_id,
                    board,
                    label: format!("break-{}", fact.content),
                    threshold: crate::tracking::WorkThreshold::try_new(
                        chrono::TimeDelta::try_seconds(1_500).unwrap(),
                    )
                    .unwrap(),
                    insistence: crate::reminders::Insistence::Normal,
                    created_at: ts(fact.clock),
                    by: fact.by,
                };
                let doc = |fact: &Fact| {
                    (
                        break_id.as_uuid().to_string(),
                        crate::appdata::BreakRuleEntry::Rule {
                            label: format!("break-{}", fact.content),
                            threshold: crate::tracking::WorkThreshold::try_new(
                                chrono::TimeDelta::try_seconds(1_500).unwrap(),
                            )
                            .unwrap(),
                            created: ts(fact.clock),
                            clock: ts(fact.clock),
                            insistence: crate::reminders::Insistence::Normal,
                            by: fact.by,
                        },
                    )
                };
                let mut rules = map(seeded.iter().map(|fact| (break_id, local(fact))));
                for c in 0..cycles {
                    let rows = map(std::iter::once(doc(&facts[arrival[c] % n])));
                    fold_break_rules(&mut rules, &rows, board);
                    rules = restart(&rules);
                }
                let survivor = &rules[&break_id];
                let want_label = format!("break-{}", want.content);
                prop_assert_eq!(&survivor.label, &want_label);
                prop_assert_eq!((survivor.by, survivor.created_at), (want_by, want_clock));
            }

            // ---- time entries --------------------------------------
            {
                let entry_id = crate::ids::TimeEntryId::from(uuid::Uuid::from_u128(0x904));
                let cards = [("1".to_owned(), task)].into_iter().collect::<std::collections::BTreeMap<_, _>>();
                let local = |fact: &Fact| crate::tracking::TimeEntry {
                    id: entry_id,
                    task,
                    task_title: format!("title-{}", fact.content),
                    start: ts(fact.clock),
                    end: None,
                    created_at: ts(fact.clock),
                    updated_at: ts(fact.clock),
                    kind: crate::tracking::TimeEntryKind::Work,
                    by: fact.by,
                    start_stamp: None,
                    end_stamp: None,
                };
                let doc = |fact: &Fact| {
                    (
                        entry_id.as_uuid().to_string(),
                        crate::appdata::TimeEntryRecord::Entry {
                            task: Some("1".to_owned()),
                            title: format!("title-{}", fact.content),
                            start: ts(fact.clock),
                            end: None,
                            created: ts(fact.clock),
                            clock: ts(fact.clock),
                            kind: crate::tracking::TimeEntryKind::Work,
                            by: fact.by,
                        start_stamp: None,
                        end_stamp: None,
                        },
                    )
                };
                let mut tracking = crate::tracking::TrackingState {
                    entries: map(seeded.iter().map(|fact| (entry_id, local(fact)))),
                };
                for c in 0..cycles {
                    let rows = map(std::iter::once(doc(&facts[arrival[c] % n])));
                    fold_time_entries(&mut tracking, &rows, &cards);
                    tracking = restart(&tracking);
                }
                let survivor = &tracking.entries[&entry_id];
                let want_title = format!("title-{}", want.content);
                prop_assert_eq!(&survivor.task_title, &want_title);
                prop_assert_eq!((survivor.by, survivor.updated_at), (want_by, want_clock));
            }

            // ---- habits --------------------------------------------
            {
                let habit_id = crate::ids::HabitId::from(uuid::Uuid::from_u128(0x905));
                let target =
                    crate::habit::HabitTarget::PerDay(crate::habit::NonZeroCount::new(3).unwrap());
                let local = |fact: &Fact| crate::habit::Habit {
                    id: habit_id,
                    board,
                    title: format!("habit-{}", fact.content),
                    description: String::new(),
                    target,
                    order: 0,
                    anchor_time: None,
                    anchor_day: None,
                    scheduled_days: None,
                    reminder: None,
                    clocks: crate::habit::HabitClocks::all(ts(fact.clock)),
                    continued_from: None,
                    deleted: false,
                    by: fact.by,

        paused_until: None,
                    pause_span: None,
    };
                let doc = |fact: &Fact| {
                    (
                        habit_id.as_uuid().to_string(),
                        crate::appdata::HabitRecord::Live {
                            title: format!("habit-{}", fact.content),
                            description: String::new(),
                            target,
                            order: 0,
                            anchor_time: None,
                            anchor_day: None,
                            scheduled_days: None,
                            reminder: None,
                            clocks: crate::habit::HabitClocks::all(ts(fact.clock)),
                            continued_from: None,
                            by: fact.by,

        paused_until: None,
                        pause_span: None,
    },
                    )
                };
                let mut state = crate::habit::HabitState {
                    habits: map(seeded.iter().map(|fact| (habit_id, local(fact)))),
            time_log: std::collections::BTreeMap::default(),
            events: std::collections::BTreeMap::default(),
        };
                for c in 0..cycles {
                    let rows = map(std::iter::once(doc(&facts[arrival[c] % n])));
                    fold_habits(&mut state, &rows, board);
                    state = restart(&state);
                }
                let survivor = &state.habits[&habit_id];
                let want_title = format!("habit-{}", want.content);
                prop_assert_eq!(&survivor.title, &want_title);
                prop_assert_eq!(
                    (survivor.by, effective_clock(survivor)),
                    (want_by, want_clock)
                );
            }

            // ---- habit log (retired) ---------------------------------
            // The legacy section's `(clock, by)`-max convergence leg is
            // retired with the duel itself (D-4): the shim mints
            // deterministic ids, so *identical* facts converge by
            // construction (`legacy_shim_synthesizes_the_same_ids_as_
            // the_chunk3_remap`), and *clock-drifted* copies of "the
            // same" facts keep both events until the ≤ 180 d age-out —
            // the R2 transitional semantics, pinned by
            // `r2_legacy_clock_drift_currently_pins_count_inflation_
            // until_age_out` rather than propped by a survivor law.
        }
    }
}
