// SPDX-License-Identifier: AGPL-3.0-only
#![deny(unsafe_code)]
//! Slint presentation layer for `taskboard`.
//!
//! The UI is a "dumb presentation client": it reads state via lock-free
//! `arc_swap::ArcSwap<AppState>` loads, maps fields onto widgets, and emits
//! non-blocking [`tokio::sync::mpsc`] commands on user interaction.
//! Business logic and persistence are forbidden here.
//!
//! NOTE: `deny`, not `forbid`: the Slint-generated code carries internal
//! `allow(unsafe_code)` scopes that a `forbid` would overrule (E0453 ×36,
//! audit chunk 7 §2.3). The crate-level deny coexists with those internal
//! allows and fires exactly on hand-written `unsafe` — a future
//! hand-written block fails the build unless a local, grep-visible
//! `#[allow(unsafe_code)]` is added at the site. This remains the only
//! workspace crate without `#![forbid(unsafe_code)]`.

slint::include_modules!();

pub use scale::{UiScale, UiScaleError};

pub mod actions;
pub mod adapter;
pub mod board_presets;
pub mod due_edit;
pub(crate) mod export_dialog;
pub mod fonts;
pub mod geometry;
pub mod keymap;
pub mod keyscope;
pub(crate) mod level_state;
pub mod menu;
pub mod models;
pub mod palette;
pub mod presentation;
pub mod requests;
pub mod resolver;
pub mod responsive;
pub mod router;
pub mod scale;
pub mod settings_form;
pub mod settings_status;
pub mod shell;
pub mod surfaces;
pub mod tooltip;
pub mod view_state;
pub mod widths;

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::Arc;

use arc_swap::ArcSwap;
use slint::ComponentHandle as _;
use tokio::sync::{broadcast, mpsc};

use taskboard_domain::{AppState, EngineSignal, StateCommand, SystemEvent};

#[cfg(test)]
mod actions_tests;
#[cfg(test)]
mod first_frame_tests;
#[cfg(test)]
mod flow_table_tests;
#[cfg(test)]
mod font_smoke_tests;
#[cfg(test)]
mod keymap_adapter_tests;
#[cfg(test)]
mod mount_tests;
#[cfg(test)]
mod repetition_probe_tests;
#[cfg(test)]
mod second_tick_tests;
#[cfg(test)]
mod test_platform;
#[cfg(test)]
mod token_tests;
#[cfg(test)]
mod view_component_tests;

/// Validated configuration values handed over by `taskboard-app` (the
/// UI crate reads no configuration itself — IO-free by design; design
/// §1.2).
#[derive(Debug, Clone, PartialEq)]
pub struct UiSettings {
    /// The `[ui] scale` value: `Theme.base-scale`'s initial value
    /// (§6.1), minted app-side ([`UiScale`]) — validated by
    /// construction.
    pub scale: UiScale,
    /// The `[ui] theme` value (#1437 D5, default dark): the palette
    /// pushed at window construction (`palette::apply`, the
    /// `base-scale` push's twin) and the settings row's seeded echo.
    pub theme: palette::ThemeName,
    /// The validated effective keymap (D14): preset ⊕ surviving
    /// overrides, built app-side — the crate receives typed values.
    pub keymap: keymap::Keymap,
    /// The Q15 startup-warning state (count of dropped/lossy keymap
    /// findings), rendered by chunk 3's status bar.
    pub startup: adapter::StartupWarnings,
    /// The kiosk window profile (Q5): mount applies fullscreen to the
    /// shared `AppWindow`. Derives from the run mode — never a config
    /// key; the desktop hand-over leaves it `false`.
    pub kiosk: bool,
    /// The device-local stack column widths (round-1 D16/D20): board
    /// uuid → stack uuid → width in logical px. Seeded into the fresh
    /// `ViewState` at mount, before the first refresh — widths are
    /// applied before the first board render. Kept uuid-keyed
    /// (serde-native shape; the domain newtypes deliberately carry no
    /// serde impls); `adapter::install` converts once.
    pub stack_widths: BTreeMap<uuid::Uuid, BTreeMap<uuid::Uuid, u32>>,
    /// The configured connectors, secret-free (round-1 D2): resolved
    /// app-side via `configured_connectors` at hand-over, so the
    /// settings list is populated before the first open.
    pub connectors: Vec<requests::ConnectorInfo>,
    /// The device's fixed UTC offset, resolved once at hand-over (the
    /// `resolve_day_start` convention — genuinely boot-fixed state).
    /// The day-start *time*, the due-soon horizon, the reminder
    /// defaults, and the focus timings are no hand-over values since
    /// round-5 chunk 5: the adapter re-derives them from the published
    /// `AppState::settings` on every refresh pass. Defaults to UTC.
    pub boot_offset: chrono::FixedOffset,
    /// The push pass's clock seam (#660): `None` = the real wall
    /// clock (every production hand-over); `Some(instant)` freezes
    /// the derive pass's `now` (`day_ctx`) so pixel goldens over
    /// clock-derived content (the review ledger's bars and date
    /// phrases) render identically at any wall-clock time. The
    /// repaint tick still reads the real clock — the seam freezes
    /// *content*, never the cadence.
    pub clock: Option<chrono::DateTime<chrono::Utc>>,
    /// The live local boards for the settings board selector (r2
    /// D32): secret-free rows with the binding name, resolved
    /// app-side at hand-over; refreshed only from reply snapshots.
    pub boards: Vec<requests::BoardInfo>,
    /// The `[ui.keymap] preset` word's typed value (round-1 D9): the
    /// settings picker's initial selection.
    pub keymap_preset: keymap::Preset,
    /// The device-local main-window geometry (#412): the minted
    /// restore value (`None` = today's default placement — a refused
    /// or absent stored value never blocks UI start). The mount
    /// applies it to the OS window on the desktop profile only; the
    /// kiosk hand-over carries it too but the fullscreen arm owns the
    /// window (the structural bypass, D6).
    pub window_geometry: Option<geometry::WindowGeometry>,
    /// The kiosk display-mode rotation (K13, issue #363): minted
    /// app-side from the validated `[kiosk.rotation]` table — the
    /// hand-over carries typed values only. `None` is no rotation:
    /// the desktop path is structurally inert (no state, no timer).
    pub kiosk_rotation: Option<view_state::KioskRotation>,
    /// The settings editor's general snapshot (the GUI settings
    /// editor chunk): the typed editable values, the env-override key
    /// set (sampled once at hand-over — process-boot state), the
    /// read-only deployment facts, and the per-group apply semantics
    /// (plan D12 — the config owner states them; the UI renders the
    /// typed fact). Seeded from the resolved config at hand-over;
    /// refreshed only from write replies.
    pub general: requests::SettingsSnapshot,
    /// The export dialog's config defaults (the J2 export plan
    /// D-2/D-3): minted app-side at hand-over (the `general`
    /// snapshot precedent), desktop and kiosk alike — the kiosk
    /// never *mounts* the dialog (R-2), the defaults ride anyway.
    pub export: requests::ExportDialogDefaults,
}

impl Default for UiSettings {
    fn default() -> Self {
        Self {
            scale: UiScale::default(),
            theme: palette::ThemeName::default(),
            keymap: keymap::Keymap::from_preset(keymap::Preset::Standard),
            startup: adapter::StartupWarnings::default(),
            kiosk: false,
            kiosk_rotation: None,
            window_geometry: None,
            stack_widths: BTreeMap::new(),
            connectors: Vec::new(),
            boards: Vec::new(),
            keymap_preset: keymap::Preset::Standard,
            boot_offset: chrono::FixedOffset::east_opt(0).expect("zero"),
            clock: None,
            general: requests::SettingsSnapshot::default(),
            export: requests::ExportDialogDefaults::default(),
        }
    }
}

