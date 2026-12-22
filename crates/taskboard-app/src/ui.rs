// SPDX-License-Identifier: AGPL-3.0-only
//! The UI lifecycle and adaptation layer (GUI Phase 7, chunk 1).
//!
//! `taskboard-app` owns every IO seam and hands the presentation crate
//! typed values and channel halves (design §1.2): this module adapts the
//! booted core ([`crate::bootstrap::App`]) onto the UI's hand-over set.
//! Chunk 1 carries the *UI-command forwarder* — the actor that drains
//! the UI's command channel into the state engine; the desktop entry
//! lifecycle lands in this module too.

use std::time::Duration;

use tokio::sync::mpsc;
use tokio::task::JoinHandle;

use taskboard_domain::StateCommand;
use taskboard_state::EngineHandle;

/// The engine-side sink the forwarder adapts onto. A trait so the
/// forwarder is hermetically testable without a state engine.
pub trait CommandSink: Send + 'static {
    /// Hands one command to the engine (fire-and-forget; drop logging
    /// on a full or closed inbox is the sink's own behaviour).
    fn dispatch(&self, command: StateCommand);
}

impl CommandSink for EngineHandle {
    fn dispatch(&self, command: StateCommand) {
        // EngineHandle::dispatch's own try_send drop logging (full or
        // closed inbox) is the state crate's tested behaviour, not
        // re-tested here (one behaviour, one test, lowest layer).
        EngineHandle::dispatch(self, command);
    }
}

/// Capacity of the UI → app command channel. The engine inbox is 256
/// deep; UI emission is human-input-scale, so 64 queued intents are
/// already an unresponsive-UI pathology rather than a throughput need.
pub(crate) const UI_COMMAND_CAPACITY: usize = 64;

/// The UI → app command channel at its house capacity — one
/// construction site for both UI lifecycles (desktop and kiosk
/// appliance).
#[must_use]
pub fn ui_command_channel() -> (mpsc::Sender<StateCommand>, mpsc::Receiver<StateCommand>) {
    mpsc::channel(UI_COMMAND_CAPACITY)
}

/// The Q15 startup-warning surfacing: typed keymap findings logged
/// with structured fields — the keymap still applied (drops fall back
/// to preset bindings). Part of the UI hand-over contract, shared by
/// the desktop and kiosk-appliance lifecycles.
pub fn surface_keymap_findings(findings: &[taskboard_ui_slint::keymap::Finding]) {
    for finding in findings {
        tracing::warn!(
            kind = ?finding.kind,
            action = ?finding.action,
            context = %finding.context,
            stroke = %finding.stroke,
            "keymap override finding (preset binding wins)"
        );
    }
}

/// Spawns the UI-command forwarder: drains `commands` into `sink` in
/// arrival order until the channel closes (the UI side dropped — the
/// forwarder's own exit, logged). The caller owns the handle's
/// retirement (await the clean exit, or abort once the UI session is
/// over).
pub fn spawn_ui_command_forwarder<T: CommandSink>(
    mut commands: mpsc::Receiver<StateCommand>,
    sink: T,
) -> JoinHandle<()> {
    tokio::spawn(async move {
        while let Some(command) = commands.recv().await {
            sink.dispatch(command);
        }
        tracing::info!("ui command channel closed; forwarder exiting");
    })
}

/// Where a bare `taskboard` invocation routes under a loaded config
/// (chunk decision D4): `Desktop` boots the GUI *regardless of TTY* —
/// `AppMode` is frontend selection (ADR 0008), and a terminal launch
/// (`taskboard` from a shell) is the normal way to start a desktop app.
/// The REPL stays the TTY front-end of `Daemon` mode (ADR 0011); an
/// explicit `daemon` subcommand bypasses this routing entirely.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BareRoute {
    /// Boot the core and run the desktop UI lifecycle.
    DesktopUi,
    /// TTY + daemon mode: the REPL session (ADR 0011).
    Repl,
    /// Non-TTY daemon mode with no display either (systemd, ssh, cron
    /// — or the TTY-less REPL refusal, resolved by `repl::entry_point`):
    /// the daemon lifecycle.
    DaemonLifecycle,
    /// `mode = "kiosk"`: the appliance lifecycle (ADR 0016) — the daemon
    /// core plus the display-gated on-seat window. TTY-independent: a
    /// seat has no operator TTY (`ssh -t` booting the appliance is
    /// acceptable); the headless fallback is decided inside the
    /// lifecycle, not by this routing.
    KioskAppliance,
}

/// The kiosk appliance's start decision (Q3): whether a display
/// context gates the window mount. Decided *before* any
/// slint-touching call — without a display, slint 1.18.1 panics
/// during backend init (exit 101) instead of surfacing the typed
/// mount error, so the appliance falls back to the headless daemon
/// lifecycle, loudly.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KioskStart {
    /// A display context exists: mount the fullscreen appliance
    /// window over the booted core.
    Appliance,
    /// No display: keep serving headless (the loud fallback —
    /// `tracing::error!` then the shared daemon tail).
    Headless,
}

/// Pure decision over the display facts ([`display_env_available`]
/// is the untested env glue, per the main-glue convention).
#[must_use]
pub fn kiosk_start(display: bool) -> KioskStart {
    if display {
        KioskStart::Appliance
    } else {
        KioskStart::Headless
    }
}

/// Whether a graphical session context exists, from the two session
/// environment variables. A variable that is set but *empty* is a
/// broken-session artifact and counts as absent. Pure so the #236
/// detection rule is testable without a display (and so the kiosk
/// wave's display gate can consume the same fn).
#[must_use]
pub fn display_available(wayland: Option<&str>, x11: Option<&str>) -> bool {
    wayland.is_some_and(|v| !v.is_empty()) || x11.is_some_and(|v| !v.is_empty())
}

/// Trivial env glue over [`display_available`]: reads
/// `WAYLAND_DISPLAY`/`DISPLAY`. Untested per the main-glue convention.
/// Pub because the binary's bare-invocation wiring is the caller.
#[must_use]
pub fn display_env_available() -> bool {
    display_available(
        std::env::var_os("WAYLAND_DISPLAY")
            .as_deref()
            .and_then(|v| v.to_str()),
        std::env::var_os("DISPLAY")
            .as_deref()
            .and_then(|v| v.to_str()),
    )
}

/// The pure D4 mode→route mapping, extracted so the behaviour change
/// (bare+TTY `desktop` now GUIs instead of opening a REPL) is
/// unit-testable without a display.
///
/// Daemon mode without a TTY splits by display presence (#236): a
/// file-manager launch inherits the graphical session's display
/// variables and boots the desktop UI instead of silently starting a
/// headless daemon; ssh/systemd/cron (no TTY, no display) keep the
/// daemon lifecycle, and the explicit `daemon` subcommand stays the
/// documented headless entry for sessions that do import a display.
#[must_use]
pub fn bare_invocation_route(mode: crate::config::AppMode, tty: bool, display: bool) -> BareRoute {
    match mode {
        crate::config::AppMode::Desktop => BareRoute::DesktopUi,
        crate::config::AppMode::Daemon if tty => BareRoute::Repl,
        crate::config::AppMode::Daemon if display => BareRoute::DesktopUi,
        crate::config::AppMode::Kiosk => BareRoute::KioskAppliance,
        crate::config::AppMode::Daemon => BareRoute::DaemonLifecycle,
    }
}

/// The frontend actually running this session (ruling 36a, #1703):
/// the delivery matrices (toast sink, chime gate, focus boundary)
/// consult this, not the config's `[app] mode` deployment fact — a
/// visible desktop GUI is audio-capable regardless of `[app] mode`
/// (the #236 trap); kiosk and headless lifecycles keep the
/// muted-environment contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrontendPosture {
    /// A visible desktop GUI session (`taskboard` bare with a display,
    /// or `taskboard gui`).
    DesktopUi,
    /// The kiosk appliance (ADR 0016) — the muted-environment contract.
    Kiosk,
    /// A headless lifecycle (REPL, daemon tail, one-shot command lanes)
    /// — the muted-environment contract.
    Headless,
}

/// The pure `BareRoute` → posture mapping (the routing table's other
/// face; `Repl`/`DaemonLifecycle` are the headless family).
#[must_use]
pub fn frontend_posture(route: BareRoute) -> FrontendPosture {
    match route {
        BareRoute::DesktopUi => FrontendPosture::DesktopUi,
        BareRoute::Repl | BareRoute::DaemonLifecycle => FrontendPosture::Headless,
        BareRoute::KioskAppliance => FrontendPosture::Kiosk,
    }
}

/// The posture's effective `[app] mode` for the D-R13 sink matrix:
/// `DesktopUi ⇒ Desktop`, `Kiosk ⇒ Kiosk`, `Headless ⇒ Daemon` (total
/// over the routing table — a desktop config can never route headless,
/// a daemon config never routes `DesktopUi` without the #236 display
/// rule).
#[must_use]
pub fn effective_mode(posture: FrontendPosture) -> crate::config::AppMode {
    match posture {
        FrontendPosture::DesktopUi => crate::config::AppMode::Desktop,
        FrontendPosture::Kiosk => crate::config::AppMode::Kiosk,
        FrontendPosture::Headless => crate::config::AppMode::Daemon,
    }
}

/// Resolves the `[ui]` table into the UI crate's typed hand-over
/// (D14): the validated effective keymap plus the Q15 startup-warning
/// summary. Pure — the figment layer stops at raw strings; the
/// keymap layer owns value validation. Findings are *returned* (the
/// caller surfaces them via `tracing`); nothing here can fail —
/// a hostile keymap never blocks UI start (Q15).
///
/// # Panics
///
/// Never on a validated config: `ui.scale` is minted via
/// `UiScale::new` and `AppConfig::validate` has already range-checked
/// it. Calling on an unvalidated `[ui]` table panics — same rule as
/// `AppConfig::server_url`/`username`.
#[must_use]
/// The export dialog's hand-over defaults (the J2 export plan
/// D-2/D-3): the compile-time feature fact as a runtime flag, the
/// export family's resolved home (the pdf leg's default resolution —
/// `[export] pdf_dir`, else `~/Documents/taskboard`, else the
/// platform data dir), and the `[export] open_after_export`
/// posture.
pub fn resolve_ui_settings(
    ui: &crate::config::UiSection,
    boot_offset: chrono::FixedOffset,
) -> (
    taskboard_ui_slint::UiSettings,
    Vec<taskboard_ui_slint::keymap::Finding>,
) {
    let raw = taskboard_ui_slint::keymap::RawKeymap {
        preset: match ui.keymap.preset {
            crate::config::KeymapPreset::Standard => taskboard_ui_slint::keymap::Preset::Standard,
            crate::config::KeymapPreset::Emacs => taskboard_ui_slint::keymap::Preset::Emacs,
            crate::config::KeymapPreset::Vi => taskboard_ui_slint::keymap::Preset::Vi,
        },
        overrides: ui
            .keymap
            .overrides
            .iter()
            .map(|(id, spec)| (id.clone(), spec.to_sequences()))
            .collect(),
    };
    let built = taskboard_ui_slint::keymap::build(&raw);
    let settings = taskboard_ui_slint::UiSettings {
        scale: taskboard_ui_slint::UiScale::new(ui.scale)
            .expect("ui.scale validated by AppConfig::validate — call only on a validated config"),
        // The `[ui] theme` choice (#1437 D5): validated by
        // `AppConfig::validate` — the mint's expect-shape matches the
        // scale hand-over's (call only on a validated config).
        theme: taskboard_ui_slint::palette::ThemeName::new(&ui.theme)
            .expect("ui.theme validated by AppConfig::validate — call only on a validated config"),
        startup: taskboard_ui_slint::adapter::StartupWarnings {
            keymap_findings: built.findings.len().try_into().unwrap_or(u32::MAX),
        },
        keymap: built.keymap,
        // Production always reads the real wall clock; the freeze seam
        // is the golden journeys' alone (UiSettings::clock doc).
        clock: None,
        kiosk: false, // the desktop hand-over; the kiosk appliance (K3) sets this
        // The desktop hand-over never rotates (K13): only the kiosk
        // appliance maps the validated `[kiosk.rotation]` table.
        kiosk_rotation: None,
        // The device-local widths (round-1 D16): copied verbatim —
        // uuid-keyed both sides, the mount converts to domain newtypes.
        stack_widths: ui.stack_widths.clone(),
        connectors: Vec::new(), // filled by the lifecycle (spawn sites) from the full config
        boards: Vec::new(),     // filled by the lifecycle from the engine state (r2 D32)
        // The export dialog's defaults: filled by the lifecycle (the
        // spawn sites) from the full config (the general snapshot's
        // seed-then-overwrite shape).
        export: taskboard_ui_slint::requests::ExportDialogDefaults::default(),
        keymap_preset: match ui.keymap.preset {
            crate::config::KeymapPreset::Standard => taskboard_ui_slint::keymap::Preset::Standard,
            crate::config::KeymapPreset::Emacs => taskboard_ui_slint::keymap::Preset::Emacs,
            crate::config::KeymapPreset::Vi => taskboard_ui_slint::keymap::Preset::Vi,
        },
        // The device's fixed offset (chunk 10 D4's pair, halved by
        // round-5 chunk 5): the day-start time, the due-soon horizon,
        // the reminder defaults, and the focus timings now ride the
        // engine's published settings — the adapter re-derives them
        // per refresh, nothing is resolved here.
        boot_offset,
        // The general snapshot: filled by the lifecycle from the full
        // config (the connectors/boards precedent).
        general: taskboard_ui_slint::requests::SettingsSnapshot::default(),
        // The window-geometry restore value (#412): the raw table
        // mints here (the fallible `WindowGeometry::new`) — a refused
        // value hands `None` through and never blocks UI start (the
        // lenient-read contract; the `UiScale` expect-shape is
        // deliberately NOT copied — geometry's mint is fallible by
        // design).
        window_geometry: ui.window_geometry.and_then(|raw| {
            taskboard_ui_slint::geometry::WindowGeometry::new(raw.x, raw.y, raw.width, raw.height)
        }),
        // The alarm window's placement restore (#1321): the raw
        // table's two-f64 cells mint here (the geometry hand-over's
        // twin) — the `as f32` narrowing documented at the closure
        // below feeds the UI crate's `AlarmPlacement::try_new`, whose
        // non-finite/`MAX_SPAN` refusals own the honesty (a value
        // beyond any real desktop span is a corrupt table, not a
        // position); a refused value hands `None` (the
        // compositor-default placement) and never blocks UI start.
        alarm_window_placement: ui.alarm_window_placement.and_then(|raw| {
            // The f64→f32 narrowing (the cells' display type vs the
            // sink's f32): `as` loses only impossible precision — the
            // honest refusals run after it (a non-finite f64 and any
            // magnitude past f32's finite range narrow to a
            // non-finite f32, which the mint refuses; the mint's own
            // `MAX_SPAN` ceiling refuses the rest).
            #[allow(clippy::cast_possible_truncation)] // documented above
            let narrow = |v: f64| v as f32;
            taskboard_ui_slint::alarms::AlarmPlacement::try_new(narrow(raw.x), narrow(raw.y))
        }),
    };
    (settings, built.findings)
}

/// The today window's derivation pair (chunk 10 D4): the parsed
/// `[preferences] day_start_time` (config validation owns the refusal)
/// plus the device's fixed UTC offset at derivation time — the
/// `day_window` consumers contract verbatim.
/// The export dialog's hand-over defaults (the J2 export plan
/// D-2/D-3): the compile-time feature fact as a runtime flag, the
/// export family's resolved home (the pdf leg's default resolution —
/// `[export] pdf_dir`, else `~/Documents/taskboard`, else the
/// platform data dir), and the `[export] open_after_export`
/// posture.
#[must_use]
pub fn resolve_export_defaults(
    config: &crate::config::AppConfig,
) -> taskboard_ui_slint::requests::ExportDialogDefaults {
    let dir = crate::export_paths::default_pdf_dir(
        config
            .export
            .pdf_dir
            .as_deref()
            .map(crate::export_paths::expand_tilde)
            .as_deref(),
        crate::platform_dirs::data_dir().as_deref(),
    );
    // The #1560 guard: the GUI never writes at this seam, so the
    // honest refusal form is suppression — a refused default degrades
    // to "no default" (the empty dir string; the dialog demands an
    // explicit destination) instead of naming the real home. The
    // REPL-history degradation is the precedent.
    let dir = if crate::config::sandboxed_default_refusal(&dir).is_some() {
        std::path::PathBuf::new()
    } else {
        dir
    };
    taskboard_ui_slint::requests::ExportDialogDefaults {
        pdf_available: cfg!(feature = "pdf-export"),
        pdf_dir: dir.display().to_string(),
        export_dir: dir.display().to_string(),
        open_after: config.export.open_after_export,
    }
}

