// SPDX-License-Identifier: AGPL-3.0-only
//! The interactive REPL frontend (ADR 0011, WI-4): a `parted`-style
//! session over **one** booted core. No arguments on a TTY drop the user
//! into a shell where each line is parsed as one CLI invocation and
//! dispatched against the session core; `exit`/`quit`/Ctrl-D leave.
//!
//! Session semantics (the contract the plan pins):
//!
//! - **Boot once**: the core boots at session start (with the one-time
//!   boot-pull wait under a connector backend) and shuts down at exit —
//!   never per line. Mutations are durable locally the moment the
//!   line's `execute` replies (outbox semantics); the session sync
//!   actor drains them on its poll cadence or on a `sync` line.
//! - **One lock epoch**: the session holds the per-database instance
//!   lock for its lifetime, exactly like the daemon — a running daemon
//!   makes the session boot fail typed (`instance-locked`), and
//!   vice versa.
//! - **In-session refusals**: `daemon`, `config`, and per-line
//!   `--config` are refused at parse/route level — they would need a
//!   second process or a config different from the booted one.
//!   `connect`/`login`/`logout` are session ceremonies instead (ADR
//!   0014): the loop intercepts them and runs the connector attach /
//!   detach choreography against the running core.
//! - **Lines never abort the session**: failures report and return to
//!   the prompt; the process exit code is the session's, not any
//!   line's.
//!
//! Architecture: the only blocking stdin read lives on a dedicated
//! editor thread ([`spawn_line_reader`], rustyline confined there) and
//! streams [`LineEvent`]s through a bounded channel — an async runtime
//! worker never blocks on input (fatal on a 1-core kiosk). Tests inject
//! their own channel instead, so the terminal never appears in hermetic
//! suites.

use std::sync::Arc;
use std::time::Duration;

use tokio::sync::{mpsc, oneshot};

use clap::Parser as _;

use crate::cli::Command;
use crate::commands::{CommandError, CommandIo, CoreSession, connect, dispatch_line};
use crate::completion;
use crate::config::{AppConfig, SyncBackend, sandbox_path_refused};
use crate::connector_ceremonies::{connect_line, logout_line};
use crate::repl_history;
use crate::secrets::CredentialStore;

/// The session prompt (a minimal constant; UI text, never asserted).
const PROMPT: &str = "taskboard> ";

/// What a bare `taskboard` invocation does (ADR 0011): an explicit
/// subcommand stays a one-shot; no arguments on a TTY open the REPL;
/// no arguments without a TTY keep the `[app] mode` resolution (the
/// daemon default — systemd/SSH-piped deployments are unaffected).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Entry {
    /// A subcommand was given: one-shot dispatch, unchanged.
    Subcommand,
    /// No subcommand, stdin is a TTY: run the interactive session.
    Repl,
    /// No subcommand, no TTY: resolve `[app] mode` (daemon/kiosk/desktop).
    ModeResolution(crate::config::AppMode),
}

/// Resolves the entry arm for a `taskboard` invocation. A pure function
/// so environments only flip its inputs (CI pipes, `script(1)` ptys),
/// never its logic.
#[must_use]
pub fn entry_point(has_command: bool, stdin_tty: bool, mode: crate::config::AppMode) -> Entry {
    if has_command {
        Entry::Subcommand
    } else if stdin_tty {
        Entry::Repl
    } else {
        Entry::ModeResolution(mode)
    }
}

/// What the editor thread delivers per interaction.
#[derive(Debug, Clone)]
pub enum LineEvent {
    /// A submitted input line (split at the loop, not here).
    Line(String),
    /// Ctrl-D on an empty line (or the terminal went away).
    Eof,
    /// Ctrl-C while editing (cancel the line, keep reading).
    Interrupted,
}

/// What one terminal input the running line handler needs (ADR 0014,
/// design §5.2). The editor thread performs the read; the handler only
/// ever sees the typed answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PromptKind {
    /// One cooked line (server URL, username).
    Line,
    /// A masked read (`rpassword`, echo off) on the editor thread.
    Masked,
    /// A y/N decision reduced to a bool on the editor thread.
    Confirm,
}

/// The answer the editor thread owes for a prompted read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PromptValue {
    /// A read line (the `Line` and `Masked` kinds).
    Text(String),
    /// A confirmed y/N (the `Confirm` kind).
    Flag(bool),
}

/// The prompt grammar (design D-3): one mapping from an editor
/// `readline` result onto the typed answer a ceremony prompt expects.
/// `Line` trims like `read_line_sync` always did; `Confirm` parses its
/// y/N with the one [`crate::commands::connect::parse_confirm`] grammar;
/// `Interrupted` (raw-mode ^C) is a cancelled prompt — the typed
/// `Interrupted` kind the ceremony maps to `CommandError::Prompt` (a
/// cancelled prompt is not a declined one); `Eof` fails the line
/// honestly instead of silently answering an empty string; anything
/// else is a generic read failure. All map to the typed `prompt`
/// failure — never to a session exit.
fn prompt_answer(
    kind: PromptKind,
    answer: Result<String, rustyline::error::ReadlineError>,
) -> Result<PromptValue, std::io::Error> {
    match answer {
        Ok(line) => match kind {
            PromptKind::Line | PromptKind::Masked => Ok(PromptValue::Text(line.trim().to_owned())),
            PromptKind::Confirm => Ok(PromptValue::Flag(crate::commands::connect::parse_confirm(
                &line,
            ))),
        },
        Err(rustyline::error::ReadlineError::Interrupted) => {
            Err(std::io::Error::from(std::io::ErrorKind::Interrupted))
        }
        Err(rustyline::error::ReadlineError::Eof) => {
            Err(std::io::Error::from(std::io::ErrorKind::UnexpectedEof))
        }
        Err(rustyline::error::ReadlineError::Io(err)) => Err(err),
        Err(err) => Err(std::io::Error::other(err.to_string())),
    }
}

/// The session loop's per-line verdict to the editor thread. The
/// handshake's load-bearing rule: after delivering a [`LineEvent`], the
/// editor thread **always** waits for the next verdict before re-arming
/// `readline` — so a mid-handler prompt can never race the user's next
/// keystrokes, and the next submitted line can never be consumed as a
/// prompt answer. One verdict per consumed event; `Prompt`s repeat
/// until the handler is done, then one `Next` resumes editing.
pub enum Disposition {
    /// The line is fully handled (or cancelled); resume editing.
    Next,
    /// The running handler needs one more terminal input: perform the
    /// read on the editor thread and answer through the oneshot.
    Prompt {
        /// The full prompt text, exactly as [`connect::PromptReader`]
        /// got it from the ceremony.
        label: String,
        /// Which kind of read to perform.
        kind: PromptKind,
        /// The answer channel (AGENTS §3's oneshot-inside-mpsc idiom).
        reply: oneshot::Sender<Result<PromptValue, std::io::Error>>,
    },
}

/// The editor's masked-read wake channel: a logged degradation to
/// `None` when the socket pair cannot be created (the pre-fix wedge
/// shape, best-effort — the session still works for the happy path).
#[cfg(unix)]
fn masked_read_wake_channel() -> (
    Option<std::sync::Arc<crate::masked_read::WakeSink>>,
    Option<crate::masked_read::WakeSource>,
) {
    match crate::masked_read::wakeup_channel() {
        Ok((sink, source)) => (Some(std::sync::Arc::new(sink)), Some(source)),
        Err(err) => {
            tracing::warn!(
                ?err,
                "masked-read wake channel unavailable; a cancelled masked read cannot be unblocked"
            );
            (None, None)
        }
    }
}

/// What `spawn_line_reader` hands the session loop: the line stream it
/// consumes and the disposition channel it answers on. Tests inject
/// both halves (a scripted disposition peer mirrors the injected-lines
/// pattern) — the terminal never appears in hermetic suites.
pub struct EditorIo {
    /// Submitted lines, Ctrl-C and Ctrl-D events (capacity 1).
    pub lines: mpsc::Receiver<LineEvent>,
    /// The loop's verdicts (capacity 1 — strict alternation with the
    /// lines channel).
    pub dispositions: mpsc::Sender<Disposition>,
    /// The masked-read wake's write half: the loop's cancel arm fires
    /// it while a prompt disposition is in flight, so a cancellation
    /// unblocks an armed masked read even when the ^C byte was eaten
    /// by the kernel line discipline (#572). `None` only when the
    /// channel could not be created — the pre-fix wedge shape, logged.
    #[cfg(unix)]
    pub wake: Option<std::sync::Arc<crate::masked_read::WakeSink>>,
}