/// Mount failures, typed (thiserror, the app-crate error convention).
/// (Font registration is deliberately absent: the shared-collection
/// registration path is infallible by construction — it fails by
/// panicking, which surfaces before window creation and is not a
/// recoverable mount outcome.)
#[derive(Debug, thiserror::Error)]
pub enum UiMountError {
    /// Slint's window/component creation failed (platform init,
    /// adapter creation).
    #[error("window creation failed")]
    WindowCreation(#[source] slint::PlatformError),
}

/// Event-loop failures, typed.
#[derive(Debug, thiserror::Error)]
pub enum UiRunError {
    /// Showing the window before entering the loop failed.
    #[error("window show failed")]
    WindowShow(#[source] slint::PlatformError),
    /// The slint event loop returned an error.
    #[error("event loop failed")]
    EventLoop(#[source] slint::PlatformError),
}

/// The mounted UI: the window instance plus the seam halves chunks 2–3
/// snap into (the resolver dispatches through `commands`, the views
/// read `state`, the status bar reads `system`/`signals`). No
/// machinery is built around them in chunk 1 — undrained broadcast
/// receivers merely go `Lagged`, which is inert.
pub struct UiHandle {
    window: AppWindow,
    /// The keymap adapter (chunk 2): interception, shell state, the
    /// view-state machine, and the D9 interpretation table.
    adapter: Rc<RefCell<adapter::Adapter>>,
    /// Lock-free state reads for the rendering thread (AGENTS §3);
    /// shared with the adapter at mount, kept here for the tests'
    /// state injection.
    #[cfg_attr(not(test), allow(dead_code))]
    state: Arc<ArcSwap<AppState>>,
    /// The D1 repaint driver (signal drain + minute boundary +
    /// refresh). Started by `mount`; never fires without a running
    /// event loop (the tests call `refresh` directly).
    timer: slint::Timer,
    /// The tooltip delay driver (usability D3). Arming is
    /// invocation-driven so a repeated hover restarts the window.
    /// Never read: the closures hold the working handles; this field
    /// owns the timer's lifetime alongside the window.
    #[allow(dead_code)]
    tooltip_timer: std::rc::Rc<slint::Timer>,
    /// The settings status line's auto-clear driver (r2 D28). Never
    /// read here: the adapter arms and the closure fires; this field
    /// owns the timer's lifetime alongside the window.
    #[allow(dead_code)]
    status_timer: std::rc::Rc<slint::Timer>,
    /// The kiosk rotation flip's dwell timer (K13). Armed by
    /// `install` only when the hand-over carries a rotation; this
    /// field owns the timer's lifetime alongside the window.
    #[allow(dead_code)]
    rotation_timer: std::rc::Rc<slint::Timer>,
    /// The alarm-window lanes (DR-3/4, D-I9.2): the lazily mounted
    /// second window, its last row set (the attention edge's previous
    /// state), and the derivation defaults. `None` under the kiosk
    /// profile — the appliance gets none of it (the R3.5.3 fence).
    alarm: Option<std::rc::Rc<AlarmLanes>>,
}

/// The alarm window's mount-time state (see [`UiHandle::alarm`]).
struct AlarmLanes {
    /// The lazily built window (hidden until the pass opens it) — the
    /// pass owns the lifetime; an idle mount grows no window at all.
    window: std::cell::RefCell<Option<AlarmWindow>>,
    /// The command sender the window's buttons dispatch through.
    commands: mpsc::Sender<StateCommand>,
    /// The last pass's rows (the gained-edge's previous state) — shared
    /// with the button callbacks (the index→row map) and the pass.
    rows: std::rc::Rc<std::cell::RefCell<Vec<presentation::AlarmRow>>>,

    /// The device's fixed offset (the one boot-fixed value): the
    /// derivation defaults and the day convention are read from the
    /// published `AppState::settings` at every pass (round-5 chunk 5).
    boot_offset: chrono::FixedOffset,
}

// -- test seams (the lib flow/buffer harnesses; never shipped) ------

#[cfg(test)]
impl UiHandle {
    /// The flow transition-table harness reaches the adapter to arm
    /// flows and drive the interpretation table directly.
    pub(crate) fn test_adapter(&self) -> Rc<RefCell<adapter::Adapter>> {
        Rc::clone(&self.adapter)
    }

    /// The live state snapshot for the harness's re-arm passes.
    pub(crate) fn test_state(&self) -> Arc<ArcSwap<AppState>> {
        Arc::clone(&self.state)
    }
}

/// Creates the window and applies the theme state (theme init is a
/// window-construction step, §3.1): registers the bundled fonts
/// (idempotent), instantiates [`AppWindow`] on the platform's backend,
/// and pushes `settings.scale` into `Theme.base-scale` through the
/// generated global setter.
///
/// # Errors
///
/// [`UiMountError`] — typed, see the variant docs.
#[allow(clippy::too_many_arguments)] // the mount hand-over, one bundle
pub fn mount(
    state: Arc<ArcSwap<AppState>>,
    signals: broadcast::Receiver<EngineSignal>,
    system: broadcast::Receiver<SystemEvent>,
    commands: mpsc::Sender<StateCommand>,
    requests: mpsc::Sender<requests::UiRequest>,
    settings: UiSettings,
    delivery_health: tokio::sync::watch::Receiver<crate::presentation::DeliveryHealth>,
    files_sync: Option<tokio::sync::watch::Receiver<crate::presentation::FilesSyncChip>>,
) -> Result<UiHandle, UiMountError> {
    fonts::register_bundled_fonts();
    let window = AppWindow::new().map_err(UiMountError::WindowCreation)?;
    // The §6.1 root multiplier, one line per window construction — a
    // future second window re-runs it; no global-once init exists.
    window
        .global::<Theme>()
        .set_base_scale(settings.scale.get_f32());
    // The palette push (#1437 D2/D4): the 14 colour tokens join the
    // scale multiplier as the window-construction theme state — the
    // same one-line-per-construction convention (a future second
    // window re-runs it).
    palette::apply(&window, settings.theme.palette());
    // The kiosk window profile (Q5): fullscreen on the shared desktop
    // window. Slint 1.18.1 has no independent decoration control; on
    // the winit backend fullscreen suppresses decorations by
    // construction, so fullscreen alone is the complete profile.
    if settings.kiosk {
        window.window().set_fullscreen(true);
    } else if let Some(restored) = settings.window_geometry {
        // The geometry restore (#412, D5): the desktop profile only —
        // the branch is the kiosk arm's `else if`, so an appliance
        // boot structurally cannot restore (fullscreen owns geometry;
        // no lifecycle code needs to remember to clear the field).
        // This goes through the OS-window level (`slint::Window::
        // set_position`/`set_size`), which D15's within-session
        // invariant never covered: the root Window's preferred
        // `width:`/`height:` bindings (the no-geometry default) stay
        // untouched.
        let slint_window = window.window();
        let clamped = match observe_current_monitor_rect(slint_window) {
            // The winit-known monitor clamps; without one (headless
            // tests, non-winit backends) the clamp is a structural
            // identity no-op.
            Some(screen) => restored.clamp_to(screen),
            None => restored,
        };
        slint_window.set_position(slint::WindowPosition::Physical(
            slint::PhysicalPosition::new(clamped.x(), clamped.y()),
        ));
        slint_window.set_size(slint::WindowSize::Physical(slint::PhysicalSize::new(
            clamped.width(),
            clamped.height(),
        )));
    }
    // The keymap is applied one-way at UI start (§5.6): install the
    // root-scope interception over the validated keymap.
    // The status line's auto-clear driver (r2 D28): created at mount
    // beside the tooltip delay (the same lifetime pattern), handed to
    // the adapter — the choke point arms it, the mock clock fires it.
    // The alarm window (DR-3/4, D-I9.2): mounted lazily iff NOT kiosk —
    // the appliance's banner-only fence (R3.5.3); daemon mode mounts no
    // UI at all (this function never runs there). It rides the same
    // command sender the adapter holds, cloned before `install` moves
    // its clone.
    let alarm = if settings.kiosk {
        None
    } else {
        let commands = commands.clone();
        Some(std::rc::Rc::new(install_alarm_lanes(
            commands,
            settings.boot_offset,
        )))
    };
    let status_timer = std::rc::Rc::new(slint::Timer::default());
    // The kiosk rotation's dwell timer (K13): the same lifetime
    // pattern — created unconditionally, armed by `install` only when
    // the hand-over carries a rotation.
    let rotation_timer = std::rc::Rc::new(slint::Timer::default());
    // The chip lane's seed (DR-8 chunk 4, D-FH5): a running substrate
    // shows its chip from the first paint — the state at hand-over —
    // not from the first status change.
    if let Some(rx) = &files_sync {
        adapter::paint_files_sync_chip(&window, &rx.borrow());
    }
    let adapter = adapter::install(
        &window,
        settings.keymap,
        settings.keymap_preset,
        settings.theme,
        settings.startup,
        commands,
        requests,
        settings.stack_widths,
        settings.connectors,
        settings.boot_offset,
        settings.kiosk,
        settings.clock,
        settings.kiosk_rotation,
        settings.general,
        settings.export,
        Arc::clone(&state),
        Rc::clone(&status_timer),
        Rc::clone(&rotation_timer),
        delivery_health,
        files_sync,
    );
    let tooltip_timer = install_tooltip_delay(&window);
    let handle = UiHandle {
        window,
        adapter,
        state,
        timer: slint::Timer::default(),
        tooltip_timer,
        status_timer,
        rotation_timer,
        alarm,
    };
    start_repaint_driver(&handle, signals, system);
    // The first paint is a refresh, not a timer wait (D1's
    // first-refresh flag, collapsed into an immediate pass).
    handle.refresh();
    // The cold-start harness's moment (chunk-5 plan D5): the mount
    // seam's proxy for "first rendered frame" — after this initial
    // refresh the window's models hold the full first-frame content;
    // the show→presented delta has no public slint 1.18.1 API.
    // Consumed by structured-field selection on a JSON log stream,
    // never by message-text parsing.
    tracing::info!(
        target: "taskboard_perf",
        moment = "first-frame",
        "first-frame moment: initial refresh pushed models to the window"
    );
    Ok(handle)
}

/// The tooltip host facts (the W-3 fold over the round-1 D10 driver):
/// the only per-window differences between the main window's and the
/// alarm window's tooltip machinery — where the placement reads the
/// window geometry and what the globals' adapters resolve to. The
/// shared driver and placement below are written once against this.
trait TooltipHost: slint::ComponentHandle + 'static {
    /// The window's logical extent and the status-strip offset the
    /// tooltip must clear (the alarm window is its own frame — the
    /// offset is zero there).
    fn tooltip_geometry(&self) -> ((f32, f32), f32);
    /// The theme's base scale (the margin/gap multiplier).
    fn tooltip_scale(&self) -> f32;
    /// The shared [`TooltipState`] global adapter.
    fn tooltip_state(&self) -> TooltipState<'_>;
}

impl TooltipHost for AppWindow {
    fn tooltip_geometry(&self) -> ((f32, f32), f32) {
        (
            (self.get_window_w(), self.get_window_h()),
            self.get_status_top(),
        )
    }
    fn tooltip_scale(&self) -> f32 {
        self.global::<Theme>().get_base_scale()
    }
    fn tooltip_state(&self) -> TooltipState<'_> {
        self.global::<TooltipState>()
    }
}

impl TooltipHost for AlarmWindow {
    fn tooltip_geometry(&self) -> ((f32, f32), f32) {
        // The px casts (physical u32 → logical f32): precision loss
        // far below any visible geometry step, the scale.rs precedent.
        #[allow(clippy::cast_precision_loss)]
        let logical = |w: u32, h: u32, scale: f32| (w as f32 / scale, h as f32 / scale);
        let slint_window = self.window();
        let size = slint_window.size();
        let scale = slint_window.scale_factor();
        (logical(size.width, size.height, scale), 0.0)
    }
    fn tooltip_scale(&self) -> f32 {
        self.global::<Theme>().get_base_scale()
    }
    fn tooltip_state(&self) -> TooltipState<'_> {
        self.global::<TooltipState>()
    }
}