#[must_use]
pub fn resolve_day_start(
    config: &crate::config::AppConfig,
) -> (chrono::NaiveTime, chrono::FixedOffset) {
    let day_start_time = config
        .preferences
        .day_start_time
        .parse::<chrono::NaiveTime>()
        .unwrap_or_default();
    let offset = *chrono::Local::now().offset();
    (day_start_time, offset)
}

/// The settings editor's general snapshot for the UI hand-over: the
/// ONE constructor both UI lifecycles call (the desktop `run_desktop`
/// and the kiosk appliance — the `resolve_ui_settings` precedent),
/// plus the env-locked presence set sampled once here (plan D1: env
/// vars are boot state, sampled once here; write replies never
/// re-derive it). The set is the env layer's own keys (#2147) —
/// presence never reads the file, so there is no read that could
/// degrade; the snapshot stays a display surface, never a boot gate.
///
/// `published` is the engine's live settings snapshot: the hand-over
/// echo follows the one-source-of-truth contract (the write replies'
/// echo law) — with the #701 merge, the engine's snapshot is the
/// merged one, so the first paint shows the effective values.
/// `roaming` is the published roaming home (the divergence map's
/// fleet-value source — minted from the same state load the echo
/// reads, never a second read).
#[must_use]
pub fn resolve_settings_snapshot(
    config: &crate::config::AppConfig,
    published: &taskboard_domain::SettingsSnapshot,
    roaming: &taskboard_domain::RoamingSettings,
) -> taskboard_ui_slint::requests::SettingsSnapshot {
    let mut snapshot = settings_snapshot_from_domain(config, published, roaming);
    snapshot.env_overridden = crate::config::AppConfig::env_overridden_keys();
    snapshot
}

/// The snapshot body over one decoded config: typed editable values,
/// the read-only deployment facts, and the per-field apply semantics
/// (plan D12 — the apply authority is the app). The env-override set
/// stays empty — the hand-over wrapper fills it, and write replies
/// carry it empty by contract (the UI retains its hand-over set).
#[must_use]
pub fn settings_snapshot_from_config(
    config: &crate::config::AppConfig,
) -> taskboard_ui_slint::requests::SettingsSnapshot {
    use taskboard_ui_slint::requests::{ReminderSink, SettingsSnapshot};

    let day_start_time = config
        .preferences
        .day_start_time
        .parse::<chrono::NaiveTime>()
        .unwrap_or_default();
    SettingsSnapshot {
        day_start_time,
        reminders_enabled: config.reminders.enabled,
        reminder_tick_secs: config.reminders.tick_secs,
        reminder_before: config.reminders.default_before.clone(),
        reminder_sink: match config.reminders.sink {
            crate::config::SinkChoice::Auto => ReminderSink::Auto,
            crate::config::SinkChoice::Log => ReminderSink::Log,
            crate::config::SinkChoice::Desktop => ReminderSink::Desktop,
        },
        poll_interval_secs: config.sync.poll_interval_secs,
        backoff_initial_secs: config.sync.backoff_initial_secs,
        backoff_max_secs: config.sync.backoff_max_secs,
        due_soon_days: config.ui.due_soon_days,
        upcoming_days: config.ui.upcoming_days,
        review_window_short_days: config.ui.review_window_short_days,
        review_window_long_days: config.ui.review_window_long_days,
        snooze_postpone_mins: config.reminders.snooze_postpone_mins,
        snooze_spans_mins: config.reminders.snooze_spans_mins.clone(),
        alarm_window_snooze_mins: config.reminders.alarm_window_snooze_mins,
        timer_preset_mins: config.ui.timer_preset_mins.clone(),
        focus_enabled: config.focus.enabled,
        focus_work_mins: config.focus.work_mins,
        focus_break_mins: config.focus.break_mins,
        focus_chain: config.focus.chain,
        focus_long_break_mins: config.focus.long_break_mins,
        focus_long_break_every: config.focus.long_break_every,
        focus_notify: config.focus.notify,
        files_sync_enabled: config.files_sync.enabled,
        files_sync_anchor: resolved_files_sync_anchor_name(config),
        files_sync_poll_secs: config.files_sync.poll_secs,
        env_overridden: std::collections::BTreeSet::new(),
        facts: settings_facts(config),
        applies: settings_applies(),
        // The engine-less boot mint: no published postures exist (the
        // merge runs with the engine in the loop) — the empty map, the
        // quiet class everywhere.
        roaming: std::collections::BTreeMap::new(),
    }
}

/// The snapshot's anchor field: the effective (resolved) anchor's
/// connector name (round-6 D-6.6) — one shared fill for both minting
/// sites.
fn resolved_files_sync_anchor_name(config: &crate::config::AppConfig) -> Option<String> {
    config
        .resolved_files_sync_anchor()
        .map(|spec| spec.name.to_string())
}

/// The dotted config keys each roam-set name covers — the merge
/// vocabulary's one bridge between the wire's stable names
/// ([`taskboard_domain::ROAMING_SETTING_NAMES`]) and the config
/// layer's dotted keys. `focus_timing` is the one many-to-one arm: the
/// four `[focus]` minute fields mint one roam value (the same
/// flag-blind mint the snapshot uses).
pub(crate) fn roam_dotted_keys(roam_key: &str) -> &'static [&'static str] {
    match roam_key {
        "day_start_time" => &["preferences.day_start_time"],
        "reminders_enabled" => &["reminders.enabled"],
        "reminder_before" => &["reminders.default_before"],
        "due_soon_days" => &["ui.due_soon_days"],
        "upcoming_days" => &["ui.upcoming_days"],
        "review_window_short_days" => &["ui.review_window_short_days"],
        "review_window_long_days" => &["ui.review_window_long_days"],
        "snooze_postpone_mins" => &["reminders.snooze_postpone_mins"],
        "snooze_spans_mins" => &["reminders.snooze_spans_mins"],
        "alarm_window_snooze_mins" => &["reminders.alarm_window_snooze_mins"],
        "timer_preset_mins" => &["ui.timer_preset_mins"],
        "focus_enabled" => &["focus.enabled"],
        "focus_timing" => &[
            "focus.work_mins",
            "focus.break_mins",
            "focus.long_break_mins",
            "focus.long_break_every",
        ],
        "focus_chain" => &["focus.chain"],
        "focus_notify" => &["focus.notify"],
        _ => &[],
    }
}

/// The roam-set name a dotted config key belongs to, if any — the
/// inverse walk of [`roam_dotted_keys`].
pub(crate) fn roam_key_of_dotted(dotted: &str) -> Option<&'static str> {
    taskboard_domain::ROAMING_SETTING_NAMES
        .iter()
        .find(|name| roam_dotted_keys(name).contains(&dotted))
        .copied()
}

/// Mints one roam-set value from a decoded config's fields — the one
/// mint between the config layer and the wire vocabulary (the
/// `default_before` sign flip and the `day_start_time` parse ride the
/// snapshot mint's conventions verbatim). `None` — the value failed
/// its own mint (documented leniency, the fold never invents: an
/// unmintable value reads as not-explicit and the key keeps its
/// default).
#[must_use]
pub(crate) fn mint_roam_value(
    config: &crate::config::AppConfig,
    roam_key: &str,
) -> Option<taskboard_domain::RoamingSettingValue> {
    use taskboard_domain::RoamingSettingValue;
    match roam_key {
        "day_start_time" => Some(RoamingSettingValue::DayStartTime(
            config
                .preferences
                .day_start_time
                .parse::<chrono::NaiveTime>()
                .ok()?,
        )),
        "reminders_enabled" => Some(RoamingSettingValue::RemindersEnabled(
            config.reminders.enabled,
        )),
        "reminder_before" => {
            let parsed = crate::config::parse_before(&config.reminders.default_before)?;
            let before = if parsed.is_zero() {
                Ok(taskboard_domain::ReminderOffset::at_due())
            } else {
                taskboard_domain::ReminderOffset::before(-parsed)
            };
            Some(RoamingSettingValue::ReminderBefore(before.ok()?))
        }
        "due_soon_days" => Some(RoamingSettingValue::DueSoonDays(
            taskboard_domain::DueSoonDays::new(config.ui.due_soon_days).ok()?,
        )),
        "upcoming_days" => Some(RoamingSettingValue::UpcomingDays(
            taskboard_domain::UpcomingDays::new(config.ui.upcoming_days).ok()?,
        )),
        "review_window_short_days" => Some(RoamingSettingValue::ReviewWindowShortDays(
            taskboard_domain::ReviewWindowDays::new(config.ui.review_window_short_days).ok()?,
        )),
        "review_window_long_days" => Some(RoamingSettingValue::ReviewWindowLongDays(
            taskboard_domain::ReviewWindowDays::new(config.ui.review_window_long_days).ok()?,
        )),
        "snooze_postpone_mins" => Some(RoamingSettingValue::SnoozePostponeMins(
            taskboard_domain::SnoozeMinutes::new(config.reminders.snooze_postpone_mins).ok()?,
        )),
        "snooze_spans_mins" => Some(RoamingSettingValue::SnoozeSpansMins(
            taskboard_domain::SnoozeSpans::new(config.reminders.snooze_spans_mins.clone()).ok()?,
        )),
        "alarm_window_snooze_mins" => Some(RoamingSettingValue::AlarmWindowSnoozeMins(
            taskboard_domain::AlarmSnoozeMinutes::new(config.reminders.alarm_window_snooze_mins)
                .ok()?,
        )),
        "timer_preset_mins" => Some(RoamingSettingValue::TimerPresetMins(
            taskboard_domain::TimerPresets::new(config.ui.timer_preset_mins.clone()).ok()?,
        )),
        "focus_enabled" => Some(RoamingSettingValue::FocusEnabled(config.focus.enabled)),
        "focus_timing" => Some(RoamingSettingValue::FocusTiming(Some(
            config.focus_timing().ok()?,
        ))),
        "focus_chain" => Some(RoamingSettingValue::FocusChain(config.focus.chain)),
        "focus_notify" => Some(RoamingSettingValue::FocusNotify(config.focus.notify)),
        _ => None,
    }
}

/// The toml-layer explicit roam-set values over one config file: the
/// roam-set dotted keys physically present in the document (defaults
/// and env never count as "locally set" — the merge's explicitness is
/// the file layer's), with their file-layer typed values minted
/// through the validated domain types.
///
/// # Errors
///
/// [`std::io::Error`] from the document read (a missing file is the
/// caller's empty-map case, never an error); the file-layer decode's
/// own classes surface through [`crate::config::ConfigError`].
#[allow(clippy::result_large_err)] // the figment source's own shape
pub(crate) fn roaming_explicit_values(
    path: &std::path::Path,
) -> Result<
    std::collections::BTreeMap<String, taskboard_domain::RoamingSettingValue>,
    crate::config::ConfigError,
> {
    use crate::config::AppConfig;

    // Which roam-set dotted keys the document physically carries.
    let doc = crate::config::overlay_document(path).map_err(|source| {
        crate::config::ConfigError::UnreadableFile {
            path: path.to_path_buf(),
            source,
        }
    })?;
    let mut present: std::collections::BTreeSet<&'static str> = std::collections::BTreeSet::new();
    for (section, item) in doc.as_table() {
        let Some(table) = item.as_table() else {
            continue;
        };
        for (key, _) in table {
            if let Some(roam) = roam_key_of_dotted(&format!("{section}.{key}")) {
                present.insert(roam);
            }
        }
    }
    drop(doc);
    if present.is_empty() {
        return Ok(std::collections::BTreeMap::new());
    }
    // The file-layer decode mints the typed values. A value that fails
    // its own mint drops the key (documented leniency): the fold never
    // invents a value, so an unmintable file value reads as
    // not-explicit and the key keeps its default.
    let config = AppConfig::extract_file_only(Some(path))?;
    let mut explicit = std::collections::BTreeMap::new();
    for roam in &present {
        if let Some(value) = mint_roam_value(&config, roam) {
            explicit.insert((*roam).to_owned(), value);
        }
    }
    Ok(explicit)
}

/// The merge pass's gathered inputs over one config file: the
/// toml-layer explicit map and the env-locked roam-set names (the env
/// layer's own diff — a locked key keeps its env value above whatever
/// the merge fills). `None` — a read failed (US-1/S2's escape): the
/// caller keeps its last-known-good snapshot; the pass contributes
/// nothing rather than a half-read merge.
pub(crate) struct RoamingMergeInputs {
    /// The file layer's explicit roam-set values.
    pub explicit: std::collections::BTreeMap<String, taskboard_domain::RoamingSettingValue>,
    /// The roam-set names whose effective value the env layer pins.
    pub env_locked: std::collections::BTreeSet<String>,
}

/// Gathers [`RoamingMergeInputs`] over `path` (`None` — no source
/// file: an empty explicit map; the env-locked set is
/// path-independent — the env layer's own keys).
pub(crate) fn roaming_merge_inputs(path: Option<&std::path::Path>) -> Option<RoamingMergeInputs> {
    let explicit = match path {
        Some(path) => roaming_explicit_values(path).ok()?,
        None => std::collections::BTreeMap::new(),
    };
    let env_locked = crate::config::AppConfig::env_overridden_keys()
        .iter()
        .filter_map(|dotted| roam_key_of_dotted(dotted))
        .map(str::to_owned)
        .collect();
    Some(RoamingMergeInputs {
        explicit,
        env_locked,
    })
}

/// One roam-set value's secret-free display form (the facts row's
/// value cell — presentation; the row's typed posture enum is the
/// asserted surface, never this text).
#[must_use]
fn roam_value_display(value: &taskboard_domain::RoamingSettingValue) -> String {
    use taskboard_domain::RoamingSettingValue as V;
    // A display table: several keys legitimately share one text rule
    // (the booleans render true/false, the scalar counts render their
    // number) — the identical arms are the point, not a refactor hole.
    #[allow(clippy::match_same_arms)]
    match value {
        V::DayStartTime(time) => time.format("%H:%M").to_string(),
        V::RemindersEnabled(enabled) => enabled.to_string(),
        V::ReminderBefore(before) => before.text_form(),
        V::DueSoonDays(days) => days.get().to_string(),
        V::UpcomingDays(days) => days.get().to_string(),
        V::ReviewWindowShortDays(days) => days.get().to_string(),
        V::ReviewWindowLongDays(days) => days.get().to_string(),
        V::SnoozePostponeMins(mins) => mins.get().to_string(),
        V::SnoozeSpansMins(spans) => crate::commands::config::minutes_list_text(spans.get()),
        V::AlarmWindowSnoozeMins(mins) => mins.get().to_string(),
        V::TimerPresetMins(presets) => crate::commands::config::minutes_list_text(presets.get()),
        V::FocusEnabled(enabled) => enabled.to_string(),
        // The focus_timing human form (ruling 2026-12-19, Decision 42,
        // #2003): the four durations in the settings view's field order
        // (work / break / long break / every-N blocks) with the
        // neighbouring captions' unit wording — one producer, so the
        // divergence UI's fleet caption and the `config facts` value
        // column both pick it up. The config layer mints whole minutes,
        // so `num_minutes` is exact. The absent mint keeps the existing
        // absent form.
        V::FocusTiming(Some(timing)) => format!(
            "{} / {} / {} minutes every {} blocks",
            timing.work().num_minutes(),
            timing.respite().num_minutes(),
            timing.long_break().num_minutes(),
            timing.long_break_every(),
        ),
        V::FocusTiming(None) => "absent".to_owned(),
        V::FocusChain(chain) => chain.to_string(),
        V::FocusNotify(notify) => notify.to_string(),
    }
}

/// The roam-set's divergence facts (US-4/S2, W-5): one row per
/// roam-set dotted key, each carrying the typed merge posture — the
/// one producer's second frontend (the settings view folds the same
/// postures from the published snapshot's map). The postures fold
/// from the config layer's explicit map over `home`, exactly as the
/// merge does; a merge-inputs read failure is the empty vec (the
/// display-surface degrade, never a boot gate — the dash where a
/// posture cannot be known).
#[must_use]
pub(crate) fn settings_roaming_facts(
    config: &crate::config::AppConfig,
    path: Option<&std::path::Path>,
    home: &taskboard_domain::RoamingSettings,
) -> Vec<crate::commands::output::ConfigFactRow> {
    use crate::commands::output::{ConfigFactApply, ConfigFactRow};
    let Some(inputs) = roaming_merge_inputs(path) else {
        tracing::warn!("config facts: the roaming posture read failed; the column degrades");
        return Vec::new();
    };
    let mut rows = Vec::new();
    for roam in taskboard_domain::ROAMING_SETTING_NAMES {
        let posture = match (inputs.explicit.get(*roam), home.0.get(*roam)) {
            (Some(value), Some(row)) => taskboard_domain::RoamingPosture::BothPresent {
                differs: *value != row.value,
            },
            (Some(_) | None, None) => taskboard_domain::RoamingPosture::LocalOnly,
            (None, Some(_)) => taskboard_domain::RoamingPosture::RoamingOnly,
        };
        let display = mint_roam_value(config, roam)
            .as_ref()
            .map(roam_value_display)
            .unwrap_or_default();
        for dotted in roam_dotted_keys(roam) {
            rows.push(ConfigFactRow {
                key: (*dotted).to_owned(),
                value: display.clone(),
                apply: ConfigFactApply::Live,
                env_locked: inputs.env_locked.contains(*roam),
                roaming: Some(posture.clone()),
            });
        }
    }
    rows
}