/// Spawns the dedicated line-editor thread: rustyline owns stdin there
/// (raw mode, history, Ctrl-C/D mapping), lines stream back through a
/// bounded channel so the reader never runs ahead of execution. When
/// the loop drops the receiver, the next send fails and the thread
/// exits. The `Editor` is created and confined to this thread,
/// sidestepping its `Send` story entirely; the tab-completion helper
/// ([`completion::ReplHelper`]) lives and dies with it and reads the
/// session state only through one lock-free `load_full()` per Tab.
///
/// After each delivered event the thread unconditionally waits for the
/// loop's [`Disposition`] before re-arming `readline` (ADR 0014): a
/// `Prompt` verdict is answered *here* — [`connect::StdinPrompts`]' sync
/// cores, the one terminal-impl body — and the answer bypasses history
/// and completion by construction (secrets never enter either). The
/// thread performs reads only; no handler logic ever runs on it.
///
/// Submitted lines persist across sessions in the data dir's history
/// file (`<data-dir>/taskboard/history`, 0600), best-effort: a missing,
/// corrupt, or unwritable file downgrades to in-memory recall, never to
/// a session failure ([`crate::repl_history`]).
///
/// # Panics
///
/// Never in normal operation: the only `expect` guards the thread spawn
/// itself (an OS-level thread-creation failure at session start).
#[must_use]
pub fn spawn_line_reader(
    state: Arc<arc_swap::ArcSwap<taskboard_domain::AppState>>,
    connector_names: Vec<String>,
    remote_boards: Arc<arc_swap::ArcSwap<Vec<RemoteBoardRow>>>,
) -> EditorIo {
    let (tx, rx) = mpsc::channel(1);
    let (verdicts_tx, mut verdicts_rx) = mpsc::channel::<Disposition>(1);
    #[cfg(unix)]
    let (wake_sink, wake_source) = masked_read_wake_channel();
    #[cfg(not(unix))]
    let wake_sink = ();
    std::thread::Builder::new()
        .name("repl-line-reader".to_owned())
        .spawn(move || {
            let mut editor = match rustyline::Editor::<
                completion::ReplHelper,
                rustyline::history::DefaultHistory,
            >::new()
            {
                Ok(editor) => editor,
                Err(err) => {
                    // No line editor (e.g. no terminal): degrade to EOF —
                    // the session exits gracefully instead of spinning.
                    tracing::warn!(?err, "line editor unavailable; ending the session");
                    let _ = tx.blocking_send(LineEvent::Eof);
                    return;
                }
            };
            editor.set_helper(Some(completion::ReplHelper::new(
                state,
                connector_names,
                remote_boards,
            )));
            // File-backed recall: submitted lines persist in the data
            // dir across sessions, best-effort — a missing, corrupt, or
            // unwritable history file never ends the session (see
            // [`repl_history`]). Prompted ceremony answers bypass this
            // by construction (the oneshot arm below).
            // The #1554 guard at the history seam: under the test
            // sandbox sentinel a real-home data dir degrades to
            // in-memory recall — persistence never touches the
            // operator's home (the module's infallible contract).
            let data_dir =
                crate::platform_dirs::data_dir().filter(|dir| !sandbox_path_refused(dir));
            let history = repl_history::SessionHistory::open(data_dir.as_deref());
            history.load(editor.history_mut());
            loop {
                match editor.readline(PROMPT) {
                    Ok(line) => {
                        // Admission policy (blank lines are prompt
                        // noise) and persistence live in the recorder;
                        // prompted answers ride the oneshot below and
                        // never reach this arm.
                        history.record(editor.history_mut(), &line);
                        if tx.blocking_send(LineEvent::Line(line)).is_err() {
                            return;
                        }
                    }
                    Err(rustyline::error::ReadlineError::Interrupted) => {
                        if tx.blocking_send(LineEvent::Interrupted).is_err() {
                            return;
                        }
                    }
                    Err(rustyline::error::ReadlineError::Eof) => {
                        let _ = tx.blocking_send(LineEvent::Eof);
                        return;
                    }
                    Err(err) => {
                        tracing::warn!(?err, "line reader failed; ending the session");
                        let _ = tx.blocking_send(LineEvent::Eof);
                        return;
                    }
                }
                // Unconditional: never re-arm `readline` while a
                // verdict (or a prompt chain) is outstanding. A dropped
                // verdict channel is the loop's exit signal.
                loop {
                    match verdicts_rx.blocking_recv() {
                        None => return,
                        Some(Disposition::Next) => break,
                        Some(Disposition::Prompt { label, kind, reply }) => {
                            // D-3's one prompt grammar: `Line`/`Confirm`
                            // ride the editor's own readline — in raw
                            // mode ^C is a byte rustyline answers with
                            // `Interrupted` (a caught SIGINT cannot
                            // abort a cooked read, so the old cooked
                            // path had no ^C grammar at all) — and the
                            // completion helper is suspended for the
                            // read: no Tab-completion inside a prompt.
                            // `Masked` runs the wake-interruptible
                            // masked-read core on unix; other platforms
                            // keep `rpassword` on /dev/tty.
                            let answer = match kind {
                                PromptKind::Masked => {
                                    #[cfg(unix)]
                                    {
                                        crate::masked_read::read_secret_tty(
                                            &label,
                                            wake_source.as_ref(),
                                        )
                                        .map(PromptValue::Text)
                                    }
                                    #[cfg(not(unix))]
                                    {
                                        connect::StdinPrompts::read_secret_sync(&label)
                                            .map(PromptValue::Text)
                                    }
                                }
                                PromptKind::Line | PromptKind::Confirm => {
                                    if let Some(helper) = editor.helper_mut() {
                                        helper.suspend(true);
                                    }
                                    let answer = editor.readline(&label);
                                    if let Some(helper) = editor.helper_mut() {
                                        helper.suspend(false);
                                    }
                                    prompt_answer(kind, answer)
                                }
                            };
                            // A failed send means the loop is gone —
                            // the session is ending; the outer recv
                            // observes it next.
                            let _ = reply.send(answer);
                        }
                    }
                }
            }
        })
        .expect("spawn the REPL line-reader thread");
    EditorIo {
        lines: rx,
        dispositions: verdicts_tx,
        #[cfg(unix)]
        wake: wake_sink,
    }
}

/// The session-owned [`connect::PromptReader`]: each ceremony prompt is
/// shipped to the editor thread as a [`Disposition::Prompt`] and awaited
/// through the oneshot — genuinely async, so no runtime worker is ever
/// parked on user input (ADR 0011). The dropped-peer failure maps to
/// `BrokenPipe`, which the ceremony already maps to the typed
/// `CommandError::Prompt` (a vanished editor ends the line, not the
/// session logic).
#[derive(Debug, Clone)]
pub struct ReplPrompts {
    dispositions: mpsc::Sender<Disposition>,
    /// Whether a `Prompt` disposition is currently in flight (set
    /// before its send, cleared when the answer settles). A prompt
    /// whose ceremony future is dropped mid-await (a cancelled line)
    /// stays `true` — the editor may still be inside the masked read,
    /// and a conservative extra wake is drained, never misapplied.
    prompt_in_flight: std::sync::Arc<std::sync::atomic::AtomicBool>,
    /// The masked-read wake's write half (unix; see [`EditorIo::wake`]).
    #[cfg(unix)]
    wake: Option<std::sync::Arc<crate::masked_read::WakeSink>>,
}

impl ReplPrompts {
    /// Builds the session-side reader over the disposition sender.
    #[must_use]
    pub(crate) fn new(dispositions: mpsc::Sender<Disposition>) -> Self {
        Self {
            dispositions,
            prompt_in_flight: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
            #[cfg(unix)]
            wake: None,
        }
    }

    /// Builds the production reader: the wake handle rides along so
    /// the cancel arm can unblock an armed masked read (#572).
    #[cfg(unix)]
    #[must_use]
    pub(crate) fn for_editor(
        dispositions: mpsc::Sender<Disposition>,
        wake: Option<std::sync::Arc<crate::masked_read::WakeSink>>,
    ) -> Self {
        Self {
            dispositions,
            prompt_in_flight: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
            wake,
        }
    }

    /// Fires the masked-read wake iff a prompt disposition is in
    /// flight. The cancel arm calls this before reporting: without the
    /// wake, an editor thread parked inside the masked read never
    /// observes the cancellation and `readline` never re-arms (#572).
    /// For a non-prompt line cancellation (e.g. the stalled-line scene)
    /// no masked read is armed, so no wake fires.
    pub(crate) fn wake_if_prompt(&self) {
        #[cfg(unix)]
        if self
            .prompt_in_flight
            .load(std::sync::atomic::Ordering::Acquire)
            && let Some(wake) = &self.wake
        {
            wake.fire();
        }
    }

    /// The per-line verdict for a fully handled line: the editor thread
    /// resumes editing.
    pub(crate) async fn resume(&self) {
        let _ = self.dispositions.send(Disposition::Next).await;
    }

    /// One prompt round-trip: request the read, await the answer.
    async fn ask(&self, label: &str, kind: PromptKind) -> Result<PromptValue, std::io::Error> {
        let (reply, answer) = oneshot::channel();
        // In flight from before the send: the editor enters the masked
        // read upon receiving the disposition, and the cancel arm must
        // be able to wake it from that moment on (#572).
        self.prompt_in_flight
            .store(true, std::sync::atomic::Ordering::Release);
        let sent = self
            .dispositions
            .send(Disposition::Prompt {
                label: label.to_owned(),
                kind,
                reply,
            })
            .await;
        if sent.is_err() {
            // The editor is gone — the session is ending; the stale
            // flag never matters again.
            return Err(std::io::Error::from(std::io::ErrorKind::BrokenPipe));
        }
        let value = answer
            .await
            .map_err(|_| std::io::Error::from(std::io::ErrorKind::BrokenPipe))?;
        // The answer settled (including a wake-caused typed
        // interruption): the read is no longer armed.
        self.prompt_in_flight
            .store(false, std::sync::atomic::Ordering::Release);
        value
    }

    fn text(value: Result<PromptValue, std::io::Error>) -> Result<String, std::io::Error> {
        match value? {
            PromptValue::Text(text) => Ok(text),
            // The editor thread answers `Flag` only to a `Confirm`
            // request, and the session loop only ever sends `Next`.
            PromptValue::Flag(_) => Err(std::io::Error::other("confirm answer to a line prompt")),
        }
    }

    fn flag(value: Result<PromptValue, std::io::Error>) -> Result<bool, std::io::Error> {
        match value? {
            PromptValue::Flag(flag) => Ok(flag),
            PromptValue::Text(_) => Err(std::io::Error::other("line answer to a confirm prompt")),
        }
    }
}

impl connect::PromptReader for ReplPrompts {
    async fn read_line(&mut self, prompt: &str) -> Result<String, std::io::Error> {
        Self::text(self.ask(prompt, PromptKind::Line).await)
    }

    async fn read_secret(&mut self, prompt: &str) -> Result<String, std::io::Error> {
        Self::text(self.ask(prompt, PromptKind::Masked).await)
    }

    async fn read_confirm(&mut self, prompt: &str) -> Result<bool, std::io::Error> {
        // Always prompts (no TTY short-circuit): the REPL's existence
        // implies a terminal (entry rule), and hermetic tests are the
        // answering peer. The never-blocks rule governs `StdinPrompts`
        // only — the seam that can face a pipe.
        Self::flag(self.ask(prompt, PromptKind::Confirm).await)
    }
}

/// One cached remote-board row (#191): the remote id `boards select`
/// parses plus the title — both are completion keys. The ids are
/// server-stable in practice, so a stale cache is kept over an empty
/// one (failures leave the previous rows untouched).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteBoardRow {
    /// The remote Deck board id.
    pub remote_id: u64,
    /// The board title on the server.
    pub title: String,
}