/// Arms the tooltip delay driver (usability pass D3; the alarm
/// window's W-3 mounts the same driver): a one-shot slint timer
/// restarted on every `delay-requested` invocation — the invocation
/// path (not property changes) is what makes a re-hover inside the
/// delay window restart it. Fires under the testing backend's mock
/// clock, so the component tests are deterministic.
fn install_tooltip_driver<H: TooltipHost>(window: &H) -> std::rc::Rc<slint::Timer> {
    let tooltip = window.tooltip_state();
    let weak = window.as_weak();
    let timer = std::rc::Rc::new(slint::Timer::default());
    let arm = std::rc::Rc::clone(&timer);
    // The measured tip size (the size hand-off, round-1 D10): shared
    // by the observation callback and the delay fire, so placement
    // lands whenever both facts are present, whichever comes last.
    let tip_size: std::rc::Rc<std::cell::Cell<Option<(f32, f32)>>> =
        std::rc::Rc::new(std::cell::Cell::new(None));
    {
        let weak = weak.clone();
        let tip_size = std::rc::Rc::clone(&tip_size);
        tooltip.on_size_observed(move |w, h| {
            tip_size.set(Some((w, h)));
            if let Some(window) = weak.upgrade() {
                place_tooltip(&window, &tip_size);
            }
        });
    }
    let fire_weak = weak.clone();
    let fire_tip = std::rc::Rc::clone(&tip_size);
    tooltip.on_delay_requested(move || {
        let fire_weak = fire_weak.clone();
        let fire_tip = std::rc::Rc::clone(&fire_tip);
        arm.start(
            slint::TimerMode::SingleShot,
            std::time::Duration::from_millis(TOOLTIP_DELAY_MS),
            move || {
                if let Some(window) = fire_weak.upgrade() {
                    let tooltip = window.tooltip_state();
                    tooltip.set_visible(true);
                    tooltip.set_pending(false);
                    place_tooltip(&window, &fire_tip);
                }
            },
        );
    });
    let dismiss_timer = std::rc::Rc::clone(&timer);
    tooltip.on_dismiss_requested(move || {
        dismiss_timer.stop();
    });
    timer
}

/// Arms the main window's tooltip driver (the `install_seam!`-era
/// wrapper name kept for the install inventory).
fn install_tooltip_delay(window: &AppWindow) -> std::rc::Rc<slint::Timer> {
    install_tooltip_driver(window)
}

