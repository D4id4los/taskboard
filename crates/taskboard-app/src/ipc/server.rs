// SPDX-License-Identifier: AGPL-3.0-only
//! The daemon-side IPC server (ADR 0012): bind the per-database socket,
//! accept connections concurrently, execute requests **serially** (the
//! same engine-fairness model the REPL loop and the sync actor get —
//! the dispatcher task is the only `&App` holder), and drain gracefully
//! on shutdown.
//!
//! Lifecycle: `spawn_server` binds (`<db>.sock`, recovering a stale
//! artifact from a crashed daemon), spawns the accept loop and the
//! dispatcher, and returns an [`IpcServerHandle`]. A `Shutdown` request
//! (or [`IpcServerHandle::request_shutdown`]) stops the accept loop;
//! [`IpcServerHandle::join`] waits for the in-flight work and hands the
//! socket artifact back for the shutdown tail to remove after the
//! instance lock releases (issue #886). One request per connection —
//! connect, frame, response frame, close (keep-alive is a protocol-v2
//! concern).

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use interprocess::local_socket::{
    ListenerOptions, Name,
    tokio::{Listener, Stream},
    traits::tokio::{Listener as _, Stream as _},
};
use tokio::sync::{mpsc, oneshot, watch};

use crate::App;
use crate::commands::{BasicSession, CommandIo, dispatch_line};
use crate::ipc::protocol::{PROTOCOL_VERSION, Request, Response};
#[cfg(unix)]
use crate::ipc::socket_sidecar;
use crate::ipc::{codec, socket_name};

/// How long a stale-socket connect probe may take before the artifact
/// is declared dead (local sockets answer or refuse instantly; the
/// budget only guards pathological filesystems).
const STALE_PROBE_BUDGET: Duration = Duration::from_millis(200);

/// One accepted request on its way to the serial dispatcher, with the
/// one-shot channel the answer travels back through.
struct InboundRequest {
    req: Request,
    reply: oneshot::Sender<Response>,
}

/// Bind failure classes (typed; surfaced by the daemon lifecycle).
#[derive(Debug, thiserror::Error)]
pub enum IpcBindError {
    /// The socket could not be created (and stale recovery did not
    /// apply or did not help).
    #[error("ipc socket could not be created")]
    Create(#[source] std::io::Error),
    /// Another live server already answers on this name. Impossible
    /// while the lock discipline holds (we hold the instance lock);
    /// surfaced loudly rather than looped on.
    #[error("another server already answers on the ipc socket")]
    AddrInUse,
}

/// The typed result of a graceful server drain: whether the budget was
/// hit (the drain aborted — the degraded-drain exit fact) and the
/// socket artifact *not yet removed* (unix; `None` on Windows).
///
/// The artifact deliberately outlives the drain: `daemon:false` becomes
/// client-visible only when the artifact disappears, so the removal
/// must follow the instance-lock release (issue #886 — artifact absent
/// ⇒ lock free ⇒ in-process fallback boot is safe). The caller (the
/// shutdown tail in `main.rs`) removes it via
/// [`crate::ipc::remove_socket_artifact`] after the owned shutdown has
/// consumed the `App` — and with it the lock.
#[derive(Debug)]
pub struct JoinOutcome {
    /// The drain aborted at its budget (in-flight connections were
    /// dropped) — the degraded-drain fact the exit decision aggregates
    /// (design D-6: a drain that dropped in-flight work is not clean).
    pub budget_hit: bool,
    /// The unix socket artifact to remove once the instance lock is
    /// released; `None` on Windows (namespaced names have no
    /// filesystem artifact) or when the server never had a sidecar.
    pub socket_artifact: Option<PathBuf>,
}

/// Handle over the running IPC server: the graceful-shutdown control
/// surface of the daemon lifecycle.
pub struct IpcServerHandle {
    stop: watch::Sender<bool>,
    stop_rx: watch::Receiver<bool>,
    accept: tokio::task::JoinHandle<()>,
    dispatcher: tokio::task::JoinHandle<()>,
    /// The unix sidecar artifact handed back by [`Self::join`] for the
    /// shutdown tail to remove; `None` on Windows (namespaced names
    /// have no filesystem artifact).
    sidecar: Option<PathBuf>,
}

impl IpcServerHandle {
    /// Requests the graceful drain (stop accepting, finish in-flight).
    /// Idempotent; also fired by a `Shutdown` request.
    pub fn request_shutdown(&self) {
        let _ = self.stop.send(true);
    }

    /// Resolves once a shutdown was requested (remotely via a
    /// `Shutdown` request, or locally via [`Self::request_shutdown`]).
    pub async fn stopped(&self) {
        Self::stopped_from(self.stop_rx.clone()).await;
    }

    /// The stop notification's receiver half: spawned watcher tasks
    /// own their wait without owning the handle (whose [`Self::join`]
    /// half is consumed by the shutdown tail) — the kiosk appliance's
    /// exit watcher (ADR 0016).
    #[must_use]
    pub fn stopped_receiver(&self) -> watch::Receiver<bool> {
        self.stop_rx.clone()
    }

