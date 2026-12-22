// SPDX-License-Identifier: AGPL-3.0-only
//! Hierarchical application configuration (ADR 0008).
//!
//! Provider chain: built-in defaults → `taskboard.toml` → `TASKBOARD_*`
//! environment (`__` nests: `TASKBOARD_SYNC__POLL_INTERVAL_SECS` →
//! `sync.poll_interval_secs`). The config is **secret-free by
//! construction**: every table rejects unknown keys, so a `token` or
//! `password` key cannot even decode — credentials resolve through
//! [`crate::secrets`] instead.
//!
//! Semantic problems (missing required fields, invalid values) surface
//! as typed [`ConfigError`] variants through [`AppConfig::validate`];
//! provider failures collapse into [`ConfigError::Decode`] whose source
//! is logged, never pattern-matched.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::Duration;

use figment::providers::{Env, Format, Serialized, Toml};
use figment::{Figment, Profile, Provider};
use serde::{Deserialize, Serialize};

use taskboard_sync_nextcloud::SyncActorConfig;

/// Default file consulted when neither `--config` nor `TASKBOARD_CONFIG`
/// names one; absent means "defaults only", never an error. Also the
/// write fallback when an existing CWD file is the active config or the
/// platform has no config dir (see [`AppConfig::write_path`]).
pub const DEFAULT_CONFIG_PATH: &str = "./taskboard.toml";

/// The prefix every environment override carries.
pub const ENV_PREFIX: &str = "TASKBOARD_";

/// The test-sandbox sentinel (#1554): every test helper that spawns
/// the `taskboard` binary plants this variable after scrubbing the
/// inherited `TASKBOARD_*` set, and config resolution then refuses —
/// typed [`ConfigError::SandboxedRealHomePath`] — any consulted path
/// under the real home directory, so a bare or under-configured
/// sandboxed invocation can never open the operator's real board
/// store. Presence (any value) arms the guard; operators, kiosk
/// appliances, and deploys never set it.
pub const SANDBOX_SENTINEL_ENV: &str = "TASKBOARD_TEST_SANDBOX";

/// The test-sandbox home override (#1561): consulted only when
/// [`SANDBOX_SENTINEL_ENV`] is armed, redirecting platform directory
/// reads (`data_dir`, `config_dir`, `document_dir`) under an isolated
/// absolute path on every platform so from-scratch binary tests keep
/// the guard armed without consulting the real home.
pub const SANDBOX_HOME_ENV: &str = crate::platform_dirs::SANDBOX_HOME_ENV;

/// `[sync] poll_interval_secs`: idle wait between cycles after a success.
pub const DEFAULT_POLL_INTERVAL_SECS: u64 = 30;
/// `[sync] backoff_initial_secs`: first failure backoff.
pub const DEFAULT_BACKOFF_INITIAL_SECS: u64 = 5;
/// `[sync] backoff_max_secs`: backoff saturation.
pub const DEFAULT_BACKOFF_MAX_SECS: u64 = 300;

/// `[sync] http_connect_timeout_secs`: the dial bound of every Nextcloud
/// HTTP client. Derived const-eval from
/// `taskboard_sync_nextcloud::CONNECT_TIMEOUT` — the const is the single
/// definition (plan D-1 of the configurable-timeouts chunk); editing the
/// transport const moves this default with it.
pub const DEFAULT_HTTP_CONNECT_TIMEOUT_SECS: u64 =
    taskboard_sync_nextcloud::CONNECT_TIMEOUT.as_secs();
/// `[sync] http_read_timeout_secs`: the idle-read bound of every
/// Nextcloud HTTP client (reqwest `read_timeout` semantics: the bound
/// covers the gap between bytes, never a total transfer). Derived
/// const-eval, like [`DEFAULT_HTTP_CONNECT_TIMEOUT_SECS`].
pub const DEFAULT_HTTP_READ_TIMEOUT_SECS: u64 = taskboard_sync_nextcloud::READ_TIMEOUT.as_secs();

/// The enforced inclusive upper bound for both `[sync] http_*_timeout_secs`
/// keys (plan D-2): a unit mistake (milliseconds pasted as seconds) must
/// not silently disable transport failure detection — a hung attempt
/// wedges the sync actor inline (#1485). 3600 s is far beyond any
/// legitimate dial or idle-read bound while still allowing
/// pathological-but-intentional satellite-link installs.
pub const HTTP_TIMEOUT_MAX_SECS: u64 = 3600;

/// Compile-time pin (plan D-1): the two transport crates cannot see each
/// other, so the equality of their timeout consts is asserted here, where
/// both are visible — a unit-pasting (30 000 "ms") in one crate fails the
/// build, not a user's evening.
const _: () = assert!(
    taskboard_sync_nextcloud::CONNECT_TIMEOUT.as_secs()
        == taskboard_sync_files_nextcloud::client::CONNECT_TIMEOUT.as_secs()
        && taskboard_sync_nextcloud::CONNECT_TIMEOUT.subsec_nanos()
            == taskboard_sync_files_nextcloud::client::CONNECT_TIMEOUT.subsec_nanos()
        && taskboard_sync_nextcloud::READ_TIMEOUT.as_secs()
            == taskboard_sync_files_nextcloud::client::READ_TIMEOUT.as_secs()
        && taskboard_sync_nextcloud::READ_TIMEOUT.subsec_nanos()
            == taskboard_sync_files_nextcloud::client::READ_TIMEOUT.subsec_nanos(),
    "the two transport crates' timeout consts must agree",
);

/// `[app] shutdown_timeout_secs`: graceful-shutdown budget per actor join.
pub const DEFAULT_SHUTDOWN_TIMEOUT_SECS: u64 = 10;

/// `[ui] scale`: the default token multiplier (§6.1 of the GUI Phase 7
/// design; 1.0 = the designed baseline dimensions).
pub const DEFAULT_UI_SCALE: f64 = 1.0;

/// `[ui] scale`'s enforced range bounds (inclusive), per the design's
/// "clamped 0.5–3.0" — enforced, never silently clamped. Delegates to
/// the `UiScale` quantity's consts (same numbers, one source).
pub const UI_SCALE_MIN: f64 = taskboard_ui_slint::UiScale::MIN;
/// See [`UI_SCALE_MIN`].
pub const UI_SCALE_MAX: f64 = taskboard_ui_slint::UiScale::MAX;

/// `[reminders] tick_secs`: the engine's fallback-sweep cadence —
/// firing itself is deadline-driven (round-5 chunk 6), so the tick
/// only bounds the worst-case lag of the now-dependent reminder
/// families; 1 s keeps it at one second.
pub const DEFAULT_REMINDER_TICK_SECS: u64 = 1;
/// `[reminders] default_before`: the implicit reminder's offset.
pub const DEFAULT_REMINDER_BEFORE: &str = "5m";

/// `[preferences] day_start_time`: midnight rollover, the D-F6 default
/// (a night-owl install sets e.g. `"05:00"`).
pub const DEFAULT_DAY_START_TIME: &str = "00:00";

/// Fully-resolved, validated application configuration. Secret-free by
/// construction; `Debug` is safe to log.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AppConfig {
    /// The file the decode's toml layer came from (the decode's own
    /// provenance, set by [`Self::extract_raw`] / [`Self::
    /// extract_file_only`]); `None` — a decode with no file layer (the
    /// prove gate's mutated-document decode, a hand-built default).
    /// The boot merge reads the roam-set's explicit keys from it; the
    /// write port resolves its own path. Never serialized (serde-skip
    /// — the wire/config forms carry no path).
    #[serde(skip)]
    pub source_path: Option<PathBuf>,
    /// Frontend selection and daemon knobs.
    #[serde(default)]
    pub app: AppSection,
    /// Nextcloud server and credential-store selection.
    #[serde(default)]
    pub nextcloud: NextcloudSection,
    /// Local database location.
    #[serde(default)]
    pub storage: StorageSection,
    /// Sync actor knobs.
    #[serde(default)]
    pub sync: SyncSection,
    /// Reminder scheduler knobs.
    #[serde(default)]
    pub reminders: RemindersSection,
    /// Presentation-layer knobs (handed to the UI as typed values).
    #[serde(default)]
    pub ui: UiSection,
    /// Kiosk appliance deployment profile.
    #[serde(default)]
    pub kiosk: KioskSection,
    /// Web kiosk dashboard (opt-in). An absent table is today's
    /// behaviour: no HTTP surface, no port, no task. Skipped when at
    /// its off default so pin-less configs serialize unchanged.
    #[serde(default, skip_serializing_if = "WebSection::is_default")]
    pub web: WebSection,
    /// IPC client deadlines plus the daemon's socket toggle (`[ipc]
    /// enabled`). Skipped when at its default so pin-less configs
    /// serialize unchanged.
    #[serde(default, skip_serializing_if = "IpcSection::is_default")]
    pub ipc: IpcSection,
    /// Device-local user preferences. Never synced (no document key,
    /// no lane) until the D5 `settings` section exists; each device
    /// keeps its own. Overrides via
    /// `TASKBOARD_PREFERENCES__DAY_START_TIME`.
    #[serde(default)]
    pub preferences: PreferencesSection,
    /// Pomodoro focus mode (#496). Opt-in: an absent table is the
    /// mode's off posture — no focus-session runtime, no overlay.
    /// Skipped when at its off default so pin-less configs serialize
    /// unchanged.
    #[serde(default, skip_serializing_if = "FocusSection::is_default")]
    pub focus: FocusSection,
    /// Nextcloud files-sync transport (opt-in). An absent table is
    /// today's behaviour: nothing spawns. Skipped when at its off
    /// default so pin-less configs serialize unchanged.
    #[serde(default, skip_serializing_if = "FilesSyncSection::is_default")]
    pub files_sync: FilesSyncSection,
    /// The export family's defaults (the pdf leg's destination and
    /// viewer-open posture). The section exists in every build so a
    /// config is portable between kiosk and desktop — only the pdf
    /// verb is feature-gated (a kiosk build with `[export]` set
    /// ignores it without error).
    #[serde(default, skip_serializing_if = "ExportSection::is_default")]
    pub export: ExportSection,
}

/// The `[focus]` timing bounds: strictly positive (a zero work block
/// would auto-stop instantly) and capped at a garbage-input bound, not
/// a quality ceiling (a longer focus block is a legitimate choice; 24 h
/// of minutes is a typo class).
pub const FOCUS_MINS_MAX: u64 = 240;
/// `[focus] work_mins` default: the pomodoro idiom.
pub const DEFAULT_FOCUS_WORK_MINS: u64 = 25;
/// `[focus] break_mins` default.
pub const DEFAULT_FOCUS_BREAK_MINS: u64 = 5;
/// The `[focus] long_break_every` garbage-input bound (a typo'd
/// `4000000004` must not decode), never a quality ceiling — `1` is
/// legal and means every break long.
pub const FOCUS_EVERY_MAX: u64 = 24;
/// `[focus] long_break_mins` default: the pomodoro idiom.
pub const DEFAULT_FOCUS_LONG_BREAK_MINS: u64 = 15;
/// `[focus] long_break_every` default: a long break every four blocks.
pub const DEFAULT_FOCUS_LONG_BREAK_EVERY: u64 = 4;

/// `[focus]`: the pomodoro focus mode's timing configuration (issue
/// #496). Plain integer minutes (the `[sync]` plain-numbers precedent —
/// no string duration grammar); the values validate in
/// [`AppConfig::validate`]'s ladder and mint into the domain
/// [`taskboard_domain::focus::FocusTiming`] at
/// [`AppConfig::focus_config`]. The struct's `Default` is the
/// absent-table placeholder (`enabled = false`) that keeps section-less
/// configs byte-identical on serialization.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FocusSection {
    /// Spawns the focus-session runtime iff this is `true` (and the
    /// run mode is not kiosk). Defaults to `false` — without focus
    /// mode an open entry is just tracking, and an auto-stop would
    /// hijack ordinary tracked blocks. Skipped when off so the
    /// absent-table placeholder serializes to nothing.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub enabled: bool,
    /// Focus-block length in minutes.
    #[serde(
        default = "default_focus_work_mins",
        skip_serializing_if = "focus_work_mins_is_default"
    )]
    pub work_mins: u64,
    /// Break-block length in minutes.
    #[serde(
        default = "default_focus_break_mins",
        skip_serializing_if = "focus_break_mins_is_default"
    )]
    pub break_mins: u64,
    /// Auto-start the next focus block when a runtime-driven break
    /// ends (issue #600). Default off: the fence's posture — the user
    /// starts the next focus.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub chain: bool,
    /// Long-break length in minutes. Default 15 (the pomodoro idiom).
    #[serde(
        default = "default_focus_long_break_mins",
        skip_serializing_if = "focus_long_break_mins_is_default"
    )]
    pub long_break_mins: u64,
    /// Every N completed work blocks the next break is long. Default 4.
    #[serde(
        default = "default_focus_long_break_every",
        skip_serializing_if = "focus_long_break_every_is_default"
    )]
    pub long_break_every: u64,
    /// A gentle toast + chime at each runtime-driven phase boundary
    /// (issue #600). Default on: the boundary signal is the point;
    /// one knob opts the whole bundle out.
    #[serde(
        default = "default_focus_notify",
        skip_serializing_if = "focus_notify_is_default"
    )]
    pub notify: bool,
}

impl Default for FocusSection {
    fn default() -> Self {
        Self {
            enabled: false,
            work_mins: DEFAULT_FOCUS_WORK_MINS,
            break_mins: DEFAULT_FOCUS_BREAK_MINS,
            chain: false,
            long_break_mins: DEFAULT_FOCUS_LONG_BREAK_MINS,
            long_break_every: DEFAULT_FOCUS_LONG_BREAK_EVERY,
            notify: true,
        }
    }
}

impl FocusSection {
    /// The absent-table test behind `skip_serializing_if`: the off
    /// placeholder serializes to nothing, so a config without
    /// `[focus]` renders unchanged.
    #[must_use]
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

fn default_focus_work_mins() -> u64 {
    DEFAULT_FOCUS_WORK_MINS
}

fn default_focus_break_mins() -> u64 {
    DEFAULT_FOCUS_BREAK_MINS
}

fn default_focus_long_break_mins() -> u64 {
    DEFAULT_FOCUS_LONG_BREAK_MINS
}

fn default_focus_long_break_every() -> u64 {
    DEFAULT_FOCUS_LONG_BREAK_EVERY
}

fn default_focus_notify() -> bool {
    true
}

// serde's `skip_serializing_if` demands the `fn(&T) -> bool` shape.
#[allow(clippy::trivially_copy_pass_by_ref)] // serde's skip fn shape
fn focus_work_mins_is_default(mins: &u64) -> bool {
    *mins == DEFAULT_FOCUS_WORK_MINS
}

#[allow(clippy::trivially_copy_pass_by_ref)] // serde's skip fn shape
fn focus_break_mins_is_default(mins: &u64) -> bool {
    *mins == DEFAULT_FOCUS_BREAK_MINS
}

#[allow(clippy::trivially_copy_pass_by_ref)] // serde's skip fn shape
fn focus_long_break_mins_is_default(mins: &u64) -> bool {
    *mins == DEFAULT_FOCUS_LONG_BREAK_MINS
}

#[allow(clippy::trivially_copy_pass_by_ref)] // serde's skip fn shape
fn focus_long_break_every_is_default(every: &u64) -> bool {
    *every == DEFAULT_FOCUS_LONG_BREAK_EVERY
}

#[allow(clippy::trivially_copy_pass_by_ref)] // serde's skip fn shape
fn focus_notify_is_default(notify: &bool) -> bool {
    *notify
}

/// `[files_sync]`: the Nextcloud files-sync transport's opt-in section
/// (DR-8 decision D-FT9). The `[focus]` recipe verbatim: the absent
/// table is the off posture — nothing spawns, nothing validates — and
/// a section-less config serializes unchanged. The account identity
/// and the credential come from the *anchor connector* (Q4: one
/// account; round-6 D-6.6 — the anchor is a choice, the lane is not:
/// still exactly one files-sync actor per process, #723); validation
/// checks only what is written, the credential resolution happens at
/// the bootstrap spawn gate.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FilesSyncSection {
    /// Spawns the files-sync transport iff `true` AND a Nextcloud
    /// connector is resolvable ([`Self::anchor`]). Defaults to
    /// `false`; skipped when off so the absent-table placeholder
    /// serializes to nothing.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub enabled: bool,
    /// Poll-cadence override in seconds (D-SF8: the default rides the
    /// `[sync] poll_interval_secs` the board sync runs on).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poll_secs: Option<u64>,
    /// The connector whose Nextcloud account the lane mirrors (kebab
    /// name; round-6 D-6.6). Absent = the first Nextcloud connector —
    /// the pre-anchor behaviour, so existing configs serialize and
    /// decode unchanged. Deliberately a plain `Option<String>` (A1
    /// documented leniency): the connector set only exists after
    /// decode, so kebab-ness is enforced by matching against the
    /// configured connectors — the refusal is typed at `validate`
    /// (`FilesSyncAnchorUnknown` / `FilesSyncWithoutNextcloud`),
    /// never validate-and-forget.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anchor: Option<String>,
}

impl FilesSyncSection {
    /// The absent-table test behind `skip_serializing_if` (the
    /// `[focus]` section's precedent).
    #[must_use]
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

/// `[export]`: the export family's defaults (the `--what pdf` leg,
/// issue #624 stage B). `deny_unknown_fields` like every section; the
/// `Default` is the absent-table placeholder that keeps section-less
/// configs byte-identical on serialization.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExportSection {
    /// The default pdf destination directory (`~` expanded). When
    /// absent: `~/Documents/taskboard`, else the data dir (a kiosk has
    /// no documents dir).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pdf_dir: Option<std::path::PathBuf>,
    /// The default print layout (`fold` | `a4` | `a5` | `a6`). When
    /// absent: `fold`. An unknown key is a typed refusal where the
    /// verb reads it — never silently ignored.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pdf_layout: Option<String>,
    /// Opens the written pdf in the system viewer after export.
    /// Default on; `--no-open` overrides per invocation.
    #[serde(
        default = "default_open_after_export",
        skip_serializing_if = "std::ops::Not::not"
    )]
    pub open_after_export: bool,
}

fn default_open_after_export() -> bool {
    true
}

impl ExportSection {
    /// The absent-table test behind `skip_serializing_if` (the
    /// `[files_sync]` section's precedent).
    #[must_use]
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

/// Which frontend the process runs.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AppMode {
    /// Headless sync daemon (the M1 checkpoint).
    #[default]
    Daemon,
    /// Interactive desktop UI (Phase 7).
    Desktop,
    /// Low-power kiosk display (Phase 7).
    Kiosk,
}

/// `[app]` table.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AppSection {
    /// Frontend selection; `daemon` until the UI phases land.
    #[serde(default)]
    pub mode: AppMode,
    /// Graceful-shutdown budget per actor join (ADR 0008 §5); on
    /// expiry the sync actor is aborted and shutdown continues.
    #[serde(default = "default_shutdown_timeout")]
    pub shutdown_timeout_secs: u64,
}

impl Default for AppSection {
    fn default() -> Self {
        Self {
            mode: AppMode::default(),
            shutdown_timeout_secs: default_shutdown_timeout(),
        }
    }
}

fn default_shutdown_timeout() -> u64 {
    DEFAULT_SHUTDOWN_TIMEOUT_SECS
}

/// How the Nextcloud app password is resolved.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CredentialStoreKind {
    /// The OS keyring (production default).
    #[default]
    Keyring,
    /// The `TASKBOARD_APP_PASSWORD` environment escape hatch
    /// (headless/CI; explicit opt-in, never a silent fallback).
    Env,
    /// The encrypted-file store for machines without a Secret Service
    /// (kiosks): a generated 0600 key file beside the db plus AEAD
    /// envelopes under `<db-dir>/credentials/` (ADR 0008).
    File,
}

/// `[nextcloud]` table. `server_url` and `username` are required —
/// declared `Option` and checked by [`AppConfig::validate`] so the
/// failure is a typed variant, not a figment string.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NextcloudSection {
    /// Nextcloud root URL (http/https, non-empty host).
    pub server_url: Option<String>,
    /// Nextcloud login name.
    pub username: Option<String>,
    /// Where the app password comes from.
    #[serde(default)]
    pub credential_store: CredentialStoreKind,
}

/// `[storage]` table.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StorageSection {
    /// Database file; default `<data-dir>/taskboard/taskboard.db`
    /// (resolved by [`AppConfig::load`]; `~` is *not* expanded).
    pub db_path: Option<PathBuf>,
}

/// `[sync] backend`: which connector drives sync (ADR 0010).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SyncBackend {
    /// No connector: fully local operation (fresh-install default).
    Standalone,
    /// The Nextcloud Deck connector (first implementation).
    Nextcloud,
}

/// `[sync]` table: plain seconds fields converted at the
/// [`SyncActorConfig`] mapping — no string duration parsing.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SyncSection {
    /// Which connector drives sync; `None` = auto — `nextcloud` iff
    /// `nextcloud.server_url` is present, else `standalone` (ADR 0010).
    /// The scalar is the legacy single-connector world: an array
    /// present alongside it is the typed [`ConfigError::
    /// ConnectorShapeMixed`] rejection (the two representations never
    /// mix; validation is loud because figment decodes the mix
    /// silently).
    #[serde(default)]
    pub backend: Option<SyncBackend>,
    /// The `[[sync.connectors]]` plural world. The `Option` is
    /// load-bearing: `None` (array absent) vs `Some(_)` (array present,
    /// including `Some(vec![])`) is the presence fact the resolution
    /// rule and every shape rejection key on. Env cannot set the array
    /// (figment limitation), so the decoded shape is the file's shape.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub connectors: Option<Vec<ConnectorCfg>>,
    /// Idle wait between cycles after a success.
    #[serde(default = "default_poll_interval")]
    pub poll_interval_secs: u64,
    /// First failure backoff.
    #[serde(default = "default_backoff_initial")]
    pub backoff_initial_secs: u64,
    /// Backoff saturation.
    #[serde(default = "default_backoff_max")]
    pub backoff_max_secs: u64,
    /// The HTTP connect (dial) bound of the long-lived Nextcloud clients
    /// (the Deck sync actor, the files-sync transport, and the
    /// settings-save attach client). The ceremony/verification probes
    /// deliberately keep the const defaults (plan D-5): an interactive
    /// one-shot must not inherit a "my server is very slow" patience.
    #[serde(default = "default_http_connect_timeout")]
    pub http_connect_timeout_secs: u64,
    /// The HTTP idle-read bound of the same clients (reqwest
    /// `read_timeout` semantics — the bound covers the byte gap, never a
    /// total transfer).
    #[serde(default = "default_http_read_timeout")]
    pub http_read_timeout_secs: u64,
}

impl Default for SyncSection {
    fn default() -> Self {
        Self {
            backend: None,
            connectors: None,
            poll_interval_secs: default_poll_interval(),
            backoff_initial_secs: default_backoff_initial(),
            backoff_max_secs: default_backoff_max(),
            http_connect_timeout_secs: default_http_connect_timeout(),
            http_read_timeout_secs: default_http_read_timeout(),
        }
    }
}

/// One `[[sync.connectors]]` entry: a named connector with its own
/// identity. Every field is required — a missing field is a decode
/// failure (structure), not a semantic check. The entry's semantic
/// loudness (kebab + unique name, usable URL, non-empty username, a
/// real backend) lives in [`AppConfig::validate`]'s typed rejections.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConnectorCfg {
    /// Kebab-case, unique — the `ConnectorId` mint (DF-3's chain head).
    pub name: String,
    /// The connector kind (the module selector). A `standalone` *entry*
    /// is a config error: the array lists connectors; `standalone` is
    /// the absence of one.
    pub backend: SyncBackend,
    /// The connector's Nextcloud root URL.
    pub server_url: String,
    /// The connector's login name.
    pub username: String,
}

fn default_poll_interval() -> u64 {
    DEFAULT_POLL_INTERVAL_SECS
}

fn default_backoff_initial() -> u64 {
    DEFAULT_BACKOFF_INITIAL_SECS
}

fn default_backoff_max() -> u64 {
    DEFAULT_BACKOFF_MAX_SECS
}

fn default_http_connect_timeout() -> u64 {
    DEFAULT_HTTP_CONNECT_TIMEOUT_SECS
}

fn default_http_read_timeout() -> u64 {
    DEFAULT_HTTP_READ_TIMEOUT_SECS
}

/// `[reminders] sink`: which notifier delivers fired reminders.
/// `auto` — the default — resolves by `[app] mode` at boot (D-R13):
/// desktop gets toasts day one with zero configuration; daemon/kiosk
/// keep the journald trail. An unknown value has no meaningful drop
/// (the `KeymapPreset` rule): it fails the decode, never defaults.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SinkChoice {
    /// Resolve by `[app] mode`: `desktop` → toasts, `daemon`/`kiosk`
    /// → the log trail.
    #[default]
    Auto,
    /// The journald trail (`notifications::LogSink`), on every mode.
    Log,
    /// Desktop toasts (`notifications::DesktopSink`), on every mode.
    Desktop,
}

/// `[reminders]` table: seconds tick plus one string duration parsed in
/// [`AppConfig::validate`] — a bad value must surface as the typed
/// `invalid-duration` kind, not a generic decode failure, and the raw
/// string stays stored so `config print` echoes the user's own form.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RemindersSection {
    /// `false` disables the reminder engine's tick entirely.
    #[serde(default = "default_reminders_enabled")]
    pub enabled: bool,
    /// Tick cadence in seconds.
    #[serde(default = "default_reminder_tick")]
    pub tick_secs: u64,
    /// The implicit reminder's offset before due (`30s|5m|1h30m|2d`
    /// grammar; see [`parse_before`]).
    #[serde(default = "default_reminder_before")]
    pub default_before: String,
    /// Which notifier delivers fired reminders (D-R13).
    #[serde(default)]
    pub sink: SinkChoice,
    /// How far the keyboard snooze verb pushes one occurrence, in
    /// minutes (#1698, 1..=10080); anything else is the typed
    /// [`ConfigError::InvalidSnoozePostponeMins`].
    #[serde(default = "default_snooze_postpone_mins")]
    pub snooze_postpone_mins: u32,
    /// The snooze choice flyout's span ladder in minutes (#1698, 1–6
    /// entries each 1..=43200); any other shape is the typed
    /// [`ConfigError::InvalidSnoozeSpans`].
    #[serde(default = "default_snooze_spans_mins")]
    pub snooze_spans_mins: Vec<u32>,
    /// How far the alarm window's Snooze verb pushes one fired
    /// occurrence, in minutes (#1698, 1..=1440); anything else is the
    /// typed [`ConfigError::InvalidAlarmWindowSnooze`].
    #[serde(default = "default_alarm_window_snooze_mins")]
    pub alarm_window_snooze_mins: u32,
}

impl Default for RemindersSection {
    fn default() -> Self {
        Self {
            enabled: default_reminders_enabled(),
            tick_secs: default_reminder_tick(),
            default_before: default_reminder_before(),
            sink: SinkChoice::default(),
            snooze_postpone_mins: default_snooze_postpone_mins(),
            snooze_spans_mins: default_snooze_spans_mins(),
            alarm_window_snooze_mins: default_alarm_window_snooze_mins(),
        }
    }
}

fn default_reminders_enabled() -> bool {
    true
}

fn default_reminder_tick() -> u64 {
    DEFAULT_REMINDER_TICK_SECS
}

fn default_reminder_before() -> String {
    DEFAULT_REMINDER_BEFORE.to_owned()
}