/// Arms the alarm window's tooltip driver (W-3, US-3): the same
/// [`install_tooltip_driver`] over the alarm window's host facts.
/// The panel mounts Slint-side; without this driver the pending
/// state would never become visible (the placement hand-off would
/// never land).
fn install_alarm_tooltip(window: &AlarmWindow) -> std::rc::Rc<slint::Timer> {
    install_tooltip_driver(window)
}

/// The placement hand-off (round-1 D10): when the tooltip is visible
/// and its size is known, compute the top-left with the pure
/// [`tooltip::place`] math and mark it placed. Either input may
/// arrive last — both call sites run this.
fn place_tooltip<H: TooltipHost>(window: &H, tip_size: &std::cell::Cell<Option<(f32, f32)>>) {
    let Some((tip_w, tip_h)) = tip_size.get() else {
        return;
    };
    let tooltip = window.tooltip_state();
    if !tooltip.get_visible() {
        return;
    }
    let scale = window.tooltip_scale();
    let (window_size, status_top) = window.tooltip_geometry();
    let input = tooltip::TooltipInput {
        // Slint lengths cross the boundary as plain f32 logical px.
        anchor: (
            tooltip.get_anchor_x(),
            tooltip.get_anchor_y(),
            tooltip.get_anchor_width(),
            tooltip.get_anchor_height(),
        ),
        tip: (tip_w, tip_h),
        window: window_size,
        status_top,
        margin: 8.0 * scale,
        gap: 4.0 * scale,
    };
    let (x, y) = tooltip::place(&input);
    tooltip.set_tip_x(x);
    tooltip.set_tip_y(y);
    tooltip.set_placed(true);
}

/// The tooltip delay (usability D3): a duration, not a layout
/// dimension.
pub const TOOLTIP_DELAY_MS: u64 = 600;

/// Wires the alarm lanes (the window itself is built lazily by the
/// first pass): the button callbacks dispatch the existing engine
/// commands onto the same sender the adapter holds (D-I8's reuse
/// ruling; no new commands). T-22 (#805, 2026-11-15) supersedes the
/// recorded "mouse-only surface" note: the window gained keyboard
/// parity — a window-local selection walk and the three verbs bound
/// in every preset's `AlarmWindow` context, routed through these
/// SAME callbacks (`presentation::alarm_command` is the one
/// constructor — click ≡ key is structural equality). The kiosk
/// fence R3.5.3 is untouched (no window mounts on the appliance;
/// chunk 1's absence hint covers the fence honestly). The grab
/// posture stays WM-dependent as recorded: a `no-frame`
/// `always-on-top` window holds focus where the window manager
/// grants it (on Wayland both properties no-op by construction).
fn install_alarm_lanes(
    commands: mpsc::Sender<StateCommand>,
    boot_offset: chrono::FixedOffset,
) -> AlarmLanes {
    AlarmLanes {
        window: std::cell::RefCell::new(None),
        commands,
        rows: std::rc::Rc::new(std::cell::RefCell::new(Vec::new())),
        boot_offset,
    }
}

/// The attention channel (D-6): request — never focus. The types come
/// through slint's own `unstable-winit-030` re-export (no direct winit
/// dependency enters any manifest); a non-winit backend fails
/// `has_winit_window` and the channel no-ops structurally.
fn request_attention(window: &AlarmWindow) {
    use slint::winit_030::{WinitWindowAccessor, winit};
    let slint_window = window.window();
    if !slint_window.has_winit_window() {
        return;
    }
    slint_window.with_winit_window(|w| {
        w.request_user_attention(Some(winit::window::UserAttentionType::Critical));
    });
}

/// The restore clamp's monitor source (#412, D5): the current
/// monitor's rect as a minted [`WindowGeometry`], or `None` when
/// unknowable — the `request_attention` precedent: the types come
/// through slint's own `unstable-winit-030` re-export, a non-winit
/// backend fails `has_winit_window`, and the caller's clamp
/// degrades to a structural identity no-op. No monitor (or no
/// readable rect) is equally `None` — the fallback is never guessed.
fn observe_current_monitor_rect(
    slint_window: &slint::Window,
) -> Option<crate::geometry::WindowGeometry> {
    use slint::winit_030::WinitWindowAccessor;
    if !slint_window.has_winit_window() {
        return None;
    }
    slint_window
        .with_winit_window(|w| {
            let monitor = w
                .current_monitor()
                .or_else(|| w.available_monitors().next())?;
            let position = monitor.position();
            let size = monitor.size();
            crate::geometry::WindowGeometry::new(
                i64::from(position.x),
                i64::from(position.y),
                i64::from(size.width),
                i64::from(size.height),
            )
        })
        .flatten()
}