/// The post-apply reply snapshot (round-5 chunk 5, D-5.3): the editable
/// values echo the **engine's published settings** — one source of
/// truth, never the file re-decode — while the read-only facts and the
/// apply semantics still render from the config (the domain snapshot
/// carries neither). The env-override set stays empty (the hand-over
/// contract). `roaming` is the published roaming home (the #701
/// divergence map's display source): the posture map copies the
/// published snapshot's `roaming_postures` verbatim (total over the
/// roam set whenever a merge minted it), and BOTH caption halves mint
/// by the one display producer's rules at this one site (W-5 — no
/// display formatting re-implemented anywhere): `fleet_value` from the
/// home row, `local_value` from the decoded config (ruling 2026-12-19,
/// Decision 56, #2036 — the badge and the caption share one producer).
#[must_use]
pub fn settings_snapshot_from_domain(
    config: &crate::config::AppConfig,
    settings: &taskboard_domain::SettingsSnapshot,
    roaming: &taskboard_domain::RoamingSettings,
) -> taskboard_ui_slint::requests::SettingsSnapshot {
    use taskboard_ui_slint::requests::{ReminderSink, SettingsSnapshot};

    let mins = |delta: chrono::TimeDelta| u64::try_from(delta.num_minutes()).unwrap_or_default();
    let roaming_divergence: std::collections::BTreeMap<
        String,
        taskboard_ui_slint::requests::RoamingDivergence,
    > = settings
        .roaming_postures
        .iter()
        .map(|(name, posture)| {
            let fleet_value = roaming
                .0
                .get(name)
                .map(|row| roam_value_display(&row.value))
                .unwrap_or_default();
            (
                name.clone(),
                taskboard_ui_slint::requests::RoamingDivergence {
                    posture: posture.clone(),
                    fleet_value,
                    // The local badge's value half (ruling 2026-12-19,
                    // Decision 56, #2036): the device's own value,
                    // minted by the SAME producer at the SAME site —
                    // the caption and the badge can never drift. The
                    // empty default is the mint's documented leniency,
                    // the fleet half's own rule.
                    local_value: mint_roam_value(config, name)
                        .map(|value| roam_value_display(&value))
                        .unwrap_or_default(),
                },
            )
        })
        .collect();
    SettingsSnapshot {
        day_start_time: settings.day_start_time,
        reminders_enabled: settings.reminders_enabled,
        reminder_tick_secs: settings.tick_secs.get(),
        reminder_before: settings.reminder_before.text_form(),
        reminder_sink: match settings.reminder_sink {
            taskboard_domain::ReminderSinkChoice::Auto => ReminderSink::Auto,
            taskboard_domain::ReminderSinkChoice::Log => ReminderSink::Log,
            taskboard_domain::ReminderSinkChoice::Desktop => ReminderSink::Desktop,
        },
        poll_interval_secs: settings.poll_interval_secs.get(),
        backoff_initial_secs: settings.backoff_initial_secs.get(),
        backoff_max_secs: settings.backoff_max_secs.get(),
        due_soon_days: settings.due_soon_days.get(),
        upcoming_days: settings.upcoming_days.get(),
        review_window_short_days: settings.review_window_short_days.get(),
        review_window_long_days: settings.review_window_long_days.get(),
        snooze_postpone_mins: settings.snooze_postpone_mins.get(),
        snooze_spans_mins: settings.snooze_spans_mins.get().to_vec(),
        alarm_window_snooze_mins: settings.alarm_window_snooze_mins.get(),
        timer_preset_mins: settings.timer_preset_mins.get().to_vec(),
        focus_enabled: settings.focus_enabled,
        // The timings travel minted; an absent mint (unreachable over a
        // validated config) falls back to the config's own numbers.
        focus_work_mins: settings
            .focus
            .map_or(config.focus.work_mins, |t| mins(t.work())),
        focus_break_mins: settings
            .focus
            .map_or(config.focus.break_mins, |t| mins(t.respite())),
        focus_chain: settings.focus_chain,
        focus_long_break_mins: settings
            .focus
            .map_or(config.focus.long_break_mins, |t| mins(t.long_break())),
        focus_long_break_every: settings.focus.map_or(config.focus.long_break_every, |t| {
            u64::from(t.long_break_every())
        }),
        focus_notify: settings.focus_notify,
        files_sync_enabled: config.files_sync.enabled,
        files_sync_anchor: resolved_files_sync_anchor_name(config),
        files_sync_poll_secs: config.files_sync.poll_secs,
        env_overridden: std::collections::BTreeSet::new(),
        facts: settings_facts(config),
        applies: settings_applies(),
        roaming: roaming_divergence,
    }
}

/// The apply-semantics registry (round-5 chunk 5, D-5.6; plan D12's
/// authority rule — the config owner states the verdicts, the UI
/// renders them): every editable key applies **live** through the
/// persist-then-command path unless it carries a written
/// justification for `OnRestart`. The registry test refuses an
/// unjustified `OnRestart` and any drift from the editor's field
/// lattice.
///
/// Deviation from D3's "empty exception list", as it stands after
/// ruling 66a (#1768, 2026-12-02): the three former `OnRestart`
/// entries (`reminders.sink`, `focus.enabled`, `focus.notify`) are
/// **recorded as converted** — the boot arcs became per-event
/// consulters of the published settings snapshot (the live sink
/// wrapper, the always-spawned parked focus runtime, the live boundary
/// consult), so the knobs move in-session and the pretend-live failure
/// D5 exists to prevent cannot occur. The remaining `OnRestart`
/// editable set is exactly `files_sync.enabled` + `files_sync.anchor`
/// (their spawn/binding boot decisions; substrate wiring fenced to
/// `#1771`).
/// The registry-entry shorthands (#1297 dedup): the tuple+Apply shape
/// repeated at every row folds into these two constructors; the reasons
/// (the incident-law prose) move verbatim.
fn live_entry(key: &'static str) -> (&'static str, taskboard_ui_slint::requests::ApplySemantics) {
    (key, taskboard_ui_slint::requests::ApplySemantics::live())
}

fn restart_entry(
    key: &'static str,
    reason: &'static str,
) -> (&'static str, taskboard_ui_slint::requests::ApplySemantics) {
    (
        key,
        taskboard_ui_slint::requests::ApplySemantics::on_restart(reason),
    )
}

#[must_use]
pub fn settings_apply_registry()
-> std::collections::BTreeMap<&'static str, taskboard_ui_slint::requests::ApplySemantics> {
    [
        live_entry("preferences.day_start_time"),
        live_entry("reminders.enabled"),
        live_entry("reminders.tick_secs"),
        live_entry("reminders.default_before"),
        live_entry("reminders.sink"),
        live_entry("sync.poll_interval_secs"),
        live_entry("sync.backoff_initial_secs"),
        live_entry("sync.backoff_max_secs"),
        live_entry("ui.due_soon_days"),
        live_entry("ui.upcoming_days"),
        live_entry("ui.review_window_short_days"),
        live_entry("ui.review_window_long_days"),
        live_entry("reminders.snooze_postpone_mins"),
        live_entry("reminders.snooze_spans_mins"),
        live_entry("reminders.alarm_window_snooze_mins"),
        live_entry("ui.timer_preset_mins"),
        live_entry("focus.enabled"),
        live_entry("focus.work_mins"),
        live_entry("focus.break_mins"),
        live_entry("focus.chain"),
        live_entry("focus.long_break_mins"),
        live_entry("focus.long_break_every"),
        live_entry("focus.notify"),
        restart_entry(
            "files_sync.enabled",
            "the files-sync actor spawns at boot (files_sync_spawn_decision); a live \
             spawn needs substrate wiring fenced to the filesync round",
        ),
        live_entry("files_sync.poll_secs"),
        restart_entry(
            "files_sync.anchor",
            "the files-sync actor binds its account at boot \
             (files_sync_spawn_decision); the lane mirrors the resolved anchor from \
             the next process start",
        ),
    ]
    .into_iter()
    .collect()
}

/// The registry as the snapshot's wire map (owned keys).
fn settings_applies()
-> std::collections::BTreeMap<String, taskboard_ui_slint::requests::ApplySemantics> {
    settings_apply_registry()
        .into_iter()
        .map(|(key, semantics)| (key.to_owned(), semantics))
        .collect()
}

/// The read-only deployment facts (the §3 inventory: one fact row per
/// read-only key). Crate-shared on purpose: the settings editor and
/// the `config facts` CLI read are the one producer's two frontends.
#[allow(clippy::too_many_lines)] // the §3 inventory: one fact row per read-only key
pub(crate) fn settings_facts(
    config: &crate::config::AppConfig,
) -> Vec<taskboard_ui_slint::requests::SettingsFact> {
    use taskboard_ui_slint::requests::SectionApply as Apply;

    let mode_word = match config.app.mode {
        crate::config::AppMode::Daemon => "daemon",
        crate::config::AppMode::Desktop => "desktop",
        crate::config::AppMode::Kiosk => "kiosk",
    };
    let store_word = match config.nextcloud.credential_store {
        crate::config::CredentialStoreKind::Keyring => "keyring",
        crate::config::CredentialStoreKind::Env => "env",
        crate::config::CredentialStoreKind::File => "file",
    };
    vec![
        fact("app.mode", mode_word.to_owned(), Apply::OnRestart),
        fact(
            "app.shutdown_timeout_secs",
            config.app.shutdown_timeout_secs.to_string(),
            Apply::OnRestart,
        ),
        fact(
            "storage.db_path",
            config
                .storage
                .db_path
                .as_ref()
                .map_or_else(String::new, |p| p.display().to_string()),
            Apply::OnRestart,
        ),
        fact(
            "nextcloud.credential_store",
            store_word.to_owned(),
            Apply::OnRestart,
        ),
        fact(
            "web.enabled",
            config.web.enabled.to_string(),
            Apply::OnRestart,
        ),
        fact("web.bind", config.web.bind.clone(), Apply::OnRestart),
        fact(
            "web.refresh_secs",
            config.web.refresh_secs.to_string(),
            Apply::OnRestart,
        ),
        // Presence only — the one secret-adjacent config value never
        // renders its content.
        fact(
            "web.token",
            config.web.token.is_some().to_string(),
            Apply::OnRestart,
        ),
        fact(
            "kiosk.fixed_board",
            config
                .kiosk
                .fixed_board
                .as_ref()
                .map_or_else(|| "unset".to_owned(), std::string::ToString::to_string),
            Apply::OnRestart,
        ),
        fact(
            "kiosk.rotation",
            if config.kiosk.rotation.is_some() {
                "configured".to_owned()
            } else {
                "absent".to_owned()
            },
            Apply::OnRestart,
        ),
        fact(
            "ipc.enabled",
            config.ipc.enabled.to_string(),
            Apply::OnRestart,
        ),
        fact(
            "ipc.client_read_timeout_secs",
            config
                .ipc
                .client_read_timeout_secs
                .map_or_else(|| "derived".to_owned(), |secs| secs.to_string()),
            Apply::OnRestart,
        ),
        // The resolution-deadline family groups together (#1553): the
        // two file/env-only HTTP timeout keys render as read-only
        // facts with the boot-arc semantics ("a client is built once
        // at boot"), no editable row (an editable path needs its own
        // UX journey plan — the issue's body law).
        fact(
            "sync.http_connect_timeout_secs",
            config.sync.http_connect_timeout_secs.to_string(),
            Apply::OnRestart,
        ),
        fact(
            "sync.http_read_timeout_secs",
            config.sync.http_read_timeout_secs.to_string(),
            Apply::OnRestart,
        ),
        // The three pomodoro-era focus facts left the list when they
        // became editable rows (the focus settings editor, #625): a key
        // renders exactly once, never both editable and read-only.
        fact(
            "ui.keymap.overrides",
            config.ui.keymap.overrides.len().to_string(),
            Apply::OnRestart,
        ),
        // The forwarder-owned fenced subtrees (plan D6): their apply
        // is live — but the editor never writes them, the facts only
        // display presence.
        fact(
            "ui.stack_widths",
            config.ui.stack_widths.len().to_string(),
            Apply::Live,
        ),
        fact(
            "ui.window_geometry",
            if config.ui.window_geometry.is_some() {
                "stored".to_owned()
            } else {
                "absent".to_owned()
            },
            Apply::Live,
        ),
    ]
}

/// One read-only fact row: every deployment row applies at restart
/// (the boot graph's inventory; the forwarder-owned subtrees are the
/// Live exceptions, marked where they appear).
fn fact(
    key: &'static str,
    value: String,
    apply: taskboard_ui_slint::requests::SectionApply,
) -> taskboard_ui_slint::requests::SettingsFact {
    taskboard_ui_slint::requests::SettingsFact { key, value, apply }
}

/// The secret-free connector list for the settings hand-over (round-1
/// D2): `configured_connectors` (F-C4, the single source of "which
/// connectors exist") mapped onto the UI crate's row type. Resolved by
/// both UI lifecycles from the full config — `resolve_ui_settings`
/// deliberately sees only the `[ui]` table.
///
/// # Errors
///
/// [`ConfigError::InvalidConnectorName`] when the config's connector
/// names fail the kebab predicate — a raw, unvalidated config.
#[allow(clippy::result_large_err)] // mirrors the enum's one grant above
pub fn resolve_connector_infos(
    config: &crate::config::AppConfig,
) -> Result<Vec<taskboard_ui_slint::requests::ConnectorInfo>, crate::config::ConfigError> {
    Ok(crate::connectors::configured_connectors(config)?
        .into_iter()
        .map(|spec| {
            // Total match: a new `SyncBackend` variant breaks this
            // build — the UI-word decision cannot silently drift.
            let backend = match spec.backend {
                crate::config::SyncBackend::Standalone => {
                    taskboard_ui_slint::requests::ConnectorBackend::Standalone
                }
                crate::config::SyncBackend::Nextcloud => {
                    taskboard_ui_slint::requests::ConnectorBackend::Nextcloud
                }
            };
            taskboard_ui_slint::requests::ConnectorInfo {
                name: spec.name.to_string(),
                server_url: spec.server_url,
                username: spec.username,
                backend,
            }
        })
        .collect())
}

/// The board-selector rows for the settings hand-over (r2 D32): the
/// live boards (`!deleted && !archived` — the same rule the board
/// surface renders by, so the surface and the selector agree) with
/// their binding's connector name. Pure over the state snapshot; the
/// [`EngineHandle`](taskboard_state::EngineHandle) wrapper below is
/// the lifecycle-facing convenience.
#[must_use]
pub fn resolve_board_infos_from_state(
    state: &taskboard_domain::AppState,
) -> Vec<taskboard_ui_slint::requests::BoardInfo> {
    taskboard_domain::order::live_boards(state)
        .into_iter()
        .map(|board| taskboard_ui_slint::requests::BoardInfo {
            id: board.id.as_uuid(),
            name: board.title.clone(),
            bound_connector: board
                .remote
                .as_ref()
                .map(|binding| binding.connector.to_string()),
            bound_channel: board
                .remote
                .as_ref()
                .map(|binding| taskboard_ui_slint::presentation::bound_channel_of(&binding.board)),
        })
        .collect()
}

/// The engine-facing wrapper over
/// [`resolve_board_infos_from_state`] — the shape both UI lifecycles
/// call at hand-over (r2 D32).
#[must_use]
pub fn resolve_board_infos(engine: &EngineHandle) -> Vec<taskboard_ui_slint::requests::BoardInfo> {
    resolve_board_infos_from_state(&engine.shared_state().load())
}

/// The OS-DPI escape hatch (§6.2, D13): reads `SLINT_SCALE_FACTOR`
/// *before* any slint-touching call and logs its presence. The app
/// never sets it programmatically — the user's env is the input;
/// observability is the app's whole duty toward it. The winit backend
/// honours the variable at window creation; it composes with
/// `[ui] scale` (OS-DPI alignment × token multiplier). Pub because the
/// kiosk appliance's mount path observes the same hatch (ADR 0016).
pub fn observe_scale_escape_hatch() {
    match std::env::var("SLINT_SCALE_FACTOR") {
        Ok(value) => tracing::info!(
            value = %value,
            "SLINT_SCALE_FACTOR set: the winit backend will apply it at window creation"
        ),
        Err(std::env::VarError::NotPresent) => {}
        Err(std::env::VarError::NotUnicode(raw)) => {
            tracing::warn!(?raw, "SLINT_SCALE_FACTOR is not valid unicode; ignoring");
        }
    }
}