/// The cross-line session state: the resolved config, the production
/// credential store it selected, and the launch-time `--json` default.
/// Per-line client-building verbs (`boards list/select/publish`)
/// construct fresh `DeckClient`s from it — unchanged from one-shot
/// behavior. The ceremonies (ADR 0014) additionally refresh `config`
/// in place after a connect/logout and prompt through `prompts`.
pub struct ReplSession {
    /// The resolved, validated config the session booted with —
    /// refreshed after every session ceremony.
    pub config: AppConfig,
    /// The session's board selection (D6-6): later board-scoped lines
    /// pre-fill `--board` from it. `None` at boot — no seeding (DF-2's
    /// REPL home is the `boards use` line; the UI seed rule is the UI
    /// layer's business). App-side only: nothing of selection ever
    /// enters the domain.
    pub current_board: Option<taskboard_domain::BoardId>,
    /// The credential store picked from the config at boot.
    pub store: Arc<dyn CredentialStore>,
    /// The `--json` flag from the launch invocation; lines may override
    /// per line, not per session.
    pub json_default: bool,
    /// The config file the session's config was resolved from (the
    /// launch `--config`, resolved to the write target for the
    /// ceremonies' persist/refresh steps). REPL bookkeeping only —
    /// `CoreSession` stays path-free.
    pub config_path: Option<std::path::PathBuf>,
    /// The session-side prompt reader over the editor handshake.
    pub(crate) prompts: ReplPrompts,
    /// The remote-board listing cache (`boards select` positional's
    /// completion source, #191). `ArcSwap` — the AGENTS §3 read
    /// primitive, the same shared-state discipline as `AppState`: the
    /// session thread stores once per successful `boards list` line,
    /// the editor thread reads one snapshot per Tab. Empty until the
    /// first successful `boards list` line (never listed ⇒ no
    /// candidates; the one-shot CLI never constructs the helper).
    pub remote_boards: Arc<arc_swap::ArcSwap<Vec<RemoteBoardRow>>>,
}

impl ReplSession {
    /// A session view for direct-dispatch users (tests, future
    /// frontends) that never run a ceremony: no config path, and the
    /// prompt reader's peer absent — a ceremony run through it fails
    /// typed (`BrokenPipe` → `prompt`) instead of hanging.
    #[must_use]
    pub fn headless(
        config: AppConfig,
        store: Arc<dyn CredentialStore>,
        json_default: bool,
    ) -> Self {
        let (orphan, _) = mpsc::channel(1);
        Self {
            config,
            current_board: None,
            store,
            json_default,
            config_path: None,
            prompts: ReplPrompts::new(orphan),
            remote_boards: Arc::new(arc_swap::ArcSwap::from_pointee(Vec::new())),
        }
    }
}

impl CoreSession for ReplSession {
    fn session_config(&self) -> &AppConfig {
        &self.config
    }
    fn session_store(&self) -> &Arc<dyn CredentialStore> {
        &self.store
    }
}

/// Why a line was refused without reaching a handler (routing-level,
/// not a typed `CommandError`). `Display` is UX text — never asserted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LineRefusal {
    /// Unbalanced quotes: the line never parses as one invocation.
    SplitError,
    /// The session's config is fixed at boot.
    ConfigFlag,
    /// A nested daemon inside the session makes no sense.
    Daemon,
    /// Config commands read and write the config file; the session's
    /// config is fixed at boot and `config print` is the one-shot
    /// diagnostic.
    ConfigCommand,
    /// The desktop UI is a process entry, not a session line.
    Gui,
}

impl std::fmt::Display for LineRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SplitError => f.write_str("unbalanced quotes — one line, one invocation"),
            Self::ConfigFlag => {
                f.write_str("--config is fixed for this session; exit and relaunch to change it")
            }
            Self::Daemon => f.write_str("the daemon cannot run inside the session; exit first"),
            Self::ConfigCommand => f.write_str(
                "config commands act on the config file; run them one-shot outside the session",
            ),
            Self::Gui => {
                f.write_str("the desktop UI runs as its own process; exit and run `taskboard gui`")
            }
        }
    }
}

/// The parse-level decision for one line (a pure function; unit-pinned).
#[derive(Debug)]
pub(crate) enum LineAction {
    /// Route the parsed command against the session core; the bool is
    /// the line's JSON flag (line `--json` OR the session default).
    /// Boxed: `Command` grew past the `large_enum_variant` budget when
    /// the #1356 move selectors joined the grammar — the enum is
    /// produced per line, the box keeps the loop's stack shape.
    Execute(Box<Command>, bool),
    /// A REPL-level refusal — print the guidance, keep the session.
    Refuse(LineRefusal),
    /// A clap parse failure — clap prints it (help/version to stdout,
    /// usage errors to stderr) and the loop continues.
    PrintClap(clap::Error),
    /// `exit`/`quit`: graceful shutdown.
    Exit,
    /// Nothing to do (empty line, bare flags): re-prompt.
    Reprompt,
}

/// Parses one line: shell-word split → the REPL-only exits
/// (`exit`/`quit`) → [`resolve_words`]. The process never exits from a
/// line.
#[must_use]
pub(crate) fn resolve_line(line: &str, json_default: bool) -> LineAction {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return LineAction::Reprompt;
    }
    let Ok(words) = shell_words::split(trimmed) else {
        return LineAction::Refuse(LineRefusal::SplitError);
    };
    if words
        .first()
        .is_some_and(|first| matches!(first.as_str(), "exit" | "quit"))
    {
        return LineAction::Exit;
    }
    resolve_words(&words, json_default)
}

/// Parses already-split words into a [`LineAction`] — everything in
/// [`resolve_line`] after the shell-word split, shared with the daemon
/// IPC server (ADR 0012): the argv words *are* the wire, so the server
/// feeds `std::env::args().skip(1)` straight in. `exit`/`quit` are
/// deliberately *not* exits here: they are not subcommands, so
/// `resolve_words(["exit"])` is a clap usage error — unit-pinned.
#[must_use]
pub(crate) fn resolve_words(words: &[String], json_default: bool) -> LineAction {
    resolve_words_impl(words, json_default, false)
}

/// The daemon relay's resolver (journey W-2, #845): identical grammar,
/// but `config set`/`unset` ride the relay lane — the daemon is the
/// single parse authority, so the same argv resolves into a command
/// the daemon's config arm executes against its booted core.
/// `config print`/`path` stay refused over the wire (journey R-2:
/// file-authoritative diagnostics are a local read).
#[must_use]
pub(crate) fn resolve_words_with_config_relay(words: &[String], json_default: bool) -> LineAction {
    resolve_words_impl(words, json_default, true)
}

#[must_use]
fn resolve_words_impl(words: &[String], json_default: bool, config_relay: bool) -> LineAction {
    if words.is_empty() {
        // A line of only quotes/escapes splits to nothing: re-prompt.
        return LineAction::Reprompt;
    }
    let cli = match crate::cli::Cli::try_parse_from(
        std::iter::once("taskboard").chain(words.iter().map(String::as_str)),
    ) {
        Ok(cli) => cli,
        Err(err) => return LineAction::PrintClap(err),
    };
    if cli.config.is_some() {
        return LineAction::Refuse(LineRefusal::ConfigFlag);
    }
    match cli.command {
        // A bare global-flag line (`--json`) has nothing to execute.
        None => LineAction::Reprompt,
        Some(Command::Daemon { .. }) => LineAction::Refuse(LineRefusal::Daemon),
        Some(Command::Gui) => LineAction::Refuse(LineRefusal::Gui),
        parsed @ Some(Command::Config {
            cmd:
                crate::cli::ConfigCmd::Set { .. }
                | crate::cli::ConfigCmd::Unset { .. }
                | crate::cli::ConfigCmd::Reload,
        }) if config_relay => LineAction::Execute(
            Box::new(command_from_config_relay(parsed)),
            cli.json || json_default,
        ),
        Some(Command::Config { .. }) => LineAction::Refuse(LineRefusal::ConfigCommand),
        // `connect`/`login`/`logout` parse with their flags intact: the
        // session loop runs them as ceremonies (ADR 0014); the daemon
        // IPC server refuses them as terminal-bound before dispatch.
        Some(command) => LineAction::Execute(Box::new(command), cli.json || json_default),
    }
}

/// The parsed `config set`/`unset` command, moved through the relay
/// arm (the clap parse already proved the shape; the positional words
/// ride inside the command).
fn command_from_config_relay(command: Option<Command>) -> Command {
    match command {
        Some(
            command @ Command::Config {
                cmd:
                    crate::cli::ConfigCmd::Set { .. }
                    | crate::cli::ConfigCmd::Unset { .. }
                    | crate::cli::ConfigCmd::Adopt { .. }
                    | crate::cli::ConfigCmd::Reload,
            },
        ) => command,
        _ => unreachable!("the relay resolver proved a config set/unset/reload"),
    }
}

/// How the session loop ended. v1 has exactly one ending: every line
/// failure stays in the session, and Ctrl-C *during* a command is the
/// default SIGINT disposition (kills the process — safe: state is
/// durable per `execute` and the OS releases the lock).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReplExit {
    /// `exit`/`quit`/Ctrl-D: the core was shut down gracefully.
    Graceful,
}

/// The `boards use` line (D6-6): with a uuid, resolve it against the
/// live boards (the typed `unknown-board`/`board-deleted` kinds — the
/// same rule as `--board`) and select it; without, answer the current
/// selection (`board: null` when none). Never aborts the session.
fn boards_use_line(
    session: &mut ReplSession,
    app: &crate::App,
    board: Option<taskboard_domain::BoardId>,
    io: &mut CommandIo<'_>,
) -> u8 {
    if let Some(id) = board {
        return match crate::commands::resolve_board(&app.engine, Some(id)) {
            Ok(board_id) => {
                let title = app
                    .engine
                    .shared_state()
                    .load_full()
                    .boards
                    .get(&board_id)
                    .map(|b| b.title.clone());
                session.current_board = Some(board_id);
                crate::commands::emit_to(
                    io,
                    &crate::commands::output::BoardUseView {
                        board: Some(board_id.as_uuid().to_string()),
                        title,
                    },
                    &format!("using board {}", board_id.as_uuid()),
                );
                0
            }
            Err(err) => crate::commands::report_to(io, &err),
        };
    }
    let view = match session.current_board {
        Some(board_id) => {
            let title = app
                .engine
                .shared_state()
                .load_full()
                .boards
                .get(&board_id)
                .filter(|b| !b.deleted)
                .map(|b| b.title.clone());
            crate::commands::output::BoardUseView {
                board: Some(board_id.as_uuid().to_string()),
                title,
            }
        }
        None => crate::commands::output::BoardUseView {
            board: None,
            title: None,
        },
    };
    crate::commands::emit_to(io, &view, &render_board_use_text(&view));
    0
}