/// Starts the D1 repaint driver: a repeating slint `Timer` on the
/// slint thread that drains the engine-signal and system-event
/// receivers (non-blocking; `Lagged` counts as changed — chunk 1's
/// recorded semantics), detects the wall-minute boundary (the
/// reminders §7 time repaint) and the wall-second boundary (r4 D17's
/// per-second tick, gated on [`adapter::Adapter`]'s
/// `seconds_surfaces_active`), and refreshes when anything fired.
fn start_repaint_driver(
    handle: &UiHandle,
    mut signals: broadcast::Receiver<EngineSignal>,
    mut system: broadcast::Receiver<SystemEvent>,
) {
    let weak = handle.window.as_weak();
    let adapter = Rc::clone(&handle.adapter);
    let alarm = handle.alarm.clone();
    let state = Arc::clone(&handle.state);
    let minute = std::cell::Cell::new(None::<i64>);
    let second = SecondTick::default();
    handle.timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(adapter::REPAINT_CADENCE_MS),
        move || {
            let Some(window) = weak.upgrade() else { return };
            // The signal half of the old single `dirty` (r4 decision
            // 5's restructure): receiver drains + delivery health.
            // The time boundaries live separately so the per-second
            // tick can never run the minute-cadence alarm pass.
            let mut signal_dirty = false;
            loop {
                match signals.try_recv() {
                    Ok(_) => signal_dirty = true,
                    Err(broadcast::error::TryRecvError::Lagged(_)) => {
                        signal_dirty = true;
                        break;
                    }
                    Err(
                        broadcast::error::TryRecvError::Empty
                        | broadcast::error::TryRecvError::Closed,
                    ) => break,
                }
            }
            let mut events = Vec::new();
            loop {
                match system.try_recv() {
                    // `Shutdown` is inert here (the app-side exit
                    // watcher owns quit); the rest are refresh
                    // triggers — and the connector episodes feed the
                    // settings liveness map (round-1 D8).
                    Ok(event) => {
                        events.push(event);
                        signal_dirty = true;
                    }
                    Err(broadcast::error::TryRecvError::Lagged(_)) => {
                        signal_dirty = true;
                        break;
                    }
                    Err(
                        broadcast::error::TryRecvError::Empty
                        | broadcast::error::TryRecvError::Closed,
                    ) => break,
                }
            }
            if !events.is_empty() {
                adapter.borrow_mut().record_system_events(&events);
            }
            // The signal lanes' push (W-5/W-7): cheap two-property
            // writes per tick — the ConfigReload lane and the
            // degraded-boot badge ride the same cadence.
            adapter.borrow_mut().push_signal_lanes(&window);
            // The delivery-health drain (round-3 chunk 7, D31): the
            // same non-blocking poll — a changed snapshot pushes the
            // chip and counts as changed (the Lagged semantics' twin:
            // strictly better delivery only clears the surface, so a
            // missed tick can never strand a stale failure chip).
            if adapter.borrow_mut().drain_delivery_health(&window) {
                signal_dirty = true;
            }
            // The files-sync chip drain (DR-8 chunk 4, D-FH5): the same
            // non-blocking poll — a changed chip snapshot repaints
            // within the tick.
            if adapter.borrow_mut().drain_files_sync(&window) {
                signal_dirty = true;
            }
            // The mount auto-listings' drain (round-6 D-6.7): the
            // same non-blocking poll — a settled listing fills the
            // connector's rows and refreshes.
            if adapter.borrow_mut().drain_auto_listings(&window) {
                signal_dirty = true;
            }
            // The settings reply drain (D25b): the non-blocking poll
            // under the same cadence — a settled reply refreshes.
            adapter.borrow_mut().drain_setting_replies(&window);
            // The board-reconcile preview's drain (OP1 US-3, D-4): the
            // same non-blocking poll — a settled reply lands the
            // letter's counts (or the typed failure fact disarms).
            adapter.borrow_mut().drain_reconcile_preview(&window);
            // The export run reply drain (the J2 export plan W-5,
            // D-5): the same non-blocking poll — a settled typed
            // outcome lifts the busy posture and the
            // `export-outcome-shown` fold lands it (the callback
            // fires OUTSIDE the adapter borrow — the re-entrancy
            // law).
            if adapter.borrow_mut().poll_export_run() {
                window.invoke_export_outcome_shown();
            }
            // The preview/copy reply drains (the D2 preview plan
            // W-3): the same non-blocking polls — a settled reply
            // folds through the `export_preview_shown` seam (the
            // callback fires OUTSIDE the adapter borrow — the
            // re-entrancy law).
            if adapter.borrow_mut().poll_export_preview() || adapter.borrow_mut().poll_export_copy()
            {
                window.invoke_export_preview_shown();
            }
            // The remediation reply drain (the D2 command plan W-6):
            // the same non-blocking poll — a settled typed outcome
            // folds through the `status_remediation_outcome_shown`
            // seam (outside the borrow; the fold re-queries, D-3).
            if adapter.borrow_mut().poll_status_remediation() {
                window.invoke_status_remediation_outcome_shown();
            }
            // The status reply drain (OP3 W-2): the same cadence — a
            // settled reply folds the panel's typed facts.
            adapter.borrow_mut().drain_status_reply(&window);
            // One clock read per tick feeds both boundaries (r4
            // decision 5). The second boundary fires only while the
            // adapter's `seconds_surfaces_active` gate holds; the cell
            // tracks the wall second regardless, so the first active
            // second after re-activation fires immediately.
            let mut minute_boundary = false;
            let now = chrono::Utc::now();
            let wall_minute = now.timestamp() / 60;
            if minute.get() != Some(wall_minute) {
                minute.set(Some(wall_minute));
                minute_boundary = true;
            }
            let second_boundary =
                second.crossed(adapter.borrow().seconds_surfaces_active, now.timestamp());
            let time_boundary = minute_boundary || second_boundary;
            // The notice's expiry rides the same cadence tick's wall
            // clock (no UI-held timer); the push is cheap enough to
            // run unconditionally.
            adapter.borrow_mut().push_notice(&window);
            if signal_dirty || time_boundary {
                if time_boundary {
                    // The wall clock moved, the state pointer did not —
                    // the time-derived rows (badges, due-soon, day
                    // window, D17's summary total) need the full derive
                    // regardless of the unchanged-refresh guard (#463):
                    // the total derives from (state, now) and `now` is
                    // outside the state Arc.
                    adapter.borrow_mut().refresh_forced(&window);
                } else {
                    adapter.borrow_mut().refresh(&window);
                }
            }
            // The alarm pass (D-I9.2) rides the driver's two existing
            // wake branches: a state change (signal_dirty) or the
            // wall-minute boundary (time passage for the elapsed
            // phrases + the level-triggered attention re-assert). The
            // per-second tick is deliberately NOT a branch — its
            // cadence is minute-level + signals; a 1 Hz alarm pass
            // would be the restructure's regression.
            if (signal_dirty || minute_boundary)
                && let Some(lanes) = alarm.as_ref()
            {
                run_alarm_pass(lanes, &state, minute_boundary);
            }
            // The geometry capture (#412, D4): the tick tail's
            // unconditional sample — the one production sampler. The
            // capture rides the tick so a move or resize becomes a
            // typed request within one cadence; the forwarder's
            // quiet window coalesces the burst.
            adapter.borrow_mut().capture_window_geometry(&window);
        },
    );
}

/// The wall-second boundary detector (r4 D17, §2 decision 5): an
/// extracted, unit-testable cell — no new slint `Timer`, no UI-held
/// timer state. The driver polls it at [`adapter::REPAINT_CADENCE_MS`].
#[derive(Default)]
pub(crate) struct SecondTick(std::cell::Cell<Option<i64>>);

impl SecondTick {
    /// True exactly on the tick where the wall second changed **while
    /// `active`**. The cell tracks the wall second even while
    /// inactive, so the activation tick itself never refires the
    /// current second (the opening refresh just pushed the value) and
    /// the first boundary that arrives while active fires at once —
    /// no stale-second skip.
    fn crossed(&self, active: bool, wall_second: i64) -> bool {
        let changed = self.0.get() != Some(wall_second);
        if changed {
            self.0.set(Some(wall_second));
        }
        active && changed
    }
}

/// The repaint driver's alarm half, detached from `UiHandle` so the
/// closure can hold cheap clones: derive + open/hide + attention (see
/// the mount tests, which drive it directly).
fn run_alarm_pass(
    lanes: &std::rc::Rc<AlarmLanes>,
    state: &Arc<ArcSwap<AppState>>,
    minute_boundary: bool,
) {
    let now = chrono::Utc::now();
    let published = state.load();
    let rows = presentation::alarm_window_rows(
        &published,
        &published.settings.reminder_defaults(),
        published.settings.day_calendar(lanes.boot_offset),
        now,
    );
    drop(published);
    let gained = presentation::attention_due(&rows, &lanes.rows.borrow());
    if presentation::alarm_window_open(&rows) {
        // Lazy build (the mount grows no window until an alarm waits):
        // the pass runs on the slint thread, so construction is legal
        // here. A failed build degrades that channel to a no-op pass —
        // logged, never fatal.
        let built = match lanes.window.borrow_mut().take() {
            Some(window) => Some(window),
            None => match AlarmWindow::new() {
                Ok(window) => {
                    install_alarm_callbacks(&window, &lanes.commands, &lanes.rows);
                    Some(window)
                }
                Err(err) => {
                    tracing::warn!(%err, "alarm window: construction failed (visual-only)");
                    None
                }
            },
        };
        let Some(window) = built else {
            *lanes.rows.borrow_mut() = rows;
            return;
        };
        let model: Vec<AlarmRowModel> = rows
            .iter()
            .map(|row| AlarmRowModel {
                title: row.title.clone().into(),
                phrase: presentation::notification_phrase(row.occurrence, now).into(),
            })
            .collect();
        window.set_rows(slint::ModelRc::new(slint::VecModel::from(model)));
        // The selection walk's clamp (T-22): the selected row tracks
        // the roster — a shrinking set clamps to the last row; a
        // single row is pre-selected (index 0, the mount default).
        let selected = window.get_selected_row();
        let clamped = if rows.is_empty() {
            0
        } else {
            selected.clamp(0, i32::try_from(rows.len() - 1).unwrap_or(i32::MAX))
        };
        window.set_selected_row(clamped);
        if let Err(err) = window.show() {
            tracing::warn!(%err, "alarm window: show failed");
        }
        if gained || minute_boundary {
            request_attention(&window);
        }
        // Held again: the pass owns the lifetime.
        *lanes.window.borrow_mut() = Some(window);
    } else if let Some(window) = lanes.window.borrow_mut().take()
        && let Err(err) = window.hide()
    {
        tracing::warn!(%err, "alarm window: hide failed");
        // Dropped: a drained set tears the window down again.
    }
    *lanes.rows.borrow_mut() = rows;
}