/// The desktop UI lifecycle (D4/D5): boot the core exactly like the
/// daemon path (same store selection, `LogSink` notifier), build the
/// UI hand-over, spawn the command forwarder, mount the window, then
/// run the slint event loop on the process main thread — see
/// [`run_desktop`].
///
/// Quits the slint event loop reliably from outside the loop thread.
/// A bare `quit()` before the loop exists is dropped by the backend
/// (`Ok` with no delivery), so: a quit landing pre-boot is parked by
/// [`taskboard_ui_slint::quit`] on the pre-loop flag ([`run`] honors
/// it), and here we additionally wait for the loop to actually run —
/// bounded at ~10 s — before delivering the quit through the live
/// proxy. Giving up is logged; `run`'s own result decides the outcome.
pub async fn quit_until_accepted() {
    let mut waited_ms = 0u32;
    while !taskboard_ui_slint::event_loop_running() {
        if waited_ms >= 10_000 {
            tracing::warn!("event loop never started; quit not delivered through the proxy");
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        waited_ms += 50;
    }
    if let Err(err) = taskboard_ui_slint::quit() {
        tracing::warn!(error = %err, "event loop refused the quit");
    }
}

/// Retires a forwarder after the UI event loop is gone: awaits its
/// natural close-drain under a budget, aborting only a wedged task.
/// Returns whether the join had to abort (≤capacity intents lost —
/// bounded and signaled, never silent). The abort at the budget is
/// load-bearing beyond the intents: the forwarder holds an
/// `EngineHandle` clone, so a forwarder left running past the retire
/// would keep the engine's inbox open and wedge the shutdown drain
/// after it.
async fn retire_forwarder(mut join: JoinHandle<()>, budget: Duration, what: &str) -> bool {
    match tokio::time::timeout(budget, &mut join).await {
        Ok(join_result) => {
            if let Err(err) = join_result
                && err.is_panic()
            {
                tracing::error!(%what, "forwarder panicked; resumed");
            }
            false
        }
        Err(_elapsed) => {
            tracing::warn!(%what, "forwarder did not drain within its retire budget");
            join.abort();
            true
        }
    }
}

/// The desktop entry (`taskboard gui`): boots the core, mounts the
/// window, and run the slint event loop **on the process main thread**
/// (we are inside `block_on`; the multi-thread runtime's workers keep
/// driving every actor). Exit paths: window close ends the loop;
/// `ctrl_c`/SIGTERM land via the exit watcher calling
/// [`taskboard_ui_slint::quit`] — both reach the same graceful
/// shutdown.
///
/// The status panel's answer source (OP3 W-4, D-2): captures the
/// process's own in-session projection ([`StatusView::in_session`])
/// over cloned handles — engine, config, connector-lifecycle control,
/// the files-sync watch — so the panel answers from the identical
/// state the CLI `status` verb prints. One projection, two fronts.
pub fn status_source_of(
    app: &crate::App,
) -> impl Fn() -> crate::commands::status::StatusView + Send + Sync + use<> {
    let engine = app.engine.clone();
    let config = app.config.clone();
    let control = app.connector_control();
    let files = app.files_sync_status.clone();
    move || {
        crate::commands::status::StatusView::in_session_parts(
            &engine,
            &config,
            control.connector_attached(),
            files.as_ref(),
        )
    }
}

/// The desktop session's pre-UI boot half — the D5 session-seam
/// precedent (`run_session_with_parts`): the scale-escape hatch, the
/// UI-settings projection, credential store, notifier sink, the core
/// boot, and the session config actors. Extracted from `run_desktop`
/// (#1998) so the boot half is drivable hermetically
/// (`BootIdentity::At`, the #1013 seam) while `run_desktop` keeps only
/// the mount/run tail — deliberately untested thin main-glue; the
/// forwarder and config carry the tests.
pub(crate) struct DesktopCore {
    /// The booted core.
    pub app: crate::bootstrap::App,
    /// The projected UI hand-over settings (the tail fills the
    /// snapshot/export/connector fields before the mount).
    pub ui_settings: taskboard_ui_slint::UiSettings,
    /// The resolved config write path — one path for the config actors
    /// and the tail's request workspace.
    pub config_write_path: std::path::PathBuf,
    /// The session config actors' join handles (#1998). The entries
    /// hold them (`let _session_config_actors = …`); a dropped tokio
    /// join handle detaches, so hold-or-drop is behaviourally
    /// identical — the handles exist for the shutdown-ordering tests.
    pub session_config_actors: crate::bootstrap::SessionConfigActors,
}

/// Boots the desktop session's core: everything [`run_desktop`] needs
/// before the command-channel tail, over an explicit [`crate::bootstrap::BootIdentity`]
/// identity home (the production entry passes `Platform`; the entry
/// journey passes a fixture tempdir, #1013).
///
/// # Errors
///
/// Bootstrap failures, typed (`color_eyre`-wrapped, the lifecycle's
/// existing error class).
pub(crate) async fn boot_desktop_core(
    config: crate::config::AppConfig,
    config_write_path: std::path::PathBuf,
    identity: crate::bootstrap::BootIdentity,
) -> color_eyre::Result<DesktopCore> {
    // D13: the env var is read before anything slint-side.
    observe_scale_escape_hatch();

    let (ui_settings, keymap_findings) =
        resolve_ui_settings(&config.ui, resolve_day_start(&config).1);
    surface_keymap_findings(&keymap_findings);
    let store = crate::secrets::resolve_credential_store(
        config.nextcloud.credential_store,
        config.credential_base_dir(),
    );
    let sink =
        crate::bootstrap::resolve_notifier_sink(&config, crate::ui::FrontendPosture::DesktopUi);
    let app = crate::bootstrap::bootstrap_in(
        config,
        store,
        sink,
        identity,
        crate::ui::FrontendPosture::DesktopUi,
    )
    .await?;

    // The session config actors (#1998): the desktop session is a
    // session-shaped boot — the daemon/kiosk tail spawns the same pair
    // in `boot_and_serve`; a foreign config edit folds live and a
    // fleet ingest applies live here too, no restart. One resolved
    // write path feeds both actors.
    let session_config_actors =
        crate::bootstrap::spawn_session_config_actors(&app, config_write_path.clone());

    Ok(DesktopCore {
        app,
        ui_settings,
        config_write_path,
        session_config_actors,
    })
}

/// # Errors
///
/// Bootstrap, mount, and event-loop failures, as typed errors.
#[allow(clippy::too_many_lines)] // one lifecycle sequence, kept flat (the run_kiosk precedent)
pub async fn run_desktop(
    config: crate::config::AppConfig,
    config_write_path: std::path::PathBuf,
) -> color_eyre::Result<()> {
    let DesktopCore {
        app,
        mut ui_settings,
        config_write_path,
        session_config_actors: _session_config_actors,
    } = boot_desktop_core(
        config,
        config_write_path,
        crate::bootstrap::BootIdentity::Platform,
    )
    .await?;

    // The hand-over (D6): the app keeps the receiver half of the
    // command channel and forwards; the UI never sees an EngineHandle.
    let (commands_tx, commands_rx) = ui_command_channel();
    let forwarder = spawn_ui_command_forwarder(commands_rx, app.engine.clone());
    // The general snapshot before the workspace consumes the write
    // path (one read of the boot env, plan D1). The echo follows the
    // engine's published settings — the boot merge's merged snapshot;
    // the divergence map mints from the same state load.
    let published = app.engine.shared_state().load();
    ui_settings.general =
        resolve_settings_snapshot(&app.config, &published.settings, &published.roaming);
    // The export dialog's defaults (the J2 export plan D-2/D-3): the
    // config postures minted at hand-over (the general snapshot's
    // precedent).
    ui_settings.export = resolve_export_defaults(&app.config);
    let (requests_tx, requests_rx) = crate::ui_requests::ui_request_channel();
    // The status panel's answer source (OP3 W-4, D-2): the same
    // `StatusView` the CLI builds — this process's own in-session
    // projection over cloned handles (one projection, two fronts).
    let status_source = status_source_of(&app);
    let request_forwarder = crate::ui_requests::spawn_ui_request_forwarder(
        requests_rx,
        app.engine.shared_state(),
        crate::ui_requests::ConnectionWorkspace {
            config_write_path,
            clock: std::sync::Arc::new(taskboard_domain::SystemClock),
            store: crate::secrets::resolve_credential_store(
                app.config.nextcloud.credential_store,
                app.config.credential_base_dir(),
            ),
            control: app.connector_control(),
            engine: app.engine.clone(),
            // The platform default identity home; `None` — no data
            // dir — degrades to the arms' typed refusal (bootstrap
            // boots authorless there, plan D-2).
            device_json: crate::board_move_ceremony::default_device_json().ok(),
            connector_owners: app.connector_owners.clone(),
            export: crate::ui_requests::ExportWorkspace::with_real_clipboard(
                std::sync::Arc::new(app.config.clone()),
                // The desktop lifecycle's typed permission (the
                // trap-c law): the viewer open is allowed here and
                // nowhere else — the kiosk workspace never shells
                // out.
                true,
            ),
            status: Box::new(status_source),
            // The remediation lane (the D2 command plan W-7): the
            // desktop lifecycle's typed permission (the trap-a law)
            // — process control lives here and nowhere else.
            remediation: {
                let db_path = app.config.storage.db_path.clone();
                crate::status_remediation::RemediationWorkspace {
                    db_path: db_path.clone(),
                    may_control_processes: true,
                    effects: crate::status_remediation::RemediationEffects::real(db_path),
                }
            },
            // The Test chime lane (US-62, ruling 36a): the process's
            // one chime arc and the posture watch's own receiver — the
            // arm's gated pre-check reads it.
            chime: app.chime.clone(),
            audio_posture: app.audio_posture.clone(),
        },
    );

    ui_settings.connectors = resolve_connector_infos(&app.config)?;
    ui_settings.boards = resolve_board_infos(&app.engine);
    // The files-sync chip lane (DR-8 chunk 4, D-FH5): `None` when the
    // substrate is off — no chip, no pump task.
    let files_sync_chips = crate::files_sync_surface::chip_channel(app.files_sync_status.clone())
        .map(|(_join, rx)| rx);
    let handle = taskboard_ui_slint::mount(
        app.engine.shared_state(),
        app.engine.subscribe(),
        app.system.subscribe(),
        commands_tx,
        requests_tx,
        ui_settings,
        app.delivery_health.clone(),
        app.audio_posture.clone(),
        files_sync_chips,
    )?;

    // D5b: the physical exit paths are wired so shutdown is always
    // graceful (`app.exit` as an action is chunk 2). Thin main-glue
    // class — deliberately untested; the forwarder and config carry
    // the tests. The lifecycle watcher installs after the boot
    // returned (D-7/Q11) and runs the same `new(1)` ladder: second
    // signal = this tail's escalate arm (the skip-joins role), third =
    // the watcher's force rung.
    let signals = crate::signals::install_lifecycle_watcher();
    let crate::signals::LifecycleSignals {
        begin_drain: mut signal_quit,
        mut escalate,
        ..
    } = signals;
    let exit_watcher = tokio::spawn(async move {
        crate::signals::changed_or_never(&mut signal_quit).await;
        tracing::info!("shutdown signal received");
        quit_until_accepted().await;
    });

    let run_result = taskboard_ui_slint::run(handle);

    exit_watcher.abort();
    // F9-05: retire, don't abort outright. The queued intents are user
    // mutations; each forwarder's `while recv` loop *is* a drain once
    // the UI-side senders die with the event loop, and the request
    // forwarder's close path lands the debounced width flush an
    // unconditional abort skipped. A wedged forwarder is aborted at
    // the budget (the fact is warned — a silent ≤capacity-intent loss
    // is the shape this replaced; warn-only, not folded into the exit
    // decision, per the recorded plan decision). The two retires run
    // concurrently so the added exit latency is bounded at one budget,
    // not two — the event-loop teardown must stay invisible to a
    // supervisor.
    let retire_budget = Duration::from_secs(app.config.app.shutdown_timeout_secs);
    let (command_aborted, request_aborted) = tokio::join!(
        retire_forwarder(forwarder, retire_budget, "ui command forwarder"),
        retire_forwarder(request_forwarder, retire_budget, "ui request forwarder"),
    );
    if command_aborted {
        tracing::warn!("ui command forwarder aborted at its retire budget");
    }
    if request_aborted {
        tracing::warn!("ui request forwarder aborted at its retire budget");
    }
    // The GUI tail's escalate arm needs nothing from `App` (the owned
    // `shutdown` flushes first — the salvage obligation is satisfied
    // or in flight), so there is no ownership trap on this surface.
    let outcome = tokio::select! {
        outcome = app.shutdown() => outcome,
        () = crate::signals::changed_or_never(&mut escalate) => {
            let code = escalate.borrow_and_update().exit_code();
            tracing::warn!(code, "escalation during the desktop shutdown; forcing exit");
            std::process::exit(code);
        }
    };
    crate::bootstrap::exit_if_degraded(outcome, false);
    run_result?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use taskboard_ui_slint::requests::SectionApply;

    /// S-1/S-2 (the GUI settings editor's snapshot pins): the one
    /// constructor projects typed values from a decoded config, the
    /// apply map is exhaustive over the editable groups (a new
    /// editable group without an apply fact fails here), the fenced
    /// subtrees carry Live, the secret-adjacent value renders
    /// presence only, and the snapshot travels to `UiSettings`
    /// structurally.
    #[test]
    fn the_settings_snapshot_projects_typed_values_and_the_apply_map() {
        use crate::config::SinkChoice;
        let mut config = crate::config::AppConfig::default();
        config.preferences.day_start_time = "05:30".into();
        config.reminders.enabled = false;
        config.reminders.tick_secs = 45;
        config.reminders.default_before = "10m".into();
        config.reminders.sink = SinkChoice::Desktop;
        config.sync.poll_interval_secs = 60;
        config.sync.backoff_initial_secs = 10;
        config.sync.backoff_max_secs = 600;
        config.ui.due_soon_days = 14;
        config.ui.upcoming_days = 10;
        config.ui.review_window_short_days = 14;
        config.ui.review_window_long_days = 60;
        config.ui.timer_preset_mins = vec![2, 5, 15, 30];
        config.reminders.snooze_postpone_mins = 30;
        config.reminders.snooze_spans_mins = vec![30, 120, 1440];
        config.reminders.alarm_window_snooze_mins = 15;
        config.web.token = Some("sekrit-token".into());
        config.focus.enabled = true;
        config.focus.work_mins = 50;
        config.focus.break_mins = 10;
        config.focus.chain = true;
        config.focus.long_break_mins = 20;
        config.focus.long_break_every = 6;
        config.focus.notify = false;

        let snapshot = resolve_settings_snapshot(
            &config,
            &config.settings_snapshot(),
            &taskboard_domain::RoamingSettings::default(),
        );

        assert_eq!(
            snapshot.day_start_time,
            chrono::NaiveTime::from_hms_opt(5, 30, 0).expect("t")
        );
        assert!(!snapshot.reminders_enabled);
        assert_eq!(snapshot.reminder_tick_secs, 45);
        assert_eq!(snapshot.reminder_before, "10m");
        assert_eq!(
            snapshot.reminder_sink,
            taskboard_ui_slint::requests::ReminderSink::Desktop
        );
        assert_eq!(snapshot.poll_interval_secs, 60);
        assert_eq!(snapshot.backoff_initial_secs, 10);
        assert_eq!(snapshot.backoff_max_secs, 600);
        assert_eq!(snapshot.due_soon_days, 14);
        assert_eq!(snapshot.upcoming_days, 10);
        assert_eq!(snapshot.review_window_short_days, 14);
        assert_eq!(snapshot.review_window_long_days, 60);
        assert_eq!(snapshot.snooze_postpone_mins, 30);
        assert_eq!(snapshot.snooze_spans_mins, vec![30, 120, 1440]);
        assert_eq!(snapshot.alarm_window_snooze_mins, 15);
        assert_eq!(snapshot.timer_preset_mins, vec![2, 5, 15, 30]);
        assert!(snapshot.focus_enabled);
        assert_eq!(snapshot.focus_work_mins, 50);
        assert_eq!(snapshot.focus_break_mins, 10);
        assert!(snapshot.focus_chain);
        assert_eq!(snapshot.focus_long_break_mins, 20);
        assert_eq!(snapshot.focus_long_break_every, 6);
        assert!(!snapshot.focus_notify);

        // The apply map rides the registry (the verdicts test below;
        // the size tracks the registry — #1051 added files_sync.poll_secs).
        assert_eq!(snapshot.applies.len(), 26);

        // The env set: no env overrides over the empty fixture file.
        assert!(snapshot.env_overridden.is_empty());

        // The facts: the fenced subtrees are Live, everything else
        // OnRestart; the secret-adjacent value renders presence only.
        let find = |key| {
            snapshot
                .facts
                .iter()
                .find(|fact| fact.key == key)
                .unwrap_or_else(|| panic!("{key} is in the facts"))
                .clone()
        };
        assert_eq!(find("ui.stack_widths").apply, SectionApply::Live);
        assert_eq!(find("ui.window_geometry").apply, SectionApply::Live);
        assert_eq!(find("app.mode").apply, SectionApply::OnRestart);
        assert_eq!(find("web.token").value, "true", "presence, never the value");
        assert!(!format!("{snapshot:?}").contains("sekrit-token"));
        // The promoted keys left the facts (D-FS2): a key renders
        // exactly once, never both editable and read-only.
        for key in ["focus.enabled", "focus.work_mins", "focus.break_mins"] {
            assert!(
                snapshot.facts.iter().all(|fact| fact.key != key),
                "{key} is an editable row, not a fact"
            );
        }

        // S-2: the set + snapshot travel to UiSettings structurally.
        let settings = taskboard_ui_slint::UiSettings {
            general: snapshot.clone(),
            ..taskboard_ui_slint::UiSettings::default()
        };
        assert_eq!(settings.general, snapshot);
    }

    /// The snapshot's verdicts are the registry's verdicts (the
    /// exhaustiveness rides the lattice test below).
    #[test]
    fn the_snapshot_applies_carry_the_registry_verdicts() {
        let snapshot = crate::ui::settings_snapshot_from_config(&{
            let mut config = crate::config::AppConfig::default();
            config.storage.db_path = Some(std::path::PathBuf::from("/tmp/x.db"));
            config.validate().expect("valid");
            config
        });
        for key in [
            "preferences.day_start_time",
            "reminders.enabled",
            "reminders.tick_secs",
            "reminders.default_before",
            "sync.poll_interval_secs",
            "sync.backoff_initial_secs",
            "sync.backoff_max_secs",
            "files_sync.poll_secs",
            "ui.due_soon_days",
            "focus.work_mins",
            "focus.break_mins",
            "focus.chain",
            "focus.long_break_mins",
            "focus.long_break_every",
        ] {
            assert_eq!(
                snapshot.applies.get(key).map(|a| a.apply),
                Some(SectionApply::Live),
                "{key} applies live"
            );
        }
        // The ruling-66a trio (#1768): converted to Live — the boot
        // arcs consult the published snapshot per event.
        for key in ["reminders.sink", "focus.enabled", "focus.notify"] {
            assert_eq!(
                snapshot.applies.get(key).map(|a| a.apply),
                Some(SectionApply::Live),
                "{key} applies live (ruling 66a)"
            );
        }
        // The remaining OnRestart editable set: the files-sync spawn /
        // binding boot decisions (fenced to #1771).
        for key in ["files_sync.enabled", "files_sync.anchor"] {
            assert_eq!(
                snapshot.applies.get(key).map(|a| a.apply),
                Some(SectionApply::OnRestart),
                "{key} applies at restart (justified)"
            );
        }
    }

    /// The registry's enforcement (round-5 chunk 5, D-5.6): every
    /// `OnRestart` entry carries a written justification — an
    /// unjustified restart badge is the pretend-decision this test
    /// refuses.
    #[test]
    fn every_on_restart_registry_entry_is_justified() {
        for (key, semantics) in settings_apply_registry() {
            match semantics.apply {
                SectionApply::Live => {}
                SectionApply::OnRestart => assert!(
                    !semantics.justification.trim().is_empty(),
                    "{key} is OnRestart without a justification"
                ),
            }
        }
    }

    /// The registry covers exactly the editor's field lattice plus
    /// the Files row's second key: a key added to the editor without
    /// a registry entry — or a registry key the editor never writes —
    /// fails here. `files_sync.anchor` has no `Field` variant (the
    /// row's lattice keys off the row, round-6 D-6.6), so it is
    /// listed explicitly. #1083's editor Field landed (the
    /// small-gated journeys plan W-6/R-4), so the `poll_secs`
    /// exception has retired: `editor_field_keys` carries the key.
    #[test]
    fn the_registry_covers_exactly_the_editor_field_lattice() {
        let registry: std::collections::BTreeSet<&'static str> =
            settings_apply_registry().into_keys().collect();
        let mut expected = crate::ui_requests::editor_field_keys();
        assert!(
            expected.insert("files_sync.anchor"),
            "the anchor key is not an editor Field — listed once, here"
        );
        assert_eq!(registry, expected);
    }

    /// `every_roaming_setting_has_an_editor_seam` (the #701 UI
    /// chunk's guard, D-c10; Decision 24): every roam-set name covers
    /// only dotted keys that are editor Field lattice keys — a future
    /// roamer added without an editor seam fails here first (the
    /// read-only landing can never happen silently; the pin-the-list
    /// discipline's UI-twin).
    #[test]
    fn every_roaming_setting_has_an_editor_seam() {
        let editor_keys = crate::ui_requests::editor_field_keys();
        for name in taskboard_domain::ROAMING_SETTING_NAMES {
            let dotted = roam_dotted_keys(name);
            assert!(!dotted.is_empty(), "{name} covers no dotted config key");
            for key in dotted {
                assert!(
                    editor_keys.contains(key),
                    "{name}'s dotted key {key} has no editor seam — a roamer cannot land read-only (Decision 24)"
                );
            }
        }
    }

    /// The merge vocabulary's dotted-key bridge is total and
    /// unambiguous: every roam-set name covers at least one dotted
    /// config key, the dotted sets are pairwise disjoint (a dotted key
    /// maps back to exactly one roam name), and the inverse walk
    /// round-trips. A future roamer without a dotted-key arm fails
    /// here — the same pin-the-list discipline the domain exact-list
    /// test uses, at the config layer's side of the bridge.
    #[test]
    fn the_roam_dotted_lattice_covers_the_roam_set() {
        let mut seen: std::collections::BTreeMap<&'static str, &'static str> =
            std::collections::BTreeMap::new();
        for name in taskboard_domain::ROAMING_SETTING_NAMES {
            let dotted = roam_dotted_keys(name);
            assert!(!dotted.is_empty(), "{name} covers no dotted config key");
            for key in dotted {
                assert_eq!(
                    roam_key_of_dotted(key),
                    Some(*name),
                    "{key} must round-trip to {name}"
                );
                assert!(
                    seen.insert(key, name).is_none(),
                    "{key} is claimed twice: {name} and {}",
                    seen[key]
                );
            }
        }
    }

    // ---- the #701 roaming merge (US-1/US-3/US-6) ------------------

    /// `us1_s1_merge_fills_unset_keys_from_roaming_home` (US-1 AC-1):
    /// a fresh device boots with a roaming row for an unset key — the
    /// boot merge fills the key from the home *before the engine's
    /// first publish*, and the merged seed's posture folds
    /// roaming-only.
    #[tokio::test]
    async fn us1_s1_merge_fills_unset_keys_from_roaming_home() {
        let (dir, _path, config) = crate::test_support::roam_boot_fixture(
            "us1s1",
            "[reminders]\ntick_secs = 30\n",
            Some(taskboard_domain::RoamingSettingRow {
                value: taskboard_domain::RoamingSettingValue::DayStartTime(
                    chrono::NaiveTime::from_hms_opt(5, 30, 0).expect("time"),
                ),
                clock: crate::test_support::roam_ts(1_000),
            }),
        )
        .await;
        let app = crate::bootstrap::bootstrap_in(
            config,
            crate::test_support::refusing_store(),
            Arc::new(crate::notifications::LogSink),
            crate::bootstrap::BootIdentity::At(dir.path().to_path_buf()),
            crate::ui::FrontendPosture::Headless,
        )
        .await
        .expect("the merged boot");
        let published = app.engine.shared_state().load();
        assert_eq!(
            published.settings.day_start_time,
            chrono::NaiveTime::from_hms_opt(5, 30, 0).expect("time"),
            "the roaming value fills the unset key at boot"
        );
        assert_eq!(
            published.settings.roaming_postures.get("day_start_time"),
            Some(&taskboard_domain::RoamingPosture::RoamingOnly),
            "the fill's posture is roaming-only"
        );
        app.shutdown().await;
    }

    /// `us1_s2_merge_failure_keeps_last_known_good_snapshot` (US-1/S2's
    /// escape): the merge pass's own read fails (I/O at the overlay
    /// read — the source path is a directory) and the boot continues
    /// with config-only values — the seeded home contributes nothing,
    /// no half-read merge exists.
    #[tokio::test]
    async fn us1_s2_merge_failure_keeps_last_known_good_snapshot() {
        let (dir, _path, mut config) = crate::test_support::roam_boot_fixture(
            "us1s2",
            "[reminders]\ntick_secs = 30\n",
            Some(taskboard_domain::RoamingSettingRow {
                value: taskboard_domain::RoamingSettingValue::DayStartTime(
                    chrono::NaiveTime::from_hms_opt(5, 30, 0).expect("time"),
                ),
                clock: crate::test_support::roam_ts(1_000),
            }),
        )
        .await;
        // The merge pass's own read: the source path is a directory —
        // the document read refuses, the inputs gather returns None.
        assert!(
            roaming_merge_inputs(Some(dir.path())).is_none(),
            "a failed overlay read contributes nothing"
        );
        // The boot fallback: the config-only seed stands.
        config.source_path = Some(dir.path().to_path_buf());
        let app = crate::bootstrap::bootstrap_in(
            config,
            crate::test_support::refusing_store(),
            Arc::new(crate::notifications::LogSink),
            crate::bootstrap::BootIdentity::At(dir.path().to_path_buf()),
            crate::ui::FrontendPosture::Headless,
        )
        .await
        .expect("the boot continues");
        let published = app.engine.shared_state().load();
        assert_eq!(
            published.settings.day_start_time,
            chrono::NaiveTime::MIN,
            "the config-only seed stands through the failed pass"
        );
        assert!(
            published.settings.roaming_postures.is_empty(),
            "no merge ran, no postures exist"
        );
        app.shutdown().await;
    }

    /// `us3_s1_explicit_toml_key_wins_and_marks_both_present` (US-3
    /// AC-1): where the config layer and a roaming row both exist, the
    /// config value runs (device-authoritative) and the posture is
    /// both-present — `differs` naming the divergence the UI surfaces.
    #[test]
    fn us3_s1_explicit_toml_key_wins_and_marks_both_present() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("taskboard.toml");
        std::fs::write(&path, "[ui]\ndue_soon_days = 4\n").expect("seed config");
        let inputs = roaming_merge_inputs(Some(&path)).expect("the inputs gather");
        let mut config = crate::config::AppConfig::default();
        config.storage.db_path = Some(dir.path().join("taskboard.db"));
        config.validate().expect("valid");
        let base = config.settings_snapshot();
        let row = |days: u32| taskboard_domain::RoamingSettingRow {
            value: taskboard_domain::RoamingSettingValue::DueSoonDays(
                taskboard_domain::DueSoonDays::new(days).expect("in range"),
            ),
            clock: crate::test_support::roam_ts(1_000),
        };
        let mut home = taskboard_domain::RoamingSettings::default();
        home.0.insert("due_soon_days".to_owned(), row(7));
        let merged = taskboard_domain::merge_roaming_settings(
            &base,
            &inputs.explicit,
            &home,
            &inputs.env_locked,
        );
        assert_eq!(
            merged.due_soon_days,
            taskboard_domain::DueSoonDays::new(4).expect("in range"),
            "the explicit toml value wins"
        );
        assert_eq!(
            merged.roaming_postures.get("due_soon_days"),
            Some(&taskboard_domain::RoamingPosture::BothPresent { differs: true }),
            "the divergence is the badge's fact"
        );
        // The converged shape: the home holds the published local value.
        home.0.insert("due_soon_days".to_owned(), row(4));
        let merged = taskboard_domain::merge_roaming_settings(
            &base,
            &inputs.explicit,
            &home,
            &inputs.env_locked,
        );
        assert_eq!(
            merged.roaming_postures.get("due_soon_days"),
            Some(&taskboard_domain::RoamingPosture::BothPresent { differs: false }),
            "a local write's same-pass publish converges the posture"
        );
    }

    /// `us3_s2_env_layer_wins_above_the_merge` (US-3 AC-2): an
    /// env-overridden key keeps the env value above whatever the merge
    /// fills beneath it — the env-locked roam names ride the merge
    /// inputs (derived from the config layer's own env diff), and the
    /// posture still folds beneath the env layer.
    #[test]
    fn us3_s2_env_layer_wins_above_the_merge() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("taskboard.toml");
        std::fs::write(&path, "[ui]\ndue_soon_days = 4\n").expect("seed config");
        let inputs = roaming_merge_inputs(Some(&path)).expect("the inputs gather");
        // The env layer pins the key: the roam name derives from the
        // dotted key the env diff carries.
        assert_eq!(
            crate::ui::roam_key_of_dotted("ui.due_soon_days"),
            Some("due_soon_days"),
            "the env diff's dotted key derives the roam name"
        );
        let mut config = crate::config::AppConfig::default();
        config.storage.db_path = Some(dir.path().join("taskboard.db"));
        // The env value stands in the base mint (the env layer above).
        config.ui.due_soon_days = 10;
        config.validate().expect("valid");
        let base = config.settings_snapshot();
        let mut home = taskboard_domain::RoamingSettings::default();
        home.0.insert(
            "due_soon_days".to_owned(),
            taskboard_domain::RoamingSettingRow {
                value: taskboard_domain::RoamingSettingValue::DueSoonDays(
                    taskboard_domain::DueSoonDays::new(7).expect("in range"),
                ),
                clock: crate::test_support::roam_ts(1_000),
            },
        );
        let mut locked = inputs.env_locked;
        locked.insert("due_soon_days".to_owned());
        let merged =
            taskboard_domain::merge_roaming_settings(&base, &inputs.explicit, &home, &locked);
        assert_eq!(
            merged.due_soon_days,
            taskboard_domain::DueSoonDays::new(10).expect("in range"),
            "the env value wins the effective run"
        );
        assert_eq!(
            merged.roaming_postures.get("due_soon_days"),
            Some(&taskboard_domain::RoamingPosture::BothPresent { differs: true }),
            "the config/roaming divergence beneath the env layer still folds"
        );
    }

    /// `us6_s1_kiosk_merge_is_platform_invariant` (US-6 AC-1): the
    /// merge is the same function for every `app.mode` — identical
    /// config layers over identical homes merge to identical effective
    /// snapshots whether the file says kiosk or desktop.
    #[test]
    fn us6_s1_kiosk_merge_is_platform_invariant() {
        let dir = tempfile::tempdir().expect("tempdir");
        let home = taskboard_domain::RoamingSettings::default();
        let mut merged = std::collections::BTreeMap::new();
        for (tag, mode) in [("kiosk", "kiosk"), ("desktop", "desktop")] {
            let path = dir.path().join(format!("taskboard-{tag}.toml"));
            std::fs::write(
                &path,
                format!("[app]\nmode = \"{mode}\"\n[ui]\ndue_soon_days = 3\n"),
            )
            .expect("seed config");
            let inputs = roaming_merge_inputs(Some(&path)).expect("the inputs gather");
            let mut config = crate::config::AppConfig::default();
            config.storage.db_path = Some(dir.path().join("taskboard.db"));
            config.validate().expect("valid");
            merged.insert(
                tag,
                taskboard_domain::merge_roaming_settings(
                    &config.settings_snapshot(),
                    &inputs.explicit,
                    &home,
                    &inputs.env_locked,
                ),
            );
        }
        let kiosk = merged.remove("kiosk").expect("the kiosk merge minted");
        let desktop = merged.remove("desktop").expect("the desktop merge minted");
        assert_eq!(
            kiosk, desktop,
            "the merge is platform-invariant: one fold, every mode"
        );
        assert_eq!(
            kiosk.roaming_postures.get("due_soon_days"),
            Some(&taskboard_domain::RoamingPosture::LocalOnly),
            "the roam-less file folds local-only on both platforms"
        );
    }

    /// `us4_s2_facts_carry_the_roaming_posture` (US-4/S2, W-5): the
    /// facts producer's roam-set rows carry the typed merge posture —
    /// an enum, never label text — and the `focus_timing` posture rides
    /// all four focus minute rows. The inventory rows (outside the
    /// roam-set) carry no posture cell (absence is the dash).
    #[test]
    fn us4_s2_facts_carry_the_roaming_posture() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("taskboard.toml");
        std::fs::write(&path, "[ui]\ndue_soon_days = 4\n[focus]\nwork_mins = 50\n")
            .expect("seed config");
        let mut config = crate::config::AppConfig::default();
        config.storage.db_path = Some(dir.path().join("taskboard.db"));
        config.validate().expect("valid");
        let mut home = taskboard_domain::RoamingSettings::default();
        home.0.insert(
            "due_soon_days".to_owned(),
            taskboard_domain::RoamingSettingRow {
                value: taskboard_domain::RoamingSettingValue::DueSoonDays(
                    taskboard_domain::DueSoonDays::new(7).expect("in range"),
                ),
                clock: crate::test_support::roam_ts(1_000),
            },
        );
        let rows = settings_roaming_facts(&config, Some(&path), &home);
        // Both present: the explicit toml value over the fleet row.
        let due = rows
            .iter()
            .find(|row| row.key == "ui.due_soon_days")
            .expect("the due_soon row exists");
        assert_eq!(
            due.roaming,
            Some(taskboard_domain::RoamingPosture::BothPresent { differs: true }),
            "the divergence folds the typed enum"
        );
        assert!(!due.env_locked, "no env override in this fixture");
        // Roaming only: the unset key fills from the fleet row — here
        // no row exists, so the explicit-less keys fold local-only.
        let day = rows
            .iter()
            .find(|row| row.key == "preferences.day_start_time")
            .expect("the day_start row exists");
        assert_eq!(
            day.roaming,
            Some(taskboard_domain::RoamingPosture::LocalOnly)
        );
        // The one many-to-one arm: the focus_timing posture rides all
        // four focus minute rows.
        for key in [
            "focus.work_mins",
            "focus.break_mins",
            "focus.long_break_mins",
            "focus.long_break_every",
        ] {
            let row = rows
                .iter()
                .find(|row| row.key == key)
                .expect("the focus row exists");
            assert_eq!(
                row.roaming,
                Some(taskboard_domain::RoamingPosture::LocalOnly),
                "{key} folds the shared focus_timing posture"
            );
        }
        // The posture set is exactly the roam set's dotted keys.
        let keys: std::collections::BTreeSet<&str> =
            rows.iter().map(|row| row.key.as_str()).collect();
        let expected: std::collections::BTreeSet<&str> = taskboard_domain::ROAMING_SETTING_NAMES
            .iter()
            .flat_map(|name| roam_dotted_keys(name).iter().copied())
            .collect();
        assert_eq!(keys, expected, "one posture row per roam dotted key");
    }

    /// The focus-timing fleet value's display form (ruling 2026-12-19,
    /// Decision 42, #2003): the one producer's `focus_timing` arm carries
    /// all four durations in the settings view's field order (work /
    /// break / long break / every-N blocks) — the old machine
    /// placeholder form carries no digits at all, so the digit runs'
    /// equality is the structural pin (never the wording).
    #[test]
    fn the_focus_timing_fleet_value_displays_the_four_durations() {
        let runs = |display: &str| -> Vec<u64> {
            let mut runs = Vec::new();
            let mut current: Option<u64> = None;
            for ch in display.chars() {
                if let Some(digit) = ch.to_digit(10) {
                    current = Some(current.unwrap_or(0) * 10 + u64::from(digit));
                } else if let Some(run) = current.take() {
                    runs.push(run);
                }
            }
            if let Some(run) = current {
                runs.push(run);
            }
            runs
        };
        let timing = taskboard_domain::focus::FocusTiming::try_new(
            chrono::TimeDelta::try_minutes(25).expect("positive"),
            chrono::TimeDelta::try_minutes(5).expect("positive"),
            chrono::TimeDelta::try_minutes(15).expect("positive"),
            4,
        )
        .expect("the valid timing");
        let minted = roam_value_display(&taskboard_domain::RoamingSettingValue::FocusTiming(Some(
            timing,
        )));
        assert_eq!(
            runs(&minted),
            [25, 5, 15, 4],
            "the minted form carries the four durations in the view's field order"
        );
        let absent = roam_value_display(&taskboard_domain::RoamingSettingValue::FocusTiming(None));
        assert!(
            runs(&absent).is_empty(),
            "the absent form carries no duration values"
        );
    }

    /// `the_ui_snapshot_carries_the_roaming_divergence_map` (the #701
    /// UI chunk's data lane): the UI lane's snapshot mint copies the
    /// published postures verbatim (an enum end to end, never label
    /// text), is total over the roam set whenever the published
    /// snapshot carries postures (the merge mints them), mints each
    /// fleet-value display form by the one producer's rules, and the
    /// engine-less boot mint carries the empty map (the quiet class
    /// everywhere).
    #[test]
    fn the_ui_snapshot_carries_the_roaming_divergence_map() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("taskboard.toml");
        std::fs::write(&path, "[ui]\ndue_soon_days = 4\n").expect("seed config");
        let inputs = roaming_merge_inputs(Some(&path)).expect("the inputs gather");
        let mut config = crate::config::AppConfig::default();
        config.storage.db_path = Some(dir.path().join("taskboard.db"));
        config.validate().expect("valid");
        let base = config.settings_snapshot();
        let row = |value| taskboard_domain::RoamingSettingRow {
            value,
            clock: crate::test_support::roam_ts(1_000),
        };
        let mut home = taskboard_domain::RoamingSettings::default();
        home.0.insert(
            "due_soon_days".to_owned(),
            row(taskboard_domain::RoamingSettingValue::DueSoonDays(
                taskboard_domain::DueSoonDays::new(7).expect("in range"),
            )),
        );
        home.0.insert(
            "day_start_time".to_owned(),
            row(taskboard_domain::RoamingSettingValue::DayStartTime(
                chrono::NaiveTime::from_hms_opt(8, 30, 0).expect("time"),
            )),
        );
        let merged = taskboard_domain::merge_roaming_settings(
            &base,
            &inputs.explicit,
            &home,
            &inputs.env_locked,
        );
        let snapshot = settings_snapshot_from_domain(&config, &merged, &home);
        // Total over the roam set: one divergence entry per name.
        assert_eq!(
            snapshot.roaming.len(),
            taskboard_domain::ROAMING_SETTING_NAMES.len(),
            "the divergence map is total over the roam set"
        );
        for name in taskboard_domain::ROAMING_SETTING_NAMES {
            assert_eq!(
                snapshot.roaming.get(*name).map(|d| &d.posture),
                merged.roaming_postures.get(*name),
                "{name}'s posture copies the published fold verbatim"
            );
        }
        // The fold's postures, spot-checked as the merge mints them.
        assert_eq!(
            snapshot.roaming["due_soon_days"].posture,
            taskboard_domain::RoamingPosture::BothPresent { differs: true },
            "the explicit toml value over the fleet row folds both-present/differing"
        );
        assert_eq!(
            snapshot.roaming["day_start_time"].posture,
            taskboard_domain::RoamingPosture::RoamingOnly,
            "the unset key filled from the home folds roaming-only"
        );
        assert_eq!(
            snapshot.roaming["reminders_enabled"].posture,
            taskboard_domain::RoamingPosture::LocalOnly,
            "the untouched key folds local-only"
        );
        // The fleet display form mints by the one producer's rules
        // (the day_start clock form; the scalar's count form).
        assert_eq!(snapshot.roaming["day_start_time"].fleet_value, "08:30");
        assert_eq!(snapshot.roaming["due_soon_days"].fleet_value, "7");
        // The engine-less boot mint: the empty map.
        let boot = settings_snapshot_from_config(&config);
        assert!(
            boot.roaming.is_empty(),
            "the engine-less mint carries no divergence map"
        );
    }

    /// The divergence entry's local half (ruling 2026-12-19, Decision
    /// 56, #2036): both caption halves mint at the one site by the one
    /// producer — for every roam-set key, a config value equal to the
    /// home row's value renders the two halves byte-identical (the
    /// never-drift wiring pin; the forms' shapes are pinned at the UI
    /// fold and by Decision 42's test, never here by wording).
    #[test]
    fn the_divergence_local_half_mints_by_the_one_producer() {
        let dir = tempfile::tempdir().expect("tempdir");
        let mut config = crate::config::AppConfig::default();
        config.storage.db_path = Some(dir.path().join("taskboard.db"));
        config.validate().expect("valid");
        let mut home = taskboard_domain::RoamingSettings::default();
        let clock = crate::test_support::roam_ts(1_000);
        for name in taskboard_domain::ROAMING_SETTING_NAMES {
            let value = mint_roam_value(&config, name).expect("the default config mints every key");
            home.0.insert(
                (*name).to_owned(),
                taskboard_domain::RoamingSettingRow { value, clock },
            );
        }
        let mut published = config.settings_snapshot();
        for name in taskboard_domain::ROAMING_SETTING_NAMES {
            published.roaming_postures.insert(
                (*name).to_owned(),
                taskboard_domain::RoamingPosture::BothPresent { differs: false },
            );
        }
        let snapshot = settings_snapshot_from_domain(&config, &published, &home);
        assert_eq!(
            snapshot.roaming.len(),
            taskboard_domain::ROAMING_SETTING_NAMES.len(),
            "the divergence map is total over the roam set"
        );
        for name in taskboard_domain::ROAMING_SETTING_NAMES {
            let entry = snapshot
                .roaming
                .get(*name)
                .expect("total over the roam set");
            assert_eq!(
                entry.posture,
                taskboard_domain::RoamingPosture::BothPresent { differs: false },
                "{name}: the equal-value fixture folds converged"
            );
            assert_eq!(
                entry.local_value, entry.fleet_value,
                "{name}: both caption halves mint by the one producer"
            );
            assert!(
                !entry.local_value.is_empty(),
                "{name}: the display halves are non-empty over a mintable config"
            );
        }
    }

    // ---- the #701 publish path (US-7) ------------------------------

    /// `us7_s1_local_roam_set_write_stamps_and_publishes` (US-7 AC-1):
    /// a local write of a roam-set key through the settings write port
    /// stamps a fresh clock (the injected seam — never the wall clock)
    /// and dispatches `PublishRoamingSetting`; the engine folds the
    /// per-key LWW, and the published state carries the merged
    /// effective snapshot.
    #[tokio::test]
    async fn us7_s1_local_roam_set_write_stamps_and_publishes() {
        let fixture = crate::test_support::standalone_boot_fixture("publish").await;
        let (path, app) = (fixture.config_path.clone(), fixture.app);
        let clock = taskboard_domain::test_support::FrozenClock::from_secs(7_000);
        let locked = std::collections::BTreeSet::new();
        let outcome = crate::ui_requests::run_settings_write(
            &path,
            &locked,
            &["ui.due_soon_days"],
            |p| crate::settings_overlay::set_due_soon_days(p, 7),
            Some(&app.engine),
            &clock,
        )
        .await
        .expect("the write lands");
        assert_eq!(outcome.apply, crate::ui_requests::LiveApply::Applied);
        let published = app.engine.shared_state().load();
        assert_eq!(
            published.settings.due_soon_days.get(),
            7,
            "the merged effective snapshot applied"
        );
        let row = published
            .roaming
            .0
            .get("due_soon_days")
            .expect("the write published");
        assert_eq!(
            row.value,
            taskboard_domain::RoamingSettingValue::DueSoonDays(
                taskboard_domain::DueSoonDays::new(7).expect("in range")
            )
        );
        assert_eq!(
            row.clock,
            clock.instant(),
            "the write port stamped the injected clock's instant"
        );
        app.shutdown().await;
    }

    /// `us7_s2_publish_offline_persists_and_forwards_next_cycle` (US-7
    /// AC-2): the publish persists into the local home immediately —
    /// the storage batch commits regardless of connectivity (the
    /// fixture runs no sync actor at all; the offline extreme) — and
    /// the row rides the landed store-and-forward posture to the
    /// transport's next cycle (no new queue). The persisted read-back
    /// through a fresh open of the same store is the commit proof.
    #[tokio::test]
    async fn us7_s2_publish_offline_persists_and_forwards_next_cycle() {
        use taskboard_domain::StateRepository as _;
        let fixture = crate::test_support::standalone_boot_fixture("offline").await;
        let (path, app) = (fixture.config_path.clone(), fixture.app);
        let clock = taskboard_domain::test_support::FrozenClock::from_secs(7_100);
        let locked = std::collections::BTreeSet::new();
        crate::ui_requests::run_settings_write(
            &path,
            &locked,
            &["ui.due_soon_days"],
            |p| crate::settings_overlay::set_due_soon_days(p, 9),
            Some(&app.engine),
            &clock,
        )
        .await
        .expect("the write lands");
        // The persisted home, read back through a fresh open of the
        // same store (the offline extreme: nothing forwards anywhere).
        let db_path = app.config.storage.db_path.clone().expect("the fixture db");
        let repo = taskboard_storage_sqlite::open(
            db_path,
            taskboard_domain::ConnectorId::from_kebab(crate::connectors::DEFAULT_CONNECTOR_NAME)
                .expect("the default connector name is kebab"),
        )
        .await
        .expect("the persisted store reopens");
        let state = repo.load().await.expect("the persisted state loads");
        let row = state
            .roaming
            .0
            .get("due_soon_days")
            .expect("the publish persisted locally");
        assert_eq!(
            row.value,
            taskboard_domain::RoamingSettingValue::DueSoonDays(
                taskboard_domain::DueSoonDays::new(9).expect("in range")
            )
        );
        assert_eq!(
            row.clock,
            clock.instant(),
            "the persisted row carries the write port's stamp"
        );
        app.shutdown().await;
    }

    /// `us7_s4_equal_value_publish_is_a_silent_no_op` (US-7 AC-4): a
    /// write whose value equals the current roaming row stamps and
    /// dispatches, and the engine's per-key LWW fold makes it the
    /// silent no-op — no batch lands, the row keeps its clock, nothing
    /// publishes beyond the fold's skip.
    #[tokio::test]
    async fn us7_s4_equal_value_publish_is_a_silent_no_op() {
        let fixture = crate::test_support::standalone_boot_fixture("equal").await;
        let (path, app) = (fixture.config_path.clone(), fixture.app);
        let clock = taskboard_domain::test_support::ManualClock::from_secs(7_000);
        let locked = std::collections::BTreeSet::new();
        let write = |mins: u32| {
            crate::ui_requests::run_settings_write(
                &path,
                &locked,
                &["ui.due_soon_days"],
                move |p| crate::settings_overlay::set_due_soon_days(p, mins),
                Some(&app.engine),
                &clock,
            )
        };
        write(7).await.expect("the first write lands");
        let first = app.engine.shared_state().load().roaming.0["due_soon_days"].clock;
        assert_eq!(
            first,
            crate::test_support::roam_ts(7_000),
            "the first write stamped the hand-driven clock's cell"
        );

        // The equal-value write: stamped at the later instant,
        // dispatched — and the fold skips it (the row keeps the first
        // clock; a batch would have advanced it).
        clock.advance_secs(100);
        write(7).await.expect("the equal write lands");
        let second = app.engine.shared_state().load().roaming.0["due_soon_days"].clock;
        assert_eq!(
            second, first,
            "the equal-value publish was the fold's silent no-op"
        );
        app.shutdown().await;
    }

    /// `us2_s2_changed_roaming_home_remerges_and_applies` (US-2/S1–S2):
    /// a changed roaming home re-merges and applies live — one
    /// `UpdateSettings` application, no restart — and the posture folds
    /// roaming-only for the filled key. Drives the re-merge observer
    /// actor (`settings_merge::run`) through the crate seam; the plan's
    /// nomination homes this test beside the other app-lane merge
    /// journeys.
    #[tokio::test]
    async fn us2_s2_changed_roaming_home_remerges_and_applies() {
        let fixture = crate::test_support::standalone_boot_fixture("remerge").await;
        let (path, app) = (fixture.config_path.clone(), fixture.app);
        let handle = crate::settings_merge::spawn(&app.system, &app.engine, path);

        // A fleet-shaped home change: the row lands through the
        // engine's publish arm (the ingest arm's home mutation, driven
        // through the public surface — the receive side is the
        // engine suite's own subject).
        app.engine
            .execute(taskboard_domain::StateCommand::PublishRoamingSetting {
                value: taskboard_domain::RoamingSettingValue::DayStartTime(
                    chrono::NaiveTime::from_hms_opt(5, 30, 0).expect("time"),
                ),
                clock: crate::test_support::roam_ts(4_000),
            })
            .await
            .expect("the home row lands");

        // The observer applies the merged snapshot: the published
        // settings carry the filled key. Bounded, deterministic polling
        // (yield-only — never a sleep): a miss is this test's honest
        // failure.
        let mut applied = false;
        for _ in 0..2_000 {
            tokio::task::yield_now().await;
            let published = app.engine.shared_state().load();
            if published.settings.day_start_time
                == chrono::NaiveTime::from_hms_opt(5, 30, 0).expect("time")
            {
                assert_eq!(
                    published.settings.roaming_postures.get("day_start_time"),
                    Some(&taskboard_domain::RoamingPosture::RoamingOnly),
                    "the fill's posture is roaming-only"
                );
                applied = true;
                break;
            }
        }
        assert!(applied, "the changed home re-merged and applied");

        // Shutdown ordering: the graceful broadcast ends the actor.
        app.system
            .send(taskboard_domain::SystemEvent::Shutdown)
            .expect("the actor subscribes");
        tokio::time::timeout(std::time::Duration::from_secs(5), handle)
            .await
            .expect("the actor ended on Shutdown")
            .expect("the observer task joined cleanly");
        app.shutdown().await;
    }

    /// The bare-desktop session boot's foreign-edit journey (#1998):
    /// `boot_desktop_core` spawns the config actor pair, so a foreign
    /// config-file edit folds live — the `ConfigReload` outcome is
    /// `Applied`, the merged effective snapshot applies, and the home
    /// row publishes — without a restart. Deliberately no journey
    /// token in the name (an extra `us7_s1_*` fn in this file could
    /// flip the 2026-12-16 consumption plan's US-7/S1 row AMBIGUOUS
    /// under the ux-coverage gate's k-candidate rule; the step is
    /// already bound to `config_watcher`'s `us7_s1`). No exact-stamp
    /// assertion: this journey runs the actor's `SystemClock`; stamp
    /// exactness stays pinned at `us7_s1` with `FrozenClock` (one
    /// behaviour, one test, lowest layer).
    #[tokio::test]
    async fn desktop_session_boot_folds_a_foreign_config_edit_and_publishes_live() {
        // Dated pin: the ambient gate (`clean_ambient`'s doc, #1113).
        if !crate::test_support::clean_ambient() {
            return;
        }
        // The `standalone_boot_fixture` construction, hand-built (the
        // entry under test is `boot_desktop_core`, not the fixture's
        // `bootstrap_in` path): a tempdir config file seeded roam-less.
        let dir = tempfile::tempdir().expect("tempdir");
        let config_path = dir.path().join("taskboard-desktop.toml");
        std::fs::write(&config_path, "[reminders]\ntick_secs = 30\n").expect("seed config");
        let mut config = crate::config::AppConfig::default();
        config.storage.db_path = Some(dir.path().join("taskboard.db"));
        config.sync.backend = Some(crate::config::SyncBackend::Standalone);
        // The config came from this file: the boot merge reads the roam
        // set's explicit keys from the decode's own provenance.
        config.source_path = Some(config_path.clone());
        config.validate().expect("config valid");

        let core = boot_desktop_core(
            config,
            config_path.clone(),
            crate::bootstrap::BootIdentity::At(dir.path().to_owned()),
        )
        .await
        .expect("the desktop core booted");
        // Subscribe before the edit: no event is missed.
        let mut reloads = core.app.system.subscribe();
        // One scheduler turn: the just-spawned watcher's first poll
        // runs its boot-decode memory seed synchronously (`run`'s
        // head). The foreign edit below must land strictly after that
        // seed — the pass diffs against it — or the publish leg sees
        // no delta (the current-thread test runtime would otherwise
        // defer the seed past the edit).
        tokio::task::yield_now().await;

        // The foreign edit: a roam-set key appears in the file; the
        // real inotify bridge + quiet window run for real.
        crate::test_support::stage_foreign_config_edit(&config_path);

        // The reload lands inside a real-time budget (an OS-timed
        // delivery; a miss fails the test honestly — the `us1_s1`
        // real-time-budget precedent).
        let outcome = tokio::time::timeout(std::time::Duration::from_secs(30), async {
            loop {
                match reloads.recv().await {
                    Ok(taskboard_domain::SystemEvent::ConfigReload(outcome)) => break outcome,
                    Ok(_) | Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {}
                    Err(tokio::sync::broadcast::error::RecvError::Closed) => {
                        panic!("the system bus closed before a ConfigReload arrived");
                    }
                }
            }
        })
        .await
        .expect("the reload lands inside the budget");
        assert_eq!(
            outcome,
            taskboard_domain::ConfigReloadOutcome::Applied,
            "{outcome:?}"
        );

        // The fold's two published effects, read typed through the one
        // staging getters (the sharing rule).
        let published = core.app.engine.shared_state().load();
        assert_eq!(
            crate::test_support::foreign_edit_due_soon_days(&published),
            7,
            "the merged effective snapshot applied"
        );
        assert_eq!(
            crate::test_support::foreign_edit_home_row(&published),
            Some(taskboard_domain::RoamingSettingValue::DueSoonDays(
                taskboard_domain::DueSoonDays::new(7).expect("in range")
            )),
            "the foreign edit published"
        );

        // Shutdown ordering: the graceful broadcast ends the pair.
        let actors = core.session_config_actors;
        let watcher = actors.watcher.expect("the watcher spawned");
        core.app
            .system
            .send(taskboard_domain::SystemEvent::Shutdown)
            .expect("the config actors subscribe");
        tokio::time::timeout(std::time::Duration::from_secs(10), watcher)
            .await
            .expect("the watcher ended on Shutdown within the budget")
            .expect("the watcher task joined cleanly");
        tokio::time::timeout(std::time::Duration::from_secs(10), actors.remerge)
            .await
            .expect("the observer ended on Shutdown within the budget")
            .expect("the observer task joined cleanly");
        core.app.shutdown().await;
    }

    use std::sync::{Arc, Mutex};

    /// Fake sink: collects dispatch order/content hermetically (fakes
    /// over mocks; no engine spawned). The log lives behind an `Arc` so
    /// the test keeps a handle while the forwarder owns the sink.
    #[derive(Clone, Default)]
    struct FakeSink(Arc<Mutex<Vec<StateCommand>>>);

    impl CommandSink for FakeSink {
        fn dispatch(&self, command: StateCommand) {
            self.0.lock().expect("sink lock").push(command);
        }
    }

    fn sample_commands() -> Vec<StateCommand> {
        use taskboard_domain::StackId;
        let stack = StackId::from_uuid(uuid::Uuid::now_v7());
        vec![
            StateCommand::CreateTask {
                title: "first".into(),
                stack,
                order: 0,
            },
            StateCommand::CreateTask {
                title: "second".into(),
                stack,
                order: 1,
            },
            StateCommand::CreateStack {
                board: taskboard_domain::BoardId::from_uuid(uuid::Uuid::now_v7()),
                title: "done".into(),
                order: 2,
            },
        ]
    }

    /// F9-05: retiring a forwarder drains the queued intents (the
    /// natural close-drain), and reports *no* abort when the channel
    /// closes cleanly — the abort the retire replaced discarded the
    /// queue.
    #[tokio::test]
    async fn retiring_the_forwarder_drains_the_queued_intents_without_aborting() {
        let sink = FakeSink::default();
        let commands = sample_commands();
        let (tx, rx) = mpsc::channel::<StateCommand>(UI_COMMAND_CAPACITY);
        let forwarder = spawn_ui_command_forwarder(rx, sink.clone());

        for command in &commands {
            tx.send(command.clone())
                .await
                .expect("channel has capacity");
        }
        drop(tx); // the UI side going away is what makes the drain finite

        let aborted = retire_forwarder(forwarder, std::time::Duration::from_secs(30), "test").await;
        assert!(!aborted, "a clean close-drain never hits the budget");

        let collected = sink.0.lock().expect("sink lock").clone();
        assert_eq!(collected, commands, "every queued intent landed, in order");
    }

    /// F9-05's backstop: a forwarder whose UI-side sender never dies
    /// (a mounted component outliving the event loop, e.g. the MCP
    /// harness) cannot close-drain, so the retire must abort the task
    /// at the budget — a left-running forwarder holds an
    /// `EngineHandle` and would wedge the engine's shutdown drain
    /// after it. Paused time: the budget expiry is virtual-clock
    /// deterministic.
    #[tokio::test(start_paused = true)]
    async fn a_wedged_forwarder_is_aborted_at_its_retire_budget() {
        let sink = FakeSink::default();
        let (_tx, rx) = mpsc::channel::<StateCommand>(UI_COMMAND_CAPACITY);
        let forwarder = spawn_ui_command_forwarder(rx, sink.clone());
        // `_tx` is deliberately kept: no close-drain can ever arrive.

        let aborted = retire_forwarder(forwarder, Duration::from_secs(5), "test").await;
        assert!(aborted, "a wedged forwarder must hit the retire budget");
    }

    #[tokio::test]
    async fn forwards_the_sequence_in_order_and_exits_on_close() {
        let sink = FakeSink::default();
        let commands = sample_commands();
        let (tx, rx) = mpsc::channel::<StateCommand>(UI_COMMAND_CAPACITY);
        let forwarder = spawn_ui_command_forwarder(rx, sink.clone());

        for command in &commands {
            tx.send(command.clone())
                .await
                .expect("channel has capacity");
        }
        drop(tx); // the UI side going away ends the forwarder

        forwarder.await.expect("forwarder joins cleanly");
        let collected = sink.0.lock().expect("sink lock").clone();
        assert_eq!(collected, commands, "exact sequence, order preserved");
    }

    /// The pure D4 routing: `desktop` routes to the UI lifecycle
    /// regardless of TTY; `daemon` keeps the TTY-sensitive REPL rule
    /// and splits the non-TTY cell by display presence (#236 — a
    /// file-manager launch boots the GUI, ssh/systemd/cron stay
    /// headless); `kiosk` is the appliance lifecycle in every cell
    /// (ADR 0016).
    #[test]
    fn bare_invocation_routing_maps_modes_per_d4() {
        use crate::config::AppMode;
        // Desktop is display-blind and TTY-blind (D4).
        for tty in [true, false] {
            for display in [true, false] {
                assert_eq!(
                    bare_invocation_route(AppMode::Desktop, tty, display),
                    BareRoute::DesktopUi
                );
            }
        }
        // Daemon + TTY is the REPL under either display value.
        for display in [true, false] {
            assert_eq!(
                bare_invocation_route(AppMode::Daemon, true, display),
                BareRoute::Repl
            );
        }
        // The #236 fix: non-TTY daemon with a graphical session boots
        // the GUI instead of a silent headless daemon.
        assert_eq!(
            bare_invocation_route(AppMode::Daemon, false, true),
            BareRoute::DesktopUi
        );
        // Non-TTY daemon without a display stays the daemon lifecycle
        // (systemd, ssh, cron).
        assert_eq!(
            bare_invocation_route(AppMode::Daemon, false, false),
            BareRoute::DaemonLifecycle
        );
        // Kiosk is the appliance lifecycle in every cell: TTY-
        // and display-independent (ADR 0016) — the headless fallback
        // is decided inside the appliance, not by this routing.
        for tty in [true, false] {
            for display in [true, false] {
                assert_eq!(
                    bare_invocation_route(AppMode::Kiosk, tty, display),
                    BareRoute::KioskAppliance
                );
            }
        }
    }

    /// The posture mapping is total over the routing table (the
    /// compile-exhaustive match is the totality; this pin walks every
    /// `BareRoute` and asserts the named family membership).
    #[test]
    fn frontend_posture_covers_every_bare_route() {
        assert_eq!(
            frontend_posture(BareRoute::DesktopUi),
            FrontendPosture::DesktopUi
        );
        assert_eq!(frontend_posture(BareRoute::Repl), FrontendPosture::Headless);
        assert_eq!(
            frontend_posture(BareRoute::DaemonLifecycle),
            FrontendPosture::Headless
        );
        assert_eq!(
            frontend_posture(BareRoute::KioskAppliance),
            FrontendPosture::Kiosk
        );
    }

    /// The #236-trap pin (US-60/AC-1+AC-2, ruling 36a): a daemon-mode
    /// config paired with a running desktop GUI resolves the Desktop
    /// effective mode — the delivery matrices follow the frontend
    /// actually running, not the config's deployment fact. The
    /// muted-environment cells pin the other two postures.
    #[test]
    fn the_daemon_config_desktop_ui_pair_resolves_desktop_audio() {
        use crate::config::AppMode;
        assert_eq!(
            effective_mode(FrontendPosture::DesktopUi),
            AppMode::Desktop,
            "a visible desktop GUI is desktop-effective whatever the config says"
        );
        assert_eq!(effective_mode(FrontendPosture::Kiosk), AppMode::Kiosk);
        assert_eq!(effective_mode(FrontendPosture::Headless), AppMode::Daemon);
    }

    /// The Q3 start decision: a display context gates the window
    /// mount; without one the appliance falls back to the headless
    /// daemon lifecycle (loudly, at the caller).
    #[test]
    fn kiosk_start_splits_the_display_gate() {
        assert_eq!(kiosk_start(true), KioskStart::Appliance);
        assert_eq!(kiosk_start(false), KioskStart::Headless);
    }

    /// The #236 detection rule: a graphical session exists when either
    /// session variable is set non-empty; empty or absent counts as no
    /// display (broken-session artifact).
    #[test]
    fn display_available_needs_one_non_empty_session_var() {
        assert!(display_available(Some("wayland-0"), None));
        assert!(display_available(None, Some(":0")));
        assert!(display_available(Some(""), Some(":0")));
        assert!(!display_available(Some(""), Some("")));
        assert!(!display_available(None, None));
    }

    #[tokio::test]
    async fn exits_immediately_when_the_channel_starts_closed() {
        let sink = FakeSink::default();
        // The sender binding is `_`, so the channel starts closed; the
        // receiver is passed to the forwarder as-is.
        let (_, rx) = mpsc::channel::<StateCommand>(UI_COMMAND_CAPACITY);
        let forwarder = spawn_ui_command_forwarder(rx, sink.clone());
        // Join-based terminal-state assert: no sleeps, no polling.
        forwarder
            .await
            .expect("forwarder exits on a closed channel");
        assert!(sink.0.lock().expect("sink lock").is_empty());
    }
}

