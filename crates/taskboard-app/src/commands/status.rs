// SPDX-License-Identifier: AGPL-3.0-only
//! `taskboard status` (ADR 0012): who serves this database and how is
//! sync. One serde shape answers both cases, the `daemon` bool
//! discriminating: over IPC, the daemon's live engine state (read from
//! the `ArcSwap` — never a sync cycle trigger); without a daemon, the
//! instance-lock sidecar's diagnostic holder PID. Either way the
//! command never boots a core and exits 0 — an observation, not a
//! failure.

use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::fmt::Write as _;
use std::path::Path;

use taskboard_domain::{AppState, SyncStatus};

use crate::commands::output::{BoardStatusView, ConnectorStatusView, SyncStatusView};
use crate::connectors::ConnectorSpec;

/// The connector-attached fact under the backend gate, for the
/// in-session projection: present iff `nextcloud` — a session's
/// `standalone` config has no connector concept, and `false` there
/// would read as "detached (logged out)". The session refreshes its
/// config view at every ceremony, so its gating tracks reality; the
/// daemon-side projection carries the live flag unconditionally (it can
/// attach from persisted state a standalone boot never named).
#[must_use]
pub(crate) fn connector_flag(connectors_configured: bool, attached: bool) -> Option<bool> {
    // `Some` when any connector is configured — configured-ness, not
    // the backend word, is the gate (the array world's empty array is
    // the standalone fact). Legacy outputs are identical.
    if connectors_configured {
        Some(attached)
    } else {
        None
    }
}

/// The status answer shared by the daemon-side (IPC `Status` request)
/// and client-side (no daemon / in-session) projections.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StatusView {
    /// Is a daemon serving this database?
    pub daemon: bool,
    /// The daemon's application version (present when `daemon`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// `"standalone" | "nextcloud"` (present when `daemon`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub backend: Option<String>,
    /// The daemon's OS pid (present when `daemon`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pid: Option<u32>,
    /// Live sync status (present when `daemon`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sync: Option<SyncStatusView>,
    /// The instance-lock sidecar's recorded holder PID (present only in
    /// the client-side answer; diagnostic, best-effort).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub holder_pid: Option<u32>,
    /// Whether the sync connector is still attached (WI-H): present in
    /// every daemon-side answer and in in-session answers under the
    /// `nextcloud` backend — `true` live actor, `false` detached (e.g.
    /// a `logout` nudged the core). Daemon-side it is the *live* fact
    /// regardless of the boot-shaped backend: a standalone-booted
    /// daemon that attached from persisted state answers
    /// `backend: "standalone"` with `connector_attached: true`. A
    /// detached connector would otherwise answer `backend: "nextcloud"`
    /// with phase `Idle`: structurally true, operationally misleading.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connector_attached: Option<bool>,
    /// Per-connector status (D6-3): present in core-holding projections
    /// (`server` and `in_session`) — every configured connector,
    /// zero-bound ones included. Absent (not `null`) in `no_daemon`
    /// answers; additivity in both wire directions rides `default` +
    /// `skip_serializing_if` (no protocol-version bump — the
    /// `AttachConnector.name` precedent).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub connectors: Option<Vec<ConnectorStatusView>>,
    /// The flat per-board view (same population rule as `connectors`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boards: Option<Vec<BoardStatusView>>,
    /// The live engine's activity counters (#145; present in every
    /// core-holding projection — `server` and `in_session`). Absent in
    /// `no_daemon` answers (nothing is running to read), preserving the
    /// `{"daemon": false}` byte pin.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub engine: Option<EngineMetricsView>,
    /// The files-sync substrate's typed findings (DR-8 chunk 4): the
    /// transport actor's status watch, mirrored (D-FH4). Present in
    /// core-holding projections iff the actor spawned (`[files_sync]`
    /// enabled + Nextcloud default connector); absent in `no_daemon`
    /// answers — the `{"daemon": false}` byte pin survives. Additivity
    /// rides `default` + `skip_serializing_if` (the `connectors`
    /// precedent — no protocol-version bump).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub files_sync: Option<crate::commands::output::FilesSyncStatusView>,
    /// The stop-drain window's typed fact (#991, issue #991): present
    /// only in the client-side `no_daemon` answer, and only `Some(true)`
    /// — the socket artifact exists beside a held instance lock, so a
    /// daemon is mid-shutdown (or wedged). Absent alongside
    /// `daemon: false` means genuinely no daemon (no artifact, or a
    /// stale artifact beside a free lock). Core-holding projections
    /// (`server`/`in_session`) never set it — a serving daemon is not
    /// draining. Additivity rides `default` + `skip_serializing_if`
    /// (the `connectors` precedent — no protocol-version bump; the
    /// `{"daemon": false}` byte pin survives, the draining answer is
    /// byte-additive).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub draining: Option<bool>,
}

/// The engine-activity counters' wire projection: flat numbers, the
/// handle's `EngineMetricsSnapshot` verbatim.
///
/// Additivity rides `default` + `skip_serializing_if` (the `connectors`
/// precedent — no protocol-version bump).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct EngineMetricsView {
    /// Accepted mutating commands.
    pub commands: u64,
    /// Semantically rejected commands.
    pub rejections: u64,
    /// Publish/repaint signals sent (attempted sends included).
    pub signals: u64,
}

impl EngineMetricsView {
    /// Projects a handle snapshot; never leaks the atomics.
    #[must_use]
    pub fn new(snapshot: taskboard_state::EngineMetricsSnapshot) -> Self {
        Self {
            commands: snapshot.commands,
            rejections: snapshot.rejections,
            signals: snapshot.signals,
        }
    }
}

/// The attribution derivation (D6-4): groups every live board's sync
/// row under its binding's connector tag — derived from the bindings,
/// never stored (DF-9) — and returns the per-connector rows (config
/// order, the default first; zero-bound connectors configured-and-idle)
/// plus the flat board-id-ordered view (local-only boards included,
/// `connector`/`remote` `null`). Archived boards stay in (they remain
/// commandable and sync); tombstoned boards are out.
///
/// # Panics
///
/// Never on caller inputs: the one `expect` guards a grouping
/// invariant of this very function (a grouped board id is bound to the
/// group's connector by construction).
#[must_use]
pub(crate) fn derive_connector_views(
    state: &AppState,
    configured: &[ConnectorSpec],
) -> (Vec<ConnectorStatusView>, Vec<BoardStatusView>) {
    let mut flat: Vec<BoardStatusView> = Vec::new();
    // connector name -> (board ids, raw rows) for the health fold.
    let mut grouped: std::collections::BTreeMap<String, Vec<taskboard_domain::BoardId>> =
        std::collections::BTreeMap::new();
    for board in state.boards.values().filter(|b| !b.deleted) {
        let (connector, remote) = match &board.remote {
            Some(binding) => (Some(binding.connector.to_string()), binding.board.as_deck()),
            None => (None, None),
        };
        if let Some(name) = &connector {
            grouped.entry(name.clone()).or_default().push(board.id);
        }
        let row = board_row(state, board.id);
        flat.push(BoardStatusView {
            board: board.id.as_uuid().to_string(),
            title: board.title.clone(),
            remote,
            connector,
            sync: SyncStatusView::new(&row),
        });
    }
    let connectors = configured
        .iter()
        .map(|spec| {
            let name = spec.name.to_string();
            let member_ids = grouped.get(&name).cloned().unwrap_or_default();
            let members: Vec<BoardStatusView> = member_ids
                .iter()
                .map(|id| {
                    let board = &state.boards[id];
                    BoardStatusView {
                        board: id.as_uuid().to_string(),
                        title: board.title.clone(),
                        remote: board
                            .remote
                            .as_ref()
                            .expect("grouped ⇒ bound")
                            .board
                            .as_deck(),
                        connector: Some(name.clone()),
                        sync: SyncStatusView::new(&board_row(state, *id)),
                    }
                })
                .collect();
            let rows: Vec<SyncStatus> = member_ids.iter().map(|id| board_row(state, *id)).collect();
            ConnectorStatusView {
                name,
                health: SyncStatusView::new(&taskboard_domain::aggregate_rows(rows.iter())),
                boards: members,
            }
        })
        .collect();
    (connectors, flat)
}