// -- the W-2 drag-position seam (US-2/S2, #1308) ---------------------
//
// The drag strip's delta path, extracted behind a small typed seam so
// the tests assert the accumulator and the platform arms without a
// real window manager. The Wayland arm is the compositor-driven
// interactive move (journey plan R-2 as amended 2026-11-24):
// `xdg_toplevel.move(seat, serial)` reached through winit's
// `Window::drag_window()` via slint's `unstable-winit-030` re-export
// (the `request_attention` precedent — no direct winit dependency
// enters any manifest). The logged no-op is the FALLBACK arm:
// taken only when the seam cannot produce a placement channel
// (non-winit backend, or a Wayland compositor refusal) — a typed
// outcome, never a panic, never a wrong-position bug.

/// The typed outcome of one drag event (US-2/S2's platform arms).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DragApply {
    /// The delta applied: the window's position moved to the given
    /// logical coordinates (the delta-accumulator arm — X11/Windows
    /// and every platform honoring client positioning).
    Delta { x: f32, y: f32 },
    /// The compositor-driven interactive move was requested (the
    /// Wayland arm): the gesture is compositor-owned for its
    /// duration; client deltas are ignored.
    CompositorMove,
    /// The fallback arm: no placement channel — a logged no-op.
    Noop,
}

/// Why a compositor-move request refuses: unsupported by the current
/// platform or backend (typed, not textual).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompositorMoveUnsupported;

/// The placement sink the drag applier acts through: the live
/// window's position read-modify-write (logical px throughout) and
/// the compositor-move request. The seam the tests fake.
pub trait AlarmPlacementSink {
    /// The window's current position in logical px (the read side of
    /// the read-modify-write — never a cached origin).
    fn position(&self) -> (f32, f32);
    /// Moves the window to the given logical px position.
    fn set_position(&self, x: f32, y: f32);
    /// Requests the compositor-driven interactive move
    /// (`xdg_toplevel.move`): `Ok` means the compositor owns the
    /// gesture from the press serial onward.
    ///
    /// # Errors
    /// `CompositorMoveUnsupported` when the platform or backend
    /// refuses the interactive move (typed, not textual).
    fn request_compositor_move(&self) -> Result<(), CompositorMoveUnsupported>;
    /// Whether any placement channel exists (a non-winit backend
    /// has none — the fallback arm's precondition).
    fn placement_available(&self) -> bool;
}

/// Which gesture engine owns the drag (decided at the strip press).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DragArm {
    /// The client applies deltas (X11/Windows posture).
    Delta,
    /// The compositor moves the window (Wayland posture, R-2 amended).
    Compositor,
    /// No placement channel — the fallback no-op.
    Noop,
}

/// The drag-delta position applier (W-2, US-2/S2). `press` decides
/// the platform arm; `drag_by` accumulates deltas in delta mode as a
/// read-modify-write against the sink's LIVE position (trap 3: a
/// hide/show cycle between drag events must never teleport the
/// window — there is no cached origin to go stale).
pub struct DragApplier<S: AlarmPlacementSink> {
    sink: S,
    arm: Option<DragArm>,
    wayland_session: bool,
}

impl<S: AlarmPlacementSink> DragApplier<S> {
    /// Constructs the applier with the session posture injected —
    /// `wayland_session` selects the compositor-driven arm at the
    /// press. The test seam: the drag probe drives both postures
    /// without a real Wayland compositor.
    pub fn with_session(sink: S, wayland_session: bool) -> Self {
        Self {
            sink,
            arm: None,
            wayland_session,
        }
    }

    /// The strip press (US-2/S1): decide the platform arm. Under
    /// Wayland the compositor-driven move is requested here — the
    /// press event carries the fresh pointer serial winit needs —
    /// and its outcome decides between the compositor and fallback
    /// arms; everywhere else the delta accumulator takes over.
    ///
    /// # Panics
    /// Never for a freshly constructed applier: `press` sets the arm
    /// immediately before reading it (the `expect` is unreachable —
    /// it exists to convert the `Option` into the return type).
    pub fn press(&mut self) -> DragArm {
        self.arm = Some(if !self.sink.placement_available() {
            DragArm::Noop
        } else if self.wayland_session {
            match self.sink.request_compositor_move() {
                Ok(()) => DragArm::Compositor,
                // A Wayland refusal has no client-side fallback
                // (`set_position` no-ops there too) — the fallback
                // no-op keeps the posture "never a wrong-position bug".
                Err(CompositorMoveUnsupported) => DragArm::Noop,
            }
        } else {
            DragArm::Delta
        });
        self.arm.expect("the arm is set immediately above")
    }

    /// One strip move (US-2/S2): the accumulated delta applied as a
    /// read-modify-write against the live position. In compositor or
    /// fallback mode the delta is dropped (typed outcome).
    pub fn drag_by(&mut self, dx: f32, dy: f32) -> DragApply {
        match self.arm {
            Some(DragArm::Delta) => {
                let (x, y) = self.sink.position();
                let (nx, ny) = (x + dx, y + dy);
                self.sink.set_position(nx, ny);
                DragApply::Delta { x: nx, y: ny }
            }
            Some(DragArm::Compositor) => {
                tracing::debug!("alarm window drag: the compositor owns the gesture");
                DragApply::CompositorMove
            }
            None | Some(DragArm::Noop) => {
                tracing::debug!("alarm window drag: no placement channel — no-op");
                DragApply::Noop
            }
        }
    }
}

/// The Wayland session posture: detected once per sink construction
/// from the standard Wayland socket variables. Inexact by design —
/// a false positive on a non-Wayland box degrades to the fallback
/// no-op after a compositor-move refusal, never to a wrong position.
fn wayland_session() -> bool {
    std::env::var_os("WAYLAND_DISPLAY").is_some() || std::env::var_os("WAYLAND_SOCKET").is_some()
}

/// The real placement sink over the lazily mounted alarm window: the
/// weak handle upgrades per call (the window is torn down by a
/// drained roster at any moment; the drag dies with it).
struct AlarmWindowSink {
    window: slint::Weak<AlarmWindow>,
}

impl AlarmPlacementSink for AlarmWindowSink {
    fn position(&self) -> (f32, f32) {
        let Some(window) = self.window.upgrade() else {
            return (0.0, 0.0);
        };
        let slint_window = window.window();
        let scale = slint_window.scale_factor();
        let p = slint_window.position();
        // The px cast (physical i32 → logical f32): precision loss
        // far below any visible geometry step, the scale.rs precedent.
        #[allow(clippy::cast_precision_loss)]
        let logical = (p.x as f32 / scale, p.y as f32 / scale);
        logical
    }

    fn set_position(&self, x: f32, y: f32) {
        if let Some(window) = self.window.upgrade() {
            window
                .window()
                .set_position(slint::LogicalPosition::new(x, y));
        }
    }