fn default_snooze_postpone_mins() -> u32 {
    60
}

fn default_snooze_spans_mins() -> Vec<u32> {
    vec![60, 240, 1440, 4320]
}

fn default_alarm_window_snooze_mins() -> u32 {
    10
}

/// `[preferences]` table: device-local user preferences. Like
/// `[reminders]`, the time-of-day is a raw string parsed in
/// [`AppConfig::validate`] — a bad value must surface as the typed
/// `invalid-day-start-time` kind, never a silent default, and the
/// raw form stays stored so `config print` echoes the user's own
/// spelling.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PreferencesSection {
    /// Local wall-clock time-of-day at which "today" begins (the
    /// day-boundary rollover; a night-owl sets `"05:00"`). Validated
    /// typed — an unparseable value is
    /// [`ConfigError::InvalidDayStartTime`], never a silent default.
    #[serde(default = "default_day_start_time")]
    pub day_start_time: String,
}

impl Default for PreferencesSection {
    fn default() -> Self {
        Self {
            day_start_time: default_day_start_time(),
        }
    }
}

fn default_day_start_time() -> String {
    DEFAULT_DAY_START_TIME.to_owned()
}

/// `[ui]` table: presentation-layer settings. The UI crate reads no
/// configuration itself (IO-free by design); `taskboard-app` validates
/// here and hands the values over as typed data.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UiSection {
    /// Token multiplier for the theme's dimensions (`0.5–3.0`,
    /// validated — out-of-range is the typed [`ConfigError::InvalidScale`],
    /// never a silent clamp).
    #[serde(default = "default_ui_scale")]
    pub scale: f64,
    /// The theme choice (`dark` | `light`, #1437 D5): the palette the
    /// UI pushes at construction and on switch. Raw string here (the
    /// `scale` precedent — the raw serde shape stays decodable);
    /// validated in `validate` against the UI crate's closed-set
    /// `ThemeName` mint — anything else is the typed
    /// [`ConfigError::InvalidTheme`], never a silent fallback. The
    /// serde default is the migration: existing configs upgrade by
    /// absence, dark stays the zero-config look.
    #[serde(default = "default_ui_theme")]
    pub theme: String,
    /// Keyboard map (Q22): preset + user override deltas.
    #[serde(default)]
    pub keymap: KeymapSection,
    /// Device-local stack column widths (round-1 D20): board uuid →
    /// stack uuid → width in logical px. Never synced (no domain key);
    /// pruned by the UI request forwarder at write time. Skipped when
    /// empty so width-less configs serialize unchanged (the `web`
    /// precedent).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub stack_widths: BTreeMap<uuid::Uuid, BTreeMap<uuid::Uuid, u32>>,
    /// The due-soon horizon in whole days (round-3 D14/#230): handed
    /// to the UI as a typed delta. `0` is legal and means "nothing is
    /// due soon" (an empty soon set); anything above ten years is the
    /// typed [`ConfigError::InvalidDueSoonDays`] — never a silent
    /// clamp.
    #[serde(default = "default_due_soon_days")]
    pub due_soon_days: u32,
    /// The today view's Upcoming horizon in whole days (#1697): `0`
    /// disables the section; anything above ten years is the typed
    /// [`ConfigError::InvalidUpcomingDays`] — never a silent clamp.
    #[serde(default = "default_upcoming_days")]
    pub upcoming_days: u32,
    /// The Review surface's short trailing window in days (#1698,
    /// default 7); `0` or above a year is the typed
    /// [`ConfigError::InvalidReviewWindowDays`].
    #[serde(default = "default_review_window_short_days")]
    pub review_window_short_days: u32,
    /// The Review surface's long trailing window in days (#1698,
    /// default 30); `0` or above a year is the typed
    /// [`ConfigError::InvalidReviewWindowDays`].
    #[serde(default = "default_review_window_long_days")]
    pub review_window_long_days: u32,
    /// The timer setter's quick-preset ladder in minutes (#1698, 1–6
    /// entries each 1..=1440); any other shape is the typed
    /// [`ConfigError::InvalidTimerPresets`].
    #[serde(default = "default_timer_preset_mins")]
    pub timer_preset_mins: Vec<u32>,
    /// The device-local main-window geometry (#412): the last normal
    /// (non-maximized, non-fullscreen) window rect in physical pixels,
    /// restored at mount. Written only by the UI request forwarder
    /// (the single-writer rule extended); a refused value mints to
    /// `None` at the hand-over and never blocks UI start. Skipped when
    /// absent so geometry-less configs serialize unchanged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window_geometry: Option<WindowGeometryTable>,
    /// The device-local alarm window's dragged placement (#1321): the
    /// last dragged top-left corner in logical pixels, restored at the
    /// alarm window's first mount. Written only by the UI request
    /// forwarder (the single-writer rule); a refused value mints to
    /// `None` at the hand-over (the `window_geometry` lenient-read
    /// contract) and never blocks UI start. Skipped when absent so
    /// placement-less configs serialize unchanged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alarm_window_placement: Option<AlarmWindowPlacementTable>,
}

/// The raw serde shape of `[ui.window_geometry]` (#412): four
/// physical-pixel integers. `i64` cells so `config print` echoes
/// stored values verbatim and no legitimate value trips decode; the
/// semantic validation (degenerate dims, oversized values) lives in
/// the UI crate's `WindowGeometry::new` mint at the hand-over — this
/// struct is deliberately shape-only.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WindowGeometryTable {
    /// The top-left corner's x, physical pixels (may be negative).
    pub x: i64,
    /// The top-left corner's y, physical pixels (may be negative).
    pub y: i64,
    /// The window width, physical pixels.
    pub width: i64,
    /// The window height, physical pixels.
    pub height: i64,
}

/// The raw serde shape of `[ui.alarm_window_placement]` (#1321): the
/// dragged top-left corner in logical pixels — the
/// `WindowGeometryTable` shape's two-field twin. `f64` cells so
/// `config print` echoes stored values verbatim (Slint's logical
/// positions are `f32`; the semantic ceiling lives in the UI crate's
/// `AlarmPlacement::try_new` mint at the hand-over) — this struct is
/// deliberately shape-only.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AlarmWindowPlacementTable {
    /// The dragged corner's x, logical pixels (may be negative).
    pub x: f64,
    /// The dragged corner's y, logical pixels (may be negative).
    pub y: f64,
}

impl Default for UiSection {
    fn default() -> Self {
        Self {
            scale: default_ui_scale(),
            theme: default_ui_theme(),
            keymap: KeymapSection::default(),
            stack_widths: BTreeMap::new(),
            due_soon_days: default_due_soon_days(),
            upcoming_days: default_upcoming_days(),
            review_window_short_days: default_review_window_short_days(),
            review_window_long_days: default_review_window_long_days(),
            timer_preset_mins: default_timer_preset_mins(),
            window_geometry: None,
            alarm_window_placement: None,
        }
    }
}

fn default_due_soon_days() -> u32 {
    1
}

fn default_upcoming_days() -> u32 {
    7
}

fn default_review_window_short_days() -> u32 {
    7
}

fn default_review_window_long_days() -> u32 {
    30
}

fn default_timer_preset_mins() -> Vec<u32> {
    vec![1, 5, 10, 25, 60]
}

fn default_ui_scale() -> f64 {
    DEFAULT_UI_SCALE
}

/// The `[ui] theme` serde default (design D5): `"dark"` — the
/// zero-config look stays the current one.
fn default_ui_theme() -> String {
    "dark".to_owned()
}

/// `[ui.keymap]`'s preset choice (Q22 keymap half). Unknown values
/// are the config layer's fail-fast contract (D13's structure-vs-
/// semantics line): an unknown preset has no meaningful "drop", so
/// it decodes as the typed [`ConfigError::Decode`], unlike override
/// *values*, which are drop-and-warn findings.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum KeymapPreset {
    #[default]
    Standard,
    Emacs,
    Vi,
}

/// One override's sequences: a bare string is the single-stroke
/// degenerate case (D7's sugar); the array form carries chords.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum OverrideSpec {
    Single(String),
    Sequence(Vec<String>),
}

impl OverrideSpec {
    /// Normalizes to the keymap layer's sequence form.
    #[must_use]
    pub fn to_sequences(&self) -> Vec<Vec<String>> {
        match self {
            Self::Single(stroke) => vec![vec![stroke.clone()]],
            Self::Sequence(strokes) => vec![strokes.clone()],
        }
    }
}

/// `[ui.keymap]`: preset name + flat per-action override deltas
/// (D14). Raw strings only — value-level validation (unknown action,
/// malformed stroke, conflicts) happens in the keymap layer at UI
/// start, drop-and-warn (Q15); the config layer owns only structure.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeymapSection {
    #[serde(default)]
    pub preset: KeymapPreset,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub overrides: BTreeMap<String, OverrideSpec>,
}

/// `[kiosk]`: the kiosk appliance's deployment profile. An absent table
/// decodes to the default (no pin, no rotation) — today's behaviour.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KioskSection {
    /// The board the wall display pins to, resolved typed against the
    /// live boards at kiosk boot — see
    /// [`AppConfig::resolve_fixed_board`] for the full pin matrix.
    /// Skipped when absent so pin-less configs serialize unchanged
    /// (the `sync.connectors` precedent).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fixed_board: Option<uuid::Uuid>,
    /// The display-mode rotation (K13, issue #363). Its presence *is*
    /// the enablement — an absent table is no rotation, the pre-K13
    /// behaviour byte-for-byte.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rotation: Option<RotationSection>,
}

/// `[kiosk.rotation]`: the kiosk ambient display's rotation profile
/// (issue #363, KDF-10's reserved key space). Both keys are required
/// inside a present table — an implicit `modes`/`dwell_secs` default
/// would be a silent rotation nobody configured.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RotationSection {
    /// The display modes to cycle, in declared rotation order. Exactly
    /// two distinct entries (validated typed in [`AppConfig::validate`]
    /// and mirrored by the UI-side minting constructor).
    pub modes: Vec<KioskRotationMode>,
    /// Per-mode display time in seconds; the [`KIOSK_ROTATION_MIN_DWELL_SECS`]
    /// floor is enforced typed in [`AppConfig::validate`].
    pub dwell_secs: u64,
}

/// One rotation display mode. Lowercase TOML spelling; the order of
/// the enum's declaration is the stable config vocabulary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum KioskRotationMode {
    /// The pinned board's kanban reading.
    Board,
    /// The today view's upcoming-oriented reading.
    Today,
}

/// `[kiosk.rotation] dwell_secs` typed floor: a wall display flipping
/// faster than this is a strobe, never an ambient cadence — refused,
/// never clamped (the [`WEB_REFRESH_MIN_SECS`] precedent).
pub const KIOSK_ROTATION_MIN_DWELL_SECS: u64 = 10;

/// `[web]`: the web kiosk dashboard's deployment profile (K11). The
/// table's presence *plus* `enabled` spawns the read-only HTTP surface;
/// `enabled = false` or an absent table never spawn one. Field-level
/// defaults apply whenever the table is present; the struct's `Default`
/// is the absent-table placeholder (`enabled = false`) that keeps
/// section-less configs byte-identical on serialization.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WebSection {
    /// Spawns the dashboard server iff the section is present and this
    /// is `true`. Defaults to `true` inside a present table — writing
    /// `[web]` is the opt-in. Skipped when off so the absent-table
    /// placeholder serializes to nothing.
    #[serde(
        default = "default_web_enabled",
        skip_serializing_if = "web_enabled_is_off"
    )]
    pub enabled: bool,
    /// Listen address. The loopback default is the trusted arm; a
    /// non-loopback bind additionally requires a resolvable capability
    /// token (checked at boot, where the token file lives).
    #[serde(
        default = "default_web_bind",
        skip_serializing_if = "web_bind_is_default"
    )]
    pub bind: String,
    /// Meta-refresh cadence in seconds; the self-DoS floor
    /// [`WEB_REFRESH_MIN_SECS`] is enforced typed in
    /// [`AppConfig::validate`].
    #[serde(
        default = "default_web_refresh",
        skip_serializing_if = "web_refresh_is_default"
    )]
    pub refresh_secs: u64,
    /// Explicit capability-token override. Unset = generated (or
    /// reloaded from the persisted token file beside the database).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
}

impl Default for WebSection {
    fn default() -> Self {
        Self {
            enabled: false,
            bind: default_web_bind(),
            refresh_secs: DEFAULT_WEB_REFRESH_SECS,
            token: None,
        }
    }
}

impl WebSection {
    /// The absent-table test behind `skip_serializing_if`: the off
    /// placeholder serializes to nothing, so a config without `[web]`
    /// renders unchanged.
    #[must_use]
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

fn default_web_enabled() -> bool {
    true
}

fn default_web_bind() -> String {
    DEFAULT_WEB_BIND.to_owned()
}

fn default_web_refresh() -> u64 {
    DEFAULT_WEB_REFRESH_SECS
}

// serde's `skip_serializing_if` demands the `fn(&T) -> bool` shape.
#[allow(clippy::trivially_copy_pass_by_ref)]
fn web_enabled_is_off(enabled: &bool) -> bool {
    !*enabled
}

fn web_bind_is_default(bind: &str) -> bool {
    bind == DEFAULT_WEB_BIND
}

#[allow(clippy::trivially_copy_pass_by_ref)] // serde's skip fn shape
fn web_refresh_is_default(secs: &u64) -> bool {
    *secs == DEFAULT_WEB_REFRESH_SECS
}

/// `[web] bind`: loopback by default — the trusted, no-token arm.
pub const DEFAULT_WEB_BIND: &str = "127.0.0.1:8787";
/// `[web] refresh_secs` default: the meta-refresh cadence.
pub const DEFAULT_WEB_REFRESH_SECS: u64 = 30;
/// `[web] refresh_secs` typed floor: a faster poll is a self-DoS, not a
/// feature — refused, never clamped.
pub const WEB_REFRESH_MIN_SECS: u64 = 5;

/// `[ipc]`: the daemon's IPC surface plus the one-shot CLI client's
/// daemon-facing deadlines (ADR 0012, amended 2026-10-27). The table's
/// absence is today's behaviour — socket bound, derived budget — and
/// the struct's `Default` is the absent-table placeholder that keeps
/// section-less configs byte-identical on serialization.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IpcSection {
    /// Binds the per-database IPC socket at daemon boot (ADR 0012).
    /// Defaults to `true` — every existing install keeps serving;
    /// `enabled = false` (or `daemon --no-ipc`) skips exactly
    /// `spawn_server`: the core, the instance lock, the actors, and
    /// the optional `[web]` dashboard are unchanged, while `status`
    /// reports the lock-holder pid with `daemon: false` (exit 0),
    /// `daemon stop` fails typed `no-daemon` (exit 1), and one-shot
    /// verbs fall back to the in-process boot (`instance-locked`
    /// against the running core). The disabled daemon stops on a
    /// signal only. Skipped when on so the absent-table placeholder
    /// serializes to nothing.
    #[serde(
        default = "default_ipc_enabled",
        skip_serializing_if = "ipc_enabled_is_on"
    )]
    pub enabled: bool,
    /// Overrides the derived client read budget **wholesale**: every
    /// covered request waits exactly this many seconds for the daemon's
    /// answer, instead of the verb's `--timeout-secs` + margin (or the
    /// 30 s flag-less ceiling). `0` disables the deadline entirely —
    /// the recorded supervision stance spelled as a value.
    ///
    /// Deliberate leniency, documented at the type (A1 posture): a
    /// configured value *can* preempt an honest long verb (a 5 s pin
    /// turns a legitimate 60 s `sync` into `ipc-timeout` while the
    /// daemon finishes the work). That is the operator's explicit
    /// choice; the flag+margin derivation is the default precisely so
    /// the honest world needs no override.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_read_timeout_secs: Option<u64>,
}

impl Default for IpcSection {
    fn default() -> Self {
        Self {
            enabled: true,
            client_read_timeout_secs: None,
        }
    }
}

impl IpcSection {
    /// The absent-table test behind `skip_serializing_if`: the
    /// placeholder (socket on, no override) serializes to nothing, so
    /// a config without `[ipc]` renders unchanged.
    #[must_use]
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

fn default_ipc_enabled() -> bool {
    true
}

// serde's `skip_serializing_if` demands the `fn(&T) -> bool` shape.
#[allow(clippy::trivially_copy_pass_by_ref)]
fn ipc_enabled_is_on(enabled: &bool) -> bool {
    *enabled
}

/// The `[reminders] default_before` grammar (one definition site, shared
/// with the CLI `--before` flag): a non-empty sequence of
/// `<unsigned-int><unit>` components, unit ∈ `s | m | h | d`, no sign, no
/// spaces; the total must fit a `TimeDelta` (`"0s"`, `"30s"`, `"5m"`,
/// `"1h30m"`, `"2d"`). The grammar itself lives in the domain
/// (`ReminderOffset::parse_text_form` — the UI parses the same form);
/// this wrapper negates the parsed offset back into the before-magnitude.
#[must_use]
pub fn parse_before(raw: &str) -> Option<chrono::TimeDelta> {
    taskboard_domain::ReminderOffset::parse_text_form(raw).map(|offset| -offset.as_duration())
}

/// The `[reminders] snooze_spans_mins` shape (#1698): 1..=6 entries,
/// each `1..=43200`. One definition site — `validate` and the CLI
/// `parse_value` share it (the due-soon ceiling's shared-predicate
/// rule).
#[must_use]
pub fn snooze_spans_valid(mins: &[u32]) -> bool {
    (1..=6).contains(&mins.len()) && mins.iter().all(|m| (1..=43200).contains(m))
}

/// The `[ui] timer_preset_mins` shape (#1698): 1..=6 entries, each
/// `1..=1440`. Same shared-predicate rule as [`snooze_spans_valid`].
#[must_use]
pub fn timer_presets_valid(mins: &[u32]) -> bool {
    (1..=6).contains(&mins.len()) && mins.iter().all(|m| (1..=1440).contains(m))
}

/// The XDG read-path candidate, pure over an injected base dir:
/// `<config-dir>/taskboard/taskboard.toml` (`$XDG_CONFIG_HOME/taskboard/…`
/// on Linux, platform-appropriate elsewhere).
#[must_use]
pub fn xdg_candidate(config_dir: Option<&Path>) -> Option<PathBuf> {
    config_dir.map(|dir| dir.join("taskboard").join("taskboard.toml"))
}

/// The XDG candidate *when the file exists* — presence-checked, so an
/// absent XDG file falls through to the CWD default.
fn xdg_if_present(config_dir: Option<&Path>) -> Option<PathBuf> {
    xdg_candidate(config_dir).filter(|path| path.is_file())
}

/// Rows 4–6 of the write-target table (see [`AppConfig::write_path`]):
/// pure over injected dirs, so the decision is unit-testable without
/// env or process-CWD control.
fn first_run_write_target(config_dir: Option<&Path>, cwd_default: &Path) -> PathBuf {
    if cwd_default.is_file() {
        return cwd_default.to_path_buf();
    }
    xdg_candidate(config_dir).unwrap_or_else(|| cwd_default.to_path_buf())
}

/// Configuration failure classes. Nothing here matches provider error
/// *text*; semantic checks are structural.
#[derive(Debug, thiserror::Error)]
// The figment source dominates the `Result` layout; allowed once — the
// error is constructed only at boot.
#[allow(clippy::result_large_err)]
pub enum ConfigError {
    /// An explicitly requested config file (`--config` /
    /// `TASKBOARD_CONFIG`) does not exist.
    #[error("explicit config file not found")]
    FileNotFound(PathBuf),
    /// The config file exists but cannot be opened for reading
    /// (`PermissionDenied` is the common case; EIO/ELOOP et al. fold
    /// into the same honest bucket — one variant, not an errno
    /// taxonomy); the payload names the path. Distinct from
    /// [`ConfigError::Decode`]: the content was never seen, so a
    /// decode verdict would be a lie (issue #386 — the kiosk's
    /// root-tightened config restart-looped on `kind="decode"`).
    #[error("config file unreadable")]
    UnreadableFile {
        /// The config path that could not be opened.
        path: PathBuf,
        /// The underlying open failure.
        #[source]
        source: std::io::Error,
    },
    /// The providers produced an undecodable tree; the source is logged
    /// by the caller, never matched on.
    #[error("configuration failed to decode")]
    Decode(#[source] figment::Error),
    /// `nextcloud.server_url` is not a usable http(s) URL.
    #[error("server URL invalid")]
    InvalidServerUrl,
    /// `nextcloud.username` is empty.
    #[error("username empty")]
    EmptyUsername,
    /// A `[sync]` duration is zero, `backoff_initial` exceeds
    /// `backoff_max`, or an `http_*_timeout_secs` key exceeds the
    /// 3600 s ceiling.
    #[error("duration invalid")]
    InvalidDuration {
        /// The dotted config key that is invalid.
        field: &'static str,
    },
    /// `[storage] db_path` is empty (or the platform data dir is
    /// unavailable and no path was configured).
    #[error("storage path empty")]
    EmptyDbPath,
    /// `[ui] scale` is NaN, infinite, or outside the enforced
    /// `0.5–3.0` range.
    #[error("ui scale invalid")]
    InvalidScale {
        /// The dotted config key that is invalid.
        field: &'static str,
    },
    /// `[ui] theme` is not one of the closed set's words
    /// (`dark`/`light`, #1437 D5).
    #[error("ui theme invalid")]
    InvalidTheme {
        /// The dotted config key that is invalid.
        field: &'static str,
    },
    /// The scalar sync representation (`sync.backend`) and the array
    /// representation (`sync.connectors`) are both present — any mix of
    /// the two shapes is rejected (figment decodes the mix silently,
    /// including via `TASKBOARD_SYNC__BACKEND`; loudness lives here).
    #[error("sync.backend and sync.connectors are mutually exclusive shapes")]
    ConnectorShapeMixed,
    /// The `[nextcloud]` table carries identity keys
    /// (`server_url`/`username`) while `sync.connectors` is present —
    /// the array owns those keys. `credential_store` alone stays valid
    /// (process-global, not per-connector identity).
    #[error("nextcloud identity keys and sync.connectors are mutually exclusive shapes")]
    NextcloudTableWithConnectors,
    /// Two `[[sync.connectors]]` entries share a name; the payload
    /// names the offender.
    #[error("duplicate connector name")]
    DuplicateConnectorName {
        /// The duplicated connector name.
        name: String,
    },
    /// A `[[sync.connectors]]` entry's name is not kebab-case
    /// (`[a-z0-9-]`, no leading/trailing `-`, no `--`); the payload
    /// names the offender.
    #[error("connector name invalid")]
    InvalidConnectorName {
        /// The offending connector name.
        name: String,
    },
    /// A `[[sync.connectors]]` entry carries an unusable field value;
    /// the payload names which entry and which field (the per-entry
    /// analogue of `InvalidServerUrl`/`EmptyUsername` — without it a
    /// garbage entry URL surfaces only at boot, losing which entry
    /// offended).
    #[error("connector entry invalid")]
    InvalidConnectorEntry {
        /// The offending entry's name.
        name: String,
        /// The offending field within the entry (`server_url`,
        /// `username`, or `backend`).
        field: &'static str,
    },
    /// `[kiosk] fixed_board` names no live board (unknown UUID, or a
    /// board deleted before this boot); the payload names the pin.
    /// Resolution is a boot-time typed refusal — never a silent
    /// default, never a runtime warning.
    #[error("kiosk fixed board unknown")]
    UnknownFixedBoard {
        /// The pin that does not resolve.
        id: uuid::Uuid,
    },
    /// A `[kiosk.rotation]` value is unusable: fewer than two distinct
    /// modes (a one-mode "rotation" is a no-op wearing a config), or a
    /// `dwell_secs` below the typed floor. The payload names the field.
    #[error("kiosk setting invalid")]
    InvalidKioskConfig {
        /// The dotted config key that is invalid.
        field: &'static str,
    },
    /// `[kiosk]` has no `fixed_board` but two or more live boards at
    /// kiosk boot: with no ring (the pin is the scope), the only
    /// correct pin-less multi-board boot is a typed refusal naming the
    /// remedy — set `fixed_board`. The payload carries the live-board
    /// count.
    #[error("kiosk pin required")]
    KioskPinRequired {
        /// How many live boards the boot saw.
        count: usize,
    },
    /// A `[web]` field carries an unusable value: `refresh_secs` below
    /// the typed floor, or a `bind` that does not parse as a socket
    /// address. The payload names the field.
    #[error("web setting invalid")]
    InvalidWebConfig {
        /// The dotted config key that is invalid.
        field: &'static str,
    },
    /// `[preferences] day_start_time` does not parse as a time-of-day.
    #[error("day start time invalid")]
    InvalidDayStartTime {
        /// The dotted config key that is invalid.
        field: &'static str,
    },
    /// `[ui] due_soon_days` exceeds the ten-year horizon ceiling.
    #[error("due soon days invalid")]
    InvalidDueSoonDays {
        /// The dotted config key that is invalid.
        field: &'static str,
    },
    /// `[ui] upcoming_days` exceeds the ten-year horizon ceiling
    /// (#1697).
    #[error("upcoming days invalid")]
    InvalidUpcomingDays {
        /// The dotted config key that is invalid.
        field: &'static str,
    },
    /// A `[ui] review_window_*_days` value falls outside `1..=365`
    /// (#1698).
    #[error("review window days invalid")]
    InvalidReviewWindowDays {
        /// The dotted config key that is invalid.
        field: &'static str,
    },
    /// `[reminders] snooze_postpone_mins` falls outside `1..=10080`
    /// (#1698).
    #[error("snooze postpone invalid")]
    InvalidSnoozePostponeMins {
        /// The dotted config key that is invalid.
        field: &'static str,
    },
    /// `[reminders] snooze_spans_mins` is empty, over six entries, or
    /// carries an entry outside `1..=43200` (#1698).
    #[error("snooze spans invalid")]
    InvalidSnoozeSpans {
        /// The dotted config key that is invalid.
        field: &'static str,
    },
    /// `[reminders] alarm_window_snooze_mins` falls outside
    /// `1..=1440` (#1698).
    #[error("alarm window snooze invalid")]
    InvalidAlarmWindowSnooze {
        /// The dotted config key that is invalid.
        field: &'static str,
    },
    /// `[ui] timer_preset_mins` is empty, over six entries, or carries
    /// an entry outside `1..=1440` (#1698).
    #[error("timer presets invalid")]
    InvalidTimerPresets {
        /// The dotted config key that is invalid.
        field: &'static str,
    },
    /// A `[focus]` timing is unusable: a minute count of `0` or above
    /// the [`FOCUS_MINS_MAX`] bound. The payload names the field.
    #[error("focus timing invalid")]
    InvalidFocusTiming {
        /// The dotted config key that is invalid.
        field: &'static str,
    },
    /// `[files_sync] enabled` without a resolvable Nextcloud anchor:
    /// the files substrate binds to one Nextcloud account (DR-8 Q4);
    /// a standalone world has no account to bind and no silent
    /// fallback exists. Fired for `field: "files_sync.enabled"` (the
    /// mode is on but no anchor resolves) and for `field:
    /// "files_sync.anchor"` (the anchor names a non-Nextcloud
    /// connector — same cause class, the key discriminates).
    #[error("files sync enabled without a nextcloud connector")]
    FilesSyncWithoutNextcloud {
        /// The dotted config key that is invalid.
        field: &'static str,
    },
    /// `[files_sync] anchor` names no configured connector: a
    /// dangling reference is config garbage regardless of the mode
    /// being off (the `poll_secs == Some(0)` precedent).
    #[error("files sync anchor names no configured connector")]
    FilesSyncAnchorUnknown {
        /// The dotted config key that is invalid.
        field: &'static str,
        /// The anchor name that named nothing.
        name: String,
    },
    /// The test-sandbox sentinel ([`SANDBOX_SENTINEL_ENV`]) is armed
    /// and config resolution consulted a path under the real home
    /// directory — a sandboxed invocation (a test child, a worktree
    /// shell) was about to touch the operator's live store (#1554;
    /// the 2026-11-27 occurrence). The payload names the offending
    /// config or db path. The guard only ever *refuses*: an operator,
    /// a kiosk, or a deploy never sets the sentinel, so production
    /// semantics are unchanged, and even a maliciously armed sentinel
    /// can block, never unlock.
    #[error("sandboxed invocation consulted a real-home path")]
    SandboxedRealHomePath {
        /// The config or db path under the real home directory.
        path: PathBuf,
    },
}

impl ConfigError {
    /// The dotted config key the rejection blames, when the variant
    /// carries one — the settings editor's prove-gate attribution
    /// input (the GUI-settings-editor plan D14): a refusal is
    /// attributed to the edited section only when the failing field
    /// lives inside it. Variants without a per-field payload (decode
    /// failures, shape rejections without a field) attribute to
    /// nothing — unattributable failures take the plan's
    /// warn-and-write arm against an already-invalid base.
    #[must_use]
    pub fn field(&self) -> Option<&'static str> {
        match self {
            Self::InvalidDuration { field }
            | Self::InvalidScale { field }
            | Self::InvalidTheme { field }
            | Self::InvalidKioskConfig { field }
            | Self::InvalidWebConfig { field }
            | Self::InvalidDayStartTime { field }
            | Self::InvalidDueSoonDays { field }
            | Self::InvalidUpcomingDays { field }
            | Self::InvalidReviewWindowDays { field }
            | Self::InvalidSnoozePostponeMins { field }
            | Self::InvalidSnoozeSpans { field }
            | Self::InvalidAlarmWindowSnooze { field }
            | Self::InvalidTimerPresets { field }
            | Self::InvalidFocusTiming { field }
            | Self::FilesSyncWithoutNextcloud { field }
            | Self::FilesSyncAnchorUnknown { field, .. } => Some(field),
            Self::InvalidConnectorEntry { .. }
            | Self::InvalidConnectorName { .. }
            | Self::DuplicateConnectorName { .. } => Some("sync.connectors"),
            _ => None,
        }
    }