    /// Resolves once a shutdown was requested — the owned-receiver
    /// form of [`Self::stopped`].
    pub async fn stopped_from(mut rx: watch::Receiver<bool>) {
        while !*rx.borrow_and_update() {
            if rx.changed().await.is_err() {
                return;
            }
        }
    }

    /// Drains: stops accepting, waits for every accepted connection to
    /// be answered and for the dispatcher to go idle, then removes the
    /// socket artifact (unix).
    ///
    /// `drain_budget` bounds the wait. Past it the drain is declared
    /// over — the accept loop and dispatcher are *aborted* (in-flight
    /// connections are dropped; typically one wedged peer) so this
    /// future always completes and the caller's `Arc<App>` refcount is
    /// released either way. The daemon's shutdown must never depend on
    /// a peer's behavior.
    ///
    /// Returns the typed [`JoinOutcome`] — the budget-hit fact the
    /// degraded-drain exit decision aggregates (design D-6: a drain
    /// that dropped in-flight work is not clean) plus the socket
    /// artifact for the caller to remove *after* the instance lock
    /// releases (issue #886; see the struct docs).
    ///
    /// # Panics
    ///
    /// Never on the happy path; an internal task panicking (a bug)
    /// surfaces here as a join error, logged and swallowed — the
    /// daemon's own shutdown must proceed regardless.
    #[must_use = "the drain outcome is the degraded-drain fact and the #886 artifact handoff"]
    pub async fn join(self, drain_budget: Duration) -> JoinOutcome {
        // Stop accepting (idempotent — a `Shutdown` request may have
        // fired already); then drain what was accepted.
        self.request_shutdown();
        let mut accept = self.accept;
        let mut dispatcher = self.dispatcher;
        let drain = async {
            // By reference: the handles must survive the timeout so the
            // abort path below can still reach them.
            let _ = (&mut accept).await;
            let _ = (&mut dispatcher).await;
        };
        let budget_hit = tokio::time::timeout(drain_budget, drain).await.is_err();
        if budget_hit {
            tracing::warn!("ipc drain did not finish in time; dropping in-flight connections");
            accept.abort();
            dispatcher.abort();
            // Mutation-equivalence note (issue #917; C7 mutants report
            // §2 cluster D): both handles are `abort()`ed above, so the
            // `is_finished` guards below only decide *whether an
            // already-completed handle is re-polled* — an inverted or
            // skipped guard either polls a completed handle (a join
            // error, swallowed) or skips reaping an already-cancelled
            // task. No observable state differs, which is why the
            // guard is mutation-surviving by construction: any test
            // that kills it would have to assert an internal completion
            // order the guard does not expose (racy instrumentation).
            // The reaping is a courtesy poll, never behavior.
            // Await only the handles the timed-out drain did *not*
            // consume: a JoinHandle polled past its completion panics.
            if !accept.is_finished() {
                let _ = accept.await;
            }
            if !dispatcher.is_finished() {
                let _ = dispatcher.await;
            }
        }
        // No removal here (issue #886): the artifact is the
        // client-visible `daemon:false` signal, and removing it before
        // the instance lock releases exposes a `daemon:false`-but-
        // locked window a fallback verb would boot into. `join` hands
        // it back; the shutdown tail removes it after
        // `shutdown_from_arc` consumed the lock.
        JoinOutcome {
            budget_hit,
            socket_artifact: self.sidecar.clone(),
        }
    }
}

/// Binds the per-database socket and spawns the accept loop + dispatcher.
///
/// # Errors
///
/// [`IpcBindError`] — typed, see the variant docs.
pub async fn spawn_server(
    app: Arc<App>,
    session: Arc<BasicSession>,
    db_path: &std::path::Path,
) -> Result<IpcServerHandle, IpcBindError> {
    let name = socket_name(db_path).map_err(IpcBindError::Create)?;
    #[cfg(unix)]
    let sidecar: Option<PathBuf> = Some(socket_sidecar(db_path));
    #[cfg(not(unix))]
    let sidecar: Option<PathBuf> = None;

    let listener = bind_with_recovery(name, sidecar.as_deref()).await?;

    let (in_tx, mut in_rx) = mpsc::channel::<InboundRequest>(64);
    let (stop, stop_rx) = watch::channel(false);

    // The dispatcher is the only `&App` holder: one in-flight request,
    // engine-fairness by construction (ADR 0012 §2.8). A `Shutdown`
    // never reaches it — the accept path's control lane (the ADR 0012
    // amendment) answers it earlier, so a wedged in-flight verb cannot
    // starve `daemon stop` (F12): the queue stays one-in-flight fair
    // for everything else.
    let dispatcher_app = app;
    let dispatcher = tokio::spawn(async move {
        while let Some(inbound) = in_rx.recv().await {
            let response = handle(dispatcher_app.as_ref(), session.as_ref(), inbound.req).await;
            let _ = inbound.reply.send(response);
        }
    });

    let accept = tokio::spawn(accept_loop(listener, in_tx, stop.clone()));
    tracing::info!("ipc server accepting requests");

    Ok(IpcServerHandle {
        stop,
        stop_rx,
        accept,
        dispatcher,
        sidecar,
    })
}

/// Binds the listener, recovering a stale socket artifact (a crashed
/// daemon's `<db>.sock`) exactly once: on bind failure, probe the name
/// — nobody answers ⇒ remove the file and rebind; somebody answers ⇒ a
/// live server owns the name (impossible while we hold the instance
/// lock) and that is surfaced as [`IpcBindError::AddrInUse`], never
/// looped on.
async fn bind_with_recovery(
    name: Name<'static>,
    sidecar: Option<&std::path::Path>,
) -> Result<Listener, IpcBindError> {
    match ListenerOptions::new().name(name.clone()).create_tokio() {
        Ok(listener) => {
            // The artifact's lifetime is ours (issue #886): the
            // interprocess reclaim guard would unlink the socket the
            // moment the listener drops — at the end of the drain,
            // *before* the instance lock releases — making
            // `daemon:false` client-visible while a fallback verb
            // would still collide with the live lock holder. Disarm
            // it; the shutdown tail removes the artifact explicitly
            // after the lock release (and a crashed daemon's leftover
            // is healed by the stale recovery below on the next boot).
            let mut listener = listener;
            listener.do_not_reclaim_name_on_drop();
            harden(sidecar);
            Ok(listener)
        }
        Err(first) => {
            tracing::debug!(?first, "ipc bind failed; probing for a stale artifact");
            let probe = tokio::time::timeout(STALE_PROBE_BUDGET, Stream::connect(name.clone()))
                .await
                .ok();
            if matches!(probe, Some(Ok(_))) {
                // A live server owns the name: give up loudly.
                return Err(IpcBindError::AddrInUse);
            }
            // Nobody answered (or the probe failed): stale artifact —
            // remove and rebind once. A failed removal keeps the first
            // bind error as the typed cause.
            if let Some(sidecar) = sidecar {
                match tokio::fs::remove_file(sidecar).await {
                    Ok(()) => {
                        tracing::warn!(socket = %sidecar.display(), "stale ipc socket removed");
                    }
                    Err(_) => return Err(IpcBindError::Create(first)),
                }
            }
            match ListenerOptions::new().name(name).create_tokio() {
                Ok(listener) => {
                    let mut listener = listener;
                    listener.do_not_reclaim_name_on_drop();
                    harden(sidecar);
                    Ok(listener)
                }
                Err(second) => {
                    tracing::warn!(?second, "ipc bind failed after stale recovery");
                    Err(IpcBindError::Create(second))
                }
            }
        }
    }
}

/// Owner-only permissions on the unix socket artifact (the whole v1
/// auth story: OS object permissions, exactly as trusted as the
/// `taskboard.toml` + db + lock files beside it). Best-effort: a
/// chmod failure is logged, not fatal (the pre-chmod window is
/// documented in ADR 0012).
#[cfg(unix)]
fn harden(sidecar: Option<&std::path::Path>) {
    use std::os::unix::fs::PermissionsExt as _;
    if let Some(sidecar) = sidecar {
        let outcome = std::fs::set_permissions(sidecar, std::fs::Permissions::from_mode(0o600));
        if let Err(err) = outcome {
            tracing::warn!(?err, "could not harden the ipc socket permissions");
        }
    }
}

/// Nothing to harden on Windows: namespaced names have no filesystem
/// artifact (the security boundary is the local machine session).
#[cfg(not(unix))]
fn harden(_sidecar: Option<&std::path::Path>) {}

/// Accept loop: accepts concurrently, reads one frame per connection,
/// forwards the request to the serial dispatcher, and writes the answer.
/// A connection task that dies (transport garbage, peer gone) only ends
/// that connection. On the stop signal: stop accepting, then drain the
/// already-accepted connections (their handles are awaited here). The
/// `JoinSet` reaps finished tasks as they are awaited, so a long-lived
/// daemon's per-connection bookkeeping does not accumulate.
async fn accept_loop(
    listener: Listener,
    in_tx: mpsc::Sender<InboundRequest>,
    stop: watch::Sender<bool>,
) {
    let mut stop_rx = stop.subscribe();
    let mut connections = tokio::task::JoinSet::new();
    loop {
        // Biased, accept first: a connection completed in the same poll
        // cycle as the stop signal is still served (the stop is noticed
        // on the next iteration), so `daemon stop` racing one client
        // cannot strand an accepted connection.
        let accepted = tokio::select! {
            biased;
            accepted = listener.accept() => accepted.ok(),
            () = wait_stopped(&mut stop_rx) => None,
        };
        match accepted {
            Some(stream) => {
                let tx = in_tx.clone();
                connections.spawn(serve_connection(stream, tx, stop.clone()));
            }
            None => break,
        }
    }
    drop(listener);
    // Drain: every accepted connection is answered (or dies) before the
    // accept task — and therefore `join` — completes.
    while connections.join_next().await.is_some() {}
}

/// Resolves when the stop flag is set (borrows the receiver so the
/// `select!` arms borrow-check).
async fn wait_stopped(stop_rx: &mut watch::Receiver<bool>) {
    while !*stop_rx.borrow_and_update() {
        if stop_rx.changed().await.is_err() {
            std::future::pending::<()>().await;
        }
    }
}

/// One connection: read the request frame, answer or hand it to the
/// dispatcher, write the response frame, close. A mismatched protocol
/// version is answered here (no engine involvement) with the typed
/// `VersionMismatch` response — and, after that gate, a `Shutdown` is
/// answered here too (the control lane, ADR 0012 amended): stop fires
/// before the ack is written (today's dispatcher ordering, preserved
/// verbatim), and nothing is enqueued — a wedged in-flight verb cannot
/// starve `daemon stop` (F12). The same bytes travel; only which task
/// answers and when changed — wire-additive, no version bump.
async fn serve_connection(
    mut stream: Stream,
    in_tx: mpsc::Sender<InboundRequest>,
    stop: watch::Sender<bool>,
) {
    let bytes = match codec::read_frame(&mut stream, codec::MAX_REQUEST_BYTES).await {
        Ok(bytes) => bytes,
        Err(err) => {
            tracing::debug!(?err, "ipc request frame unreadable; dropping connection");
            return;
        }
    };
    let req: Request = match serde_json::from_slice(&bytes) {
        Ok(req) => req,
        Err(err) => {
            tracing::debug!(?err, "ipc request undecodable; dropping connection");
            return;
        }
    };
    if request_version(&req) != PROTOCOL_VERSION {
        let mismatch = Response::VersionMismatch {
            server_v: PROTOCOL_VERSION,
        };
        let answer = serde_json::to_vec(&mismatch).expect("response serialization is total");
        let _ = codec::write_frame(&mut stream, &answer, codec::MAX_RESPONSE_BYTES).await;
        return;
    }
    if matches!(req, Request::Shutdown { .. }) {
        // The control lane: answered here, never enqueued. Stop fires
        // before the ack — the drain begins while the ack travels.
        let _ = stop.send(true);
        let ack = serde_json::to_vec(&Response::Shutdown {
            v: PROTOCOL_VERSION,
        })
        .expect("response serialization is total");
        let _ = codec::write_frame(&mut stream, &ack, codec::MAX_RESPONSE_BYTES).await;
        return;
    }
    let (reply_tx, reply_rx) = oneshot::channel();
    if in_tx
        .send(InboundRequest {
            req,
            reply: reply_tx,
        })
        .await
        .is_err()
    {
        return; // server is shutting down
    }
    let Ok(response) = reply_rx.await else {
        return; // dispatcher gone
    };
    let answer = serde_json::to_vec(&response).expect("response serialization is total");
    if let Err(err) = codec::write_frame(&mut stream, &answer, codec::MAX_RESPONSE_BYTES).await {
        tracing::debug!(?err, "ipc response frame failed; dropping connection");
    }
}

/// The request's protocol version (every versioned variant carries one).
fn request_version(req: &Request) -> u32 {
    match req {
        Request::Exec { v, .. }
        | Request::Status { v }
        | Request::Shutdown { v }
        | Request::DetachConnector { v, .. }
        | Request::AttachConnector { v, .. } => *v,
    }
}

/// The serial execution of one request against the booted core.
#[allow(clippy::too_many_lines)] // one arm per request kind, kept flat
async fn handle(app: &App, session: &BasicSession, req: Request) -> Response {
    match req {
        Request::Exec { argv, .. } => {
            let (code, out, err) = run_argv(app, session, &argv).await;
            Response::Exec {
                v: PROTOCOL_VERSION,
                code,
                out,
                err,
            }
        }
        Request::Status { .. } => Response::Status {
            v: PROTOCOL_VERSION,
            status: crate::commands::status::StatusView::server(app),
        },
        Request::Shutdown { .. } => {
            // Unreachable from the wire since the control lane (the
            // ADR 0012 amendment) — the canary warn is what a future
            // regression (someone re-enqueueing) trips first. The arm
            // stays for match totality and answers honestly: even in
            // the regression the client never hangs (it just misses
            // the fix).
            tracing::warn!("shutdown request reached the dispatcher; the accept path owns it");
            tracing::info!("graceful shutdown requested over ipc");
            Response::Shutdown {
                v: PROTOCOL_VERSION,
            }
        }
        Request::DetachConnector {
            server_url,
            username,
            ..
        } => {
            // Identity matching (WI-H decision D3), set-aware (D5-15):
            // the daemon detaches only the connector whose credential is
            // exactly the one the client just revoked — matched against
            // the resolved connector set (the array world's entries, or
            // the legacy `[nextcloud]` synthesis; under the legacy shape
            // the comparison is byte-for-byte the old one). An empty set
            // (standalone) has no connector to drop regardless of the
            // identity.
            use crate::ipc::protocol::DetachWireOutcome;
            let specs = crate::connectors::configured_connectors(&app.config)
                .expect("connector names validated at boot — App.config is a validated AppConfig");
            let target = specs
                .iter()
                .find(|spec| spec.server_url == server_url && spec.username == username);
            let outcome = match target {
                None if specs.is_empty() => DetachWireOutcome::NoConnector,
                None => {
                    tracing::warn!(
                        requested = %server_url,
                        "detach requested for a foreign identity; refusing"
                    );
                    DetachWireOutcome::IdentityMismatch
                }
                Some(spec) => {
                    let id = spec.name.clone();
                    match app.detach_connector_named(&id).await {
                        crate::bootstrap::DetachOutcome::Detached => DetachWireOutcome::Detached,
                        crate::bootstrap::DetachOutcome::NoConnector => {
                            DetachWireOutcome::NoConnector
                        }
                        crate::bootstrap::DetachOutcome::TimedOut => DetachWireOutcome::TimedOut,
                    }
                }
            };
            Response::DetachConnector {
                v: PROTOCOL_VERSION,
                outcome,
            }
        }
        Request::AttachConnector {
            server_url,
            username,
            name,
            ..
        } => {
            // The daemon-side attach (ADR 0014 decision 7): a two-line
            // relay into the frontend-agnostic ceremony — the body
            // (re-read, resolve the target entry, identity match, store
            // load, swap-first, attach, settle) lives in
            // `connector_ceremonies`, not on the wire. `name = None`
            // targets the default connector.
            let outcome = crate::connector_ceremonies::attach_from_persisted(
                app,
                session.config_path.as_deref(),
                &session.store,
                &server_url,
                &username,
                name.as_deref(),
            )
            .await;
            Response::AttachConnector {
                v: PROTOCOL_VERSION,
                outcome,
            }
        }
    }
}

/// Scans the relayed argv for a `--config` flag: an identical config
/// file is stripped (both the `--config value` and `--config=value`
/// shapes), a different one is refused. No flag → the argv unchanged.
/// Identity is by *canonicalized* path on both sides: the daemon may
/// have been pointed at its config through a relative path (or a
/// symlink), and the client through another spelling of the same file.
fn strip_matching_config(
    argv: &[String],
    session_config_path: Option<&std::path::Path>,
) -> Result<Vec<String>, ()> {
    let session_canon = session_config_path.and_then(|path| path.canonicalize().ok());
    let mut cleaned = Vec::with_capacity(argv.len());
    let mut index = 0;
    while index < argv.len() {
        let word = &argv[index];
        let (value, consumed_next): (Option<&str>, bool) = if word == "--config" {
            (argv.get(index + 1).map(String::as_str), true)
        } else {
            (word.strip_prefix("--config="), false)
        };
        match value {
            None => cleaned.push(word.clone()),
            Some(value) => {
                let same = matches!(
                    (session_canon.as_deref(), std::path::Path::new(value).canonicalize()),
                    (Some(session_path), Ok(client_path)) if session_path == client_path
                );
                if !same {
                    return Err(());
                }
                if consumed_next {
                    index += 1;
                }
            }
        }
        index += 1;
    }
    Ok(cleaned)
}

/// Runs one argv invocation through the real parse-and-route stack into
/// injected buffers — the exact bytes the in-process dispatch would
/// have printed (ADR 0009's contract), plus the process-shaped code.
async fn run_argv(app: &App, session: &BasicSession, argv: &[String]) -> (u8, String, String) {
    // The socket is the config binding (ADR 0012 §2.10): a relayed
    // `--config` naming the config the daemon itself booted with is
    // honored (stripped — it was already consumed for routing); any
    // *other* file is the degenerate same-db-different-file case and
    // gets the usage-class refusal.
    let Ok(argv) = strip_matching_config(argv, session.config_path.as_deref()) else {
        return (
            2,
            String::new(),
            format!("{}\n", crate::repl::LineRefusal::ConfigFlag),
        );
    };
    // The config mutation verbs resolve through the relay resolver
    // (journey W-2): the daemon is the single parse authority, so the
    // same argv parses here and its set/unset arm runs against this
    // booted core.
    match crate::repl::resolve_words_with_config_relay(&argv, false) {
        crate::repl::LineAction::Execute(command, json) => {
            // `connect`/`login`/`logout` are terminal-bound ceremonies
            // (ADR 0014, lane `Local`): they elicit masked secrets on
            // the caller's terminal, which the socket is not. The
            // usage-class refusal keeps the wire behavior of the
            // parse-refusal era (code 2); the guidance text is
            // server-local UX, never asserted.
            if matches!(
                *command,
                crate::cli::Command::Connect { .. }
                    | crate::cli::Command::Login { .. }
                    | crate::cli::Command::Logout
            ) {
                return (
                    2,
                    String::new(),
                    "connect, login, and logout are terminal-bound ceremonies; run them in the \
                     CLI, not against the daemon socket\n"
                        .to_owned(),
                );
            }
            // `boards use` mutates the *session's* board selection
            // (D6-6): the daemon holds no interactive session, so the
            // wire refuses it in the same usage class — before any
            // dispatch.
            if matches!(
                *command,
                crate::cli::Command::Boards {
                    cmd: crate::cli::BoardsCmd::Use { .. }
                }
            ) {
                return (
                    2,
                    String::new(),
                    "boards use selects a board for an interactive session; the daemon holds \
                     none\n"
                        .to_owned(),
                );
            }
            let mut out = Vec::new();
            let mut err = Vec::new();
            let mut io = CommandIo {
                out: &mut out,
                err: &mut err,
                json,
            };
            let code = if let crate::cli::Command::Config { cmd } = command.as_ref() {
                // The daemon's config arm (journey W-2, #845): the
                // relayed set/unset applies live against this core's
                // engine — guard, prove-gate write, `UpdateSettings` —
                // and its typed view travels back as the Exec bytes.
                crate::commands::config::handle_daemon(
                    cmd,
                    app,
                    session.config_path.as_deref(),
                    &mut io,
                )
                .await
            } else {
                dispatch_line(session, app, *command, &mut io).await
            };
            // Buffer writers are UTF-8 by construction: lossless.
            (
                code,
                String::from_utf8_lossy(&out).into_owned(),
                String::from_utf8_lossy(&err).into_owned(),
            )
        }
        crate::repl::LineAction::Refuse(kind) => {
            // Usage-class refusal: code 2, the guidance text on `err`.
            (2, String::new(), format!("{kind}\n"))
        }
        crate::repl::LineAction::PrintClap(err) => {
            // clap's routing, replicated: help/version to `out` (code 0),
            // usage errors to `err` (code 2) — what the binary does.
            let rendered = err.render().to_string();
            if matches!(
                err.kind(),
                clap::error::ErrorKind::DisplayHelp | clap::error::ErrorKind::DisplayVersion
            ) {
                (0, format!("{rendered}\n"), String::new())
            } else {
                (2, String::new(), format!("{rendered}\n"))
            }
        }
        // `exit`/`quit` are not subcommands (unit-pinned: argv lands in
        // `PrintClap`), and empty argv cannot arrive over the wire (the
        // CLI always has words or goes to mode resolution).
        crate::repl::LineAction::Exit | crate::repl::LineAction::Reprompt => {
            tracing::debug!("unreachable argv action over ipc");
            (0, String::new(), String::new())
        }
    }
}

#[cfg(test)]
mod config_binding_tests {
    use super::strip_matching_config;