    fn request_compositor_move(&self) -> Result<(), CompositorMoveUnsupported> {
        use slint::winit_030::WinitWindowAccessor;
        let Some(window) = self.window.upgrade() else {
            return Err(CompositorMoveUnsupported);
        };
        window
            .window()
            .with_winit_window(slint::winit_030::winit::window::Window::drag_window)
            .ok_or(CompositorMoveUnsupported)?
            .map_err(|_| CompositorMoveUnsupported)
    }

    fn placement_available(&self) -> bool {
        use slint::winit_030::WinitWindowAccessor;
        self.window
            .upgrade()
            .is_some_and(|w| w.window().has_winit_window())
    }
}

/// The alarm window's callback wiring: the three verbs index-keyed
/// over the shared rows cell, each dispatching exactly one engine
/// command (D-I8); the Escape arm; the W-2 drag seams over the
/// position applier; the W-3 tooltip driver. Public for the journey
/// suites (the established component-journey seam pattern — the
/// golden-visuals host mounts the same window directly). A full
/// inbox degrades to a logged drop, never a panic.
pub fn install_alarm_callbacks(
    window: &AlarmWindow,
    commands: &mpsc::Sender<StateCommand>,
    rows: &std::rc::Rc<std::cell::RefCell<Vec<presentation::AlarmRow>>>,
) {
    /// Resolves a button index to its row (a stray index degrades to a
    /// no-op), then dispatches one command; a full inbox logs the drop.
    fn on_row(
        rows: &std::rc::Rc<std::cell::RefCell<Vec<presentation::AlarmRow>>>,
        sender: &mpsc::Sender<StateCommand>,
        action: &'static str,
        command: impl Fn(&presentation::AlarmRow) -> StateCommand + 'static,
    ) -> impl Fn(i32) + 'static {
        let sink = std::rc::Rc::clone(rows);
        let sender = sender.clone();
        move |index| {
            let Ok(index) = usize::try_from(index) else {
                return;
            };
            let Some(row) = sink.borrow().get(index).cloned() else {
                return;
            };
            if let Err(err) = sender.try_send(command(&row)) {
                tracing::warn!(%err, "alarm window: {action} command dropped");
            }
        }
    }
    window.on_dismiss(on_row(rows, commands, "dismiss", |row| {
        presentation::alarm_command(row, presentation::AlarmVerb::Dismiss)
    }));
    window.on_snooze(on_row(rows, commands, "snooze", |row| {
        presentation::alarm_command(row, presentation::AlarmVerb::Snooze)
    }));
    window.on_cancel(on_row(rows, commands, "cancel", |row| {
        presentation::alarm_command(row, presentation::AlarmVerb::Cancel)
    }));
    // The Escape arm (T-22): the window-local close — committing
    // nothing (the buttons and the d/s/c keys remain the only verbs
    // that mutate). The next pass re-shows if rows still wait.
    {
        let weak = window.as_weak();
        window.on_escape_requested(move || {
            if let Some(w) = weak.upgrade() {
                let _ = w.hide();
            }
        });
    }
    // The W-2 drag seams (US-2/S1–S2): the press decides the
    // platform arm, the moves accumulate through the applier. The
    // applier state rides a shared cell (the two callbacks split the
    // press from the moves); `request_attention` is never armed by
    // drag motion — the applier touches only the window position.
    {
        let applier = std::rc::Rc::new(std::cell::RefCell::new(DragApplier::with_session(
            AlarmWindowSink {
                window: window.as_weak(),
            },
            wayland_session(),
        )));
        let press = std::rc::Rc::clone(&applier);
        window.on_drag_start(move || {
            let arm = press.borrow_mut().press();
            tracing::debug!(?arm, "alarm window drag: strip press");
        });
        window.on_drag_by(move |dx, dy| {
            applier.borrow_mut().drag_by(dx, dy);
        });
    }
    // The W-3 tooltip driver (US-3): the delay timer, the size
    // hand-off and the placement run against this window; the panel
    // mounts Slint-side when the raised state pends.
    install_alarm_tooltip(window);
}

impl UiHandle {
    /// The D1 refresh: a deterministic, timer-free full re-derive
    /// pass over the current state snapshot — guarded (#463): an
    /// unchanged snapshot skips the derive+diff, the cheap wipe and
    /// settings tail still run. The repaint timer calls this; tests
    /// may call it directly.
    ///
    /// The guard is identity-of-the-state-Arc, so anything the derive
    /// reads that is NOT carried in the state Arc (presentation-side
    /// fields on the adapter) never trips it — mutating such a field
    /// and calling this method silently skips the derive. Those
    /// mutations must go through the adapter's forced verbs
    /// (`adapter::Adapter::set_view_context`, `force_derive`) or
    /// `adapter::Adapter::refresh_forced` (see the `refresh_forced`
    /// contract on the adapter).
    pub fn refresh(&self) {
        if let Some(window) = self.window.as_weak().upgrade() {
            self.adapter.borrow_mut().refresh(&window);
        }
    }

    /// The exit-effect counter's read side (design §7.3 step 10 /
    /// chunk decision D6): the keyboard-journey suite (an integration
    /// binary) asserts the typed quit outcome without killing the
    /// platform. Presentation state, not new behaviour.
    #[must_use]
    pub fn quit_requests(&self) -> usize {
        self.adapter.borrow().quit_requests
    }

    /// The settings reply drain (round-1 chunk 3, D25b): the same
    /// non-blocking poll the repaint timer runs every cadence tick.
    /// Public for the component journeys (the established
    /// [`UiHandle`]-seam pattern): the test plays the app half by
    /// answering a drained request's oneshot, then drives the drain.
    pub fn drain_setting_replies(&self) {
        if let Some(window) = self.window.as_weak().upgrade() {
            self.adapter.borrow_mut().drain_setting_replies(&window);
        }
    }

    /// The board-reconcile preview's drain (OP1 US-3, D-4): the same
    /// non-blocking poll the repaint timer runs every cadence tick.
    /// Public for the component journeys (the established
    /// [`UiHandle`]-seam pattern): the test plays the app half by
    /// answering a drained request's oneshot, then drives the drain.
    pub fn drain_reconcile_preview(&self) {
        if let Some(window) = self.window.as_weak().upgrade() {
            self.adapter.borrow_mut().drain_reconcile_preview(&window);
        }
    }

    /// The mount auto-listings' drain (round-6 D-6.7): the same
    /// non-blocking poll the repaint timer runs every cadence tick.
    /// Public for the component journeys (the established
    /// [`UiHandle`]-seam pattern): the test plays the app half by
    /// answering a drained request's oneshot, then drives the drain.
    pub fn drain_auto_listings(&self) {
        if let Some(window) = self.window.as_weak().upgrade() {
            self.adapter.borrow_mut().drain_auto_listings(&window);
        }
    }

    /// The export run reply drain (the J2 export plan W-5, D-5): the
    /// same non-blocking poll the repaint timer runs every cadence
    /// tick. Public for the component journeys (the established
    /// [`UiHandle`]-seam pattern): the test plays the app half by
    /// answering a drained request's oneshot, then drives the drain.
    pub fn drain_export_run(&self) {
        if let Some(window) = self.window.as_weak().upgrade() {
            let settled = self.adapter.borrow_mut().poll_export_run();
            if settled {
                window.invoke_export_outcome_shown();
            }
        }
    }

    /// The preview/copy reply drains (the D2 preview plan W-3): the
    /// same non-blocking polls the cadence tick runs. Public for the
    /// component journeys (the established [`UiHandle`]-seam
    /// pattern): the test plays the app half by answering the drained
    /// request's oneshot, then drives the drain.
    pub fn drain_export_preview(&self) {
        if let Some(window) = self.window.as_weak().upgrade() {
            let settled = self.adapter.borrow_mut().poll_export_preview();
            if settled {
                window.invoke_export_preview_shown();
            }
        }
    }