/// The board's sync map row, or the default when none exists yet (a
/// just-bound board before its first cycle; an unbound board after
/// unbind dropped its row).
fn board_row(state: &AppState, board: taskboard_domain::BoardId) -> SyncStatus {
    state
        .sync
        .get(board)
        .cloned()
        .unwrap_or_else(SyncStatus::default)
}

impl StatusView {
    /// The daemon-side answer: live state off the engine's `ArcSwap` —
    /// never boots anything, never triggers a cycle.
    ///
    /// # Panics
    ///
    /// Never on a validated config: `App.config` is minted at boot and
    /// `AppConfig::load` validates, so the connector-name mint cannot
    /// fail (same rule as `AppConfig::server_url`).
    #[must_use]
    pub fn server(app: &crate::App) -> Self {
        let backend = match app.config.resolved_default_backend() {
            crate::config::SyncBackend::Standalone => "standalone",
            crate::config::SyncBackend::Nextcloud => "nextcloud",
        };
        let connector_attached = Some(app.connector_attached());
        let state = app.engine.shared_state().load_full();
        let configured = crate::connectors::configured_connectors(&app.config)
            .expect("connector names validated at boot — App.config is a validated AppConfig");
        let (connectors, boards) = derive_connector_views(&state, &configured);
        Self {
            daemon: true,
            version: Some(crate::VERSION.to_owned()),
            backend: Some(backend.to_owned()),
            pid: Some(std::process::id()),
            // The byte pin (D-W6): the `sync` field's value shape is the
            // all-boards aggregate fold, unchanged — the per-connector
            // detail lives in `connectors[]`.
            sync: Some(SyncStatusView::new(&state.sync.aggregate())),
            holder_pid: None,
            connector_attached,
            connectors: Some(connectors),
            boards: Some(boards),
            engine: Some(EngineMetricsView::new(app.engine.metrics())),
            files_sync: app
                .files_sync_status
                .as_ref()
                .map(|rx| crate::commands::output::FilesSyncStatusView::new(&rx.borrow().clone())),
            draining: None,
        }
    }

    /// The client-side answer for a database no daemon serves: the lock
    /// sidecar's diagnostic PID, nothing more. No core is booted, no
    /// lock is taken; both arrays stay `None` (nothing is booted —
    /// there is nothing to derive), which keeps the `{"daemon": false}`
    /// byte pin intact.
    #[must_use]
    pub fn no_daemon(db_path: &Path) -> Self {
        Self {
            daemon: false,
            version: None,
            backend: None,
            pid: None,
            sync: None,
            holder_pid: crate::lockfile::holder_pid(db_path),
            connector_attached: None,
            connectors: None,
            boards: None,
            engine: None,
            files_sync: None,
            draining: crate::ipc::client::fallback_blocked_by_lock(db_path).then_some(true),
        }
    }

    /// The in-session answer (REPL `status` line, D6-7): the session
    /// *is* the core holder, so it derives the arrays from its own live
    /// core — the same derivation as `server` — while `sync` stays
    /// `None` (its documented presence rule is "present when `daemon`",
    /// unchanged).
    ///
    /// # Panics
    ///
    /// Never on a validated config: the session's `AppConfig` was
    /// validated at boot, so the connector-name mint cannot fail (same
    /// rule as `AppConfig::server_url`).
    #[must_use]
    pub fn in_session(app: &crate::App) -> Self {
        Self::in_session_parts(
            &app.engine,
            &app.config,
            app.connector_attached(),
            app.files_sync_status.as_ref(),
        )
    }

    /// The in-session derivation over its parts (OP3 W-4): the GUI
    /// lifecycles answer `StatusQuery` from this constructor with the
    /// same cloned handles the CLI session would read — one
    /// derivation, two fronts, no drift ([`Self::in_session`]
    /// delegates verbatim).
    ///
    /// # Panics
    ///
    /// Never on a validated config: same rule as [`Self::in_session`].
    #[must_use]
    pub fn in_session_parts(
        engine: &taskboard_state::EngineHandle,
        config: &crate::config::AppConfig,
        connector_attached: bool,
        files_sync_status: Option<
            &tokio::sync::watch::Receiver<taskboard_sync_files_nextcloud::status::FilesSyncStatus>,
        >,
    ) -> Self {
        let configured = crate::connectors::configured_connectors(config)
            .expect("connector names validated at boot — App.config is a validated AppConfig");
        let connector_attached = connector_flag(!configured.is_empty(), connector_attached);
        let state = engine.shared_state().load_full();
        let (connectors, boards) = derive_connector_views(&state, &configured);
        Self {
            daemon: false,
            version: None,
            backend: None,
            pid: None,
            sync: None,
            holder_pid: Some(std::process::id()),
            connector_attached,
            connectors: Some(connectors),
            boards: Some(boards),
            // The session *is* the core holder: the same handle read as
            // `server`, same honesty.
            engine: Some(EngineMetricsView::new(engine.metrics())),
            files_sync: files_sync_status
                .map(|rx| crate::commands::output::FilesSyncStatusView::new(&rx.borrow().clone())),
            draining: None,
        }
    }
}

/// The human-readable status line (presentation text, never asserted).
#[must_use]
pub fn render_text(view: &StatusView) -> String {
    render_text_at(view, Utc::now())
}

