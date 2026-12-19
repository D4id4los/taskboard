// SPDX-License-Identifier: AGPL-3.0-only
//! CLI output contract (ADR 0009 §output): typed serde projections —
//! never the domain's serde shapes — rendered as human text or, under
//! `--json`, as JSON on stdout. Runtime failures print
//! `{"error":{"kind":…}}` on stderr; the `kind` strings come from
//! [`crate::commands::CommandError::error_kind`].
//!
//! Stability: the JSON payload shapes are internal-but-scriptable and
//! explicitly *not* versioned-guaranteed (backlog: JSON schema
//! versioning). No projection type ever carries a secret.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

use taskboard_domain::{AppState, SyncErrorKind, SyncPhase, SyncStatus, Task, TaskId};

/// The `export --what pdf` receipt (#624 stage B): the written file's
/// path, the rendered page count, and the viewer-open outcome — typed,
/// never fatal (the written file is the deliverable). Rides the normal
/// `--json` envelope (the file-writing leg's contract), unlike the
/// csv/json payload families' raw stdout.
#[cfg(feature = "pdf-export")]
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct PdfExportReceipt {
    /// The absolute path of the written pdf.
    pub path: std::path::PathBuf,
    /// The physical pages rendered.
    pub pages: usize,
    /// The viewer-open outcome.
    pub opened: OpenOutcome,
}

/// The viewer-open outcome of the pdf leg.
#[cfg(feature = "pdf-export")]
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "kebab-case")]
pub enum OpenOutcome {
    /// The system viewer was spawned with the file.
    Opened,
    /// No open was attempted (`--no-open`, the config posture, or the
    /// session lane — the daemon never owns the user's display).
    Skipped,
    /// The open was attempted and failed, typed; the exit code stays 0.
    Failed(OpenFailure),
}

/// The typed viewer-open failure classes.
#[cfg(feature = "pdf-export")]
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum OpenFailure {
    /// No platform helper found.
    NotFound,
    /// The helper spawn failed.
    Spawn,
    /// No display session (Linux headless).
    NoDisplay,
}

#[cfg(feature = "pdf-export")]
impl From<&crate::pdf::deliver::OpenError> for OpenFailure {
    fn from(err: &crate::pdf::deliver::OpenError) -> Self {
        match err {
            crate::pdf::deliver::OpenError::NotFound => Self::NotFound,
            crate::pdf::deliver::OpenError::Spawn(_) => Self::Spawn,
            crate::pdf::deliver::OpenError::NoDisplay => Self::NoDisplay,
        }
    }
}

/// One row of `boards list` (remote Deck ids — what `boards select`
/// consumes).
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct BoardsListEntry {
    /// Remote Deck board id.
    pub id: u64,
    /// Board title.
    pub title: String,
    /// Archived on the server.
    pub archived: bool,
    /// Soft-deleted on the server.
    pub deleted: bool,
}

/// The `boards roster` payload: one row per non-deleted local board,
/// deterministic order, plus the standalone posture note.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct BoardsRosterView {
    /// One row per live board (non-deleted), D5 order.
    pub boards: Vec<BoardRosterRow>,
    /// The standalone posture note, present exactly when no sync
    /// connector is configured (`skip_serializing_if` — the
    /// [`ErrorBody`] precedent).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// One board's roster row. Secrets cannot appear: every field derives
/// from `Board`'s public identity/binding fields.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct BoardRosterRow {
    /// Local board id, uuid hand-over form (the `BoardInfo` precedent:
    /// domain newtypes carry no serde; the adapter converts at the
    /// seam).
    pub id: String,
    /// Board title, verbatim.
    pub title: String,
    /// Archived flag (archived boards stay commandable; the roster is
    /// the surface that keeps them visible).
    pub archived: bool,
    /// The binding's structural channel: `"deck"` | `"files"`, or null
    /// when unbound. Derived by the one shared detector, kebab at the
    /// seam.
    pub channel: Option<String>,
    /// The binding's connector name (config-minted kebab tag,
    /// `ConnectorId::as_str`), or null when unbound.
    pub connector: Option<String>,
}

/// The list-render due banner: `null` / `"overdue"` / `"due-soon"` in
/// the `--json` payload. Banner truth only — derived from the task's
/// own due date, ignoring rules, deliveries, snoozes, and mute.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DueMarker {
    /// Live, open, due date in the past.
    Overdue,
    /// Live, open, due within the horizon.
    DueSoon,
}

/// The due-marker context of one list render: the domain-computed
/// overdue/due-soon id sets, computed once per render (O(n)), looked up
/// per row.
#[derive(Debug, Clone, Default)]
pub struct DueContext {
    overdue: HashSet<TaskId>,
    due_soon: HashSet<TaskId>,
}

impl DueContext {
    /// Computes the sets for one render instant (one `now` per render —
    /// presentation, real clock).
    #[must_use]
    pub fn compute(state: &AppState, now: DateTime<Utc>) -> Self {
        Self {
            overdue: task_ids(taskboard_domain::overdue_tasks(&state.tasks, now)),
            due_soon: task_ids(taskboard_domain::due_soon(
                &state.tasks,
                now,
                crate::commands::tasks::DUE_SOON_HORIZON,
            )),
        }
    }

    /// The row's marker, by set membership.
    #[must_use]
    pub fn marker_of(&self, task: &Task) -> Option<DueMarker> {
        if self.overdue.contains(&task.id) {
            Some(DueMarker::Overdue)
        } else if self.due_soon.contains(&task.id) {
            Some(DueMarker::DueSoon)
        } else {
            None
        }
    }
}

fn task_ids<'a>(tasks: impl IntoIterator<Item = &'a Task>) -> HashSet<TaskId> {
    tasks.into_iter().map(|t| t.id).collect()
}

/// One task projection. `id`/`stack_id` are the local uuid strings
/// (`tasks list --json` is the scripting id source); `done` is the
/// boolean view over the completion timestamp.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct TaskRow {
    /// Local task uuid.
    pub id: String,
    /// Task title.
    pub title: String,
    /// Completed?
    pub done: bool,
    /// Sort order within the stack.
    pub order: i64,
    /// Due date (ISO-8601) or `None`.
    pub duedate: Option<DateTime<Utc>>,
    /// The due banner marker (`null` when neither overdue nor due
    /// soon).
    pub due_marker: Option<DueMarker>,
    /// Owning stack's local uuid.
    pub stack_id: String,
    /// Owning stack's title.
    pub stack_title: String,
    /// Attached label titles (deterministic set order).
    pub labels: Vec<String>,
    /// Scheduled start (ISO-8601) or `None`.
    pub scheduled: Option<DateTime<Utc>>,
    /// Estimated effort in whole seconds, or `None` (unestimated).
    pub effort: Option<u64>,
    /// The canonical hyphenated importance level name (`"very-low"` …),
    /// or `None` (unset).
    pub importance: Option<String>,
    /// The canonical hyphenated urgency level name, or `None` (unset).
    pub urgency: Option<String>,
}

/// One stack group of the task list.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct StackGroup {
    /// Local stack uuid.
    pub id: String,
    /// Stack title.
    pub title: String,
    /// Sort position within the board.
    pub order: i64,
    /// The stack's tasks in canonical order.
    pub tasks: Vec<TaskRow>,
}

/// The `tasks list` payload: stack groups in board order plus the
/// current sync status footer.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct TaskList {
    /// Stack groups in board order.
    pub stacks: Vec<StackGroup>,
    /// Current sync status.
    pub sync: SyncStatusView,
}

/// The sync status footer shared by payloads that report one.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SyncStatusView {
    /// `"idle" | "syncing" | "offline" | "failed"`.
    pub phase: String,
    /// Last successful full sync (ISO-8601) or `None`.
    pub last_success: Option<DateTime<Utc>>,
    /// Outbox depth (pending operations).
    pub pending_ops: u32,
    /// The failure classification when `phase == "failed"`.
    pub error_kind: Option<String>,
    /// Process-lifetime sync counters (cumulative per engine process
    /// run; never persisted — a restart resets them).
    pub cycles: u64,
    /// Ops successfully pushed.
    pub pushes: u64,
    /// Remote entities pulled (merged).
    pub pulls: u64,
    /// Cycles that ended in a failure.
    pub failures: u64,
    /// Offline transitions lived through.
    pub offline_episodes: u64,
    /// Wall duration of the board's last cycle, in milliseconds (`None`
    /// = no cycle counted yet). Flat number on the wire — never a
    /// `{secs, nanos}` pair.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_cycle_ms: Option<u64>,
    /// The board's sidecar-document warning, typed and flat (D-S2's
    /// loud fence): `None` = healthy (a read document, or the ruled
    /// silence). Additive with the `connectors` precedent — no protocol
    /// bump; `Healthy` serializes as absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sidecar: Option<SidecarHealthView>,
}

/// The typed sidecar warning (ADR 0009's flat envelope): a kebab/snake
/// `reason` tag plus the format version where the reason carries one.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SidecarHealthView {
    /// `"format_too_new" | "transport" | "decode" | "foreign_board"`.
    pub reason: String,
    /// The document's too-new format version (`format_too_new` only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format: Option<u32>,
}

/// One connector's status row (D6-3): the derived health aggregate over
/// its bound boards' sync rows, and those boards in board-id order. A
/// zero-bound connector carries the default `health` and an empty
/// `boards` — configured-and-idle, never hidden.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ConnectorStatusView {
    /// The config-minted connector name (the `--connector` token).
    pub name: String,
    /// The health aggregate over this connector's bound boards
    /// (`aggregate_rows`, the domain fold — attribution is derived from
    /// bindings, never stored).
    pub health: SyncStatusView,
    /// The connector's bound boards, board-id order.
    pub boards: Vec<BoardStatusView>,
}

/// One board's status row in the status answer's arrays (D6-3/D6-4).
/// The `Option` fields serialize as `null`, never absent — inside the
/// arrays the keys are always present (the "local-only" fact is the
/// nulls, structurally distinguishable from a skipped key).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BoardStatusView {
    /// Local board uuid.
    pub board: String,
    /// Board title.
    pub title: String,
    /// The bound remote board id; `null` = local-only.
    pub remote: Option<u64>,
    /// The derived connector attribution (the binding's tag); `null` =
    /// local-only.
    pub connector: Option<String>,
    /// The board's sync map row, or the default when none exists yet
    /// (e.g. a just-bound board before its first cycle). Stranded ops
    /// of an unbound board are *not* counted here — that count is the
    /// unbind receipt's and `read_scope`'s job.
    pub sync: SyncStatusView,
}