    /// The stable per-variant discriminant — the single vocabulary for
    /// both surfaces that report config errors by kind: `config print`'s
    /// `invalid_kind` payload field and the `--json` error envelope's
    /// `CommandError::Config` kind (typed variant names, never message
    /// text).
    #[must_use]
    pub fn kind(&self) -> &'static str {
        match self {
            Self::FileNotFound(_) => "file-not-found",
            Self::UnreadableFile { .. } => "unreadable-file",
            Self::Decode(_) => "decode",
            Self::InvalidServerUrl => "invalid-server-url",
            Self::EmptyUsername => "empty-username",
            Self::InvalidDuration { .. } => "invalid-duration",
            Self::EmptyDbPath => "empty-db-path",
            Self::InvalidScale { .. } => "invalid-scale",
            Self::InvalidTheme { .. } => "invalid-theme",
            Self::ConnectorShapeMixed => "connector-shape-mixed",
            Self::NextcloudTableWithConnectors => "nextcloud-table-with-connectors",
            Self::DuplicateConnectorName { .. } => "duplicate-connector-name",
            Self::InvalidConnectorName { .. } => "invalid-connector-name",
            Self::InvalidConnectorEntry { .. } => "invalid-connector-entry",
            Self::UnknownFixedBoard { .. } => "unknown-fixed-board",
            Self::InvalidKioskConfig { .. } => "kiosk-setting-invalid",
            Self::KioskPinRequired { .. } => "kiosk-pin-required",
            Self::InvalidWebConfig { .. } => "invalid-web-config",
            Self::InvalidDayStartTime { .. } => "invalid-day-start-time",
            Self::InvalidDueSoonDays { .. } => "invalid-due-soon-days",
            Self::InvalidUpcomingDays { .. } => "invalid-upcoming-days",
            Self::InvalidReviewWindowDays { .. } => "invalid-review-window-days",
            Self::InvalidSnoozePostponeMins { .. } => "invalid-snooze-postpone",
            Self::InvalidSnoozeSpans { .. } => "invalid-snooze-spans",
            Self::InvalidAlarmWindowSnooze { .. } => "invalid-alarm-window-snooze",
            Self::InvalidTimerPresets { .. } => "invalid-timer-presets",
            Self::InvalidFocusTiming { .. } => "invalid-focus-timing",
            Self::FilesSyncWithoutNextcloud { .. } => "files-sync-without-nextcloud",
            Self::FilesSyncAnchorUnknown { .. } => "files-sync-anchor-unknown",
            Self::SandboxedRealHomePath { .. } => "sandboxed-real-home-path",
        }
    }
}

impl AppConfig {
    /// Loads and validates the configuration:
    /// defaults → toml (`--config` path > `TASKBOARD_CONFIG` >
    /// [`DEFAULT_CONFIG_PATH`], an absent default-path file contributes
    /// nothing) → `TASKBOARD_*` env, then fills the default db path and
    /// runs [`AppConfig::validate`].
    ///
    /// # Errors
    ///
    /// [`ConfigError`] — typed, see the variant docs.
    #[allow(clippy::result_large_err)] // the figment source, once at boot
    pub fn load(explicit_path: Option<PathBuf>) -> Result<Self, ConfigError> {
        let path = Self::config_path(explicit_path);
        if let Some(p) = &path
            && !p.is_file()
        {
            return Err(ConfigError::FileNotFound(p.clone()));
        }
        let config = Self::extract_raw(path.as_deref())?;
        config.validate()?;
        Ok(config)
    }

    /// Resolves the config path: the explicit `--config` value, else
    /// `TASKBOARD_CONFIG`, else the XDG candidate *when it exists*, else
    /// `None` (→ [`DEFAULT_CONFIG_PATH`] in the provider chain).
    /// [`AppConfig::load`], the dispatcher, and `config print` share
    /// this single rule.
    #[must_use]
    pub fn config_path(explicit_path: Option<PathBuf>) -> Option<PathBuf> {
        if explicit_path.is_some() {
            return explicit_path;
        }
        if let Some(env) = std::env::var_os("TASKBOARD_CONFIG") {
            return Some(PathBuf::from(env));
        }
        xdg_if_present(crate::platform_dirs::config_dir().as_deref())
    }

    /// The `login` write target: [`AppConfig::config_path`]'s answer when
    /// resolution finds one (explicit `--config` / `TASKBOARD_CONFIG` —
    /// present or not — / an existing XDG file); else — no config
    /// anywhere — the XDG candidate, whose directory the writer creates,
    /// unless a CWD-default file already exists (an existing install
    /// keeps its file). No platform config dir → the CWD default.
    #[must_use]
    pub fn write_path(explicit_path: Option<PathBuf>) -> PathBuf {
        match Self::config_path(explicit_path) {
            Some(path) => path,
            None => first_run_write_target(
                crate::platform_dirs::config_dir().as_deref(),
                Path::new(DEFAULT_CONFIG_PATH),
            ),
        }
    }

    /// Decodes the config *without validation* and fills the default db
    /// path: defaults → toml file at `path` (an absent file contributes
    /// nothing) → `TASKBOARD_*` env. A not-yet-valid config must not
    /// block `login` (the first-run command reads, overlays, then
    /// validates); every other command validates via [`AppConfig::load`].
    ///
    /// # Errors
    ///
    /// [`ConfigError::UnreadableFile`] when the file at `path` exists
    /// but cannot be opened; [`ConfigError::Decode`] when the providers
    /// produce an undecodable tree.
    #[allow(clippy::result_large_err)] // the figment source, once at boot
    pub fn extract_raw(path: Option<&Path>) -> Result<Self, ConfigError> {
        let probe_path = path.map_or_else(|| PathBuf::from(DEFAULT_CONFIG_PATH), Path::to_path_buf);
        probe_readable(&probe_path)?;
        let mut config: Self = figment(path.map(PathBuf::from))
            .extract()
            .map_err(ConfigError::Decode)?;
        config.source_path = Some(probe_path.clone());
        if config.storage.db_path.is_none() {
            config.storage.db_path = default_db_path();
        }
        // The #1554 fail-fast: a sandboxed invocation that resolved to
        // any real-home path (config or db) refuses here — before the
        // store is opened or a config is written. Every route crosses
        // this one point (`AppConfig::load` and `login` both decode
        // through `extract_raw`).
        if let Some(err) = sandbox_guard_refusal(&probe_path, config.storage.db_path.as_deref()) {
            return Err(err);
        }
        Ok(config)
    }

    /// Decodes the config over the *file layer only* — defaults → toml
    /// at `path`, **no `TASKBOARD_*` env provider** — and fills the
    /// default db path. This is what the file will decode to on the
    /// next boot *modulo env overrides standing at that boot*; the
    /// settings editor's prove gate and the env-override diff both
    /// read through it.
    ///
    /// # Errors
    ///
    /// [`ConfigError::UnreadableFile`] / [`ConfigError::Decode`] — the
    /// same classes [`Self::extract_raw`] surfaces.
    #[allow(clippy::result_large_err)] // the figment source, same shape
    pub fn extract_file_only(path: Option<&Path>) -> Result<Self, ConfigError> {
        let probe_path = path.map_or_else(|| PathBuf::from(DEFAULT_CONFIG_PATH), Path::to_path_buf);
        probe_readable(&probe_path)?;
        let text = match std::fs::read_to_string(&probe_path) {
            Ok(text) => text,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(source) => {
                return Err(ConfigError::UnreadableFile {
                    path: probe_path.clone(),
                    source,
                });
            }
        };
        let mut config = Self::decode_file_only_str(&text)?;
        config.source_path = Some(probe_path);
        Ok(config)
    }

    /// Decodes a config *document string* over the file layer only
    /// (defaults → the given TOML, no env) and fills the default db
    /// path — the prove gate's read half (the settings editor decodes
    /// the mutated `DocumentMut` text, not a path).
    ///
    /// # Errors
    ///
    /// [`ConfigError::Decode`] when the providers produce an
    /// undecodable tree.
    #[allow(clippy::result_large_err)] // the figment source, same shape
    pub(crate) fn decode_file_only_str(text: &str) -> Result<Self, ConfigError> {
        let mut config: Self = Figment::from(Serialized::defaults(AppConfig::default()))
            .merge(Toml::string(text))
            .extract()
            .map_err(ConfigError::Decode)?;
        if config.storage.db_path.is_none() {
            config.storage.db_path = default_db_path();
        }
        Ok(config)
    }

    /// The dotted config keys the environment layer provides — the
    /// env-locked presence set. The ruling on #2147 is presence
    /// regardless of value: a pin whose value equals the file's still
    /// shadows every later file edit, so it is reported (and its
    /// edits refused) exactly like a deviating one — the app never
    /// silently ignores a write. Sorted and deduped by construction
    /// (`BTreeSet`).
    ///
    /// The source is direct provider introspection: the same `Env`
    /// provider object the merge chain installs ([`env_provider`]),
    /// asked for its own data dict and walked to figment-normalized
    /// dotted paths — never a decode-and-reserialize of the env layer
    /// (a pin at its default value would serialize away under the
    /// `skip_serializing_if` skips while still shadowing the file).
    /// One construction for both readers, so casing, prefix,
    /// `__`-splitting, and empty-segment filtering cannot drift from
    /// the merge order.
    ///
    /// Only paths that name a setting of the config schema are
    /// reported ([`section_names_settings`]): a `TASKBOARD_*` variable
    /// that names no setting is not a setting and is not reported —
    /// CI exports `TASKBOARD_PTY_TEST_GAP_LOG`, and the near-miss
    /// `TASKBOARD_UI_THEME`, the secrets/bootstrap pair, and the
    /// sandbox sentinels leave the set with it, exactly as the
    /// pre-#2147 value diff ignored them. A pin whose value cannot
    /// decode into its own real field classifies the same way: it
    /// refuses the boot at load (typed [`ConfigError::Decode`]), so
    /// no badge or refusal is ever consulted on it.
    ///
    /// Pure over the process env: the set is sampled at hand-over (env
    /// vars are process-boot state in practice; nothing in the
    /// codebase mutates its own env). Presence never reads the file —
    /// the pre-#2147 value diff's path parameter existed to locate the
    /// file layer and is gone with it.
    ///
    /// # Panics
    ///
    /// Only on figment-internal contract breaks, both impossible by
    /// construction: `Env::data` returning an `Err` (figment 0.10.19's
    /// implementation is unconditionally `Ok` — its value parse is
    /// `.expect("infallible")`), or the map missing the provider's own
    /// `Profile::Default` key (`Profile::collect` stores exactly it).
    #[must_use]
    pub fn env_overridden_keys() -> BTreeSet<String> {
        // figment 0.10.19's `Env::data` is unconditionally `Ok` (its
        // value parse is `.expect("infallible")`), so a `Result` here
        // would be a dead error class.
        let data = env_provider()
            .data()
            .expect("figment 0.10.19's `Env::data` is unconditionally `Ok`");
        let dict = data
            .get(&Profile::Default)
            .expect("`Env::data` stores under the provider's own default profile");
        keys_env_provides(dict)
    }

    /// The resolved HTTP client timeouts (`connect`, `read`) for the
    /// long-lived Nextcloud clients (plan D-4): plain `Duration`s minted
    /// from the validated `[sync]` seconds — the conversion happens once,
    /// at this mapping; no downstream re-parses.
    #[must_use]
    pub fn http_timeouts(&self) -> (Duration, Duration) {
        (
            Duration::from_secs(self.sync.http_connect_timeout_secs),
            Duration::from_secs(self.sync.http_read_timeout_secs),
        )
    }

    /// The effective sync backend (ADR 0010): the explicit `[sync]
    /// backend` value, else auto — `nextcloud` iff
    /// `nextcloud.server_url` is present (a half-configured file stays
    /// loud), else `standalone`. Every consumer resolves through this
    /// one accessor.
    #[must_use]
    pub fn sync_backend(&self) -> SyncBackend {
        self.sync.backend.unwrap_or_else(|| {
            if self.nextcloud.server_url.is_some() {
                SyncBackend::Nextcloud
            } else {
                SyncBackend::Standalone
            }
        })
    }

    /// The backend word a surface displays for the *default* connector
    /// (D5-9): under the array world it is the first entry's kind; the
    /// legacy scalar world resolves through [`Self::sync_backend`].
    /// Legacy files produce byte-identical output.
    #[must_use]
    pub fn resolved_default_backend(&self) -> SyncBackend {
        match &self.sync.connectors {
            Some(entries) => entries
                .first()
                .map_or(SyncBackend::Standalone, |entry| entry.backend),
            None => self.sync_backend(),
        }
    }

    /// The connector whose Nextcloud account the files-sync lane
    /// mirrors (round-6 D-6.6): the configured [`FilesSyncSection::
    /// anchor`] by name when set, else the **first Nextcloud
    /// connector** in [`crate::connectors::configured_connectors`]
    /// walk order — the pre-anchor behaviour, so anchor-less configs
    /// resolve exactly as before. `None` when no Nextcloud connector
    /// resolves; a set-and-invalid anchor never reaches consumers
    /// through a validated config (`validate` refuses first), and an
    /// unvalidated config yields `None` honestly — re-derive, never
    /// re-validate.
    #[must_use]
    pub fn resolved_files_sync_anchor(&self) -> Option<crate::connectors::ConnectorSpec> {
        let specs = crate::connectors::configured_connectors(self).ok()?;
        let nextcloud = || {
            specs
                .iter()
                .filter(|spec| spec.backend == SyncBackend::Nextcloud)
        };
        match self.files_sync.anchor.as_deref() {
            Some(name) => nextcloud().find(|spec| spec.name.as_str() == name).cloned(),
            None => nextcloud().next().cloned(),
        }
    }

    /// Structural validation of the decoded values. `load` runs this
    /// last; hand-built configs (tests, embedders) can call it directly.
    ///
    /// # Errors
    ///
    /// The first failing check, as a typed variant.
    #[allow(clippy::result_large_err)] // the figment source, once at boot
    #[allow(clippy::too_many_lines)] // one flat rejection ladder, in order
    pub fn validate(&self) -> Result<(), ConfigError> {
        // The shape rejections come first: with an array present *and*
        // garbage legacy `[nextcloud]` keys, the shape error must fire,
        // not `InvalidServerUrl` — the mix is the primary offense.
        if self.sync.backend.is_some() && self.sync.connectors.is_some() {
            return Err(ConfigError::ConnectorShapeMixed);
        }
        let nextcloud_identity_present =
            self.nextcloud.server_url.is_some() || self.nextcloud.username.is_some();
        if nextcloud_identity_present && self.sync.connectors.is_some() {
            return Err(ConfigError::NextcloudTableWithConnectors);
        }
        // `[files_sync] anchor` (round-6 D-6.6): a set anchor must
        // name a configured Nextcloud connector — deterministic
        // what-is-written checks, refused even while the mode is off
        // (the `poll_secs == Some(0)` precedent). These checks sit
        // before the connector-entry loop on purpose: the loop
        // rejects `standalone` entries outright, which would
        // otherwise shadow the non-Nextcloud-anchor refusal and leave
        // the typed outcome unreachable.
        if let Some(name) = &self.files_sync.anchor {
            let named = crate::connectors::configured_connectors(self)
                .ok()
                .and_then(|specs| {
                    specs
                        .into_iter()
                        .find(|spec| spec.name.as_str() == name.as_str())
                });
            match named {
                None => {
                    return Err(ConfigError::FilesSyncAnchorUnknown {
                        field: "files_sync.anchor",
                        name: name.clone(),
                    });
                }
                Some(spec) if spec.backend != SyncBackend::Nextcloud => {
                    return Err(ConfigError::FilesSyncWithoutNextcloud {
                        field: "files_sync.anchor",
                    });
                }
                Some(_) => {}
            }
        }
        if let Some(entries) = &self.sync.connectors {
            let mut seen: Vec<&str> = Vec::with_capacity(entries.len());
            for entry in entries {
                if !taskboard_domain::ConnectorId::is_kebab_name(&entry.name) {
                    return Err(ConfigError::InvalidConnectorName {
                        name: entry.name.clone(),
                    });
                }
                if seen.contains(&entry.name.as_str()) {
                    return Err(ConfigError::DuplicateConnectorName {
                        name: entry.name.clone(),
                    });
                }
                seen.push(&entry.name);
                if entry.backend == SyncBackend::Standalone {
                    return Err(ConfigError::InvalidConnectorEntry {
                        name: entry.name.clone(),
                        field: "backend",
                    });
                }
                if !reqwest_host_ok(&entry.server_url) {
                    return Err(ConfigError::InvalidConnectorEntry {
                        name: entry.name.clone(),
                        field: "server_url",
                    });
                }
                if entry.username.trim().is_empty() {
                    return Err(ConfigError::InvalidConnectorEntry {
                        name: entry.name.clone(),
                        field: "username",
                    });
                }
            }
        }
        // Same normalization rules as `DeckClient::new`: a *present* URL
        // must survive client construction (typo guard, both backends).
        if let Some(raw) = self.nextcloud.server_url.as_deref()
            && !reqwest_host_ok(raw)
        {
            return Err(ConfigError::InvalidServerUrl);
        }
        // A present username must be non-empty; under the resolved
        // `nextcloud` backend both values are additionally required.
        let username_empty = self
            .nextcloud
            .username
            .as_deref()
            .is_some_and(|u| u.trim().is_empty());
        if username_empty {
            return Err(ConfigError::EmptyUsername);
        }
        if self.sync_backend() == SyncBackend::Nextcloud {
            if self.nextcloud.server_url.is_none() {
                return Err(ConfigError::InvalidServerUrl);
            }
            if self.nextcloud.username.is_none() {
                return Err(ConfigError::EmptyUsername);
            }
        }
        if self.sync.poll_interval_secs == 0 {
            return Err(ConfigError::InvalidDuration {
                field: "sync.poll_interval_secs",
            });
        }
        if self.sync.backoff_initial_secs == 0 {
            return Err(ConfigError::InvalidDuration {
                field: "sync.backoff_initial_secs",
            });
        }
        if self.sync.backoff_max_secs == 0 {
            return Err(ConfigError::InvalidDuration {
                field: "sync.backoff_max_secs",
            });
        }
        // The HTTP timeout bounds (issue #1540): zero arms no usable
        // bound and above the ceiling smells like a unit mistake —
        // both reject typed through the same `[sync]` duration variant.
        if self.sync.http_connect_timeout_secs == 0
            || self.sync.http_connect_timeout_secs > HTTP_TIMEOUT_MAX_SECS
        {
            return Err(ConfigError::InvalidDuration {
                field: "sync.http_connect_timeout_secs",
            });
        }
        if self.sync.http_read_timeout_secs == 0
            || self.sync.http_read_timeout_secs > HTTP_TIMEOUT_MAX_SECS
        {
            return Err(ConfigError::InvalidDuration {
                field: "sync.http_read_timeout_secs",
            });
        }
        if self.sync.backoff_initial_secs > self.sync.backoff_max_secs {
            return Err(ConfigError::InvalidDuration {
                field: "sync.backoff_initial_secs",
            });
        }
        if parse_before(&self.reminders.default_before).is_none() {
            return Err(ConfigError::InvalidDuration {
                field: "reminders.default_before",
            });
        }
        if self.reminders.tick_secs == 0 {
            return Err(ConfigError::InvalidDuration {
                field: "reminders.tick_secs",
            });
        }
        if self
            .preferences
            .day_start_time
            .parse::<chrono::NaiveTime>()
            .is_err()
        {
            return Err(ConfigError::InvalidDayStartTime {
                field: "preferences.day_start_time",
            });
        }
        if self
            .storage
            .db_path
            .as_ref()
            .is_none_or(|p| p.as_os_str().is_empty())
        {
            return Err(ConfigError::EmptyDbPath);
        }
        // Finite first: NaN/±inf must fail closed, not slip through
        // range comparisons (NaN compares false both ways).
        if taskboard_ui_slint::UiScale::new(self.ui.scale).is_err() {
            return Err(ConfigError::InvalidScale { field: "ui.scale" });
        }
        // `[ui] theme` (#1437 D5): the closed set's mint is the
        // fail-fast validator (the `ui.scale` precedent — never a
        // silent fallback to dark).
        if taskboard_ui_slint::palette::ThemeName::new(&self.ui.theme).is_err() {
            return Err(ConfigError::InvalidTheme { field: "ui.theme" });
        }
        // `[ui] due_soon_days`: 0 is legal (an empty soon set); the
        // ten-year ceiling is the fail-fast bound (the InvalidScale
        // precedent — never a silent clamp).
        if self.ui.due_soon_days > 3652 {
            return Err(ConfigError::InvalidDueSoonDays {
                field: "ui.due_soon_days",
            });
        }
        // `[ui] upcoming_days` (#1697): the same shape as the
        // due-soon horizon — 0 legal, ten years the ceiling.
        if self.ui.upcoming_days > 3652 {
            return Err(ConfigError::InvalidUpcomingDays {
                field: "ui.upcoming_days",
            });
        }
        // `[ui] review_window_*_days` (#1698): 1..=365 — a zero-day
        // window is not a window; a year is the typo ceiling.
        for (field, days) in [
            (
                "ui.review_window_short_days",
                self.ui.review_window_short_days,
            ),
            (
                "ui.review_window_long_days",
                self.ui.review_window_long_days,
            ),
        ] {
            if days == 0 || days > 365 {
                return Err(ConfigError::InvalidReviewWindowDays { field });
            }
        }
        // `[ui] timer_preset_mins` (#1698): 1..=6 entries each
        // 1..=1440.
        if !timer_presets_valid(&self.ui.timer_preset_mins) {
            return Err(ConfigError::InvalidTimerPresets {
                field: "ui.timer_preset_mins",
            });
        }
        // `[reminders] snooze_postpone_mins` (#1698): 1..=10080.
        if self.reminders.snooze_postpone_mins == 0 || self.reminders.snooze_postpone_mins > 10080 {
            return Err(ConfigError::InvalidSnoozePostponeMins {
                field: "reminders.snooze_postpone_mins",
            });
        }
        // `[reminders] snooze_spans_mins` (#1698): 1..=6 entries each
        // 1..=43200.
        if !snooze_spans_valid(&self.reminders.snooze_spans_mins) {
            return Err(ConfigError::InvalidSnoozeSpans {
                field: "reminders.snooze_spans_mins",
            });
        }
        // `[reminders] alarm_window_snooze_mins` (#1698): 1..=1440.
        if self.reminders.alarm_window_snooze_mins == 0
            || self.reminders.alarm_window_snooze_mins > 1440
        {
            return Err(ConfigError::InvalidAlarmWindowSnooze {
                field: "reminders.alarm_window_snooze_mins",
            });
        }
        // `[web]`: the decoded (or default) table validates always —
        // the absent table's placeholder carries valid defaults, so the
        // floor and the parse refusal only ever fire on real values.
        if self.web.refresh_secs < WEB_REFRESH_MIN_SECS {
            return Err(ConfigError::InvalidWebConfig {
                field: "web.refresh_secs",
            });
        }
        if self.web.bind.parse::<std::net::SocketAddr>().is_err() {
            return Err(ConfigError::InvalidWebConfig { field: "web.bind" });
        }
        // `[focus]`: the decoded (or default) table validates always —
        // deterministic validation (validate what is written, not what
        // is live), so garbage minutes are rejected even while the
        // mode is disabled. The bound is a garbage-input bound, not a
        // quality ceiling; the values mint into the domain
        // `FocusTiming` at `focus_config` (expect-on-validated).
        for (field, mins) in [
            ("focus.work_mins", self.focus.work_mins),
            ("focus.break_mins", self.focus.break_mins),
            ("focus.long_break_mins", self.focus.long_break_mins),
        ] {
            if mins == 0 || mins > FOCUS_MINS_MAX {
                return Err(ConfigError::InvalidFocusTiming { field });
            }
        }
        if self.focus.long_break_every == 0 || self.focus.long_break_every > FOCUS_EVERY_MAX {
            return Err(ConfigError::InvalidFocusTiming {
                field: "focus.long_break_every",
            });
        }
        // `[files_sync]`: deterministic validation (what is written,
        // not what is live) — a zero poll is garbage even while the
        // mode is disabled, and an enablement without a resolvable
        // Nextcloud anchor is rejected here rather than at the spawn
        // gate (Q4: the substrate binds to one Nextcloud account; a
        // standalone world has none).
        if self.files_sync.poll_secs == Some(0) {
            return Err(ConfigError::InvalidDuration {
                field: "files_sync.poll_secs",
            });
        }
        if self.files_sync.enabled && self.resolved_files_sync_anchor().is_none() {
            return Err(ConfigError::FilesSyncWithoutNextcloud {
                field: "files_sync.enabled",
            });
        }
        // `[kiosk.rotation]`: a present table validates its shape —
        // two distinct modes (a one-mode rotation or a duplicate are
        // config mistakes, not runtime fallbacks) and the dwell floor.
        if let Some(rotation) = &self.kiosk.rotation {
            let distinct = rotation
                .modes
                .iter()
                .collect::<std::collections::HashSet<_>>()
                .len();
            if rotation.modes.len() < 2 || distinct < rotation.modes.len() {
                return Err(ConfigError::InvalidKioskConfig {
                    field: "kiosk.rotation.modes",
                });
            }
            if rotation.dwell_secs < KIOSK_ROTATION_MIN_DWELL_SECS {
                return Err(ConfigError::InvalidKioskConfig {
                    field: "kiosk.rotation.dwell_secs",
                });
            }
        }
        Ok(())
    }