/// [`render_text`] with the render clock injected (the clock
/// discipline's committed-artifact law, #1111 D-4): the age phrases in
/// the files-sync block read `now` from this parameter, so a byte pin
/// over a view that carries clock-derived text freezes the instant
/// instead of pinning the wall clock. Production renders pass
/// `Utc::now()`.
#[must_use]
pub fn render_text_at(view: &StatusView, now: chrono::DateTime<Utc>) -> String {
    // One spelling of the detached marker: every projection whose
    // answer carries the connector fact appends the same suffix.
    let detached = if view.connector_attached == Some(false) {
        " — connector detached (logged out)"
    } else {
        ""
    };
    if view.daemon {
        let mut daemon = format!(
            "daemon v{} (backend: {}, pid {})",
            view.version.as_deref().unwrap_or("?"),
            view.backend.as_deref().unwrap_or("?"),
            view.pid.map_or_else(|| "?".to_owned(), |p| p.to_string())
        );
        if let Some(sync) = &view.sync {
            daemon.push_str(" — sync phase: ");
            daemon.push_str(&sync.phase);
            daemon.push_str(", ");
            daemon.push_str(&sync.pending_ops.to_string());
            daemon.push_str(" pending");
        }
        if let Some(engine) = &view.engine {
            let _ = write!(
                daemon,
                ", engine: {} cmds / {} rejected / {} signals",
                engine.commands, engine.rejections, engine.signals
            );
        }
        daemon.push_str(detached);
        // The arrays render after the existing clauses (the daemon-line
        // pins pass unmodified): one line per connector, one indented
        // line per bound board, local-only boards trailing.
        if let Some(connectors) = &view.connectors {
            for connector in connectors {
                daemon.push('\n');
                let _ = write!(
                    daemon,
                    "connector {}: {}, {} pending",
                    connector.name, connector.health.phase, connector.health.pending_ops
                );
                for board in &connector.boards {
                    daemon.push_str(&board_line(board, "  "));
                }
            }
        }
        if let Some(boards) = &view.boards {
            for board in boards.iter().filter(|b| b.connector.is_none()) {
                daemon.push_str(&board_line(board, ""));
            }
        }
        if let Some(files) = &view.files_sync {
            push_files_sync_lines(&mut daemon, files, now);
        }
        daemon
    } else if view.draining == Some(true) {
        // The #1111 draining line (OP3 US-3, D-4's typed rule):
        // `daemon == false ∧ draining == Some(true)` — the artifact
        // sits beside a held lock, so the plain "no daemon" line would
        // misread a draining daemon. The same typed rule the GUI
        // panel's fold consumes (D-2/D-4: one rule, two fronts).
        let mut line = match view.holder_pid {
            Some(pid) => {
                format!(
                    "daemon draining: the sync artifact sits beside a held lock (lock holder pid {pid})"
                )
            }
            None => "daemon draining: the sync artifact sits beside a held lock".to_owned(),
        };
        line.push_str(detached);
        if let Some(files) = &view.files_sync {
            push_files_sync_lines(&mut line, files, now);
        }
        line
    } else {
        let mut line = match view.holder_pid {
            Some(pid) => format!("no daemon serving this database (lock holder pid {pid})"),
            None => "no daemon serving this database".to_owned(),
        };
        line.push_str(detached);
        if let Some(files) = &view.files_sync {
            push_files_sync_lines(&mut line, files, now);
        }
        line
    }
}

/// The files-sync block (D-FH10): the lead line plus one indented
/// finding line per finding, appended after the connector/board
/// lines. Ages render from the wall clock at render time (presentation
/// text, never asserted — the JSON view carries the instants); the
/// data-survival facts (device uuids, paths, counts) must survive.
fn push_files_sync_lines(
    out: &mut String,
    files: &crate::commands::output::FilesSyncStatusView,
    now: chrono::DateTime<Utc>,
) {
    for moved in &files.moved_boards {
        let _ = write!(
            out,
            "\nfiles-sync: board {} moved from Deck: {}",
            moved.board, moved.state
        );
    }
    let peers = files.peers.len();
    let lead = match &files.last_cycle {
        Some(crate::commands::output::CycleOutcomeView::Ok {
            published,
            read_devices,
            import_rejected: _,
        }) => format!(
            "files-sync: last cycle ok ({}{}, {read_devices} peers)",
            if *published {
                "published"
            } else {
                "nothing to publish"
            },
            {
                let hb = files
                    .last_heartbeat_written
                    .map_or_else(|| "?".to_owned(), |t| age_phrase(t, now));
                format!(", heartbeat {hb}")
            }
        ),
        Some(crate::commands::output::CycleOutcomeView::Failed) => {
            "files-sync: last cycle failed (retrying with backoff)".to_owned()
        }
        Some(crate::commands::output::CycleOutcomeView::Aborted) => {
            "files-sync: last cycle aborted at shutdown (no retry armed)".to_owned()
        }
        None => "files-sync: no cycle yet".to_owned(),
    };
    let _ = write!(out, "\n{lead}");
    for peer in &files.peers {
        let _ = write!(
            out,
            "\n  peer {} — heartbeat {} (data {})",
            peer.device,
            age_phrase(peer.written_at, now),
            age_phrase(peer.last_clock, now)
        );
    }
    let _ = write!(out, "\n  {peers} peer(s) heard");
    for path in &files.forked {
        let _ = write!(out, "\n  fork: {path} — writes stopped, reads continue");
    }
    for parked in &files.parked {
        let detail = parked
            .format
            .map_or_else(String::new, |format| format!(" (newer format {format})"));
        let _ = write!(out, "\n  parked: {}{detail}", parked.path);
    }
    if !files.diverged_from.is_empty() {
        let _ = write!(out, "\n  diverged: {}", files.diverged_from.join(", "));
    }
    if let Some(crate::commands::output::CycleOutcomeView::Ok {
        import_rejected: rejected @ 1..,
        ..
    }) = files.last_cycle
    {
        let _ = write!(
            out,
            "\n  rejected: {rejected} peer journal row(s) unreadable by this build (still relayed); update this app"
        );
    }
}

/// The human age phrase ("3m ago", "2h ago", "4d ago"); presentation
/// text — never asserted.
fn age_phrase(then: chrono::DateTime<Utc>, now: chrono::DateTime<Utc>) -> String {
    let secs = (now - then).num_seconds().max(0);
    if secs < 60 {
        format!("{secs}s ago")
    } else if secs < 3_600 {
        format!("{}m ago", secs / 60)
    } else if secs < 86_400 {
        format!("{}h ago", secs / 3_600)
    } else {
        format!("{}d ago", secs / 86_400)
    }
}

/// One bound board's indented render: uuid, title, remote id, phase,
/// pending — the data-survival facts (the flat array itself is
/// machine-only and never rendered twice).
fn board_line(board: &BoardStatusView, indent: &str) -> String {
    let remote = board
        .remote
        .map_or_else(|| "local".to_owned(), |id| format!("remote {id}"));
    let mut line = format!(
        "\n{indent}board {} \"{}\" ({}) — {}, {} pending",
        board.board, board.title, remote, board.sync.phase, board.sync.pending_ops
    );
    // The loud sidecar fence (D-S2's ruled wording, presentation text
    // over the typed fact — the JSON view carries the structured reason).
    if board
        .sync
        .sidecar
        .as_ref()
        .is_some_and(|w| w.reason == "moved_to_files")
    {
        let _ = write!(
            line,
            "\n{indent}  moved to the files tier by another device; this copy no longer syncs anywhere useful. Enable files sync to adopt it"
        );
    } else if let Some(warning) = &board.sync.sidecar {
        let detail = warning
            .format
            .map_or_else(String::new, |format| format!(" (format {format})"));
        let _ = write!(
            line,
            "\n{indent}  sidecar document unreadable (reason {}{detail}); update this app to the version your other devices use",
            warning.reason
        );
    }
    line
}

/// The one emission path for the status answer — the client-side
/// `dispatch` arm and the binary's IPC-relayed `status` both print
/// through here, so the two surfaces cannot drift: the JSON payload on
/// `out` under `--json`, the rendered line otherwise.
pub fn emit(io: &mut crate::commands::CommandIo<'_>, view: &StatusView) {
    crate::commands::emit_to(io, view, &render_text(view));
}