impl SyncStatusView {
    /// Projects a domain status; never leaks domain serde casing.
    #[must_use]
    pub fn new(status: &SyncStatus) -> Self {
        let (phase, error_kind) = match status.phase {
            SyncPhase::Idle => ("idle", None),
            SyncPhase::Syncing => ("syncing", None),
            SyncPhase::Offline => ("offline", None),
            SyncPhase::Failed { last_error } => {
                ("failed", Some(sync_error_kind(last_error).to_owned()))
            }
        };
        Self {
            phase: phase.to_owned(),
            last_success: status.last_success,
            pending_ops: status.pending_ops,
            error_kind,
            cycles: status.counters.cycles,
            pushes: status.counters.pushes,
            pulls: status.counters.pulls,
            failures: status.counters.failures,
            offline_episodes: status.counters.offline_episodes,
            last_cycle_ms: status
                .counters
                .last_cycle
                .map(|d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX)),
            sidecar: sidecar_view(status.sidecar),
        }
    }
}

/// Projects the domain health into the flat typed view; healthy is
/// absent on the wire.
#[must_use]
pub fn sidecar_view(health: taskboard_domain::SidecarHealth) -> Option<SidecarHealthView> {
    let reason = match health {
        taskboard_domain::SidecarHealth::Healthy => return None,
        taskboard_domain::SidecarHealth::MovedToFiles { .. } => {
            return Some(SidecarHealthView {
                reason: "moved_to_files".to_owned(),
                format: None,
            });
        }
        taskboard_domain::SidecarHealth::Unreadable(reason) => reason,
    };
    let view = match reason {
        taskboard_domain::AppDataUnreadable::FormatTooNew { format } => SidecarHealthView {
            reason: "format_too_new".to_owned(),
            format: Some(format),
        },
        taskboard_domain::AppDataUnreadable::Transport => SidecarHealthView {
            reason: "transport".to_owned(),
            format: None,
        },
        taskboard_domain::AppDataUnreadable::AccessDenied => SidecarHealthView {
            reason: "access_denied".to_owned(),
            format: None,
        },
        taskboard_domain::AppDataUnreadable::ServerFault => SidecarHealthView {
            reason: "server_fault".to_owned(),
            format: None,
        },
        taskboard_domain::AppDataUnreadable::Decode => SidecarHealthView {
            reason: "decode".to_owned(),
            format: None,
        },
        taskboard_domain::AppDataUnreadable::ForeignBoard => SidecarHealthView {
            reason: "foreign_board".to_owned(),
            format: None,
        },
    };
    Some(view)
}

/// The files-sync findings' wire projection (DR-8 chunk 4, D-FH4):
/// a faithful mirror of the transport crate's `FilesSyncStatus` — the
/// app owns the serde view (the UI/CLI never name the IO crate's
/// types; the orphan rule forbids a `From` impl across foreign
/// types, so the mapping is this plain constructor). Sets become
/// sorted vecs; presence is "the actor spawned", not "findings exist".
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FilesSyncStatusView {
    /// How the last cycle ended (`None` = none yet).
    pub last_cycle: Option<CycleOutcomeView>,
    /// When this device last wrote its own heartbeat.
    pub last_heartbeat_written: Option<DateTime<Utc>>,
    /// The fork alarm's stop-write paths, sorted (substrate paths).
    pub forked: Vec<String>,
    /// Parked peer paths and why, sorted by path.
    pub parked: Vec<ParkedPathView>,
    /// Latest decoded peer heartbeats, sorted by device.
    pub peers: Vec<PeerFreshnessView>,
    /// Peers whose published view disagrees with ours past the
    /// quiescence window, sorted (device-id strings).
    pub diverged_from: Vec<String>,
    /// Boards another device moved here from Deck, sorted by files id.
    #[serde(default)]
    pub moved_boards: Vec<BoardMoveFindingView>,
}

/// One moved board's typed finding.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BoardMoveFindingView {
    /// The files identity.
    pub board: String,
    /// `"adopting" | "adopted"` or `"refused_<reason>"`.
    pub state: String,
    /// The moving device (absent on a refusal).
    pub moved_by: Option<String>,
}

/// The cycle outcome's wire shape (`{"ok": {..}}` / `"failed"`).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CycleOutcomeView {
    Ok {
        published: bool,
        read_devices: usize,
        /// Peer journal rows this build could not import (still
        /// relayed); absent in documents from builds before the count.
        #[serde(default)]
        import_rejected: usize,
    },
    Failed,
    /// The cycle unwound at a shutdown checkpoint (#1085): it ended
    /// mid-flight — no failure counted, no backoff armed.
    Aborted,
}

/// One parked path's typed finding: the faithful `ParkKind` mirror
/// (`"quarantined"` / `"newer_format"`), machine-readable, not new
/// taxonomy.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ParkedPathView {
    /// The substrate path.
    pub path: String,
    /// The park kind string.
    pub kind: String,
    /// The peer's too-new document format (`newer_format` only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format: Option<u32>,
}

/// One peer's heartbeat freshness instants (ages are derived at
/// render, never stored).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PeerFreshnessView {
    /// The peer device's uuid string.
    pub device: String,
    /// When the peer last wrote its heartbeat.
    pub written_at: DateTime<Utc>,
    /// The newest entry clock the peer has folded.
    pub last_clock: DateTime<Utc>,
}

impl FilesSyncStatusView {
    /// Projects the transport status; never leaks the transport crate's
    /// serde (it has none — the view is the only wire shape).
    #[must_use]
    pub fn new(status: &taskboard_sync_files_nextcloud::status::FilesSyncStatus) -> Self {
        Self {
            last_cycle: status.last_cycle.as_ref().map(|outcome| match outcome {
                taskboard_sync_files_nextcloud::status::CycleOutcome::Ok {
                    published,
                    read_devices,
                    import_rejected,
                } => CycleOutcomeView::Ok {
                    published: *published,
                    read_devices: *read_devices,
                    import_rejected: *import_rejected,
                },
                taskboard_sync_files_nextcloud::status::CycleOutcome::Failed => {
                    CycleOutcomeView::Failed
                }
                taskboard_sync_files_nextcloud::status::CycleOutcome::Aborted => {
                    CycleOutcomeView::Aborted
                }
            }),
            last_heartbeat_written: status.last_heartbeat_written,
            forked: status.forked_paths.iter().cloned().collect(),
            moved_boards: status
                .moved_boards
                .iter()
                .map(|(board, finding)| {
                    use taskboard_sync_files_nextcloud::status::{
                        BoardMoveFinding as F, BoardMoveRefusal as R,
                    };
                    let (state, moved_by) = match finding {
                        F::Adopting { moved_by, .. } => ("adopting", Some(moved_by.to_string())),
                        F::Adopted { moved_by, .. } => ("adopted", Some(moved_by.to_string())),
                        F::Refused(R::Collision) => ("refused_collision", None),
                        F::Refused(R::NotBoundToMovedDeck) => ("refused_not_bound", None),
                        F::Refused(R::RecordMalformed) => ("refused_record_malformed", None),
                        F::Refused(R::RecordNewerFormat { .. }) => ("refused_record_newer", None),
                    };
                    BoardMoveFindingView {
                        board: board.to_string(),
                        state: state.to_owned(),
                        moved_by,
                    }
                })
                .collect(),
            parked: status
                .parked
                .iter()
                .map(|(path, kind)| {
                    let (name, format) = match kind {
                        taskboard_sync_files_nextcloud::status::ParkKind::Quarantined => {
                            ("quarantined", None)
                        }
                        taskboard_sync_files_nextcloud::status::ParkKind::NewerFormat {
                            format,
                        } => ("newer_format", Some(*format)),
                    };
                    ParkedPathView {
                        path: path.clone(),
                        kind: name.to_owned(),
                        format,
                    }
                })
                .collect(),
            peers: status
                .peers
                .iter()
                .map(|(device, freshness)| PeerFreshnessView {
                    device: device.to_string(),
                    written_at: freshness.written_at,
                    last_clock: freshness.last_clock,
                })
                .collect(),
            diverged_from: status
                .diverged_from
                .iter()
                .map(ToString::to_string)
                .collect(),
        }
    }
}

/// The kebab-case sync failure classification (structural, matched in
/// tests by value — never message text).
#[must_use]
pub fn sync_error_kind(kind: SyncErrorKind) -> &'static str {
    match kind {
        SyncErrorKind::Network => "network",
        SyncErrorKind::Auth => "auth",
        SyncErrorKind::Forbidden => "forbidden",
        SyncErrorKind::Server => "server",
        SyncErrorKind::BadRequest => "bad-request",
        SyncErrorKind::LocalData => "local-data",
        SyncErrorKind::NoBoard => "no-board",
    }
}

/// The `tasks add/done/move` receipt: the new/updated task projection,
/// machine-readable under `--json` for the E2E's chaining.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct MutationReceipt {
    /// Local task uuid.
    pub id: String,
    /// Task title.
    pub title: String,
    /// Owning stack's local uuid.
    pub stack_id: String,
    /// Owning stack's title.
    pub stack_title: String,
    /// Sort order within the stack.
    pub order: i64,
    /// Completed?
    pub done: bool,
    /// Attached label titles (deterministic set order).
    pub labels: Vec<String>,
}

/// What the post-logout daemon nudge did (WI-H, decision D5): kebab-case
/// in the `--json` receipt; the degradation is best-effort and never
/// changes the exit code.
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum DaemonConnectorState {
    /// The daemon acknowledged and detached; the credential is gone.
    Dropped,
    /// No daemon serves the db, or the serving daemon holds no connector.
    None,
    /// The daemon serves a different identity; its connector keeps that
    /// identity until restart.
    Mismatch,
    /// The daemon could not be reached (no answer / pre-detach daemon).
    Unreachable,
    /// The daemon answers but the outcome is unknowable (version
    /// mismatch, client budget expiry).
    Unknown,
}

/// The in-session `logout`'s own connector outcome (ADR 0014): the
/// session *is* the lock holder, so the detach it performed is the
/// whole story. Kebab-case in the `--json` receipt — the same
/// vocabulary as the WI-H IPC detach outcomes, honestly named for the
/// session (`daemon_connector` stays the one-shot's field).
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum SessionConnectorState {
    /// The session's connector was detached (acknowledged, joined in
    /// budget); the credential is gone.
    Detached,
    /// No connector was attached (standalone boot, or already
    /// detached) — idempotent.
    NoConnector,
    /// The actor missed the join budget and was aborted; the credential
    /// died with the task either way.
    TimedOut,
}