#[cfg(test)]
mod keymap_resolution_tests {
    use super::*;
    use crate::config::{KeymapPreset, KeymapSection, OverrideSpec};
    use std::collections::BTreeMap;

    /// T30 — the hand-over is typed and total: valid overrides land
    /// in `UiSettings.keymap`, the findings count rides
    /// `StartupWarnings`, and a hostile table changes nothing but the
    /// findings (never an error — Q15).
    #[test]
    fn resolve_hands_over_keymap_and_counts_findings() {
        // Hostile config: unknown action, malformed stroke, and a
        // conflict with the preset — plus one valid override.
        let ui = crate::config::UiSection {
            scale: 1.25,
            theme: "dark".to_owned(),
            window_geometry: None,
            alarm_window_placement: None,
            stack_widths: BTreeMap::new(),
            keymap: KeymapSection {
                preset: KeymapPreset::Standard,
                overrides: BTreeMap::from([
                    (
                        "ghost.action".to_owned(),
                        OverrideSpec::Single("X".to_owned()),
                    ),
                    (
                        "task.complete".to_owned(),
                        OverrideSpec::Single("Ctrl+!!".to_owned()),
                    ),
                    (
                        "app.undo".to_owned(),
                        OverrideSpec::Single("Ctrl+Q".to_owned()),
                    ),
                    (
                        "app.exit".to_owned(),
                        OverrideSpec::Single("Ctrl+\\".to_owned()),
                    ),
                ]),
            },
            due_soon_days: 7,
            upcoming_days: 7,
            review_window_short_days: 7,
            review_window_long_days: 30,
            timer_preset_mins: vec![1, 5, 10, 25, 60],
        };
        let (settings, findings) =
            resolve_ui_settings(&ui, chrono::FixedOffset::east_opt(0).expect("zero"));

        // Structural asserts on the handed-over map (no strings).
        assert_eq!(settings.scale.get(), 1.25);
        assert_eq!(
            settings.startup.keymap_findings,
            u32::try_from(findings.len()).expect("findings fit u32")
        );
        assert_eq!(findings.len(), 3, "exhaustive: every offender listed");
        let seq = taskboard_ui_slint::keymap::stroke::parse("Ctrl+\\")
            .expect("the valid override's stroke parses");
        assert_eq!(
            settings
                .keymap
                .resolve(&[taskboard_ui_slint::actions::ContextId::Global], &[seq]),
            Some(taskboard_ui_slint::actions::ActionId::AppExit),
            "the one valid override landed in the keymap"
        );

        // The dropped overrides left the preset bindings intact.
        let undo = taskboard_ui_slint::keymap::stroke::parse("Ctrl+Z").expect("parses");
        assert_eq!(
            settings
                .keymap
                .resolve(&[taskboard_ui_slint::actions::ContextId::Global], &[undo]),
            Some(taskboard_ui_slint::actions::ActionId::AppUndo),
            "preset fallback survives the dropped override"
        );
    }