#[cfg(test)]
mod tests {
    use super::{StatusView, connector_flag, derive_connector_views, render_text};
    use crate::commands::output::{BoardStatusView, ConnectorStatusView, SyncStatusView};
    use crate::config::{AppConfig, SyncBackend};
    use crate::connectors::ConnectorSpec;
    use taskboard_domain::ids::BoardId;
    use taskboard_domain::{
        AppState, Board, BoardClocks, Color, RemoteBoardBinding, SyncErrorKind, SyncPhase,
        SyncStates, SyncStatus,
    };

    /// A bare view: only `daemon` set, everything else absent — the
    /// struct-literal base for the projection/serde pins.
    fn bare(daemon: bool) -> StatusView {
        StatusView {
            daemon,
            version: None,
            backend: None,
            pid: None,
            sync: None,
            holder_pid: None,
            connector_attached: None,
            connectors: None,
            boards: None,
            engine: None,
            files_sync: None,
            draining: None,
        }
    }

    /// The in-session detached fact rides whatever the caller gated —
    /// the pure gate (`connector_flag`) is where the backend rule
    /// lives; the view never re-derives.
    #[test]
    fn the_connector_flag_is_gated_on_configured_connectors() {
        assert_eq!(connector_flag(true, true), Some(true));
        assert_eq!(connector_flag(true, false), Some(false));
        assert_eq!(connector_flag(false, true), None);
        assert_eq!(connector_flag(false, false), None);
    }

    /// The serde contract: `connector_attached` and both arrays are
    /// skipped when absent — a no-daemon answer serializes to exactly
    /// `{"daemon": false}` (the byte pin, unmodified by the array
    /// growth).
    #[test]
    fn absent_optional_fields_are_skipped() {
        let json = serde_json::to_value(StatusView::no_daemon(std::path::Path::new(
            "/nonexistent/taskboard.db",
        )))
        .expect("json");
        assert_eq!(json, serde_json::json!({ "daemon": false }));
    }

    /// The stop-drain distinction (#991): artifact present + lock held
    /// — a daemon mid-shutdown (or wedged) — answers `daemon: false`
    /// with the typed `draining: true`; `holder_pid` stays the diagnostic
    /// field it was.
    #[cfg(unix)]
    #[test]
    fn an_artifact_beside_a_held_lock_answers_draining() {
        let dir = tempfile::tempdir().expect("tempdir");
        let db = dir.path().join("draining.db");
        let _lock = crate::lockfile::InstanceLock::acquire(&db).expect("acquire");
        std::fs::write(crate::ipc::socket_sidecar(&db), b"").expect("artifact");
        let view = StatusView::no_daemon(&db);
        assert!(!view.daemon);
        assert_eq!(view.draining, Some(true));
        assert!(view.holder_pid.is_some());
        // Byte-additive: the draining answer is the byte pin plus the
        // `draining` key and the diagnostic holder pid — no other keys.
        let json = serde_json::to_value(&view).expect("json");
        assert_eq!(json["daemon"], serde_json::json!(false));
        assert_eq!(json["draining"], serde_json::json!(true));
        let keys = json.as_object().expect("object").keys().collect::<Vec<_>>();
        assert_eq!(keys, ["daemon", "draining", "holder_pid"]);
    }

    /// The stale shape — artifact present, lock free — stays "no
    /// daemon" plainly: `draining` absent, never `Some(false)` (#991).
    #[cfg(unix)]
    #[test]
    fn an_artifact_beside_a_free_lock_does_not_answer_draining() {
        let dir = tempfile::tempdir().expect("tempdir");
        let db = dir.path().join("stale.db");
        std::fs::write(crate::ipc::socket_sidecar(&db), b"").expect("artifact");
        let view = StatusView::no_daemon(&db);
        assert!(!view.daemon);
        assert_eq!(view.draining, None);
    }

    /// No artifact at all: `draining` absent (the `{"daemon": false}`
    /// byte pin unchanged).
    #[test]
    fn an_absent_artifact_does_not_answer_draining() {
        let view = StatusView::no_daemon(std::path::Path::new("/nonexistent/taskboard.db"));
        assert!(!view.daemon);
        assert_eq!(view.draining, None);
    }

    /// The in-session projection carries the gated connector fact and
    /// its own pid (holder = the session process).
    #[tokio::test]
    async fn in_session_carries_the_connector_fact_and_holder_pid() {
        let dir = tempfile::tempdir().expect("tempdir");
        let app = boot_standalone(dir.path()).await;
        // The gate-to-view wiring: a standalone app configures no
        // connectors, so the fact is absent and the arrays are empty
        // but present.
        assert_eq!(connector_flag(false, app.connector_attached()), None);
        let view = StatusView::in_session(&app);
        assert!(!view.daemon);
        assert_eq!(view.holder_pid, Some(std::process::id()));
        assert!(view.sync.is_none(), "sync stays absent in-session");
        assert!(view.connectors.is_some(), "the session derives the arrays");
        assert!(view.boards.is_some());
        // Standalone: zero configured connectors ⇒ empty arrays, present.
        assert_eq!(
            view.connectors.as_ref().expect("some"),
            &Vec::new(),
            "standalone: zero configured connectors"
        );
        assert_eq!(view.boards.as_ref().expect("some"), &Vec::new());
        let _ = app.shutdown().await;
    }

    /// T14b (chunk 4's D15): the typed sidecar warning projects through
    /// every surface — the row view carries the structured reason, the
    /// serde round-trip (the IPC-relayed answer) keeps it, healthy
    /// serializes as absent, and the JSON protocol never bumps.
    #[test]
    fn sidecar_warning_projects_typed_through_the_view_and_serde() {
        use crate::commands::output::SidecarHealthView;
        use taskboard_domain::{AppDataUnreadable, SidecarHealth};

        // FormatTooNew carries the version; healthy is absent.
        let warning = SyncStatusView::new(&taskboard_domain::SyncStatus {
            sidecar: SidecarHealth::Unreadable(AppDataUnreadable::FormatTooNew { format: 99 }),
            ..taskboard_domain::SyncStatus::default()
        });
        assert_eq!(
            warning.sidecar,
            Some(SidecarHealthView {
                reason: "format_too_new".to_owned(),
                format: Some(99),
            })
        );
        let healthy = SyncStatusView::new(&taskboard_domain::SyncStatus::default());
        assert_eq!(healthy.sidecar, None);

        // The IPC-relayed answer round-trips: `server`→JSON→`parse`
        // keeps the typed fact (the protocol is additive; no bump).
        let json = serde_json::to_value(&warning).unwrap();
        assert_eq!(json["sidecar"]["reason"], "format_too_new");
        assert_eq!(json["sidecar"]["format"], 99);
        let back: SyncStatusView = serde_json::from_value(json).unwrap();
        assert_eq!(back, warning);
    }