    fn argv(words: &[&str]) -> Vec<String> {
        words.iter().map(|w| (*w).to_owned()).collect()
    }

    /// The `--config` binding (ADR 0012 §2.10): the daemon's own config
    /// file is stripped in both flag shapes and across path *spellings*
    /// (a relative or `..`-laden boot path vs a different spelling on
    /// the wire — identity is by canonicalized path); any other file is
    /// refused, and a flag-less argv passes through untouched.
    #[test]
    fn the_daemons_own_config_is_stripped_across_spellings() {
        let dir = tempfile::tempdir().expect("tempdir");
        let config = dir.path().join("taskboard.toml");
        std::fs::write(&config, "[app]\n").expect("write config");
        let abs = config.to_string_lossy().into_owned();
        let roundabout = dir
            .path()
            .join("..")
            .join(dir.path().file_name().expect("dir name"))
            .join("taskboard.toml")
            .to_string_lossy()
            .into_owned();

        // Absolute flag over an absolute session path: stripped.
        let cleaned =
            strip_matching_config(&argv(&["--config", &abs, "tasks", "list"]), Some(&config))
                .expect("the same file");
        assert_eq!(cleaned, argv(&["tasks", "list"]));

        // A non-canonical spelling of the same file: stripped too (the
        // review regression — identity is not by raw string).
        let cleaned = strip_matching_config(
            &argv(&["--config", &roundabout, "tasks", "list"]),
            Some(&config),
        )
        .expect("the same file under another spelling");
        assert_eq!(cleaned, argv(&["tasks", "list"]));

        // The inline shape: stripped as well.
        let inline = format!("--config={abs}");
        let cleaned = strip_matching_config(&argv(&[&inline, "--json", "status"]), Some(&config))
            .expect("the same file");
        assert_eq!(cleaned, argv(&["--json", "status"]));

        // No flag: the argv is unchanged.
        let cleaned =
            strip_matching_config(&argv(&["tasks", "list"]), Some(&config)).expect("no flag");
        assert_eq!(cleaned, argv(&["tasks", "list"]));

        // A different file: refused — also when the session has no
        // config path at all.
        let other = dir.path().join("other.toml");
        std::fs::write(&other, "").expect("write other");
        assert!(
            strip_matching_config(
                &argv(&["--config", &other.to_string_lossy()]),
                Some(&config)
            )
            .is_err()
        );
        assert!(strip_matching_config(&argv(&["--config", &abs]), None).is_err());
    }
}

#[cfg(test)]
mod drain_tests {
    use super::{Duration, IpcServerHandle, watch};