/// The `boards list` line (#191): the one-shot verb plus the session
/// bookkeeping — on a successful listing, the rows' (remote id, title)
/// pairs replace the cache; a failure reports typed and leaves the
/// previous cache untouched (stale is better than empty).
async fn boards_list_line(
    session: &mut ReplSession,
    connector: Option<&str>,
    io: &mut CommandIo<'_>,
) -> u8 {
    match crate::commands::boards::list(&session.config, &session.store, connector).await {
        Ok(entries) => {
            session.remote_boards.store(Arc::new(
                entries
                    .iter()
                    .map(|entry| RemoteBoardRow {
                        remote_id: entry.id,
                        title: entry.title.clone(),
                    })
                    .collect(),
            ));
            crate::commands::emit_to(
                io,
                &entries,
                &crate::commands::boards::render_text_list(&entries),
            );
            0
        }
        Err(err) => crate::commands::report_to(io, &err),
    }
}

/// The human `boards use` answer (presentation, never asserted).
fn render_board_use_text(view: &crate::commands::output::BoardUseView) -> String {
    match (&view.board, &view.title) {
        (Some(board), Some(title)) => format!("using board {board} ({title})"),
        (Some(board), None) => format!("using board {board}"),
        (None, _) => "no board selected".to_owned(),
    }
}

/// Fills every `None` board-target flag from the session's selection
/// (D6-6): `--board` on the board-scoped verbs, `--local-board` on
/// `boards select`, and `publish`'s `--board`. A `None` selection is a
/// no-op — the verbs then fall to DF-2's CLI default rules verbatim
/// (the single-live default and its ambiguity refusal keep their
/// shape). Exhaustively unit-pinned arm by arm.
#[must_use]
pub(crate) fn prefill_boards(
    mut command: Command,
    current: Option<taskboard_domain::BoardId>,
) -> Command {
    use crate::cli::{BoardsCmd, LabelsCmd, StacksCmd};
    let Some(current) = current else {
        return command;
    };
    match &mut command {
        Command::Boards { cmd } => match cmd {
            BoardsCmd::Rename { board, .. }
            | BoardsCmd::Publish { board, .. }
            | BoardsCmd::Color { board, .. }
            | BoardsCmd::Archive { board }
            | BoardsCmd::Unarchive { board }
            | BoardsCmd::Delete { board, .. }
            | BoardsCmd::Reset { board, .. }
            | BoardsCmd::Unbind { board, .. }
            | BoardsCmd::Reconcile { board, .. } => {
                board.get_or_insert(current);
            }
            BoardsCmd::Select { local_board, .. } => {
                local_board.get_or_insert(current);
            }
            BoardsCmd::Create { .. }
            | BoardsCmd::List { .. }
            // The roster is inherently plural (no --board flag exists
            // on it): nothing to prefill.
            | BoardsCmd::Roster
            | BoardsCmd::Use { .. }
            | BoardsCmd::Move { .. } => {}
        },
        Command::Stacks {
            cmd: StacksCmd::Add { board, .. },
        } => {
            board.get_or_insert(current);
        }
        Command::Labels { cmd } => match cmd {
            LabelsCmd::List { board } | LabelsCmd::Add { board, .. } => {
                board.get_or_insert(current);
            }
            LabelsCmd::Edit { .. } | LabelsCmd::Delete { .. } | LabelsCmd::Restore { .. } => {}
        },
        _ => {}
    }
    command
}

/// The loop-side halves of the session's signal channels (design D-2/D-4,
/// `crate::signals`): a monotonically increasing cancellation epoch
/// (SIGINT), the acknowledgement channel back to the watcher (the
/// ladder's `Progress`), and the external-termination event. The
/// production session wires these to the watcher spawned in
/// [`run_session`]; tests inject live halves or the inert set — no
/// signal handler ever exists on a test path.
pub struct SessionSignals {
    /// SIGINT epochs (watcher → loop): one increment per unacknowledged
    /// cancel.
    pub cancel: tokio::sync::watch::Receiver<u64>,
    /// Cancellation acknowledgements (loop → watcher): de-arms the
    /// SIGINT ladder's force rung.
    pub ack: tokio::sync::watch::Sender<u64>,
    /// External termination (watcher → loop): ends the session exactly
    /// like Ctrl-D. Never sent on non-unix (the watcher's termination
    /// streams are cfg-gated).
    pub terminate: tokio::sync::watch::Receiver<()>,
}

impl SessionSignals {
    /// The no-signal set: watches whose senders are dropped, so no arm
    /// can ever fire (`crate::signals::changed_or_never` degrades a dead peer to
    /// `pending()` forever). Tests and any future frontend without a
    /// watcher run in today's no-cancellation world.
    #[must_use]
    pub fn inert() -> Self {
        let (_, cancel) = tokio::sync::watch::channel(0);
        let (ack, _) = tokio::sync::watch::channel(0);
        let (_, terminate) = tokio::sync::watch::channel(());
        Self {
            cancel,
            ack,
            terminate,
        }
    }
}

/// The session loop: consume line events, dispatch lines, honor exits,
/// and shut the core down exactly once at the end. Every consumed event
/// gets exactly one disposition — `Next` after a handled line or an
/// `Interrupted`; `Eof`, `Exit`, and a termination event end the loop,
/// and the dropped disposition sender is the editor thread's exit
/// signal (D16: no final verdict needed).
///
/// Cancellation (design D-2): a SIGINT epoch observed while a line is
/// in flight drops the line's future and reports the typed
/// `CommandError::Cancelled`; the epoch is acknowledged (the watcher's
/// ladder de-arms) and editing resumes. An epoch that landed while
/// nothing was in flight is drained — acknowledged without cancelling —
/// at the next dispatch's start. An external termination ends the
/// session exactly like Ctrl-D, mid-line included (the line future is
/// dropped, no line-level output).
#[allow(clippy::too_many_lines)] // the dispatch interception kept flat, one arm per verb
pub async fn repl_loop(
    app: crate::App,
    mut session: ReplSession,
    editor_io: EditorIo,
    mut signals: SessionSignals,
    io: &mut CommandIo<'_>,
) -> ReplExit {
    let EditorIo { mut lines, .. } = editor_io;
    let mut acked_epoch: u64 = 0;
    loop {
        let event = tokio::select! {
            event = lines.recv() => match event {
                Some(event) => event,
                None => break,
            },
            // A termination event ends the session exactly like Ctrl-D
            // (D-4): break to the same graceful shutdown tail.
            () = crate::signals::changed_or_never(&mut signals.terminate) => break,
        };
        let action = match event {
            LineEvent::Interrupted => {
                session.prompts.resume().await;
                continue;
            }
            LineEvent::Eof => break,
            LineEvent::Line(raw) => resolve_line(&raw, session.json_default),
        };
        match action {
            LineAction::Reprompt => {}
            LineAction::Exit => break,
            LineAction::PrintClap(err) => {
                // clap's routing, replicated through the injected
                // writers: help/version to `out`, usage errors to
                // `err`. A closed sink must not kill the session.
                tracing::debug!(kind = %err.kind(), "line did not parse; showing clap output");
                let rendered = err.render().to_string();
                if matches!(
                    err.kind(),
                    clap::error::ErrorKind::DisplayHelp | clap::error::ErrorKind::DisplayVersion
                ) {
                    let _ = writeln!(io.out, "{rendered}");
                } else {
                    let _ = writeln!(io.err, "{rendered}");
                }
            }
            LineAction::Refuse(kind) => {
                tracing::debug!(refusal = %kind, "line refused");
                let _ = writeln!(io.err, "{kind}");
            }
            LineAction::Execute(command, json) => {
                // Stale-epoch drain: a signal that landed while nothing
                // was in flight is acknowledged without cancelling the
                // line about to run (the force rung stayed armed until
                // here — that *is* the escape hatch).
                let epoch = *signals.cancel.borrow_and_update();
                if epoch > acked_epoch {
                    acked_epoch = epoch;
                    let _ = signals.ack.send(acked_epoch);
                }
                // The one-shot alias's deprecation notice, on stderr UX
                // only — never asserted. Emitted before the line's
                // writers borrow the streams.
                if matches!(command.as_ref(), Command::Login { .. }) {
                    let _ = writeln!(
                        io.err,
                        "warning: `login` is a deprecated alias of `connect`"
                    );
                }
                let mut line_io = CommandIo {
                    out: &mut *io.out,
                    err: &mut *io.err,
                    json,
                };
                // Informational only: a failed line never aborts the
                // session nor shapes its exit code (ADR 0011). The
                // ceremony verbs are session-layer actions (ADR 0014):
                // they mutate the session itself, so they are
                // intercepted here, not routed through `dispatch_line`.
                // The whole interception is one future so a SIGINT can
                // drop it mid-await (the cancel select below); a
                // cancellation is reported like any failed line, and a
                // termination drops the line silently.
                let dispatch = async {
                    match *command {
                        Command::Connect {
                            server,
                            user,
                            switch_backend,
                            force,
                        } => {
                            connect_line(
                                &mut session,
                                &app,
                                connect::ConnectArgs {
                                    server,
                                    user,
                                    switch_backend,
                                    force,
                                    confirmable: true,
                                },
                                &mut line_io,
                            )
                            .await
                        }
                        Command::Login { server, user } => {
                            connect_line(
                                &mut session,
                                &app,
                                connect::ConnectArgs {
                                    server,
                                    user,
                                    switch_backend: false,
                                    force: false,
                                    confirmable: false,
                                },
                                &mut line_io,
                            )
                            .await
                        }
                        Command::Logout => logout_line(&mut session, &app, &mut line_io).await,
                        // `boards use` is session-layer action like the
                        // ceremonies: it mutates the session's selection
                        // (D6-6), so the loop intercepts it before the
                        // immutable-session dispatch.
                        Command::Boards {
                            cmd: crate::cli::BoardsCmd::Use { board },
                        } => boards_use_line(&mut session, &app, board, &mut line_io),
                        // `boards list` is intercepted like `Use`: on a
                        // successful listing the session stores the rows
                        // for the `boards select` positional's completion
                        // (#191); the render is the one-shot dispatch's.
                        // The dispatch log line is the shared dispatch
                        // seam (the tty ^C gate reads it, #1583) — the
                        // interceptor emits the same fields.
                        list @ Command::Boards {
                            cmd: crate::cli::BoardsCmd::List { .. },
                        } => {
                            tracing::info!(?list, json = line_io.json, "session line");
                            let Command::Boards {
                                cmd: crate::cli::BoardsCmd::List { connector },
                            } = list
                            else {
                                unreachable!("matched above")
                            };
                            boards_list_line(&mut session, connector.as_deref(), &mut line_io).await
                        }
                        other => {
                            let command = prefill_boards(other, session.current_board);
                            dispatch_line(&session, &app, command, &mut line_io).await
                        }
                    }
                };
                tokio::select! {
                    // Today's behavior verbatim: a completed line's
                    // outcome is informational only.
                    outcome = dispatch => {
                        let _ = outcome;
                    }
                    // SIGINT mid-dispatch: drop the line, report the
                    // typed cancellation (same envelope as every line
                    // failure; the exit code is the session's), ack the
                    // epoch, and fall through to the per-line resume.
                    () = crate::signals::changed_or_never(&mut signals.cancel) => {
                        let cancelled = CommandError::Cancelled;
                        // First wake the armed masked read (if any):
                        // without this the editor parks in the read
                        // forever and `readline` never re-arms (#572).
                        session.prompts.wake_if_prompt();
                        let _ = crate::commands::report_to(&mut line_io, &cancelled);
                        let _ = signals.ack.send(acked_epoch);
                    }
                    // External termination mid-dispatch: drop the line
                    // and end the session — no line-level output.
                    () = crate::signals::changed_or_never(&mut signals.terminate) => break,
                }
            }
        }
        // The line's one verdict: editing resumes. A ceremony that
        // prompted mid-handler has already been answered through the
        // same channel; this closes its chain.
        session.prompts.resume().await;
    }
    let outcome = app.shutdown().await;
    if outcome.actor_aborted {
        tracing::warn!("sync actor did not stop in time and was aborted");
    }
    ReplExit::Graceful
}