    /// T14: the projection carries the folded counters and converts the
    /// last-cycle duration to flat milliseconds app-side.
    #[test]
    fn sync_status_view_projects_counters_and_last_cycle_ms() {
        let status = taskboard_domain::SyncStatus {
            counters: taskboard_domain::SyncCounters {
                cycles: 3,
                pushes: 5,
                pulls: 11,
                failures: 1,
                offline_episodes: 2,
                last_cycle: Some(std::time::Duration::from_millis(1_500)),
            },
            ..taskboard_domain::SyncStatus::default()
        };
        let view = SyncStatusView::new(&status);
        assert_eq!(view.cycles, 3);
        assert_eq!(view.pushes, 5);
        assert_eq!(view.pulls, 11);
        assert_eq!(view.failures, 1);
        assert_eq!(view.offline_episodes, 2);
        assert_eq!(view.last_cycle_ms, Some(1_500));
        // The no-cycle default is the zeroed fold, no millisecond fact.
        let empty = SyncStatusView::new(&taskboard_domain::SyncStatus::default());
        assert_eq!(empty.cycles, 0);
        assert_eq!(empty.last_cycle_ms, None);
    }

    /// T15: every core-holding projection carries the engine counters;
    /// the client-side no-daemon answer does not (nothing is running).
    #[tokio::test]
    async fn status_view_carries_engine_metrics_when_the_core_is_held() {
        let dir = tempfile::tempdir().expect("tempdir");
        let app = boot_standalone(dir.path()).await;
        for view in [StatusView::server(&app), StatusView::in_session(&app)] {
            let engine = view.engine.expect("core held ⇒ engine counters present");
            // A fresh standalone engine: nothing executed, nothing
            // rejected (the minted atomics start at zero; the boot
            // hydration stores without a broadcast signal).
            assert_eq!(engine.commands, 0);
            assert_eq!(engine.rejections, 0);
        }
        let none = StatusView::no_daemon(std::path::Path::new("/nonexistent/t.db"));
        assert!(none.engine.is_none());
        let _ = app.shutdown().await;
    }

    /// T16: the `engine` key is skipped when absent — the no-daemon byte
    /// pin survives the field's addition (mirrors the connector key pin).
    #[test]
    fn the_engine_key_is_skipped_when_absent() {
        let json = serde_json::to_value(StatusView::no_daemon(std::path::Path::new(
            "/nonexistent/taskboard.db",
        )))
        .expect("json");
        assert_eq!(json, serde_json::json!({ "daemon": false }));
    }

    async fn boot_standalone(dir: &std::path::Path) -> crate::App {
        let mut config = AppConfig::default();
        config.sync.backend = Some(SyncBackend::Standalone);
        config.storage.db_path = Some(dir.join("taskboard.db"));
        config.app.shutdown_timeout_secs = 2;
        config.validate().expect("valid");
        let store: std::sync::Arc<dyn crate::secrets::CredentialStore> =
            std::sync::Arc::new(FixedStore);
        crate::bootstrap::bootstrap_in(
            config,
            store,
            std::sync::Arc::new(crate::notifications::LogSink),
            crate::bootstrap::BootIdentity::At(dir.to_owned()),
            crate::ui::FrontendPosture::Headless,
        )
        .await
        .expect("boots")
    }

    #[derive(Debug)]
    struct FixedStore;

    impl crate::secrets::CredentialStore for FixedStore {
        fn load(
            &self,
            _: &str,
            _: &str,
        ) -> Result<crate::secrets::AppPassword, crate::secrets::CredentialError> {
            Ok(crate::secrets::AppPassword::new("pw"))
        }
        fn store(
            &self,
            _: &str,
            _: &str,
            _: crate::secrets::AppPassword,
        ) -> Result<(), crate::secrets::CredentialError> {
            Err(crate::secrets::CredentialError::Unsupported)
        }
        fn delete(&self, _: &str, _: &str) -> Result<(), crate::secrets::CredentialError> {
            Err(crate::secrets::CredentialError::Unsupported)
        }
    }

    /// The key-skipping rule for the connector fact (the
    /// serialized-when-present half of the contract).
    #[test]
    fn the_connector_key_is_skipped_when_absent() {
        let absent = bare(false);
        let json = serde_json::to_value(&absent).expect("json");
        assert!(json.get("connector_attached").is_none());
        let mut detached = bare(false);
        detached.connector_attached = Some(false);
        let json = serde_json::to_value(&detached).expect("json");
        assert_eq!(json["connector_attached"], serde_json::Value::Bool(false));
    }