    /// Resolves the `[kiosk] fixed_board` pin against the live board
    /// ids captured at boot. Pure — the caller owns capturing the
    /// boards. The full pin matrix (K13):
    ///
    /// | pin | live boards | outcome |
    /// |---|---|---|
    /// | some | pin live | the pin |
    /// | some | pin absent | [`ConfigError::UnknownFixedBoard`] |
    /// | none | 0 or 1 | `Ok(None)` — the seed rule picks the single live board deterministically, and an empty boot seeds nothing until boards arrive |
    /// | none | ≥ 2 | [`ConfigError::KioskPinRequired`] — the deployment contract is "the wall shows the pinned board or nothing boots"; a multi-board ring is explicitly out of scope |
    ///
    /// Never a silent default, never a runtime warning. Called only
    /// under `mode = "kiosk"` — the pin is the kiosk deployment's
    /// contract, not a global invariant, so other modes (the
    /// operator's maintenance session on the same config file) ignore
    /// it. Boards arriving *after* a 0/1-board boot are out of this
    /// function's reach by construction: the seed rule pins the first
    /// live board then, the recorded fallback (no runtime refusal).
    ///
    /// # Errors
    ///
    /// [`ConfigError::UnknownFixedBoard`] when the pin names no live
    /// board; [`ConfigError::KioskPinRequired`] when no pin faces a
    /// multi-board boot.
    #[allow(clippy::result_large_err)] // mirrors the enum's one grant above
    pub fn resolve_fixed_board(
        &self,
        live_board_ids: &[uuid::Uuid],
    ) -> Result<Option<uuid::Uuid>, ConfigError> {
        match self.kiosk.fixed_board {
            None if live_board_ids.len() >= 2 => Err(ConfigError::KioskPinRequired {
                count: live_board_ids.len(),
            }),
            None => Ok(None),
            Some(pin) if live_board_ids.contains(&pin) => Ok(Some(pin)),
            Some(pin) => Err(ConfigError::UnknownFixedBoard { id: pin }),
        }
    }

    /// The directory the file credential store roots at: the db's
    /// parent, so `credential_store = "file"` needs no config keys of
    /// its own — relocating `[storage] db_path` relocates the key file
    /// and the envelope directory with it. Call after
    /// [`AppConfig::load`] (which fills the db default); a db path
    /// with no parent maps to the process directory.
    #[must_use]
    pub fn credential_base_dir(&self) -> &Path {
        self.db_path()
            .parent()
            .filter(|dir| !dir.as_os_str().is_empty())
            .unwrap_or(Path::new("."))
    }

    /// The resolved database path. Call after [`AppConfig::load`]
    /// (which fills the default) or after setting it manually.
    ///
    /// # Panics
    ///
    /// Never on a config produced by [`AppConfig::load`]; a hand-built
    /// config without `storage.db_path` panics here.
    #[must_use]
    pub fn db_path(&self) -> &Path {
        self.storage
            .db_path
            .as_deref()
            .expect("db path resolved by load()")
    }

    /// The sync actor's boot-fixed seams. The `[sync]` cadence triple
    /// is no longer wired here: the actor reads it per cycle from the
    /// engine's live settings ([`Self::settings_snapshot`]).
    #[must_use]
    /// The sync actor's spawn config; `author` is the boot-resolved
    /// device identity (F1) — minted state injected at spawn, never
    /// derived from configuration.
    pub fn sync_actor_config(
        &self,
        author: Option<taskboard_domain::ids::AuthorId>,
    ) -> SyncActorConfig {
        SyncActorConfig {
            // Stateless: engine and actor read one wall source. A fresh
            // Arc of the zero-sized clock is that same source.
            clock: std::sync::Arc::new(taskboard_domain::SystemClock),
            // The same calendar the engine's day roll runs on (the one
            // validated vocabulary — no second local-date concept).
            day: self.resolved_day_calendar(),
            // The author identity is minted state, not config: the
            // bootstrap resolves it at boot and injects it here.
            author,
        }
    }

    /// The live settings snapshot minted over the validated config
    /// (round-5 chunk 5, D-5.5): the ONE mint the engine is seeded with
    /// at boot and the app lane re-mints after every proven settings
    /// write. Absorbs the typing the scattered accessors used to do —
    /// the `default_before` sign flip (the config speaks "before"; the
    /// domain speaks "added to duedate"), the `day_start_time` parse,
    /// the focus-timing mint. Call after
    /// [`AppConfig::load`]/[`AppConfig::validate`].
    ///
    /// The focus timings mint whenever the four numbers validate — also
    /// while the section is disabled (validation applies the bounds
    /// flag-blind), so a live disable/re-enable cycle of an
    /// already-spawned runtime resumes with its timings; the
    /// snapshot's `live_focus` guards on the flag.
    ///
    /// # Panics
    ///
    /// Never on a validated config (every scalar here is a
    /// [`AppConfig::validate`] rule).
    #[must_use]
    pub fn settings_snapshot(&self) -> taskboard_domain::SettingsSnapshot {
        use taskboard_domain::{
            AlarmSnoozeMinutes, DueSoonDays, ReminderSinkChoice, ReviewWindowDays,
            SettingsSnapshot, SnoozeMinutes, SnoozeSpans, TickSecs, TimerPresets, UpcomingDays,
        };
        let parsed =
            parse_before(&self.reminders.default_before).expect("default_before validated");
        let reminder_before = if parsed.is_zero() {
            taskboard_domain::ReminderOffset::at_due()
        } else {
            taskboard_domain::ReminderOffset::before(-parsed)
                .expect("a positive before-duration negates to the domain's sign domain")
        };
        let focus = Some(self.focus_timing().expect("focus timing validated"));
        SettingsSnapshot {
            day_start_time: self
                .preferences
                .day_start_time
                .parse::<chrono::NaiveTime>()
                .expect("day_start_time validated"),
            reminders_enabled: self.reminders.enabled,
            tick_secs: TickSecs::new(self.reminders.tick_secs).expect("tick_secs validated"),
            reminder_before,
            reminder_sink: match self.reminders.sink {
                SinkChoice::Auto => ReminderSinkChoice::Auto,
                SinkChoice::Log => ReminderSinkChoice::Log,
                SinkChoice::Desktop => ReminderSinkChoice::Desktop,
            },
            poll_interval_secs: TickSecs::new(self.sync.poll_interval_secs)
                .expect("poll_interval_secs validated"),
            backoff_initial_secs: TickSecs::new(self.sync.backoff_initial_secs)
                .expect("backoff_initial_secs validated"),
            backoff_max_secs: TickSecs::new(self.sync.backoff_max_secs)
                .expect("backoff_max_secs validated"),
            files_sync_poll_secs: self
                .files_sync
                .poll_secs
                .map(|secs| TickSecs::new(secs).expect("poll_secs validated")),
            due_soon_days: DueSoonDays::new(self.ui.due_soon_days)
                .expect("due_soon_days validated"),
            upcoming_days: UpcomingDays::new(self.ui.upcoming_days)
                .expect("upcoming_days validated"),
            review_window_short_days: ReviewWindowDays::new(self.ui.review_window_short_days)
                .expect("review_window_short_days validated"),
            review_window_long_days: ReviewWindowDays::new(self.ui.review_window_long_days)
                .expect("review_window_long_days validated"),
            snooze_postpone_mins: SnoozeMinutes::new(self.reminders.snooze_postpone_mins)
                .expect("snooze_postpone_mins validated"),
            snooze_spans_mins: SnoozeSpans::new(self.reminders.snooze_spans_mins.clone())
                .expect("snooze_spans_mins validated"),
            alarm_window_snooze_mins: AlarmSnoozeMinutes::new(
                self.reminders.alarm_window_snooze_mins,
            )
            .expect("alarm_window_snooze_mins validated"),
            timer_preset_mins: TimerPresets::new(self.ui.timer_preset_mins.clone())
                .expect("timer_preset_mins validated"),
            focus_enabled: self.focus.enabled,
            focus,
            focus_chain: self.focus.chain,
            focus_notify: self.focus.notify,
            // The config-only mint carries no postures: the merge pass
            // fills the map (the #701 fold); an empty map is the
            // honest "no merge ran" shape.
            roaming_postures: std::collections::BTreeMap::new(),
        }
    }

    /// The `[focus]` numbers through the domain mint, flag-blind (the
    /// shared body of [`Self::focus_config`] and
    /// [`Self::settings_snapshot`]). Crate-shared: the roam-set's
    /// explicit-map mint (the merge's one focus arm) reuses it.
    pub(crate) fn focus_timing(
        &self,
    ) -> Result<taskboard_domain::focus::FocusTiming, taskboard_domain::focus::InvalidFocusTiming>
    {
        let mins = |m: u64| chrono::TimeDelta::minutes(i64::try_from(m).unwrap_or(i64::MAX));
        taskboard_domain::focus::FocusTiming::try_new(
            mins(self.focus.work_mins),
            mins(self.focus.break_mins),
            mins(self.focus.long_break_mins),
            u32::try_from(self.focus.long_break_every).unwrap_or(u32::MAX),
        )
    }

    /// The validated `[preferences] day_start_time` plus the device's
    /// fixed UTC offset, as one [`taskboard_domain::DayCalendar`] (the
    /// D-F6 consumer contract: the day convention travels to consumers
    /// as data). Extracted from [`Self::day_calendar`] so the day-window
    /// consumers (`track status`) can hand the calendar into the pure
    /// domain projection without the engine's roll config.
    ///
    /// # Panics
    ///
    /// Never on a validated config (an unparseable `day_start_time` is
    /// rejected by [`AppConfig::validate`]).
    #[must_use]
    pub fn resolved_day_calendar(&self) -> taskboard_domain::DayCalendar {
        let day_start_time = self
            .preferences
            .day_start_time
            .parse::<chrono::NaiveTime>()
            .expect("day_start_time validated");
        let offset = *chrono::Local::now().offset();
        taskboard_domain::DayCalendar {
            day_start_time,
            offset,
        }
    }

    /// The day-boundary roll's injected config (DR-6/2 D-E8): always
    /// enabled (no user-facing knob — the roll is the recurring-series
    /// feature's core materialization), carrying the device's fixed UTC
    /// offset resolved once at boot (the `resolve_day_start`
    /// convention). The day-start *time* travels in the live settings
    /// snapshot ([`Self::settings_snapshot`]), not here.
    #[must_use]
    pub fn day_calendar(&self) -> taskboard_state::DayRollConfig {
        taskboard_state::DayRollConfig {
            enabled: true,
            offset: self.resolved_day_calendar().offset,
        }
    }

    /// The validated `[focus]` table mapped onto the domain
    /// [`taskboard_domain::focus::FocusTiming`]: `None` while the mode
    /// is off, otherwise the minted timings. Call after
    /// [`AppConfig::load`]/[`AppConfig::validate`].
    ///
    /// # Panics
    ///
    /// Never on a validated config (out-of-bound minutes are rejected
    /// by [`AppConfig::validate`]).
    #[must_use]
    pub fn focus_config(&self) -> Option<taskboard_domain::focus::FocusTiming> {
        if !self.focus.enabled {
            return None;
        }
        Some(self.focus_timing().expect("focus timing validated"))
    }

    /// The `[files_sync]` table mapped onto the transport crate's
    /// actor knobs (DR-8 decision D-FT9): the system clock and the
    /// binary's version for the heartbeat. The cadence no longer
    /// travels here — the actor reads it live through the settings
    /// snapshot (`settings_snapshot`'s `files_sync_poll_secs` override
    /// over the `[sync]` triple), one cadence rule shared by boot and
    /// live reads (#673). Call after [`AppConfig::validate`].
    #[must_use]
    pub fn files_sync_config(&self) -> taskboard_sync_files_nextcloud::actor::FilesSyncConfig {
        taskboard_sync_files_nextcloud::actor::FilesSyncConfig {
            // The ownership tag: the bootstrap's spawn spec carries the
            // config-minted connector id; the default here keeps the
            // pure config builder self-contained (the gate overwrites
            // it from the spec).
            connector: taskboard_domain::ids::ConnectorId::from("files-sync"),
            // Stateless: the transport reads one wall source (the
            // sync_actor_config precedent).
            clock: std::sync::Arc::new(taskboard_domain::SystemClock),
            app_version: env!("CARGO_PKG_VERSION").to_owned(),
            deck_origins: crate::connectors::configured_connectors(self)
                .unwrap_or_default()
                .into_iter()
                .map(|spec| {
                    (
                        spec.name,
                        taskboard_sync_files::board_move::deck_origin(&spec.server_url),
                    )
                })
                .collect(),
        }
    }

    /// The validated server URL. Call after [`AppConfig::validate`].
    ///
    /// # Panics
    ///
    /// Never on a validated config.
    #[must_use]
    pub fn server_url(&self) -> &str {
        self.nextcloud
            .server_url
            .as_deref()
            .expect("server_url validated")
    }

    /// The validated username. Call after [`AppConfig::validate`].
    ///
    /// # Panics
    ///
    /// Never on a validated config.
    #[must_use]
    pub fn username(&self) -> &str {
        self.nextcloud
            .username
            .as_deref()
            .expect("username validated")
    }
}

/// F12-03 (#261): pure cleartext classifier — true iff the scheme is
/// exactly `http`. Consulted at exactly two emission sites (the connect
/// ceremony and bootstrap's nextcloud arm), so the warning is
/// once-per-process by construction; never per request or per poll
/// cycle. No loopback exemption (the flag is informational, not a gate).
#[must_use]
pub(crate) fn url_is_cleartext(raw: &str) -> bool {
    matches!(
        taskboard_sync_nextcloud::client::authority_of(raw).0,
        Some("http")
    )
}

/// The config's section names — the root segment a `TASKBOARD_*`
/// variable's dotted path must start with to decode into a setting at
/// all. Figment drops unknown root keys silently (the
/// `TASKBOARD_UI_THEME` near-miss, #1511), while every section denies
/// unknown fields, so a candidate path that starts here AND decodes is
/// exactly a setting of the config schema. Drift-pinned by
/// `every_known_section_decodes_a_real_field`.
const KNOWN_SECTIONS: [&str; 13] = [
    "app",
    "nextcloud",
    "storage",
    "sync",
    "reminders",
    "ui",
    "kiosk",
    "web",
    "ipc",
    "preferences",
    "focus",
    "files_sync",
    "export",
];

/// `true` iff the env fragment under `section` names settings of the
/// config schema: the section is a [`KNOWN_SECTIONS`] name, and a
/// figment chain of defaults plus the section's whole env subdict
/// decodes — the same `deny_unknown_fields` contract `config set`'s
/// unknown-key refusal rides (#2147's CI finding: a `TASKBOARD_*`
/// variable that names no setting is not a setting and is not
/// reported; CI exports `TASKBOARD_PTY_TEST_GAP_LOG`).
///
/// The acceptance unit is the section SUBTREE, not the single leaf:
/// one decode per env-pinned section, and a decode that succeeds
/// vouches for every leaf under it (including a required-fields
/// struct's siblings — `kiosk.rotation` needs both its keys, so a
/// lone-leaf fragment would fail its own decode). An error verdict
/// rejects the section's leaves wholesale, and is mostly unobservable:
/// figment extracts the whole config from the merged chain, so a
/// section fragment that cannot decode breaks the boot itself (typed
/// [`ConfigError::Decode`] at load) — no badge or refusal is ever
/// consulted on it.
///
/// The one observable corner, accepted by ruling (2026-12-22,
/// decision 13 on #2221 — documented here, not closed): the probe
/// reads the env layer over the defaults alone and never consults the
/// config file, which keeps this producer infallible. A lone-leaf pin
/// over a subtree the defaults omit and whose keys are all required
/// (`kiosk.rotation`, `ui.window_geometry`, `ui.alarm_window_placement`)
/// therefore fails here even when the config file supplies the
/// sibling keys and the boot succeeds. The pin is real — it shadows
/// the file's value of that leaf at every boot, the device-local
/// geometry the app itself persists included (`ui_requests.rs`'s
/// forwarder) — yet the env-lock badge on that row stays dark. The
/// shape takes a complete table in the file plus a single-leaf
/// variable on top; the ruled remedy is this note.
fn section_names_settings(section: &str, subdict: &figment::value::Dict) -> bool {
    if !KNOWN_SECTIONS.contains(&section) {
        return false;
    }
    let mut probe = figment::value::Dict::new();
    probe.insert(section.to_owned(), subdict.clone().into());
    Figment::from(Serialized::defaults(AppConfig::default()))
        .merge(Serialized::defaults(probe))
        .extract::<AppConfig>()
        .is_ok()
}

/// The `TASKBOARD_*` env layer as ONE shared construction: the merge
/// chain ([`figment`]) and the presence producer
/// ([`AppConfig::env_overridden_keys`]) both install this exact
/// provider object, so casing, prefix, `__`-splitting, and filtering
/// cannot drift between what decodes and what reports (#2147).
fn env_provider() -> Env {
    Env::prefixed(ENV_PREFIX).split("__")
}

/// The presence walk over an env-provided dict: every leaf under a
/// section whose subtree names settings of the config schema
/// ([`section_names_settings`]) contributes its dotted path, and a
/// leaf nested at depth >= 3 (a map/struct subtree entry —
/// `ui.keymap.overrides.<uuid>`) also contributes its immediate
/// container's path, the whole-subtree spelling the facts vocabulary
/// spells and matches by exact membership (`ui.rs::settings_facts`).
/// Section containers (depth 1) are never emitted: no consumer spells
/// one, and a bare `"web"` entry would be noise in every exact-set
/// assertion. Arrays and scalars are leaves — the whole-leaf rule
/// (the env cannot express arrays today, but the walk is total).
fn keys_env_provides(dict: &figment::value::Dict) -> BTreeSet<String> {
    fn walk(
        dict: &figment::value::Dict,
        path: &mut Vec<String>,
        keys: &mut BTreeSet<String>,
        accepted: &BTreeMap<String, bool>,
    ) {
        for (key, value) in dict {
            path.push(key.clone());
            if let figment::value::Value::Dict(_, nested) = value {
                walk(nested, path, keys, accepted);
            } else if path
                .first()
                .is_some_and(|section| accepted.get(section).copied().unwrap_or(false))
            {
                keys.insert(path.join("."));
                if path.len() >= 3 {
                    keys.insert(path[..path.len() - 1].join("."));
                }
            }
            path.pop();
        }
    }
    // One acceptance verdict per env-pinned section subtree; the walk
    // consults it by the leaf's first path segment.
    let accepted: BTreeMap<String, bool> = dict
        .iter()
        .map(|(section, value)| {
            let names_settings = match value {
                figment::value::Value::Dict(_, subdict) => section_names_settings(section, subdict),
                _ => false, // a bare root leaf names no section field
            };
            (section.clone(), names_settings)
        })
        .collect();
    let mut keys = BTreeSet::new();
    walk(dict, &mut Vec::new(), &mut keys, &accepted);
    keys
}

/// The provider chain (binding, plan §4.1).
fn figment(path: Option<PathBuf>) -> Figment {
    warn_theme_env_near_miss();
    let path = path.unwrap_or_else(|| PathBuf::from(DEFAULT_CONFIG_PATH));
    Figment::from(Serialized::defaults(AppConfig::default()))
        .merge(Toml::file(path)) // absent file contributes nothing
        .merge(env_provider())
}

/// The theme env key's canonical spelling: the nested-ladder form the
/// `Env::prefixed(..).split("__")` provider maps onto `[ui] theme`
/// (#1511).
const THEME_ENV_CANONICAL: &str = "TASKBOARD_UI__THEME";

/// The theme env key's near-miss spelling: a single underscore. It
/// contains no `__`, so the ladder decodes it as the root key
/// `ui_theme`, which no [`AppConfig`] field binds — figment merges
/// unknown keys silently and the override is dropped without
/// complaint (#1511).
const THEME_ENV_NEAR_MISS: &str = "TASKBOARD_UI_THEME";

/// The pure near-miss core (#1511): the near-miss names present
/// (per `is_set`) whose canonical spelling is absent. The detection
/// stays pure so the truth table is structurally testable (plan T3);
/// the boot-time `warn!` is a one-line consumer (log text is never
/// asserted, AGENTS §5).
fn theme_env_near_misses(is_set: &dyn Fn(&str) -> bool) -> Vec<&'static str> {
    if is_set(THEME_ENV_CANONICAL) || !is_set(THEME_ENV_NEAR_MISS) {
        Vec::new()
    } else {
        vec![THEME_ENV_NEAR_MISS]
    }
}

/// The boot-time consumer (#1511): an operator who exported the
/// single-underscore spelling is told at boot instead of being
/// silently ignored. No alias ships (plan D3 — the `__` nesting is
/// the global figment convention; an alias for one key would diverge
/// every other key's spelling contract).
fn warn_theme_env_near_miss() {
    let is_set = |key: &str| std::env::var_os(key).is_some();
    for near_miss in theme_env_near_misses(&is_set) {
        tracing::warn!(
            near_miss,
            canonical = THEME_ENV_CANONICAL,
            "environment variable has no effect: the nested config ladder splits on '__'"
        );
    }
}

/// `<data-dir>/taskboard/taskboard.db`, or `None` when the platform has
/// no data dir (documented: `~` is not expanded).
fn default_db_path() -> Option<PathBuf> {
    crate::platform_dirs::data_dir().map(|d| d.join("taskboard").join("taskboard.db"))
}

/// The real-home guard's pure core (#1554): when `sandboxed` (the
/// [`SANDBOX_SENTINEL_ENV`] sentinel is armed) and any consulted path
/// sits under `home`, the typed refusal names the first offender.
/// Match is `Path::starts_with` over the lexically normalized forms —
/// component-wise, so `<home>/x` is under `<home>` but
/// `<home>-evil/x` is not, and a `..` segment resolves lexically
/// instead of laundering a home path past the prefix (`/var/tmp/../`
/// `<home>/x` is refused; `<home>/../elsewhere` is not). Symlinks are
/// the consumer's job ([`sandbox_guard_refusal`] adds the canonical
/// form of an existing path) — the pure core stays filesystem-free.
/// Unarmed, or no home on the platform, the guard is inert —
/// production semantics are unchanged.
fn sandbox_real_home_refusal(
    sandboxed: bool,
    home: Option<&Path>,
    consulted: impl IntoIterator<Item = PathBuf>,
) -> Option<ConfigError> {
    if !sandboxed {
        return None;
    }
    let home = home?;
    consulted
        .into_iter()
        .map(|path| lexically_normalized(&path))
        .find(|path| path.starts_with(home))
        .map(|path| ConfigError::SandboxedRealHomePath { path })
}

/// The lexical normalization the guard matches over: `.` components
/// dropped, each `..` popped one component (an empty stack absorbs a
/// leading `..`, mirroring [`std::path::Component`]'s own pass-through).
/// No filesystem access — a purely textual reading of the path.
fn lexically_normalized(path: &Path) -> PathBuf {
    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                normalized.pop();
            }
            component => normalized.push(component.as_os_str()),
        }
    }
    normalized
}

/// Every form the consulted path can take on disk: itself
/// (normalized), its CWD-resolved spelling when relative (a relative
/// `db_path` is consulted against the process's working directory),
/// and its canonical form when it exists (a symlink planted in the
/// sandbox must not launder a real-home destination past the lexical
/// prefix). Order is irrelevant — the caller only needs "any form
/// under home".
fn sandbox_path_check_forms(path: &Path) -> Vec<PathBuf> {
    let mut forms = vec![lexically_normalized(path)];
    if path.is_relative()
        && let Ok(cwd) = std::env::current_dir()
    {
        forms.push(lexically_normalized(&cwd.join(path)));
    }
    if let Ok(canonical) = std::fs::canonicalize(path) {
        forms.push(canonical);
    }
    forms
}

/// The guard's boot-time consumer (#1554), called from
/// [`AppConfig::extract_raw`] after the db default is filled: reads
/// the sentinel and the platform home dir and hands the pure core the
/// check forms of the two consulted paths — the config file actually
/// used (the probe path, explicit or resolved) and the resolved db
/// path. The refusal's payload names the *configured* path, not a
/// resolved form.
fn sandbox_guard_refusal(config_file: &Path, db_path: Option<&Path>) -> Option<ConfigError> {
    let sandboxed = std::env::var_os(SANDBOX_SENTINEL_ENV).is_some();
    if !sandboxed {
        return None;
    }
    let home = dirs::home_dir()?;
    let consulted =
        std::iter::once(config_file.to_path_buf()).chain(db_path.map(Path::to_path_buf));
    for path in consulted {
        let refused = sandbox_path_check_forms(&path)
            .into_iter()
            .any(|form| sandbox_real_home_refusal(true, Some(&home), [form]).is_some());
        if refused {
            return Some(ConfigError::SandboxedRealHomePath { path });
        }
    }
    None
}

/// The guard at the non-config seams that also resolve a taskboard
/// home path from platform dirs (the REPL history, `repl.rs`): true
/// when the sentinel is armed and `path` sits under the real home —
/// the caller degrades to its in-sandbox or in-memory behavior
/// instead of touching the operator's home.
pub(crate) fn sandbox_path_refused(path: &Path) -> bool {
    let Some(home) = dirs::home_dir() else {
        return false;
    };
    std::env::var_os(SANDBOX_SENTINEL_ENV).is_some()
        && sandbox_path_check_forms(path)
            .into_iter()
            .any(|form| sandbox_real_home_refusal(true, Some(&home), [form]).is_some())
}

/// The pdf-export defaults' guard (#1560): `Some(dir)` when the
/// sentinel is armed and the resolved default directory sits under
/// the real home — the caller refuses (or suppresses the default)
/// instead of writing there. One shared predicate so the three export
/// legs cannot diverge: the CLI names the path typed, the GUI legs
/// degrade the default to "no default".
pub(crate) fn sandboxed_default_refusal(dir: &Path) -> Option<PathBuf> {
    let home = dirs::home_dir();
    sandboxed_default_refusal_core(
        std::env::var_os(SANDBOX_SENTINEL_ENV).is_some(),
        home.as_deref(),
        dir,
    )
}

/// The pure core of [`sandboxed_default_refusal`], injected-triple
/// tested like [`sandbox_real_home_refusal`]: the same check-forms
/// match (lexical normalization, cwd spelling, canonical form) so a
/// `..` segment or a sandbox symlink cannot launder the prefix.
fn sandboxed_default_refusal_core(
    sandboxed: bool,
    home: Option<&Path>,
    dir: &Path,
) -> Option<PathBuf> {
    if sandboxed
        && sandbox_path_check_forms(dir)
            .into_iter()
            .any(|form| sandbox_real_home_refusal(true, home, [form]).is_some())
    {
        Some(dir.to_path_buf())
    } else {
        None
    }
}