    /// The copy twin of [`Self::drain_export_preview`].
    pub fn drain_export_copy(&self) {
        if let Some(window) = self.window.as_weak().upgrade() {
            let settled = self.adapter.borrow_mut().poll_export_copy();
            if settled {
                window.invoke_export_preview_shown();
            }
        }
    }

    /// The remediation reply drain (the D2 command plan W-6): the
    /// same non-blocking poll; the fold re-queries (D-3's post-fact
    /// refresh).
    pub fn drain_status_remediation(&self) {
        if let Some(window) = self.window.as_weak().upgrade() {
            let settled = self.adapter.borrow_mut().poll_status_remediation();
            if settled {
                window.invoke_status_remediation_outcome_shown();
            }
        }
    }

    /// The status reply drain (OP3 W-2): the same non-blocking poll
    /// the repaint timer runs every cadence tick. Public for the
    /// component journeys (the established [`UiHandle`]-seam
    /// pattern): the test plays the app half by answering the drained
    /// request's oneshot, then drives the drain.
    pub fn drain_status_reply(&self) {
        if let Some(window) = self.window.as_weak().upgrade() {
            self.adapter.borrow_mut().drain_status_reply(&window);
        }
    }

    /// One delivery-health drain (round-3 chunk 7, D31): the same
    /// non-blocking watch poll the repaint timer runs every cadence
    /// tick. Public for the component journeys (the established
    /// [`UiHandle`]-seam pattern): the test plays the app half by
    /// sending on the watch, then drives the drain.
    pub fn drain_delivery_health(&self) -> bool {
        if let Some(window) = self.window.as_weak().upgrade() {
            self.adapter.borrow_mut().drain_delivery_health(&window)
        } else {
            false
        }
    }

    /// One files-sync chip drain (DR-8 chunk 4, D-FH5): the same
    /// non-blocking watch poll the repaint timer runs every cadence
    /// tick. Public for the component journeys (the established
    /// [`UiHandle`]-seam pattern). A `None` receiver (the substrate
    /// off) never reports a change — the chip stays hidden.
    pub fn drain_files_sync(&self) -> bool {
        if let Some(window) = self.window.as_weak().upgrade() {
            self.adapter.borrow_mut().drain_files_sync(&window)
        } else {
            false
        }
    }

    /// One geometry capture (#412): the same tick-tail sample the
    /// repaint driver runs every cadence. Public for the component
    /// journeys (the established [`UiHandle`]-seam pattern): the test
    /// plays the window manager through the public window setters,
    /// then drives the capture.
    pub fn capture_window_geometry(&self) {
        if let Some(window) = self.window.as_weak().upgrade() {
            self.adapter.borrow_mut().capture_window_geometry(&window);
        }
    }

    /// One connector-liveness episode (round-1 chunk 3, D8): the
    /// connector-named alias of [`UiHandle::observe_system_event`],
    /// kept for the round-1 callers. The tick loop pushes the notice
    /// *before* the guarded `refresh` (the push is cheap enough to run
    /// unconditionally); the seam replays that order, because
    /// `refresh`'s unchanged early-return (#463) would otherwise skip
    /// the notice half forever (issue #860).
    pub fn observe_connector_episode(&self, event: &taskboard_domain::SystemEvent) {
        self.observe_system_event(event);
    }

    /// The system-event observation seam (the small-gated journeys
    /// plan W-5/W-7): records one broadcast episode through the same
    /// fold the live drain rides and pushes both signal lanes — the
    /// journeys' injection point for `ConfigReload` and
    /// `JournalDegraded` (the connector episodes' seam precedent).
    /// Public for the component journeys (broadcast injection needs a
    /// live engine; the journeys' harness has none).
    pub fn observe_system_event(&self, event: &taskboard_domain::SystemEvent) {
        if let Some(window) = self.window.as_weak().upgrade() {
            let mut adapter = self.adapter.borrow_mut();
            adapter.record_system_event(event);
            adapter.push_notice(&window);
            adapter.push_signal_lanes(&window);
            adapter.refresh(&window);
        }
    }

    /// The window component's read seam for the integration-test
    /// harness (design §10 component tier): journeys assert through
    /// the generated getters and the a11y tree exactly as the
    /// in-crate component tests do. Read-only by convention — the
    /// tests mutate state through the fake engine's `ArcSwap`, never
    /// by pushing window properties.
    #[must_use]
    pub fn window(&self) -> &AppWindow {
        &self.window
    }

    /// Routes one action through the adapter (the automation/test
    /// seam for the action layer without a keyboard event loop).
    pub fn dispatch_action(&self, action: crate::actions::ActionId) {
        self.adapter.borrow_mut().route(self.window(), action);
    }
}

/// Runs the slint event loop on the calling thread — the process main
/// thread (winit's macOS requirement; the multi-thread tokio runtime's
/// workers keep driving every actor while `block_on` is blocked here).
///
/// # Errors
///
/// [`UiRunError`] — typed, see the variant docs.
pub fn run(handle: UiHandle) -> Result<(), UiRunError> {
    // A quit requested before the loop existed (a shutdown signal
    // racing the boot) is honored here: skip the loop entirely — the
    // caller's shutdown tail runs and the window is never shown.
    if QUIT_REQUESTED_BEFORE_LOOP.swap(false, std::sync::atomic::Ordering::SeqCst) {
        tracing::info!("quit was requested before the event loop started; skipping run");
        return Ok(());
    }
    // Consumes the handle: the window lives for the loop's duration
    // and drops with it when the loop returns.
    let UiHandle { window, .. } = handle;
    window.show().map_err(UiRunError::WindowShow)?;
    EVENT_LOOP_RUNNING.store(true, std::sync::atomic::Ordering::SeqCst);
    slint::run_event_loop().map_err(UiRunError::EventLoop)
}

/// A quit requested before [`run`] started the event loop. The winit
/// backend's proxy `quit_event_loop` reports `Ok` even when the loop
/// does not exist yet and silently drops the request — a shutdown
/// signal racing the boot (hydrate + mount) left the process running
/// forever. [`quit`] parks the request here; [`run`] honors it.
static QUIT_REQUESTED_BEFORE_LOOP: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// Whether [`run`] has started the slint event loop (one loop per
/// process; never unset). See [`event_loop_running`].
static EVENT_LOOP_RUNNING: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// True once [`run`] has started the slint event loop — the only state
/// in which a [`quit`] is guaranteed to be delivered by the backend.
#[must_use]
pub fn event_loop_running() -> bool {
    EVENT_LOOP_RUNNING.load(std::sync::atomic::Ordering::SeqCst)
}

/// Requests the event loop to quit. Also parks the request on
/// [`QUIT_REQUESTED_BEFORE_LOOP`]: a quit landing before [`run`] started
/// the loop is not reliably delivered by the backend, so [`run`] skips
/// straight to shutdown when the parked flag is set. Harmless when the
/// loop is already running (one loop per process).
///
/// # Errors
///
/// [`slint::EventLoopError`] — as reported by the backend (the loop
/// already terminated); the pre-loop parking path returns the backend's
/// own result unchanged.
pub fn quit() -> Result<(), slint::EventLoopError> {
    QUIT_REQUESTED_BEFORE_LOOP.store(true, std::sync::atomic::Ordering::SeqCst);
    slint::quit_event_loop()
}