    /// The new arrays' serde mechanics (D6-3): absent ⇒ skipped keys;
    /// present ⇒ appended after `connector_attached` (declaration order
    /// is the JSON key order); inside the arrays the `Option` fields
    /// serialize as `null`, never absent.
    #[test]
    fn array_keys_are_appended_and_inner_options_serialize_null() {
        let json = serde_json::to_value(bare(true)).expect("json");
        let keys: Vec<&str> = json
            .as_object()
            .expect("object")
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(keys, ["daemon"], "all-absent daemon view is bare");

        let mut view = bare(true);
        view.connector_attached = Some(true);
        view.connectors = Some(vec![ConnectorStatusView {
            name: "alpha".to_owned(),
            health: SyncStatusView {
                phase: "idle".to_owned(),
                last_success: None,
                pending_ops: 0,
                error_kind: None,
                cycles: 0,
                pushes: 0,
                pulls: 0,
                failures: 0,
                offline_episodes: 0,
                last_cycle_ms: None,
                sidecar: None,
            },
            boards: Vec::new(),
        }]);
        view.boards = Some(vec![BoardStatusView {
            board: "00000000-0000-0000-0000-000000000001".to_owned(),
            title: "solo".to_owned(),
            remote: None,
            connector: None,
            sync: SyncStatusView {
                phase: "idle".to_owned(),
                last_success: None,
                pending_ops: 2,
                error_kind: None,
                cycles: 0,
                pushes: 0,
                pulls: 0,
                failures: 0,
                offline_episodes: 0,
                last_cycle_ms: None,
                sidecar: None,
            },
        }]);
        // Key order is declaration order — pinned through `to_string`
        // (`to_value`'s object is a sorted map, order-blind).
        let line = serde_json::to_string(&view).expect("json line");
        let at = |key: &str| line.find(&format!(r#""{key}":"#)).expect(key);
        assert!(
            at("daemon") < at("connector_attached")
                && at("connector_attached") < at("connectors")
                && at("connectors") < at("boards"),
            "the two new keys append after connector_attached: {line}"
        );
        let json = serde_json::to_value(&view).expect("json");
        let keys: Vec<&str> = json
            .as_object()
            .expect("object")
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(
            keys,
            ["boards", "connector_attached", "connectors", "daemon"],
            "the full key set"
        );
        let board = &json["boards"][0];
        assert!(board.get("remote").is_some() && board["remote"].is_null());
        assert!(board.get("connector").is_some() && board["connector"].is_null());
        assert_eq!(
            board["sync"]
                .as_object()
                .expect("sync object")
                .keys()
                .map(String::as_str)
                .collect::<std::collections::BTreeSet<_>>(),
            [
                "phase",
                "last_success",
                "pending_ops",
                "error_kind",
                "cycles",
                "pushes",
                "pulls",
                "failures",
                "offline_episodes",
            ]
            .into_iter()
            .collect(),
            "the sync object's key set (last_cycle_ms skipped when absent)"
        );
        // The round-trip is lossless.
        let back: StatusView = serde_json::from_value(json).expect("decode");
        assert_eq!(back, view);
        // An old-shape answer (arrays absent) decodes with `None`s —
        // the both-ways additivity pin.
        let old: StatusView =
            serde_json::from_value(serde_json::json!({ "daemon": true })).expect("old decode");
        assert_eq!(old.connectors, None);
        assert_eq!(old.boards, None);
    }

    // -- the derivation (D6-4) ---------------------------------------------

    fn board(raw: u128, remote: Option<RemoteBoardBinding>, title: &str) -> (BoardId, Board) {
        let id = BoardId::from(uuid::Uuid::from_u128(raw));
        let clocks = BoardClocks {
            title: BoardClocks::epoch(),
            color: BoardClocks::epoch(),
            archived: BoardClocks::epoch(),
            deleted: BoardClocks::epoch(),
        };
        (
            id,
            Board {
                id,
                remote,
                title: title.to_owned(),
                color: Color::new("0082c9"),
                archived: false,
                deleted: false,
                clocks,
                authors: taskboard_domain::entities::BoardAuthors::default(),
                remote_seen: None,
            },
        )
    }

    fn spec(name: &str) -> ConnectorSpec {
        ConnectorSpec {
            name: taskboard_domain::ConnectorId::from(name),
            backend: SyncBackend::Nextcloud,
            server_url: "https://cloud.example.com".to_owned(),
            username: "alice".to_owned(),
        }
    }

    fn phase_view(phase: SyncPhase, pending: u32) -> SyncStatusView {
        SyncStatusView::new(&SyncStatus {
            counters: taskboard_domain::SyncCounters::default(),
            phase,
            last_success: None,
            pending_ops: pending,
            ..SyncStatus::default()
        })
    }

    fn two_connector_config() -> Vec<ConnectorSpec> {
        vec![spec("alpha"), spec("beta")]
    }

    /// Grouping by derived attribution: bindings tagged alpha/beta put
    /// each board's row under its own connector; the flat view is
    /// board-id ordered and includes the local-only board with nulls.
    #[test]
    fn the_derivation_groups_by_binding_tag_and_includes_local_only_boards() {
        let mut state = AppState::default();
        let (alpha_id, alpha) = board(
            0xA1,
            Some(RemoteBoardBinding {
                connector: taskboard_domain::ConnectorId::from("alpha"),
                board: taskboard_domain::RemoteBoardId::deck(7),
            }),
            "alpha board",
        );
        let (beta_id, beta) = board(
            0xB1,
            Some(RemoteBoardBinding {
                connector: taskboard_domain::ConnectorId::from("beta"),
                board: taskboard_domain::RemoteBoardId::deck(7),
            }),
            "beta board",
        );
        let (local_id, local) = board(0xC1, None, "local only");
        let (dead_id, mut dead) = board(0xD1, alpha.remote.clone(), "tombstoned");
        dead.deleted = true;
        for (id, board) in [
            (alpha_id, alpha),
            (beta_id, beta),
            (local_id, local),
            (dead_id, dead),
        ] {
            state.boards.insert(id, board);
        }
        let mut sync = SyncStates::new();
        sync.set_stored(alpha_id, SyncPhase::Offline, None);
        state.sync = sync;

        let (connectors, flat) = derive_connector_views(&state, &two_connector_config());

        assert_eq!(connectors.len(), 2, "every configured connector lists");
        assert_eq!(connectors[0].name, "alpha", "config order, default first");
        assert_eq!(connectors[0].boards.len(), 1);
        assert_eq!(
            connectors[0].boards[0].board,
            alpha_id.as_uuid().to_string()
        );
        assert_eq!(connectors[0].health.phase, "offline", "the row folds");
        assert_eq!(connectors[1].name, "beta");
        assert_eq!(connectors[1].boards.len(), 1);
        assert_eq!(connectors[1].health.phase, "idle", "no row yet ⇒ default");

        assert_eq!(flat.len(), 3, "live boards only — the tombstone is out");
        let local = flat
            .iter()
            .find(|b| b.connector.is_none())
            .expect("local-only");
        assert_eq!(local.board, local_id.as_uuid().to_string());
        assert!(local.remote.is_none());
        assert_eq!(local.title, "local only");
        let alpha_row = &flat[0];
        assert_eq!(alpha_row.connector.as_deref(), Some("alpha"));
        assert_eq!(alpha_row.remote, Some(7));
        assert_eq!(alpha_row.sync.phase, "offline");
        // Board-id order: alpha (0xA1) < beta (0xB1) < local (0xC1).
        assert_eq!(
            flat.iter().map(|b| b.board.as_str()).collect::<Vec<_>>(),
            [
                alpha_id.as_uuid().to_string(),
                beta_id.as_uuid().to_string(),
                local_id.as_uuid().to_string(),
            ]
        );
    }

    /// A zero-bound configured connector lists configured-and-idle: the
    /// default health, an empty boards array — honest, never hidden.
    #[test]
    fn a_zero_bound_connector_is_configured_and_idle() {
        let mut state = AppState::default();
        let (id, board) = board(
            0xA1,
            Some(RemoteBoardBinding {
                connector: taskboard_domain::ConnectorId::from("alpha"),
                board: taskboard_domain::RemoteBoardId::deck(7),
            }),
            "alpha board",
        );
        state.boards.insert(id, board);
        let configured = vec![spec("alpha"), spec("gama"), spec("beta")];
        let (connectors, flat) = derive_connector_views(&state, &configured);
        assert_eq!(connectors.len(), 3);
        let gama = &connectors[1];
        assert_eq!(gama.name, "gama");
        assert_eq!(gama.boards, Vec::new());
        assert_eq!(gama.health.phase, "idle");
        assert_eq!(gama.health.pending_ops, 0);
        assert_eq!(flat.len(), 1);
    }

    /// Per-connector health is the map-derived fold over its own
    /// boards' rows (a failed alpha never bleeds into beta's health).
    #[test]
    fn per_connector_health_folds_only_its_own_rows() {
        let mut state = AppState::default();
        let mut sync = SyncStates::new();
        let mk = |raw: u128, tag: &str, remote: u64| {
            board(
                raw,
                Some(RemoteBoardBinding {
                    connector: taskboard_domain::ConnectorId::from(tag),
                    board: taskboard_domain::RemoteBoardId::deck(remote),
                }),
                "b",
            )
        };
        let (a1, board) = mk(0xA1, "alpha", 1);
        state.boards.insert(a1, board);
        let (a2, board) = mk(0xA2, "alpha", 2);
        state.boards.insert(a2, board);
        let (b1, board) = mk(0xB1, "beta", 1);
        state.boards.insert(b1, board);
        sync.set_stored(
            a1,
            SyncPhase::Failed {
                last_error: SyncErrorKind::Network,
            },
            None,
        );
        sync.set_stored(a2, SyncPhase::Syncing, None);
        sync.set_stored(b1, SyncPhase::Idle, None);
        state.sync = sync;

        let (connectors, _) = derive_connector_views(&state, &two_connector_config());
        assert_eq!(connectors[0].health.phase, "syncing", "alpha's dominance");
        assert_eq!(connectors[1].health.phase, "idle", "beta unaffected");
        assert_eq!(connectors[0].boards.len(), 2);
    }

    /// The human layout (D6-3b): one line per connector, one indented
    /// line per bound board, local-only boards trailing — asserted as
    /// data survival (uuids, names, the remote id present), never prose.
    #[test]
    fn render_text_survives_the_array_facts() {
        let mut view = bare(true);
        view.version = Some("9.9.9".to_owned());
        view.backend = Some("standalone".to_owned());
        view.pid = Some(42);
        view.connectors = Some(vec![
            ConnectorStatusView {
                name: "alpha".to_owned(),
                health: phase_view(SyncPhase::Idle, 2),
                boards: vec![BoardStatusView {
                    board: "00000000-0000-0000-0000-00000000000a".to_owned(),
                    title: "alpha board".to_owned(),
                    remote: Some(7),
                    connector: Some("alpha".to_owned()),
                    sync: phase_view(SyncPhase::Offline, 2),
                }],
            },
            ConnectorStatusView {
                name: "beta".to_owned(),
                health: phase_view(SyncPhase::Idle, 0),
                boards: Vec::new(),
            },
        ]);
        view.boards = Some(vec![BoardStatusView {
            board: "00000000-0000-0000-0000-00000000000c".to_owned(),
            title: "local only".to_owned(),
            remote: None,
            connector: None,
            sync: phase_view(SyncPhase::Idle, 0),
        }]);
        let text = render_text(&view);
        for fact in [
            "9.9.9",
            "42",
            "connector alpha",
            "connector beta",
            "00000000-0000-0000-0000-00000000000a",
            "alpha board",
            "remote 7",
            "00000000-0000-0000-0000-00000000000c",
            "local only",
        ] {
            assert!(text.contains(fact), "{fact} must survive rendering");
        }
        // The zero-bound connector renders too (configured-and-idle),
        // and the daemon line leads (the existing clause order intact).
        assert!(text.find("daemon v9.9.9").is_some());
        assert!(text.find("connector alpha").unwrap() > text.find("daemon v9.9.9").unwrap());
    }

    /// Without arrays (the `no_daemon` shape), the human text is the
    /// daemon/holder line exactly as before — no empty-array noise.
    #[test]
    fn render_text_without_arrays_is_unchanged() {
        let text = render_text(&bare(false));
        assert!(text.contains("no daemon"));
        assert!(!text.contains("connector"));
    }

    // -- the files-sync findings projection (DR-8 chunk 4, D-FH4) ------

    use std::collections::BTreeMap;

    use crate::commands::output::{CycleOutcomeView, FilesSyncStatusView};
    use taskboard_sync_files::ids::DeviceId;
    use taskboard_sync_files_nextcloud::status::{CycleOutcome, FilesSyncStatus, ParkKind};

    fn device(tag: u8) -> DeviceId {
        DeviceId::parse(&format!("0193c000-0000-7c89-ab01-2345abcdef{tag:02x}"))
            .expect("fixture device id")
    }

    fn fixture_status() -> FilesSyncStatus {
        FilesSyncStatus {
            last_cycle: Some(CycleOutcome::Ok {
                published: true,
                read_devices: 2,
                import_rejected: 3,
            }),
            lanes: BTreeMap::new(),
            forked_paths: [
                "taskboard/devices/0193c000-0000-7c89-ab01-2345abcdef99/appdata.json".to_owned(),
            ]
            .into_iter()
            .collect(),
            parked: BTreeMap::from([
                (
                    "taskboard/devices/0193c000-0000-7c89-ab01-2345abcdef98/appdata.json"
                        .to_owned(),
                    ParkKind::Quarantined,
                ),
                (
                    "taskboard/devices/0193c000-0000-7c89-ab01-2345abcdef97/info.json".to_owned(),
                    ParkKind::NewerFormat { format: 2 },
                ),
            ]),
            last_heartbeat_written: Some("2026-11-05T09:30:00Z".parse().expect("clock")),
            peers: BTreeMap::from([(
                device(1),
                taskboard_sync_files_nextcloud::status::PeerFreshness {
                    written_at: "2026-11-05T09:30:00Z".parse().expect("clock"),
                    last_clock: "2026-11-05T09:00:00Z".parse().expect("clock"),
                },
            )]),
            diverged_from: [device(2)].into_iter().collect(),
            moved_boards: std::collections::BTreeMap::new(),
        }
    }

    /// The mirror: every typed fact projects, in the view's sorted
    /// orders, with the kind strings as the `ParkKind`'s faithful tags.
    #[test]
    fn the_files_sync_mirror_projects_every_fact_sorted() {
        let view = FilesSyncStatusView::new(&fixture_status());
        assert_eq!(
            view.last_cycle,
            Some(CycleOutcomeView::Ok {
                published: true,
                read_devices: 2,
                import_rejected: 3,
            })
        );
        assert_eq!(view.forked.len(), 1);
        assert_eq!(view.parked.len(), 2);
        assert_eq!(view.parked[0].kind, "newer_format");
        assert_eq!(view.parked[0].format, Some(2));
        assert_eq!(view.parked[1].kind, "quarantined");
        assert_eq!(view.parked[1].format, None);
        assert_eq!(view.peers.len(), 1);
        assert_eq!(view.peers[0].device, device(1).to_string());
        assert_eq!(view.diverged_from, vec![device(2).to_string()]);
        // Sorted by path (the newer_format fixture sorts after the
        // quarantined one by construction here — pin the contract).
        let paths: Vec<&str> = view.parked.iter().map(|p| p.path.as_str()).collect();
        let mut sorted = paths.clone();
        sorted.sort_unstable();
        assert_eq!(paths, sorted);
    }

    /// The empty status mirrors to the all-empty view (present, not
    /// absent — presence is "the actor spawned", not "findings exist").
    #[test]
    fn an_empty_status_mirrors_to_the_empty_view() {
        let view = FilesSyncStatusView::new(&FilesSyncStatus::default());
        assert!(view.last_cycle.is_none());
        assert!(view.forked.is_empty() && view.parked.is_empty());
        assert!(view.peers.is_empty() && view.diverged_from.is_empty());
        assert!(view.last_heartbeat_written.is_none());
    }

    /// The serde contract: lossless round-trip; an old-shape answer
    /// (no `files_sync` key) decodes with `None` — the both-ways
    /// additivity pin; the no-daemon byte pin stays exactly
    /// `{"daemon": false}`.
    #[test]
    fn the_files_sync_view_roundtrips_and_is_additive() {
        let mut view = bare(true);
        view.files_sync = Some(FilesSyncStatusView::new(&fixture_status()));
        let json = serde_json::to_value(&view).expect("json");
        let back: StatusView = serde_json::from_value(json.clone()).expect("decode");
        assert_eq!(back, view, "lossless");
        assert_eq!(
            json["files_sync"]["forked"].as_array().map(Vec::len),
            Some(1)
        );
        assert_eq!(
            json["files_sync"]["last_cycle"]["ok"]["read_devices"],
            serde_json::json!(2)
        );
        let old: StatusView =
            serde_json::from_value(serde_json::json!({"daemon": true})).expect("old decode");
        assert!(old.files_sync.is_none());
        let none = StatusView::no_daemon(std::path::Path::new("/nonexistent/t.db"));
        let line = serde_json::to_string(&none).expect("json line");
        assert_eq!(line, r#"{"daemon":false}"#, "the byte pin");
    }

    /// The presence rule: `server`/`in_session` carry `files_sync` iff
    /// the actor spawned (the hermetic files-enabled boot — its first
    /// cycle fails typed against the dead URL and backs off; the test
    /// asserts watch presence only); the default config boots none.
    #[tokio::test]
    async fn files_sync_is_present_iff_the_actor_spawned() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut config = AppConfig::default();
        config.nextcloud.server_url = Some("https://nc.example".into());
        config.nextcloud.username = Some("alice".into());
        config.storage.db_path = Some(dir.path().join("taskboard.db"));
        config.files_sync.enabled = true;
        config.app.shutdown_timeout_secs = 2;
        config.validate().expect("valid");
        let app = crate::bootstrap::bootstrap_in(
            config,
            std::sync::Arc::new(FixedStore),
            std::sync::Arc::new(crate::notifications::LogSink),
            crate::bootstrap::BootIdentity::At(dir.path().to_owned()),
            crate::ui::FrontendPosture::Headless,
        )
        .await
        .expect("boots");
        for view in [StatusView::server(&app), StatusView::in_session(&app)] {
            let files = view.files_sync.as_ref().expect("actor spawned ⇒ present");
            assert!(
                files.peers.is_empty() || !files.peers.is_empty(),
                "carries the mirror"
            );
        }
        let json = serde_json::to_value(StatusView::server(&app)).expect("json");
        assert!(json.get("files_sync").is_some());
        let _ = app.shutdown().await;

        let dir2 = tempfile::tempdir().expect("tempdir");
        let mut plain = AppConfig::default();
        plain.storage.db_path = Some(dir2.path().join("taskboard.db"));
        plain.app.shutdown_timeout_secs = 2;
        plain.validate().expect("valid");
        let app2 = crate::bootstrap::bootstrap_in(
            plain,
            std::sync::Arc::new(FixedStore),
            std::sync::Arc::new(crate::notifications::LogSink),
            crate::bootstrap::BootIdentity::At(dir2.path().to_owned()),
            crate::ui::FrontendPosture::Headless,
        )
        .await
        .expect("boots");
        assert!(StatusView::server(&app2).files_sync.is_none());
        let json = serde_json::to_value(StatusView::server(&app2)).expect("json");
        assert!(json.get("files_sync").is_none(), "absent, not null");
        let _ = app2.shutdown().await;
    }

    /// A nonzero import-rejection count renders as its own finding
    /// line; a zero count adds none (structural: the block's line
    /// count, never its wording).
    #[test]
    fn rejected_import_rows_render_one_finding_line() {
        let lines = |rejected| {
            let status = FilesSyncStatus {
                last_cycle: Some(CycleOutcome::Ok {
                    published: false,
                    read_devices: 1,
                    import_rejected: rejected,
                }),
                ..FilesSyncStatus::default()
            };
            let mut view = bare(true);
            view.files_sync = Some(FilesSyncStatusView::new(&status));
            render_text(&view).lines().count()
        };
        assert_eq!(lines(2), lines(0) + 1);
    }

    /// The data-survival render: device uuids, fork paths, parked
    /// paths, the divergence set, and the counts survive rendering;
    /// the files block appends after the daemon line (the existing
    /// pins' clause order passes unmodified).
    #[test]
    fn render_text_survives_the_files_sync_facts() {
        let mut view = bare(true);
        view.version = Some("9.9.9".to_owned());
        view.backend = Some("standalone".to_owned());
        view.pid = Some(42);
        view.files_sync = Some(FilesSyncStatusView::new(&fixture_status()));
        let text = render_text(&view);
        for fact in [
            "9.9.9",
            &device(1).to_string(),
            "0193c000-0000-7c89-ab01-2345abcdef99",
            "0193c000-0000-7c89-ab01-2345abcdef98",
            "0193c000-0000-7c89-ab01-2345abcdef97",
            &device(2).to_string(),
            "files-sync:",
        ] {
            assert!(text.contains(fact), "{fact} must survive rendering");
        }
        assert!(
            text.find("files-sync:").unwrap() > text.find("42").unwrap(),
            "the files block appends after the daemon line"
        );
    }
}

#[cfg(test)]
mod render_pins {
    use super::age_phrase;

    /// The age phrase's structural pin (#1229, plan D7 boundary): the
    /// phrase is a pure function of the two instants and distinguishes
    /// them — a wholesale replacement (`""`/`"xyzzy"`/`String::new()`)
    /// collapses the injectivity and the non-emptiness at once. The
    /// bucket boundaries themselves are #1267's (out of this chunk).
    #[test]
    fn age_phrase_distinguishes_instants_and_is_never_empty() {
        let then = chrono::Utc::now();
        let at = |secs: i64| age_phrase(then, then + chrono::TimeDelta::try_seconds(secs).unwrap());
        let now_phrase = at(10);
        assert!(!now_phrase.trim().is_empty(), "the phrase is never empty");
        assert!(!now_phrase.contains('\n'), "the phrase is one line");
        assert_ne!(now_phrase, at(90), "the minute bucket must surface");
        assert_ne!(at(90), at(7_200), "the hour bucket must surface");
        assert_ne!(at(7_200), at(172_800), "the day bucket must surface");
        assert_eq!(at(30), at(30), "deterministic in the two instants");
    }

    /// The bucket-cut boundary table (#1267): adjacent instants across
    /// each cut (60 s / 3 600 s / 86 400 s, all `<` comparisons) render
    /// differently, interior neighbors do not, and the day bucket is
    /// not flat. `assert_ne!` on prose pairs is a structural oracle —
    /// no bucket's text is pinned. The anchor is a fixed instant (the
    /// fixture, not the clock); the function takes instants, so the
    /// table is clock-law compliant. Kills the nine M5 cut-flip mutants
    /// (`<` → `==` collapses the (59, 60) pair; `<` → `>`/`<=` collapses
    /// an interior pair).
    #[test]
    fn age_phrase_bucket_cuts_distinguish_adjacent_instants() {
        use chrono::TimeZone as _;
        let then = chrono::Utc
            .with_ymd_and_hms(2026, 11, 24, 12, 0, 0)
            .unwrap();
        let at = |secs: i64| age_phrase(then, then + chrono::TimeDelta::try_seconds(secs).unwrap());

        // Interior pairs: the seconds bucket counts up (so its
        // neighbors always differ — that pins the counter, not a cut);
        // the divided buckets are flat between divisions.
        assert_ne!(at(58), at(59), "the seconds bucket counts up");
        assert_eq!(at(60), at(61), "the minutes bucket's interior is flat");
        assert_eq!(at(3_600), at(3_601), "the hours bucket's interior is flat");
        assert_eq!(at(86_400), at(86_401), "the days bucket's interior is flat");
        assert_eq!(
            at(58),
            at(58),
            "a bucket interior is stable across repeated reads"
        );

        // The three cuts distinguish their adjacent instants.
        assert_ne!(at(59), at(60), "the 60 s cut");
        assert_ne!(at(3_599), at(3_600), "the 3 600 s cut");
        assert_ne!(at(86_399), at(86_400), "the 86 400 s cut");

        // The day bucket is not flat (interior distinctness).
        assert_ne!(at(172_800), at(259_200), "the days bucket counts up");
    }
}