/// Runs one session to completion against injected editor I/O and
/// writers: boot (typed failures reported, exit 1) → one-time boot-pull
/// wait under a connector backend → banner → loop → graceful shutdown →
/// exit 0. Derives the production credential store from the config and
/// delegates to [`run_session_with_parts`]; the `editor_io` factory
/// runs immediately after a successful `bootstrap` and receives the
/// session's shared-state handle — the production factory spawns the
/// editor thread with it, so completion always has a valid snapshot and
/// tests inject their channels untouched.
pub async fn run_session_with_lines(
    config: AppConfig,
    config_path: Option<std::path::PathBuf>,
    json_default: bool,
    editor_io: impl FnOnce(
        Arc<arc_swap::ArcSwap<taskboard_domain::AppState>>,
        Vec<String>,
        Arc<arc_swap::ArcSwap<Vec<RemoteBoardRow>>>,
    ) -> EditorIo,
    io: &mut CommandIo<'_>,
) -> u8 {
    let store: Arc<dyn CredentialStore> = crate::commands::production_store(
        config.nextcloud.credential_store,
        config.credential_base_dir(),
    );
    // No signal watcher rides this factory: [`run_session`] (the only
    // installation point) wires live halves when it delegates here.
    run_session_with_parts(
        config,
        config_path,
        store,
        json_default,
        SessionSignals::inert(),
        editor_io,
        io,
    )
    .await
}

/// The full seam of one session (ADR 0014's D5): config, config path,
/// credential store, `--json` default, editor-I/O factory, and writers.
/// Hermetic journeys inject a `FakeCredentialStore` (the ceremonies
/// store into it, the attach loads from it) and a tempdir config file
/// the ceremonies write to; the production path derives the store from
/// the config and passes the launch `--config` through.
pub async fn run_session_with_parts(
    config: AppConfig,
    config_path: Option<std::path::PathBuf>,
    store: Arc<dyn CredentialStore>,
    json_default: bool,
    signals: SessionSignals,
    editor_io: impl FnOnce(
        Arc<arc_swap::ArcSwap<taskboard_domain::AppState>>,
        Vec<String>,
        Arc<arc_swap::ArcSwap<Vec<RemoteBoardRow>>>,
    ) -> EditorIo,
    io: &mut CommandIo<'_>,
) -> u8 {
    // The gate half is set-emptiness; the display half is the default
    // connector's kind word (D5-9).
    let backend = config.resolved_default_backend();
    let configured = match crate::connectors::configured_connectors(&config) {
        Ok(specs) => specs,
        Err(err) => return crate::commands::report_to(io, &CommandError::from(err)),
    };
    let connectors_configured = !configured.is_empty();
    let sink =
        crate::bootstrap::resolve_notifier_sink(&config, crate::ui::FrontendPosture::Headless);
    let app = match crate::bootstrap::bootstrap(
        config,
        store.clone(),
        sink,
        crate::ui::FrontendPosture::Headless,
    )
    .await
    {
        Ok(app) => app,
        Err(err) => return crate::commands::report_to(io, &CommandError::from(err)),
    };
    // The session config actors (the #909 live-reload watcher + the
    // #701 roaming re-merge observer, #1998): the REPL session is a
    // session-shaped boot — the daemon/kiosk tail spawns the same pair
    // in `boot_and_serve`; a foreign config edit folds live and a
    // fleet ingest applies live here too, no restart. One resolved
    // write path feeds both actors.
    let _session_config_actors = crate::bootstrap::spawn_session_config_actors(
        &app,
        crate::config::AppConfig::write_path(config_path.clone()),
    );
    let connector_names: Vec<String> = match crate::connectors::configured_connectors(&app.config) {
        Ok(specs) => specs.iter().map(|spec| spec.name.to_string()).collect(),
        Err(err) => return crate::commands::report_to(io, &CommandError::from(err)),
    };
    let remote_boards = Arc::new(arc_swap::ArcSwap::from_pointee(Vec::new()));
    let editor_io = editor_io(
        app.engine.shared_state(),
        connector_names,
        Arc::clone(&remote_boards),
    );
    let session = ReplSession {
        config: app.config.clone(),
        current_board: None,
        store,
        json_default,
        config_path,
        remote_boards,
        #[cfg(unix)]
        prompts: ReplPrompts::for_editor(editor_io.dispositions.clone(), editor_io.wake.clone()),
        #[cfg(not(unix))]
        prompts: ReplPrompts::new(editor_io.dispositions.clone()),
    };
    // The one-shot prefix's boot-pull wait, once per session (a
    // connector-less core can never run a cycle; skip the wait).
    if connectors_configured {
        let timeout = Duration::from_secs(app.config.app.shutdown_timeout_secs.max(1));
        crate::bootstrap::wait_for_boot_pull(&app.engine, &app.connector_owners, timeout).await;
    }
    // The banner is human surface: under a `--json` session default it
    // goes to stderr so stdout stays a pure machine stream (every
    // payload line parses).
    let banner = format!(
        "taskboard {} — interactive session (backend: {})",
        crate::VERSION,
        match backend {
            SyncBackend::Nextcloud => "nextcloud",
            SyncBackend::Standalone => "standalone",
        }
    );
    if json_default {
        let _ = writeln!(io.err, "{banner}");
    } else {
        let _ = writeln!(io.out, "{banner}");
    }
    let _exit = repl_loop(app, session, editor_io, signals, io).await;
    0
}

/// The terminal line discipline as it was when the session started,
/// restored on drop. The session's shutdown can race a *fresh*
/// `readline()` on the editor thread (`exit` hands the line over and
/// the thread loops straight back into raw mode); if
/// `std::process::exit` then wins, the process dies mid-`readline` and
/// rustyline's per-call restore never runs. The leftover raw mode
/// (IEXTEN off among others) leaves the pane's shell unable to echo
/// typed input until `stty sane`. Restoring the exact pre-session
/// state makes the hand-back correct regardless of which thread wins
/// the race. Non-terminal stdin is a no-op: `tcgetattr` fails there.
///
/// A signal kill mid-`readline` cannot run destructors — but the
/// session watcher (design D-4) restores this same saved state before
/// every forced exit and before a graceful termination drain, so the
/// pane is handed back sane on every path a signal can reach; the one
/// unrestoreable case left is SIGKILL/SIGQUIT (kernel defaults,
/// `stty sane` is the user recovery).
#[cfg(unix)]
struct TtyStateGuard {
    saved: crate::signals::SavedTty,
}

#[cfg(unix)]
impl TtyStateGuard {
    fn take() -> Self {
        Self {
            saved: Arc::new(std::sync::Mutex::new(
                nix::sys::termios::tcgetattr(std::io::stdin()).ok(),
            )),
        }
    }

    /// The shareable handle the watcher restores from (idempotent:
    /// restoring the saved state twice is a no-op).
    fn shared(&self) -> crate::signals::SavedTty {
        Arc::clone(&self.saved)
    }
}

#[cfg(unix)]
impl Drop for TtyStateGuard {
    fn drop(&mut self) {
        crate::signals::restore_tty(&self.saved);
    }
}

/// Non-unix line editing does not run through a termios line
/// discipline; nothing to save or restore.
#[cfg(not(unix))]
struct TtyStateGuard;

#[cfg(not(unix))]
impl TtyStateGuard {
    fn take() -> Self {
        Self
    }

    /// A shareable snapshot: nothing to save without a line discipline.
    fn shared(&self) -> crate::signals::SavedTty {
        Arc::new(())
    }
}