    /// The drain budget is a hard bound: a task that never finishes
    /// (here: a dispatcher stuck forever) is aborted at the budget and
    /// `join` still completes — the daemon's own shutdown must never
    /// depend on a peer's or an in-flight request's behavior (the
    /// WI-5 review regression). T8: the aborted drain is reported as
    /// the budget-hit fact (design D-6).
    #[tokio::test]
    async fn a_wedged_drain_reports_the_budget_hit_and_still_completes() {
        let (stop, stop_rx) = watch::channel(false);
        let handle = IpcServerHandle {
            stop,
            stop_rx,
            accept: tokio::spawn(async {}),
            dispatcher: tokio::spawn(std::future::pending::<()>()),
            sidecar: None,
        };
        let outcome = tokio::time::timeout(
            Duration::from_secs(2),
            handle.join(Duration::from_millis(100)),
        )
        .await
        .expect("join completes although the dispatcher never does");
        assert!(
            outcome.budget_hit,
            "the aborted drain is the budget-hit fact"
        );
        assert_eq!(outcome.socket_artifact, None);
    }

    /// T8's completing arm: a drain inside the budget is clean —
    /// `join` answers `false` (the degraded predicate must not fire
    /// on a healthy shutdown).
    #[tokio::test]
    async fn a_drain_inside_the_budget_reports_clean() {
        let (stop, stop_rx) = watch::channel(false);
        let handle = IpcServerHandle {
            stop,
            stop_rx,
            accept: tokio::spawn(async {}),
            dispatcher: tokio::spawn(async {}),
            sidecar: None,
        };
        let outcome = handle.join(Duration::from_secs(5)).await;
        assert!(!outcome.budget_hit);
        assert_eq!(outcome.socket_artifact, None);
    }
}

#[cfg(test)]
mod control_lane_tests {
    use super::{InboundRequest, serve_connection};
    use crate::ipc::codec::{self, MAX_REQUEST_BYTES};
    use crate::ipc::protocol::{PROTOCOL_VERSION, Request, Response};
    use crate::ipc::socket_name;
    use interprocess::local_socket::tokio::Stream;
    use interprocess::local_socket::traits::tokio::Listener as _;
    use interprocess::local_socket::{ListenerOptions, traits::tokio::Stream as _};
    use tokio::sync::{mpsc, watch};

