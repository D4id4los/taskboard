// SPDX-License-Identifier: AGPL-3.0-only
//! The application bootstrap (ADR 0008): one async function wires the
//! full actor graph and returns an [`App`] handle — the "in-process
//! core" every frontend (daemon, Phase 6 CLI subcommands, Phase 7 UI)
//! starts from.
//!
//! Ordering: the failure-prone pure steps (mode check, config
//! validation, credential resolution, client construction) run before
//! anything spawns; the only failing spawn is the engine's boot
//! hydration, whose cleanup drops the storage handle and joins the
//! storage actor, leaking nothing.
//!
//! # Usage
//!
//! ```
//! use std::sync::Arc;
//!
//! use taskboard_app::config::AppConfig;
//! use taskboard_app::{bootstrap, notifications::LogSink, secrets};
//!
//! // Tests inject a fixed store; production picks KeyringStore or
//! // EnvCredentialStore from `config.nextcloud.credential_store`.
//! #[derive(Debug)]
//! struct FixedStore(secrets::AppPassword);
//!
//! impl secrets::CredentialStore for FixedStore {
//!     fn load(&self, _: &str, _: &str) -> Result<secrets::AppPassword, secrets::CredentialError> {
//!         Ok(self.0.clone())
//!     }
//!     fn store(&self, _: &str, _: &str, _: secrets::AppPassword) -> Result<(), secrets::CredentialError> {
//!         Err(secrets::CredentialError::Unsupported)
//!     }
//!     fn delete(&self, _: &str, _: &str) -> Result<(), secrets::CredentialError> {
//!         Err(secrets::CredentialError::Unsupported)
//!     }
//! }
//!
//! # async fn demo(dir: std::path::PathBuf) -> Result<(), Box<dyn std::error::Error>> {
//! let mut config = AppConfig::default();
//! config.nextcloud.server_url = Some("http://127.0.0.1:9".into()); // refused fast
//! config.nextcloud.username = Some("alice".into());
//! config.storage.db_path = Some(dir.join("taskboard.db"));
//! config.validate()?;
//!
//! let store: Arc<dyn secrets::CredentialStore> =
//!     Arc::new(FixedStore(secrets::AppPassword::new("app-password")));
//! // The fourth argument names the frontend actually running this
//! // session (ruling 36a, #1703) — the delivery matrices consult it.
//! use taskboard_app::ui::FrontendPosture;
//! let app = bootstrap(config, store, Arc::new(LogSink), FrontendPosture::Headless).await?;
//!
//! let _state = app.engine.shared_state(); // lock-free UI reads
//! let outcome = app.shutdown().await;     // graceful, bounded
//! assert!(!outcome.actor_aborted);
//! # Ok(())
//! # }
//! ```

use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::{broadcast, mpsc, watch};
use tokio::task::JoinHandle;

use taskboard_domain::{
    StateRepository, SyncCommand, SyncPhase, SyncReport, SyncStateReader, SystemEvent,
};
use taskboard_state::{AttachReceipt, EngineHandle, spawn_state_engine_with_user_data};
use taskboard_storage_sqlite::{StorageHandle, spawn_storage_actor};
use taskboard_sync_nextcloud::{DeckClient, spawn_sync_actor};
use taskboard_ui_slint::presentation::DeliveryHealth;

use crate::config::{AppConfig, ConfigError, SyncBackend};
use crate::lockfile::{InstanceLock, LockError};
use crate::notifications::{NOTIFIER_CAPACITY, NotificationSink};
use taskboard_sync_files_nextcloud::actor::spawn_files_sync_actor;
use taskboard_sync_files_nextcloud::client::WebDavFilesTransport;
use taskboard_sync_files_nextcloud::cycle::PublishedState;
use taskboard_sync_files_nextcloud::status::FilesSyncStatus;

use crate::secrets::{CredentialError, CredentialStore};

/// Channel capacity of the system broadcast (`NetworkLost`,
/// `NetworkRestored`, the per-connector `ConnectorLost`/`Restored`
/// episodes, `Shutdown`).
pub const SYSTEM_BROADCAST_CAPACITY: usize = 64;

/// The join budget for the boot-unwind storage join (the bootstrap
/// failure tail): a generous bound on an actor that should drain and
/// exit the moment its inbox closes. 2 s — 5× the tests' 1 s verb
/// budget (#1071); the boot-failure tests previously paid 10–30 s in
/// wall-clock for a structural expectation of instant drain.
const BOOT_FAILURE_JOIN_BUDGET: Duration = Duration::from_secs(2);
/// Channel capacity of the sync-command inbox (`SyncNow` nudges; "full"
/// already means "coalesced").
pub const SYNC_COMMAND_CAPACITY: usize = 32;
/// Channel capacity of the sync-report inbox (one report per cycle).
pub const SYNC_REPORT_CAPACITY: usize = 32;

/// The files-sync spawn gate's typed failures (DR-8 decision D-FT10):
/// resolved at the spawn site, mapped onto [`BootstrapError`].
/// The kebab connector identity the files-sync actor runs under (the
/// `DEFAULT_CONNECTOR_NAME` precedent; proven kebab by a pinned unit
/// test, so the mint cannot fail by construction).
pub const FILES_SYNC_CONNECTOR_NAME: &str = "files-sync";

/// The pure spawn decision for the files-sync transport (DR-8 decision
/// D-FT10, the `focus_spawn_decision` precedent): `Some(spec)` iff
/// `[files_sync] enabled` ∧ a Nextcloud anchor resolves (round-6
/// D-6.6: the anchor is a choice — the configured connector by name,
/// else the first Nextcloud one; the lane itself is not). No run-mode
/// arm — a kiosk is a device of the fleet (D-SF18); the mode
/// agnosticism is pinned by a test. No IO happens here — the gate
/// ([`files_sync_spawn`]) does the credential/URL/dir work.
///
/// # Panics
///
/// Only if `FILES_SYNC_CONNECTOR_NAME` ever stops being kebab —
/// pinned impossible by a unit test (the `DEFAULT_CONNECTOR_NAME`
/// precedent).
#[must_use]
pub fn files_sync_spawn_decision(config: &AppConfig) -> Option<FilesSyncSpawnSpec> {
    if !config.files_sync.enabled {
        return None;
    }
    // validate() already rejected enabled-without-a-resolvable-anchor;
    // the decision re-derives, never re-validates. An anchorless
    // Nextcloud world cannot reach here through a validated config.
    let anchor = config.resolved_files_sync_anchor()?;
    Some(FilesSyncSpawnSpec {
        identity: taskboard_domain::ConnectorId::from_kebab(FILES_SYNC_CONNECTOR_NAME)
            .expect("FILES_SYNC_CONNECTOR_NAME is kebab"),
        server_url: anchor.server_url.clone(),
        username: anchor.username.clone(),
    })
}

/// Resolves the boot-time device identity (F1, D-BF1): the fixed home
/// `<data>/taskboard/device.json`, loaded — or created exactly once —
/// *before* the state engine spawns, independent of any sync
/// configuration. This is the only minting site in the app: a device
/// that later configures files sync adopts the same identity (the
/// gate's actor finds the file and loads it; `load_or_create`'s create
/// arm can never fire again). `None` when the platform has no data dir
/// — the engine then stamps authorless rows, the honest `None < Some`
/// floor.
async fn resolve_device_identity(
    clock: &dyn taskboard_domain::Clock,
) -> Option<taskboard_sync_files::ids::DeviceId> {
    resolve_device_identity_at(crate::platform_dirs::data_dir()?.join("taskboard"), clock).await
}

/// The device-identity home for one boot (#1013): `Platform` is the
/// real binary's `<data>/taskboard` — the only arm the production
/// entry (`bootstrap`) passes; `At(dir)` is a suite's fixture
/// directory, so an in-process test never mints `device.json` in the
/// operator's real home.
pub enum BootIdentity {
    /// The platform data dir (`dirs::data_dir()/taskboard`).
    Platform,
    /// An explicit identity home (the test fixtures' tempdir).
    At(std::path::PathBuf),
}

impl BootIdentity {
    /// Resolves the identity home to a concrete directory: `Platform`
    /// fails typed (`DataDir` class) when the platform has no data
    /// dir; `At` is total.
    fn resolve_dir(&self) -> std::io::Result<std::path::PathBuf> {
        match self {
            BootIdentity::Platform => crate::platform_dirs::data_dir()
                .map(|dir| dir.join("taskboard"))
                .ok_or_else(|| {
                    std::io::Error::new(
                        std::io::ErrorKind::NotFound,
                        "no platform application-data directory",
                    )
                }),
            BootIdentity::At(dir) => Ok(dir.clone()),
        }
    }
}

/// The seam the boot path and the tests share: the explicit home wins
/// over the platform default.
async fn resolve_device_identity_at(
    data_dir: std::path::PathBuf,
    clock: &dyn taskboard_domain::Clock,
) -> Option<taskboard_sync_files::ids::DeviceId> {
    let device_json = data_dir.join("device.json");
    match taskboard_sync_files_nextcloud::device::load_or_create(&device_json, clock).await {
        Ok(identity) => {
            tracing::info!(device = %identity.device_id, "device identity resolved");
            Some(identity.device_id)
        }
        Err(err) => {
            // A corrupt identity file parks the files-sync actor later
            // (the fork guard); the engine still boots, authorless.
            tracing::warn!(?err, "device identity unusable; booting authorless");
            None
        }
    }
}

/// The identity the files-sync gate spawns with (the pure decision's
/// product).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilesSyncSpawnSpec {
    pub identity: taskboard_domain::ConnectorId,
    pub server_url: String,
    pub username: String,
}

/// The spawn gate (the `NextcloudModule::build_and_spawn` order):
/// resolve the device-identity file's home, resolve the credential
/// (ADR 0008 env escape unchanged), build the `WebDAV` transport, spawn
/// the actor. The status watch is created here; the receiver half
/// rides the returned pair for the app's status surface.
///
/// # Errors
///
/// [`FilesSyncGateError`]: credential resolution, client URL
/// rejection, or the data dir.
#[allow(clippy::too_many_arguments)] // the gate's injected seams, the Deck module's shape
async fn files_sync_spawn(
    spec: &FilesSyncSpawnSpec,
    identity_dir: std::path::PathBuf,
    credentials: Arc<dyn CredentialStore>,
    config: &AppConfig,
    system: broadcast::Sender<SystemEvent>,
    engine_reader: Arc<dyn taskboard_domain::SyncStateReader>,
    shared: Arc<arc_swap::ArcSwap<taskboard_domain::AppState>>,
    report_tx: tokio::sync::mpsc::Sender<taskboard_domain::UserDataReport>,
    board_reports: tokio::sync::mpsc::Sender<taskboard_domain::SyncReport>,
) -> Result<
    (
        JoinHandle<()>,
        tokio::sync::watch::Receiver<FilesSyncStatus>,
    ),
    FilesSyncGateError,
> {
    // The fixed home is `<data>/taskboard/device.json` (D-SF4); path
    // resolution stays app-side, the file IO is the transport crate's.
    // The identity itself was minted at boot (`resolve_device_identity`);
    // the actor's load arm finds the existing file — the create arm can
    // never fire here, a second mint is the fork condition. The home
    // rides in from the boot's [`BootIdentity`] — no platform
    // re-derivation here (#1013).
    let data_dir = identity_dir;
    tokio::fs::create_dir_all(&data_dir).await?;
    let device_json = data_dir.join("device.json");
    let password = credentials.load(&spec.server_url, &spec.username)?;
    if crate::config::url_is_cleartext(&spec.server_url) {
        tracing::warn!(
            server = %spec.server_url,
            "files sync over cleartext http; the app password travels unencrypted — prefer https"
        );
    }
    let (connect_timeout, read_timeout) = config.http_timeouts();
    let transport = WebDavFilesTransport::with_timeouts(
        &spec.server_url,
        &spec.username,
        password.expose(),
        connect_timeout,
        read_timeout,
    )?;
    let (join, status_rx) = spawn_files_sync_actor(
        transport,
        device_json,
        // The journal push side (DR-8 D-ES8): the published state
        // materialised per cycle; and the engine's user-data lane for
        // the import step (D-ES5).
        Arc::new(PublishedState::new(shared)),
        // The board lanes' state seam (chunk 5): the engine handle's
        // ADR-0005 read; and the fan-in SyncReport inbox, the files
        // actor being one more reporting actor beside the registry's.
        engine_reader,
        report_tx,
        board_reports,
        // The broadcast is the engine's system feed; the actor consumes
        // only `Shutdown` and publishes nothing on it.
        system,
        {
            let mut cfg = config.files_sync_config();
            cfg.connector = spec.identity.clone();
            cfg
        },
    );
    tracing::info!(identity = %spec.identity, "files-sync actor spawned");
    Ok((join, status_rx))
}