/// The one-shot `connect`'s daemon-attach nudge outcome (the mirror of
/// the logout nudge's [`DaemonConnectorState`]): did the running daemon
/// pick up the connection just persisted? Kebab-case in the `--json`
/// receipt.
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum DaemonAttachState {
    /// The daemon attached and settled — the connection is live there.
    Attached,
    /// No daemon serves this database — nothing to nudge, not a
    /// degradation.
    None,
    /// The daemon's persisted identity differs from the one just
    /// connected — nothing changed there.
    Mismatch,
    /// The daemon could not be reached (a pre-`attach-connector` daemon
    /// drops the link too).
    Unreachable,
    /// The daemon answered with a refusal the client cannot remedy from
    /// here (not-configured, credential-unavailable, engine, draining)
    /// or in a foreign protocol version.
    Unknown,
}

/// The `logout` receipt. No secret ever appears in any projection.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct LogoutReceipt {
    /// The server the credentials were deleted for.
    pub server_url: String,
    /// The login name.
    pub username: String,
    /// Whether the config file's server/user keys were stripped (the
    /// auto backend only; an explicit backend is never rewritten).
    pub config_cleared: bool,
    /// The post-logout daemon nudge's outcome (WI-H), when a daemon was
    /// consulted; absent for the pure-local shape.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub daemon_connector: Option<DaemonConnectorState>,
    /// The in-session detach outcome (ADR 0014); `None` for the
    /// one-shot, which never detaches its own process's connector.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_connector: Option<SessionConnectorState>,
}

/// One row of `labels list`.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct LabelRow {
    /// Local label uuid.
    pub id: String,
    /// Label title.
    pub title: String,
    /// Label color as stored (six hex digits for CLI-created labels).
    pub color: String,
    /// Count of live tasks carrying the label.
    pub assigned_tasks: usize,
}

/// The `labels add/edit` receipt: the label projection.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct LabelReceipt {
    /// Local label uuid.
    pub id: String,
    /// Label title.
    pub title: String,
    /// Label color.
    pub color: String,
}

/// The `stacks delete` receipt: the pre-execute snapshot plus the
/// cascade's blast radius (the domain tombstones the stack's live tasks).
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct StackDeleteReceipt {
    /// Local stack uuid.
    pub id: String,
    /// Stack title at delete time.
    pub title: String,
    /// Live tasks the cascade tombstoned.
    pub cascaded_tasks: usize,
}

/// The `tasks delete` receipt: the pre-execute snapshot (the task is
/// tombstoned afterwards, so there is no post-state to project).
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct TaskDeleteReceipt {
    /// Local task uuid.
    pub id: String,
    /// Task title at delete time.
    pub title: String,
}

/// Which journal verb a [`JournalReceipt`] answers for.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum JournalVerb {
    /// `tasks undo`.
    Undo,
    /// `tasks redo`.
    Redo,
}

/// The `tasks undo`/`tasks redo` receipt: the journal entry the verb
/// landed on (the durable receipt, ADR 0019 §7) plus the entry's
/// display label when the published `UndoView` window still carries it.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct JournalReceipt {
    /// Which verb produced this receipt.
    pub verb: JournalVerb,
    /// The journal entry's uuid (the durable id).
    pub entry: String,
    /// The entry's label from the published `UndoView.recent` window;
    /// `None` = outside the window (the bare uuid is the honest
    /// fallback, not an error).
    pub label: Option<String>,
    /// The OD-1 restore fact (wave-1 chunk 3, #357/#980): set only
    /// when the undone entry was a `DeleteBoard` — the restored
    /// board's uuid. Absent for every other outcome.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub restored_board: Option<String>,
    /// The restored board's bound posture: `false` = the board came
    /// back unbound (the push had already run — the remote Deck board
    /// is not restored, OD-1). Absent for every other outcome.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub restored_bound: Option<bool>,
}

/// One row of `tasks remind --list`. `before` is the canonical text
/// form (`"10m"`, `"0s"`) — the *config* string stays raw, the
/// projection is canonical.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ReminderRow {
    /// Local rule uuid.
    pub id: String,
    /// Owning task's local uuid.
    pub task_id: String,
    /// Owning task's title.
    pub task_title: String,
    /// The rule's offset before due, canonical text.
    pub before: String,
    /// When the rule was created (ISO-8601).
    pub created_at: DateTime<Utc>,
    /// The task's firings are muted (mutes are visible where rules
    /// are).
    pub task_muted: bool,
    /// How loudly the rule insists.
    pub insistence: taskboard_domain::Insistence,
}

/// The `tasks remind --list` payload: rows in task canonical order,
/// then rule id.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct RemindersList {
    /// The rule rows.
    pub rules: Vec<ReminderRow>,
}

/// The `tasks remind --before` receipt (an add): `added: false` is the
/// offset dedup hit — `rule_id` then names the surviving rule.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ReminderAddReceipt {
    /// The fresh rule's local uuid (the dedup survivor when `added` is
    /// `false`).
    pub rule_id: String,
    /// The task's local uuid.
    pub task_id: String,
    /// The task's title.
    pub task_title: String,
    /// The rule's offset before due, canonical text.
    pub before: String,
    /// `false` = a rule at this offset already existed; nothing changed.
    pub added: bool,
    /// The rule's insistence, read from post-state — the survivor's
    /// level on a dedup hit, never an input echo.
    pub insistence: taskboard_domain::Insistence,
}

/// The `timers add` receipt (`fire_at` is state truth — the stamped
/// `In` value read back from the alarms map, not an input echo).
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct TimerAddReceipt {
    /// The fresh alarm's local uuid.
    pub alarm_id: String,
    /// The label.
    pub label: String,
    /// The absolute fire instant.
    pub fire_at: chrono::DateTime<chrono::Utc>,
    /// The alarm's insistence, read back from the alarms map (the
    /// `fire_at` state-truth precedent).
    pub insistence: taskboard_domain::Insistence,
}

/// The `timers cancel` receipt (projected from the pre-execute row —
/// the row is gone post-execute).
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct TimerCancelReceipt {
    /// The cancelled alarm's local uuid.
    pub alarm_id: String,
    /// The cancelled alarm's label.
    pub label: String,
}

/// One `timers list` row. `effective_at` is the snooze-chain-walked
/// fire instant; `overdue` marks `effective_at <= now` — a delivered,
/// settled alarm cannot survive a batch (the prune removes it in the
/// same `apply` that records the delivery), so a visible row with an
/// effective instant at or below now is exactly the fired-but-unacked
/// shape; a snoozed alarm shows its moved target.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct TimerRow {
    /// The alarm's local uuid.
    pub alarm_id: String,
    /// The label.
    pub label: String,
    /// The alarm row's absolute fire instant (the chain base).
    pub fire_at: chrono::DateTime<chrono::Utc>,
    /// The effective (chain-walked) fire instant.
    pub effective_at: chrono::DateTime<chrono::Utc>,
    /// `effective_at <= now` (the fired-not-yet-processed marker).
    pub overdue: bool,
    /// `effective_at - now` when positive (the snoozed/moved target's
    /// remaining time).
    pub remaining: Option<chrono::TimeDelta>,
    /// How loudly the alarm insists.
    pub insistence: taskboard_domain::Insistence,
}

/// The `timers list` payload.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct TimersList {
    /// Rows in canonical `(fire_at, id)` order.
    pub timers: Vec<TimerRow>,
}

/// The `timers occurrences` payload: the alarm window's awaiting rows,
/// in the window's own canonical order. Built only from the window's
/// row fold (`taskboard_ui_slint::presentation::alarm_window_rows`) —
/// never re-derived — so a script sees exactly what the window shows.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct TimerOccurrences {
    /// The awaiting rows, canonical `(occurrence, reminder)` order (the
    /// producer's own sort; this projection never re-sorts).
    pub occurrences: Vec<TimerOccurrenceRow>,
}

/// One awaiting alarm occurrence: the alarm it belongs to (or, since
/// Decision 26.5/#1893, the task whose alarm-insistent rule fired —
/// exactly one of the two ids is present, mirroring the window row's
/// own option-carrying ids), the reminder ref the window's ack
/// commands carry, the fire instant, the carried title snapshot, and
/// the insistence rung. Every field is published state truth — no
/// now-derived field — so two reads of an unchanged state serialize
/// byte-identically.
///
/// Wire compat (Decision 26.5/#1893): an alarm-anchored row
/// serializes byte-identically to the pre-#1893 shape — `task_id` is
/// skipped when absent (the `connector` field's `skip_serializing_if`
/// precedent), so the new key exists only on the new task-anchored
/// row kind a pre-#1893 consumer never saw; `alarm_id` stays present
/// on every row (`null` on a rule firing).
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct TimerOccurrenceRow {
    /// The adhoc alarm's local uuid (the window row's Cancel target);
    /// `null` for a task-anchored rule firing — the fold's own id
    /// split rides the projection verbatim.
    pub alarm_id: Option<String>,
    /// The watched task's local uuid (the window row's Done/Mute
    /// target); absent for an alarm-anchored row (the pre-#1893
    /// consumers' byte-identity, the struct doc's wire-compat note).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub task_id: Option<String>,
    /// The reminder ref the window's Dismiss/Snooze commands carry
    /// (the domain's serde tag form — the `Insistence`-rides-verbatim
    /// precedent, `TimerRow.insistence`).
    pub reminder: taskboard_domain::ReminderRef,
    /// The effective occurrence that fired (state truth, absolute).
    pub occurrence: chrono::DateTime<chrono::Utc>,
    /// The title snapshot the domain view assembled (the alarm label) —
    /// carried, never re-derived.
    pub title: String,
    /// How loudly the occurrence insists (`normal`/`alarm`). Every
    /// window row is `alarm` by the producer's own filter — carried as
    /// the fold's derivation, per the dispatch contract table.
    pub insistence: taskboard_domain::Insistence,
}

/// The `tasks remind --remove` receipt (projected from the pre-execute
/// rule row — the rule is gone post-execute).
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ReminderRemoveReceipt {
    /// The removed rule's local uuid.
    pub rule_id: String,
    /// The task's local uuid.
    pub task_id: String,
    /// The task's title.
    pub task_title: String,
    /// The removed rule's offset before due, canonical text.
    pub before: String,
}