    /// The vi preset selection carries through to the handed-over
    /// keymap (mode contexts bound).
    #[test]
    fn preset_selection_reaches_the_keymap() {
        let ui = crate::config::UiSection {
            keymap: KeymapSection {
                preset: KeymapPreset::Vi,
                overrides: BTreeMap::new(),
            },
            ..crate::config::UiSection::default()
        };
        let (settings, findings) =
            resolve_ui_settings(&ui, chrono::FixedOffset::east_opt(0).expect("zero"));
        assert_eq!(findings, Vec::new());
        let colon = taskboard_ui_slint::keymap::stroke::parse(":").expect("parses");
        assert_eq!(
            settings.keymap.resolve(
                &[taskboard_ui_slint::actions::ContextId::ViNormal],
                &[colon]
            ),
            Some(taskboard_ui_slint::actions::ActionId::AppMenu),
            "vi preset bound app.menu in the normal-mode context"
        );
    }

    /// T-18's app half — the resolved hand-over carries the config's
    /// width map verbatim (the mount's uuid→newtype conversion is the
    /// T-13 load path).
    #[test]
    fn resolve_copies_the_stack_width_map() {
        let board = uuid::Uuid::from_u128(0x1001);
        let stack = uuid::Uuid::from_u128(0x2001);
        let ui = crate::config::UiSection {
            stack_widths: BTreeMap::from([(board, BTreeMap::from([(stack, 240u32)]))]),
            ..crate::config::UiSection::default()
        };
        let (settings, _) =
            resolve_ui_settings(&ui, chrono::FixedOffset::east_opt(0).expect("zero"));
        assert_eq!(
            settings
                .stack_widths
                .get(&board)
                .and_then(|s| s.get(&stack)),
            Some(&240u32)
        );
    }