/// The host-presence half of `DeckClient::new`'s URL rules, without
/// constructing a client: scheme http/https, a non-empty host, and no
/// userinfo in the authority (F12-02 — reqwest never applies URL
/// userinfo as auth, so a pasted credential could only leak). The
/// grammar split is the sync crate's shared [`authority_of`] (the
/// F8-09 fold — this was a hand-rolled fork of the same split); the
/// sync crate parses the full URL again at client construction, so a
/// drift here fails closed (bootstrap's `Client` variant).
///
/// `#[doc(hidden)]` test exposure: the settings-form mirror's parity
/// pin (`crates/taskboard-app/tests/settings_form_parity.rs`) asserts
/// this authoritative predicate and the UI mirror agree over the
/// shared fixture table — divergence breaks the pin loudly (issue
/// #1358). Not part of the crate's public contract; advisory-only in
/// any external use.
#[doc(hidden)]
#[must_use]
pub fn reqwest_host_ok(raw: &str) -> bool {
    let (scheme, authority) = taskboard_sync_nextcloud::client::authority_of(raw);
    if !matches!(scheme, Some("http" | "https")) {
        return false;
    }
    // Any `@` in the authority is userinfo (rejected even when the
    // user part is empty — fail-closed direction of the documented
    // parity policy).
    if authority.contains('@') {
        return false;
    }
    !authority.is_empty()
}

/// The read(NotFound → empty)→parse skeleton shared by every config
/// overlay writer (round-1 chunk-2 extraction): the file is operator
/// territory, so writers mutate a table subtree of the parsed
/// `DocumentMut` and write it back atomically — comments, formatting,
/// and unrelated tables are `toml_edit`-preserved by construction.
/// An absent file parses as an empty document (the writer creates it).
pub(crate) fn overlay_document(path: &Path) -> std::io::Result<toml_edit::DocumentMut> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(err) => return Err(err),
    };
    text.parse::<toml_edit::DocumentMut>()
        .map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))
}

/// Distinguishes "exists but cannot be read" from a content failure
/// before the figment read: figment folds every provider failure into
/// `Decode`, so a permission denial on the config used to surface as
/// `kind="decode"` ("configuration rejected") — issue #386's second
/// half. An open failure other than a raced delete (the absent-file
/// path, as before the probe) is [`ConfigError::UnreadableFile`].
/// TOCTOU window: permissions may change between this probe and
/// figment's own read — a boot-once race, accepted.
#[allow(clippy::result_large_err)] // same enum, same once-at-boot shape
fn probe_readable(path: &Path) -> Result<(), ConfigError> {
    if !path.is_file() {
        return Ok(());
    }
    match std::fs::File::open(path) {
        Ok(_) => Ok(()),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(source) => Err(ConfigError::UnreadableFile {
            path: path.to_path_buf(),
            source,
        }),
    }
}