/// The `tasks remind --clear` receipt.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ReminderClearReceipt {
    /// The task's local uuid.
    pub task_id: String,
    /// The task's title.
    pub task_title: String,
    /// How many rules were removed (0 for an idempotent repeat).
    pub removed: usize,
}

/// The `tasks remind --off/--on` receipt.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ReminderMuteReceipt {
    /// The task's local uuid.
    pub task_id: String,
    /// The task's title.
    pub task_title: String,
    /// The new mute state.
    pub muted: bool,
}

/// The `tasks repeat` receipt: `rule: None` names the cleared
/// post-state (`--off`) — the post-state-truth precedent (a repeated
/// `--off` that found nothing to clear reports the same shape).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RepeatReceipt {
    /// The task's local uuid.
    pub task_id: String,
    /// The task's title.
    pub task_title: String,
    /// The rule in post-state; `None` = the task no longer repeats.
    pub rule: Option<RecurRuleReceipt>,
}

/// The projected recurring-series rule (never the domain's serde
/// shape): canonical text forms plus the domain's next-occurrence law.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RecurRuleReceipt {
    /// The series' uuid (stable across the whole occurrence chain).
    pub series: String,
    /// The anchor (the first scheduled local date), ISO format.
    pub anchor: chrono::NaiveDate,
    /// The pattern's canonical text form (`daily`, `weekly on mon,fri`,
    /// `monthly on 2nd-mon`, ...).
    pub pattern: String,
    /// The bound's canonical text form (empty | `until YYYY-MM-DD` |
    /// `count N`).
    pub bound: String,
    /// The next advertised member; `None` = the `Until` bound excludes
    /// it (this head is the series' last).
    pub next: Option<chrono::NaiveDate>,
    /// The pause-through date while the pause stands (`None` = the
    /// series is not paused) — issue #506.
    pub paused_until: Option<chrono::NaiveDate>,
    /// The stored pause span's typed state (the time-storage round's
    /// C4-7, D22): `None` while no span stands — every pre-span rule
    /// and every un-paused series.
    pub pause_span: Option<RecurPauseSpanView>,
}

/// The series pause's typed posture at projection time (the
/// time-storage round's C4-7, D22).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RecurPausePostureView {
    /// The span contains `now` — the active posture.
    Active,
    /// The span's start lies ahead — the scheduled posture (R-8).
    Scheduled,
}

/// One series pause's typed span projection (the time-storage round's
/// C4-7): the frozen instants plus the posture at projection time —
/// device-local, free to change.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RecurPauseSpanView {
    /// The span's start instant.
    pub from: DateTime<Utc>,
    /// The span's end instant (exclusive).
    pub until: DateTime<Utc>,
    /// The typed posture at projection time (an active span contains
    /// `now`; a scheduled one starts ahead).
    pub posture: RecurPausePostureView,
}

/// The `tasks repeat --preview` projection (US-3, chunk-2 D3): the
/// resolved rule in the shared [`RecurRuleReceipt`] shape plus the
/// bounded upcoming members. App-owned serde — never the domain's
/// shapes. The receipt is embedded verbatim (one fold, three
/// frontends: the repeat receipt, `tasks show`, this preview); the
/// occurrence list lives on the view, not the shared receipt, so the
/// other frontends never carry an always-empty array (the
/// honest-nulls law).
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct RecurPreviewView {
    /// The task's local uuid.
    pub task_id: String,
    /// The task's title.
    pub task_title: String,
    /// The resolved rule (the shared fold; `paused_until` rides it).
    pub rule: RecurRuleReceipt,
    /// The bounded upcoming members, ascending, at most
    /// `PREVIEW_OCCURRENCES` (`commands/repeat.rs`); `rule.next`
    /// (when `Some`) is the first.
    pub occurrences: Vec<chrono::NaiveDate>,
}

/// The `config print` payload: the effective configuration plus the
/// diagnosis (validity travels *in* the payload; exit 0 either way).
///
/// Not `PartialEq` — [`crate::config::AppConfig`] carries provider state
/// that does not implement it; assertions go through the field values.
#[derive(Debug, Clone, Serialize)]
pub struct ConfigView {
    /// The resolved config file path, or `None` (defaults only).
    pub config_path: Option<String>,
    /// The resolved sync backend: `"standalone"` or `"nextcloud"`.
    pub backend: String,
    /// `false` when the decoded config failed validation.
    pub valid: bool,
    /// The [`crate::config::ConfigError::kind`] discriminant when
    /// invalid.
    pub invalid_kind: Option<String>,
    /// The effective configuration (secret-free by construction).
    pub config: crate::config::AppConfig,
}

/// The `config path` payload: pure path facts — which file reads
/// resolve, and where `connect`/`login` would write. No config
/// content, no decode, no side effects.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ConfigPathView {
    /// The file effective-config reads resolve (the `config print`
    /// resolution rule); `None` — defaults only.
    pub config_path: Option<String>,
    /// The `connect`/`login` write target (the first-run arm's
    /// candidate when resolution finds no file).
    pub write_path: String,
}

/// The `config facts` payload: the read-only deployment facts
/// inventory plus the same validity diagnosis `config print` reports.
/// Built only from the facts producer's rows — never the raw config —
/// so the payload is secret-free by construction.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ConfigFactsView {
    /// The resolved config file path, or `None` (defaults only).
    pub config_path: Option<String>,
    /// `false` when the decoded config failed validation.
    pub valid: bool,
    /// The [`crate::config::ConfigError::kind`] discriminant when
    /// invalid.
    pub invalid_kind: Option<String>,
    /// One row per read-only config key (the settings inventory's
    /// exact same rows).
    pub facts: Vec<ConfigFactRow>,
    /// The roam-set's divergence rows (the #701 posture column,
    /// US-4/S2): one row per roam-set dotted key, each carrying the
    /// typed merge posture — the one producer's second frontend (the
    /// settings view is the first). Empty when the roaming home could
    /// not be read (the display-surface degrade, never a boot gate).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub roaming: Vec<ConfigFactRow>,
}

/// One read-only fact row: the dotted key, its secret-free display
/// value, when the value applies, and whether an environment override
/// pins it (the env-locked badge).
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ConfigFactRow {
    /// The dotted config key (the settings editor's vocabulary).
    pub key: String,
    /// The secret-free display value (presence-only for the one
    /// secret-adjacent key).
    pub value: String,
    /// When the value applies.
    pub apply: ConfigFactApply,
    /// `true` when a `TASKBOARD_*` environment override pins the
    /// key's effective value away from the file layer.
    pub env_locked: bool,
    /// The typed roaming merge posture (the #701 posture column) —
    /// `None` on a key outside the roam-set (absence is the dash,
    /// US-4/S2's escape).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roaming: Option<taskboard_domain::RoamingPosture>,
}

/// When a fact's value applies (the settings inventory's two verdicts;
/// the serialization names are the user-facing words).
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
pub enum ConfigFactApply {
    /// The forwarder-owned subtrees apply as they change.
    #[serde(rename = "live")]
    Live,
    /// Everything else takes effect at the next process boot.
    #[serde(rename = "on-restart")]
    OnRestart,
}

/// The `config set`/`unset` receipt (journey W-5): which knob, the
/// echoed value (`None` for an unset), and the typed lane bit —
/// `applied_live` true when a running engine took the snapshot
/// immediately, false when the write landed file-only and applies at
/// the next start. `applied_live: false` is a success, not a refusal.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct ConfigSetView {
    /// The dotted config key the verb addressed.
    pub key: String,
    /// The echoed value in its canonical text form; `None` for an
    /// unset (the override was removed).
    pub value: Option<String>,
    /// The typed lane bit: the running app applied the write
    /// immediately (true) or the file layer only — next start (false).
    pub applied_live: bool,
}

/// The `config set` batch receipt (#910, journey US-2/S6): the
/// per-key echoes (each a [`ConfigSetView`], one per pair) plus the
/// ONE lane bit for the whole invocation — the batch is one intent,
/// so `applied_live` is true iff the running engine took the whole
/// batch's single `UpdateSettings`. An empty `entries` never
/// reaches this view: the even-pair grammar refuses zero pairs
/// before anything is touched.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct ConfigBatchSetView {
    /// One echo per pair, in argv order.
    pub entries: Vec<ConfigSetView>,
    /// The typed lane bit: the running app applied the whole batch
    /// immediately (true) or the file layer only — next start (false).
    pub applied_live: bool,
}

/// The `config unset` batch receipt (#1014, journey US-1/S6): the same
/// wire shape as [`ConfigBatchSetView`] — per-key echoes (each
/// [`ConfigSetView`] with `value: none`) plus the ONE lane bit for the
/// whole invocation — so the alias is the honest type: a distinct
/// struct would duplicate serde and rendering for an identical payload
/// (D-VIEW). `render_batch_set_text` serves both (its `(…, None)` arm
/// already renders the removed-value line). An empty `entries` never
/// reaches this view: the zero-keys grammar refuses (`BadArity`)
/// before anything is touched.
pub type ConfigBatchUnsetView = ConfigBatchSetView;

/// The `config reload` receipt (#1015, journey US-2/S3): the watcher
/// lane's typed outcome verbatim (no new classes, D-RELOAD-OUTCOME)
/// plus the resolved file path that was reloaded — the diagnostic half
/// of `config path`'s honesty posture. `WatcherDisabled` never reaches
/// the manual verb (the manual path never touches `notify`); the
/// variant stays a boot-time broadcast.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct ConfigReloadView {
    /// The attempt's typed outcome (the same enum the watcher lane
    /// produces — manual and watcher convergence share one function).
    pub outcome: taskboard_domain::ConfigReloadOutcome,
    /// The resolved config file the reload attempt read.
    pub path: std::path::PathBuf,
}