    /// T6 — the lenient read at the hand-over (#412): a valid table
    /// hands a minted `Some`; degenerate dimensions (a zero width, an
    /// absurd `2^40` height) hand `None` — and the call still returns
    /// (a hostile geometry never blocks UI start, Q15/D3).
    #[test]
    fn resolve_mints_the_window_geometry_leniently() {
        let geometry = crate::config::WindowGeometryTable {
            x: -1920,
            y: 0,
            width: 1366,
            height: 768,
        };
        let (settings, _) = resolve_ui_settings(
            &crate::config::UiSection {
                window_geometry: Some(geometry),
                ..crate::config::UiSection::default()
            },
            chrono::FixedOffset::east_opt(0).expect("zero"),
        );
        let minted = settings.window_geometry.expect("the valid table mints");
        assert_eq!(
            (minted.x(), minted.y(), minted.width(), minted.height()),
            (-1920, 0, 1366, 768),
            "the mint carries the stored values verbatim"
        );

        for hostile in [
            crate::config::WindowGeometryTable {
                x: 0,
                y: 0,
                width: 0,
                height: 100,
            },
            crate::config::WindowGeometryTable {
                x: 0,
                y: 0,
                width: 100,
                height: 1 << 40,
            },
            crate::config::WindowGeometryTable {
                x: i64::from(i32::MAX) + 1,
                y: 0,
                width: 100,
                height: 100,
            },
        ] {
            let (settings, _) = resolve_ui_settings(
                &crate::config::UiSection {
                    window_geometry: Some(hostile),
                    ..crate::config::UiSection::default()
                },
                chrono::FixedOffset::east_opt(0).expect("zero"),
            );
            assert_eq!(settings.window_geometry, None, "a hostile table hands None");
        }

        // Absent: `None`, same as refused.
        let (settings, _) = resolve_ui_settings(
            &crate::config::UiSection::default(),
            chrono::FixedOffset::east_opt(0).expect("zero"),
        );
        assert_eq!(settings.window_geometry, None);
    }