/// Atomically rewrites the config file at `path` with `contents`
/// (overlay on connect, key strip on logout — the only two writers of
/// this artifact): tmp sidecar in the same directory, then rename.
/// The sidecar is created owner-only (F12-01; ADR 0012 — the
/// `repl_history` idiom, never a process-global umask mutation) and
/// before the rename adopts the destination's existing permission
/// bits: the file's mode is operator territory (issue #386 — a
/// root-run `connect` on the kiosk appliance must not tighten the
/// runbook-installed 0644 config to 0600 `root:root`), so a rewrite
/// preserves it; only a file this writer *creates* (no prior mode)
/// lands 0600. The sidecar itself only ever carries the mode it
/// finalizes to — owner-only until the destination's stat (any stat
/// failure means "no mode to preserve" and fails safe toward the
/// stricter created-mode) may re-mode it to the preserved bits. That
/// preserved mode is masked to `0o777` — a config never carries
/// setuid/setgid/sticky.
pub(crate) fn write_config_atomic(path: &Path, contents: &str) -> std::io::Result<()> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("taskboard-tmp");
    {
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create(true).truncate(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt as _;
            options.mode(0o600);
        }
        let mut file = options.open(&tmp)?;
        std::io::Write::write_all(&mut file, contents.as_bytes())?;
        #[cfg(unix)]
        if let Ok(meta) = std::fs::metadata(path) {
            use std::os::unix::fs::PermissionsExt as _;
            let mut perms = std::fs::metadata(&tmp)?.permissions();
            perms.set_mode(meta.permissions().mode() & 0o777);
            std::fs::set_permissions(&tmp, perms)?;
        }
        file.sync_all().ok();
    }
    std::fs::rename(&tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use figment::value::Dict;
    use std::time::Duration;

    // -- the env-locked presence set (W-10/W-11, #2147) ------------

    const DIFF_SEED: &str = "[ui]\nscale = 1.5\ndue_soon_days = 3\n\
         [sync]\npoll_interval_secs = 30\n\
         [reminders]\ntick_secs = 1\n";

    /// The effective decode over the W-11 seed: defaults → the seed
    /// toml → the injected env dict (a map-backed provider, never
    /// process env — the deterministic-by-construction rule). Since
    /// #2147 only the empty-env equivalence (W-11) drives it: the
    /// presence rows feed their dicts straight to the walk.
    fn effective_with(env: Dict) -> AppConfig {
        let mut config: AppConfig = Figment::from(Serialized::defaults(AppConfig::default()))
            .merge(Toml::string(DIFF_SEED))
            .merge(Serialized::defaults(env))
            .extract()
            .expect("the injected chain decodes");
        // The default db fill both real decodes perform (the diff
        // must not fire on the fill).
        if config.storage.db_path.is_none() {
            config.storage.db_path = default_db_path();
        }
        config
    }

    fn file_only() -> AppConfig {
        AppConfig::decode_file_only_str(DIFF_SEED).expect("the file decodes")
    }

    #[test]
    fn env_overridden_keys_truth_table() {
        // No env: empty set.
        let keys = keys_env_provides(&Dict::new());
        assert!(keys.is_empty(), "no env, no keys: {keys:?}");

        // An env-provided key names exactly its dotted path (a depth-2
        // leaf: no container spelling).
        let mut env = Dict::new();
        env.insert(
            "sync".into(),
            Dict::from([("poll_interval_secs".into(), 90.into())]).into(),
        );
        let keys = keys_env_provides(&env);
        assert_eq!(
            keys,
            ["sync.poll_interval_secs".to_owned()].into_iter().collect()
        );

        // A key under a section the file does not carry is in the
        // set: presence reads the env layer alone — the file is not an
        // input.
        let mut env = Dict::new();
        env.insert(
            "app".into(),
            Dict::from([("shutdown_timeout_secs".into(), 3.into())]).into(),
        );
        let keys = keys_env_provides(&env);
        assert!(keys.contains("app.shutdown_timeout_secs"));

        // Several sections at once: exactly the provided leaves,
        // sorted.
        let mut env = Dict::new();
        env.insert(
            "ui".into(),
            Dict::from([("scale".into(), 2.0.into())]).into(),
        );
        env.insert(
            "reminders".into(),
            Dict::from([("tick_secs".into(), 60.into())]).into(),
        );
        let keys = keys_env_provides(&env);
        assert_eq!(
            keys,
            ["reminders.tick_secs", "ui.scale"]
                .into_iter()
                .map(str::to_owned)
                .collect::<BTreeSet<_>>(),
            "sorted and deduped by construction"
        );

        // The whole-table-skipped sections (#1887): presence needs no
        // explode — the walk reports exactly the provided key. The
        // value diff's table-presence artifact (`web.enabled`) is not
        // env-provided and leaves the set; its VALUE still flips
        // through the in-table default (us4_s8 pins that column).
        let mut env = Dict::new();
        env.insert(
            "web".into(),
            Dict::from([("refresh_secs".into(), 15.into())]).into(),
        );
        let keys = keys_env_provides(&env);
        assert_eq!(
            keys,
            ["web.refresh_secs"]
                .into_iter()
                .map(str::to_owned)
                .collect::<BTreeSet<_>>(),
            "exactly the provided key — no `web.enabled` artifact (#2147)"
        );

        let mut env = Dict::new();
        env.insert(
            "ipc".into(),
            Dict::from([("enabled".into(), false.into())]).into(),
        );
        let keys = keys_env_provides(&env);
        assert_eq!(
            keys,
            ["ipc.enabled".to_owned()].into_iter().collect(),
            "presence reports the key regardless of value"
        );

        // A map-subtree entry at depth 4: the facts vocabulary spells
        // the container WHOLE (`ui.keymap.overrides`) and matches by
        // exact membership (`commands/config.rs`, `adapter/settings.rs`),
        // so the leaf contributes its path AND its immediate
        // container's — the whole-subtree spelling stays lit.
        let mut env = Dict::new();
        env.insert(
            "ui".into(),
            Dict::from([(
                "keymap".into(),
                Dict::from([(
                    "overrides".into(),
                    Dict::from([(
                        "0f0e0d0c-1111-2222-3333-456789abcdef".into(),
                        "board".into(),
                    )])
                    .into(),
                )])
                .into(),
            )])
            .into(),
        );
        let keys = keys_env_provides(&env);
        assert_eq!(
            keys,
            [
                "ui.keymap.overrides",
                "ui.keymap.overrides.0f0e0d0c-1111-2222-3333-456789abcdef",
            ]
            .into_iter()
            .map(str::to_owned)
            .collect::<BTreeSet<_>>(),
            "the depth-4 leaf contributes its container spelling too"
        );
    }

    /// A `TASKBOARD_*` variable naming no config setting is not
    /// reported (#2147's CI finding: CI exports
    /// `TASKBOARD_PTY_TEST_GAP_LOG`; a variable that names no setting
    /// is not a setting, so the env layer's inert keys — the near-miss
    /// `ui_theme`, the secrets/bootstrap pair — are not reported
    /// either, exactly as the pre-#2147 value diff ignored them).
    #[test]
    fn a_non_setting_variable_is_not_reported() {
        let mut env = Dict::new();
        env.insert(
            "pty".into(),
            Dict::from([(
                "test".into(),
                Dict::from([("gap_log".into(), "/var/tmp/pty-gap".into())]).into(),
            )])
            .into(),
        );
        let keys = keys_env_provides(&env);
        assert!(
            keys.is_empty(),
            "a TASKBOARD_* variable naming no setting is not reported: {keys:?}"
        );
    }

    /// [`KNOWN_SECTIONS`]'s drift pin: every registered section name
    /// decodes a real field of that very section, so a rename, a
    /// removal, or a new section that forgot the registry fails here
    /// until it follows.
    #[test]
    fn every_known_section_decodes_a_real_field() {
        let probes: [(&str, figment::value::Dict); 13] = [
            ("app", Dict::from([("mode".into(), "daemon".into())])),
            (
                "nextcloud",
                Dict::from([("server_url".into(), "https://c.example".into())]),
            ),
            (
                "storage",
                Dict::from([("db_path".into(), "/tmp/probe.db".into())]),
            ),
            ("sync", Dict::from([("backend".into(), "nextcloud".into())])),
            ("reminders", Dict::from([("enabled".into(), true.into())])),
            ("ui", Dict::from([("scale".into(), 1.0.into())])),
            (
                "kiosk",
                Dict::from([(
                    "fixed_board".into(),
                    "00000000-0000-0000-0000-000000000000".into(),
                )]),
            ),
            ("web", Dict::from([("enabled".into(), true.into())])),
            ("ipc", Dict::from([("enabled".into(), true.into())])),
            (
                "preferences",
                Dict::from([("day_start_time".into(), "05:30".into())]),
            ),
            ("focus", Dict::from([("enabled".into(), true.into())])),
            ("files_sync", Dict::from([("enabled".into(), true.into())])),
            (
                "export",
                Dict::from([("open_after_export".into(), true.into())]),
            ),
        ];
        for (section, fields) in probes {
            let mut dict = Dict::new();
            dict.insert(section.to_owned(), fields.into());
            Figment::from(Serialized::defaults(AppConfig::default()))
                .merge(Serialized::defaults(dict))
                .extract::<AppConfig>()
                .unwrap_or_else(|err| panic!("the {section} section probe must decode: {err}"));
        }
    }

    /// The #2147 ruling: presence, regardless of value. A pin whose
    /// value EQUALS the file layer's still shadows every later file
    /// edit for that key, so it is env-locked exactly like a deviating
    /// one — the pre-#2147 "identical values are not a diff" contract
    /// is superseded. Both corners: a plain section field and a pin
    /// over a whole-table-skipped section (the value diff reported
    /// nothing for either).
    #[test]
    fn a_value_equal_pin_still_reports_presence() {
        let mut env = Dict::new();
        env.insert(
            "sync".into(),
            Dict::from([("poll_interval_secs".into(), 30.into())]).into(),
        );
        let keys = keys_env_provides(&env);
        assert!(
            keys.contains("sync.poll_interval_secs"),
            "a value-equal pin is env-locked presence (#2147 ruling): {keys:?}"
        );

        let mut env = Dict::new();
        env.insert(
            "web".into(),
            Dict::from([("enabled".into(), false.into())]).into(),
        );
        let keys = keys_env_provides(&env);
        assert!(
            keys.contains("web.enabled"),
            "a value-equal pin over the skipped table is presence too \
             (#2147 ruling): {keys:?}"
        );
    }

    /// The #1887 reviewer pin's invariant, transferred to presence
    /// (#2147): a depth-2 subtree pin (`kiosk.rotation`) contributes
    /// the whole-subtree spelling the facts vocabulary spells — the
    /// container rule (a leaf at depth >= 3 also emits its immediate
    /// container's path) keeps the fact row lit, and the per-field
    /// leaves ride along. The old guard pinned the value diff; this
    /// pins the same consumer spelling under the presence walk.
    #[test]
    fn a_deep_subtree_pin_reports_the_fact_spelling() {
        let mut env = Dict::new();
        env.insert(
            "kiosk".into(),
            Dict::from([(
                "rotation".into(),
                Dict::from([
                    ("modes".into(), vec!["board", "today"].into()),
                    ("dwell_secs".into(), 60.into()),
                ])
                .into(),
            )])
            .into(),
        );
        let keys = keys_env_provides(&env);
        assert_eq!(
            keys,
            [
                "kiosk.rotation",
                "kiosk.rotation.dwell_secs",
                "kiosk.rotation.modes",
            ]
            .into_iter()
            .map(str::to_owned)
            .collect::<BTreeSet<_>>(),
            "the depth-2 subtree pin keeps the fact spelling and adds its leaves"
        );
    }

    /// The default db fill reports like any key (R3): an env pin of
    /// `storage.db_path` is presence.
    #[test]
    fn a_db_path_override_reports_like_any_key() {
        let mut env = Dict::new();
        env.insert(
            "storage".into(),
            Dict::from([("db_path".into(), "/tmp/other.db".into())]).into(),
        );
        let keys = keys_env_provides(&env);
        assert!(keys.contains("storage.db_path"), "{keys:?}");
    }

    /// W-11: the file-only decode equals the effective decode when
    /// env is empty — the trivial fixed point. The JSON-equality half
    /// pins the two provider chains' agreement, the invariant the
    /// settings editor's prove gate rides (the presence walk needs no
    /// file at all; the empty walk is the truth table's first row).
    #[test]
    fn file_only_equals_effective_when_env_is_empty() {
        let left = serde_json::to_value(file_only()).expect("serializes");
        let right = serde_json::to_value(effective_with(Dict::new())).expect("serializes");
        assert_eq!(left, right);
    }

    /// The attribution helper: field-carrying variants name their
    /// dotted key; payload-less variants attribute to nothing (the
    /// warn-and-write arm's input).
    #[test]
    fn config_error_field_attribution() {
        assert_eq!(
            ConfigError::InvalidDuration {
                field: "sync.poll_interval_secs"
            }
            .field(),
            Some("sync.poll_interval_secs")
        );
        assert_eq!(
            ConfigError::InvalidDayStartTime {
                field: "preferences.day_start_time"
            }
            .field(),
            Some("preferences.day_start_time")
        );
        assert_eq!(
            ConfigError::DuplicateConnectorName { name: "w".into() }.field(),
            Some("sync.connectors")
        );
        assert_eq!(ConfigError::Decode(figment::Error::from("x")).field(), None);
        assert_eq!(ConfigError::EmptyDbPath.field(), None);
    }

    fn valid() -> AppConfig {
        AppConfig {
            nextcloud: NextcloudSection {
                server_url: Some("https://cloud.example.com".into()),
                username: Some("alice".into()),
                credential_store: CredentialStoreKind::Keyring,
            },
            storage: StorageSection {
                db_path: Some(PathBuf::from("/tmp/taskboard.db")),
            },
            ..AppConfig::default()
        }
    }

    #[test]
    fn validate_accepts_a_complete_config() {
        valid().validate().expect("valid config validates");
    }

    #[test]
    fn validate_rejects_empty_username() {
        let mut c = valid();
        c.nextcloud.username = Some("   ".into());
        assert!(matches!(c.validate(), Err(ConfigError::EmptyUsername)));
    }

    #[test]
    fn validate_rejects_bad_urls_like_the_deck_client() {
        for raw in ["cloud.example.com", "ftp://x", "https://"] {
            let mut c = valid();
            c.nextcloud.server_url = Some(raw.into());
            assert!(
                matches!(c.validate(), Err(ConfigError::InvalidServerUrl)),
                "{raw} must be rejected"
            );
        }
    }

    /// F12-02 (#260): userinfo-bearing server URLs are rejected like
    /// any other invalid URL — the credential was never applied as auth
    /// and could only leak (this is the config half; the sync crate's
    /// client rejects the same string at construction).
    #[test]
    fn validate_rejects_userinfo_urls_like_the_deck_client() {
        for raw in ["https://u:pw@example.com", "http://u@example.com"] {
            let mut c = valid();
            c.nextcloud.server_url = Some(raw.into());
            assert!(
                matches!(c.validate(), Err(ConfigError::InvalidServerUrl)),
                "{raw} must be rejected"
            );
        }
    }

    /// F12-03 (#261): the cleartext classifier is pure and
    /// scheme-only — the warning trigger is literally the `http://`
    /// scheme, no host classification.
    #[test]
    fn url_is_cleartext_classifies_by_scheme_only() {
        assert!(super::url_is_cleartext("http://cloud.example.com"));
        assert!(!super::url_is_cleartext("https://cloud.example.com"));
        assert!(!super::url_is_cleartext("ftp://x"));
        assert!(!super::url_is_cleartext("not a url"));
    }

    /// The #1511 near-miss detector's truth table over injected
    /// presence sets (the pure core takes a lookup, so no process-env
    /// mutation is needed — the crate forbids `unsafe`, and edition
    /// 2024 makes `set_var` unsafe; the boot consumer's `var_os` read
    /// is a one-line shell around this core).
    #[test]
    fn theme_env_near_miss_detector_truth_table() {
        let lookup = |set: &'static [&'static str]| move |key: &str| set.contains(&key);

        // Neither set: empty.
        assert_eq!(super::theme_env_near_misses(&lookup(&[])), [] as [&str; 0]);

        // The near-miss alone: exactly the single-underscore spelling.
        assert_eq!(
            super::theme_env_near_misses(&lookup(&[super::THEME_ENV_NEAR_MISS])),
            vec![super::THEME_ENV_NEAR_MISS]
        );

        // The canonical form set: empty, even with the near-miss
        // alongside (the working override needs no warning).
        assert_eq!(
            super::theme_env_near_misses(&lookup(&[
                super::THEME_ENV_NEAR_MISS,
                super::THEME_ENV_CANONICAL
            ])),
            [] as [&str; 0]
        );
    }

    #[test]
    fn validate_rejects_invalid_durations() {
        let mut c = valid();
        c.sync.poll_interval_secs = 0;
        assert!(matches!(
            c.validate(),
            Err(ConfigError::InvalidDuration {
                field: "sync.poll_interval_secs"
            })
        ));
        let mut c = valid();
        c.sync.backoff_initial_secs = 400;
        assert!(matches!(
            c.validate(),
            Err(ConfigError::InvalidDuration { .. })
        ));
    }

    /// The `[sync]` HTTP timeout keys (issue #1540): absent keys decode to
    /// the transport consts' defaults; present keys decode to the set
    /// values (`http_timeouts()` is the read side).
    #[test]
    fn http_timeout_keys_decode_defaults_and_file_values() {
        let config = decode("[app]\n").expect("an absent table decodes");
        assert_eq!(
            config.http_timeouts(),
            (
                Duration::from_secs(DEFAULT_HTTP_CONNECT_TIMEOUT_SECS),
                Duration::from_secs(DEFAULT_HTTP_READ_TIMEOUT_SECS)
            )
        );
        let config = decode("[sync]\nhttp_connect_timeout_secs = 7\nhttp_read_timeout_secs = 45\n")
            .expect("the keys decode");
        assert_eq!(
            config.http_timeouts(),
            (Duration::from_secs(7), Duration::from_secs(45))
        );
    }

    /// Zero arms no usable bound; one past the ceiling smells like a unit
    /// mistake (plan D-2) — both reject typed per key. The ceiling itself
    /// (3600 s) is accepted: pathological-but-intentional installs stay
    /// expressible.
    #[test]
    fn validate_rejects_zero_and_over_ceiling_http_timeouts_and_accepts_the_ceiling() {
        let mut c = valid();
        c.sync.http_connect_timeout_secs = 0;
        assert!(matches!(
            c.validate(),
            Err(ConfigError::InvalidDuration {
                field: "sync.http_connect_timeout_secs"
            })
        ));
        let mut c = valid();
        c.sync.http_connect_timeout_secs = HTTP_TIMEOUT_MAX_SECS + 1;
        assert!(matches!(
            c.validate(),
            Err(ConfigError::InvalidDuration {
                field: "sync.http_connect_timeout_secs"
            })
        ));
        let mut c = valid();
        c.sync.http_read_timeout_secs = 0;
        assert!(matches!(
            c.validate(),
            Err(ConfigError::InvalidDuration {
                field: "sync.http_read_timeout_secs"
            })
        ));
        let mut c = valid();
        c.sync.http_read_timeout_secs = HTTP_TIMEOUT_MAX_SECS + 1;
        assert!(matches!(
            c.validate(),
            Err(ConfigError::InvalidDuration {
                field: "sync.http_read_timeout_secs"
            })
        ));
        let mut c = valid();
        c.sync.http_connect_timeout_secs = HTTP_TIMEOUT_MAX_SECS;
        c.sync.http_read_timeout_secs = HTTP_TIMEOUT_MAX_SECS;
        c.validate().expect("the ceiling itself validates");
    }

    #[test]
    fn credential_base_dir_is_the_db_parent() {
        let mut config = AppConfig::default();
        config.storage.db_path = Some(PathBuf::from("/srv/taskboard/taskboard.db"));
        assert_eq!(config.credential_base_dir(), Path::new("/srv/taskboard"));
        // A bare filename roots the store at the process directory.
        config.storage.db_path = Some(PathBuf::from("taskboard.db"));
        assert_eq!(config.credential_base_dir(), Path::new("."));
    }

    #[test]
    fn validate_rejects_empty_db_path() {
        let mut c = valid();
        c.storage.db_path = Some(PathBuf::new());
        assert!(matches!(c.validate(), Err(ConfigError::EmptyDbPath)));
    }

    #[test]
    fn ui_scale_defaults_to_one_and_round_trips() {
        let round: AppConfig = Figment::from(Serialized::defaults(AppConfig::default()))
            .extract()
            .expect("defaults extract");
        assert!((round.ui.scale - DEFAULT_UI_SCALE).abs() < f64::EPSILON);
    }

    #[test]
    fn ui_scale_default_agrees_with_the_quantity_default() {
        assert_eq!(
            taskboard_ui_slint::UiScale::default().get(),
            DEFAULT_UI_SCALE
        );
    }

    #[test]
    fn ui_scale_accepts_the_range_boundaries() {
        let mut c = valid();
        c.ui.scale = UI_SCALE_MIN;
        c.validate().expect("0.5 validates");
        let mut c = valid();
        c.ui.scale = UI_SCALE_MAX;
        c.validate().expect("3.0 validates");
    }

    #[test]
    fn due_soon_days_defaults_to_one_and_round_trips() {
        let round: AppConfig = Figment::from(Serialized::defaults(AppConfig::default()))
            .extract()
            .expect("defaults extract");
        assert_eq!(round.ui.due_soon_days, 1, "absent decodes to the default");
        let mut c = valid();
        c.ui.due_soon_days = 14;
        c.validate().expect("14 validates");
        let round: AppConfig = Figment::from(Serialized::defaults(AppConfig::default()))
            .merge(Toml::string("[ui]\ndue_soon_days = 14"))
            .extract()
            .expect("14 decodes");
        assert_eq!(round.ui.due_soon_days, 14, "14 round-trips");
    }

    #[test]
    fn due_soon_days_zero_is_legal_and_huge_is_typed_rejection() {
        let mut c = valid();
        c.ui.due_soon_days = 0;
        c.validate().expect("0 is legal: an empty soon set");
        let mut c = valid();
        c.ui.due_soon_days = 4000;
        assert!(matches!(
            c.validate(),
            Err(ConfigError::InvalidDueSoonDays {
                field: "ui.due_soon_days"
            })
        ));
    }

    /// The #1697/#1698 time constants: defaults, TOML round-trips
    /// (including the comma-separated ladder grammar), and the typed
    /// range rejections at every bound.
    #[test]
    fn the_time_constants_default_and_round_trip_through_toml() {
        let round: AppConfig = Figment::from(Serialized::defaults(AppConfig::default()))
            .extract()
            .expect("defaults extract");
        assert_eq!(round.ui.upcoming_days, 7, "absent decodes to the default");
        assert_eq!(round.ui.review_window_short_days, 7);
        assert_eq!(round.ui.review_window_long_days, 30);
        assert_eq!(round.ui.timer_preset_mins, vec![1, 5, 10, 25, 60]);
        assert_eq!(round.reminders.snooze_postpone_mins, 60);
        assert_eq!(round.reminders.snooze_spans_mins, vec![60, 240, 1440, 4320]);
        assert_eq!(round.reminders.alarm_window_snooze_mins, 10);
        let round: AppConfig = Figment::from(Serialized::defaults(AppConfig::default()))
            .merge(Toml::string(
                "[ui]\nupcoming_days = 14\nreview_window_short_days = 7\n\
                 review_window_long_days = 60\ntimer_preset_mins = [2, 5, 15, 30]\n\
                 \n[reminders]\nsnooze_postpone_mins = 30\nsnooze_spans_mins = [30, 120, 1440]\n\
                 alarm_window_snooze_mins = 15\n",
            ))
            .extract()
            .expect("the new keys decode");
        assert_eq!(round.ui.upcoming_days, 14);
        assert_eq!(round.ui.review_window_long_days, 60);
        assert_eq!(round.ui.timer_preset_mins, vec![2, 5, 15, 30]);
        assert_eq!(round.reminders.snooze_postpone_mins, 30);
        assert_eq!(round.reminders.snooze_spans_mins, vec![30, 120, 1440]);
        assert_eq!(round.reminders.alarm_window_snooze_mins, 15);
    }

    /// The typed validation ladder for every new scalar: one step past
    /// each bound is the variant naming the dotted key.
    #[test]
    fn the_time_constants_reject_out_of_range_as_the_typed_variants() {
        let mut c = valid();
        c.ui.upcoming_days = 4000;
        assert!(matches!(
            c.validate(),
            Err(ConfigError::InvalidUpcomingDays {
                field: "ui.upcoming_days"
            })
        ));
        let mut c = valid();
        c.ui.review_window_short_days = 0;
        assert!(matches!(
            c.validate(),
            Err(ConfigError::InvalidReviewWindowDays {
                field: "ui.review_window_short_days"
            })
        ));
        let mut c = valid();
        c.ui.review_window_long_days = 366;
        assert!(matches!(
            c.validate(),
            Err(ConfigError::InvalidReviewWindowDays {
                field: "ui.review_window_long_days"
            })
        ));
        let mut c = valid();
        c.reminders.snooze_postpone_mins = 10081;
        assert!(matches!(
            c.validate(),
            Err(ConfigError::InvalidSnoozePostponeMins {
                field: "reminders.snooze_postpone_mins"
            })
        ));
        let mut c = valid();
        c.reminders.alarm_window_snooze_mins = 0;
        assert!(matches!(
            c.validate(),
            Err(ConfigError::InvalidAlarmWindowSnooze {
                field: "reminders.alarm_window_snooze_mins"
            })
        ));
        // The bounds themselves are legal.
        let mut c = valid();
        c.ui.upcoming_days = 0;
        c.ui.review_window_short_days = 1;
        c.ui.review_window_long_days = 365;
        c.ui.timer_preset_mins = vec![1, 1440];
        c.reminders.snooze_postpone_mins = 10080;
        c.reminders.snooze_spans_mins = vec![1, 43200];
        c.reminders.alarm_window_snooze_mins = 1440;
        c.validate().expect("every documented bound validates");
    }

    /// The ladder shapes: empty, over-six, and out-of-range entries
    /// reject as the ladder's own variant.
    #[test]
    fn the_ladders_reject_bad_shapes_as_the_typed_variants() {
        for spans in [Vec::new(), vec![0], vec![43201], vec![1; 7]] {
            let mut c = valid();
            c.reminders.snooze_spans_mins = spans;
            assert!(
                matches!(
                    c.validate(),
                    Err(ConfigError::InvalidSnoozeSpans {
                        field: "reminders.snooze_spans_mins"
                    })
                ),
                "the bad spans shape must be rejected as InvalidSnoozeSpans"
            );
        }
        for presets in [Vec::new(), vec![0], vec![1441], vec![1; 7]] {
            let mut c = valid();
            c.ui.timer_preset_mins = presets;
            assert!(
                matches!(
                    c.validate(),
                    Err(ConfigError::InvalidTimerPresets {
                        field: "ui.timer_preset_mins"
                    })
                ),
                "the bad presets shape must be rejected as InvalidTimerPresets"
            );
        }
        // Six entries is the ceiling — legal on both ladders.
        let mut c = valid();
        c.ui.timer_preset_mins = vec![1, 2, 3, 4, 5, 6];
        c.reminders.snooze_spans_mins = vec![1, 2, 3, 4, 5, 6];
        c.validate().expect("six entries validate");
    }

    #[test]
    fn ui_scale_rejects_out_of_range_and_non_finite() {
        for scale in [0.49, 3.01, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let mut c = valid();
            c.ui.scale = scale;
            assert!(
                matches!(
                    c.validate(),
                    Err(ConfigError::InvalidScale { field: "ui.scale" })
                ),
                "{scale} must be rejected as InvalidScale"
            );
        }
    }

    #[test]
    fn ui_scale_error_kind_is_the_stable_discriminant() {
        assert_eq!(
            ConfigError::InvalidScale { field: "ui.scale" }.kind(),
            "invalid-scale"
        );
    }

    #[test]
    fn ui_theme_defaults_to_dark_and_round_trips() {
        let round: AppConfig = Figment::from(Serialized::defaults(AppConfig::default()))
            .extract()
            .expect("defaults extract");
        assert_eq!(round.ui.theme, "dark", "absent decodes to the default");
        let mut c = valid();
        c.ui.theme = "light".into();
        c.validate().expect("light validates");
        let round: AppConfig = Figment::from(Serialized::defaults(AppConfig::default()))
            .merge(Toml::string("[ui]\ntheme = \"light\""))
            .extract()
            .expect("light decodes");
        assert_eq!(round.ui.theme, "light", "light round-trips");
    }

    #[test]
    fn ui_theme_rejects_unknown_words_as_the_typed_variant() {
        for word in ["", "Dark", "system", "solarized"] {
            let mut c = valid();
            c.ui.theme = word.to_owned();
            assert!(
                matches!(
                    c.validate(),
                    Err(ConfigError::InvalidTheme { field: "ui.theme" })
                ),
                "{word} must be rejected as InvalidTheme"
            );
        }
    }

    #[test]
    fn ui_theme_error_kind_is_the_stable_discriminant() {
        assert_eq!(
            ConfigError::InvalidTheme { field: "ui.theme" }.kind(),
            "invalid-theme"
        );
    }

    /// T-14 — the `stack_widths` section round-trips (nested tables,
    /// uuid keys, u32 values).
    #[test]
    fn ui_stack_widths_round_trips() {
        let board = uuid::Uuid::from_u128(0x1001);
        let stack = uuid::Uuid::from_u128(0x2001);
        let toml = format!("[ui.stack_widths]\n'{board}' = {{ '{stack}' = 240 }}\n");
        let round: AppConfig = Figment::from(Serialized::defaults(AppConfig::default()))
            .merge(Toml::string(&toml))
            .extract()
            .expect("the nested table decodes");
        assert_eq!(
            round
                .ui
                .stack_widths
                .get(&board)
                .and_then(|stacks| stacks.get(&stack)),
            Some(&240u32)
        );
    }

    /// T-14 — old configs parse unchanged: an absent key is the empty
    /// map, and the default section serializes without the key (no
    /// empty husk).
    #[test]
    fn ui_stack_widths_absent_key_is_empty_and_serializes_to_nothing() {
        let round: AppConfig = Figment::from(Serialized::defaults(AppConfig::default()))
            .merge(Toml::string("[ui]\nscale = 1.5\n"))
            .extract()
            .expect("a width-less config decodes");
        assert!(round.ui.stack_widths.is_empty(), "old configs parse");

        let serialized = serde_json::to_value(AppConfig::default().ui).expect("serialize");
        assert!(
            serialized.get("stack_widths").is_none(),
            "the default section serializes without the key"
        );
    }

    /// T5 — the `window_geometry` table round-trips verbatim,
    /// including a negative position (left-of-primary geography).
    #[test]
    fn ui_window_geometry_round_trips_with_negative_positions() {
        let toml = "[ui.window_geometry]\nx = -1920\ny = 0\nwidth = 1366\nheight = 768\n";
        let round: AppConfig = Figment::from(Serialized::defaults(AppConfig::default()))
            .merge(Toml::string(toml))
            .extract()
            .expect("the geometry table decodes");
        assert_eq!(
            round.ui.window_geometry,
            Some(crate::config::WindowGeometryTable {
                x: -1920,
                y: 0,
                width: 1366,
                height: 768
            })
        );

        // The serializing half: a present key serializes back as the
        // four integer cells.
        let serialized = serde_json::to_value(round.ui).expect("serialize");
        let geometry = serialized.get("window_geometry").expect("present");
        assert_eq!(geometry.get("width"), Some(&serde_json::json!(1366)));
        assert_eq!(geometry.get("x"), Some(&serde_json::json!(-1920)));
    }

    /// T5 — old configs parse unchanged: an absent key is `None`, and
    /// the default section serializes without the key (no husk).
    #[test]
    fn ui_window_geometry_absent_key_is_none_and_serializes_to_nothing() {
        let round: AppConfig = Figment::from(Serialized::defaults(AppConfig::default()))
            .merge(Toml::string("[ui]\nscale = 1.5\n"))
            .extract()
            .expect("a geometry-less config decodes");
        assert_eq!(round.ui.window_geometry, None, "old configs parse");

        let serialized = serde_json::to_value(AppConfig::default().ui).expect("serialize");
        assert!(
            serialized.get("window_geometry").is_none(),
            "the default section serializes without the key"
        );
    }

    /// T5 — an unknown key inside the geometry table is a decode
    /// error (the `deny_unknown_fields` shape discipline).
    #[test]
    fn ui_window_geometry_unknown_key_is_a_decode_error() {
        let result: Result<AppConfig, _> = Figment::from(
            Serialized::defaults(AppConfig::default()),
        )
        .merge(Toml::string(
            "[ui.window_geometry]\nx = 0\ny = 0\nwidth = 100\nheight = 100\nmaximized = true\n",
        ))
        .extract();
        assert!(result.is_err(), "the hostile table refuses");
    }

    /// T5 — the `alarm_window_placement` table round-trips verbatim,
    /// including a negative coordinate (left-of-primary geography);
    /// the `window_geometry` test's two-field twin (#1321).
    #[test]
    fn ui_alarm_window_placement_round_trips_with_negative_coordinates() {
        let toml = "[ui.alarm_window_placement]\nx = -300.5\ny = 120.0\n";
        let round: AppConfig = Figment::from(Serialized::defaults(AppConfig::default()))
            .merge(Toml::string(toml))
            .extract()
            .expect("the placement table decodes");
        assert_eq!(
            round.ui.alarm_window_placement,
            Some(crate::config::AlarmWindowPlacementTable {
                x: -300.5,
                y: 120.0
            })
        );

        // The serializing half: a present key serializes back as the
        // two float cells.
        let serialized = serde_json::to_value(round.ui).expect("serialize");
        let placement = serialized.get("alarm_window_placement").expect("present");
        assert_eq!(placement.get("x"), Some(&serde_json::json!(-300.5)));
        assert_eq!(placement.get("y"), Some(&serde_json::json!(120.0)));
    }

    /// T5 — old configs parse unchanged: an absent key is `None`, and
    /// the default section serializes without the key (no husk).
    #[test]
    fn ui_alarm_window_placement_absent_key_is_none_and_serializes_to_nothing() {
        let round: AppConfig = Figment::from(Serialized::defaults(AppConfig::default()))
            .merge(Toml::string("[ui]\nscale = 1.5\n"))
            .extract()
            .expect("a placement-less config decodes");
        assert_eq!(round.ui.alarm_window_placement, None, "old configs parse");

        let serialized = serde_json::to_value(AppConfig::default().ui).expect("serialize");
        assert!(
            serialized.get("alarm_window_placement").is_none(),
            "the default section serializes without the key"
        );
    }

    /// T5 — an unknown key inside the placement table is a decode
    /// error (the `deny_unknown_fields` shape discipline).
    #[test]
    fn ui_alarm_window_placement_unknown_key_is_a_decode_error() {
        let result: Result<AppConfig, _> =
            Figment::from(Serialized::defaults(AppConfig::default()))
                .merge(Toml::string(
                    "[ui.alarm_window_placement]\nx = 0\ny = 0\nwidth = 100\n",
                ))
                .extract();
        assert!(result.is_err(), "the hostile table refuses");
    }

    #[test]
    fn unknown_key_in_the_ui_table_is_a_decode_error() {
        let result: Result<AppConfig, _> =
            Figment::from(Serialized::defaults(AppConfig::default()))
                .merge(Toml::string("[ui]\ntokens = 'x'"))
                .extract();
        assert!(result.is_err());
    }

    /// The `[sync]` cadence triple reaches the actor through the live
    /// settings snapshot, not the boot config.
    #[test]
    fn settings_snapshot_maps_the_sync_seconds_fields() {
        let snapshot = valid().settings_snapshot();
        assert_eq!(
            snapshot.poll_interval_secs.duration(),
            Duration::from_secs(30)
        );
        assert_eq!(
            snapshot.backoff_initial_secs.duration(),
            Duration::from_secs(5)
        );
        assert_eq!(
            snapshot.backoff_max_secs.duration(),
            Duration::from_secs(300)
        );
    }

    #[test]
    fn serde_round_trip_preserves_defaults() {
        let original = AppConfig::default();
        let round: AppConfig = Figment::from(Serialized::from(&original, "round-trip"))
            .extract()
            .expect("serialize defaults and extract them back");
        assert_eq!(round.app.mode, AppMode::Daemon);
        assert_eq!(round.sync.poll_interval_secs, DEFAULT_POLL_INTERVAL_SECS);
        assert_eq!(
            round.nextcloud.credential_store,
            CredentialStoreKind::Keyring
        );
        assert!(round.reminders.enabled);
        assert_eq!(round.reminders.tick_secs, DEFAULT_REMINDER_TICK_SECS);
        assert_eq!(round.reminders.default_before, DEFAULT_REMINDER_BEFORE);
        assert_eq!(round.reminders.sink, SinkChoice::Auto);
        assert_eq!(round.preferences.day_start_time, DEFAULT_DAY_START_TIME);
    }

    #[test]
    fn sink_decodes_the_three_kebab_words() {
        for (raw, expected) in [
            ("auto", SinkChoice::Auto),
            ("log", SinkChoice::Log),
            ("desktop", SinkChoice::Desktop),
        ] {
            let config: AppConfig = Figment::from(Serialized::defaults(AppConfig::default()))
                .merge(Toml::string(
                    format!("[reminders]\nsink = '{raw}'").as_str(),
                ))
                .extract()
                .unwrap_or_else(|_| panic!("sink = '{raw}' decodes"));
            assert_eq!(config.reminders.sink, expected);
        }
    }

    #[test]
    fn unknown_sink_value_is_a_decode_error() {
        // The KeymapPreset rule: an unknown enum value has no
        // meaningful drop — it fails the decode, never defaults.
        let result: Result<AppConfig, _> =
            Figment::from(Serialized::defaults(AppConfig::default()))
                .merge(Toml::string("[reminders]\nsink = 'sms'"))
                .extract();
        assert!(result.is_err());
    }

    #[test]
    fn validate_rejects_bad_reminder_values() {
        let mut c = valid();
        c.reminders.default_before = "5min".into();
        assert!(matches!(
            c.validate(),
            Err(ConfigError::InvalidDuration {
                field: "reminders.default_before"
            })
        ));
        let mut c = valid();
        c.reminders.tick_secs = 0;
        assert!(matches!(
            c.validate(),
            Err(ConfigError::InvalidDuration {
                field: "reminders.tick_secs"
            })
        ));
    }

    #[test]
    fn settings_snapshot_maps_the_reminders_table_with_the_sign_flip() {
        let mut c = valid();
        let snapshot = c.settings_snapshot();
        assert!(snapshot.reminders_enabled);
        assert_eq!(snapshot.tick_secs.get(), DEFAULT_REMINDER_TICK_SECS);
        assert_eq!(
            snapshot.reminder_before.as_duration().num_seconds(),
            -300,
            "the '5m' default speaks before (negative in domain terms)"
        );

        c.reminders.default_before = "0s".into();
        assert_eq!(
            c.settings_snapshot().reminder_before,
            taskboard_domain::ReminderOffset::at_due()
        );

        c.reminders.enabled = false;
        c.reminders.tick_secs = 7;
        let snapshot = c.settings_snapshot();
        assert!(!snapshot.reminders_enabled);
        assert_eq!(snapshot.tick_secs.get(), 7);
    }

    /// The whole-snapshot mint over a hand-built validated config:
    /// every editable field lands typed (the boot seed the engine is
    /// published with).
    #[test]
    fn settings_snapshot_mints_every_editable_field() {
        let mut c = valid();
        c.preferences.day_start_time = "05:30".into();
        c.reminders.sink = SinkChoice::Desktop;
        c.sync.poll_interval_secs = 11;
        c.sync.backoff_initial_secs = 2;
        c.sync.backoff_max_secs = 40;
        c.ui.due_soon_days = 3;
        c.ui.upcoming_days = 14;
        c.ui.review_window_short_days = 7;
        c.ui.review_window_long_days = 60;
        c.ui.timer_preset_mins = vec![2, 5, 15, 30];
        c.reminders.snooze_postpone_mins = 30;
        c.reminders.snooze_spans_mins = vec![30, 120, 1440];
        c.reminders.alarm_window_snooze_mins = 15;
        c.focus.enabled = true;
        c.focus.work_mins = 50;
        c.focus.break_mins = 10;
        c.focus.long_break_mins = 20;
        c.focus.long_break_every = 3;
        c.focus.chain = true;
        c.focus.notify = true;
        c.validate().expect("validates");
        let snapshot = c.settings_snapshot();
        assert_eq!(
            snapshot.day_start_time,
            chrono::NaiveTime::from_hms_opt(5, 30, 0).unwrap()
        );
        assert_eq!(
            snapshot.reminder_sink,
            taskboard_domain::ReminderSinkChoice::Desktop
        );
        assert_eq!(snapshot.poll_interval_secs.get(), 11);
        assert_eq!(snapshot.backoff_initial_secs.get(), 2);
        assert_eq!(snapshot.backoff_max_secs.get(), 40);
        assert_eq!(snapshot.due_soon_days.get(), 3);
        assert_eq!(snapshot.upcoming_days.get(), 14);
        assert_eq!(snapshot.review_window_short_days.get(), 7);
        assert_eq!(snapshot.review_window_long_days.get(), 60);
        assert_eq!(snapshot.snooze_postpone_mins.get(), 30);
        assert_eq!(snapshot.snooze_spans_mins.get(), &[30, 120, 1440]);
        assert_eq!(snapshot.alarm_window_snooze_mins.get(), 15);
        assert_eq!(snapshot.timer_preset_mins.get(), &[2, 5, 15, 30]);
        assert!(snapshot.focus_enabled);
        assert!(snapshot.focus_chain);
        assert!(snapshot.focus_notify);
        let timing = snapshot.focus.expect("enabled mints");
        assert_eq!(timing.work(), chrono::TimeDelta::minutes(50));
        assert_eq!(timing.long_break_every(), 3);
        assert_eq!(snapshot.live_focus(), Some(timing));
    }

    /// A disabled focus table with valid numbers still mints its
    /// timings (a live re-enable resumes with them); the live view is
    /// `None` while the flag is off.
    #[test]
    fn settings_snapshot_focus_timings_follow_the_disabled_table() {
        let mut c = valid();
        c.focus.enabled = false;
        assert!(c.settings_snapshot().focus.is_some());
        assert_eq!(c.settings_snapshot().live_focus(), None);
    }

    #[test]
    fn unknown_key_in_the_reminders_table_is_a_decode_error() {
        let result: Result<AppConfig, _> =
            Figment::from(Serialized::defaults(AppConfig::default()))
                .merge(Toml::string("[reminders]\ntoken = 'x'"))
                .extract();
        assert!(result.is_err());
    }

    #[test]
    fn validate_rejects_unparseable_day_start_times() {
        for raw in ["25:00", "5:60", "", "5m", "tomorrow", "024:00", "5 m"] {
            let mut c = valid();
            c.preferences.day_start_time = raw.into();
            assert!(
                matches!(
                    c.validate(),
                    Err(ConfigError::InvalidDayStartTime {
                        field: "preferences.day_start_time"
                    })
                ),
                "{raw} must be rejected as InvalidDayStartTime"
            );
        }
    }

    // ---- the [focus] section (issue #496) ----------------------------

    #[test]
    fn focus_section_absent_decodes_disabled_and_serializes_nothing() {
        let config = decode("[app]\nmode = 'daemon'\n").expect("decodes");
        assert!(!config.focus.enabled, "an absent table never spawns");
        assert_eq!(config.focus.work_mins, DEFAULT_FOCUS_WORK_MINS);
        assert_eq!(config.focus.break_mins, DEFAULT_FOCUS_BREAK_MINS);
        assert_eq!(config.focus_config(), None, "disabled mints nothing");
        // The serialization fence: a section-less config renders without
        // any `focus` key (the `web` section's precedent).
        let value = serde_json::to_value(FocusSection::default()).expect("serializes");
        assert_eq!(value, serde_json::json!({}));
    }

    #[test]
    fn focus_section_present_defaults_to_25_and_5() {
        let config = decode("[focus]\n").expect("a bare table decodes");
        assert!(!config.focus.enabled, "presence alone is not the opt-in");
        assert_eq!(config.focus.work_mins, DEFAULT_FOCUS_WORK_MINS);
        assert_eq!(config.focus.break_mins, DEFAULT_FOCUS_BREAK_MINS);
    }

    #[test]
    fn validate_rejects_zero_and_overflow_focus_minutes() {
        let mut c = valid();
        c.focus.enabled = true;
        c.focus.work_mins = 0;
        assert!(matches!(
            c.validate(),
            Err(ConfigError::InvalidFocusTiming {
                field: "focus.work_mins"
            })
        ));
        let mut c = valid();
        c.focus.enabled = true;
        c.focus.break_mins = 0;
        assert!(matches!(
            c.validate(),
            Err(ConfigError::InvalidFocusTiming {
                field: "focus.break_mins"
            })
        ));
        let mut c = valid();
        c.focus.enabled = true;
        c.focus.work_mins = FOCUS_MINS_MAX + 1;
        assert!(matches!(
            c.validate(),
            Err(ConfigError::InvalidFocusTiming {
                field: "focus.work_mins"
            })
        ));
        let mut c = valid();
        c.focus.enabled = true;
        c.focus.break_mins = FOCUS_MINS_MAX + 1;
        assert!(matches!(
            c.validate(),
            Err(ConfigError::InvalidFocusTiming {
                field: "focus.break_mins"
            })
        ));
    }

    #[test]
    fn focus_minutes_boundaries_accepted_and_garbage_rejected_even_when_disabled() {
        let mut c = valid();
        c.focus.enabled = true;
        c.focus.work_mins = FOCUS_MINS_MAX;
        c.focus.break_mins = 1;
        c.validate().expect("the 240/1 boundary validates");

        // Deterministic validation: validate what is written, not what
        // is live — a disabled section still rejects garbage.
        let mut c = valid();
        c.focus.enabled = false;
        c.focus.work_mins = 0;
        assert!(matches!(
            c.validate(),
            Err(ConfigError::InvalidFocusTiming { .. })
        ));
    }

    #[test]
    fn focus_error_kind_is_the_stable_discriminant() {
        assert_eq!(
            ConfigError::InvalidFocusTiming {
                field: "focus.work_mins"
            }
            .kind(),
            "invalid-focus-timing"
        );
    }

    #[test]
    fn serde_round_trip_preserves_focus_defaults() {
        let original = AppConfig::default();
        let round: AppConfig = Figment::from(Serialized::from(&original, "round-trip"))
            .extract()
            .expect("serialize defaults and extract them back");
        assert!(!round.focus.enabled);
        assert_eq!(round.focus.work_mins, DEFAULT_FOCUS_WORK_MINS);
        assert_eq!(round.focus.break_mins, DEFAULT_FOCUS_BREAK_MINS);
    }

    #[test]
    fn files_sync_section_absent_decodes_disabled_and_serializes_nothing() {
        let config = decode("[app]\nmode = 'daemon'\n").expect("decodes");
        assert!(!config.files_sync.enabled, "an absent table never spawns");
        assert_eq!(config.files_sync.poll_secs, None);
        // The serialization fence (the `[focus]` precedent): a
        // section-less config renders without any `files_sync` key.
        let value = serde_json::to_value(FilesSyncSection::default()).expect("serializes");
        assert_eq!(value, serde_json::json!({}));
    }

    /// The anchor resolution rule (round-6 D-6.6): absent = the first
    /// Nextcloud connector (today's behaviour, pinned); set = that
    /// connector by name; no Nextcloud anywhere = `None`.
    #[test]
    fn files_sync_anchor_resolves_by_name_or_falls_back_to_the_first_nextcloud() {
        let two_nc = decode(
            "[[sync.connectors]]\nname = 'work'\nbackend = 'nextcloud'\n\
             server_url = 'https://a.example'\nusername = 'alice'\n\
             [[sync.connectors]]\nname = 'home'\nbackend = 'nextcloud'\n\
             server_url = 'https://b.example'\nusername = 'bob'\n",
        )
        .expect("decodes");
        let resolved = two_nc.resolved_files_sync_anchor().expect("resolves");
        assert_eq!(resolved.name.as_str(), "work", "absent = the first");
        assert_eq!(resolved.username, "alice");

        let mut anchored = two_nc.clone();
        anchored.files_sync.anchor = Some("home".into());
        let resolved = anchored.resolved_files_sync_anchor().expect("resolves");
        assert_eq!(resolved.name.as_str(), "home", "set = that connector");
        assert_eq!(resolved.server_url, "https://b.example");

        let standalone = decode("[sync]\nbackend = 'standalone'\n").expect("decodes");
        assert!(
            standalone.resolved_files_sync_anchor().is_none(),
            "no Nextcloud connector, no anchor"
        );
    }

    /// D2b's widening, pinned as the desired semantics: an anchorless
    /// config whose first entry is standalone still resolves the
    /// later Nextcloud connector — the fallback is first-*Nextcloud*,
    /// not first-entry.
    #[test]
    fn files_sync_anchor_fallback_skips_a_non_nextcloud_first_entry() {
        // Hand-built (validate rejects standalone array entries); the
        // resolution rule itself is total over the decoded shape.
        let mut config = AppConfig::default();
        config.sync.connectors = Some(vec![
            ConnectorCfg {
                name: "local".into(),
                backend: SyncBackend::Standalone,
                server_url: "https://x.example".into(),
                username: "carol".into(),
            },
            ConnectorCfg {
                name: "cloud".into(),
                backend: SyncBackend::Nextcloud,
                server_url: "https://c.example".into(),
                username: "dave".into(),
            },
        ]);
        let resolved = config.resolved_files_sync_anchor().expect("resolves");
        assert_eq!(resolved.name.as_str(), "cloud");
        assert_eq!(resolved.username, "dave");
    }

    /// A set anchor naming nothing is a typed refusal, even while the
    /// mode is off; the blame ladder names the key.
    #[test]
    fn files_sync_anchor_unknown_is_refused_typed_even_while_disabled() {
        let mut config = decode("[files_sync]\nanchor = 'ghost'\n").expect("decodes");
        match config.validate() {
            Err(ConfigError::FilesSyncAnchorUnknown { field, name }) => {
                assert_eq!(field, "files_sync.anchor");
                assert_eq!(name, "ghost");
            }
            other => panic!("expected FilesSyncAnchorUnknown, got {other:?}"),
        }
        config.files_sync.enabled = true;
        match config.validate() {
            Err(ConfigError::FilesSyncAnchorUnknown { .. }) => {}
            other => panic!("enabled must not mask the anchor refusal, got {other:?}"),
        }
        assert_eq!(
            ConfigError::FilesSyncAnchorUnknown {
                field: "files_sync.anchor",
                name: String::new(),
            }
            .kind(),
            "files-sync-anchor-unknown"
        );
    }

    /// A set anchor naming a non-Nextcloud connector is the same
    /// cause class as the enabled refusal — the key discriminates.
    #[test]
    fn files_sync_anchor_on_a_standalone_connector_is_refused_typed() {
        let mut config = AppConfig::default();
        config.sync.connectors = Some(vec![ConnectorCfg {
            name: "local".into(),
            backend: SyncBackend::Standalone,
            server_url: "https://x.example".into(),
            username: "carol".into(),
        }]);
        config.files_sync.anchor = Some("local".into());
        config.storage.db_path = Some(std::path::PathBuf::from("/tmp/t.db"));
        match config.validate() {
            Err(ConfigError::FilesSyncWithoutNextcloud { field }) => {
                assert_eq!(field, "files_sync.anchor");
            }
            other => panic!("expected FilesSyncWithoutNextcloud, got {other:?}"),
        }
    }

    /// The enabled gate now reads the anchor resolution: enabled with
    /// no resolvable anchor is refused; enabled with a named anchor
    /// that resolves — including a *later* Nextcloud connector behind
    /// a standalone first entry (D2b) — is accepted.
    #[test]
    fn files_sync_enabled_requires_a_resolvable_anchor_not_the_default_backend() {
        let mut config = decode("[files_sync]\nenabled = true\n").expect("decodes");
        config.storage.db_path = Some(std::path::PathBuf::from("/tmp/t.db"));
        match config.validate() {
            Err(ConfigError::FilesSyncWithoutNextcloud { field }) => {
                assert_eq!(field, "files_sync.enabled");
            }
            other => panic!("expected FilesSyncWithoutNextcloud, got {other:?}"),
        }

        config.nextcloud.server_url = Some("https://nc.example".into());
        config.nextcloud.username = Some("alice".into());
        config.validate().expect("the legacy world still enables");

        let mut anchored = decode(
            "[[sync.connectors]]\nname = 'cloud'\nbackend = 'nextcloud'\n\
                    server_url = 'https://c.example'\nusername = 'dave'\n\
                    [files_sync]\nenabled = true\nanchor = 'cloud'\n",
        )
        .expect("decodes");
        anchored.storage.db_path = Some(std::path::PathBuf::from("/tmp/t.db"));
        anchored
            .validate()
            .expect("a resolvable named anchor enables");
    }

    /// The absent-anchor contract: existing configs churn nothing —
    /// a section with only `enabled` serializes without an `anchor`
    /// key, and the decoded placeholder serializes to nothing.
    #[test]
    fn files_sync_anchor_absent_serializes_to_nothing() {
        let config = decode("[files_sync]\nenabled = true\n").expect("decodes");
        assert_eq!(config.files_sync.anchor, None);
        let value = serde_json::to_value(config.files_sync.clone()).expect("serializes");
        assert_eq!(value, serde_json::json!({ "enabled": true }));

        let anchored = decode("[files_sync]\nanchor = 'work'\n").expect("decodes");
        assert_eq!(anchored.files_sync.anchor.as_deref(), Some("work"));
    }

    #[test]
    fn files_sync_section_denies_unknown_fields() {
        match decode("[files_sync]\nenabled = true\npoll_secs = 5\nunknown = 1\n") {
            Err(ConfigError::Decode(_)) => {}
            other => panic!("expected a decode rejection, got {other:?}"),
        }
    }

    #[test]
    fn files_sync_poll_secs_zero_is_a_typed_rejection_even_when_disabled() {
        let mut config = decode("[files_sync]\npoll_secs = 0\n").expect("decodes");
        config.storage.db_path = Some(std::path::PathBuf::from("/tmp/t.db"));
        match config.validate() {
            Err(ConfigError::InvalidDuration { field }) => {
                assert_eq!(field, "files_sync.poll_secs");
            }
            other => panic!("expected InvalidDuration, got {other:?}"),
        }
    }

    #[test]
    fn files_sync_enabled_without_nextcloud_is_rejected() {
        let mut config = decode("[files_sync]\nenabled = true\n").expect("decodes");
        config.storage.db_path = Some(std::path::PathBuf::from("/tmp/t.db"));
        // No server_url configured: the default connector resolves
        // standalone, and the enablement has no account to bind.
        match config.validate() {
            Err(ConfigError::FilesSyncWithoutNextcloud { field }) => {
                assert_eq!(field, "files_sync.enabled");
            }
            other => panic!("expected FilesSyncWithoutNextcloud, got {other:?}"),
        }
    }

    /// The cadence travels in the snapshot, not the actor config: the
    /// `[files_sync] poll_secs` override mints as
    /// `files_sync_poll_secs` (the actor's `unwrap_or` rule applies it
    /// over `[sync] poll_interval_secs`); absent means `None` — the
    /// `[sync]` fallback.
    #[test]
    fn files_sync_poll_override_maps_into_the_snapshot() {
        let mut config = decode(
            "[sync]\npoll_interval_secs = 90\nbackoff_initial_secs = 3\nbackoff_max_secs = 60\n\n[nextcloud]\nserver_url = 'https://nc.example'\nusername = 'alice'\n\n[files_sync]\nenabled = true\n",
        )
        .expect("decodes");
        config.storage.db_path = Some(std::path::PathBuf::from("/tmp/t.db"));
        config.validate().expect("valid world");
        // No override: `None` — the snapshot's `unwrap_or` rule falls
        // back to the `[sync]` cadence.
        assert_eq!(config.settings_snapshot().files_sync_poll_secs, None);
        // The override mints typed over the `[sync]` cadence.
        config.files_sync.poll_secs = Some(7);
        assert_eq!(
            config.settings_snapshot().files_sync_poll_secs,
            Some(taskboard_domain::TickSecs::new(7).expect("7 secs"))
        );
        // The actor config carries no cadence fields anymore (the
        // read is authoritative).
        assert_eq!(
            config.settings_snapshot().poll_interval_secs.get(),
            90,
            "the `[sync]` fallback survives in the snapshot"
        );
    }

    #[test]
    fn focus_config_mints_when_enabled_and_none_when_disabled() {
        let mut c = valid();
        assert_eq!(c.focus_config(), None, "disabled mints nothing");
        c.focus.enabled = true;
        let timing = c.focus_config().expect("enabled mints");
        assert_eq!(timing.work(), chrono::TimeDelta::minutes(25));
        assert_eq!(timing.respite(), chrono::TimeDelta::minutes(5));
        c.focus.work_mins = 90;
        c.focus.break_mins = 15;
        let timing = c.focus_config().expect("enabled mints");
        assert_eq!(timing.work(), chrono::TimeDelta::minutes(90));
        assert_eq!(timing.respite(), chrono::TimeDelta::minutes(15));
    }

    #[test]
    fn focus_section_new_knobs_decode_defaults_and_skip_at_default() {
        let config = decode("[focus]\n").expect("a bare table decodes");
        assert!(
            !config.focus.chain,
            "chain defaults off (the fence posture)"
        );
        assert_eq!(config.focus.long_break_mins, DEFAULT_FOCUS_LONG_BREAK_MINS);
        assert_eq!(
            config.focus.long_break_every,
            DEFAULT_FOCUS_LONG_BREAK_EVERY
        );
        assert!(config.focus.notify, "boundary notifications default on");
        // Skip-at-default: the placeholder still serializes to nothing.
        let value = serde_json::to_value(FocusSection::default()).expect("serializes");
        assert_eq!(value, serde_json::json!({}));
    }

    #[test]
    fn validate_rejects_garbage_long_break_minutes_and_every() {
        for (field, every) in [
            ("focus.long_break_mins", 0u64),
            ("focus.long_break_every", 0u64),
        ] {
            let mut c = valid();
            c.focus.enabled = true;
            match field {
                "focus.long_break_mins" => c.focus.long_break_mins = every,
                _ => c.focus.long_break_every = every,
            }
            assert!(matches!(
                c.validate(),
                Err(ConfigError::InvalidFocusTiming { .. })
            ));
        }
        let mut c = valid();
        c.focus.enabled = true;
        c.focus.long_break_mins = FOCUS_MINS_MAX + 1;
        assert!(matches!(
            c.validate(),
            Err(ConfigError::InvalidFocusTiming {
                field: "focus.long_break_mins"
            })
        ));
        let mut c = valid();
        c.focus.enabled = true;
        c.focus.long_break_every = FOCUS_EVERY_MAX + 1;
        assert!(matches!(
            c.validate(),
            Err(ConfigError::InvalidFocusTiming {
                field: "focus.long_break_every"
            })
        ));
        // The boundary: 240 minutes and every = 24 validate; so does
        // the coherent degenerate every = 1.
        let mut c = valid();
        c.focus.enabled = true;
        c.focus.long_break_mins = FOCUS_MINS_MAX;
        c.focus.long_break_every = FOCUS_EVERY_MAX;
        c.validate().expect("the 240/24 boundary validates");
        let mut c = valid();
        c.focus.enabled = true;
        c.focus.long_break_every = 1;
        c.validate().expect("every = 1 is legal");
    }

    #[test]
    fn the_new_focus_kinds_reject_garbage_even_when_disabled() {
        // Deterministic validation: validate what is written, not what
        // is live — garbage is rejected while disabled and while the
        // chain itself is off.
        let mut c = valid();
        c.focus.enabled = false;
        c.focus.chain = false;
        c.focus.long_break_mins = 0;
        assert!(matches!(
            c.validate(),
            Err(ConfigError::InvalidFocusTiming {
                field: "focus.long_break_mins"
            })
        ));
        let mut c = valid();
        c.focus.enabled = false;
        c.focus.chain = false;
        c.focus.long_break_every = FOCUS_EVERY_MAX + 1;
        assert!(matches!(
            c.validate(),
            Err(ConfigError::InvalidFocusTiming {
                field: "focus.long_break_every"
            })
        ));
    }

    #[test]
    fn the_focus_stable_kind_covers_the_new_fields() {
        for field in ["focus.long_break_mins", "focus.long_break_every"] {
            assert_eq!(
                ConfigError::InvalidFocusTiming { field }.kind(),
                "invalid-focus-timing",
                "no new stable kind: the payload distinguishes"
            );
        }
    }

    #[test]
    fn serde_round_trip_preserves_the_focus_knobs() {
        let toml = "[focus]\nenabled = true\nchain = true\nlong_break_mins = 20\nlong_break_every = 6\nnotify = false\n";
        let round: AppConfig = Figment::from(Serialized::defaults(AppConfig::default()))
            .merge(Toml::string(toml))
            .extract()
            .expect("the knob table decodes");
        assert!(round.focus.enabled);
        assert!(round.focus.chain);
        assert_eq!(round.focus.long_break_mins, 20);
        assert_eq!(round.focus.long_break_every, 6);
        assert!(!round.focus.notify);

        // The serializing half: non-default knobs survive, defaults
        // skip (the section's byte-stability fence).
        let serialized = serde_json::to_value(round.focus).expect("serialize");
        assert_eq!(serialized.get("chain"), Some(&serde_json::json!(true)));
        assert_eq!(
            serialized.get("long_break_mins"),
            Some(&serde_json::json!(20))
        );
        assert_eq!(serialized.get("notify"), Some(&serde_json::json!(false)));
        let serialized = serde_json::to_value(FocusSection::default()).expect("serialize defaults");
        assert_eq!(
            serialized.get("notify"),
            None,
            "the default notify skips (default = on)"
        );
    }

    #[test]
    fn focus_config_mints_the_cadence_when_enabled_and_none_when_disabled() {
        let mut c = valid();
        assert_eq!(c.focus_config(), None, "disabled mints nothing");
        c.focus.enabled = true;
        let timing = c.focus_config().expect("enabled mints");
        assert_eq!(timing.long_break(), chrono::TimeDelta::minutes(15));
        assert_eq!(timing.long_break_every(), 4);
        c.focus.long_break_mins = 20;
        c.focus.long_break_every = 6;
        let timing = c.focus_config().expect("enabled mints");
        assert_eq!(timing.long_break(), chrono::TimeDelta::minutes(20));
        assert_eq!(timing.long_break_every(), 6);
    }

    #[test]
    fn valid_day_start_times_decode_and_validate() {
        for raw in ["05:30", "23:59:59", "05:00"] {
            let config: Result<AppConfig, _> =
                Figment::from(Serialized::from(&valid(), "valid-day-start"))
                    .merge(Toml::string(&format!(
                        "[preferences]\nday_start_time = '{raw}'"
                    )))
                    .extract();
            let mut decoded = config.expect("a well-formed [preferences] table decodes");
            decoded.storage.db_path = Some(PathBuf::from("/tmp/taskboard.db"));
            decoded
                .validate()
                .expect("a parseable time-of-day validates");
            assert_eq!(decoded.preferences.day_start_time, raw);
        }
    }

    #[test]
    fn unknown_key_in_the_preferences_table_is_a_decode_error() {
        let result: Result<AppConfig, _> =
            Figment::from(Serialized::defaults(AppConfig::default()))
                .merge(Toml::string("[preferences]\ntoken = 'x'"))
                .extract();
        assert!(result.is_err());
    }

    #[test]
    fn day_start_time_error_kind_is_the_stable_discriminant() {
        assert_eq!(
            ConfigError::InvalidDayStartTime {
                field: "preferences.day_start_time"
            }
            .kind(),
            "invalid-day-start-time"
        );
    }

    #[test]
    fn parse_before_accepts_the_documented_grammar() {
        for (raw, secs) in [
            ("0s", 0),
            ("30s", 30),
            ("5m", 300),
            ("1h30m", 5_400),
            ("2d", 172_800),
            ("1d2h3m4s", 93_784),
            // Fits i64 seconds and a `TimeDelta`, so the grammar accepts
            // it (the arithmetic saturates downstream, at chrono's edges).
            ("999999999d", 86_399_999_913_600),
        ] {
            assert_eq!(
                parse_before(raw).map(|d| d.num_seconds()),
                Some(secs),
                "{raw} must parse"
            );
        }
    }

    #[test]
    fn parse_before_rejects_garbage_and_overflow() {
        for raw in ["", "-5m", "5min", "5 m", "m5", "1.5h", "5mX", "5", "m"] {
            assert!(parse_before(raw).is_none(), "{raw} must be rejected");
        }
        // Genuine i64 overflow across components.
        assert!(parse_before("9223372036854775807d9223372036854775807s").is_none());
    }

    #[test]
    fn kebab_case_enums_decode_from_toml_values() {
        let mode: AppSection = Figment::from(Serialized::defaults(AppSection::default()))
            .merge(Toml::string("mode = 'kiosk'"))
            .extract()
            .expect("kebab-case mode decodes");
        assert_eq!(mode.mode, AppMode::Kiosk);

        let store: NextcloudSection =
            Figment::from(Serialized::defaults(NextcloudSection::default()))
                .merge(Toml::string("credential_store = 'env'"))
                .extract()
                .expect("kebab-case credential store decodes");
        assert_eq!(store.credential_store, CredentialStoreKind::Env);

        let store: NextcloudSection =
            Figment::from(Serialized::defaults(NextcloudSection::default()))
                .merge(Toml::string("credential_store = 'file'"))
                .extract()
                .expect("kebab-case file store decodes");
        assert_eq!(store.credential_store, CredentialStoreKind::File);
    }

    #[test]
    fn xdg_candidate_builds_the_platform_shape() {
        let dir = Path::new("/home/u/.config");
        assert_eq!(
            xdg_candidate(Some(dir)),
            Some(PathBuf::from("/home/u/.config/taskboard/taskboard.toml"))
        );
        assert_eq!(xdg_candidate(None), None);
    }

    #[test]
    fn xdg_if_present_requires_the_file_to_exist() {
        let dir = tempfile::tempdir().expect("tempdir");
        let candidate = dir.path().join("taskboard").join("taskboard.toml");
        assert_eq!(
            xdg_if_present(Some(dir.path())),
            None,
            "absent XDG falls through"
        );
        std::fs::create_dir_all(candidate.parent().expect("parent")).expect("mkdir");
        std::fs::write(
            &candidate, "[sync]
",
        )
        .expect("write");
        assert_eq!(xdg_if_present(Some(dir.path())), Some(candidate));
    }

    #[test]
    fn first_run_write_target_keeps_an_existing_cwd_default() {
        let cwd = tempfile::tempdir().expect("tempdir");
        let xdg = tempfile::tempdir().expect("tempdir");
        let cwd_default = cwd.path().join("taskboard.toml");
        std::fs::write(&cwd_default, "").expect("the existing CWD install");
        assert_eq!(
            first_run_write_target(Some(xdg.path()), &cwd_default),
            cwd_default,
            "an existing CWD config stays the active file (row 4)"
        );
    }

    #[test]
    fn first_run_write_target_writes_the_xdg_candidate_when_nothing_exists() {
        let xdg = tempfile::tempdir().expect("tempdir");
        let cwd = tempfile::tempdir().expect("tempdir");
        let cwd_default = cwd.path().join("taskboard.toml");
        let target = first_run_write_target(Some(xdg.path()), &cwd_default);
        assert_eq!(
            target,
            xdg.path().join("taskboard").join("taskboard.toml"),
            "fresh machine: the XDG candidate (row 5)"
        );
        assert!(
            !target.parent().expect("parent").exists(),
            "the writer creates the directory, none pre-exists"
        );
    }

    #[test]
    fn first_run_write_target_falls_back_to_cwd_without_a_config_dir() {
        let cwd = tempfile::tempdir().expect("tempdir");
        let cwd_default = cwd.path().join("taskboard.toml");
        assert_eq!(
            first_run_write_target(None, &cwd_default),
            cwd_default,
            "no platform config dir: today's CWD fallback (row 6)"
        );
    }

    // ---- the config write contract (issue #386) ----------------------
    // The mode rule lives here, on the shared atomic writer, not on any
    // command: preserve the existing file's mode (operator territory —
    // the kiosk runbook installs 0644 and a root-run `connect` must not
    // tighten it to 0600 root:root); only a *created* file lands 0600
    // (F12-01/ADR 0012), as does the sidecar at every point before the
    // rename finalizes it.

    /// Asserts the mode bits recorded in the metadata view (never the
    /// access-as-another-user view, which root would defeat).
    #[cfg(unix)]
    fn mode_is(path: &Path) -> u32 {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::metadata(path)
            .expect("file exists")
            .permissions()
            .mode()
            & 0o777
    }

    /// Seeds `path` with `contents` at exactly `mode` (the runbook's
    /// `install -m` equivalent).
    #[cfg(unix)]
    fn seed_with_mode(path: &Path, contents: &str, mode: u32) {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::write(path, contents).expect("seed written");
        let mut perms = std::fs::metadata(path).expect("meta").permissions();
        perms.set_mode(mode);
        std::fs::set_permissions(path, perms).expect("mode set");
    }

    #[cfg(unix)]
    #[test]
    fn a_rewrite_preserves_an_existing_configs_mode() {
        let dir = tempfile::tempdir().expect("tempdir");
        let config = dir.path().join("taskboard.toml");
        seed_with_mode(&config, "[app]\nmode = \"desktop\"\n", 0o644);

        write_config_atomic(&config, "[app]\nmode = \"kiosk\"\n").expect("rewrite");

        assert_eq!(mode_is(&config), 0o644, "the operator's mode survives");
    }

    #[cfg(unix)]
    #[test]
    fn a_rewrite_preserves_a_group_readable_mode() {
        let dir = tempfile::tempdir().expect("tempdir");
        let config = dir.path().join("taskboard.toml");
        seed_with_mode(&config, "[sync]\n", 0o640);

        write_config_atomic(&config, "[sync]\n").expect("rewrite");

        assert_eq!(mode_is(&config), 0o640, "no floor, no widening");
    }

    #[cfg(unix)]
    #[test]
    fn a_rewrite_preserves_owner_only() {
        let dir = tempfile::tempdir().expect("tempdir");
        let config = dir.path().join("taskboard.toml");
        seed_with_mode(&config, "[sync]\n", 0o600);

        write_config_atomic(&config, "[sync]\n").expect("rewrite");

        assert_eq!(mode_is(&config), 0o600, "a tightened install stays tight");
    }

    #[cfg(unix)]
    #[test]
    fn a_created_config_is_owner_only() {
        let dir = tempfile::tempdir().expect("tempdir");
        let config = dir.path().join("taskboard.toml");

        write_config_atomic(&config, "[sync]\n").expect("create");

        assert_eq!(mode_is(&config), 0o600, "no prior mode: fail-safe 0600");
    }

    #[cfg(unix)]
    #[test]
    fn the_preserved_mode_is_masked_to_permission_bits() {
        let dir = tempfile::tempdir().expect("tempdir");
        let config = dir.path().join("taskboard.toml");
        seed_with_mode(&config, "[sync]\n", 0o2644);

        write_config_atomic(&config, "[sync]\n").expect("rewrite");

        assert_eq!(
            mode_is(&config),
            0o644,
            "setgid/setuid/sticky never carry onto a config"
        );
    }

    /// Issue #386's second half: a config that exists but cannot be
    /// opened is `UnreadableFile`, never `Decode` — the content was
    /// never seen, so "configuration rejected" would be a lie. Skips
    /// honestly when even 0000 is readable (euid 0, ACL override).
    #[cfg(unix)]
    #[test]
    fn an_unreadable_config_file_is_typed_not_decode() {
        use std::io::Read as _;
        let dir = tempfile::tempdir().expect("tempdir");
        let config = dir.path().join("taskboard.toml");
        seed_with_mode(&config, "[sync]\n", 0o000);
        if std::fs::File::open(&config).is_ok_and(|mut f| f.read(&mut [0u8]).is_ok()) {
            return; // root (or equivalent): the pin is not exercisable here
        }

        let err = AppConfig::extract_raw(Some(&config)).expect_err("unreadable config is an error");

        assert!(
            matches!(err, ConfigError::UnreadableFile { .. }),
            "an unreadable file is its own kind, got {:?}",
            err.kind()
        );
        assert_eq!(err.kind(), "unreadable-file");
    }

    // ---- the [[sync.connectors]] plural world (chunk 5) --------------

    fn two_entry_toml() -> &'static str {
        "[[sync.connectors]]\nname = \"work\"\nbackend = \"nextcloud\"\n\
         server_url = \"https://nc.work.example\"\nusername = \"viktor\"\n\
         [[sync.connectors]]\nname = \"personal\"\nbackend = \"nextcloud\"\n\
         server_url = \"https://nc.home.example\"\nusername = \"vp\"\n"
    }

    /// Decodes a TOML literal through the same provider chain shape as
    /// `extract_raw` (defaults → toml), without touching the filesystem.
    #[allow(clippy::result_large_err)] // mirrors the production decoder
    fn decode(toml: &str) -> Result<AppConfig, ConfigError> {
        Figment::from(Serialized::defaults(AppConfig::default()))
            .merge(Toml::string(toml))
            .extract::<AppConfig>()
            .map_err(ConfigError::Decode)
    }

    #[test]
    fn connector_array_decodes_in_file_order_first_is_default() {
        let config = decode(two_entry_toml()).expect("decodes");
        let entries = config.sync.connectors.as_deref().expect("array present");
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].name, "work");
        assert_eq!(entries[1].name, "personal");
        assert_eq!(config.resolved_default_backend(), SyncBackend::Nextcloud);
        // The whole array config validates (db path is defaulted by the
        // Serialized defaults' absence — fill it explicitly).
        let mut config = config;
        config.storage.db_path = Some(PathBuf::from("/tmp/taskboard.db"));
        config.validate().expect("the array world validates");
    }

    #[test]
    fn unknown_key_in_a_connector_entry_is_a_decode_error() {
        let err = decode(
            "[[sync.connectors]]\nname = \"work\"\nbackend = \"nextcloud\"\n\
             server_url = \"https://nc.work.example\"\nusername = \"v\"\n\
             pol_interval = 5\n",
        )
        .expect_err("typo guard");
        assert!(matches!(err, ConfigError::Decode(_)));
    }

    #[test]
    fn empty_connector_array_alone_is_valid() {
        let config = decode("[sync]\nconnectors = []\n").expect("empty array decodes");
        assert_eq!(
            config.sync.connectors.as_deref(),
            Some(&[][..]),
            "Some(vec![]) — the array door to standalone"
        );
        let mut config = config;
        config.storage.db_path = Some(PathBuf::from("/tmp/taskboard.db"));
        config.validate().expect("zero connectors is a valid world");
    }

    #[test]
    #[allow(clippy::result_large_err)] // the decode closure mirrors production
    fn scalar_backend_with_an_array_is_the_typed_mix_rejection() {
        for backend in ["nextcloud", "standalone"] {
            let toml = format!("[sync]\nbackend = \"{backend}\"\n{}", two_entry_toml());
            assert!(
                matches!(
                    decode(&toml).and_then(|c| {
                        let mut c = c;
                        c.storage.db_path = Some(PathBuf::from("/tmp/t.db"));
                        c.validate()
                    }),
                    Err(ConfigError::ConnectorShapeMixed)
                ),
                "backend {backend} + array must mix-reject"
            );
        }
    }

    #[test]
    fn backend_nextcloud_with_an_empty_array_is_the_mix_rejection() {
        // Design rejection #6 (subsumed by #1's presence scope): the
        // scalar names a connector the empty array does not provide.
        let mut config = valid();
        config.nextcloud = NextcloudSection::default();
        config.sync.backend = Some(SyncBackend::Nextcloud);
        config.sync.connectors = Some(Vec::new());
        assert!(matches!(
            config.validate(),
            Err(ConfigError::ConnectorShapeMixed)
        ));
    }

    #[test]
    fn nextcloud_identity_keys_with_an_array_are_the_table_rejection() {
        for toml in [
            format!(
                "[nextcloud]\nserver_url = \"https://x.example\"\n{}",
                two_entry_toml()
            ),
            format!("[nextcloud]\nusername = \"alice\"\n{}", two_entry_toml()),
        ] {
            let mut config = decode(&toml).expect("decodes");
            config.storage.db_path = Some(PathBuf::from("/tmp/t.db"));
            assert!(matches!(
                config.validate(),
                Err(ConfigError::NextcloudTableWithConnectors)
            ));
        }
    }

    #[test]
    fn nextcloud_credential_store_alone_with_an_array_is_valid() {
        let toml = format!(
            "[nextcloud]\ncredential_store = \"env\"\n{}",
            two_entry_toml()
        );
        let mut config = decode(&toml).expect("decodes");
        config.storage.db_path = Some(PathBuf::from("/tmp/t.db"));
        config
            .validate()
            .expect("store-kind selection is process-global");
    }

    #[test]
    fn duplicate_connector_names_are_rejected_with_the_offender() {
        let toml = "[[sync.connectors]]\nname = \"work\"\nbackend = \"nextcloud\"\n\
             server_url = \"https://nc.work.example\"\nusername = \"v\"\n\
             [[sync.connectors]]\nname = \"work\"\nbackend = \"nextcloud\"\n\
             server_url = \"https://nc.other.example\"\nusername = \"w\"\n";
        let mut config = decode(toml).expect("decodes");
        config.storage.db_path = Some(PathBuf::from("/tmp/t.db"));
        match config.validate() {
            Err(ConfigError::DuplicateConnectorName { name }) => {
                assert_eq!(name, "work", "the payload names the offender");
            }
            other => panic!("expected DuplicateConnectorName, got {other:?}"),
        }
    }

    #[test]
    fn non_kebab_connector_names_are_rejected_with_the_offender() {
        for name in ["Work", "a_b", "-a", "a-", "a--b", "", "a b"] {
            // Hand-built: the predicate is shape-agnostic, and a quoted
            // TOML key round-trips every shape here anyway.
            let mut config = valid();
            config.nextcloud = NextcloudSection::default();
            config.sync.connectors = Some(vec![ConnectorCfg {
                name: name.to_owned(),
                backend: SyncBackend::Nextcloud,
                server_url: "https://nc.work.example".into(),
                username: "v".into(),
            }]);
            match config.validate() {
                Err(ConfigError::InvalidConnectorName { name: offender }) => {
                    assert_eq!(offender, name, "the payload names the offender");
                }
                other => panic!("expected InvalidConnectorName for {name:?}, got {other:?}"),
            }
        }
    }

    #[test]
    fn kebab_predicate_pins_both_lists() {
        for name in ["work", "nc-2", "personal", "a0"] {
            assert!(
                taskboard_domain::ConnectorId::is_kebab_name(name),
                "{name} must pass"
            );
        }
        for name in ["Work", "a_b", "-a", "a-", "a--b", "", "a b", "Ärger"] {
            assert!(
                !taskboard_domain::ConnectorId::is_kebab_name(name),
                "{name} must fail"
            );
        }
    }

    #[test]
    fn invalid_entry_fields_are_typed_with_the_entry_and_field() {
        let entry = |server_url: &str, username: &str, backend: SyncBackend| {
            let mut config = valid();
            config.nextcloud = NextcloudSection::default();
            config.sync.connectors = Some(vec![ConnectorCfg {
                name: "work".into(),
                backend,
                server_url: server_url.into(),
                username: username.into(),
            }]);
            config
        };
        match entry("no-scheme.example", "v", SyncBackend::Nextcloud).validate() {
            Err(ConfigError::InvalidConnectorEntry { name, field }) => {
                assert_eq!((name.as_str(), field), ("work", "server_url"));
            }
            other => panic!("expected InvalidConnectorEntry(server_url), got {other:?}"),
        }
        match entry("https://nc.example", "  ", SyncBackend::Nextcloud).validate() {
            Err(ConfigError::InvalidConnectorEntry { name, field }) => {
                assert_eq!((name.as_str(), field), ("work", "username"));
            }
            other => panic!("expected InvalidConnectorEntry(username), got {other:?}"),
        }
        match entry("https://nc.example", "v", SyncBackend::Standalone).validate() {
            Err(ConfigError::InvalidConnectorEntry { name, field }) => {
                assert_eq!((name.as_str(), field), ("work", "backend"));
            }
            other => panic!("expected InvalidConnectorEntry(backend), got {other:?}"),
        }
    }

    #[test]
    fn shape_rejections_fire_before_the_legacy_url_check() {
        // Array + scalar + garbage legacy URL: the mix is the primary
        // offense, not InvalidServerUrl.
        let mut config = valid();
        config.nextcloud.server_url = Some("garbage".into());
        config.sync.backend = Some(SyncBackend::Nextcloud);
        config.sync.connectors = Some(vec![ConnectorCfg {
            name: "work".into(),
            backend: SyncBackend::Nextcloud,
            server_url: "https://nc.work.example".into(),
            username: "v".into(),
        }]);
        assert!(matches!(
            config.validate(),
            Err(ConfigError::ConnectorShapeMixed)
        ));

        // Array + `[nextcloud]` garbage URL: the table rejection, not
        // InvalidServerUrl.
        let mut config = valid();
        config.nextcloud.server_url = Some("garbage".into());
        config.sync.connectors = Some(vec![ConnectorCfg {
            name: "work".into(),
            backend: SyncBackend::Nextcloud,
            server_url: "https://nc.work.example".into(),
            username: "v".into(),
        }]);
        assert!(matches!(
            config.validate(),
            Err(ConfigError::NextcloudTableWithConnectors)
        ));
    }

    /// Probe case 6's composition: a scalar from a *later provider* over
    /// an array file is the same merge-order shape as the env override
    /// (`TASKBOARD_SYNC__BACKEND` composes identically — env cannot set
    /// the array, probe case 7), and it must decode-then-mix-reject:
    /// the env scripting seam stays loud, not silently ignored.
    #[test]
    fn later_provider_scalar_over_an_array_file_mix_rejects() {
        let toml = format!("[sync]\nbackend = \"standalone\"\n{}", two_entry_toml());
        let config = decode(&toml).expect("figment decodes the mix silently");
        assert!(config.sync.connectors.is_some() && config.sync.backend.is_some());
        let mut config = config;
        config.storage.db_path = Some(PathBuf::from("/tmp/t.db"));
        assert!(matches!(
            config.validate(),
            Err(ConfigError::ConnectorShapeMixed)
        ));
    }

    // ---- the [kiosk] deployment profile (chunk 9) --------------------

    #[test]
    fn kiosk_section_absent_decodes_to_none_and_validates() {
        let config = decode("[app]\nmode = 'kiosk'\n").expect("decodes");
        assert_eq!(config.kiosk.fixed_board, None);
        let mut config = config;
        config.storage.db_path = Some(PathBuf::from("/tmp/t.db"));
        config.validate().expect("the absent section validates");
    }

    #[test]
    fn fixed_board_decodes_from_a_uuid_string() {
        let id = uuid::Uuid::new_v4();
        let toml = format!("[kiosk]\nfixed_board = '{id}'\n");
        let config = decode(&toml).expect("decodes");
        assert_eq!(config.kiosk.fixed_board, Some(id));
        // A pin-less section serializes empty — the skip contract that
        // keeps existing configs' rendered shape unchanged.
        let value = serde_json::to_value(KioskSection::default()).expect("serializes");
        assert_eq!(value, serde_json::json!({}));
    }

    #[test]
    fn malformed_fixed_board_is_a_decode_error() {
        let err = decode("[kiosk]\nfixed_board = 'not-a-uuid'\n")
            .expect_err("a non-UUID pin is structure, not semantics");
        assert!(matches!(err, ConfigError::Decode(_)));
    }

    #[test]
    fn unknown_key_in_the_kiosk_table_is_a_decode_error() {
        let err = decode("[kiosk]\nfixed_baord = 'not-a-uuid'\n")
            .expect_err("the typo guard rejects unknown keys");
        assert!(matches!(err, ConfigError::Decode(_)));
    }

    #[test]
    fn rotation_section_absent_decodes_to_no_rotation() {
        let config = decode("[kiosk]\n").expect("decodes");
        assert_eq!(
            config.kiosk.rotation, None,
            "an absent [kiosk.rotation] table is no rotation"
        );
        let mut config = config;
        config.storage.db_path = Some(PathBuf::from("/tmp/t.db"));
        config.validate().expect("the absent table validates");
        // The absent-table shape serializes unchanged (the deny/
        // skip contract over the whole `[kiosk]` section).
        let value = serde_json::to_value(config.kiosk).expect("serializes");
        assert_eq!(value, serde_json::json!({}));
    }

    #[test]
    fn rotation_section_decodes_modes_and_dwell() {
        let toml = "[kiosk.rotation]\nmodes = ['today', 'board']\ndwell_secs = 30\n";
        let config = decode(toml).expect("decodes");
        let rotation = config.kiosk.rotation.as_ref().expect("table present");
        assert_eq!(
            rotation.modes,
            vec![KioskRotationMode::Today, KioskRotationMode::Board],
            "declared order is preserved, lowercase spellings decode"
        );
        assert_eq!(rotation.dwell_secs, 30);
    }

    #[test]
    fn rotation_missing_modes_is_a_decode_error() {
        let err =
            decode("[kiosk.rotation]\ndwell_secs = 30\n").expect_err("no silent default mode list");
        assert!(matches!(err, ConfigError::Decode(_)));
    }

    #[test]
    fn rotation_missing_dwell_is_a_decode_error() {
        let err = decode("[kiosk.rotation]\nmodes = ['board', 'today']\n")
            .expect_err("no silent default dwell");
        assert!(matches!(err, ConfigError::Decode(_)));
    }

    #[test]
    fn rotation_unknown_key_is_a_decode_error() {
        let err = decode("[kiosk.rotation]\nmodes = ['board', 'today']\ndwell_sec = 30\n")
            .expect_err("the rotation table's typo guard");
        assert!(matches!(err, ConfigError::Decode(_)));
    }

    #[test]
    fn rotation_needs_two_distinct_modes_is_typed() {
        let mut config = valid();
        config.kiosk.rotation = Some(RotationSection {
            modes: vec![KioskRotationMode::Board],
            dwell_secs: 30,
        });
        match config.validate() {
            Err(ConfigError::InvalidKioskConfig { field }) => {
                assert_eq!(field, "kiosk.rotation.modes");
            }
            other => panic!("expected InvalidKioskConfig, got {other:?}"),
        }
        config.kiosk.rotation = Some(RotationSection {
            modes: vec![KioskRotationMode::Board, KioskRotationMode::Board],
            dwell_secs: 30,
        });
        match config.validate() {
            Err(ConfigError::InvalidKioskConfig { field }) => {
                assert_eq!(field, "kiosk.rotation.modes");
            }
            other => panic!("expected InvalidKioskConfig for duplicates, got {other:?}"),
        }
    }

    #[test]
    fn rotation_dwell_below_the_floor_is_typed() {
        let mut config = valid();
        config.kiosk.rotation = Some(RotationSection {
            modes: vec![KioskRotationMode::Board, KioskRotationMode::Today],
            dwell_secs: KIOSK_ROTATION_MIN_DWELL_SECS - 1,
        });
        match config.validate() {
            Err(ConfigError::InvalidKioskConfig { field }) => {
                assert_eq!(field, "kiosk.rotation.dwell_secs");
            }
            other => panic!("expected InvalidKioskConfig, got {other:?}"),
        }
        // The floor itself passes — a floor, never a ceiling.
        config.kiosk.rotation.as_mut().expect("set").dwell_secs = KIOSK_ROTATION_MIN_DWELL_SECS;
        config.validate().expect("the floor value validates");
    }

    #[test]
    fn resolve_fixed_board_refuses_an_unpinned_multi_board_boot() {
        let config = valid();
        let live = [uuid::Uuid::new_v4(), uuid::Uuid::new_v4()];
        match config.resolve_fixed_board(&live) {
            Err(ConfigError::KioskPinRequired { count }) => assert_eq!(count, 2),
            other => panic!("expected KioskPinRequired, got {other:?}"),
        }
    }

    #[test]
    fn resolve_fixed_board_returns_none_without_a_pin() {
        let config = valid();
        assert_eq!(config.resolve_fixed_board(&[]).expect("resolves"), None);
        let live = [uuid::Uuid::new_v4()];
        assert_eq!(config.resolve_fixed_board(&live).expect("resolves"), None);
    }

    #[test]
    fn resolve_fixed_board_resolves_a_live_board() {
        let pin = uuid::Uuid::new_v4();
        let mut config = valid();
        config.kiosk.fixed_board = Some(pin);
        assert_eq!(
            config.resolve_fixed_board(&[pin]).expect("resolves"),
            Some(pin)
        );
    }

    #[test]
    fn resolve_fixed_board_rejects_an_unknown_board_naming_the_pin() {
        let pin = uuid::Uuid::new_v4();
        let mut config = valid();
        config.kiosk.fixed_board = Some(pin);
        for live in [&[][..], &[uuid::Uuid::new_v4()]] {
            match config.resolve_fixed_board(live) {
                Err(ConfigError::UnknownFixedBoard { id }) => assert_eq!(id, pin),
                other => panic!("expected UnknownFixedBoard, got {other:?}"),
            }
        }
    }

    #[test]
    fn the_new_kinds_extend_the_stable_discriminants() {
        for (err, kind) in [
            (
                ConfigError::UnknownFixedBoard {
                    id: uuid::Uuid::nil(),
                },
                "unknown-fixed-board",
            ),
            (ConfigError::ConnectorShapeMixed, "connector-shape-mixed"),
            (
                ConfigError::NextcloudTableWithConnectors,
                "nextcloud-table-with-connectors",
            ),
            (
                ConfigError::DuplicateConnectorName {
                    name: "work".into(),
                },
                "duplicate-connector-name",
            ),
            (
                ConfigError::InvalidConnectorName {
                    name: "work".into(),
                },
                "invalid-connector-name",
            ),
            (
                ConfigError::InvalidConnectorEntry {
                    name: "work".into(),
                    field: "server_url",
                },
                "invalid-connector-entry",
            ),
            (
                ConfigError::InvalidKioskConfig {
                    field: "kiosk.rotation.dwell_secs",
                },
                "kiosk-setting-invalid",
            ),
            (
                ConfigError::KioskPinRequired { count: 2 },
                "kiosk-pin-required",
            ),
            (
                ConfigError::InvalidFocusTiming {
                    field: "focus.work_mins",
                },
                "invalid-focus-timing",
            ),
            (
                ConfigError::InvalidFocusTiming {
                    field: "focus.long_break_every",
                },
                "invalid-focus-timing",
            ),
        ] {
            assert_eq!(err.kind(), kind);
        }
    }

    #[test]
    fn config_error_kinds_are_stable_discriminants() {
        for (err, kind) in [
            (ConfigError::InvalidServerUrl, "invalid-server-url"),
            (ConfigError::EmptyUsername, "empty-username"),
            (
                ConfigError::InvalidDuration {
                    field: "sync.poll_interval_secs",
                },
                "invalid-duration",
            ),
            (ConfigError::EmptyDbPath, "empty-db-path"),
        ] {
            assert_eq!(err.kind(), kind);
        }
        // The provider-backed variants need real errors; assert via a
        // decode failure and an explicit file-not-found.
        let decode = Figment::from(Serialized::defaults(AppConfig::default()))
            .merge(Toml::string("not toml"))
            .extract::<AppConfig>()
            .expect_err("garbage");
        assert_eq!(ConfigError::Decode(decode).kind(), "decode");
        assert_eq!(
            ConfigError::FileNotFound(PathBuf::from("/x")).kind(),
            "file-not-found"
        );
        assert_eq!(
            ConfigError::UnreadableFile {
                path: PathBuf::from("/x"),
                source: std::io::Error::from(std::io::ErrorKind::PermissionDenied),
            }
            .kind(),
            "unreadable-file"
        );
    }

    /// The normative secret-in-TOML case: a `token` key inside a table
    /// cannot even decode (mechanical enforcement, plan C4's unit half).
    #[test]
    fn unknown_key_in_a_table_is_a_decode_error() {
        let result: Result<AppConfig, _> =
            Figment::from(Serialized::defaults(AppConfig::default()))
                .merge(Toml::string("[nextcloud]\ntoken = 'leak'"))
                .extract();
        assert!(result.is_err());
    }

    // ---- the [web] dashboard profile (K11) ---------------------------

    #[test]
    fn web_section_absent_decodes_disabled_and_serializes_nothing() {
        let config = decode("[app]\nmode = 'daemon'\n").expect("decodes");
        assert!(!config.web.enabled, "an absent table never spawns");
        assert_eq!(config.web.bind, DEFAULT_WEB_BIND);
        assert_eq!(config.web.refresh_secs, DEFAULT_WEB_REFRESH_SECS);
        let mut config = config;
        config.storage.db_path = Some(PathBuf::from("/tmp/t.db"));
        config.validate().expect("the absent section validates");
        // The serialization fence: a section-less config renders without
        // any `web` key (the `kiosk.fixed_board` precedent).
        let value = serde_json::to_value(WebSection::default()).expect("serializes");
        assert_eq!(value, serde_json::json!({}));
    }

    #[test]
    fn web_section_present_defaults_to_enabled_loopback_and_30s() {
        let config = decode("[web]\n").expect("a bare table decodes");
        assert!(config.web.enabled, "the table's presence is the opt-in");
        assert_eq!(config.web.bind, DEFAULT_WEB_BIND);
        assert_eq!(config.web.refresh_secs, DEFAULT_WEB_REFRESH_SECS);
        assert_eq!(config.web.token, None);
        let mut config = config;
        config.storage.db_path = Some(PathBuf::from("/tmp/t.db"));
        config.validate().expect("the default table validates");
    }

    #[test]
    fn web_section_decodes_every_field_and_round_trips_the_token() {
        let config = decode(
            "[web]\nenabled = false\nbind = '192.168.1.10:9000'\n\
             refresh_secs = 60\ntoken = 'sekrit'\n",
        )
        .expect("decodes");
        assert!(!config.web.enabled);
        assert_eq!(config.web.bind, "192.168.1.10:9000");
        assert_eq!(config.web.refresh_secs, 60);
        assert_eq!(config.web.token.as_deref(), Some("sekrit"));
    }

    // ---- the [ipc] client-deadline section (ADR 0012, amended) -------

    #[test]
    fn ipc_section_absent_serializes_nothing_and_decodes_default() {
        let config = decode("[app]\nmode = 'daemon'\n").expect("decodes");
        assert!(config.ipc.enabled, "the absent table leaves the socket on");
        assert_eq!(config.ipc.client_read_timeout_secs, None);
        // The serialization fence: a section-less config renders without
        // any `ipc` key (the `web` precedent).
        let value = serde_json::to_value(IpcSection::default()).expect("serializes");
        assert_eq!(value, serde_json::json!({}));
    }

    #[test]
    fn ipc_section_enabled_false_decodes_and_serializes() {
        let config = decode("[ipc]\nenabled = false\n").expect("decodes");
        assert!(!config.ipc.enabled);
        assert!(
            !config.ipc.is_default(),
            "the opt-out is not the placeholder"
        );
        let value = serde_json::to_value(config.ipc).expect("serializes");
        assert_eq!(value, serde_json::json!({"enabled": false}));
    }

    #[test]
    fn ipc_section_enabled_true_round_trips_to_nothing() {
        // An explicit default is indistinguishable from absence — the
        // rewrite law (a section-less config renders unchanged) pinned
        // on its positive side.
        let config = decode("[ipc]\nenabled = true\n").expect("decodes");
        assert!(config.ipc.is_default());
        let value = serde_json::to_value(config.ipc).expect("serializes");
        assert_eq!(value, serde_json::json!({}));
    }

    #[test]
    fn ipc_section_default_is_enabled() {
        // Guards the hand-written `Default` against a future re-derive:
        // a derived default would silently mint `enabled: false` for
        // every absent-table install.
        let default = IpcSection::default();
        assert!(default.enabled);
        assert_eq!(default.client_read_timeout_secs, None);
    }

    #[test]
    fn ipc_section_decodes_snake_case_and_zero() {
        let config = decode("[ipc]\nclient_read_timeout_secs = 45\n").expect("decodes");
        assert_eq!(config.ipc.client_read_timeout_secs, Some(45));
        // `0` is meaningful: the disable value.
        let config = decode("[ipc]\nclient_read_timeout_secs = 0\n").expect("decodes");
        assert_eq!(config.ipc.client_read_timeout_secs, Some(0));
        let value = serde_json::to_value(IpcSection {
            enabled: true,
            client_read_timeout_secs: Some(45),
        })
        .expect("ser");
        assert_eq!(value, serde_json::json!({"client_read_timeout_secs": 45}));
    }

    #[test]
    fn ipc_section_refuses_unknown_keys() {
        assert!(decode("[ipc]\nread-timeout = 5\n").is_err());
    }

    #[test]
    fn web_refresh_secs_below_the_floor_is_typed() {
        for secs in [0, 1, 4] {
            let mut config = valid();
            config.web.enabled = true;
            config.web.refresh_secs = secs;
            assert!(
                matches!(
                    config.validate(),
                    Err(ConfigError::InvalidWebConfig {
                        field: "web.refresh_secs"
                    })
                ),
                "{secs} must be refused, never clamped"
            );
        }
        let mut config = valid();
        config.web.refresh_secs = WEB_REFRESH_MIN_SECS;
        config.validate().expect("the floor itself passes");
    }

    #[test]
    fn web_bind_that_does_not_parse_is_typed() {
        let mut config = valid();
        config.web.bind = "localhost:8787".into();
        assert!(matches!(
            config.validate(),
            Err(ConfigError::InvalidWebConfig { field: "web.bind" })
        ));
    }

    #[test]
    fn web_refusals_validate_even_while_disabled() {
        // Consistent with the sync/reminders seconds fields: a bad
        // value is a bad value regardless of the enable bit.
        let mut config = valid();
        config.web.enabled = false;
        config.web.refresh_secs = 1;
        assert!(matches!(
            config.validate(),
            Err(ConfigError::InvalidWebConfig { .. })
        ));
    }

    #[test]
    fn unknown_key_in_the_web_table_is_a_decode_error() {
        let err = decode("[web]\ntoekn = 'x'\n").expect_err("typo guard");
        assert!(matches!(err, ConfigError::Decode(_)));
    }

    #[test]
    fn the_web_error_kind_extends_the_stable_discriminants() {
        assert_eq!(
            ConfigError::InvalidWebConfig { field: "web.bind" }.kind(),
            "invalid-web-config"
        );
    }

    // ---- [ui.keymap] (D14, T28/T29) ---------------------------------

    /// T28 — the keymap table decodes (defaults, bare-string sugar,
    /// array chords) and old configs without the table stay valid.
    #[test]
    fn keymap_section_decodes_with_defaults_and_sugar() {
        // Old config: no keymap table at all.
        let old: AppConfig = Figment::from(Serialized::defaults(AppConfig::default()))
            .merge(Toml::string("[ui]\nscale = 1.5"))
            .extract()
            .expect("old configs stay valid");
        assert_eq!(old.ui.keymap.preset, KeymapPreset::Standard);
        assert!(old.ui.keymap.overrides.is_empty());

        // Full table: named preset, bare-string sugar, chord array.
        let full: AppConfig = Figment::from(Serialized::defaults(AppConfig::default()))
            .merge(Toml::string(
                "[ui.keymap]\npreset = \"vi\"\n\n[ui.keymap.overrides]\n\"task.complete\" = [\"Ctrl+Space\"]\n\"app.exit\" = \"Ctrl+Q\"",
            ))
            .extract()
            .expect("keymap table decodes");
        assert_eq!(full.ui.keymap.preset, KeymapPreset::Vi);
        assert_eq!(
            full.ui
                .keymap
                .overrides
                .get("task.complete")
                .expect("chord"),
            &OverrideSpec::Sequence(vec!["Ctrl+Space".into()])
        );
        assert_eq!(
            full.ui.keymap.overrides.get("app.exit").expect("sugar"),
            &OverrideSpec::Single("Ctrl+Q".into())
        );
        assert_eq!(
            full.ui
                .keymap
                .overrides
                .get("app.exit")
                .expect("s")
                .to_sequences(),
            vec![vec!["Ctrl+Q".to_owned()]],
            "sugar normalizes to one single-stroke sequence"
        );
    }

    /// T29 — an unknown preset is the config layer's fail-fast
    /// contract: a typed decode error (structure), not a finding
    /// (D13's structure-vs-semantics line).
    #[test]
    fn unknown_preset_is_a_typed_decode_error() {
        let err: figment::Error = Figment::from(Serialized::defaults(AppConfig::default()))
            .merge(Toml::string("[ui.keymap]\npreset = \"bogus\""))
            .extract::<AppConfig>()
            .map(|_| unreachable!("unknown preset rejected"))
            .unwrap_err();
        // Through the load path this collapses into ConfigError::Decode
        // (`extract_raw` maps it); the provider error itself is the
        // structural decode failure.
        assert_eq!(ConfigError::Decode(err).kind(), "decode");
    }

    /// Unknown keys inside the keymap table are decode errors too
    /// (the table keeps the workspace's reject-unknown-keys rule).
    #[test]
    fn unknown_keymap_keys_are_decode_errors() {
        let result: Result<AppConfig, figment::Error> =
            Figment::from(Serialized::defaults(AppConfig::default()))
                .merge(Toml::string("[ui.keymap]\ntokens = 1"))
                .extract();
        assert!(result.is_err(), "unknown keys are decode failures");
    }

    // -------------------------------------------------------------
    // The real-home guard (#1554): the pure core's truth table, over
    // injected sentinel/home/paths — never the process env, never the
    // operator's real home.
    // -------------------------------------------------------------

    /// Armed + a consulted path under home → the typed refusal naming
    /// it; the variant's stable kind joins the discriminant table.
    #[test]
    fn sandbox_guard_refuses_a_path_under_home() {
        let home = Path::new("/home/operator");
        let err = sandbox_real_home_refusal(
            true,
            Some(home),
            [PathBuf::from("/var/tmp/sandbox/taskboard.toml")],
        );
        assert!(err.is_none(), "path outside home is not refused");
        let err = sandbox_real_home_refusal(
            true,
            Some(home),
            [
                PathBuf::from("/var/tmp/sandbox/taskboard.toml"),
                PathBuf::from("/home/operator/.local/share/taskboard/taskboard.db"),
            ],
        );
        assert!(
            matches!(err, Some(ConfigError::SandboxedRealHomePath { ref path }) if path == Path::new("/home/operator/.local/share/taskboard/taskboard.db")),
            "the first consulted path under home is refused, named in the payload"
        );
        let err = err.expect("refusal present");
        assert_eq!(err.kind(), "sandboxed-real-home-path");
    }

    /// The XDG config candidate under the real home (the bare
    /// fall-through case from the 2026-11-27 occurrence) is refused.
    #[test]
    fn sandbox_guard_refuses_the_xdg_candidate_under_home() {
        let home = Path::new("/home/operator");
        let err = sandbox_real_home_refusal(
            true,
            Some(home),
            [PathBuf::from(
                "/home/operator/.config/taskboard/taskboard.toml",
            )],
        );
        assert!(matches!(
            err,
            Some(ConfigError::SandboxedRealHomePath { .. })
        ));
    }

    /// Unarmed (no sentinel) the guard is inert — production
    /// semantics unchanged however the paths resolve.
    #[test]
    fn sandbox_guard_is_inert_without_the_sentinel() {
        let home = Path::new("/home/operator");
        let err = sandbox_real_home_refusal(
            false,
            Some(home),
            [PathBuf::from(
                "/home/operator/.config/taskboard/taskboard.toml",
            )],
        );
        assert!(err.is_none(), "unarmed guard refuses nothing");
    }

    /// No home on the platform (documented `dirs` contract) and the
    /// guard is inert even when armed.
    #[test]
    fn sandbox_guard_is_inert_without_a_home() {
        let err =
            sandbox_real_home_refusal(true, None, [PathBuf::from("/home/operator/taskboard.toml")]);
        assert!(err.is_none());
    }

    /// `starts_with` is component-wise: a sibling whose name extends
    /// the home's leaf is NOT under home (documented leniency — the
    /// guard over-refuses, never under-refuses, on literal prefixes).
    #[test]
    fn sandbox_guard_prefix_match_is_component_wise() {
        let home = Path::new("/home/operator");
        let err = sandbox_real_home_refusal(
            true,
            Some(home),
            [PathBuf::from("/home/operator-evil/taskboard.db")],
        );
        assert!(err.is_none(), "a name-prefix sibling is not under home");
    }

    /// The pdf-export defaults' guard (#1560) truth table, over
    /// injected sentinel/home/dir triples: refusal names the resolved
    /// dir under home; a `/var/tmp` dir and an unarmed sentinel pass
    /// through.
    #[test]
    fn sandboxed_default_refusal_truth_table() {
        let home = Path::new("/home/operator");
        // Armed + the resolved default under home → refused, the
        // resolved path carried in the payload.
        let refused = sandboxed_default_refusal_core(
            true,
            Some(home),
            &Path::new("/home/operator").join("Documents/taskboard"),
        );
        assert_eq!(
            refused.as_deref(),
            Some(Path::new("/home/operator/Documents/taskboard")),
            "the resolved default under home is refused, named in the payload"
        );
        // Armed + an in-sandbox default → pass-through.
        assert_eq!(
            sandboxed_default_refusal_core(true, Some(home), Path::new("/var/tmp/sandbox/export"),),
            None,
            "an in-sandbox default is not refused"
        );
        // Unarmed → inert, however the path resolves.
        assert_eq!(
            sandboxed_default_refusal_core(
                false,
                Some(home),
                &Path::new("/home/operator").join("Documents/taskboard"),
            ),
            None,
            "an unarmed sentinel refuses nothing"
        );
        // No home on the platform → inert even when armed.
        assert_eq!(
            sandboxed_default_refusal_core(
                true,
                None,
                &Path::new("/home/operator").join("Documents/taskboard"),
            ),
            None,
            "no platform home, no refusal"
        );
    }

    /// A `..` segment cannot launder a home path past the prefix
    /// match: `/var/tmp/../home/operator/x` normalizes to
    /// `/home/operator/x` and is refused.
    #[test]
    fn sandbox_guard_resolves_dot_dot_segments_lexically() {
        let home = Path::new("/home/operator");
        let err = sandbox_real_home_refusal(
            true,
            Some(home),
            [PathBuf::from("/srv/../home/operator/taskboard.db")],
        );
        assert!(matches!(
            err,
            Some(ConfigError::SandboxedRealHomePath { .. })
        ));
    }

    /// Symmetrically, a `..` escape out of home is NOT refused (the
    /// normalization also corrects the over-refusal a raw prefix
    /// match would produce).
    #[test]
    fn sandbox_guard_does_not_refuse_a_dot_dot_escape_out_of_home() {
        let home = Path::new("/home/operator");
        let err = sandbox_real_home_refusal(
            true,
            Some(home),
            [PathBuf::from("/home/operator/../var/tmp/taskboard.db")],
        );
        assert!(err.is_none());
    }
}