    /// A listener bound on the db's socket name and one accepted
    /// (client, server) stream pair over it.
    async fn stream_pair(db: &std::path::Path) -> (Stream, Stream) {
        let name = socket_name(db).expect("socket name");
        let listener = ListenerOptions::new()
            .name(name)
            .create_tokio()
            .expect("bind");
        let client = Stream::connect(socket_name(db).expect("socket name"))
            .await
            .expect("connect");
        let server = listener.accept().await.expect("accept");
        (client, server)
    }

    /// Writes one request frame and reads the answer frame.
    async fn exchange(client: &mut Stream, req: &Request) -> Result<Vec<u8>, codec::Error> {
        let bytes = serde_json::to_vec(req).expect("serializes");
        codec::write_frame(client, &bytes, MAX_REQUEST_BYTES).await?;
        codec::read_frame(client, codec::MAX_RESPONSE_BYTES).await
    }

    /// S1: the control lane answers `Shutdown` outside the serial
    /// dispatcher — the queue is held un-polled (the parked
    /// dispatcher; a wedged in-flight verb is exactly this state), yet
    /// the ack comes back and the stop watch fires. A second,
    /// non-Shutdown request stays queued: the lane bought `daemon
    /// stop` its answer without widening the queue's fairness (F12).
    #[cfg(unix)]
    #[tokio::test]
    async fn the_control_lane_answers_over_a_parked_queue() {
        let dir = tempfile::tempdir().expect("tempdir");
        let db = dir.path().join("lane.db");
        let (in_tx, mut in_rx) = mpsc::channel::<InboundRequest>(64);
        let (stop, stop_rx) = watch::channel(false);

        // The parked dispatcher: the queue's receiver is never polled.
        let (mut client_a, server_a) = stream_pair(&db).await;
        tokio::spawn(serve_connection(server_a, in_tx.clone(), stop.clone()));

        let req = Request::Shutdown {
            v: PROTOCOL_VERSION,
        };
        let answer = exchange(&mut client_a, &req).await.expect("exchange");
        let response: Response = serde_json::from_slice(&answer).expect("decodes");
        assert!(matches!(response, Response::Shutdown { .. }), "the ack");
        assert!(
            in_rx.try_recv().is_err(),
            "nothing was enqueued: the lane answers outside the queue"
        );
        let mut stop_rx = stop_rx;
        stop_rx
            .changed()
            .await
            .expect("the stop watch fired from the accept path");
        assert!(*stop_rx.borrow(), "stop is set");

        // The fairness note: a non-Shutdown request still goes through
        // the queue — here it is written against the *parked* queue and
        // stays unanswered (structurally: the entry is in the channel).
        let (mut client_b, server_b) = stream_pair(&db).await;
        tokio::spawn(serve_connection(server_b, in_tx, stop));
        let exec = Request::Exec {
            v: PROTOCOL_VERSION,
            argv: vec!["status".to_owned()],
        };
        let bytes = serde_json::to_vec(&exec).expect("serializes");
        codec::write_frame(&mut client_b, &bytes, MAX_REQUEST_BYTES)
            .await
            .expect("frame written");
        let inbound = in_rx.recv().await.expect("enqueued");
        assert!(
            !matches!(inbound.req, Request::Shutdown { .. }),
            "non-Shutdown requests ride the serial queue as before"
        );
        drop(inbound.reply);
    }