/// The production session: real terminal (editor thread), std
/// streams, and the signal watcher (D-7: the chunk's only signal
/// installation — never on a test path; hermetic suites inject the
/// loop-side watches).
pub async fn run_session(
    config: AppConfig,
    config_path: Option<std::path::PathBuf>,
    json_default: bool,
) -> u8 {
    let mut out = std::io::stdout();
    let mut err = std::io::stderr();
    let mut io = CommandIo {
        out: &mut out,
        err: &mut err,
        json: json_default,
    };
    let store: Arc<dyn CredentialStore> = crate::commands::production_store(
        config.nextcloud.credential_store,
        config.credential_base_dir(),
    );
    // Held for the whole session, before the editor thread exists:
    // dropping at scope end (before main's `process::exit`) hands the
    // terminal back exactly as found.
    let tty = TtyStateGuard::take();
    // The watcher shares the guard's saved state and restores it
    // before every forced exit and before a graceful termination
    // drain (D-4); the guard's own drop keeps the non-signal paths.
    let saved: crate::signals::SavedTty = tty.shared();
    let signals = crate::signals::install_session_watcher(saved);
    run_session_with_parts(
        config,
        config_path,
        store,
        json_default,
        signals,
        spawn_line_reader,
        &mut io,
    )
    .await
}

#[cfg(test)]
mod prompt_answer_tests {
    use super::{PromptKind, PromptValue, prompt_answer};

    fn line(s: &str) -> Result<String, rustyline::error::ReadlineError> {
        #[allow(clippy::unnecessary_wraps)] // the table's Ok rows read as the editor's Ok
        fn ok(s: &str) -> Result<String, rustyline::error::ReadlineError> {
            Ok(s.to_owned())
        }
        ok(s)
    }

    /// The mapping table (D-3): trim on `Line`, the one confirm
    /// grammar on `Confirm`, `Interrupted`/`Eof`/`Io` map to their
    /// typed io kinds (the ceremony's `CommandError::Prompt` sources).
    #[test]
    fn the_prompt_answer_table_maps_every_editor_outcome() {
        // Trim like read_line_sync always applied.
        assert_eq!(
            prompt_answer(PromptKind::Line, line("  https://x  \n")).expect("line"),
            PromptValue::Text("https://x".to_owned())
        );
        // Confirm rides the one parse_confirm grammar.
        assert_eq!(
            prompt_answer(PromptKind::Confirm, line("  YES \n")).expect("confirm"),
            PromptValue::Flag(true)
        );
        assert_eq!(
            prompt_answer(PromptKind::Confirm, line("no")).expect("confirm"),
            PromptValue::Flag(false)
        );
        // ^C in raw mode: the cancelled-prompt kind.
        assert!(
            matches!(
                prompt_answer(PromptKind::Line, Err(rustyline::error::ReadlineError::Interrupted)),
                Err(err) if err.kind() == std::io::ErrorKind::Interrupted
            ),
            "a cancelled prompt is not a declined one"
        );
        // Ctrl-D at a prompt fails the line honestly.
        assert!(
            matches!(
                prompt_answer(PromptKind::Confirm, Err(rustyline::error::ReadlineError::Eof)),
                Err(err) if err.kind() == std::io::ErrorKind::UnexpectedEof
            ),
            "no silent empty-string answer"
        );
        // Other reads keep their io error.
        let io_err = std::io::Error::other("tty went away");
        assert!(
            matches!(
                prompt_answer(
                    PromptKind::Line,
                    Err(rustyline::error::ReadlineError::Io(
                        io_err
                    ))
                ),
                Err(err) if err.kind() == std::io::ErrorKind::Other
            ),
            "generic read failure"
        );
    }
}

#[cfg(test)]
mod disposition_tests {
    use std::collections::VecDeque;

    use tokio::sync::mpsc;

    use super::{Disposition, PromptKind, PromptValue, ReplPrompts};
    use crate::commands::connect::PromptReader as _;

    /// Spawns a scripted answering peer: consumes dispositions, ignores
    /// `Next`, answers `Prompt`s from the script in order.
    fn scripted_peer(
        mut rx: mpsc::Receiver<Disposition>,
        script: VecDeque<Result<PromptValue, std::io::Error>>,
    ) -> tokio::task::JoinHandle<usize> {
        tokio::spawn(async move {
            let mut script = script;
            let mut answered = 0;
            while let Some(disposition) = rx.recv().await {
                match disposition {
                    Disposition::Next => {}
                    Disposition::Prompt { reply, .. } => {
                        let _ =
                            reply.send(script.pop_front().expect("script must cover every prompt"));
                        answered += 1;
                    }
                }
            }
            answered
        })
    }

    fn channel() -> (ReplPrompts, tokio::task::JoinHandle<usize>) {
        let (tx, rx) = mpsc::channel(1);
        let script = VecDeque::from(vec![
            Ok(PromptValue::Text("server".to_owned())),
            Ok(PromptValue::Text("secret".to_owned())),
            Ok(PromptValue::Flag(true)),
            Err(std::io::Error::other("scripted failure")),
        ]);
        (ReplPrompts::new(tx), scripted_peer(rx, script))
    }

    /// U2: each `PromptReader` method emits its matching kind (the
    /// `Line`/`Masked`/`Confirm` kinds carry the label through the
    /// disposition) and returns the scripted value; a `Fail` script
    /// maps to the io error. Exhaustion order pins the ceremony's
    /// prompt sequence.
    #[tokio::test]
    async fn the_prompt_reader_round_trips_every_kind() {
        let (mut prompts, peer) = channel();

        assert_eq!(
            prompts.read_line("Server URL: ").await.expect("line"),
            "server"
        );
        assert_eq!(
            prompts.read_secret("App password: ").await.expect("secret"),
            "secret"
        );
        assert!(prompts.read_confirm("ok? [y/N] ").await.expect("confirm"));
        assert!(matches!(
            prompts.read_line("again: ").await,
            Err(err) if err.kind() == std::io::ErrorKind::Other,
        ));
        // Drop the sender so the peer's recv loop can end.
        drop(prompts);

        let answered = peer.await.expect("peer joins");
        assert_eq!(answered, 4);
    }

    /// U2: a dropped peer (the answering side gone) maps to
    /// `BrokenPipe` — the ceremony's typed-cancellation path.
    #[tokio::test]
    async fn a_dropped_peer_maps_to_broken_pipe() {
        let (tx, rx) = mpsc::channel::<Disposition>(1);
        drop(rx);
        let mut prompts = ReplPrompts::new(tx);
        assert!(matches!(
            prompts.read_line("probe: ").await,
            Err(err) if err.kind() == std::io::ErrorKind::BrokenPipe,
        ));
    }

    /// U3 (the history-bypass pin, protocol level): during a scripted
    /// prompt exchange the lines channel stays empty — answers ride the
    /// oneshot and never enter the line stream, so they can never enter
    /// history or completion by construction.
    #[tokio::test]
    async fn prompt_answers_bypass_the_lines_channel() {
        let (verdict_tx, verdict_rx) = mpsc::channel(1);
        let (lines_tx, mut lines_rx) = mpsc::channel::<super::LineEvent>(1);
        let (prompts, peer) = {
            let script = VecDeque::from(vec![Ok(PromptValue::Text("secret".to_owned()))]);
            (
                ReplPrompts::new(verdict_tx),
                scripted_peer(verdict_rx, script),
            )
        };
        drop(lines_tx);
        let mut prompts = prompts;
        assert_eq!(
            prompts.read_secret("App password: ").await.expect("answer"),
            "secret"
        );
        // Drop the sender so the peer's recv loop can end.
        drop(prompts);
        peer.await.expect("peer joins");
        // The exchange touched only the disposition channel: the line
        // stream closed untouched (its sender was dropped before the
        // exchange) — an answer could not have ridden it.
        assert!(lines_rx.recv().await.is_none());
    }

    /// U2: the `resume` verdict delivers exactly `Next` (the loop's
    /// per-line contract with the editor thread).
    #[tokio::test]
    async fn resume_sends_next() {
        let (tx, mut rx) = mpsc::channel(1);
        let prompts = ReplPrompts::new(tx);
        prompts.resume().await;
        assert!(matches!(rx.recv().await, Some(Disposition::Next)));
    }

    /// U2 (the #572 wiring, flag leg): the prompt-in-flight flag is
    /// set while the disposition is outstanding — observable by the
    /// answering peer (set-before-send happens-before its receive) —
    /// and cleared once the answer settles.
    #[tokio::test]
    async fn the_prompt_flag_tracks_the_flight() {
        use std::sync::atomic::Ordering;

        let (tx, mut rx) = mpsc::channel(1);
        let prompts = ReplPrompts::new(tx);
        let in_flight = std::sync::Arc::clone(&prompts.prompt_in_flight);
        let in_flight_in_peer = std::sync::Arc::clone(&in_flight);
        let peer = tokio::spawn(async move {
            let in_flight = in_flight_in_peer;
            match rx.recv().await {
                Some(Disposition::Prompt { reply, .. }) => {
                    assert!(
                        in_flight.load(Ordering::SeqCst),
                        "the flag must be set before the editor receives the prompt"
                    );
                    let _ = reply.send(Ok(PromptValue::Text("pw".to_owned())));
                }
                _other => panic!("expected a Prompt disposition"),
            }
        });
        assert!(!in_flight.load(Ordering::SeqCst));
        let mut prompts = prompts;
        assert_eq!(
            prompts.read_secret("App password: ").await.expect("answer"),
            "pw"
        );
        assert!(
            !in_flight.load(Ordering::SeqCst),
            "the flag clears when the answer settles"
        );
        peer.await.expect("peer joins");
    }