/// The `connect` (and deprecated `login` alias) receipt. No secret ever
/// appears in any projection.
// The bools are independent, documented receipt facts (what the
// ceremony did, what transport it used) — a state machine or enums
// would obscure the JSON shape the CLI contract pins.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ConnectReceipt {
    /// The verified server URL.
    pub server_url: String,
    /// The login name.
    pub username: String,
    /// The server accepted the credentials.
    pub verified: bool,
    /// Where the secret went: `"keyring"` or `"env"` (read-only store —
    /// export `TASKBOARD_APP_PASSWORD` yourself).
    pub stored: String,
    /// An explicit `standalone` backend was loudly switched to
    /// `nextcloud` (flag or confirmed).
    pub backend_switched: bool,
    /// A configured different identity was replaced (confirmed or
    /// forced); its secret was deleted after the new one verified.
    pub repointed: bool,
    /// The session ceremony attached the connector to the running core
    /// (ADR 0014); `None` for the one-shot, which never owns a core —
    /// the one-shot JSON shape stays byte-identical.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attached: Option<bool>,
    /// The daemon-attach nudge's outcome (ADR 0014 decision 7): whether
    /// a daemon serving this database picked up the connection — absent
    /// when none was consulted (the pure-local shape).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub daemon_connector: Option<DaemonAttachState>,
    /// The server URL's scheme is plain `http` — the app password
    /// travels unencrypted (F12-03). A plain bool: every receipt knows
    /// its URL, unlike the front-end-dependent fields beside it.
    pub cleartext_transport: bool,
}

/// The `boards select` receipt: the adopted board summary plus the sync
/// status observed at adoption.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct SelectReceipt {
    /// The adopted board (remote id, title, flags).
    pub board: BoardsListEntry,
    /// Sync status at adoption.
    pub sync: SyncStatusView,
    /// Descendant remote refs the bind wiped, surfaced only when the
    /// bind actually cleared some (the no-wipe receipt stays
    /// byte-identical; `Some` rides the forecast note — the exact
    /// stranded-op count lands push-side).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wiped_refs: Option<usize>,
}

/// The `boards publish` receipt: the created remote board plus the
/// settling cycle's outcome. The same shape as `SelectReceipt` (the
/// binding adoption *is* the select ceremony onto a fresh board).
pub type PublishReceipt = SelectReceipt;

/// The `boards publish --to-files` receipt (#764, journey US-1/S4):
/// the read-back of the direct files bind, structural fields only —
/// the files remote id the ceremony minted (the board's own uuid,
/// which *is* the bound-channel-Files fact: a Deck payload never
/// appears on this path), the board's live flags, and the sync row at
/// the read-back. Shaped after the boards family's publish receipt
/// (the bind adoption + sync view), with the remote id in its
/// namespace-honest text form instead of a Deck wire number.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct FilesPublishReceipt {
    /// The published board's local uuid.
    pub board_id: String,
    /// The files remote id the ceremony minted (the board's own uuid).
    pub files_remote_id: String,
    /// The board title at the read-back.
    pub title: String,
    /// The board's archived flag at the read-back.
    pub archived: bool,
    /// The board's deleted flag at the read-back.
    pub deleted: bool,
    /// Sync status at the read-back.
    pub sync: SyncStatusView,
}

/// The `boards create` receipt: the new local board projection.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct BoardReceipt {
    /// Local board uuid.
    pub id: String,
    /// Board title.
    pub title: String,
    /// Board color as stored (lenient string).
    pub color: String,
}

/// The `boards move --to-connection` receipt (the files-sync-status
/// plan US-10, D-11): the board and the connection it now rides — the
/// remote Deck id is preserved verbatim (the engine verb's pin), so
/// it names no receipt field.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct RebindReceipt {
    /// Local board uuid.
    pub board: String,
    /// The connector name the binding now rides.
    pub connection: String,
}

/// The `boards use` receipt (REPL-only, D6-6): the session's selected
/// board. `board: null` serializes (not skips) — the honest "no board
/// selected" query answer; `title` is present only with a selection.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct BoardUseView {
    /// The selected board's uuid, or `null` when none is selected.
    pub board: Option<String>,
    /// The selected board's title; absent without a selection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// The `boards delete`/`boards reset` receipt: the landed counts of the
/// ceremony (pre-counted from the state the command planned against).
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct BoardDestructReceipt {
    /// The affected local board's uuid.
    pub board: String,
    /// The verb as performed (`delete` | `reset`).
    pub verb: String,
    /// Live stacks affected (reset) / tombstoned (delete).
    pub stacks: usize,
    /// Live tasks affected / tombstoned.
    pub tasks: usize,
    /// Live labels affected / tombstoned.
    pub labels: usize,
    /// Pending ops cancelled with the doomed entities (delete only;
    /// reset clears them with the content).
    pub pending_ops: usize,
    /// The remote board id when the board is bound (delete only: the
    /// remote content is destroyed server-side by the push).
    pub bound_remote: Option<u64>,
}

/// The `boards unbind` receipt: the landed ceremony — the ex-bound
/// remote, the ops that now strand honestly, and the refs a future
/// same-remote re-bind re-adopts.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct UnbindReceipt {
    /// The unbound local board's uuid.
    pub board: String,
    /// The remote board id the binding was dropped from; `None` when
    /// the board was already unbound (the idempotent no-op receipt).
    pub bound_remote: Option<u64>,
    /// Outbox ops attributed to the board that now wait for a re-bind.
    pub stranded_ops: usize,
    /// Live descendant refs kept (a same-remote re-bind re-adopts them).
    pub kept_refs: usize,
}

/// The `boards reconcile` receipt: the merged same-title duplicates and
/// the cancelled duplicate create-ops.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ReconcileReceipt {
    /// The reconciled local board's uuid.
    pub board: String,
    /// Merged stack pairs.
    pub stacks: usize,
    /// Merged label pairs.
    pub labels: usize,
    /// Merged task pairs.
    pub tasks: usize,
    /// Create-ops cancelled on survivors that just adopted a ref.
    pub cancelled_ops: usize,
}

/// The `stacks add` receipt: the new stack projection.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct StackReceipt {
    /// Local stack uuid.
    pub id: String,
    /// Stack title.
    pub title: String,
    /// Sort position within the board.
    pub order: i64,
}

/// The informational `tasks list` stand-alone footer, or `None` when the
/// resolved backend is a connector (`standalone` is the caller's
/// decision; the note is presentation-only and carries the outbox depth
/// so operators see *why* nothing drains).
#[must_use]
pub fn standalone_note(standalone: bool, pending_ops: u32) -> Option<String> {
    standalone.then(|| format!("stand-alone: {pending_ops} changes waiting for a sync connector"))
}

/// The stderr error shape under `--json`.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ErrorEnvelope {
    /// The error body.
    pub error: ErrorBody,
}

/// The typed error body: a stable kebab-case discriminator plus an
/// optional structural detail (ids, nested sync kind).
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ErrorBody {
    /// The kebab-case [`crate::commands::CommandError`] discriminator.
    pub kind: String,
    /// Structural detail (e.g. the offending board id, the nested sync
    /// failure kind).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

/// Builds a task row from a task, its surrounding state, and the
/// render's due-marker context.
#[must_use]
pub fn task_row(state: &AppState, task: &Task, due: &DueContext) -> TaskRow {
    let stack_title = state
        .stacks
        .get(&task.stack)
        .map_or_else(String::new, |s| s.title.clone());
    TaskRow {
        id: task.id.as_uuid().to_string(),
        title: task.title.clone(),
        done: task.done.is_some(),
        order: task.order,
        duedate: task.duedate,
        due_marker: due.marker_of(task),
        stack_id: task.stack.as_uuid().to_string(),
        stack_title,
        labels: task
            .live_labels()
            .iter()
            .filter_map(|id| state.labels.get(id))
            .map(|l| l.title.clone())
            .collect(),
        scheduled: task.scheduled,
        effort: task.effort.map(taskboard_domain::Effort::seconds),
        importance: task
            .importance
            .map(taskboard_domain::Importance::text_form)
            .map(str::to_owned),
        urgency: task
            .urgency
            .map(taskboard_domain::Urgency::text_form)
            .map(str::to_owned),
    }
}

/// The `tasks show` projection (US-1, chunk-1 D1): one task's whole
/// stored state as an app-owned serde view — never the domain's serde
/// shapes. The field-family law applies: absent optionals are `None`
/// lines, `description` is the raw Markdown (the field is never
/// absent, only empty), and the empty label set is the honest null.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct TaskShowView {
    /// Local task uuid (the scripting id source).
    pub id: String,
    /// Task title.
    pub title: String,
    /// Completed?
    pub done: bool,
    /// Sort order within the stack.
    pub order: i64,
    /// Owning stack's local uuid.
    pub stack_id: String,
    /// Owning stack's title.
    pub stack_title: String,
    /// Attached label titles (deterministic set order); empty = none.
    pub labels: Vec<String>,
    /// The stored Markdown description, verbatim — empty string = none
    /// (never `None`: the field is always present, only possibly empty).
    pub description: String,
    /// Due date (ISO-8601) or `None`.
    pub duedate: Option<DateTime<Utc>>,
    /// The due banner marker (`null` when neither overdue nor due
    /// soon) — banner truth only, derived from the task's own due date.
    pub due_marker: Option<DueMarker>,
    /// Scheduled start (ISO-8601) or `None`.
    pub scheduled: Option<DateTime<Utc>>,
    /// Estimated effort in whole seconds, or `None` (unestimated).
    pub effort: Option<u64>,
    /// The canonical hyphenated importance level name, or `None`
    /// (unset).
    pub importance: Option<String>,
    /// The canonical hyphenated urgency level name, or `None` (unset).
    pub urgency: Option<String>,
    /// The recurring-series rule in the `RecurRuleReceipt` shape
    /// (shared fold with `tasks repeat`); `None` = not repeating.
    pub rule: Option<RecurRuleReceipt>,
    /// The task's reminder firings are muted (`reminders.muted`
    /// membership — the same fact `tasks remind --list` rows carry).
    pub reminders_muted: bool,
    /// The task's lifetime tracked total in whole seconds — Work-kind
    /// entries only, open entries accruing to the render instant (the
    /// D17 law; see [`taskboard_domain::tracked_total_seconds`]).
    pub tracked_total_seconds: u64,
}