#[derive(Debug, thiserror::Error)]
pub enum FilesSyncGateError {
    /// The account's app password could not be resolved (ADR 0008's
    /// keyring/env/file stores).
    #[error("credential resolution failed")]
    Credential(#[from] CredentialError),
    /// The server URL was rejected by the transport client.
    #[error("files sync client construction failed")]
    Client(#[from] taskboard_sync_files_nextcloud::error::TransportError),
    /// The platform data dir is missing or uncreatable.
    #[error("device identity directory unavailable")]
    DataDir(#[from] std::io::Error),
}

impl From<FilesSyncGateError> for BootstrapError {
    fn from(err: FilesSyncGateError) -> Self {
        match err {
            FilesSyncGateError::Credential(source) => Self::FilesSyncCredential(source),
            FilesSyncGateError::Client(source) => Self::FilesSyncClient(source),
            FilesSyncGateError::DataDir(source) => Self::FilesSyncDataDirIo(source),
        }
    }
}

/// Bootstrap failure classes, typed end to end.
#[derive(Debug, thiserror::Error)]
pub enum BootstrapError {
    /// The config was rejected by validation.
    #[error("configuration rejected")]
    Config(#[from] ConfigError),
    /// Credential resolution failed.
    #[error("credential resolution failed")]
    Credential(#[from] CredentialError),
    /// The database could not be opened.
    #[error("storage open failed")]
    Storage(#[from] taskboard_storage_sqlite::OpenError),
    /// The database directory could not be created.
    #[error("storage directory could not be created")]
    StorageDir(#[source] std::io::Error),
    /// The instance lock sidecar could not be opened or written.
    #[error("instance lock could not be acquired")]
    LockIo(#[source] std::io::Error),
    /// The state engine failed to boot (hydration).
    #[error("state engine failed to start")]
    Engine(#[from] taskboard_state::EngineStartupError),
    /// The Deck client rejected the server URL.
    #[error("deck client construction failed")]
    Client(#[from] taskboard_sync_nextcloud::DeckError),
    /// The files-sync transport's credential could not be resolved at
    /// the spawn gate (distinct from the connector's: the user enabled
    /// `[files_sync]`, so the boot fails loudly — D-SF18's "credentials
    /// resolve" conjunct).
    #[error("files sync credential resolution failed")]
    FilesSyncCredential(#[source] CredentialError),
    /// The files-sync transport rejected the server URL.
    #[error("files sync client construction failed")]
    FilesSyncClient(#[from] taskboard_sync_files_nextcloud::error::TransportError),
    /// The platform has no application-data directory for the device
    /// identity file.
    #[error("no application data directory for the device identity")]
    FilesSyncDataDir,
    /// The device-identity directory could not be created.
    #[error("device identity directory could not be created")]
    FilesSyncDataDirIo(#[source] std::io::Error),
    /// The pre-attach binding walk could not read the persisted state.
    #[error("storage read failed")]
    StorageRead(#[source] taskboard_domain::persistence::RepositoryError),
    /// A persisted board binding names a connector that is not in the
    /// configured set (D-BF5, loud at attach): the board would sit bound
    /// with no owning actor, never synced. The fix is config — add the
    /// connector or unbind the board — never a silent orphan.
    #[error("a persisted binding names an unconfigured connector")]
    OrphanedConnectorBinding {
        /// The connector name no config entry minted.
        connector: taskboard_domain::ConnectorId,
        /// The bound board left without an owner.
        board: taskboard_domain::BoardId,
    },
    /// Another taskboard instance already holds this database.
    #[error("another taskboard instance holds this database")]
    InstanceLocked {
        /// The locked database path.
        db: PathBuf,
        /// The holder PID recorded in the lock sidecar (best-effort,
        /// diagnostic only).
        holder_pid: Option<u32>,
    },
}

/// One registry entry: the connector's config-minted id (the registry
/// key — named routing and the authority's membership), its inbox
/// sender (the pair-mate of the receiver its module spawned with), and
/// its join handle.
struct SyncActor {
    id: taskboard_domain::ConnectorId,
    commands: mpsc::Sender<SyncCommand>,
    join: JoinHandle<()>,
}

/// The cloneable connector-lifecycle capability (round-1 chunk 3,
/// DEV-1): attach/detach/registry-query over the *shared* registry,
/// engine, reports fan-in, and authority — everything the connector
/// actors need, none of the process-shell ownership (storage, lock,
/// shutdown). The UI settings request handler runs in a spawned task
/// and cannot borrow `&App`; `Arc<App>` + `try_unwrap` would put
/// graceful shutdown at the mercy of task-drop timing, so this split
/// (process shell vs connector lifecycle) is the seam. Bodies moved
/// verbatim from `App` (every REPL/CLI/daemon call site untouched —
/// the `App` methods are one-line delegates now).
#[derive(Clone)]
pub struct ConnectorControl {
    connectors: Arc<std::sync::Mutex<Vec<SyncActor>>>,
    engine: EngineHandle,
    reports: mpsc::Sender<SyncReport>,
    system: broadcast::Sender<SystemEvent>,
    actor_config: taskboard_sync_nextcloud::SyncActorConfig,
    shutdown_timeout_secs: u64,
    authority: crate::authority::AuthorityHandle,
}

impl ConnectorControl {
    /// Assembles the handle over the booted graph's shared halves
    /// (bootstrap's construction site; `App::connector_control` hands
    /// out clones).
    fn new(
        connectors: Arc<std::sync::Mutex<Vec<SyncActor>>>,
        engine: EngineHandle,
        reports: mpsc::Sender<SyncReport>,
        system: broadcast::Sender<SystemEvent>,
        actor_config: taskboard_sync_nextcloud::SyncActorConfig,
        shutdown_timeout_secs: u64,
        authority: crate::authority::AuthorityHandle,
    ) -> Self {
        Self {
            connectors,
            engine,
            reports,
            system,
            actor_config,
            shutdown_timeout_secs,
            authority,
        }
    }

    /// Whether any connector is registered — moved verbatim from
    /// `App::connector_attached`.
    ///
    /// # Panics
    ///
    /// Only if the connector-lifecycle mutex is poisoned by a panic while
    /// held (unreachable: the critical sections never panic).
    #[must_use]
    pub fn connector_attached(&self) -> bool {
        !self.connectors.lock().expect("connector lock").is_empty()
    }

    /// The named lookup for any targeted send (design §3.3 option (b)'s
    /// accessor): the connector's inbox sender when the name is
    /// registered, else `None`. The routing table is the registry; the
    /// engine fan-out stays broadcast-only.
    ///
    /// # Panics
    ///
    /// Only if the connector-lifecycle mutex is poisoned by a panic
    /// while held (unreachable: the critical sections never panic).
    #[must_use]
    pub fn connector_commands(
        &self,
        id: &taskboard_domain::ConnectorId,
    ) -> Option<mpsc::Sender<SyncCommand>> {
        self.connectors
            .lock()
            .expect("connector lock")
            .iter()
            .find(|actor| &actor.id == id)
            .map(|actor| actor.commands.clone())
    }

    /// Named detach (D5-7): stops only the named connector — the
    /// session/settings swap uses it so a second live connector
    /// survives the rewrite of the default entry. Unknown name ⇒
    /// [`DetachOutcome::NoConnector`] (idempotent). Moved verbatim from
    /// `App::detach_connector_named`.
    ///
    /// # Panics
    ///
    /// Only if the connector-lifecycle mutex is poisoned by a panic
    /// while held (unreachable: the critical sections never panic).
    pub async fn detach_connector_named(
        &self,
        id: &taskboard_domain::ConnectorId,
    ) -> DetachOutcome {
        // One lock scope for the lookup and the removal: the position is
        // never stale (a concurrent attach/detach cannot slip between).
        let actor = {
            let mut registry = self.connectors.lock().expect("connector lock");
            registry
                .iter()
                .position(|actor| &actor.id == id)
                .map(|position| registry.remove(position))
        };
        let Some(actor) = actor else {
            tracing::info!(connector = %id, "detach: no connector under that name");
            return DetachOutcome::NoConnector;
        };
        let timeout = Duration::from_secs(self.shutdown_timeout_secs);
        let aborted = stop_actor(actor, timeout).await;
        // Registry hook: the membership shrinks.
        self.authority.detach(id);
        if aborted {
            DetachOutcome::TimedOut
        } else {
            tracing::info!(connector = %id, "detach: connector dropped");
            DetachOutcome::Detached
        }
    }

    /// Attaches a fresh sync connector under `name` (the registry key;
    /// the mirror of [`ConnectorControl::detach_connector_named`]):
    /// guards the name, rewires the engine's nudge registry (push + FIFO
    /// ack), spawns the actor over a fresh command pair and a clone of
    /// the permanently parked reports sender, and registers it. The
    /// actor derives its board set from the persisted bindings tagged
    /// `name` and fires its first cycle immediately; awaiting settling
    /// (bounded, offline-first) is the caller's job, not the primitive's.
    /// Moved verbatim from `App::attach_connector`.
    ///
    /// # Errors
    ///
    /// [`AttachError::ConnectorNameInUse`] when `name` is already
    /// registered (detach first — re-attach after detach is permitted);
    /// [`AttachError::Engine`] when the engine could not take the push;
    /// [`AttachError::Draining`] when it declined one (a raced shutdown).
    ///
    /// # Panics
    ///
    /// Only if the connector-lifecycle mutex is poisoned by a panic
    /// while held (unreachable: the critical sections never panic).
    pub async fn attach_connector(
        &self,
        name: taskboard_domain::ConnectorId,
        client: DeckClient,
    ) -> Result<(), AttachError> {
        // 1. Guard: the name is free (lock released at the statement's
        //    end — never across the awaits below).
        if let Err(err) = ensure_name_free(&self.connectors, &name) {
            tracing::info!(connector = %name, "attach: refused, the name is in use");
            return Err(err);
        }

        // 2. Fresh command pair for the new actor (the boot pair belongs
        //    to the boot actor; a detached one is dead).
        let (commands, commands_rx) = mpsc::channel(SYNC_COMMAND_CAPACITY);

        // 3. Engine rewire: push + ack (FIFO — nudges fan out to this
        //    sender from the ack onward).
        let receipt = match self.engine.attach_connector(commands.clone()).await {
            Ok(receipt) => receipt,
            Err(err) => {
                tracing::warn!("attach: the state engine is unavailable");
                return Err(AttachError::Engine(err));
            }
        };
        match receipt {
            AttachReceipt::Attached => {}
            AttachReceipt::Draining => {
                tracing::info!("attach: declined, the engine is draining");
                return Err(AttachError::Draining);
            }
        }

        // 4. Spawn over the fan-in clone, tagged with the registered
        //    name (D-7: the attach path holds a ceremony-built client;
        //    the module factory is the boot path's constructor).
        let join = spawn_sync_actor(
            name.clone(),
            client,
            Arc::new(self.engine.clone()) as Arc<dyn SyncStateReader>,
            commands_rx,
            self.reports.clone(),
            self.system.clone(),
            self.actor_config.clone(),
        );

        // 5. Register — the vacancy may have been lost to a concurrent
        //    attach while the engine ack was in flight; the refused
        //    actor is unwound outside the lock (the engine's now-dead
        //    entry self-prunes on the next fan-out).
        let timeout = Duration::from_secs(self.shutdown_timeout_secs);
        let actor = SyncActor {
            id: name.clone(),
            commands,
            join,
        };
        if let Some(unwound) = try_register(&self.connectors, actor) {
            tracing::info!(connector = %name, "attach: the name was taken while the engine ack was in flight; unwinding");
            stop_actor(unwound, timeout).await;
            return Err(AttachError::ConnectorNameInUse(name));
        }
        // Registry hook: membership grows; a set that was
        // all-down-nonempty closes loudly.
        self.authority.attach(&name);
        tracing::info!(connector = %name, "attach: connector attached");
        Ok(())
    }
}

/// A running taskboard core. Not `Clone` — the shutdown sequence
/// consumes it exactly once.
pub struct App {
    /// The resolved, validated configuration.
    pub config: AppConfig,
    /// The state engine handle.
    pub engine: EngineHandle,
    /// The system broadcast (the engine and the sync actor's events).
    pub system: broadcast::Sender<SystemEvent>,
    /// The attached sync connectors (WI-J widened WI-H's
    /// `Option<SyncActor>` slot). The v1 invariant is length ≤ 1,
    /// enforced by [`ConnectorControl::attach_connector`]'s guard and by
    /// bootstrap (zero or one at boot). Lifecycle bookkeeping only — the
    /// mutex is never held across `.await`, and actor messaging stays
    /// the typed `mpsc` `SyncCommand` channel (AGENTS §3). Shared with
    /// the [`ConnectorControl`] handle (round-1 DEV-1) so the request
    /// forwarder's spawned task can drive the connector lifecycle
    /// without an `App` reference.
    connectors: Arc<std::sync::Mutex<Vec<SyncActor>>>,
    /// The cloneable connector-lifecycle capability (round-1 DEV-1):
    /// the seam the UI settings forwarder holds.
    control: ConnectorControl,
    /// The twin of the engine's permanent reports receiver (design
    /// §4.2.3): every attached actor spawns with a `clone()`, N actors
    /// sharing one fan-in inbox, so the engine's select loop needs no
    /// `reports_open` juggling. Parking a *sender* is semantically inert
    /// (an empty open channel never fires `recv()`) — but it is the last
    /// thing holding the linger-drain open, so [`App::shutdown`] drops
    /// it before the engine join or the drain deadlocks.
    reports: mpsc::Sender<SyncReport>,
    storage: StorageHandle,
    storage_join: JoinHandle<()>,
    engine_join: JoinHandle<()>,
    escalation_join: JoinHandle<()>,
    /// The pomodoro focus-session runtime (#496): `None` while the mode
    /// is disabled or the run mode is kiosk (the spawn decision, D-F13).
    /// Lifecycle bookkeeping only — the task exits on the engine
    /// broadcast's close, exactly like the escalation driver.
    pub focus_join: Option<JoinHandle<()>>,
    /// The files-sync transport actor (DR-8 chunk 2): `None` while
    /// `[files_sync]` is off or unspawnable. Lifecycle bookkeeping —
    /// the actor exits on the Shutdown broadcast (D-FT8's broadcast
    /// posture), the bounded join below only bounds a wedged task.
    files_sync_join: Option<JoinHandle<()>>,
    /// The files-sync status watch's receiver (chunk 4's surface
    /// consumes it); lives as long as the process otherwise.
    pub files_sync_status: Option<watch::Receiver<FilesSyncStatus>>,
    notifier_join: JoinHandle<()>,
    /// The all-down network authority's hooks (DF-7): the attach/
    /// detach registry hooks and the broadcast sender for its global
    /// emissions. The task itself is `authority_join`.
    authority: crate::authority::AuthorityHandle,
    authority_join: JoinHandle<()>,
    /// The per-database instance lock, held for the process lifetime.
    _lock: InstanceLock,
    /// The delivery-health watch's receiver half (round-3 chunk 7,
    /// D31): handed to the UI at mount — the status-bar chip drains it
    /// beside the two broadcasts. Cloneable (the watch half pattern);
    /// the tracker's half dies with the notifier consumer.
    pub delivery_health: watch::Receiver<DeliveryHealth>,
    /// The audio-posture watch's receiver half (ruling 37a, #1322):
    /// the delivery-health lane's twin — handed to the UI at mount
    /// beside the health lane; the chip, the Settings caption, and the
    /// `StatusPanel` row drain it. Cloneable (the watch half pattern);
    /// the sender half lives in the mounted chime (`LiveChime`), whose
    /// re-adjudications re-publish.
    pub audio_posture: watch::Receiver<taskboard_ui_slint::presentation::AudioPosture>,
    /// The process's one chime arc (ruling 36a, #1703 — the mount
    /// bundle's arc half): the escalation driver and the focus
    /// boundaries share it at boot; the Test chime lane consumes it
    /// through the request forwarder's workspace.
    pub chime: Arc<dyn crate::escalation::ChimeSink>,
    /// The boot-computed connector-owner set (D-BF5 enforcement point
    /// 2): the configured module connectors plus `files-sync`'s id when
    /// `[files_sync]` is enabled. Computed once at boot; consumers of
    /// the boot-pull settle predicate hand it back in verbatim — the
    /// app layer never re-derives config ownership (#1120).
    pub connector_owners: std::collections::BTreeSet<taskboard_domain::ConnectorId>,
    /// The config watcher's seed (#2267): the boot's own merge-inputs
    /// capture — the explicit roam map the boot decode saw, `None` on
    /// read failure — taken at the settings-seed block so no `.await`
    /// sits between the boot's read and the seed.
    /// [`bootstrap::spawn_config_watcher`] hands it to the watcher
    /// actor, whose first reload pass diffs against the file as the
    /// boot decoded it; a foreign edit landing after the capture (the
    /// whole boot tail included) still publishes.
    config_watcher_seed:
        Option<std::collections::BTreeMap<String, taskboard_domain::RoamingSettingValue>>,
}

impl std::fmt::Debug for App {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("App")
            .field("config", &self.config)
            .finish_non_exhaustive()
    }
}

impl App {
    /// The cloneable connector-lifecycle handle (round-1 DEV-1): the
    /// seam the spawned request forwarder holds — cheap to clone, no
    /// `App` reference, no shutdown ownership.
    #[must_use]
    pub fn connector_control(&self) -> ConnectorControl {
        self.control.clone()
    }

    /// Whether the sync connector is still attached (WI-H): `false`
    /// under `standalone` or after [`App::detach_connector`]. The
    /// daemon-side `status` answer reports it so a detached daemon does
    /// not masquerade as a syncing one. A one-line delegate onto the
    /// [`ConnectorControl`] body (round-1 DEV-1: moved verbatim).
    ///
    /// # Panics
    ///
    /// Only if the connector-lifecycle mutex is poisoned by a panic while
    /// held (unreachable: the critical sections never panic).
    #[must_use]
    pub fn connector_attached(&self) -> bool {
        self.control.connector_attached()
    }

    /// Connector-only detach (WI-H option b): takes the sync actor out,
    /// sends it `SyncCommand::Detach` (graceful — an in-flight cycle
    /// completes first, decision D4), and joins it bounded by the
    /// configured `shutdown_timeout_secs` (abort at the budget — the
    /// credential dies with the task either way). Idempotent: a
    /// `standalone` core or an already-detached one answers
    /// [`DetachOutcome::NoConnector`]. Post-detach, the engine's registry
    /// entry feeds a closed receiver, so its next fan-out prunes it and
    /// `RequestSync` answers `NoOp`; the engine keeps serving local
    /// edits.
    ///
    /// # Panics
    ///
    /// Only if the connector-lifecycle mutex is poisoned by a panic
    /// while held (unreachable: the critical sections never panic).
    pub async fn detach_connector(&self) -> DetachOutcome {
        let actors: Vec<SyncActor> = self
            .connectors
            .lock()
            .expect("connector lock")
            .drain(..)
            .collect();
        if actors.is_empty() {
            tracing::info!("detach: no connector attached");
            return DetachOutcome::NoConnector;
        }
        let timeout = Duration::from_secs(self.config.app.shutdown_timeout_secs);
        let mut aborted = false;
        for actor in actors {
            let id = actor.id.clone();
            aborted |= stop_actor(actor, timeout).await;
            // Registry hook: the membership shrinks; a drain to an
            // empty set (the standalone world) stays silent.
            self.authority.detach(&id);
        }
        if aborted {
            DetachOutcome::TimedOut
        } else {
            tracing::info!("detach: connector dropped");
            DetachOutcome::Detached
        }
    }

    /// The named lookup for any targeted send (design §3.3 option (b)'s
    /// accessor): the connector's inbox sender when the name is
    /// registered, else `None`. The routing table is the registry; the
    /// engine fan-out stays broadcast-only.
    ///
    /// # Panics
    ///
    /// Only if the connector-lifecycle mutex is poisoned by a panic
    /// while held (unreachable: the critical sections never panic).
    #[must_use]
    pub fn connector_commands(
        &self,
        id: &taskboard_domain::ConnectorId,
    ) -> Option<mpsc::Sender<SyncCommand>> {
        self.connectors
            .lock()
            .expect("connector lock")
            .iter()
            .find(|actor| &actor.id == id)
            .map(|actor| actor.commands.clone())
    }

    /// Named detach (D5-7, the named registry's mirror of
    /// [`App::detach_connector`]): stops only the named connector — the
    /// session swap uses it so a second live connector survives the
    /// rewrite of the default entry. Unknown name ⇒
    /// [`DetachOutcome::NoConnector`] (idempotent). A one-line delegate
    /// onto the [`ConnectorControl`] body (round-1 DEV-1: moved
    /// verbatim).
    ///
    /// # Panics
    ///
    /// Only if the connector-lifecycle mutex is poisoned by a panic
    /// while held (unreachable: the critical sections never panic).
    pub async fn detach_connector_named(
        &self,
        id: &taskboard_domain::ConnectorId,
    ) -> DetachOutcome {
        self.control.detach_connector_named(id).await
    }

    /// Attaches a fresh sync connector under `name` (the registry key;
    /// the mirror of [`App::detach_connector_named`]). A one-line
    /// delegate onto the [`ConnectorControl`] body (round-1 DEV-1:
    /// moved verbatim).
    ///
    /// # Errors
    ///
    /// [`AttachError::ConnectorNameInUse`] when `name` is already
    /// registered (detach first — re-attach after detach is permitted);
    /// [`AttachError::Engine`] when the engine could not take the push;
    /// [`AttachError::Draining`] when it declined one (a raced shutdown).
    ///
    /// # Panics
    ///
    /// Only if the connector-lifecycle mutex is poisoned by a panic
    /// while held (unreachable: the critical sections never panic).
    pub async fn attach_connector(
        &self,
        name: taskboard_domain::ConnectorId,
        client: DeckClient,
    ) -> Result<(), AttachError> {
        self.control.attach_connector(name, client).await
    }

    /// The graceful shutdown sequence (ADR 0008 §5): bounded engine
    /// flush (abandoned with one warning at the budget) → `Shutdown`
    /// broadcast → bounded sync-actor join (abort at the timeout) →
    /// bounded engine join (abort as last resort) → drop the storage
    /// handle and bound its join. Every await in the sequence is
    /// budgeted; never panics.
    ///
    /// # Errors
    ///
    /// Never fails; the outcome reports whether the sync actor had to be
    /// aborted.
    ///
    /// # Panics
    ///
    /// Only if the connector-lifecycle mutex is poisoned by a panic while
    /// held (unreachable: the critical sections never panic).
    pub async fn shutdown(self) -> ShutdownOutcome {
        // Destructure up front: the parked reports sender's drop below
        // is structural, not something a field-access cleanup can
        // reorder by accident.
        let App {
            config,
            engine,
            system,
            connectors,
            control,
            reports,
            storage,
            storage_join,
            engine_join,
            escalation_join,
            focus_join,
            files_sync_join,
            notifier_join,
            authority_join,
            authority: _,
            // The files-sync status lane dies with the process; the
            // UI-facing consumer (chunk 4) clones before shutdown.
            files_sync_status: _,
            _lock,
            // The health lane dies with the process (or the UI's
            // clone outlives the shutdown tail harmlessly — a closed
            // watch reads the last snapshot).
            delivery_health: _,
            // The audio-posture lane dies with the process (the
            // delivery-health twin; a closed watch reads the last
            // snapshot).
            audio_posture: _,
            // The chime arc dies with the process (the escalation
            // driver holds its own clone, retired above).
            chime: _,
            // Bookkeeping only: no owner set is consulted at teardown.
            connector_owners: _,
            // The watcher's seed map is inert bookkeeping: the actor
            // holds its own clone; teardown consults nothing.
            config_watcher_seed: _,
        } = self;
        let timeout = Duration::from_secs(config.app.shutdown_timeout_secs);
        tracing::info!("shutdown: flushing the engine");
        // Bounded (F9-02): a wedged engine (an envelope parked inside a
        // storage apply) abandons the flush at the budget instead of
        // hanging the whole shutdown ahead of the bounded joins.
        flush_bounded(&engine, timeout).await;
        tracing::info!("shutdown: broadcasting Shutdown");
        // No live receivers is fine (engine-only setups in tests).
        let _ = system.send(SystemEvent::Shutdown);

        // Bound the lock to the drain: the guard must never span a
        // join's `.await`.
        let actors: Vec<SyncActor> = connectors
            .lock()
            .expect("connector lock")
            .drain(..)
            .collect();
        let mut actor_aborted = false;
        for actor in actors {
            actor_aborted |= stop_actor(actor, timeout).await;
        }

        // The authority exited on the Shutdown broadcast long before;
        // the bounded join only bounds a wedged task. Ordering: actors
        // → authority → reports drop → engine (D5-13). Each bounded
        // join's budget fact is aggregated: any abort at the budget is
        // a degraded drain (design D-6's exit-code contract).
        let authority_budget_hit = join_bounded(authority_join, timeout, "authority").await;

        // The control handle holds clones of the reports sender and the
        // engine handle; it dies here so the ordering contract below
        // holds (any stray control clone outliving shutdown degrades to
        // the engine join's bounded abort, never a hang forever).
        drop(control);

        // THE ordering contract: App is the last holder of the reports
        // inbox's parked sender — every actor's clone died with its join
        // above — so this drop is what closes the reports channel and
        // lets the engine's linger-drain finish. Keeping the sender past
        // this point would hang the engine join to its bounded abort.
        drop(reports);

        let engine_budget_hit = join_bounded(engine_join, timeout, "state engine").await;

        // The driver exits on the engine broadcast's close (D-10): the
        // engine task's senders died with its join above, and this drop
        // closes the channel — the parked driver's park answers
        // `Closed` and it exits before the bounded join below (which
        // only bounds a wedged task).
        drop(engine);

        // By here the engine broadcast is closed; the parked driver has
        // already exited.
        let escalation_budget_hit =
            join_bounded(escalation_join, timeout, "escalation driver").await;

        // The focus runtime exits on the same broadcast's close; the
        // bounded join only bounds a wedged task (the escalation join's
        // shape). `None` while the mode is off or kiosk.
        let focus_budget_hit = if let Some(focus_join) = focus_join {
            join_bounded(focus_join, timeout, "focus runtime").await
        } else {
            false
        };

        // The files-sync actor exits on the same broadcast (the
        // Shutdown-only posture); the bounded join only bounds a
        // wedged task. `None` while the feature is off.
        let files_sync_budget_hit = if let Some(files_sync_join) = files_sync_join {
            join_bounded(files_sync_join, timeout, "files sync actor").await
        } else {
            false
        };

        // The consumer exits on its own once the engine's exit closed
        // the channel; the bounded join only bounds a wedged sink.
        let notifier_budget_hit = join_bounded(notifier_join, timeout, "notifier").await;

        tracing::info!("shutdown: stopping the storage actor");
        drop(storage);
        // Bounded like its five sibling joins (F9-03): a wedged storage
        // actor is exactly as much a degraded drain as a wedged notifier.
        let storage_budget_hit = join_bounded(storage_join, timeout, "storage actor").await;
        tracing::info!(actor_aborted, "shutdown complete");
        ShutdownOutcome {
            actor_aborted,
            budget_hit: authority_budget_hit
                | engine_budget_hit
                | escalation_budget_hit
                | focus_budget_hit
                | files_sync_budget_hit
                | notifier_budget_hit
                | storage_budget_hit,
        }
    }
}

/// Result of the graceful shutdown sequence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShutdownOutcome {
    /// The sync actor was aborted at the timeout instead of joining.
    pub actor_aborted: bool,
    /// Any other bounded join (authority, state engine, escalation
    /// driver, notifier, storage actor) aborted at the timeout instead
    /// of joining.
    pub budget_hit: bool,
}

impl ShutdownOutcome {
    /// The degraded-drain predicate (design D-6's exit-code contract,
    /// in exactly one place): any bounded join aborted at its budget.
    /// The IPC/web server drains' budget fact reaches the exit decision
    /// through [`exit_if_degraded`]'s `server_budget_hit` parameter —
    /// the two join types predate the outcome type.
    #[must_use]
    pub fn degraded(&self) -> bool {
        self.actor_aborted || self.budget_hit
    }
}

/// The daemon-shutdown tail found a second strong reference to the
/// core: the owned graceful sequence cannot run. The two
/// ownership-free salvage steps (engine flush + `Shutdown` broadcast)
/// have already been performed when this is returned.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
#[error("the core is still shared at daemon shutdown")]
pub struct CoreStillShared {
    /// Advisory strong-refcount observed at detection — evidence for
    /// the log line, not a lock: by the time it is read, other
    /// references may already have dropped.
    pub strong_refs: usize,
}

/// Outcome of [`App::detach_connector`] (WI-H).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetachOutcome {
    /// The sync actor acknowledged the detach and joined within the
    /// budget; the credential is destroyed.
    Detached,
    /// No connector existed to detach (`standalone` core, or already
    /// detached) — idempotent success.
    NoConnector,
    /// The actor missed the join budget and was aborted; the credential
    /// died with the task either way.
    TimedOut,
}

/// Typed attach refusals (the app layer's naming policy lives here,
/// not in the engine).
#[derive(Debug, thiserror::Error)]
pub enum AttachError {
    /// A connector under this name is already registered (detach first —
    /// re-attach after detach is permitted). The payload names the
    /// offender (the guard that was the count-≤-1 `AlreadyAttached`,
    /// same refusal, named — design §3.3).
    #[error("a connector is already attached")]
    ConnectorNameInUse(taskboard_domain::ConnectorId),
    /// The state engine could not take the push (stopped).
    #[error("state engine unavailable")]
    Engine(#[from] taskboard_state::AttachError),
    /// The state engine declined the push (draining — a raced shutdown).
    #[error("state engine is shutting down")]
    Draining,
    /// A module's credential resolution failed (the boot loop maps this
    /// onto [`BootstrapError::Credential`] — wrapped, not duplicated).
    #[error("credential resolution failed")]
    Credential(#[from] CredentialError),
    /// A module's Deck client rejected the server URL (the boot loop maps
    /// this onto [`BootstrapError::Client`]).
    #[error("deck client construction failed")]
    Client(#[from] taskboard_sync_nextcloud::DeckError),
}

/// The name-free half of the attach guard, checked before anything
/// spawns (the registration re-check in [`App::attach_connector`]
/// closes the concurrent-caller race).
fn ensure_name_free(
    connectors: &std::sync::Mutex<Vec<SyncActor>>,
    name: &taskboard_domain::ConnectorId,
) -> Result<(), AttachError> {
    if connectors
        .lock()
        .expect("connector lock")
        .iter()
        .any(|actor| &actor.id == name)
    {
        Err(AttachError::ConnectorNameInUse(name.clone()))
    } else {
        Ok(())
    }
}

/// Atomically registers `actor` if its name is still free — the
/// re-check and the push share one lock acquisition, closing the
/// concurrent-caller race the pre-spawn [`ensure_name_free`] leaves
/// open. Returns the actor back when the name was taken; the caller
/// owns stopping it.
fn try_register(
    connectors: &std::sync::Mutex<Vec<SyncActor>>,
    actor: SyncActor,
) -> Option<SyncActor> {
    let mut registry = connectors.lock().expect("connector lock");
    if registry.iter().any(|registered| registered.id == actor.id) {
        Some(actor)
    } else {
        registry.push(actor);
        None
    }
}

/// Stops one connector actor: sends it `SyncCommand::Detach` (graceful
/// — an in-flight cycle completes first), then joins it bounded (abort
/// at the budget). Returns whether the join had to abort.
async fn stop_actor(actor: SyncActor, timeout: Duration) -> bool {
    if actor.commands.send(SyncCommand::Detach).await.is_err() {
        // The actor already exited on its own (e.g. a Shutdown
        // broadcast): the connector is gone all the same.
        tracing::info!("sync actor already gone");
    }
    join_bounded(actor.join, timeout, "sync actor").await
}

/// Awaits a join handle with a deadline; on timeout aborts and reaps.
async fn join_bounded(join: JoinHandle<()>, timeout: Duration, what: &str) -> bool {
    let mut join = join;
    match tokio::time::timeout(timeout, &mut join).await {
        Ok(result) => {
            if let Err(join_err) = result {
                tracing::warn!(actor = what, ?join_err, "actor join returned an error");
            }
            false
        }
        Err(_elapsed) => {
            tracing::warn!(actor = what, "join timed out; aborting");
            join.abort();
            let _ = join.await;
            true
        }
    }
}

/// Wires the full graph and spawns every actor onto the current runtime.
///
/// Spawn order: storage actor → state engine → sync actor. Failing steps
/// abort with typed errors and leak nothing: the only mid-sequence
/// failure is engine hydration, whose cleanup drops the storage handle
/// and joins its actor.
///
/// # Errors
///
/// [`BootstrapError`] — typed, see the variant docs.
#[allow(clippy::result_large_err)] // the error is constructed once at boot
#[allow(clippy::too_many_lines)] // one wiring sequence, kept flat for review
pub async fn bootstrap(
    config: AppConfig,
    credentials: Arc<dyn CredentialStore>,
    notifier_sink: Arc<dyn NotificationSink>,
    posture: crate::ui::FrontendPosture,
) -> Result<App, BootstrapError> {
    bootstrap_in(
        config,
        credentials,
        notifier_sink,
        BootIdentity::Platform,
        posture,
    )
    .await
}

/// [`bootstrap`] with an explicit device-identity home (#1013): the
/// test fixtures' seam — `BootIdentity::At(fixture_dir)` keeps every
/// in-process boot out of the operator's real home. The production
/// entry passes `BootIdentity::Platform` and nothing else changes.
///
/// # Errors
///
/// [`BootstrapError`] — typed, see the variant docs.
#[allow(clippy::result_large_err)] // the error is constructed once at boot
pub async fn bootstrap_in(
    config: AppConfig,
    credentials: Arc<dyn CredentialStore>,
    notifier_sink: Arc<dyn NotificationSink>,
    identity: BootIdentity,
    posture: crate::ui::FrontendPosture,
) -> Result<App, BootstrapError> {
    // The boot's state machine is boxed at the boundary (the #1944
    // boxing precedent): the whole wiring sequence's future is a large
    // type, and a deep poll caller (a one-shot verb's dispatch future,
    // a test harness nesting twenty boots) otherwise pays its
    // debug-codegen spills on the poll stack — measured overflowing the
    // test-thread stack in the one-shot dispatch parity probe. One
    // box per boot; nothing else changes.
    Box::pin(bootstrap_in_inner(
        config,
        credentials,
        notifier_sink,
        identity,
        posture,
    ))
    .await
}

#[allow(clippy::too_many_arguments)] // the boot's own wiring sequence
#[allow(clippy::result_large_err)] // the error is constructed once at boot
async fn bootstrap_in_inner(
    config: AppConfig,
    credentials: Arc<dyn CredentialStore>,
    notifier_sink: Arc<dyn NotificationSink>,
    identity: BootIdentity,
    posture: crate::ui::FrontendPosture,
) -> Result<App, BootstrapError> {
    // The module list derives from the legacy scalar config
    // (synthesis-of-one; the loop body below is the seam a second
    // connector kind plugs into — a match arm, nothing else).
    let specs = crate::connectors::configured_connectors(&config)?;
    let modules: Vec<Arc<dyn crate::connectors::ConnectorModule>> = specs
        .iter()
        .map(|spec| match spec.backend {
            SyncBackend::Nextcloud => {
                let (connect_timeout, read_timeout) = config.http_timeouts();
                Arc::new(crate::connectors::NextcloudModule::new(
                    spec.name.clone(),
                    spec.server_url.clone(),
                    spec.username.clone(),
                    credentials.clone(),
                    connect_timeout,
                    read_timeout,
                )) as Arc<dyn crate::connectors::ConnectorModule>
            }
            // The synthesis never yields a standalone spec; a module list
            // built by hand (tests) simply never contains one.
            SyncBackend::Standalone => unreachable!("standalone synthesizes no connector"),
        })
        .collect();
    bootstrap_with_modules(
        config,
        credentials,
        notifier_sink,
        modules,
        identity,
        posture,
    )
    .await
}

/// The boot-time notifier sink: `[reminders] sink` resolved against
/// the *frontend posture's* effective mode (D-R13 via ruling 36a,
/// #1703 — the delivery matrix follows the frontend actually running,
/// not the config's `[app] mode` deployment fact; a bare-launched
/// desktop GUI under the daemon-default config resolves Desktop). One
/// `Arc` per process — the consumer holds it for its lifetime; no live
/// swap exists (D-R13; the live *choice* reroute rides the
/// `LiveNotificationSink` wrapper at the mount site). The resolution
/// matrix behavior is owned by `notifications::resolve_sink`'s tests;
/// this glue adds the `Arc` and nothing else. Fence: the D-R13 matrix
/// is the resolution authority; DR-3 chunk 1 owns settlement; the
/// round-3 chunk-7 additions (observer, probe, health) hang off this
/// glue without altering resolution.
#[must_use]
pub fn resolve_notifier_sink(
    config: &AppConfig,
    posture: crate::ui::FrontendPosture,
) -> Arc<dyn NotificationSink> {
    match crate::notifications::resolve_sink(
        config.reminders.sink,
        crate::ui::effective_mode(posture),
    ) {
        crate::notifications::SinkKind::Desktop => {
            Arc::new(crate::notifications::DesktopSink::default())
        }
        crate::notifications::SinkKind::Log => Arc::new(crate::notifications::LogSink),
    }
}

#[cfg(test)]
mod notifier_sink_posture_tests {
    use super::resolve_notifier_sink;
    use crate::config::AppConfig;
    use crate::ui::FrontendPosture;

    /// The posture-aware boot resolution (US-60's seam half): under one
    /// and the same daemon-default config, the running frontend decides
    /// the leg — a desktop GUI resolves the Desktop sink (the #236
    /// trap's fix), a headless lifecycle keeps the log trail. The
    /// concrete leg is identified through the sinks' `Debug` rendering
    /// (a type identity, never a message/status/label text).
    #[test]
    fn resolve_notifier_sink_follows_the_posture() {
        let mut config = AppConfig::default();
        config.app.mode = crate::config::AppMode::Daemon;
        let desktop = resolve_notifier_sink(&config, FrontendPosture::DesktopUi);
        assert!(
            format!("{desktop:?}").starts_with("DesktopSink"),
            "DesktopUi posture resolves the desktop leg under the daemon config"
        );
        let headless = resolve_notifier_sink(&config, FrontendPosture::Headless);
        assert!(
            format!("{headless:?}").starts_with("LogSink"),
            "Headless posture keeps the log trail under the same config"
        );
    }
}

/// One boot-time server probe's answer (round-3 chunk 7, D31):
/// structural, so the unit tests stay bus-free — the production call
/// site logs, the enum is what the tests pin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum SinkDiagnosis {
    Available {
        name: String,
        vendor: String,
        version: String,
    },
    Unavailable,
}

/// The probe's boxed-future spelling (the object-safe async trait
/// pattern, `NotificationSink`'s shape) — factored once, the trait and
/// both implementors share it.
pub(crate) type ProbeFuture<'a> =
    Pin<Box<dyn Future<Output = Result<ServerInfo, ProbeCause>> + Send + 'a>>;

/// The probe's failure cause (the backend error, boxed — logged once
/// at the diagnosis, never classified).
pub(crate) type ProbeCause = Arc<dyn std::error::Error + Send + Sync>;

/// The notification server's identity facts (the FDO
/// `GetServerInformation` triple; the spec-version field is consumed
/// nowhere).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ServerInfo {
    pub name: String,
    pub vendor: String,
    pub version: String,
}

/// The server-facts probe abstraction: production wraps
/// `notify_rust::get_server_information()`; tests stub it. The boxed
/// future keeps the trait object-safe without an async-trait crate
/// (the [`crate::notifications::NotificationSink`] spelling).
pub(crate) trait ServerProbe: Send + Sync + std::fmt::Debug {
    fn server_info(&self) -> ProbeFuture<'_>;
}

/// The production probe: one fresh session connection per call (the
/// same per-operation posture as [`crate::notifications::DesktopSink`]'s
/// toasts — nothing outlives the probe).
#[derive(Debug)]
struct DesktopServerProbe;

impl ServerProbe for DesktopServerProbe {
    #[cfg(unix)]
    fn server_info(&self) -> ProbeFuture<'_> {
        Box::pin(async move {
            // notify-rust's public probe is the sync wrapper (it
            // `block_on`s internally — a panic inside the runtime);
            // the blocking pool is the honest caller.
            tokio::task::spawn_blocking(notify_rust::get_server_information)
                .await
                .map_err(|err| Arc::new(err) as Arc<dyn std::error::Error + Send + Sync>)
                .and_then(|answered| {
                    answered
                        .map(|info| ServerInfo {
                            name: info.name,
                            vendor: info.vendor,
                            version: info.version,
                        })
                        .map_err(|err| Arc::new(err) as Arc<dyn std::error::Error + Send + Sync>)
                })
        })
    }

    /// Non-unix (issue #1664): typed refusal — desktop toasts are
    /// unsupported here, and the boot diagnosis (log-only) says so.
    #[cfg(not(unix))]
    fn server_info(&self) -> ProbeFuture<'_> {
        Box::pin(async {
            Err(Arc::new(std::io::Error::new(
                std::io::ErrorKind::Unsupported,
                "desktop notifications are unsupported on this platform",
            )) as Arc<dyn std::error::Error + Send + Sync>)
        })
    }
}

/// The boot-time toast diagnosis: names the notification server, or
/// says plainly that desktop toasts will not work (and that the
/// in-app surface remains). Log-only — never a boot failure, never a
/// config knob (the D-R13 resolution stands; this only makes it *say*
/// what it did). Not re-run at delivery time: the per-toast fresh
/// connections make mid-run diagnosis redundant; the runtime truth is
/// the delivery health snapshot.
async fn diagnose_desktop_sink(probe: &dyn ServerProbe) -> SinkDiagnosis {
    match probe.server_info().await {
        Ok(info) => {
            tracing::info!(
                name = %info.name,
                vendor = %info.vendor,
                version = %info.version,
                "desktop toasts: notification server resolved"
            );
            SinkDiagnosis::Available {
                name: info.name,
                vendor: info.vendor,
                version: info.version,
            }
        }
        Err(err) => {
            tracing::warn!(
                cause = %err,
                "desktop toasts requested but no notification daemon is reachable; \
                 reminders surface in-app only"
            );
            SinkDiagnosis::Unavailable
        }
    }
}

/// The registry-loop seam: production `bootstrap` synthesizes the
/// Nextcloud module and delegates; app tests pass a `FakeModule` to
/// control the connector without a server.
#[allow(clippy::result_large_err)] // the error is constructed once at boot
#[allow(clippy::too_many_lines)] // one wiring sequence, kept flat for review
async fn bootstrap_with_modules(
    config: AppConfig,
    credentials: Arc<dyn CredentialStore>,
    notifier_sink: Arc<dyn NotificationSink>,
    modules: Vec<Arc<dyn crate::connectors::ConnectorModule>>,
    identity: BootIdentity,
    posture: crate::ui::FrontendPosture,
) -> Result<App, BootstrapError> {
    // No `[app] mode` gate here: the core is mode-agnostic, and the
    // REPL (ADR 0011) serves any mode's console. Main's daemon entry
    // refuses only `Desktop` — no daemon-served desktop frontend exists
    // (the desktop frontend is the GUI); `Kiosk` passes, the explicit
    // `daemon` verb being the headless maintenance entry (ADR
    // 0015/0016).
    config.validate()?;

    // The boot-time sink diagnosis (round-3 chunk 7, D31): under a
    // resolved Desktop sink, one probe before the actor graph spawns —
    // a toasts-hostile desktop is named at boot instead of at the
    // first failed fire. Log-only; the result is not consumed further.
    // The resolution follows the frontend posture (ruling 36a, #1703).
    if crate::notifications::resolve_sink(config.reminders.sink, crate::ui::effective_mode(posture))
        == crate::notifications::SinkKind::Desktop
    {
        let _ = diagnose_desktop_sink(&DesktopServerProbe).await;
    }

    // One core per database: acquire the instance lock before anything
    // is opened or spawned; the OS releases it on process death. The
    // database directory is created first — the lock sidecar lives
    // next to the db file, so an unusable path surfaces as the
    // `Storage`/`StorageDir` class, not a lock error.
    let db_path = config.db_path().to_owned();
    if let Some(parent) = db_path.parent()
        && !parent.as_os_str().is_empty()
    {
        tokio::fs::create_dir_all(&parent)
            .await
            .map_err(BootstrapError::StorageDir)?;
    }
    let lock = InstanceLock::acquire(&db_path).map_err(|err| match err {
        LockError::Held { holder_pid } => BootstrapError::InstanceLocked {
            db: db_path.clone(),
            holder_pid,
        },
        LockError::Io(source) => BootstrapError::LockIo(source),
    })?;

    // The default connector id: the first module's config-minted name,
    // else the stable constant (inert under standalone — no bindings
    // exist to decode; a legacy bound db flipped to standalone decodes
    // its NULLs against the stable name and nothing consumes the tag).
    let default_connector = modules.first().map_or_else(
        || {
            // The const is `"nextcloud"`; proven kebab by the pinned
            // unit test in `connectors.rs`, so the mint cannot fail.
            taskboard_domain::ConnectorId::from_kebab(crate::connectors::DEFAULT_CONNECTOR_NAME)
                .expect("DEFAULT_CONNECTOR_NAME is kebab")
        },
        |module| module.id().clone(),
    );
    tracing::info!(
        connector = %default_connector,
        db = %config.db_path().display(),
        mode = ?config.app.mode,
        poll = config.sync.poll_interval_secs,
        store = ?config.nextcloud.credential_store,
        "resolved configuration"
    );
    tracing::info!(db = %db_path.display(), "opening database");
    let repo = Arc::new(taskboard_storage_sqlite::open(&db_path, default_connector.clone()).await?);
    // D-BF5, enforcement point 2 (loud at attach): claims live in
    // persisted bindings, not config — a binding naming a connector
    // outside the configured set has no owning actor. Typed refusal
    // before anything spawns; never a silently-unsynced board. The
    // standalone world (no configured connectors) is exempt: its
    // bindings predate the `connect` ceremony's attach (ADR 0011), and
    // the legacy scalar tag decodes as-is there (D-3).
    let connector_owners: std::collections::BTreeSet<taskboard_domain::ConnectorId> = modules
        .iter()
        .map(|module| module.id().clone())
        .chain(files_sync_spawn_decision(&config).map(|spec| spec.identity))
        .collect();
    if !modules.is_empty() {
        let persisted = repo.load().await.map_err(BootstrapError::StorageRead)?;
        let configured = connector_owners.clone();
        let ownership =
            taskboard_domain::ownership::BoardOwnershipMap::from_boards(&persisted.boards);
        for (board, connector) in ownership.bindings() {
            if !configured.contains(connector) {
                return Err(BootstrapError::OrphanedConnectorBinding {
                    connector: connector.clone(),
                    board,
                });
            }
        }
    }
    let (storage, storage_join) = spawn_storage_actor(repo);

    let (system, system_rx_engine) = broadcast::channel::<SystemEvent>(SYSTEM_BROADCAST_CAPACITY);
    let (sync_commands, sync_rx) = mpsc::channel::<SyncCommand>(SYNC_COMMAND_CAPACITY);
    let (reports, report_rx) = mpsc::channel::<SyncReport>(SYNC_REPORT_CAPACITY);
    // The user-data lane (DR-8 D-ES2): created unconditionally — cheap;
    // the sender goes to the files actor only when the substrate spawns,
    // otherwise it is dropped here and the engine's arm latches closed.
    let (user_data_tx, user_data_rx) = mpsc::channel::<taskboard_domain::UserDataReport>(
        taskboard_state::USER_DATA_REPORT_CAPACITY,
    );
    let (notifier, notifications) =
        mpsc::channel::<taskboard_domain::NotifierMessage>(NOTIFIER_CAPACITY);

    // The all-down authority (DF-7): seeded from the module set (all
    // up) and subscribed *before any module spawns*, so a first-cycle
    // failure cannot race the subscription.
    let authority_state = std::sync::Arc::new(std::sync::Mutex::new(
        crate::authority::AuthorityState::new(modules.iter().map(|m| m.id().clone())),
    ));
    let authority = crate::authority::AuthorityHandle::new(authority_state, system.clone());
    let authority_join = crate::authority::spawn_authority(authority.clone(), system.subscribe());
    // The delivery-health watch (round-3 chunk 7, D31): rides the
    // notifier consumer's observation stream (below, after the engine
    // spawn — the live wrapper needs the published-state handle); the
    // tracker tallies, the UI drains the receiver half (the status-bar
    // chip's lane).
    let (health_tx, delivery_health) = watch::channel(DeliveryHealth::default());

    // The boot-time device identity (F1): resolved before the engine
    // spawns, configuration-independent (see `resolve_device_identity`).
    // `At` bypasses the platform default entirely (#1013).
    let device_identity = match &identity {
        BootIdentity::Platform => resolve_device_identity(&taskboard_domain::SystemClock).await,
        BootIdentity::At(dir) => {
            resolve_device_identity_at(dir.clone(), &taskboard_domain::SystemClock).await
        }
    };
    let author =
        device_identity.map(|device| taskboard_domain::ids::AuthorId::from_uuid(device.as_uuid()));

    // The engine reaches the database only through the storage actor
    // (single-writer discipline): the handle *is* the port adapter.
    let repo_port: Arc<dyn StateRepository> = Arc::new(storage.clone());
    // The boot merge's home pre-read (the #701 consumption round,
    // US-1/S1): the roaming home hydrates below the app lane, and the
    // seed must carry the merged values *before* the engine's first
    // publish — so the app lane reads the home once here and folds it
    // over the config-minted base. The read rides the same storage
    // actor the engine's own hydration uses; a failure is the boot's
    // storage-read class (the engine's hydration would fail identically
    // one step later). The read runs as its OWN task, never inlined
    // into the caller's future: a one-shot verb's dispatch future
    // nests this whole boot, and polling the deep sqlx hydration chain
    // inside it overflowed the test-thread stack (the parity probe,
    // one_shot_core_verbs) — a spawned task polls from a fresh stack
    // root, and the boot joins the handle before seeding the engine.
    let boot_home = {
        let storage = storage.clone();
        tokio::spawn(async move {
            taskboard_domain::StateRepository::load(&storage)
                .await
                .map(|state| state.roaming)
                .map_err(BootstrapError::StorageRead)
        })
        .await
        .map_err(|_| {
            BootstrapError::StorageRead(taskboard_domain::persistence::RepositoryError::Unavailable)
        })??
    };
    // The boot's own merge-inputs read, hoisted (#2267): the same
    // capture feeds the settings seed below AND becomes the config
    // watcher's foreign-edit seed (handed over by
    // `spawn_config_watcher`), so the actor's first comparison starts
    // from the file as the boot decoded it — no await can interleave
    // between this read and the boot's view.
    let boot_inputs = crate::ui::roaming_merge_inputs(config.source_path.as_deref());
    let settings_seed = match &boot_inputs {
        Some(inputs) if !boot_home.0.is_empty() || !inputs.explicit.is_empty() => {
            taskboard_domain::merge_roaming_settings(
                &config.settings_snapshot(),
                &inputs.explicit,
                &boot_home,
                &inputs.env_locked,
            )
        }
        // No roam data at all (an empty home over a roam-less
        // file): the config-only mint stands — nothing to merge,
        // and the postures map stays empty (no merge pass ran).
        _ => config.settings_snapshot(),
    };
    let spawned = spawn_state_engine_with_user_data(
        repo_port,
        Arc::new(taskboard_domain::idgen::UuidV7Generator),
        Arc::new(taskboard_domain::SystemClock),
        sync_commands.clone(),
        report_rx,
        user_data_rx,
        system.clone(),
        system_rx_engine,
        notifier,
        // The boot seed (round-5 chunk 5): the engine owns the live
        // settings from here on; the UI's commits replace them via
        // `UpdateSettings`. The #701 boot merge folds the roaming home
        // in above (US-1/S1 — the merge precedes the first publish).
        settings_seed,
        config.day_calendar(),
        author,
    )
    .await;

    let (engine, engine_join) = match spawned {
        Ok(pair) => pair,
        Err(err) => {
            // Cleanup: dropping the storage handle closes the actor's
            // inbox; the actor drains and exits. Nothing else spawned.
            // The join is bounded like every other actor join (F9-03);
            // the budget fact is logged only — a failed boot surfaces
            // typed through the returned BootstrapError and carries no
            // degraded-drain exit-code contract.
            tracing::error!(?err, "bootstrap failed: engine did not start");
            drop(storage);
            if join_bounded(storage_join, BOOT_FAILURE_JOIN_BUDGET, "storage actor").await {
                tracing::warn!("boot-unwind storage join hit its budget");
            }
            return Err(err.into());
        }
    };

    // The notifier consumer: drains the engine's notification channel
    // until the engine's exit closes it. Spawned right after the engine
    // (the live wrapper needs the published-state handle): any fire the
    // engine pushed in between sits in the bounded channel and delivers
    // within this same boot sequence — no ordering hazard. The
    // delivery-health watch rides the consumer's observation stream.
    // The live notifier wrapper (ruling 66a, #1768): the caller's arc
    // keeps its role as the desktop leg (posture-resolved at
    // `resolve_notifier_sink` — under the headless/kiosk hand-overs it
    // may itself be the `LogSink`, keeping the D-R13
    // honor-not-refuse degrade), `LogSink` is the log leg; the
    // published snapshot's sink choice picks the leg per call, so a
    // live `reminders.sink` flip reroutes the notifier consumer, the
    // escalation driver's re-toasts, and (through its own consult) the
    // boundary surface — one sink chain, no respawn.
    let live_notifier = Arc::new(crate::notifications::LiveNotificationSink::new(
        std::sync::Arc::clone(&notifier_sink),
        engine.shared_state(),
        posture,
    ));
    let notifier_join = crate::notifications::spawn_notifier(
        notifications,
        Arc::clone(&live_notifier) as Arc<dyn NotificationSink>,
        Arc::new(crate::notifications::HealthTracker::new(health_tx)),
    );

    // The escalation driver (DR-3/4, D-I5): process glue beside the
    // notifier — reads the published-state ArcSwap, acts through the
    // same sink and its own audio seam. Subscribed *before* the
    // connector loop, so no `StateUpdated` can race its first park.
    // The chime mount (ruling 36a/37a/38a, #1703/#1322/#1323): the
    // gate consults the frontend posture and the *live* published sink
    // choice, seeds the audio-posture watch (the UI chip lane's twin
    // of this health watch), and mounts one always-live chime — a
    // failed open degrades to visual-only *retryably*, never fatal.
    let (audio_posture_tx, audio_posture) =
        tokio::sync::watch::channel(taskboard_ui_slint::presentation::AudioPosture::default());
    // One chime arc for the whole process (issue #600): the escalation
    // driver, the focus boundary surface, and the Test chime lane
    // share it — no second `RodioChime`, ever (one audio stream owner,
    // D-4).
    let chime_mount = crate::escalation::mount_chime(
        posture,
        engine.shared_state(),
        Arc::new(taskboard_domain::SystemClock),
        audio_posture_tx,
        || {
            crate::escalation::RodioChime::open()
                .map(|chime| Arc::new(chime) as Arc<dyn crate::escalation::ChimeSink>)
        },
    );
    let chime = chime_mount.sink;
    let escalation_join = crate::escalation::spawn_escalation_driver(
        engine.shared_state(),
        // Only the boot-fixed offset travels: the defaults and the
        // day-start time are per-iteration reads of the published
        // settings (round-5 chunk 5). The re-toasts ride the live
        // wrapper — a live sink flip reroutes them too.
        config.resolved_day_calendar().offset,
        Arc::clone(&live_notifier) as Arc<dyn NotificationSink>,
        chime.clone(),
        engine.subscribe(),
        Arc::new(taskboard_domain::SystemClock),
    );

    // The focus-session runtime (#496): rides the escalation template —
    // published-state reads, the existing tracking verbs, the injected
    // clock (never a second time source). Spawned after the escalation
    // driver and *before* the connector loop, so no `StateUpdated`
    // races its first park (the escalation comment's ordering rule).
    // Mode-only spawn (ruling 66a, #1768): every non-kiosk mode spawns
    // the runtime — parked when the published `focus.enabled` is off,
    // live-enabled in-session without a respawn; a kiosk is a passive
    // appliance — no auto-transitions; its open entries are display
    // data (the D-F13 exclusion, pinned by tests, not an oversight).
    // The boundary surface is the live consult (`focus.notify` and the
    // sink choice are both per-event reads of the published snapshot);
    // the chime arc is the process's shared one.
    let focus_join = if crate::focus::focus_spawn_decision(config.app.mode) {
        let boundaries = crate::notifications::mount_focus_boundaries(
            engine.shared_state(),
            posture,
            chime.clone(),
        );
        Some(crate::focus::spawn_focus_runtime(
            engine.shared_state(),
            boundaries,
            engine.clone(),
            engine.subscribe(),
            system.subscribe(),
            Arc::new(taskboard_domain::SystemClock),
        ))
    } else {
        None
    };

    // The registry loop (the N=2 exit criterion's seam): one module per
    // configured connector, each spawning over its own command pair. The
    // first module consumes the *boot* pair — its sender is the engine's
    // boot nudge-registry entry. N ∈ {0, 1} this chunk; the loop's shape
    // is the seam, not speculative plural plumbing.
    let timeout = Duration::from_secs(config.app.shutdown_timeout_secs);
    let mut connectors: Vec<SyncActor> = Vec::new();
    let mut boot_pair: Option<(mpsc::Sender<SyncCommand>, mpsc::Receiver<SyncCommand>)> =
        Some((sync_commands.clone(), sync_rx));
    for module in &modules {
        // The first module consumes the boot pair: its sender *is* the
        // engine's boot nudge-registry entry.
        let (commands, commands_rx) = if let Some(pair) = boot_pair.take() {
            pair
        } else {
            // Every later module needs its own fan-out entry: the
            // registry push is what makes the engine's nudges reach
            // it (chunk 5 makes N ≥ 2 reachable, so the fan-out
            // must grow with the module set).
            let (commands, commands_rx) = mpsc::channel::<SyncCommand>(SYNC_COMMAND_CAPACITY);
            match engine.attach_connector(commands.clone()).await {
                Ok(taskboard_state::AttachReceipt::Attached) => {}
                Ok(taskboard_state::AttachReceipt::Draining) => {
                    tracing::warn!("boot: the engine is draining; the module still spawns");
                }
                // The engine loop exits only on shutdown or a
                // closed reports inbox — both impossible between
                // its spawn and this wiring (both senders are
                // owned below), so the push cannot fail here.
                Err(err) => {
                    unreachable!("the engine exited between spawn and module wiring: {err:?}")
                }
            }
            (commands, commands_rx)
        };
        match module.build_and_spawn(
            commands_rx,
            Arc::new(engine.clone()) as Arc<dyn SyncStateReader>,
            // The actor reports through a clone of the permanently
            // parked sender (N actors, one fan-in inbox).
            reports.clone(),
            system.clone(),
            config.sync_actor_config(author),
        ) {
            Ok(spawned) => {
                connectors.push(SyncActor {
                    id: spawned.id,
                    commands,
                    join: spawned.join,
                });
            }
            Err(err) => {
                return Err(unwind_after_module_failure(
                    connectors,
                    sync_commands,
                    system,
                    reports,
                    user_data_tx,
                    engine,
                    engine_join,
                    escalation_join,
                    focus_join,
                    authority_join,
                    timeout,
                    storage,
                    storage_join,
                    err,
                )
                .await);
            }
        }
    }
    if let Some((_, rx)) = boot_pair {
        // Standalone: the boot command receiver is dropped immediately —
        // the engine sees the closed-channel world its loop already
        // handles, and its nudges fail closed (the boot registry entry
        // prunes on the first fan-out). The reports sender is *not*
        // dropped: it parks in `App` (below) as the fan-in inbox's twin
        // for a later attach.
        drop(rx);
    }

    // The files-sync transport (DR-8 D-FT10): spawned beside the
    // focus/escalation runtimes, never in the connector registry (it
    // is not a board connector — no SyncCommand/SyncReport lane
    // exists in this chunk). Mode-agnostic: a kiosk is a device of the
    // fleet. The pure decision derives; validate() already
    // guaranteed the shape. A gate failure (credential / URL / data
    // dir) unwinds the boot exactly like a module failure — the user
    // enabled the feature; fail loudly, run nothing half-wired.
    let (files_sync_join, files_sync_status) =
        if let Some(spec) = files_sync_spawn_decision(&config) {
            let gate = files_sync_spawn(
                &spec,
                identity
                    .resolve_dir()
                    .map_err(FilesSyncGateError::DataDir)?,
                credentials.clone(),
                &config,
                system.clone(),
                Arc::new(engine.clone()) as Arc<dyn taskboard_domain::SyncStateReader>,
                engine.shared_state(),
                user_data_tx,
                // The files actor is one more reporting actor beside
                // the registry's (chunk 5's board lane rides the same
                // fan-in inbox).
                reports.clone(),
            )
            .await;
            match gate {
                Ok((join, status_rx)) => (Some(join), Some(status_rx)),
                Err(err) => {
                    // Unwind like a module failure: nothing keeps
                    // running behind the typed gate error.
                    tracing::error!(?err, "bootstrap failed: the files-sync gate");
                    drop(connectors);
                    drop(sync_commands);
                    let _ = system.send(SystemEvent::Shutdown);
                    drop(system);
                    drop(reports);
                    join_bounded(authority_join, timeout, "authority").await;
                    join_bounded(engine_join, timeout, "state engine").await;
                    drop(engine);
                    join_bounded(escalation_join, timeout, "escalation driver").await;
                    if let Some(focus_join) = focus_join {
                        join_bounded(focus_join, timeout, "focus runtime").await;
                    }
                    drop(storage);
                    join_bounded(storage_join, timeout, "storage actor").await;
                    return Err(BootstrapError::from(err));
                }
            }
        } else {
            // The substrate is off: the lane's sender drops and the
            // engine's arm latches closed (the D-ES2 inert-closed pin).
            drop(user_data_tx);
            (None, None)
        };
    tracing::info!("actor graph spawned: storage, state engine, notifier");

    let connectors = Arc::new(std::sync::Mutex::new(connectors));
    let control = ConnectorControl::new(
        Arc::clone(&connectors),
        engine.clone(),
        reports.clone(),
        system.clone(),
        config.sync_actor_config(author),
        config.app.shutdown_timeout_secs,
        authority.clone(),
    );

    Ok(App {
        config,
        engine,
        system,
        connectors,
        control,
        reports,
        storage,
        storage_join,
        engine_join,
        escalation_join,
        focus_join,
        files_sync_join,
        files_sync_status,
        notifier_join,
        authority,
        authority_join,
        _lock: lock,
        delivery_health,
        audio_posture,
        chime,
        connector_owners,
        // The boot's own capture — `None` preserved on read failure
        // (the watcher's first pass then publishes nothing and
        // advances its memory, `reload_once`'s typed posture).
        config_watcher_seed: boot_inputs.map(|inputs| inputs.explicit),
    })
}

/// A module whose `build_and_spawn` failed after the engine already
/// spawned: unwind like a failed boot — close every engine input (the
/// registry senders, the parked reports twin, the user-data lane's
/// sender, the system channel after one `Shutdown`), then bounded-join
/// the engine and drain the storage actor. Nothing keeps running behind the error; the typed
/// `BootstrapError` maps from the module's `AttachError` (wrap, not
/// duplicate — D-14).
#[allow(clippy::too_many_arguments)] // the owned halves ARE the unwind
async fn unwind_after_module_failure(
    connectors: Vec<SyncActor>,
    sync_commands: mpsc::Sender<SyncCommand>,
    system: broadcast::Sender<SystemEvent>,
    reports: mpsc::Sender<SyncReport>,
    user_data_tx: mpsc::Sender<taskboard_domain::UserDataReport>,
    engine: EngineHandle,
    engine_join: JoinHandle<()>,
    escalation_join: JoinHandle<()>,
    focus_join: Option<JoinHandle<()>>,
    authority_join: JoinHandle<()>,
    timeout: Duration,
    storage: StorageHandle,
    storage_join: JoinHandle<()>,
    err: AttachError,
) -> BootstrapError {
    tracing::error!(?err, "bootstrap failed: connector module did not start");
    drop(connectors);
    drop(sync_commands);
    let _ = system.send(SystemEvent::Shutdown);
    drop(system);
    drop(reports);
    // The user-data lane's sender must die here too: the engine's drain
    // completes only once *every* input channel is closed (drain
    // condition `draining && !reports_open && !user_data_open`,
    // taskboard-state/src/actor.rs:475) — holding this clone past the
    // join made every boot failure burn two full budgets (engine join +
    // escalation driver join, each timing out; measured 2026-11-20,
    // investigation report §headline). The off-lane precedent is the
    // `drop(user_data_tx)` in the files-sync substrate else-branch.
    drop(user_data_tx);
    join_bounded(authority_join, timeout, "authority").await;
    join_bounded(engine_join, timeout, "state engine").await;
    // The handle is the last EngineSignal sender clone: dropping it
    // closes the driver's broadcast (D-10) before its bounded join.
    // The CALL SITE must pass the handle by value — a frame-held clone
    // keeps the broadcast open through this whole unwind.
    drop(engine);
    join_bounded(escalation_join, timeout, "escalation driver").await;
    if let Some(focus_join) = focus_join {
        join_bounded(focus_join, timeout, "focus runtime").await;
    }
    drop(storage);
    if let Err(join_err) = storage_join.await {
        tracing::warn!(?join_err, "storage actor join failed");
    }
    match err {
        AttachError::Credential(source) => BootstrapError::Credential(source),
        AttachError::Client(source) => BootstrapError::Client(source),
        other => unreachable!("build_and_spawn surfaces only credential/client errors: {other:?}"),
    }
}

/// The system-event logger's loop, observer-parameterized: every event
/// received (a `Lagged` backlog is skipped with a warning and the loop
/// *continues* — a resumed stream with a noted gap beats losing the rest
/// of uptime's observability to an early exit) is handed to `observe`.
/// The production observer logs via `tracing`; tests pass a recording
/// closure.
async fn log_system_events(
    events: &mut broadcast::Receiver<SystemEvent>,
    observe: &mut impl FnMut(SystemEvent),
) -> Option<()> {
    loop {
        match events.recv().await {
            Ok(event) => observe(event),
            Err(broadcast::error::RecvError::Lagged(missed)) => {
                tracing::warn!(
                    missed,
                    "system event backlog overflowed; resuming past the gap"
                );
            }
            Err(broadcast::error::RecvError::Closed) => return Some(()),
        }
    }
}

/// Subscribes to the system broadcast and logs every event — the
/// daemon-side observability for `StorageFailed` (warn) and the network
/// events (info). Continues past a `Lagged` backlog (resuming from the
/// oldest retained event); exits only on channel close. The UI crate's
/// system subscription (mounted per lifecycle) is the events' real
/// consumer; this logger is the daemon-side observability tail.
#[must_use]
pub fn spawn_system_event_logger(
    system: &broadcast::Sender<SystemEvent>,
) -> tokio::task::JoinHandle<()> {
    let mut events = system.subscribe();
    tokio::spawn(async move {
        let _ = log_system_events(&mut events, &mut |event| match event {
            SystemEvent::StorageFailed => {
                tracing::warn!("persistence failed; state unchanged (StorageFailed)");
            }
            event => tracing::info!(?event, "system event"),
        })
        .await;
    })
}

/// The pair of config actors one session-shaped boot runs (the #909
/// live-reload watcher, journey W-3; the #701 roaming re-merge
/// observer, US-2/S2): one resolved write path feeds both, and both
/// respect the session's shutdown ordering by exiting on the system
/// bus's `Shutdown` broadcast — the same graceful signal every other
/// actor drains on, so neither outlives the engine and neither holds
/// the shutdown sequence open (neither is joined by [`App::shutdown`]).
///
/// The single path-resolution rule stays [`crate::config::AppConfig::write_path`]:
/// the caller resolves once (`write_path(Some(p))` returns `p`
/// unchanged) and passes the same resolved path in; the helper splits
/// it across both spawns.
///
/// Called by the three session entries (`boot_and_serve`,
/// `boot_desktop_core`, `run_session_with_parts`); the one-shot verb
/// boots never call it.
///
/// `watcher` is `None` on the typed setup-failure fallback (journey
/// US-1/S1's escape): the watcher is disabled for the session, ONE
/// `ConfigReloadOutcome::WatcherDisabled` broadcast fired, and no
/// task spawned — never a poll fallback, never a panic. The observer
/// does not depend on the watcher's platform setup: `remerge` always
/// spawns.
#[must_use]
pub fn spawn_session_config_actors(
    app: &App,
    resolved_config_path: std::path::PathBuf,
) -> SessionConfigActors {
    SessionConfigActors {
        watcher: crate::config_watcher::spawn(
            &app.system,
            &app.engine,
            resolved_config_path.clone(),
            app.config_watcher_seed.clone(),
        ),
        remerge: crate::settings_merge::spawn(&app.system, &app.engine, resolved_config_path),
    }
}

/// Both session config actors' join handles. The entries hold them
/// (`let _session_config_actors = …`, exactly like the older `let
/// _watcher` / `let _settings_merge` bindings) — dropping a tokio
/// join handle detaches, so hold-or-drop is behaviourally identical;
/// the handles exist for the shutdown-ordering tests.
pub struct SessionConfigActors {
    /// The config live-reload watcher; `None` on the typed
    /// setup-failure fallback.
    pub watcher: Option<tokio::task::JoinHandle<()>>,
    /// The roaming re-merge observer; always spawns.
    pub remerge: tokio::task::JoinHandle<()>,
}

/// Gives the boot cycle's first pull (a `Syncing` → settled
/// transition) a bounded chance to land before the verb reads the
/// state. Only a cycle *in flight right now* is awaited; a settled
/// hydrated status (the common case) returns immediately — freshness
/// beyond the last sync is `taskboard sync`'s job. A world with
/// nothing pullable — no live board carrying a remote binding whose
/// connector is in `owners` (#1120: a board-less db skips silently,
/// `NoBoard`; an unbound world has no pullable board; a world bound
/// only to *deconfigured* connectors — no live actor owns those
/// bindings — provably has nothing to settle either) — also returns
/// immediately; a deadline expiry degrades gracefully — offline-first:
/// local data serves the command. `owners` is the boot-computed
/// configured-connector set (the D-BF5 enforcement-point-2 owner set:
/// configured module connectors plus `files-sync` when enabled) — the
/// app layer never re-derives config ownership from state.
/// Public for the hermetic bootstrap suite's settle-contract pins
/// (`tests/core/bootstrap.rs`): the predicate is an in-process seam
/// and that suite is its lowest-layer tester (AGENTS §5).
pub async fn wait_for_boot_pull(
    engine: &EngineHandle,
    owners: &std::collections::BTreeSet<taskboard_domain::ConnectorId>,
    timeout: Duration,
) {
    let mut signals = engine.subscribe();
    let deadline = tokio::time::Instant::now() + timeout;
    let mut seen_syncing = false;
    loop {
        let state = engine.shared_state().load_full();
        match state.sync.aggregate().phase {
            SyncPhase::Syncing => seen_syncing = true,
            _ if seen_syncing => return,
            // The cycle already settled before we started watching.
            _ if state.sync.aggregate().last_success.is_some()
                || matches!(
                    state.sync.aggregate().phase,
                    SyncPhase::Offline | SyncPhase::Failed { .. }
                ) =>
            {
                return;
            }
            // No live board bound to a connector the configured set
            // owns (#1120): no sync actor anywhere can pull anything
            // for this world — the boot cycle provably has nothing to
            // settle. (A board-less db is the degenerate case and can
            // only skip silently, `NoBoard`; a locally created board is
            // `remote: None` until the connector ceremony binds it, and
            // its cycle is a silent poll-tick skip — decision 10; a
            // world bound only to *deconfigured* connectors is the
            // #1120 widening — the empty-ownership case, settled the
            // same way.) The D-BF5 refusal at boot makes the orphaned
            // class boot-fatal for *configured* worlds, so the leniency
            // the old arm documented cannot recur: any surviving
            // deconfigured-only world provably has no owning actor.
            _ if !state.live_ownable_bindings_exist(owners) => {
                return;
            }
            _ => {}
        }
        if tokio::time::Instant::now() >= deadline {
            tracing::warn!("boot pull did not settle in time; serving local data");
            return;
        }
        let _ = tokio::time::timeout(Duration::from_millis(200), signals.recv()).await;
    }
}

/// The daemon-shutdown tail: after the IPC server's drain released its
/// reference, hand the core's exclusive ownership to the graceful
/// shutdown sequence.
///
/// If some other strong reference to the core still exists, the owned
/// sequence cannot run (it is written as a one-shot destructuring whose
/// actor-join ordering depends on `App` being the *last* holder of the
/// reports sender). The salvage then performs exactly the two
/// ownership-free steps — an engine flush and the `Shutdown` broadcast —
/// and the failure surfaces typed; actor joins and the storage drain
/// are skipped (a stray ref pins the reports sender, so the engine join
/// could only stall into its bounded abort).
///
/// # Errors
///
/// [`CoreStillShared`] when the refcount exceeds one at the tail: the
/// daemon reports failure through the regular runtime-error path
/// instead of the process dying to a panic.
pub async fn shutdown_from_arc(app: Arc<App>) -> Result<ShutdownOutcome, CoreStillShared> {
    match Arc::try_unwrap(app) {
        Ok(app) => Ok(app.shutdown().await),
        Err(app) => {
            let strong_refs = Arc::strong_count(&app);
            tracing::error!(strong_refs, "core still shared at daemon shutdown");
            // Bounded like the owned sequence's flush (F9-02): this
            // tail must not hang ahead of the signal ladder either.
            flush_bounded(&app.engine, SALVAGE_FLUSH_BUDGET).await;
            // No live receivers is fine, as in the owned sequence.
            let _ = app.system.send(SystemEvent::Shutdown);
            Err(CoreStillShared { strong_refs })
        }
    }
}

/// The fixed small bound of rung 2's one salvage attempt at an engine
/// flush (design D-6). A parameter on [`salvage_flush`] so the
/// hermetic give-up test can force the expiry deterministically.
pub const SALVAGE_FLUSH_BUDGET: Duration = Duration::from_secs(2);

/// Rung 2's salvage (design D-6/§10 Q4–Q6): one bounded attempt at an
/// engine flush while the engine and storage actors are still alive.
/// Best-effort by design — expiry (or an engine already gone) warns
/// once and returns `false`, and the caller proceeds to exit at the
/// forcing signal's code; the exit code is never shaped by the
/// flush's fate. The abort-before-flush order is the caller's
/// ([`abort_connectors`] first): the flush roundtrips the engine and
/// storage actors, so those must stay alive through it.
pub async fn salvage_flush(app: &App, budget: Duration) -> bool {
    match tokio::time::timeout(budget, app.engine.flush()).await {
        Ok(()) => true,
        Err(_elapsed) => {
            tracing::warn!("rung 2 salvage flush missed its budget; exiting without it");
            false
        }
    }
}

/// Rung 2's actor aborts (design D-6): drains the connector registry
/// and aborts every sync actor immediately — no `Detach` send, no join
/// wait. The sync actors are the wedgers an in-flight cycle pins (the
/// engine/storage/notifier/authority actors are *not* aborted here:
/// the salvage flush needs engine+storage, and process exit is the
/// rest's terminator moments later).
///
/// # Panics
///
/// Only if the connector-lifecycle mutex is poisoned by a panic while
/// held (unreachable: the critical sections never panic).
pub fn abort_connectors(app: &App) {
    let actors: Vec<SyncActor> = app
        .connectors
        .lock()
        .expect("connector lock")
        .drain(..)
        .collect();
    for actor in actors {
        tracing::warn!(connector = %actor.id, "rung 2: aborting connector actor");
        actor.join.abort();
    }
}

/// The degraded-drain exit flip (design D-6's exit-code contract): a
/// drain that aborted any bounded join — sync actor, other actor
/// ([`ShutdownOutcome::degraded`]), or an IPC/web server drain past
/// its budget — is not a clean drain and must not masquerade as one:
/// `tracing::error!` + `exit(1)`. Production-path-only glue that exits
/// the process, so it carries no test of its own; the predicate
/// (`ShutdownOutcome::degraded`) and the aggregation
/// (`App::shutdown`) carry the behavior. `CoreStillShared` keeps its
/// eyre route to exit 1 — consistent with code 1's meaning.
pub fn exit_if_degraded(outcome: ShutdownOutcome, server_budget_hit: bool) {
    if outcome.actor_aborted {
        tracing::warn!("sync actor did not stop in time and was aborted");
    }
    if server_budget_hit {
        tracing::warn!("a server drain (ipc/web) did not finish in time");
    }
    if outcome.degraded() || server_budget_hit {
        tracing::error!("drain degraded; exiting 1");
        std::process::exit(1);
    }
}

/// Library convenience lifecycle: await `ctrl_c` (and SIGTERM on
/// unix), then run one graceful shutdown — no ladder; the daemon,
/// kiosk, and desktop tails install
/// [`crate::signals::install_lifecycle_watcher`] instead.
pub async fn run_until_signal(app: App) -> ShutdownOutcome {
    wait_for_signal().await;
    tracing::info!("shutdown signal received");
    app.shutdown().await
}

/// Resolves once a termination signal arrives: `ctrl_c` everywhere,
/// SIGTERM additionally on unix (container stop and systemd send
/// SIGTERM). Registration failure degrades to waiting on `ctrl_c` only,
/// never panics.
pub async fn wait_for_signal() {
    #[cfg(unix)]
    {
        let mut term =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()).ok();
        let terminated = async {
            match term.as_mut() {
                Some(stream) => {
                    stream.recv().await;
                }
                None => std::future::pending::<()>().await,
            }
        };
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {}
            () = terminated => {}
        }
    }
    #[cfg(not(unix))]
    {
        let _ = tokio::signal::ctrl_c().await;
    }
}

#[cfg(test)]
mod shutdown_outcome_tests {
    use super::ShutdownOutcome;

    /// T4 (design D-6): the degraded predicate is exactly the disjoin
    /// of the two abort facts — one definition, one place.
    #[test]
    fn shutdown_outcome_degraded_truth_table() {
        let clean = ShutdownOutcome {
            actor_aborted: false,
            budget_hit: false,
        };
        let actor = ShutdownOutcome {
            actor_aborted: true,
            budget_hit: false,
        };
        let budget = ShutdownOutcome {
            actor_aborted: false,
            budget_hit: true,
        };
        let both = ShutdownOutcome {
            actor_aborted: true,
            budget_hit: true,
        };
        assert!(!clean.degraded());
        assert!(actor.degraded());
        assert!(budget.degraded());
        assert!(both.degraded());
    }
}

#[cfg(test)]
mod connector_module_tests {
    use super::*;
    use crate::connectors::{ConnectorModule, SpawnedConnector};
    use crate::test_support::refusing_store;
    use chrono::TimeZone as _;
    use std::collections::VecDeque;
    use std::sync::Mutex;
    use taskboard_domain::RemoteBoardSnapshot;

    /// Handwritten test fake (AGENTS §5 — fakes over mocks): spawns a
    /// scripted task over the *real* channels; every `SyncNow` pops the
    /// next queued [`SyncReport`], `Detach` (or a closed inbox) stops it.
    /// Gives the registry-loop test connector control without wiremock.
    #[derive(Debug)]
    struct FakeModule {
        id: taskboard_domain::ConnectorId,
        script: Arc<Mutex<VecDeque<SyncReport>>>,
        /// Optional per-`SyncNow` event script: each popped
        /// `SystemEvent` is broadcast after the cycle's report — the
        /// authority test's actor-side episode control.
        events: Arc<Mutex<VecDeque<SystemEvent>>>,
        /// The actor's cycle counter (the test's observable of "this
        /// connector answered the nudge").
        cycles: Arc<std::sync::atomic::AtomicUsize>,
    }

    impl FakeModule {
        fn new(id: &str, script: Vec<SyncReport>) -> Self {
            Self::with_events(id, script, Vec::new())
        }

        fn with_events(id: &str, script: Vec<SyncReport>, events: Vec<SystemEvent>) -> Self {
            Self {
                id: taskboard_domain::ConnectorId::from(id),
                script: Arc::new(Mutex::new(script.into())),
                events: Arc::new(Mutex::new(events.into())),
                cycles: Arc::new(std::sync::atomic::AtomicUsize::new(0)),
            }
        }

        /// How many `SyncNow` cycles this connector's actor ran.
        fn cycles(&self) -> usize {
            self.cycles.load(std::sync::atomic::Ordering::SeqCst)
        }
    }

    impl ConnectorModule for FakeModule {
        fn id(&self) -> &taskboard_domain::ConnectorId {
            &self.id
        }

        fn build_and_spawn(
            &self,
            mut commands: mpsc::Receiver<SyncCommand>,
            _engine_reader: Arc<dyn SyncStateReader>,
            reports: mpsc::Sender<SyncReport>,
            system: broadcast::Sender<SystemEvent>,
            _cfg: taskboard_sync_nextcloud::SyncActorConfig, // unused; signature parity only
        ) -> Result<SpawnedConnector, AttachError> {
            let script = Arc::clone(&self.script);
            let events = Arc::clone(&self.events);
            let cycles = Arc::clone(&self.cycles);
            let join = tokio::spawn(async move {
                while let Some(command) = commands.recv().await {
                    match command {
                        SyncCommand::SyncNow => {
                            cycles.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                            let next = script.lock().expect("script lock").pop_front();
                            if let Some(report) = next
                                && reports.send(report).await.is_err()
                            {
                                return; // engine gone
                            }
                            // The cycle's whole episode script broadcasts
                            // with its report (report-then-event order).
                            let queued: Vec<SystemEvent> =
                                events.lock().expect("event lock").drain(..).collect();
                            for event in queued {
                                let _ = system.send(event);
                            }
                        }
                        SyncCommand::Detach => return,
                    }
                }
            });
            Ok(SpawnedConnector {
                id: self.id.clone(),
                join,
            })
        }
    }

    fn snapshot_of(board: u64) -> RemoteBoardSnapshot {
        use taskboard_domain::{RemoteBoard, RemoteBoardId};
        RemoteBoardSnapshot::Deck(taskboard_domain::DeckBoardSnapshot {
            board: RemoteBoard {
                id: RemoteBoardId::deck(board),
                title: "remote board".into(),
                color: "00ff00".into(),
                archived: false,
                deleted_at: None,
                last_modified: chrono::Utc.timestamp_opt(1_700_000_000, 0).unwrap(),
            },
            stacks: Vec::new(),
            tasks: Vec::new(),
            labels: Vec::new(),
        })
    }

    /// The registry loop at N=1 over a `FakeModule`: the engine's nudge
    /// fans out to the module's actor, the scripted `Completed` lands, and
    /// the adopted board's status row settles — connector control without
    /// a server. `SpawnedConnector`'s registry key is the module's id.
    #[tokio::test]
    async fn registry_loop_wires_the_fake_module_end_to_end() {
        let mut config = AppConfig::default();
        let dir = tempfile::tempdir().expect("tempdir");
        config.storage.db_path = Some(dir.path().join("taskboard.db"));
        config.validate().expect("config valid");

        let completed = SyncReport::Completed {
            app_data: taskboard_domain::AppDataEvidence::Absent,
            duration: std::time::Duration::ZERO,
            connector: taskboard_domain::ConnectorId::from("fakemodule"),
            snapshot: Box::new(snapshot_of(77)),
            validators: taskboard_domain::BoardPullValidators {
                boards: taskboard_domain::SyncValidators::default(),
                stacks: taskboard_domain::SyncValidators::default(),
                archived_stacks: taskboard_domain::SyncValidators::default(),
            },
            pushes: Vec::new(),
            read_at: chrono::Utc.timestamp_opt(1_700_000_001, 0).unwrap(),
            features: taskboard_domain::DeckFeatures::CONSERVATIVE,
        };
        let module: Arc<dyn ConnectorModule> =
            Arc::new(FakeModule::new("fakemodule", vec![completed]));

        let app = bootstrap_with_modules(
            config,
            refusing_store(),
            Arc::new(crate::notifications::LogSink),
            vec![module],
            BootIdentity::At(dir.path().to_owned()),
            crate::ui::FrontendPosture::Headless,
        )
        .await
        .expect("boot");

        let outcome = app
            .engine
            .execute(taskboard_domain::StateCommand::RequestSync)
            .await
            .expect("nudge accepted");
        assert_eq!(
            outcome,
            taskboard_domain::CommandOutcome::SyncRequested,
            "the nudge fanned out to the fake module's actor"
        );
        app.engine.flush().await;

        let state = app.engine.shared_state().load_full();
        let adopted = state.boards.values().next().expect("board adopted");
        let binding = adopted.remote.as_ref().expect("adopt-new mint");
        assert_eq!(binding.board, taskboard_domain::RemoteBoardId::deck(77));
        assert_eq!(
            binding.connector.as_str(),
            "fakemodule",
            "the registry key (the module's id) tags the adopted binding"
        );
        let row = state.sync.get(adopted.id).expect("status row");
        assert_eq!(row.phase, taskboard_domain::SyncPhase::Idle);
        assert!(row.last_success.is_some(), "the cycle settled the row");
        assert_eq!(state.sync.aggregate().pending_ops, 0);

        let outcome = app.shutdown().await;
        assert!(!outcome.actor_aborted);
    }

    // ---- the N=2 exit criterion, hermetic half (D5-18) ----------------

    fn completed_validators() -> taskboard_domain::BoardPullValidators {
        taskboard_domain::BoardPullValidators {
            boards: taskboard_domain::SyncValidators::default(),
            stacks: taskboard_domain::SyncValidators::default(),
            archived_stacks: taskboard_domain::SyncValidators::default(),
        }
    }

    fn completed(connector: &str, board: u64, at: chrono::DateTime<chrono::Utc>) -> SyncReport {
        SyncReport::Completed {
            app_data: taskboard_domain::AppDataEvidence::Absent,
            duration: std::time::Duration::ZERO,
            connector: taskboard_domain::ConnectorId::from(connector),
            snapshot: Box::new(snapshot_of(board)),
            validators: completed_validators(),
            pushes: Vec::new(),
            read_at: at,
            features: taskboard_domain::DeckFeatures::CONSERVATIVE,
        }
    }

    fn any_client() -> DeckClient {
        DeckClient::new("https://nc.example", "u", "t").expect("client")
    }

    /// A12 (round-1 chunk 3, DEV-1): the `ConnectorControl` handle
    /// drives the same attach/detach flow without an `&App` borrow —
    /// the spawned settings forwarder's shape. The `App` methods stay
    /// untouched (they are covered by the suites above); this covers
    /// the handle itself, and the clean shutdown after dropping it pins
    /// the reports-sender ordering.
    #[tokio::test]
    async fn the_control_handle_drives_attach_and_detach_without_an_app_reference() {
        use taskboard_domain::{CommandOutcome, StateCommand};
        let mut config = AppConfig::default();
        let dir = tempfile::tempdir().expect("tempdir");
        config.storage.db_path = Some(dir.path().join("taskboard.db"));
        // Standalone: an empty registry to attach into.
        config.sync.backend = Some(SyncBackend::Standalone);
        // #417: the attached client targets a dead identity host, so
        // detach joins the actor only after its startup probe + first
        // cycle's connect failure; make the join budget explicit
        // instead of leaning on the 5 s default under load.
        config.app.shutdown_timeout_secs = 60;
        config.validate().expect("config valid");

        let app = bootstrap_with_modules(
            config,
            refusing_store(),
            Arc::new(crate::notifications::LogSink),
            Vec::new(),
            BootIdentity::At(dir.path().to_owned()),
            crate::ui::FrontendPosture::Headless,
        )
        .await
        .expect("standalone boot");
        assert!(!app.connector_attached());

        let control = app.connector_control();
        let name = taskboard_domain::ConnectorId::from("nextcloud");
        control
            .attach_connector(name.clone(), any_client())
            .await
            .expect("attach through the handle");
        assert!(control.connector_attached());
        assert!(control.connector_commands(&name).is_some());

        assert_eq!(
            control.detach_connector_named(&name).await,
            DetachOutcome::Detached
        );
        assert_eq!(
            control.detach_connector_named(&name).await,
            DetachOutcome::NoConnector,
            "idempotent through the handle"
        );
        // The handle dies before shutdown: the reports-sender ordering
        // contract stays with `App` (the drop-before-engine-join pin).
        drop(control);

        let outcome = app
            .engine
            .execute(StateCommand::RequestSync)
            .await
            .expect("nudge accepted");
        assert_eq!(outcome, CommandOutcome::NoOp, "standalone fail-closed");
        let outcome = app.shutdown().await;
        assert!(!outcome.actor_aborted);
    }

    /// Polls a predicate against the shared state with a wall-clock
    /// deadline (never a sleep; the fake actors answer over real I/O).
    async fn wait_until(
        app: &crate::bootstrap::App,
        deadline: Duration,
        pred: impl Fn(&taskboard_domain::AppState) -> bool,
    ) {
        let end = std::time::Instant::now() + deadline;
        loop {
            if pred(&app.engine.shared_state().load_full()) {
                return;
            }
            assert!(
                std::time::Instant::now() < end,
                "predicate not satisfied within the deadline"
            );
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    }

    /// The N=2 registry over two `FakeModule`s (the exit criterion's
    /// hermetic half): both modules registered under their names, the
    /// nudge fans to both (each script lands its own adopted board —
    /// adoption mints the default tag; the per-board *tagged* fixture
    /// is the tier-2 test's), the named lookup resolves exactly the
    /// registered names, a double attach refuses by name, and a named
    /// detach stops only that connector (the other still answers a
    /// nudge).
    #[tokio::test]
    async fn two_connectors_live_simultaneously_over_the_named_registry() {
        use taskboard_domain::{CommandOutcome, StateCommand};
        let mut config = AppConfig::default();
        let dir = tempfile::tempdir().expect("tempdir");
        config.storage.db_path = Some(dir.path().join("taskboard.db"));
        config.validate().expect("config valid");

        let t1 = chrono::Utc.timestamp_opt(1_700_000_001, 0).unwrap();
        let t2 = chrono::Utc.timestamp_opt(1_700_000_002, 0).unwrap();
        let module_a = Arc::new(FakeModule::new("a", vec![completed("a", 11, t1)]));
        let module_b = Arc::new(FakeModule::new(
            "b",
            vec![completed("b", 22, t1), completed("b", 22, t2)],
        ));
        let modules: Vec<Arc<dyn ConnectorModule>> = vec![module_a.clone(), module_b.clone()];

        let app = bootstrap_with_modules(
            config,
            refusing_store(),
            Arc::new(crate::notifications::LogSink),
            modules,
            BootIdentity::At(dir.path().to_owned()),
            crate::ui::FrontendPosture::Headless,
        )
        .await
        .expect("boot");

        // Both names resolve; an unknown name does not.
        let id = |name: &str| taskboard_domain::ConnectorId::from(name);
        assert!(app.connector_commands(&id("a")).is_some());
        assert!(app.connector_commands(&id("b")).is_some());
        assert!(app.connector_commands(&id("ghost")).is_none());

        // A double attach refuses by name (the b11 guard, named).
        let err = app
            .attach_connector(id("a"), any_client())
            .await
            .expect_err("the name is live");
        assert!(
            matches!(err, crate::bootstrap::AttachError::ConnectorNameInUse(ref name) if name.as_str() == "a"),
            "the refusal names the offender"
        );

        // The nudge fans to both: both boards' rows settle.
        let outcome = app
            .engine
            .execute(StateCommand::RequestSync)
            .await
            .expect("nudge accepted");
        assert_eq!(outcome, CommandOutcome::SyncRequested);
        wait_until(&app, Duration::from_secs(5), |state| {
            state.sync.iter().count() == 2
                && state.sync.iter().all(|(_, row)| {
                    matches!(row.phase, taskboard_domain::SyncPhase::Idle)
                        && row.last_success.is_some()
                })
        })
        .await;
        assert_eq!(module_a.cycles(), 1, "a answered the first nudge");
        assert_eq!(module_b.cycles(), 1, "b answered the first nudge");

        // The named detach stops only `a`; `b` still answers a nudge.
        assert_eq!(
            app.detach_connector_named(&id("a")).await,
            DetachOutcome::Detached
        );
        assert!(
            app.connector_commands(&id("a")).is_none(),
            "a is gone from the registry"
        );
        assert!(app.connector_attached(), "b survives the named detach");
        let outcome = app
            .engine
            .execute(StateCommand::RequestSync)
            .await
            .expect("nudge accepted");
        assert_eq!(outcome, CommandOutcome::SyncRequested);
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while module_b.cycles() < 2 {
            assert!(
                std::time::Instant::now() < deadline,
                "b never answered the post-detach nudge"
            );
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        assert_eq!(
            module_a.cycles(),
            1,
            "a ran no cycle after its named detach"
        );

        let outcome = app.shutdown().await;
        assert!(!outcome.actor_aborted);
    }

    /// The authority over a booted N=2 with scripted episodes (D5-13's
    /// integrated pin): a's lost is silent, b's lost fires the global
    /// `NetworkLost`, b's restored fires `NetworkRestored`.
    #[tokio::test]
    async fn the_authority_counts_scripted_episodes_across_two_connectors() {
        use taskboard_domain::{CommandOutcome, StateCommand};
        let mut config = AppConfig::default();
        let dir = tempfile::tempdir().expect("tempdir");
        config.storage.db_path = Some(dir.path().join("taskboard.db"));
        config.validate().expect("config valid");

        let lost = |id: &str| SystemEvent::ConnectorLost(taskboard_domain::ConnectorId::from(id));
        let restored =
            |id: &str| SystemEvent::ConnectorRestored(taskboard_domain::ConnectorId::from(id));
        let modules: Vec<Arc<dyn ConnectorModule>> = vec![
            Arc::new(FakeModule::new("a", vec![])),
            Arc::new(FakeModule::with_events(
                "b",
                vec![],
                vec![lost("a"), lost("b"), lost("b"), restored("b")],
            )),
        ];

        let app = bootstrap_with_modules(
            config,
            refusing_store(),
            Arc::new(crate::notifications::LogSink),
            modules,
            BootIdentity::At(dir.path().to_owned()),
            crate::ui::FrontendPosture::Headless,
        )
        .await
        .expect("boot");
        let mut events = app.system.subscribe();

        // One nudge drives b's whole event script; the authority must
        // emit exactly the two crossings (a's lost alone never crosses).
        let outcome = app
            .engine
            .execute(StateCommand::RequestSync)
            .await
            .expect("nudge accepted");
        assert_eq!(outcome, CommandOutcome::SyncRequested);

        let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
        let mut globals = Vec::new();
        while tokio::time::Instant::now() < deadline && globals.len() < 2 {
            if let Ok(Ok(global @ (SystemEvent::NetworkLost | SystemEvent::NetworkRestored))) =
                tokio::time::timeout(Duration::from_millis(100), events.recv()).await
            {
                globals.push(global);
            }
        }
        assert_eq!(
            globals,
            vec![SystemEvent::NetworkLost, SystemEvent::NetworkRestored],
            "exactly the two all-down crossings, in order"
        );

        let outcome = app.shutdown().await;
        assert!(!outcome.actor_aborted);
    }

    /// A credential-refusing store: `build_and_spawn`'s failure maps onto
    /// the existing typed `BootstrapError` variant (D-14: wrap, not
    /// duplicate) — and unwinds the already-spawned engine.
    /// An accepting credential store: the files-sync gate's happy path.
    #[derive(Debug)]
    struct AcceptingStore;

    impl crate::secrets::CredentialStore for AcceptingStore {
        fn load(
            &self,
            _: &str,
            _: &str,
        ) -> Result<crate::secrets::AppPassword, crate::secrets::CredentialError> {
            Ok(crate::secrets::AppPassword::new("it-password".to_owned()))
        }
        fn store(
            &self,
            _: &str,
            _: &str,
            _: crate::secrets::AppPassword,
        ) -> Result<(), crate::secrets::CredentialError> {
            Ok(())
        }
        fn delete(&self, _: &str, _: &str) -> Result<(), crate::secrets::CredentialError> {
            Ok(())
        }
    }

    fn files_sync_enabled_config(dir: &std::path::Path) -> AppConfig {
        let mut config = AppConfig::default();
        config.nextcloud.server_url = Some("https://nc.example".into());
        config.nextcloud.username = Some("alice".into());
        config.storage.db_path = Some(dir.join("taskboard.db"));
        config.files_sync.enabled = true;
        config.validate().expect("valid world");
        config
    }

    /// The dispatch's bootstrap pin: absent `[files_sync]` ⇒ no spec
    /// and no spawn (behavior-level, through the real boot).
    #[tokio::test]
    async fn absent_files_sync_spawns_nothing() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut config = AppConfig::default();
        config.storage.db_path = Some(dir.path().join("taskboard.db"));
        config.validate().expect("valid");
        let app = bootstrap_with_modules(
            config,
            refusing_store(),
            Arc::new(crate::notifications::LogSink),
            Vec::new(),
            BootIdentity::At(dir.path().to_owned()),
            crate::ui::FrontendPosture::Headless,
        )
        .await
        .expect("boot");
        assert!(app.files_sync_status.is_none(), "nothing spawned");
        // The lane routing (DR-8 D-ES2): with the substrate off, the
        // lane's sender dropped at boot and the engine's arm latched
        // closed — the loop keeps serving commands regardless.
        let outcome = app
            .engine
            .execute(taskboard_domain::StateCommand::RequestSync)
            .await
            .expect("the engine serves with the lane closed");
        assert!(matches!(
            outcome,
            taskboard_domain::CommandOutcome::NoOp
                | taskboard_domain::CommandOutcome::SyncRequested
        ));
        app.shutdown().await;
    }

    /// The mode-agnostic pin (D-SF18): a kiosk is a device of the
    /// fleet — the spawn decision has no run-mode arm.
    #[test]
    fn enabled_files_sync_spawns_under_kiosk() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut config = files_sync_enabled_config(dir.path());
        config.app.mode = crate::config::AppMode::Kiosk;
        assert!(
            files_sync_spawn_decision(&config).is_some(),
            "no kiosk exclusion exists"
        );
    }

    /// Enabled + standalone ⇒ the config error fires upstream (the
    /// decision never sees an invalid config).
    #[test]
    fn enabled_files_sync_without_nextcloud_is_rejected_upstream() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut config = AppConfig::default();
        config.storage.db_path = Some(dir.path().join("t.db"));
        config.files_sync.enabled = true;
        match config.validate() {
            Err(crate::config::ConfigError::FilesSyncWithoutNextcloud { .. }) => {}
            other => panic!("expected the typed rejection, got {other:?}"),
        }
    }

    /// The spawn gate's credential failure unwinds the boot with the
    /// typed error — nothing keeps running behind the failure.
    #[tokio::test]
    async fn files_sync_credential_failure_unwinds_the_boot() {
        let dir = tempfile::tempdir().expect("tempdir");
        let config = files_sync_enabled_config(dir.path());
        let outcome = bootstrap_with_modules(
            config,
            refusing_store(),
            Arc::new(crate::notifications::LogSink),
            Vec::new(),
            BootIdentity::At(dir.path().to_owned()),
            crate::ui::FrontendPosture::Headless,
        )
        .await;
        match outcome {
            Err(BootstrapError::FilesSyncCredential(_)) => {}
            other => panic!("expected FilesSyncCredential, got {other:?}"),
        }
    }

    /// The decision's purity: it reads only config — a spec for a
    /// Nextcloud default connector carries the shared identity.
    #[test]
    fn files_sync_spawn_decision_derives_from_the_default_connector() {
        let dir = tempfile::tempdir().expect("tempdir");
        let config = files_sync_enabled_config(dir.path());
        let spec = files_sync_spawn_decision(&config).expect("enabled + nextcloud");
        assert_eq!(spec.server_url, "https://nc.example");
        assert_eq!(spec.username, "alice");
        assert_eq!(spec.identity.as_str(), FILES_SYNC_CONNECTOR_NAME);
    }

    /// The anchor is a choice (round-6 D-6.6): a named anchor spawns
    /// under *that* connector's account while the actor identity
    /// stays the fixed per-device `files-sync` kebab (the lane is the
    /// substrate, not the account, #723).
    #[test]
    fn files_sync_spawn_decision_follows_the_named_anchor() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut config = files_sync_enabled_config(dir.path());
        config.sync.connectors = Some(vec![
            crate::config::ConnectorCfg {
                name: "work".into(),
                backend: SyncBackend::Nextcloud,
                server_url: "https://a.example".into(),
                username: "alice".into(),
            },
            crate::config::ConnectorCfg {
                name: "home".into(),
                backend: SyncBackend::Nextcloud,
                server_url: "https://b.example".into(),
                username: "bob".into(),
            },
        ]);
        config.nextcloud.server_url = None;
        config.nextcloud.username = None;
        config.files_sync.anchor = Some("home".into());
        config.validate().expect("valid anchored world");

        let spec = files_sync_spawn_decision(&config).expect("enabled + resolvable anchor");
        assert_eq!(spec.server_url, "https://b.example");
        assert_eq!(spec.username, "bob");
        assert_eq!(spec.identity.as_str(), FILES_SYNC_CONNECTOR_NAME);
    }

    /// The spawn identity constant is kebab (the `DEFAULT_CONNECTOR_
    /// NAME` pin's twin): the gate's `expect` cannot fail by
    /// construction.
    #[test]
    fn the_files_sync_connector_name_is_kebab() {
        assert!(taskboard_domain::ConnectorId::is_kebab_name(
            FILES_SYNC_CONNECTOR_NAME
        ));
    }

    /// The happy path end-to-end: enabled + accepting credentials ⇒
    /// the actor spawned and the status watch is live.
    #[tokio::test]
    async fn enabled_files_sync_spawns_the_actor_and_the_status_watch() {
        let dir = tempfile::tempdir().expect("tempdir");
        let config = files_sync_enabled_config(dir.path());
        let app = bootstrap_with_modules(
            config,
            Arc::new(AcceptingStore),
            Arc::new(crate::notifications::LogSink),
            Vec::new(),
            BootIdentity::At(dir.path().to_owned()),
            crate::ui::FrontendPosture::Headless,
        )
        .await
        .expect("boot");
        assert!(
            app.files_sync_status.is_some(),
            "the status watch rides the boot"
        );
        app.shutdown().await;
    }

    // -- the shutdown drain contract (#1085, option (a)) -------------

    /// The wall-clock guard shared by the stalled-origin waits (the
    /// hang bound; paused time advances only inside these loops).
    const DRAIN_WALL: std::time::Duration = std::time::Duration::from_secs(30);

    /// The gate state of the stalled origin: the attach ceremony is
    /// answered instantly; the steady cycle's devices listing parks
    /// until exactly one release ticket is granted; everything after
    /// that release stalls forever.
    #[derive(Default)]
    struct StalledGate {
        devices_listings: std::sync::atomic::AtomicUsize,
        tickets: std::sync::atomic::AtomicUsize,
        parked: std::sync::atomic::AtomicBool,
        released: std::sync::atomic::AtomicBool,
    }

    /// A local `WebDAV` origin that parks the in-flight cycle (the
    /// #1085 staging): a real `WebDavFilesTransport` against a TCP
    /// server under the test's control — no transport seam needed,
    /// the production client is the one that parks.
    struct StalledOrigin {
        addr: std::net::SocketAddr,
        gate: Arc<StalledGate>,
    }

    /// The empty Depth-1 listing body (no members).
    const EMPTY_LISTING: &str = "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<d:multistatus xmlns:d=\"DAV:\"></d:multistatus>";

    impl StalledOrigin {
        /// Spawns the listener and its per-connection handlers onto
        /// the ambient runtime.
        async fn spawn() -> Self {
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
                .await
                .expect("bind the stalled origin");
            let addr = listener.local_addr().expect("local addr");
            let gate = Arc::new(StalledGate::default());
            let handler_gate = Arc::clone(&gate);
            tokio::spawn(async move {
                while let Ok((stream, _)) = listener.accept().await {
                    let gate = Arc::clone(&handler_gate);
                    tokio::spawn(serve(stream, gate));
                }
            });
            Self { addr, gate }
        }

        /// True while the steady cycle's devices listing is parked.
        fn parked(&self) -> bool {
            self.gate.parked.load(std::sync::atomic::Ordering::SeqCst)
        }

        /// The gate counters, in gate order — the park-timeout
        /// assertion's failure message reads them.
        fn debug(&self) -> (usize, usize, bool, bool) {
            (
                self.gate
                    .devices_listings
                    .load(std::sync::atomic::Ordering::SeqCst),
                self.gate.tickets.load(std::sync::atomic::Ordering::SeqCst),
                self.gate.parked.load(std::sync::atomic::Ordering::SeqCst),
                self.gate.released.load(std::sync::atomic::Ordering::SeqCst),
            )
        }

        /// Grant exactly one release ticket (the test's controlled
        /// un-park of the in-flight listing).
        fn release(&self) {
            self.gate
                .tickets
                .store(1, std::sync::atomic::Ordering::SeqCst);
        }
    }

    /// Serves one keep-alive connection against the gate: read a
    /// request head (+ body), decide, respond — or park.
    async fn serve(mut stream: tokio::net::TcpStream, gate: Arc<StalledGate>) {
        use tokio::io::AsyncReadExt as _;
        let mut buf: Vec<u8> = Vec::new();
        loop {
            // Read one request head.
            let head_end = loop {
                if let Some(pos) = find_head_end(&buf) {
                    break pos;
                }
                let mut chunk = [0u8; 4096];
                let Ok(read) = stream.read(&mut chunk).await else {
                    return;
                };
                if read == 0 {
                    return; // closed
                }
                buf.extend_from_slice(&chunk[..read]);
            };
            let head = String::from_utf8_lossy(&buf[..head_end]).into_owned();
            let mut lines = head.split("\r\n");
            let first = lines.next().unwrap_or_default();
            let mut parts = first.split(' ');
            let method = parts.next().unwrap_or_default().to_owned();
            let path = parts.next().unwrap_or_default().to_owned();
            let content_length = head
                .split("\r\n")
                .find_map(|line| {
                    let (name, value) = line.split_once(':')?;
                    name.trim()
                        .eq_ignore_ascii_case("content-length")
                        .then(|| value.trim().parse::<usize>().ok())?
                })
                .unwrap_or(0);
            let body_end = head_end + 4 + content_length;
            while buf.len() < body_end {
                let mut chunk = [0u8; 4096];
                let Ok(read) = stream.read(&mut chunk).await else {
                    return;
                };
                if read == 0 {
                    return;
                }
                buf.extend_from_slice(&chunk[..read]);
            }
            buf.drain(..body_end);

            // The gate: the second devices listing is the steady
            // cycle's — park it until a ticket, then mark the release.
            let is_devices_listing = method == "PROPFIND" && path.ends_with("taskboard/devices/");
            if is_devices_listing {
                let seen = gate
                    .devices_listings
                    .fetch_add(1, std::sync::atomic::Ordering::SeqCst)
                    + 1;
                if seen == 1 {
                    respond(&mut stream, 207, "Multi-Status", EMPTY_LISTING).await;
                    continue;
                }
                gate.parked.store(true, std::sync::atomic::Ordering::SeqCst);
                loop {
                    // Guarded decrement (single waiter): without the
                    // load guard the unsigned count wraps on the first
                    // empty tick and the second fetch reads a huge
                    // "ticket" — the gate would self-release.
                    if gate.tickets.load(std::sync::atomic::Ordering::SeqCst) > 0
                        && gate
                            .tickets
                            .fetch_sub(1, std::sync::atomic::Ordering::SeqCst)
                            > 0
                    {
                        break;
                    }
                    tokio::time::sleep(std::time::Duration::from_millis(5)).await;
                }
                gate.parked
                    .store(false, std::sync::atomic::Ordering::SeqCst);
                gate.released
                    .store(true, std::sync::atomic::Ordering::SeqCst);
                respond(&mut stream, 207, "Multi-Status", EMPTY_LISTING).await;
                continue;
            }
            if gate.released.load(std::sync::atomic::Ordering::SeqCst) {
                // Post-release: the checkpoint abort's world never gets
                // here (the actor exits at the listing boundary); the
                // old contract's world pins exactly here, forever.
                std::future::pending::<()>().await;
            }
            let (status, reason): (u16, &str) = match method.as_str() {
                "MKCOL" | "PUT" => (201, "Created"),
                _ => (404, "Not Found"),
            };
            respond(&mut stream, status, reason, "").await;
        }
    }

    fn find_head_end(buf: &[u8]) -> Option<usize> {
        buf.windows(4).position(|w| w == b"\r\n\r\n")
    }

    async fn respond(stream: &mut tokio::net::TcpStream, status: u16, reason: &str, body: &str) {
        use tokio::io::AsyncWriteExt as _;
        let response = format!(
            "HTTP/1.1 {status} {reason}\r\nContent-Type: application/xml\r\n\
             Content-Length: {}\r\nETag: \"stalled\"\r\n\r\n{body}",
            body.len(),
        );
        let _ = stream.write_all(response.as_bytes()).await;
        let _ = stream.flush().await;
    }

    /// The teardown inversion (#1085): shutdown while a files cycle is
    /// parked mid-flight completes inside one join budget — the actor
    /// unwinds at the cycle's checkpoint, the engine's user-data drain
    /// satisfies, and every join succeeds (`degraded()` false). The
    /// 30 s three-budget trace is the contract this inverts: the old
    /// between-cycles-only Shutdown check held the engine's lane until
    /// the in-flight cycle finished, burning every join budget.
    ///
    /// Real wall clock, deliberately: the paused test clock is
    /// incompatible with boot (the sqlx pool's connect timeout fires
    /// under auto-advance before the sqlite connect completes), and
    /// the asserted facts are the join budgets themselves. The 1 s
    /// budget + 1 s poll make the arithmetic tight and fast; the
    /// abort mechanism itself is pinned deterministically (paused
    /// clock, `ParkOnDevices` parking) at the actor level.
    #[tokio::test]
    async fn a_shutdown_during_an_in_flight_files_cycle_drains_within_one_join_budget() {
        let origin = StalledOrigin::spawn().await;
        let dir = tempfile::tempdir().expect("tempdir");
        let mut config = files_sync_enabled_config(dir.path());
        config.nextcloud.server_url = Some(format!("http://{}", origin.addr));
        // Tight arithmetic: the in-flight cycle parks within a second
        // of boot, and each join budget is a single second — the old
        // contract burned three of them, the checkpoint contract
        // burns none.
        config.app.shutdown_timeout_secs = 1;
        config.sync.poll_interval_secs = 1;
        config.validate().expect("valid world");
        let app = bootstrap_with_modules(
            config,
            Arc::new(AcceptingStore),
            Arc::new(crate::notifications::LogSink),
            Vec::new(),
            BootIdentity::At(dir.path().to_owned()),
            crate::ui::FrontendPosture::Headless,
        )
        .await
        .expect("boot");
        // The steady cycle parks on its devices listing (the attach
        // cycle answered instantly): the in-flight state is staged.
        // Predicate-with-deadline polling, no fixed waits.
        let parked_deadline = std::time::Instant::now() + DRAIN_WALL;
        while !origin.parked() {
            tokio::time::sleep(Duration::from_millis(20)).await;
            assert!(
                std::time::Instant::now() < parked_deadline,
                "the steady cycle never parked on its devices listing; \
                 gate={:?} status={:?}",
                origin.debug(),
                app.files_sync_status.as_ref().map(|rx| rx.borrow().clone())
            );
        }
        // The probe's subscription predates the shutdown: receiving
        // `Shutdown` proves the broadcast was sent. The yields hand the
        // scheduler to the actor's forwarder (woken by the same send)
        // so the cancel flag is tripped before the release is granted.
        let mut shutdown_probe = app.system.subscribe();
        let t0 = std::time::Instant::now();
        let shutdown = tokio::spawn(async move { app.shutdown().await });
        let broadcast = loop {
            match shutdown_probe.recv().await {
                Ok(event) => break event,
                Err(broadcast::error::RecvError::Closed) => {
                    panic!("the system broadcast closed before Shutdown")
                }
                Err(broadcast::error::RecvError::Lagged(_)) => {}
            }
        };
        assert!(matches!(broadcast, SystemEvent::Shutdown));
        for _ in 0..10 {
            tokio::task::yield_now().await;
        }
        origin.release();
        // The joins resolve within one budget: bounded wait with the
        // wall guard.
        let outcome = {
            let deadline = std::time::Instant::now() + DRAIN_WALL;
            while !shutdown.is_finished() {
                tokio::time::sleep(Duration::from_millis(5)).await;
                assert!(
                    std::time::Instant::now() < deadline,
                    "shutdown never finished within the staged horizon"
                );
            }
            shutdown.await.expect("join the shutdown task")
        };
        let elapsed = t0.elapsed();
        assert!(
            elapsed < Duration::from_secs(1),
            "shutdown drained within one join budget, took {elapsed:?}"
        );
        assert!(
            !outcome.degraded(),
            "no join burned its budget: {outcome:?}"
        );
    }

    #[tokio::test]
    async fn module_build_failure_maps_onto_the_typed_bootstrap_error() {
        let mut config = AppConfig::default();
        let dir = tempfile::tempdir().expect("tempdir");
        config.storage.db_path = Some(dir.path().join("taskboard.db"));
        config.nextcloud.server_url = Some("https://cloud.example.com".into());
        config.nextcloud.username = Some("alice".into());
        config.validate().expect("config valid");
        // A resolved nextcloud backend synthesizes the real module, whose
        // credential load refuses: the loop maps the error and unwinds.
        let err = bootstrap_in(
            config,
            refusing_store(),
            Arc::new(crate::notifications::LogSink),
            BootIdentity::At(dir.path().to_owned()),
            crate::ui::FrontendPosture::Headless,
        )
        .await
        .expect_err("credential failure surfaces");
        assert!(matches!(err, BootstrapError::Credential(_)));
    }
}

/// The boot diagnosis' pins (round-3 chunk 7, D31): structural — the
/// stub probe answers without a bus, the enum is the assertion, and
/// the log-only posture is the fact that neither outcome is an error.
#[cfg(test)]
mod sink_diagnosis_tests {
    use super::{
        DesktopServerProbe, ProbeFuture, ServerInfo, ServerProbe, SinkDiagnosis,
        diagnose_desktop_sink,
    };
    use std::sync::Arc;

    #[derive(Debug)]
    struct StubProbe(Result<ServerInfo, Arc<dyn std::error::Error + Send + Sync>>);

    impl ServerProbe for StubProbe {
        fn server_info(&self) -> ProbeFuture<'_> {
            Box::pin(async move {
                self.0
                    .clone()
                    .map_err(|err| Arc::clone(&err) as Arc<dyn std::error::Error + Send + Sync>)
            })
        }
    }

    fn server() -> ServerInfo {
        ServerInfo {
            name: "plasma".into(),
            vendor: "KDE".into(),
            version: "6.6".into(),
        }
    }

    #[tokio::test]
    async fn a_resolved_server_diagnosis_is_available() {
        let diagnosis = diagnose_desktop_sink(&StubProbe(Ok(server()))).await;
        assert_eq!(
            diagnosis,
            SinkDiagnosis::Available {
                name: "plasma".into(),
                vendor: "KDE".into(),
                version: "6.6".into(),
            }
        );
    }

    #[tokio::test]
    async fn an_unreachable_server_diagnosis_is_unavailable_and_boot_proceeds() {
        // Log-only ceiling: the diagnosis is a value, not a boot
        // failure — the call returns Ok-shaped and the boot continues.
        let diagnosis =
            diagnose_desktop_sink(&StubProbe(Err(Arc::new(std::io::Error::other("no bus"))))).await;
        assert_eq!(diagnosis, SinkDiagnosis::Unavailable);
    }

    #[tokio::test]
    async fn the_production_probe_compiles_and_types() {
        // The real call site: whatever this machine answers, the
        // outcome is one of the two diagnosis shapes.
        let diagnosis = diagnose_desktop_sink(&DesktopServerProbe).await;
        assert!(matches!(
            diagnosis,
            SinkDiagnosis::Available { .. } | SinkDiagnosis::Unavailable
        ));
    }
}

/// One bounded attempt at the engine flush inside a graceful shutdown.
/// Returns false when the budget expired (the flush was abandoned —
/// per-command durability means the abandon loses nothing the bounded
/// joins around it don't already surface as a degraded drain); true
/// when the flush barrier resolved within the budget.
async fn flush_bounded(engine: &EngineHandle, budget: Duration) -> bool {
    match tokio::time::timeout(budget, engine.flush()).await {
        Ok(()) => true,
        Err(_elapsed) => {
            tracing::warn!("engine flush missed its shutdown budget; abandoning it");
            false
        }
    }
}

#[cfg(test)]
mod flush_budget_tests {
    use super::*;
    use std::sync::Mutex as StdMutex;
    use taskboard_domain::idgen::IdGenerator as _;
    use taskboard_domain::persistence::{BoxFuture, RepositoryError, StateRepository};
    use taskboard_domain::test_support::{CountingIds, InMemoryRepository};
    use taskboard_state::DayRollConfig;
    use tokio::sync::oneshot;

    /// One live board with a deterministic id (the state suite's board
    /// fixture shape, inlined — the app crate has no shared fixture for
    /// it).
    fn seed_board_state(title: &str) -> taskboard_domain::PersistedState {
        let ids = CountingIds::new();
        let board = taskboard_domain::Board {
            id: ids.new_board_id(),
            remote: None,
            title: title.into(),
            color: taskboard_domain::Color::new("0000ff"),
            archived: false,
            deleted: false,
            clocks: taskboard_domain::BoardClocks {
                color: taskboard_domain::BoardClocks::epoch(),
                archived: taskboard_domain::BoardClocks::epoch(),
                deleted: taskboard_domain::BoardClocks::epoch(),
                title: taskboard_domain::BoardClocks::epoch(),
            },
            authors: taskboard_domain::entities::BoardAuthors::default(),
            remote_seen: None,
        };
        let mut state = taskboard_domain::PersistedState::default();
        state.boards.insert(board.id, board);
        state
    }

    /// Delegates to an in-memory repository, but the *first* apply parks
    /// until the fence's sender is dropped — the deterministic wedge the
    /// flush test needs (the flush barrier wedges exactly on an engine
    /// envelope parked inside `repo.apply`).
    #[derive(Debug)]
    struct FencedRepository {
        inner: InMemoryRepository,
        entered_tx: mpsc::Sender<()>,
        fence: StdMutex<Option<oneshot::Receiver<()>>>,
    }

    impl StateRepository for FencedRepository {
        fn load(&self) -> BoxFuture<'_, Result<taskboard_domain::PersistedState, RepositoryError>> {
            self.inner.load()
        }

        fn apply(
            &self,
            actions: Vec<taskboard_domain::PersistenceAction>,
        ) -> BoxFuture<'_, Result<(), RepositoryError>> {
            Box::pin(async move {
                let _ = self.entered_tx.try_send(());
                let parked = self.fence.lock().expect("poisoned").take();
                if let Some(rx) = parked {
                    let _ = rx.await;
                }
                self.inner.apply(actions).await
            })
        }
    }

    /// F9-02: the pre-join engine flush is bounded, not unbounded. With
    /// storage wedged inside `repo.apply`, the flush misses its budget
    /// (false) instead of hanging shutdown; once the wedge is released,
    /// the same flush resolves (true). Paused time: the budget expiry is
    /// virtual-clock deterministic, and the outer net turns a regression
    /// to an unbounded flush into a failure, not a hang.
    #[tokio::test(start_paused = true)]
    async fn the_shutdown_flush_misses_its_budget_when_storage_wedges() {
        let budget = Duration::from_secs(5);
        let net = Duration::from_secs(120);
        tokio::time::timeout(net, async {
            let state = seed_board_state("board");
            let (entered_tx, mut entered_rx) = mpsc::channel(1);
            let (fence_tx, fence_rx) = oneshot::channel();
            let repo: Arc<dyn StateRepository> = Arc::new(FencedRepository {
                inner: InMemoryRepository::with_state(state),
                entered_tx,
                fence: StdMutex::new(Some(fence_rx)),
            });
            let (sync_out, _sync_in) = mpsc::channel::<taskboard_domain::SyncCommand>(8);
            let (report_tx, report_rx) = mpsc::channel::<taskboard_domain::SyncReport>(8);
            let (system_tx, system_rx) = broadcast::channel::<taskboard_domain::SystemEvent>(8);
            let (notifier, _notifications) = mpsc::channel::<taskboard_domain::NotifierMessage>(64);
            let (handle, engine_join) = taskboard_state::spawn_state_engine(
                repo,
                Arc::new(CountingIds::new()),
                Arc::new(taskboard_domain::test_support::FrozenClock::from_secs(
                    36_000,
                )),
                sync_out,
                report_rx,
                system_tx.clone(),
                system_rx,
                notifier,
                taskboard_domain::SettingsSnapshot::default(),
                DayRollConfig::disabled(),
                None,
            )
            .await
            .expect("engine boots");
            let board = *handle
                .shared_state()
                .load()
                .boards
                .keys()
                .next()
                .expect("one board");

            // A mutating command parks the engine inside `repo.apply` —
            // the only state a flush barrier can wedge on.
            handle.dispatch(taskboard_domain::StateCommand::CreateStack {
                board,
                title: "backlog".into(),
                order: 1,
            });
            entered_rx.recv().await.expect("the engine entered apply");

            let missed = flush_bounded(&handle, budget).await;
            assert!(
                !missed,
                "the flush must miss its budget while storage is wedged"
            );

            drop(fence_tx); // release the wedge
            let met = flush_bounded(&handle, budget).await;
            assert!(met, "the flush must resolve once storage is unwedged");

            // Close every engine-inbox source so the join resolves:
            // the reports sender is the engine's input the test holds.
            system_tx.send(taskboard_domain::SystemEvent::Shutdown).ok();
            drop(report_tx);
            drop(handle);
            drop(system_tx);
            let _ = engine_join.await;
        })
        .await
        .expect("the flush test stayed inside its outer deadline");
    }
}

#[cfg(test)]
mod system_logger_tests {
    use super::*;
    use std::sync::Mutex as StdMutex;

    /// F9-06: the logger continues past a `Lagged` backlog — the events
    /// sent *after* the overflow still reach the observer. Red against
    /// the old exit-on-first-Lagged shape (the observer never saw the
    /// post-gap event); the typed `SystemEvent`s are the assertion, no
    /// text matching.
    #[tokio::test]
    async fn the_system_logger_resumes_past_a_lagged_backlog() {
        let (system, _) = broadcast::channel::<SystemEvent>(1);
        let mut events = system.subscribe();

        // Fill the buffer exactly, drain it from the test's own
        // receiver so the logger's receiver is the only subscriber.
        system.send(SystemEvent::Shutdown).expect("sent");
        events.recv().await.expect("drained");

        // Overflow the capacity-1 buffer: the logger's next recv is a
        // `Lagged`, then it resyncs onto the retained newest event.
        system.send(SystemEvent::NetworkLost).ok();
        system.send(SystemEvent::NetworkRestored).ok();
        drop(system); // close the channel so the loop can finish

        let observed: StdMutex<Vec<SystemEvent>> = StdMutex::new(Vec::new());
        // Guarded so a regression to a hang fails instead of stalling.
        let _ = tokio::time::timeout(
            std::time::Duration::from_secs(10),
            log_system_events(&mut events, &mut |event| {
                observed.lock().expect("poisoned").push(event);
            }),
        )
        .await
        .expect("the logger loop terminated");

        let seen = observed.into_inner().expect("poisoned");
        assert_eq!(seen, vec![SystemEvent::NetworkRestored]);
    }
}

#[cfg(test)]
mod device_identity_tests {
    use super::*;

    /// T-JOURNEY-1 (identity half): the first boot mints `device.json`
    /// exactly once (no files-sync configured — the identity is
    /// boot-wide, not a sync-config side effect); the second boot
    /// reuses the same identity; and the handoff maps the device id
    /// onto the planner's `AuthorId` losslessly.
    #[tokio::test]
    async fn identity_mints_once_reuses_on_second_boot_and_maps_to_author() {
        let dir = tempfile::tempdir().expect("tempdir");
        let clock = taskboard_domain::SystemClock;

        let first = resolve_device_identity_at(dir.path().to_path_buf(), &clock)
            .await
            .expect("the platform home exists");
        let created_at = std::fs::metadata(dir.path().join("device.json"))
            .expect("device.json exists after the first boot");

        let second = resolve_device_identity_at(dir.path().to_path_buf(), &clock)
            .await
            .expect("second boot");
        assert_eq!(first, second, "the second boot reuses the minted identity");
        let after = std::fs::metadata(dir.path().join("device.json")).expect("still there");
        assert_eq!(
            created_at.len(),
            after.len(),
            "the file is loaded, never re-minted"
        );

        let author = taskboard_domain::ids::AuthorId::from_uuid(first.as_uuid());
        assert_eq!(author.as_uuid(), second.as_uuid());
    }
}

/// The session config actors' bootstrap seam tests (journey W-3,
/// #909; the pair, #1998).
#[cfg(test)]
mod config_watcher_tests {
    use super::*;
    use crate::test_support::StandaloneFixture;

    /// `us1_s1_watcher_spawns_with_engine_handle_and_shutdown_ordering`
    /// (journey US-1/S1 + W-3; the name is the 2026-11-18 config-reload
    /// plan's W-3 evidence and stays): the config actor pair spawns
    /// against a booted core — the watcher with the engine handle and
    /// the resolved config path, the observer beside it — and the
    /// graceful `Shutdown` broadcast ends both (the shutdown ordering
    /// contract, asserted on both join handles).
    #[tokio::test]
    async fn us1_s1_watcher_spawns_with_engine_handle_and_shutdown_ordering() {
        let fixture = crate::test_support::standalone_boot_fixture("watch-spawn").await;
        let actors = spawn_session_config_actors(&fixture.app, fixture.config_path.clone());
        let watcher = actors.watcher.expect("the watcher spawned");

        // Shutdown ordering: the same graceful broadcast every other
        // actor drains on ends the pair.
        fixture
            .app
            .system
            .send(SystemEvent::Shutdown)
            .expect("the config actors subscribe");
        tokio::time::timeout(std::time::Duration::from_secs(10), watcher)
            .await
            .expect("the watcher ended on Shutdown within the budget")
            .expect("the watcher task joined cleanly");
        tokio::time::timeout(std::time::Duration::from_secs(10), actors.remerge)
            .await
            .expect("the observer ended on Shutdown within the budget")
            .expect("the observer task joined cleanly");
        fixture.app.shutdown().await;
    }

    /// The typed setup-failure fallback (US-1/S1 escape): a resolved
    /// path whose parent directory does not exist refuses the watch —
    /// no watcher task spawns, ONE typed `WatcherDisabled` broadcast
    /// fires, and the session degrades (never a poll fallback, never a
    /// panic). The observer half is independent of the watcher's
    /// platform setup: it still spawns and still drains the graceful
    /// `Shutdown`.
    #[tokio::test]
    async fn a_setup_failure_degrades_typed_with_one_watcher_disabled_broadcast() {
        let fixture = crate::test_support::standalone_boot_fixture("watch-fallback").await;
        let mut events = fixture.app.system.subscribe();
        let missing = fixture.app_dir_missing_config();
        let actors = spawn_session_config_actors(&fixture.app, missing);
        assert!(
            actors.watcher.is_none(),
            "no watcher task spawned on the fallback"
        );
        let mut disabled = 0_u32;
        while let Ok(event) = events.try_recv() {
            if matches!(
                event,
                SystemEvent::ConfigReload(taskboard_domain::ConfigReloadOutcome::WatcherDisabled)
            ) {
                disabled += 1;
            }
        }
        assert_eq!(disabled, 1, "one typed broadcast, never a loop");
        fixture
            .app
            .system
            .send(SystemEvent::Shutdown)
            .expect("the observer subscribes");
        tokio::time::timeout(std::time::Duration::from_secs(10), actors.remerge)
            .await
            .expect("the observer ended on Shutdown within the budget")
            .expect("the observer task joined cleanly");
        fixture.app.shutdown().await;
    }

    impl StandaloneFixture {
        /// A config path inside a directory that does not exist — the
        /// setup-failure fixture (the watch refuses: no inotify watch
        /// can arm on a missing directory).
        fn app_dir_missing_config(&self) -> std::path::PathBuf {
            self.dir.path().join("missing-dir").join("taskboard.toml")
        }
    }
}