    /// U2 (the #572 wiring, wake leg): the cancel arm's trigger fires
    /// the wake only while a prompt is in flight — the non-prompt
    /// cancellation world (the stalled-line scene) stays wake-free.
    #[cfg(unix)]
    #[tokio::test]
    async fn the_wake_trigger_fires_only_for_a_prompt_in_flight() {
        let (tx, mut rx) = mpsc::channel(1);
        let (sink, source) = crate::masked_read::wakeup_channel().expect("wake channel");
        let source = std::sync::Arc::new(source);
        let prompts = ReplPrompts::for_editor(tx, Some(std::sync::Arc::new(sink)));

        // Nothing in flight: no wake.
        prompts.wake_if_prompt();
        assert_eq!(source.pending(), 0);

        // A prompt in flight (the ceremony awaits the answer): exactly
        // one fire per cancel arm.
        let in_flight = prompts.prompt_in_flight.clone();
        let ask = tokio::spawn({
            let mut prompts = prompts.clone();
            async move {
                let _ = prompts.read_secret("App password: ").await;
            }
        });
        let reply = match rx.recv().await {
            Some(Disposition::Prompt { reply, .. }) => reply,
            _other => panic!("expected a Prompt disposition"),
        };
        assert!(in_flight.load(std::sync::atomic::Ordering::SeqCst));
        prompts.wake_if_prompt();
        assert_eq!(source.pending(), 1);
        prompts.wake_if_prompt();
        assert_eq!(source.pending(), 1);

        // The answer settles: the flag clears, later cancellations
        // stay wake-free.
        let _ = reply.send(Ok(PromptValue::Text("pw".to_owned())));
        ask.await.expect("ask joins");
        prompts.wake_if_prompt();
        assert_eq!(source.pending(), 0);
    }

    /// U2: the disposition carries the kind — the peer observes a
    /// `Masked` request for `read_secret` (the pin that the secret
    /// never rides a cooked path).
    #[tokio::test]
    async fn the_secret_prompt_travels_as_masked() {
        let (tx, mut rx) = mpsc::channel(1);
        let mut prompts = ReplPrompts::new(tx);
        let ask = tokio::spawn(async move {
            let _ = prompts.read_secret("App password: ").await;
        });
        match rx.recv().await {
            Some(Disposition::Prompt { label, kind, reply }) => {
                assert_eq!(label, "App password: ");
                assert_eq!(kind, PromptKind::Masked);
                let _ = reply.send(Ok(PromptValue::Text("pw".to_owned())));
            }
            _other => panic!("expected a Prompt disposition"),
        }
        ask.await.expect("ask joins");
    }
}

#[cfg(test)]
mod tests {
    use super::{LineAction, LineRefusal, entry_point};
    use crate::cli::{BoardsCmd, Command};
    use crate::config::AppMode;
    use crate::repl::Entry;

    #[test]
    fn the_entry_table_resolves_command_tty_and_mode() {
        // A command always wins, whatever the terminal and mode.
        assert_eq!(entry_point(true, true, AppMode::Kiosk), Entry::Subcommand);
        assert_eq!(entry_point(true, false, AppMode::Daemon), Entry::Subcommand);
        // Bare + TTY is the REPL, whatever `[app] mode` says (the
        // pre-REPL ModeNotImplemented kiosk console becomes useful).
        assert_eq!(entry_point(false, true, AppMode::Kiosk), Entry::Repl);
        assert_eq!(entry_point(false, true, AppMode::Desktop), Entry::Repl);
        assert_eq!(entry_point(false, true, AppMode::Daemon), Entry::Repl);
        // Bare + no TTY keeps the mode resolution (deployments piped
        // through systemd/SSH are unaffected by the REPL).
        assert_eq!(
            entry_point(false, false, AppMode::Daemon),
            Entry::ModeResolution(AppMode::Daemon)
        );
        assert_eq!(
            entry_point(false, false, AppMode::Kiosk),
            Entry::ModeResolution(AppMode::Kiosk)
        );
    }