/// Builds the `tasks show` projection (US-1) from the published state,
/// the resolved task, the render's due-marker context, and the config's
/// day calendar. One captured `now` feeds every clock-derived field —
/// the due markers, the rule's next member, and the open-entry accrual
/// (single-read capture: the projection is one honest instant, never a
/// spread).
#[must_use]
pub fn task_show_view(
    state: &AppState,
    task: &Task,
    due: &DueContext,
    day: taskboard_domain::DayCalendar,
    now: DateTime<Utc>,
) -> TaskShowView {
    let stack_title = state
        .stacks
        .get(&task.stack)
        .map_or_else(String::new, |s| s.title.clone());
    TaskShowView {
        id: task.id.as_uuid().to_string(),
        title: task.title.clone(),
        done: task.done.is_some(),
        order: task.order,
        stack_id: task.stack.as_uuid().to_string(),
        stack_title,
        labels: task
            .live_labels()
            .iter()
            .filter_map(|id| state.labels.get(id))
            .map(|l| l.title.clone())
            .collect(),
        description: task.description.clone(),
        duedate: task.duedate,
        due_marker: due.marker_of(task),
        scheduled: task.scheduled,
        effort: task.effort.map(taskboard_domain::Effort::seconds),
        importance: task
            .importance
            .map(taskboard_domain::Importance::text_form)
            .map(str::to_owned),
        urgency: task
            .urgency
            .map(taskboard_domain::Urgency::text_form)
            .map(str::to_owned),
        rule: task
            .recur
            .as_ref()
            .map(|rule| crate::commands::repeat::recur_rule_receipt(rule, task, day, now)),
        reminders_muted: state.reminders.muted.contains(&task.id),
        tracked_total_seconds: taskboard_domain::tracked_total_seconds(state, task.id, now),
    }
}

/// Builds a mutation receipt for a task in the published state (the
/// receipt's marker context is computed for this render instant).
#[must_use]
pub fn mutation_receipt(state: &AppState, task: &Task) -> MutationReceipt {
    let due = DueContext::compute(state, Utc::now());
    let row = task_row(state, task, &due);
    MutationReceipt {
        id: row.id,
        title: row.title,
        stack_id: row.stack_id,
        stack_title: row.stack_title,
        order: row.order,
        done: row.done,
        labels: row.labels,
    }
}

/// One tracking-entry projection — the six machine columns the whole
/// `track` family and `export` speak. `end: None` IS the open marker
/// (the running timer, ADR 0017); `duration_seconds` is derived at
/// projection time from the `now` the projection was built with
/// (clamped ≥ 0), so a receipt is state truth, never a stale echo.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct TrackEntryRow {
    /// Local entry uuid.
    pub entry_id: String,
    /// Tracked task's local uuid.
    pub task_id: String,
    /// The task's title, snapshotted immutably at start.
    pub task_title: String,
    /// Span start.
    pub start: DateTime<Utc>,
    /// Span end; `None` = open = the running timer.
    pub end: Option<DateTime<Utc>>,
    /// Derived at projection time (clamped ≥ 0).
    pub duration_seconds: u64,
    /// What the entry counts as (`"work"` / `"respite"` — the domain
    /// serde unit names; the D-20 additive-tail contract extension).
    pub kind: taskboard_domain::tracking::TimeEntryKind,
}

/// The `export` row type: the same six columns by alias — the JSON
/// object shape is the contract, not the type name.
pub type ExportRow = TrackEntryRow;

/// The `track start` receipt. `started: false` is the idempotent
/// repeat (an open entry of this task and the requested kind already
/// exists) — the receipt then carries that entry, read back from the
/// published snapshot.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct TrackStartReceipt {
    /// `false` = the idempotent repeat, nothing changed.
    pub started: bool,
    /// The open entry (fresh on `started`, the existing one on the
    /// repeat).
    pub entry: TrackEntryRow,
    /// The open entries the start closed, by uuid (empty on a repeat).
    pub closed: Vec<String>,
}

/// One habit time-entry projection returned by global `track stop` when
/// open habit timers were closed (#1379, Batch 2a ruling 11a).
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct TrackHabitEntryRow {
    /// Local habit time-entry uuid.
    pub entry_id: String,
    /// Tracked habit's local uuid.
    pub habit_id: String,
    /// The habit's title, snapshotted immutably at start.
    pub habit_title: String,
    /// Span start.
    pub start: DateTime<Utc>,
    /// Span end; `None` = open.
    pub end: Option<DateTime<Utc>>,
    /// Derived at projection time (clamped ≥ 0).
    pub duration_seconds: u64,
}

/// The `track stop` receipt. `stopped: false` is the nothing-open
/// no-op with no rows.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct TrackStopReceipt {
    /// `false` = nothing was open, nothing changed.
    pub stopped: bool,
    /// The closed task time-entry rows, post-stamp.
    pub entries: Vec<TrackEntryRow>,
    /// The closed habit time-entry rows, post-stamp (#1379, Batch 2a
    /// ruling 11a; omitted from JSON when empty for byte-compatibility).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub habit_entries: Vec<TrackHabitEntryRow>,
}

/// The `track log` receipt: the freshly minted closed entry.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct TrackLogReceipt {
    /// The logged entry (span state truth, not an input echo).
    pub entry: TrackEntryRow,
}

/// The `track adjust` receipt. `changed: false` is the zero-flag (or
/// unchanged-mask) no-op carrying the current row.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct TrackAdjustReceipt {
    /// `false` = the mask named only unchanged values.
    pub changed: bool,
    /// The adjusted entry (the current one on a no-op).
    pub entry: TrackEntryRow,
}

/// The `track delete` receipt. `deleted: false` is the honest repeat
/// no-op (the domain's accepted-absent ruling) — *not*
/// terminal-by-deletion.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct TrackDeleteReceipt {
    /// The addressed entry's uuid.
    pub entry_id: String,
    /// `false` = the id named no entry; nothing changed.
    pub deleted: bool,
}

/// The `track reopen` receipt's family (the time-storage round's
/// C4-6): the id resolved into the family whose verb dispatched.
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TrackReopenFamily {
    /// The task tracking family.
    Task,
    /// The habit tracking family (the CLI's only management surface —
    /// R-1/#1933).
    Habit,
}

/// The `track reopen` receipt (the time-storage round's C4-6):
/// device-local; the reopened row's typed span state read back from
/// the published snapshot — never an input echo.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct TrackReopenReceipt {
    /// The addressed entry's uuid.
    pub entry_id: String,
    /// The family the id resolved to.
    pub family: TrackReopenFamily,
    /// `false` = the id named no row at projection time (the
    /// sync-race fold) — the engine's accepted-absent law surfaced
    /// typed.
    pub found: bool,
    /// The row's span end (`None` = open = the running timer).
    pub end: Option<DateTime<Utc>>,
    /// The running flag: the row is the one open timer when true.
    pub running: bool,
}

/// The `breaks add` receipt (the `TimerAddReceipt` shape over a
/// duration trigger).
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct BreakAddReceipt {
    /// The fresh rule's uuid.
    pub rule_id: String,
    /// The notification title.
    pub label: String,
    /// The accumulated-work threshold, whole seconds.
    pub threshold_seconds: u64,
    /// The threshold phrase (`90m`, `1h30m` — the domain text form).
    pub threshold: String,
    /// How loudly the reminder insists.
    pub insistence: taskboard_domain::Insistence,
}

/// The `breaks remove` receipt (the `TimerCancelReceipt` shape).
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct BreakRemoveReceipt {
    /// The removed rule's uuid.
    pub rule_id: String,
    /// The removed rule's title.
    pub label: String,
}

/// One `breaks list` row: canonical `(threshold, id)` order.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct BreakRuleRow {
    /// The rule's uuid.
    pub rule_id: String,
    /// The notification title.
    pub label: String,
    /// The accumulated-work threshold, whole seconds.
    pub threshold_seconds: u64,
    /// The threshold phrase.
    pub threshold: String,
    /// How loudly the reminder insists.
    pub insistence: taskboard_domain::Insistence,
}

/// The `breaks list` payload.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct BreaksList {
    /// The rule rows, canonical `(threshold, id)` order.
    pub rules: Vec<BreakRuleRow>,
}

/// The `track status` view: every open entry (newest-first — the
/// transient double-open state is shown honestly) plus the
/// tracked-today total over the `[preferences] day_start_time` window.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct TrackStatusView {
    /// The open entries, newest-first.
    pub open: Vec<TrackEntryRow>,
    /// The tracked-today total, whole seconds (the in-window parts
    /// only — spanning entries contribute their clipped segment).
    pub tracked_today_seconds: u64,
}

/// The `track list` payload: rows in canonical `(start, id)` order.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct TrackListView {
    /// The entry rows.
    pub entries: Vec<TrackEntryRow>,
}

// ---- The `habits` family (DR-6/6) -------------------------------------------

/// One habit tracker row (the CLI list columns and the today-view row
/// source agree on the shape): progress and streak are state truth,
/// the chip is presentation-only, `met` restyles but never disables.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct HabitRow {
    /// The habit's local uuid.
    pub habit_id: String,
    /// Display title.
    pub title: String,
    /// Free-text description (rendered only when non-empty).
    pub description: String,
    /// The quota phrase (`3/day`).
    pub target_phrase: String,
    /// The current window's stored count.
    pub count: u32,
    /// The quota (≥ 1).
    pub quota: u32,
    /// The streak (the conversion seam unioned in).
    pub streak: u32,
    /// The display chip; never an ordering input.
    pub chip: Option<chrono::NaiveTime>,
    /// The restyle flag (`count >= quota`); the +1 stays enabled.
    pub met: bool,
}

/// The `habits add` receipt: the row read back from the published
/// snapshot (`None` only on an outcome-contract violation, which the
/// seam refuses before constructing the receipt — the `Option` keeps
/// the type total for the renderer).
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct HabitAddReceipt {
    /// The minted habit row.
    pub habit: Option<HabitRow>,
}

/// The `habits list` view: rows in stored manual `(order, id)` order.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct HabitListView {
    /// The rows.
    pub habits: Vec<HabitRow>,
}

/// One history window's typed row (HF3, US-7 AC-1): the state is the
/// typed grid vocabulary's CLI projection (the same classes the GUI
/// colors by — one projection, two frontends, O-5), never a text bit.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct HabitWindowRow {
    /// The canonical period-start.
    pub window: chrono::NaiveDate,
    /// The stored count.
    pub count: u32,
    /// The typed state (snake-cased variants below).
    pub state: HabitWindowStateView,
}

/// The typed per-window state (the grid vocabulary's CLI projection):
/// HF1's skipped/paused and HF4's pre-schedule classes ride the same
/// producers the GUI classifier consults.
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum HabitWindowStateView {
    /// Count reached the quota.
    Met,
    /// Under quota, grace open.
    Pending,
    /// A typed planned skip (HF1).
    Skipped,
    /// Covered by a pause-through span (HF1).
    Paused,
    /// Before the window's first scheduled day (HF4, R-6).
    PreSchedule,
    /// Under quota, grace closed.
    Missed,
}