    /// S2: the version gate's position is unchanged — a wrong-version
    /// `Shutdown` gets `VersionMismatch` from the connection task and
    /// the stop watch does *not* fire.
    #[cfg(unix)]
    #[tokio::test]
    async fn a_wrong_version_shutdown_never_fires_the_stop() {
        let dir = tempfile::tempdir().expect("tempdir");
        let db = dir.path().join("lane-version.db");
        let (in_tx, mut in_rx) = mpsc::channel::<InboundRequest>(64);
        let (stop, mut stop_rx) = watch::channel(false);

        let (mut client, server) = stream_pair(&db).await;
        tokio::spawn(serve_connection(server, in_tx, stop));

        let req = Request::Shutdown { v: 99 };
        let answer = exchange(&mut client, &req).await.expect("exchange");
        let response: Response = serde_json::from_slice(&answer).expect("decodes");
        assert!(matches!(
            response,
            Response::VersionMismatch { server_v } if server_v == PROTOCOL_VERSION
        ));
        assert!(in_rx.try_recv().is_err(), "nothing was enqueued");
        assert!(!*stop_rx.borrow_and_update(), "stop not fired");
    }
}
#[cfg(test)]
mod reload_relay_tests {
    use super::{BasicSession, run_argv};
    use crate::test_support::{refusing_store, standalone_boot_fixture};