    /// Structural line-parse table: quoting survives, per-line `--json`,
    /// the refusal and exit rules, and garbage → clap-print not exit.
    #[test]
    fn the_line_table_parses_routes_and_refuses() {
        use crate::repl::resolve_line;

        // Quoted titles survive the split as one argument.
        let execute = |action: LineAction| match action {
            LineAction::Execute(command, json) => (*command, json),
            _ => panic!("expected Execute"),
        };
        let (command, json) = execute(resolve_line("tasks add \"two words\" --json", false));
        assert!(json);
        assert!(matches!(
            command,
            Command::Tasks {
                cmd: crate::cli::TasksCmd::Add { .. }
            }
        ));
        let (command, json) = execute(resolve_line("tasks add 'two words'", true));
        assert!(json, "the session default applies");
        assert!(matches!(command, Command::Tasks { .. }));

        // Session default off + no line flag → human output.
        let (_, json) = execute(resolve_line("tasks list", false));
        assert!(!json);
        // A line-level `--json` overrides the human session default.
        let (_, json) = execute(resolve_line("--json tasks list", false));
        assert!(json);

        // The top-level find verb parses with its flags (clap reuse —
        // nothing new to parse).
        let (command, _) = execute(resolve_line("find needle --type board --limit 3", false));
        let Command::Find { query, kind, limit } = command else {
            panic!("expected find");
        };
        assert_eq!(query, "needle");
        assert_eq!(kind, Some(crate::cli::FindType::Board));
        assert_eq!(limit, Some(3));

        // Escaped quotes inside a quoted argument survive.
        let (command, _) = execute(resolve_line(r#"tasks add "say \"hi\" now""#, false));
        let Command::Tasks {
            cmd: crate::cli::TasksCmd::Add { title, .. },
        } = command
        else {
            panic!("expected tasks add");
        };
        assert_eq!(title, "say \"hi\" now");

        // Refusals: routing-level, not handler errors.
        let refuse = |line: &str| match resolve_line(line, false) {
            LineAction::Refuse(kind) => kind,
            other => panic!("expected Refuse, got {other:?}"),
        };
        assert_eq!(refuse("daemon"), LineRefusal::Daemon);
        assert_eq!(refuse("config print"), LineRefusal::ConfigCommand);
        assert_eq!(refuse("gui"), LineRefusal::Gui);
        assert_eq!(
            refuse("tasks list --config other.toml"),
            LineRefusal::ConfigFlag
        );
        assert_eq!(refuse("unbalanced 'quote"), LineRefusal::SplitError);

        // Exits and re-prompts.
        assert!(matches!(resolve_line("exit", false), LineAction::Exit));
        assert!(matches!(resolve_line("quit", false), LineAction::Exit));
        assert!(matches!(resolve_line("   ", false), LineAction::Reprompt));
        assert!(matches!(resolve_line("", false), LineAction::Reprompt));
        assert!(matches!(
            resolve_line("--json", false),
            LineAction::Reprompt
        ));

        // The ceremony verbs parse with their flags intact (the session
        // loop intercepts them; the refusal set is exactly the five).
        let (command, _) = execute(resolve_line("connect --server http://x", false));
        assert!(matches!(command, Command::Connect { .. }));
        let (command, _) = execute(resolve_line("login --server http://x", false));
        assert!(matches!(command, Command::Login { .. }));
        let (command, _) = execute(resolve_line("logout", false));
        assert!(matches!(command, Command::Logout));

        // Garbage is a clap print-and-continue, never an exit.
        assert!(matches!(
            resolve_line("frobnicate", false),
            LineAction::PrintClap(_)
        ));
        assert!(matches!(
            resolve_line("tasks frobnicate", false),
            LineAction::PrintClap(_)
        ));
        // The boards subcommands route with their payload intact.
        let (command, _) = execute(resolve_line("boards create Personal", false));
        assert!(matches!(
            command,
            Command::Boards {
                cmd: BoardsCmd::Create { .. }
            }
        ));

        // The chunk-3 ceremony verbs parse as line verbs with their
        // loud flags intact (routing rides `boards_line`'s shared
        // `*_on` seam; board targeting rides the session selection's
        // pre-fill, with the shared single-live default as the
        // no-selection fallback — DF-2's CLI rules verbatim).
        let (command, _) = execute(resolve_line("boards unbind --confirm", false));
        assert!(matches!(
            command,
            Command::Boards {
                cmd: BoardsCmd::Unbind { confirm: true, .. }
            }
        ));
        let (command, _) = execute(resolve_line("boards reconcile", false));
        assert!(matches!(
            command,
            Command::Boards {
                cmd: BoardsCmd::Reconcile { confirm: false, .. }
            }
        ));
    }

    /// The pre-fill walk (D6-6): every board-scoped arm fills its
    /// `None` targeting flag from the session selection — including
    /// `select`'s `--local-board` — and nothing else is touched. A
    /// `None` selection is a no-op (the DF-2 CLI rules verbatim).
    #[test]
    #[allow(clippy::too_many_lines)] // exhaustive per-arm table, kept flat
    fn prefill_boards_fills_every_board_scoped_arm_from_the_selection() {
        use crate::cli::{LabelsCmd, StacksCmd};
        let current = Some(taskboard_domain::BoardId::from_uuid(uuid::Uuid::nil()));

        // Explicit flags are never overwritten.
        let explicit = taskboard_domain::BoardId::from_uuid(uuid::Uuid::from_u128(7));
        let filled = super::prefill_boards(
            Command::Boards {
                cmd: BoardsCmd::Unbind {
                    board: Some(explicit),
                    confirm: false,
                },
            },
            current,
        );
        let Command::Boards {
            cmd: BoardsCmd::Unbind { board, .. },
        } = filled
        else {
            panic!("expected boards unbind");
        };
        assert_eq!(board, Some(explicit));

        // Every `--board` arm fills.
        let arms: Vec<Command> = vec![
            Command::Boards {
                cmd: BoardsCmd::Rename {
                    board: None,
                    title: "t".to_owned(),
                },
            },
            Command::Boards {
                cmd: BoardsCmd::Publish {
                    board: None,
                    to_files: false,
                    timeout_secs: 1,
                    connector: None,
                },
            },
            Command::Boards {
                cmd: BoardsCmd::Color {
                    board: None,
                    color: "31cc7c".to_owned(),
                },
            },
            Command::Boards {
                cmd: BoardsCmd::Archive { board: None },
            },
            Command::Boards {
                cmd: BoardsCmd::Unarchive { board: None },
            },
            Command::Boards {
                cmd: BoardsCmd::Delete {
                    board: None,
                    confirm: false,
                },
            },
            Command::Boards {
                cmd: BoardsCmd::Reset {
                    board: None,
                    confirm: false,
                },
            },
            Command::Boards {
                cmd: BoardsCmd::Unbind {
                    board: None,
                    confirm: false,
                },
            },
            Command::Boards {
                cmd: BoardsCmd::Reconcile {
                    board: None,
                    confirm: false,
                },
            },
            Command::Stacks {
                cmd: StacksCmd::Add {
                    board: None,
                    title: "s".to_owned(),
                    order: None,
                },
            },
            Command::Labels {
                cmd: LabelsCmd::List { board: None },
            },
            Command::Labels {
                cmd: LabelsCmd::Add {
                    board: None,
                    title: "l".to_owned(),
                    color: None,
                },
            },
        ];
        for command in arms {
            let filled = super::prefill_boards(command, current);
            let got = match &filled {
                Command::Boards { cmd } => match cmd {
                    BoardsCmd::Rename { board, .. }
                    | BoardsCmd::Publish { board, .. }
                    | BoardsCmd::Color { board, .. }
                    | BoardsCmd::Archive { board }
                    | BoardsCmd::Unarchive { board }
                    | BoardsCmd::Delete { board, .. }
                    | BoardsCmd::Reset { board, .. }
                    | BoardsCmd::Unbind { board, .. }
                    | BoardsCmd::Reconcile { board, .. } => *board,
                    other => panic!("unexpected arm {other:?}"),
                },
                Command::Stacks {
                    cmd: StacksCmd::Add { board, .. },
                } => *board,
                Command::Labels { cmd } => match cmd {
                    LabelsCmd::List { board } | LabelsCmd::Add { board, .. } => *board,
                    other => panic!("unexpected arm {other:?}"),
                },
                other => panic!("unexpected command {other:?}"),
            };
            assert_eq!(got, current, "the arm must pre-fill: {filled:?}");
        }

        // select fills --local-board, never its positional or connector.
        let filled = super::prefill_boards(
            Command::Boards {
                cmd: BoardsCmd::Select {
                    board: 3,
                    local_board: None,
                    timeout_secs: 1,
                    bind_local_board: false,
                    connector: None,
                },
            },
            current,
        );
        let Command::Boards {
            cmd: BoardsCmd::Select { local_board, .. },
        } = filled
        else {
            panic!("expected boards select");
        };
        assert_eq!(local_board, current);

        // Non-board arms are untouched: create, list, use, tasks.
        let untouched = vec![
            Command::Boards {
                cmd: BoardsCmd::Create {
                    title: "t".to_owned(),
                    color: None,
                },
            },
            Command::Boards {
                cmd: BoardsCmd::List { connector: None },
            },
            Command::Boards {
                cmd: BoardsCmd::Use { board: None },
            },
        ];
        for command in untouched {
            let before = format!("{command:?}");
            let after = format!("{:?}", super::prefill_boards(command, current));
            assert_eq!(before, after, "no board-target flag to fill");
        }

        // A None selection is a no-op everywhere.
        let command = Command::Boards {
            cmd: BoardsCmd::Unbind {
                board: None,
                confirm: false,
            },
        };
        let before = format!("{command:?}");
        let after = format!("{:?}", super::prefill_boards(command, None));
        assert_eq!(before, after, "no selection: DF-2 defaults verbatim");
    }

    /// Journey US-1/S2 (`us1_s2`): the REPL prefill fills
    /// `publish --to-files`'s `--board` from the session selection —
    /// the same command-family convention as every board-scoped arm
    /// (D-5), direction flag irrelevant to the fill.
    #[test]
    fn prefill_fills_publish_to_files_arm_from_the_selection_us1_s2() {
        let current = Some(taskboard_domain::BoardId::from_uuid(uuid::Uuid::nil()));
        let filled = super::prefill_boards(
            Command::Boards {
                cmd: BoardsCmd::Publish {
                    board: None,
                    to_files: true,
                    timeout_secs: 1,
                    connector: None,
                },
            },
            current,
        );
        let Command::Boards {
            cmd: BoardsCmd::Publish {
                board, to_files, ..
            },
        } = filled
        else {
            panic!("expected boards publish --to-files");
        };
        assert_eq!(board, current, "the to-files arm pre-fills --board");
        assert!(to_files, "the direction flag rides through untouched");
    }
}

#[cfg(test)]
mod argv_tests {
    use crate::cli::Command;
    use crate::repl::{LineAction, resolve_words};

    /// The argv path (daemon IPC): the same parse rules as REPL lines,
    /// except the REPL-only exits — `exit`/`quit` are not subcommands,
    /// so they land in clap's usage-error arm (unit-pinned by the
    /// server's refusal table).
    #[test]
    fn argv_words_parse_like_lines_and_exit_is_a_usage_error() {
        let execute = |action: LineAction| match action {
            LineAction::Execute(command, json) => (*command, json),
            other => panic!("expected Execute, got {other:?}"),
        };
        // Core argv parses and routes.
        let (command, json) = execute(resolve_words(
            &["tasks".to_owned(), "list".to_owned(), "--json".to_owned()],
            false,
        ));
        assert!(json);
        assert!(matches!(command, Command::Tasks { .. }));

        // The refusals are the same kinds the REPL gets.
        let refuse = |words: &[&str]| match resolve_words(
            &words.iter().map(|w| (*w).to_owned()).collect::<Vec<_>>(),
            false,
        ) {
            LineAction::Refuse(kind) => kind,
            other => panic!("expected Refuse, got {other:?}"),
        };
        assert_eq!(refuse(&["daemon"]), crate::repl::LineRefusal::Daemon);
        assert_eq!(
            refuse(&["daemon", "stop"]),
            crate::repl::LineRefusal::Daemon
        );
        assert_eq!(
            refuse(&["config", "print"]),
            crate::repl::LineRefusal::ConfigCommand
        );
        // The gui verb is refused over the wire too — never relayed.
        assert_eq!(refuse(&["gui"]), crate::repl::LineRefusal::Gui);
        // The ceremony verbs parse to Execute over the argv path too;
        // the IPC server refuses them as terminal-bound (U5 pins the
        // wire code there).
        assert_eq!(
            refuse(&["tasks", "list", "--config", "x"]),
            crate::repl::LineRefusal::ConfigFlag
        );

        // `exit` is not a subcommand: a clap usage print, never `Exit`.
        assert!(matches!(
            resolve_words(&["exit".to_owned()], false),
            LineAction::PrintClap(_)
        ));

        // Empty argv re-prompts (nothing to do), bare flags too.
        assert!(matches!(resolve_words(&[], false), LineAction::Reprompt));
        assert!(matches!(
            resolve_words(&["--json".to_owned()], false),
            LineAction::Reprompt
        ));

        // Garbage is a clap print, never an exit.
        assert!(matches!(
            resolve_words(&["frobnicate".to_owned()], false),
            LineAction::PrintClap(_)
        ));
    }

    /// `us1_s2` (journey W-2): the relay resolver parses `config
    /// set`/`unset` into commands over the wire — the daemon is the
    /// single parse authority — while `config print`/`path` stay
    /// refused (R-2) and the plain resolver (the REPL's) refuses the
    /// whole config family unchanged.
    #[test]
    fn us1_s2_the_relay_resolver_parses_config_mutations_and_refuses_diagnostics() {
        use crate::cli::{Command, ConfigCmd};
        use crate::repl::{LineRefusal, resolve_words_with_config_relay};
        let words: Vec<String> = "config set focus.work_mins 50"
            .split(' ')
            .map(str::to_owned)
            .collect();
        match resolve_words_with_config_relay(&words, false) {
            LineAction::Execute(command, json) => match *command {
                Command::Config {
                    cmd: ConfigCmd::Set { pairs },
                } => {
                    assert_eq!(pairs, vec!["focus.work_mins".to_owned(), "50".to_owned()]);
                    assert!(!json, "no default json over the relay");
                }
                other => panic!("the relay parses config set, got {other:?}"),
            },
            other => panic!("the relay parses config set, got {other:?}"),
        }
        let words: Vec<String> = "config unset focus.work_mins"
            .split(' ')
            .map(str::to_owned)
            .collect();
        match resolve_words_with_config_relay(&words, false) {
            LineAction::Execute(command, _) => match *command {
                Command::Config {
                    cmd: ConfigCmd::Unset { keys },
                } => assert_eq!(keys, vec!["focus.work_mins".to_owned()]),
                other => panic!("the relay parses config unset, got {other:?}"),
            },
            other => panic!("the relay parses config unset, got {other:?}"),
        }
        for line in ["config print", "config path", "config set k 1"] {
            let words: Vec<String> = line.split(' ').map(str::to_owned).collect();
            assert!(
                matches!(
                    resolve_words(&words, false),
                    LineAction::Refuse(LineRefusal::ConfigCommand)
                ),
                "the plain resolver refuses {line}"
            );
        }
        let words: Vec<String> = "config print".split(' ').map(str::to_owned).collect();
        assert!(matches!(
            resolve_words_with_config_relay(&words, false),
            LineAction::Refuse(LineRefusal::ConfigCommand)
        ));
    }

    /// `us2_s2_reload_rides_the_config_relay` (US-2/S2, W-6, D-REPL):
    /// the relay resolver's config-verb set widens to include
    /// `reload` — one parse authority, the daemon's arm executes —
    /// while the plain REPL resolver keeps refusing the whole config
    /// family (reload has no local semantic; the client's `IpcOnly` lane
    /// answers with the typed `NoDaemon` class without a daemon).
    #[test]
    fn us2_s2_reload_rides_the_config_relay() {
        use crate::cli::{Command, ConfigCmd};
        use crate::repl::{LineRefusal, resolve_words_with_config_relay};
        let words: Vec<String> = "config reload".split(' ').map(str::to_owned).collect();
        match resolve_words_with_config_relay(&words, false) {
            LineAction::Execute(command, _) => match *command {
                Command::Config {
                    cmd: ConfigCmd::Reload,
                } => {}
                other => panic!("the relay parses config reload, got {other:?}"),
            },
            other => panic!("the relay parses config reload, got {other:?}"),
        }
        // The plain (REPL-local) resolver: reload refuses with the
        // config family's standing posture.
        assert!(matches!(
            crate::repl::resolve_words(&words, false),
            LineAction::Refuse(LineRefusal::ConfigCommand)
        ));
    }
}