/// The `habits history` view (HF3, US-7): the habit's canonical log
/// windows, chronological — the log outlives the tracker (US-7 AC-5:
/// tombstoned habits still render).
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct HabitHistoryView {
    /// The habit's uuid.
    pub habit_id: String,
    /// The display title (a tombstone keeps its stored title).
    pub title: String,
    /// The canonical windows, chronological.
    pub windows: Vec<HabitWindowRow>,
}

/// The `habits stats` view (HF3, US-9): the domain fns' typed values.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct HabitStatsView {
    /// The habit's uuid.
    pub habit_id: String,
    /// The display title.
    pub title: String,
    /// The typed empty state (US-9 AC-3): no scheduled windows —
    /// `met`/`scheduled` are both 0 and no percentage exists.
    pub adherence_empty: bool,
    /// Met windows.
    pub adherence_met: u32,
    /// Scheduled (elapsed, non-transparent) windows.
    pub adherence_scheduled: u32,
    /// The best historical run.
    pub best_streak: u32,
    /// Per-window totals (the count column), chronological.
    pub totals: Vec<(chrono::NaiveDate, u32)>,
}

/// The `habits log` receipt: the window the increment landed in and
/// the *stored* post-increment count (a surplus repair is visible),
/// plus the outcome's reported value for the contract pin.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct HabitLogReceipt {
    /// The habit's uuid.
    pub habit_id: String,
    /// The window's period-start date.
    pub window: chrono::NaiveDate,
    /// The stored row count after the increment.
    pub count: u32,
    /// The outcome's reported count (equals `count` by construction).
    pub reported: u32,
}

/// The `habits adjust` receipt (the same shape as the log receipt).
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct HabitAdjustReceipt {
    /// The habit's uuid.
    pub habit_id: String,
    /// The corrected window's period-start date.
    pub window: chrono::NaiveDate,
    /// The stored row count after the correction.
    pub count: u32,
    /// The requested count.
    pub reported: u32,
}

/// The `habits skip` receipt: the marked window plus the streak read
/// back (the streak survived — US-1's observable).
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct HabitSkipReceipt {
    /// The addressed habit's uuid.
    pub habit_id: String,
    /// The marked window's period-start date.
    pub window: chrono::NaiveDate,
    /// The streak read back from the published snapshot.
    pub streak: u32,
}

/// The habit pause's typed posture at projection time (the
/// time-storage round's C4-7, D22): the two span-bearing forms.
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum HabitPausePostureView {
    /// The span contains `now` — the active posture.
    Active,
    /// The span's start lies ahead — the scheduled posture (R-8).
    Scheduled,
}

/// The stored pause's typed span projection (the time-storage round's
/// C4-7): the frozen instants plus the derived through-date and the
/// posture at projection time — device-local, free to change.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct HabitPauseSpanView {
    /// The span's start instant.
    pub from: DateTime<Utc>,
    /// The span's end instant (exclusive: the morning after the
    /// through-day).
    pub until: DateTime<Utc>,
    /// The derived inclusive through-date (the display leg).
    pub through: Option<chrono::NaiveDate>,
    /// The typed posture at projection time.
    pub posture: HabitPausePostureView,
}

/// The `habits pause`/`habits resume` receipt: the pause-through date
/// read back (`None` = resumed, the badge-hygiene posture) plus the
/// stored span's typed state (`None` while no span stands — a legacy
/// date-only row or a resume).
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct HabitPauseReceipt {
    /// The addressed habit's uuid.
    pub habit_id: String,
    /// The stored pause-through date (`None` after a resume).
    pub until: Option<chrono::NaiveDate>,
    /// The stored span's typed state (the time-storage round's C4-7).
    pub span: Option<HabitPauseSpanView>,
}

/// The `habits update` receipt. `changed: false` is the zero-flag (or
/// unchanged-mask) no-op carrying the current row.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct HabitUpdateReceipt {
    /// `false` = the mask named only unchanged values.
    pub changed: bool,
    /// The updated row.
    pub habit: Option<HabitRow>,
}

/// The `habits rm` receipt: the tombstone plus the surviving log-row
/// count — history outlives the tracker, structurally.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct HabitDeleteReceipt {
    /// The addressed habit's uuid.
    pub habit_id: String,
    /// `false` = the repeat no-op (already tombstoned).
    pub deleted: bool,
    /// The log rows that remain queryable.
    pub event_count: usize,
}

// ---- The `journal` family (DR-7 D-J11) --------------------------------------
// (`JournalReceipt` is the undo substrate's durable receipt above — the
// reflection family's types are `Reflection*` by the D-J1 ruling, not by
// style.)

/// One reflection-entry row: the whole entry as state truth (projected
/// from the published snapshot, never an input echo). The interactive
/// surface shows `extra_flags` too (parked names are data the user
/// wrote); the export leg stays at its ruled columns.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ReflectionRow {
    /// The entry's uuid.
    pub entry_id: String,
    /// The cadence's text form (`"day"` / `"week"` / `"month"`).
    pub cadence: String,
    /// The window-date label.
    pub day: chrono::NaiveDate,
    /// The reviewed window's opening instant.
    pub window_start: DateTime<Utc>,
    /// The reviewed window's closing instant (exclusive).
    pub window_end: DateTime<Utc>,
    /// The free-text body (may be empty).
    pub text: String,
    /// Mood rating, `1..=5` (`None` = unanswered).
    pub mood: Option<u8>,
    /// Energy rating, `1..=5`.
    pub energy: Option<u8>,
    /// The curated flag names, in set order.
    pub flags: Vec<String>,
    /// The parked unknown flag names, verbatim.
    pub extra_flags: Vec<String>,
    /// Row creation stamp.
    pub created_at: DateTime<Utc>,
    /// The last mutation stamp.
    pub updated_at: DateTime<Utc>,
}

/// The `journal add` receipt. `created: false` is the empty record's
/// accepted no-op (`entry: None` — nothing was stored, success, not an
/// error).
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ReflectionAddReceipt {
    /// `false` = the empty record (no text, no attributes).
    pub created: bool,
    /// The minted row, read back from the published snapshot.
    pub entry: Option<ReflectionRow>,
}

/// The `journal edit` receipt. `changed: false` is the unchanged-mask
/// (or tombstoned-target) no-op carrying the current row.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ReflectionEditReceipt {
    /// `false` = the mask named only unchanged values.
    pub changed: bool,
    /// The edited row (the current one on a no-op).
    pub entry: ReflectionRow,
}

/// The `journal delete` receipt: the pre-execute row (post-execute the
/// row is tombstoned — the `timers cancel` pre-state discipline).
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ReflectionDeleteReceipt {
    /// The tombstoned entry's uuid.
    pub entry_id: String,
    /// The deleted row's pre-state.
    pub entry: ReflectionRow,
}

/// The `journal list` payload: rows in canonical `(window_start, id)`
/// order.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ReflectionsList {
    /// The live rows.
    pub entries: Vec<ReflectionRow>,
}

// ---- The `review` reads (the CLI read-only twins) ---------------------------
// (App-owned serde projections of the review view's facts — never the
// domain's serde shapes. The window math stays the domain fold's; these
// types only carry its verdicts.)

/// The `review status` payload: the latest closed day window's state —
/// the facts the today view's surfacing card derives from, as typed
/// fields (the card's ruled copy stays the card's).
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ReviewStatusView {
    /// Whether a live day-cadence entry carries the latest closed
    /// window's label (the GUI's done-check verdict).
    pub done: bool,
    /// The surfacing card's cadence — always `"day"` (the card is
    /// day-cadence only).
    pub cadence: String,
    /// The latest closed window's ISO date label; present both when
    /// reviewed and when due — `null` only at chrono's date floor.
    pub window_day: Option<String>,
    /// The recorded entry's day when reviewed (equals `window_day` by
    /// the label-match law, stated explicitly so the JSON carries the
    /// fact rather than implying it); `null` while the window is
    /// un-reviewed.
    pub reviewed_day: Option<String>,
}

/// One trailing window's aggregate, typed (the domain fold's verbatim
/// fields plus the GUI's `empty` collapse flag). No derived percentage
/// exists on this shape — the habits-stats empty posture.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ReviewWindowStats {
    /// Σ estimates over the compared rows, seconds.
    pub estimated_seconds: u64,
    /// Σ actuals over the compared rows, seconds.
    pub actual_seconds: u64,
    /// `actual − estimated`, signed seconds (positive = the
    /// planning-fallacy direction).
    pub gap_seconds: i64,
    /// Rows with both sides observed.
    pub compared: usize,
    /// Tracked completions with no estimate — excluded from the gap,
    /// never zero-counted.
    pub skipped_unestimated: usize,
    /// Estimated completions never tracked — excluded from the gap,
    /// never zero-counted.
    pub skipped_untracked: usize,
    /// The GUI's collapse flag: no compared rows in the window.
    pub empty: bool,
}

/// One completed task's calibration row (the ledger's unit), typed.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ReviewLedgerRow {
    /// The completed task's uuid.
    pub task: String,
    /// The live task's current title (renames re-label history rows).
    pub title: String,
    /// The completion stamp's calendar-offset ISO date (the GUI
    /// ledger's date-column form).
    pub completed: String,
    /// The task's estimate of record, seconds; `null` = unestimated.
    pub estimate_seconds: Option<i64>,
    /// Σ work durations, lifetime (never window-clipped), seconds.
    pub actual_seconds: u64,
    /// At least one work entry exists — the actual side is observed.
    pub tracked: bool,
    /// `actual − estimate` in signed seconds when the row is compared
    /// (both sides observed); `null` otherwise — never zero-counted.
    pub gap_seconds: Option<i64>,
}

/// The `review stats` payload: the two configured trailing windows'
/// aggregates plus the wider window's per-task ledger (newest
/// completion first, the domain fold's own order).
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ReviewStatsView {
    /// The short window's aggregate (`[ui] review_window_short_days`).
    pub short: ReviewWindowStats,
    /// The long window's aggregate (`[ui] review_window_long_days`).
    pub long: ReviewWindowStats,
    /// The configured short-window length, days — the scripting
    /// consumer's window bounds without recomputing them.
    pub short_days: u32,
    /// The configured long-window length, days.
    pub long_days: u32,
    /// The wider window's ledger rows, newest completion first.
    pub ledger: Vec<ReviewLedgerRow>,
}