    /// T6 — the placement mint's lenient read at the hand-over
    /// (#1321, the geometry test's twin): a valid table hands a
    /// minted `Some` (negative coordinates are legitimate
    /// geography); non-finite and beyond-any-desktop values hand
    /// `None` — and the call still returns (a hostile placement
    /// never blocks UI start, Q15/D3; the compositor default
    /// stands).
    #[test]
    fn resolve_mints_the_alarm_placement_leniently() {
        let (settings, _) = resolve_ui_settings(
            &crate::config::UiSection {
                alarm_window_placement: Some(crate::config::AlarmWindowPlacementTable {
                    x: -300.5,
                    y: 120.0,
                }),
                ..crate::config::UiSection::default()
            },
            chrono::FixedOffset::east_opt(0).expect("zero"),
        );
        let minted = settings
            .alarm_window_placement
            .expect("the valid table mints");
        assert_eq!((minted.x(), minted.y()), (-300.5, 120.0));

        let f = |x: f64, y: f64| crate::config::AlarmWindowPlacementTable { x, y };
        for hostile in [
            f(f64::NAN, 0.0),
            f(0.0, f64::INFINITY),
            f(2.0e6, 0.0),
            f(0.0, -2.0e6),
            f(f64::MAX, 0.0),
        ] {
            let (settings, _) = resolve_ui_settings(
                &crate::config::UiSection {
                    alarm_window_placement: Some(hostile),
                    ..crate::config::UiSection::default()
                },
                chrono::FixedOffset::east_opt(0).expect("zero"),
            );
            assert_eq!(
                settings.alarm_window_placement, None,
                "a hostile placement hands None"
            );
        }

        // Absent: `None`, same as refused.
        let (settings, _) = resolve_ui_settings(
            &crate::config::UiSection::default(),
            chrono::FixedOffset::east_opt(0).expect("zero"),
        );
        assert_eq!(settings.alarm_window_placement, None);
    }

    /// US-58/S1 (#1553, ruling 27a): the resolved config hand-over's
    /// facts inventory carries the two file/env-only sync HTTP
    /// timeout keys with their resolved values and the `OnRestart`
    /// fact — read-only rows, never editable from the surface (the
    /// R-5 ruling; the row's display-only posture is US-58/S2's
    /// evidence).
    #[test]
    fn us58_s1_settings_facts_lists_the_sync_http_timeouts() {
        let mut config = crate::config::AppConfig::default();
        config.sync.http_connect_timeout_secs = 21;
        config.sync.http_read_timeout_secs = 240;
        config.storage.db_path = Some(std::path::PathBuf::from("/tmp/x.db"));
        config.validate().expect("the tuned config validates");
        let snapshot = resolve_settings_snapshot(
            &config,
            &config.settings_snapshot(),
            &taskboard_domain::RoamingSettings::default(),
        );
        let find = |key: &str| {
            snapshot
                .facts
                .iter()
                .find(|fact| fact.key == key)
                .unwrap_or_else(|| panic!("{key} is in the facts"))
                .clone()
        };
        let connect = find("sync.http_connect_timeout_secs");
        let read = find("sync.http_read_timeout_secs");
        assert_eq!(
            connect.apply,
            taskboard_ui_slint::requests::SectionApply::OnRestart,
            "a client is built once at boot"
        );
        assert_eq!(
            read.apply,
            taskboard_ui_slint::requests::SectionApply::OnRestart
        );
        assert_eq!(connect.value, "21", "the resolved value renders");
        assert_eq!(read.value, "240", "the resolved value renders");
    }

    /// A1 (r2 D32) — the board-selector resolution over a hand-built
    /// `AppState`: live boards only (deleted/archived drop), the
    /// binding's connector name rides the row, uuid round-trips.
    #[test]
    fn board_infos_resolve_live_boards_with_binding_names() {
        use taskboard_domain::{Board, BoardClocks, BoardId, RemoteBoardBinding, RemoteBoardId};
        let live_unbound = BoardId::from_uuid(uuid::Uuid::from_u128(0x1001));
        let live_bound = BoardId::from_uuid(uuid::Uuid::from_u128(0x1002));
        let archived = BoardId::from_uuid(uuid::Uuid::from_u128(0x1003));
        let deleted = BoardId::from_uuid(uuid::Uuid::from_u128(0x1004));
        let epoch = BoardClocks::epoch();
        let board = |id, title: &str, remote| Board {
            id,
            remote,
            title: title.to_owned(),
            color: taskboard_domain::Color::new(""),
            archived: id == archived,
            deleted: id == deleted,
            clocks: BoardClocks {
                title: epoch,
                color: epoch,
                archived: epoch,
                deleted: epoch,
            },
            authors: taskboard_domain::entities::BoardAuthors::default(),
            remote_seen: None,
        };
        let mut state = taskboard_domain::AppState::default();
        state.boards.insert(
            live_bound,
            board(
                live_bound,
                "bound",
                Some(RemoteBoardBinding {
                    connector: taskboard_domain::ConnectorId::from("work"),
                    board: RemoteBoardId::deck(7),
                }),
            ),
        );
        state
            .boards
            .insert(live_unbound, board(live_unbound, "free", None));
        state.boards.insert(archived, board(archived, "old", None));
        state.boards.insert(deleted, board(deleted, "gone", None));

        let rows = resolve_board_infos_from_state(&state);
        assert_eq!(rows.len(), 2, "only the live boards resolve");
        let bound = rows.iter().find(|r| r.name == "bound").expect("row");
        assert_eq!(bound.id, live_bound.as_uuid(), "uuid round-trips");
        assert_eq!(bound.bound_connector.as_deref(), Some("work"));
        let free = rows.iter().find(|r| r.name == "free").expect("row");
        assert_eq!(free.bound_connector, None);
    }
}

/// The boot/wiring seam suite (#1374): the export/day-start resolver
/// table, the real-engine dispatch seam, the UI command channel's
/// capacity pin, the keymap-findings surfacing smoke, and the quit
/// bounded-wait's cap. Typed outcomes only; no text assertions.
#[cfg(test)]
mod seam_tests {
    use super::*;
    use std::sync::Arc;
    use taskboard_ui_slint::keymap::FindingKind;

    /// Export defaults resolve the config's `[export] pdf_dir` with the
    /// tilde expanded, mirror the `open_after_export` posture, and
    /// surface the compile-time pdf feature as a runtime flag.
    /// Fails-when-broken: a config-key drift changes the typed dir; a
    /// tilde-expansion regression loses the home prefix.
    #[test]
    fn export_defaults_expand_the_configured_pdf_dir() {
        let mut config = crate::config::AppConfig::default();
        config.export.pdf_dir = Some("~/exports".into());
        config.export.open_after_export = true;
        let defaults = resolve_export_defaults(&config);
        let home = dirs::home_dir().expect("home dir in test env");
        assert_eq!(
            defaults.pdf_dir,
            home.join("exports").display().to_string(),
            "the configured pdf dir is tilde-expanded"
        );
        assert_eq!(defaults.export_dir, defaults.pdf_dir);
        assert!(defaults.open_after, "the config flag mirrors");
        assert_eq!(defaults.pdf_available, cfg!(feature = "pdf-export"));
    }

    /// Unset `[export] pdf_dir`: the platform default leg of
    /// [`crate::export_paths::default_pdf_dir`] carries through —
    /// the resolver passes `None` verbatim (typed dir equality against
    /// the same helper's None-leg result).
    #[test]
    fn export_defaults_fall_to_the_platform_default_when_unset() {
        let config = crate::config::AppConfig::default();
        let defaults = resolve_export_defaults(&config);
        assert_eq!(
            defaults.pdf_dir,
            crate::export_paths::default_pdf_dir(None, crate::platform_dirs::data_dir().as_deref())
                .display()
                .to_string()
        );
        // The config key is unset: the expansion must not have invented
        // a home-relative path (structural: no home prefix).
        if let Some(home) = dirs::home_dir() {
            assert!(
                !defaults
                    .pdf_dir
                    .starts_with(home.display().to_string().as_str())
                    || defaults.pdf_dir != home.join("exports").display().to_string()
            );
        }
    }

    /// `resolve_day_start` parses the config's time and samples the
    /// device's UTC offset; an unparseable string degrades to the
    /// midnight default (the documented `unwrap_or_default`). The
    /// offset leg uses single-read capture (testing-strategy §6.1):
    /// capture once, assert equality — never a re-sample.
    #[test]
    fn day_start_parses_the_config_time_and_degrades_to_midnight() {
        let mut config = crate::config::AppConfig::default();
        config.preferences.day_start_time = "07:30:00".into();
        let captured_offset = *chrono::Local::now().offset();
        let (day_start, offset) = resolve_day_start(&config);
        assert_eq!(
            day_start,
            chrono::NaiveTime::from_hms_opt(7, 30, 0).expect("valid time")
        );
        assert_eq!(offset, captured_offset);

        config.preferences.day_start_time = "not-a-time".into();
        let (day_start, _) = resolve_day_start(&config);
        assert_eq!(
            day_start,
            chrono::NaiveTime::default(),
            "degrades to midnight"
        );
    }

    /// The UI command channel is exactly [`UI_COMMAND_CAPACITY`] deep:
    /// 64 intents queue, the 65th is refused `Full` — the documented
    /// unresponsive-UI pathology bound.
    #[test]
    fn ui_command_channel_capacity_is_sixty_four() {
        let (tx, rx) = ui_command_channel();
        for i in 0..UI_COMMAND_CAPACITY {
            let cmd = StateCommand::CaptureTask {
                title: format!("cap probe {i}"),
                board: None,
            };
            tx.try_send(cmd)
                .unwrap_or_else(|e| panic!("intent {i} refused: {e}"));
        }
        let overflow = StateCommand::CaptureTask {
            title: "cap probe overflow".into(),
            board: None,
        };
        assert!(matches!(
            tx.try_send(overflow),
            Err(mpsc::error::TrySendError::Full(_))
        ));
        drop(rx);
    }

    /// The log-only findings surfacing terminates over the empty slice
    /// and every `FindingKind` variant (structural smoke pin — the fn
    /// is log-only, so termination is the typed fact).
    #[test]
    fn keymap_findings_surfacing_smokes_every_variant() {
        surface_keymap_findings(&[]);
        let kinds = [
            FindingKind::UnknownAction,
            FindingKind::MalformedStroke,
            FindingKind::MaskedContext,
            FindingKind::Conflict,
            FindingKind::PrefixShadow,
        ];
        let findings: Vec<_> = kinds
            .into_iter()
            .map(|kind| taskboard_ui_slint::keymap::Finding {
                kind,
                action: None,
                context: taskboard_ui_slint::actions::ContextId::Global,
                stroke: "Ctrl+K".to_owned(),
            })
            .collect();
        surface_keymap_findings(&findings);
    }

    /// `CommandSink::dispatch` on a real `EngineHandle` routes the
    /// command into the engine inbox and the engine executes it: the
    /// captured task appears in the shared state (poll with a
    /// deadline — no sleeps). Fails-when-broken: a wrong envelope
    /// shape, a lost `try_send`, or a trait-impl mis-route never lands
    /// the task.
    #[tokio::test]
    async fn sink_dispatch_lands_the_command_in_the_engine() {
        use taskboard_domain::test_support::{CountingIds, InMemoryRepository};
        use taskboard_domain::{AppState, Clock};

        let clock = Arc::new(taskboard_domain::test_support::ManualClock::default());
        let repo: Arc<dyn taskboard_domain::persistence::StateRepository> =
            Arc::new(InMemoryRepository::default());
        let (sync_out, _sync_in) = tokio::sync::mpsc::channel(8);
        let (report_tx, report_rx) = tokio::sync::mpsc::channel(8);
        let (system_tx, system_rx) = tokio::sync::broadcast::channel(8);
        let (notifier, _notifications) = tokio::sync::mpsc::channel(64);
        let (engine, _engine_join) = taskboard_state::spawn_state_engine(
            repo,
            Arc::new(CountingIds::new()),
            clock.clone() as Arc<dyn Clock>,
            sync_out,
            report_rx,
            system_tx.clone(),
            system_rx,
            notifier,
            taskboard_domain::SettingsSnapshot::default(),
            taskboard_state::DayRollConfig::disabled(),
            None,
        )
        .await
        .expect("engine boots");
        let _parked = report_tx; // keep the reports lane open

        CommandSink::dispatch(
            &engine,
            StateCommand::CaptureTask {
                title: "sink probe".into(),
                board: None,
            },
        );

        let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(5);
        loop {
            let state: Arc<arc_swap::ArcSwap<AppState>> = engine.shared_state();
            let landed = state
                .load()
                .tasks
                .values()
                .any(|task| task.title == "sink probe");
            if landed {
                break;
            }
            assert!(
                tokio::time::Instant::now() < deadline,
                "the dispatched capture never landed in the engine state"
            );
            tokio::task::yield_now().await;
        }
    }

    /// The quit bounded-wait gives up at its 10 s cap when no event
    /// loop ever runs (the paused tokio clock auto-advances the 50 ms
    /// sleeps deterministically): the function returns, having waited
    /// the full cap of virtual time. Fails-when-broken: removing the
    /// cap makes this loop forever (test fails at the runtime budget);
    /// shortening the cap fails the elapsed-floor assert.
    #[tokio::test(start_paused = true)]
    async fn quit_until_accepted_gives_up_at_the_ten_second_cap() {
        let start = tokio::time::Instant::now();
        quit_until_accepted().await;
        let waited = tokio::time::Instant::now() - start;
        assert!(
            waited >= std::time::Duration::from_millis(10_000),
            "the wait must reach its cap before giving up (waited {waited:?})"
        );
    }
}