    /// `us2_s2_relayed_reload_reaches_the_daemon_arm` (US-2/S2, W-7):
    /// the daemon's Exec dispatch feeds the relayed `config reload`
    /// argv through the relay resolver into `handle_daemon`'s reload
    /// arm — the typed reload view travels back as the Exec payload,
    /// and the booted core converged (the third relayed config verb).
    #[tokio::test]
    async fn us2_s2_relayed_reload_reaches_the_daemon_arm() {
        // The daemon arm reads the session's env truth; a polluted
        // ambient is the re-homed hostile-oracle legs' home (#1113).
        if std::env::vars_os().any(|(key, _)| key.as_encoded_bytes().starts_with(b"TASKBOARD_")) {
            return;
        }
        let fixture = standalone_boot_fixture("reload-relay").await;
        let session = BasicSession {
            config: {
                let mut config = crate::config::AppConfig::default();
                config.storage.db_path = fixture.dir.path().join("taskboard.db").into();
                config
            },
            store: refusing_store(),
            config_path: Some(fixture.config_path.clone()),
        };
        // An external edit the daemon has not seen: the relayed reload
        // converges the core and reports `Applied` typed.
        std::fs::write(&fixture.config_path, "[reminders]\ntick_secs = 55\n")
            .expect("external edit");
        let argv: Vec<String> = ["config", "reload", "--json"]
            .iter()
            .map(|word| (*word).to_owned())
            .collect();
        let (code, out, err) = run_argv(&fixture.app, &session, &argv).await;
        assert_eq!(code, 0, "out={out} err={err}");
        let view: crate::commands::output::ConfigReloadView =
            serde_json::from_str(&out).expect("the typed view travels as JSON");
        assert_eq!(
            view.outcome,
            taskboard_domain::ConfigReloadOutcome::Applied,
            "the watcher lane's own Applied outcome, relayed"
        );
        assert_eq!(view.path, fixture.config_path);
        assert_eq!(
            fixture.app.engine.shared_state().load().settings.tick_secs,
            taskboard_domain::TickSecs::new(55).expect("secs > 0"),
            "the daemon's core converged to the file"
        );
        fixture.app.shutdown().await;
    }
}