/// The human `review status` render: one `field: value` line per typed
/// fact (the `render_text_show` law) — the cadence word and ISO dates
/// only; the surfacing card's ruled copy is not this lane's, and a
/// `-` marks the honest absent day (the roster's dash convention).
#[must_use]
pub fn render_text_review_status(view: &ReviewStatusView) -> String {
    let mut lines = Vec::new();
    lines.push(format!("cadence: {}", view.cadence));
    lines.push(format!(
        "window: {}",
        view.window_day.as_deref().unwrap_or("-")
    ));
    lines.push(format!(
        "reviewed: {}",
        view.reviewed_day.as_deref().unwrap_or("-")
    ));
    lines.join("\n")
}

/// The human `review stats` render: the review view's own phrase fns
/// (`review_window` — which folds the seconds phrases, the gap's
/// direction, and the honest compared line — over the typed fields)
/// plus one canonical tab row per ledger row
/// (`task\ttitle\tcompleted\testimate\tactual\tgap`), dashes in absent
/// columns. The window blocks are labeled by their configured day
/// counts; the ledger renders no rows when the fold produced none.
#[must_use]
pub fn render_text_review_stats(view: &ReviewStatsView) -> String {
    use taskboard_ui_slint::presentation::{
        effort_phrase, review_gap_phrase, review_seconds_phrase, review_window,
    };
    let mut lines = Vec::new();
    for (days, window) in [(view.short_days, &view.short), (view.long_days, &view.long)] {
        // The view's aggregate fields are the domain fold's verbatim
        // fields, so the round-trip is lossless and the phrases come
        // from the GUI's one formatter — never re-spelled here.
        let phrases = review_window(&aggregate_of(window));
        lines.push(format!("window: {days} days"));
        lines.push(format!("estimated: {}", phrases.estimated));
        lines.push(format!("actual: {}", phrases.actual));
        lines.push(format!("gap: {}", phrases.gap));
        lines.push(format!("compared: {}", phrases.compared));
    }
    for row in &view.ledger {
        // Absent columns dash (the roster's convention): the estimate
        // when unestimated, the actual when untracked, the gap when
        // the row is not compared. `estimate_seconds`/`actual_seconds`
        // are non-negative by construction (the mint and the fold).
        // The estimate column speaks the estimate-of-record's canonical
        // form (`effort_phrase` — the GUI ledger's own cell formatter,
        // `30m`/`1h30m`), not the measured-duration phrase the actual
        // column uses; the seconds round-trip through the mint is
        // exact (`Effort` is u64 seconds, the storage codec bounds it
        // at `i64::MAX`).
        let estimate = row.estimate_seconds.map_or_else(
            || "-".to_owned(),
            |seconds| effort_phrase(Some(taskboard_domain::Effort::new(seconds.unsigned_abs()))),
        );
        let actual = if row.tracked {
            review_seconds_phrase(row.actual_seconds)
        } else {
            "-".to_owned()
        };
        let gap = row
            .gap_seconds
            .map_or_else(|| "-".to_owned(), review_gap_phrase);
        lines.push(format!(
            "{}\t{}\t{}\t{estimate}\t{actual}\t{gap}",
            row.task, row.title, row.completed
        ));
    }
    lines.join("\n")
}

/// The verbatim domain aggregate behind a typed window (the view's
/// fields ARE the fold's fields — see [`ReviewWindowStats`]).
fn aggregate_of(window: &ReviewWindowStats) -> taskboard_domain::CalibrationAggregate {
    taskboard_domain::CalibrationAggregate {
        estimated_seconds: window.estimated_seconds,
        actual_seconds: window.actual_seconds,
        gap_seconds: window.gap_seconds,
        compared: window.compared,
        skipped_unestimated: window.skipped_unestimated,
        skipped_untracked: window.skipped_untracked,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use taskboard_domain::AppDataUnreadable;

    /// The `sidecar.reason` strings are the typed CLI wire contract:
    /// every unreadable form projects a distinct snake-case value
    /// (structural, matched by value — never message text).
    #[test]
    fn sidecar_view_projects_every_reason_typed() {
        let reason = |r| {
            sidecar_view(taskboard_domain::SidecarHealth::Unreadable(r))
                .expect("unreadable projects Some")
        };
        assert!(sidecar_view(taskboard_domain::SidecarHealth::Healthy).is_none());
        assert_eq!(
            reason(AppDataUnreadable::FormatTooNew { format: 7 }),
            SidecarHealthView {
                reason: "format_too_new".to_owned(),
                format: Some(7),
            }
        );
        for (r, expected) in [
            (AppDataUnreadable::Transport, "transport"),
            (AppDataUnreadable::AccessDenied, "access_denied"),
            (AppDataUnreadable::ServerFault, "server_fault"),
            (AppDataUnreadable::Decode, "decode"),
            (AppDataUnreadable::ForeignBoard, "foreign_board"),
        ] {
            assert_eq!(
                reason(r),
                SidecarHealthView {
                    reason: expected.to_owned(),
                    format: None,
                },
                "{r:?}"
            );
        }
    }

    /// `us2_s6_batch_view_carries_per_key_entries_and_the_lane_bit`
    /// (journey W-7, US-2/S6 + AC-6): the typed batch receipt's JSON
    /// shape — one entry per pair in argv order, each carrying its
    /// own key/value echo, and the ONE lane bit for the whole
    /// invocation. Structural, machine-checkable; never label text.
    #[test]
    fn us2_s6_batch_view_carries_per_key_entries_and_the_lane_bit() {
        let view = ConfigBatchSetView {
            entries: vec![
                ConfigSetView {
                    key: "reminders.tick_secs".to_owned(),
                    value: Some("45".to_owned()),
                    applied_live: true,
                },
                ConfigSetView {
                    key: "focus.work_mins".to_owned(),
                    value: Some("50".to_owned()),
                    applied_live: true,
                },
            ],
            applied_live: true,
        };
        let json = serde_json::to_value(&view).expect("serializes");
        let entries = json
            .get("entries")
            .and_then(|e| e.as_array())
            .expect("entries array");
        assert_eq!(entries.len(), 2, "one entry per pair");
        assert_eq!(
            entries[0].get("key").and_then(|k| k.as_str()),
            Some("reminders.tick_secs")
        );
        assert_eq!(entries[0].get("value").and_then(|v| v.as_str()), Some("45"));
        assert_eq!(
            entries[1].get("key").and_then(|k| k.as_str()),
            Some("focus.work_mins")
        );
        assert_eq!(
            json.get("applied_live")
                .and_then(serde_json::Value::as_bool),
            Some(true),
            "one lane bit for the whole invocation"
        );
        // The typed view round-trips through the Exec bytes.
        let text = serde_json::to_string(&view).expect("serializes");
        let back: ConfigBatchSetView = serde_json::from_str(&text).expect("deserializes");
        assert_eq!(back, view);

        // The next-start lane bit rides the same shape.
        let view = ConfigBatchSetView {
            entries: vec![ConfigSetView {
                key: "ui.due_soon_days".to_owned(),
                value: Some("14".to_owned()),
                applied_live: false,
            }],
            applied_live: false,
        };
        let json = serde_json::to_value(&view).expect("serializes");
        assert_eq!(
            json.get("applied_live")
                .and_then(serde_json::Value::as_bool),
            Some(false)
        );
    }

    /// `us1_s6_batch_unset_view_carries_none_entries_and_the_lane_bit`
    /// (US-1/S6, W-8): the unset batch view's JSON carries one
    /// `value: none` entry per key plus the single lane bit; the
    /// `ConfigBatchUnsetView` alias round-trips through the same wire
    /// shape as the set batch (D-VIEW).
    #[test]
    fn us1_s6_batch_unset_view_carries_none_entries_and_the_lane_bit() {
        let view = ConfigBatchUnsetView {
            entries: vec![
                ConfigSetView {
                    key: "focus.work_mins".to_owned(),
                    value: None,
                    applied_live: true,
                },
                ConfigSetView {
                    key: "reminders.tick_secs".to_owned(),
                    value: None,
                    applied_live: true,
                },
            ],
            applied_live: true,
        };
        let back: ConfigBatchSetView =
            serde_json::from_str(&serde_json::to_string(&view).expect("serializes"))
                .expect("deserializes");
        assert_eq!(back, view, "the alias is the same wire shape");
        let entries: Vec<_> = back
            .entries
            .iter()
            .map(|entry| (entry.key.as_str(), entry.value.as_deref()))
            .collect();
        assert_eq!(
            entries,
            vec![("focus.work_mins", None), ("reminders.tick_secs", None)],
            "one value:none echo per key, argv order"
        );
        assert!(back.applied_live, "one lane bit for the whole invocation");
    }

    /// `us2_s3_reload_view_carries_outcome_and_path` (US-2/S3, W-8):
    /// the reload view's JSON carries the typed outcome and the
    /// resolved path — no new outcome classes (D-RELOAD-OUTCOME).
    #[test]
    fn us2_s3_reload_view_carries_outcome_and_path() {
        let view = ConfigReloadView {
            outcome: taskboard_domain::ConfigReloadOutcome::Applied,
            path: std::path::PathBuf::from("/tmp/taskboard.toml"),
        };
        let back: ConfigReloadView =
            serde_json::from_str(&serde_json::to_string(&view).expect("serializes"))
                .expect("deserializes");
        assert_eq!(back, view);
        assert_eq!(back.path, std::path::PathBuf::from("/tmp/taskboard.toml"));
        assert_eq!(back.outcome, taskboard_domain::ConfigReloadOutcome::Applied);
    }
}

#[cfg(all(test, feature = "pdf-export"))]
mod open_failure_pins {
    use super::OpenFailure;
    use crate::pdf::deliver::OpenError;

    /// The typed mapping pin (#1229, output.rs): every viewer-open
    /// failure maps to its distinct typed variant — never
    /// `Default::default()`.
    #[test]
    fn open_errors_map_to_their_distinct_typed_variants() {
        assert_eq!(
            OpenFailure::from(&OpenError::NotFound),
            OpenFailure::NotFound
        );
        assert_eq!(
            OpenFailure::from(&OpenError::Spawn(std::io::ErrorKind::Other)),
            OpenFailure::Spawn
        );
        assert_eq!(
            OpenFailure::from(&OpenError::NoDisplay),
            OpenFailure::NoDisplay
        );
        assert_ne!(OpenFailure::NotFound, OpenFailure::Spawn);
        assert_ne!(OpenFailure::Spawn, OpenFailure::NoDisplay);
        assert_ne!(OpenFailure::NotFound, OpenFailure::NoDisplay);
    }
}
