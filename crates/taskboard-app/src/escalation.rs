// SPDX-License-Identifier: AGPL-3.0-only
//! The reminder escalation driver (DR-3/4, D-I5's driver half /
//! D-I9): one app-layer process glue task beside the notifier that
//! keeps an `alarm`-insistent awaiting occurrence in the user's face —
//! re-toasts on a cadence through the existing [`crate::notifications::NotificationSink`]
//! port, and a global owned chime through the [`ChimeSink`] seam —
//! and fires a one-shot chime at the fire instant t₀ of every
//! `Normal`-insistence firing (#1438, journey D-1, 2026-11-25): ad-hoc
//! timers (the #1307 completion chime), break-anchored notes, and
//! tracker notes alike. The former "scheduled posture" exception
//! (break/tracker `Normal` notes toast-only) is RETIRED by #1438: a
//! single 0.6 s chime at t₀ is not noise, and the kind → sound
//! contract is now complete — **once-on-firing for every
//! `Insistence::Normal` firing, continuous-until-dismissed for
//! [`Insistence::Alarm`]**. The `Alarm` ladder is unchanged: its +1 min
//! opener is escalation ("you have not reacted"). Insistence still
//! never influences *when* something fires — t₀ is the fire instant
//! itself. Reminders share the timers' chime synthesis and volume
//! (journey D-2 — one sound, no per-kind tonal vocabulary); the
//! per-reminder mute (`ReminderState::muted`, task-shaped) gates the
//! domain's own firing derivation, so a muted reminder produces no
//! awaiting notification at all and therefore no chime; un-muting
//! restores it at the next read.
//!
//! # The muted-environment contract (kiosk posture, D-9/D-6)
//!
//! Audio requires the `DesktopUi` frontend posture AND a
//! Desktop-resolved notification sink (the per-chime verdict,
//! [`audio_verdict`]); `Auto` resolves Desktop only under the desktop
//! posture, so daemon and kiosk deployments are structurally silent —
//! the log trail is the designed channel, for alarms, timers, and
//! every reminder chime alike (#1438's kiosk posture: [`mount_chime`]
//! mounts [`LiveChime`] in its gated state there; US-20 pins the
//! mount). A machine without a usable default audio device (headless,
//! no ALSA/Pulse) degrades to visual-only — and, since #1323 (ruling
//! 38a), the degrade is *retryable*: the mounted chime re-attempts the
//! open on the next demand after a cool-down, and a successful late
//! re-mount re-publishes `Enabled` on the posture watch (the
//! status-bar chip, the Settings caption, and the `StatusPanel` row
//! clear live). The gate itself is re-adjudicated per chime against
//! the *live* published settings, so a `reminders.sink` flip (Live,
//! ruling 66a) re-opens or silences audio in-session. Anything
//! intended to sound must run under the desktop posture.
//!
//! Fences (dispatch §11.3, stage-1 plan §1): no engine change, no new
//! channel topology, no `SystemEvent`/`EngineSignal` variant — the
//! driver only reads the published-state `ArcSwap` and parks on the
//! existing `EngineSignal` broadcast. All audio lives behind
//! [`ChimeSink`] (the workspace's only rodio touchpoint); a failure is
//! logged and degrades to visual-only, never fatal. The cadence and
//! volume constants are named here, never config (D-I9's recorded
//! fence) — the ladder itself is per-reminder insistence data.

use std::collections::HashMap;
use std::sync::Arc;

use chrono::{DateTime, TimeDelta, Utc};
use tokio::sync::broadcast;

use taskboard_domain::{AppState, Clock, EngineSignal, Insistence, Notification, ReminderRef};

use crate::notifications::{NotificationSink, SinkKind};
use crate::ui::FrontendPosture;

// -- the ladder's named constants (the one cite site) -----------------

/// Re-toast #1 opens at t₀ + 1 min (the review fence: "t0 fire, +1 min
/// sound start, 2-min re-toast" — both insistence channels open at +1
/// min; the fire toast itself is the engine's E-20 delivery).
pub(crate) const RE_TOAST_FIRST: TimeDelta = TimeDelta::minutes(1);
/// The re-toast cadence after the opener: t₀+3m, t₀+5m, …
pub(crate) const RE_TOAST_EVERY: TimeDelta = TimeDelta::minutes(2);
/// The global chime's opener (earliest awaiting t₀ + 1 min).
pub const CHIME_FIRST: TimeDelta = TimeDelta::minutes(1);
/// The chime cadence after the opener: every 30 s.
pub const CHIME_EVERY: TimeDelta = TimeDelta::seconds(30);
/// The volume ramp's full-volume bound (earliest t₀ + 5 min).
pub const CHIME_RAMP: TimeDelta = TimeDelta::minutes(5);
/// The ramp's floor volume.
pub const CHIME_LO: f32 = 0.30;
/// The ramp's ceiling (and the hard cap after the ramp).
pub const CHIME_HI: f32 = 1.0;
/// The one-shot chime's volume for every `Normal`-insistence firing
/// (a timer, a break note, a tracker note — one shared chime, journey
/// D-2; no ramp, no cadence; never config, D-I9's recorded fence).
pub const ONE_SHOT_CHIME_VOLUME: f32 = 0.5;

// -- the audio seam (D-13's confinement) ------------------------------

/// The audio failure class (D-8): typed, logged-and-dropped by the
/// driver, never fatal, never a panic. The rodio cause's `Display`
/// rides along at the single wrap site — the enum is the workspace's
/// only audio error surface. Per-chime playback is infallible by
/// construction under rodio 0.23's `Player::connect_new` + `append`
/// path (no fallible step between), so the only failure is the open.
#[derive(Debug, thiserror::Error)]
pub enum AudioError {
    /// The process's default audio sink could not be opened.
    #[error("the default audio sink could not be opened: {0}")]
    Open(String),
}

/// The audio seam: one chime at a volume. The only rodio touchpoint in
/// the workspace; a backend swap never touches surfaces or engine.
pub trait ChimeSink: Send + Sync + std::fmt::Debug {
    /// A failed chime is logged-and-dropped by the caller (typed, never
    /// fatal).
    ///
    /// # Errors
    /// [`AudioError`] when the backend refused the chime; the driver
    /// logs it and continues its cadence.
    fn chime(&self, volume: f32) -> Result<(), AudioError>;
}

/// The mount verdict + observability bundle (ruling 37a's lane, #1322
/// + #1703 direction c): the arc AND the typed posture travel
///   together — a bootstrap test asserts both without touching a device.
#[derive(Debug)]
pub struct ChimeMount {
    /// The process's one chime arc (the escalation driver and the
    /// focus boundary surface share it — one audio stream owner, D-4).
    pub sink: Arc<dyn ChimeSink>,
    /// The mount's seed posture: what the watch was set to at boot.
    pub posture: taskboard_ui_slint::presentation::AudioPosture,
}

/// The pure audio gate (ruling 36a direction b, #1323): the
/// DesktopUi-posture ∧ Desktop-resolved-sink cell is allowed; anything
/// else is `Gated` with its typed reason. Total, unit-tested,
/// consulted per chime — never boot-frozen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioGate {
    /// Chimes may play through the mounted arc.
    Allowed,
    /// Chimes are refused; the reason is the UI's typed posture.
    Gated(taskboard_ui_slint::presentation::AudioGateReason),
}

/// The pure gate matrix: a visible desktop GUI with a
/// Desktop-resolved sink is the one allowed cell (the #236-trap fix —
/// the daemon-default config's bare GUI launch is audio-capable);
/// kiosk and headless postures gate on the frontend, a
/// log-resolved sink on the live sink choice.
#[must_use]
pub fn audio_verdict(posture: FrontendPosture, sink: SinkKind) -> AudioGate {
    match (posture, sink) {
        (FrontendPosture::DesktopUi, SinkKind::Desktop) => AudioGate::Allowed,
        (FrontendPosture::DesktopUi, SinkKind::Log) => {
            AudioGate::Gated(taskboard_ui_slint::presentation::AudioGateReason::SinkChoice)
        }
        (FrontendPosture::Kiosk | FrontendPosture::Headless, _) => {
            AudioGate::Gated(taskboard_ui_slint::presentation::AudioGateReason::Frontend)
        }
    }
}

/// The retry cool-down (#1323): a failed open re-attempts at the next
/// chime demand only after this much time — a device-less machine
/// must not reopen on every ladder rung. A named constant, never
/// config (the D-I9 fence).
pub(crate) const RETRY_COOL_DOWN: TimeDelta = TimeDelta::seconds(30);

/// The live chime (#1323): the process's one always-live chime sink.
/// Per call it re-adjudicates the gate from the *published* settings
/// (a live `reminders.sink` flip re-opens or silences audio
/// in-session), delegates playback to the live inner arc, and — when
/// the inner arc is missing (gated stretch) or failed — re-attempts
/// the open on demand: immediately after a gated stretch turned
/// allowed, otherwise only after [`RETRY_COOL_DOWN`] since the last
/// failure. Every state change re-publishes the typed posture on the
/// watch (the chip/caption/panel surfaces update live).
struct LiveChime {
    frontend: FrontendPosture,
    state: Arc<arc_swap::ArcSwap<AppState>>,
    clock: Arc<dyn Clock>,
    posture_tx: tokio::sync::watch::Sender<taskboard_ui_slint::presentation::AudioPosture>,
    open: Box<dyn Fn() -> Result<Arc<dyn ChimeSink>, AudioError> + Send + Sync>,
    inner: std::sync::Mutex<LiveState>,
}

/// The live arc's state machine (the muted contract, the degrade, and
/// the live arc — one enum, honest per event).
enum LiveState {
    /// An open, playing inner arc.
    Live(Arc<dyn ChimeSink>),
    /// The last open attempt failed; retries wait for the cool-down.
    Failed { cause: String, since: DateTime<Utc> },
    /// The gate refused at the last demand (kiosk/headless or the
    /// sink choice) — no device is held.
    Gated(taskboard_ui_slint::presentation::AudioGateReason),
}

impl std::fmt::Debug for LiveChime {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LiveChime")
            .field("frontend", &self.frontend)
            .finish_non_exhaustive()
    }
}

impl LiveChime {
    /// Publishes the posture only when it actually changed (a watch
    /// send bumps the version even for an equal value; the drains are
    /// cheap but the honest edge is "state changed").
    fn publish(&self, posture: taskboard_ui_slint::presentation::AudioPosture) {
        if self.posture_tx.borrow().to_owned() != posture {
            let _ = self.posture_tx.send(posture);
        }
    }
}

impl ChimeSink for LiveChime {
    fn chime(&self, volume: f32) -> Result<(), AudioError> {
        // The per-demand re-adjudication: the published snapshot is the
        // gate's input, never a boot-frozen fact.
        let sink_kind = crate::notifications::resolve_sink_kind_live(
            self.state.load().settings.reminder_sink,
            self.frontend,
        );
        match audio_verdict(self.frontend, sink_kind) {
            AudioGate::Gated(reason) => {
                // The muted contract: never open the device; the typed
                // no-op the caller's log-and-drop contract expects.
                let mut inner = self
                    .inner
                    .lock()
                    .expect("chime state mutex poisoned by a panic while held");
                if !matches!(&*inner, LiveState::Gated(gated) if *gated == reason) {
                    *inner = LiveState::Gated(reason);
                    self.publish(taskboard_ui_slint::presentation::AudioPosture::Gated { reason });
                }
                Ok(())
            }
            AudioGate::Allowed => {
                let mut inner = self
                    .inner
                    .lock()
                    .expect("chime state mutex poisoned by a panic while held");
                match &*inner {
                    LiveState::Live(live) => return live.chime(volume),
                    LiveState::Failed { cause, since } => {
                        if self.clock.now() - *since < RETRY_COOL_DOWN {
                            // Still cooling down: the honest typed
                            // refusal (the caller logs and drops).
                            return Err(AudioError::Open(cause.clone()));
                        }
                    }
                    // A gated stretch just turned allowed: attempt the
                    // open immediately (the live-flip recovery leg).
                    LiveState::Gated(_) => {}
                }
                match (self.open)() {
                    Ok(live) => {
                        *inner = LiveState::Live(Arc::clone(&live));
                        self.publish(taskboard_ui_slint::presentation::AudioPosture::Enabled);
                        live.chime(volume)
                    }
                    Err(err) => {
                        *inner = LiveState::Failed {
                            cause: err.to_string(),
                            since: self.clock.now(),
                        };
                        self.publish(taskboard_ui_slint::presentation::AudioPosture::Degraded);
                        Err(err)
                    }
                }
            }
        }
    }
}

/// The real chime: the two-tone sample buffer is synthesized once at
/// construction (volume-free — D-14); each chime clones it into a
/// [`rodio::buffer::SamplesBuffer`] and plays it through the process's
/// default sink. The latest [`rodio::Player`] handle is held, replacing
/// any still-held one (a chime that overlaps its predecessor replaces
/// it).
pub(crate) struct RodioChime {
    /// Keeps the output stream (and the mixer) alive for the process
    /// lifetime; [`rodio::stream::MixerDeviceSink::mixer`] reads off it.
    sink: rodio::stream::MixerDeviceSink,
    /// The synthesized buffer, built once.
    samples: Vec<f32>,
    /// The latest player (the volume + replacement surface).
    player: std::sync::Mutex<Option<rodio::Player>>,
}

impl std::fmt::Debug for RodioChime {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RodioChime")
            .field("samples", &self.samples.len())
            .finish_non_exhaustive()
    }
}

impl RodioChime {
    /// Opens the process's default audio sink and synthesizes the chime
    /// buffer. Called once, only when `AppMode::Desktop ∧ SinkKind::Desktop`
    /// (D-9) — a typed failure degrades to [`ChimeSink::disabled`] at
    /// the caller (`mount_chime`), never retried for the process
    /// lifetime.
    ///
    /// # Errors
    /// [`AudioError::Open`] when the default sink could not be opened.
    pub(crate) fn open() -> Result<Self, AudioError> {
        Self::open_with(rodio::stream::DeviceSinkBuilder::open_default_sink)
    }

    /// The injection seam (the tests feed a failing open; the typed
    /// [`rodio::stream::DeviceSinkError::NoDevice`] variant is the
    /// constructible class).
    fn open_with<F>(open: F) -> Result<Self, AudioError>
    where
        F: FnOnce() -> Result<rodio::stream::MixerDeviceSink, rodio::stream::DeviceSinkError>,
    {
        let sink = open().map_err(|err| AudioError::Open(err.to_string()))?;
        Ok(Self {
            sink,
            samples: chime_samples(),
            player: std::sync::Mutex::new(None),
        })
    }
}

impl ChimeSink for RodioChime {
    fn chime(&self, volume: f32) -> Result<(), AudioError> {
        let buffer = rodio::buffer::SamplesBuffer::new(
            std::num::NonZeroU16::new(1).expect("mono channel count"),
            std::num::NonZeroU32::new(CHIME_SAMPLE_RATE).expect("non-zero sample rate"),
            self.samples.clone(),
        );
        // The raw-sample path: `stream::play` would route through the
        // decoder (its `Read + Seek` bound) — the synthesized buffer is
        // a `Source` already, connected straight onto the mixer. The
        // only fallible step is the connection, which cannot fail (an
        // attached mixer never errors at `connect_new`), so a per-chime
        // failure class stays `AudioError`-free by construction.
        let player = rodio::Player::connect_new(self.sink.mixer());
        player.append(buffer);
        player.set_volume(volume.clamp(0.0, 1.0));
        // Replace the still-held predecessor: overlapping chimes do not
        // stack, the latest wins (the re-toast's replacement spirit on
        // the audio channel).
        *self
            .player
            .lock()
            .expect("chime player mutex poisoned by a panic while held") = Some(player);
        Ok(())
    }
}

/// The boot-time audio mount (ruling 36a/37a/38a, #1703/#1322/#1323):
/// consults the pure gate over the *live* published sink choice, seeds
/// the posture watch with the typed verdict, and mounts one
/// always-live [`LiveChime`] — `Gated` mounts it in the gated state
/// (never opens the device; the muted contract), `Allowed` makes one
/// eager open attempt (today's boot behavior): ok → live, seed
/// `Enabled`; err → failed, seed `Degraded`, the warn record keeps
/// today's fields (the journald OBS-13 distinguisher survives). `open`
/// is the construction seam the tests inject into (the arc
/// indirection keeps [`RodioChime`] — and rodio itself — out of this
/// public signature).
pub fn mount_chime(
    frontend: FrontendPosture,
    state: Arc<arc_swap::ArcSwap<AppState>>,
    clock: Arc<dyn Clock>,
    posture_tx: tokio::sync::watch::Sender<taskboard_ui_slint::presentation::AudioPosture>,
    open: impl Fn() -> Result<Arc<dyn ChimeSink>, AudioError> + Send + Sync + 'static,
) -> ChimeMount {
    let sink_kind =
        crate::notifications::resolve_sink_kind_live(state.load().settings.reminder_sink, frontend);
    match audio_verdict(frontend, sink_kind) {
        AudioGate::Gated(reason) => {
            // The muted-environment contract (this module's docs): the
            // gated postures are structurally silent by design — the
            // log trail is the designed channel. This record is the
            // designed boot-time trail, not a defect signal.
            tracing::warn!(
                mode = ?crate::ui::effective_mode(frontend),
                ?sink_kind,
                gate = "desktop-posture-and-desktop-sink",
                "audio disabled by the boot gate: chimes (alarms and timers) are silent under this mode/sink combination"
            );
            let _ =
                posture_tx.send(taskboard_ui_slint::presentation::AudioPosture::Gated { reason });
            ChimeMount {
                sink: Arc::new(LiveChime {
                    frontend,
                    state,
                    clock,
                    posture_tx,
                    open: Box::new(open),
                    inner: std::sync::Mutex::new(LiveState::Gated(reason)),
                }),
                posture: taskboard_ui_slint::presentation::AudioPosture::Gated { reason },
            }
        }
        AudioGate::Allowed => match open() {
            Ok(live) => {
                let _ = posture_tx.send(taskboard_ui_slint::presentation::AudioPosture::Enabled);
                ChimeMount {
                    sink: Arc::new(LiveChime {
                        frontend,
                        state,
                        clock,
                        posture_tx,
                        open: Box::new(open),
                        inner: std::sync::Mutex::new(LiveState::Live(live)),
                    }),
                    posture: taskboard_ui_slint::presentation::AudioPosture::Enabled,
                }
            }
            Err(err) => {
                tracing::warn!(
                    %err,
                    mode = ?crate::ui::effective_mode(frontend),
                    ?sink_kind,
                    "audio unavailable; alarm escalation degrades to visual-only"
                );
                let _ = posture_tx.send(taskboard_ui_slint::presentation::AudioPosture::Degraded);
                let since = clock.now();
                ChimeMount {
                    sink: Arc::new(LiveChime {
                        frontend,
                        state,
                        clock,
                        posture_tx,
                        open: Box::new(open),
                        inner: std::sync::Mutex::new(LiveState::Failed {
                            cause: err.to_string(),
                            since,
                        }),
                    }),
                    posture: taskboard_ui_slint::presentation::AudioPosture::Degraded,
                }
            }
        },
    }
}

// -- synthesis (D-14) -------------------------------------------------

/// The chime's sample rate (mono).
pub(crate) const CHIME_SAMPLE_RATE: u32 = 44_100;
/// The chime's total length: 0.6 s two-tone pattern at the rate.
pub(crate) const CHIME_TOTAL_SAMPLES: usize = 26_460;
/// The raised-cosine fade window (both ends): 10 ms — the speaker
/// never clicks.
pub(crate) const CHIME_FADE_SAMPLES: usize = 441;
/// The first tone (E5) — the first half of the pattern.
pub(crate) const CHIME_TONE_A_HZ: f32 = 659.25;
/// The second tone (A5) — the second half.
pub(crate) const CHIME_TONE_B_HZ: f32 = 880.0;
/// The waveform's peak amplitude (half-scale; structural peak ≤ 1.0).
const CHIME_AMPLITUDE: f32 = 0.5;

/// The pure waveform: mono 44.1 kHz, ~0.6 s two-tone sine (E5 → A5,
/// one tone per half), 10 ms raised-cosine fade-in/out. Volume-free —
/// the ramp is applied at playback via the player's volume.
#[must_use]
pub(crate) fn chime_samples() -> Vec<f32> {
    let total = CHIME_TOTAL_SAMPLES;
    let fade_len = CHIME_FADE_SAMPLES;
    let half = total / 2;
    let rate = CHIME_SAMPLE_RATE;
    (0..total)
        .map(|i| {
            #[allow(clippy::cast_precision_loss)] // a sample index, far below f32 mantissa reach
            let t = i as f32 / rate as f32;
            let omega = if i < half {
                CHIME_TONE_A_HZ
            } else {
                CHIME_TONE_B_HZ
            };
            let tone = (std::f32::consts::TAU * omega * t).sin();
            // Raised-cosine ramps: cos² shaped, 1 in the interior.
            let fade_in = if i < fade_len {
                #[allow(clippy::cast_precision_loss)] // a fade fraction in [0, 1)
                let x = i as f32 / fade_len as f32;
                0.5 - 0.5 * (std::f32::consts::PI * x).cos()
            } else {
                1.0
            };
            let fade_out = if i >= total - fade_len {
                #[allow(clippy::cast_precision_loss)] // a fade fraction in (0, 1]
                let x = (total - i) as f32 / fade_len as f32;
                0.5 - 0.5 * (std::f32::consts::PI * x).cos()
            } else {
                1.0
            };
            CHIME_AMPLITUDE * tone * fade_in * fade_out
        })
        .collect()
}

// -- the awaiting predicate (derived, never stored) -------------------

/// Every `alarm`-insistent notification currently awaiting the user:
/// the domain's own derivation, filtered one step. Insistence never
/// influences *when* something fires — only what escalates after.
///
/// The implicit-reminder defaults and the day calendar are read from
/// the published snapshot's own `settings` (round-5 chunk 5, D-5.5):
/// only the device's UTC offset is boot-fixed state the caller holds.
#[must_use]
pub(crate) fn awaiting_alarms(
    state: &AppState,
    offset: chrono::FixedOffset,
    now: DateTime<Utc>,
) -> Vec<Notification> {
    taskboard_domain::active_notifications(
        &state.tasks,
        &state.tracking,
        &state.habits,
        state.settings.day_calendar(offset),
        &state.reminders,
        &state.settings.reminder_defaults(),
        now,
    )
    .into_iter()
    .filter(|note| note.insistence == Insistence::Alarm)
    .collect()
}

/// Every `Normal`-insistence notification currently awaiting: the
/// one-shot channel's derivation, beside [`awaiting_alarms`] (never a
/// widening of that filter — dragging Normal notes into the re-toast
/// cadence would be the wrong shape). Delivered and un-dismissed by
/// the domain derivation; since #1438 (journey D-1, 2026-11-25) the
/// anchor no longer bounds the channel — timers, break notes, and
/// tracker notes all chime once at t₀ (the mute gate lives in the
/// domain derivation itself: a muted task produces no notification).
#[must_use]
pub(crate) fn awaiting_one_shot_chimes(
    state: &AppState,
    offset: chrono::FixedOffset,
    now: DateTime<Utc>,
) -> Vec<Notification> {
    taskboard_domain::active_notifications(
        &state.tasks,
        &state.tracking,
        &state.habits,
        state.settings.day_calendar(offset),
        &state.reminders,
        &state.settings.reminder_defaults(),
        now,
    )
    .into_iter()
    .filter(|note| note.insistence == Insistence::Normal)
    .collect()
}

// -- the pure ladder (D-I9) -------------------------------------------

/// One escalation action the ladder is due to take.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum EscalationAction {
    /// Withdraw-then-deliver this occurrence's toast again.
    ReToast(Notification),
    /// One chime, at this volume (0.0..=1.0, clamped at the seam).
    Chime { volume: f32 },
}

/// What is due NOW, and when to wake next: the pure ladder's output.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct StepOutcome {
    /// At most one `ReToast` per awaiting occurrence and one `Chime` in
    /// total, per call.
    pub(crate) actions: Vec<EscalationAction>,
    /// The next instant any ladder rule fires; `None` ⇒ the caller must
    /// not arm a timer (park on signals only).
    pub(crate) next_due: Option<DateTime<Utc>>,
}

/// The driver's bookkeeping: per-occurrence last re-toast instant, and
/// the global last-chime instant (sound is one channel — D-4).
#[derive(Debug, Default, PartialEq)]
pub(crate) struct LadderMemory {
    last_re_toast: HashMap<(ReminderRef, DateTime<Utc>), DateTime<Utc>>,
    last_chime: Option<DateTime<Utc>>,
    /// The served one-shot firings (exactly-once is guaranteed by
    /// this set, never by the sink). Evicts with the awaiting set
    /// (D-12), survives the Alarm channels' empty-set reset — a chimed
    /// firing still awaiting must not re-chime.
    chimed: std::collections::BTreeSet<(ReminderRef, DateTime<Utc>)>,
}

impl LadderMemory {
    /// Retains only awaiting keys (D-12): a dismissed/snoozed
    /// occurrence's cadence dies with its membership.
    fn evict(&mut self, awaiting: &[Notification]) {
        self.last_re_toast.retain(|key, _| {
            awaiting
                .iter()
                .any(|note| note.reminder == key.0 && note.occurrence == key.1)
        });
    }

    /// The one-shot set's mirror eviction: a dismissed firing's
    /// one-shot record dies with its membership.
    fn evict_one_shots(&mut self, awaiting_normal: &[Notification]) {
        self.chimed.retain(|key| {
            awaiting_normal
                .iter()
                .any(|note| note.reminder == key.0 && note.occurrence == key.1)
        });
    }

    /// The earliest awaiting t₀ (the chime schedule's and ramp's key —
    /// D-4: one global sound stream off the earliest occurrence).
    fn earliest_t0(awaiting: &[Notification]) -> DateTime<Utc> {
        awaiting
            .iter()
            .map(|note| note.occurrence)
            .min()
            .expect("the caller never steps an empty awaiting set")
    }

    /// The next re-toast instant strictly after `last` (or the opener
    /// when no re-toast fired yet) for one occurrence at `t0`.
    fn next_re_toast_after(t0: DateTime<Utc>, last: Option<DateTime<Utc>>) -> DateTime<Utc> {
        match last {
            None => t0 + RE_TOAST_FIRST,
            Some(last) => {
                let elapsed = (last - t0 - RE_TOAST_FIRST).num_seconds().max(0);
                let steps = elapsed / RE_TOAST_EVERY.num_seconds() + 1;
                t0 + RE_TOAST_FIRST + RE_TOAST_EVERY * i32::try_from(steps).unwrap_or(i32::MAX)
            }
        }
    }

    /// The next chime instant strictly after `last` (or the opener),
    /// keyed off the earliest t₀.
    fn next_chime_after(t0min: DateTime<Utc>, last: Option<DateTime<Utc>>) -> DateTime<Utc> {
        match last {
            None => t0min + CHIME_FIRST,
            Some(last) => {
                let elapsed = (last - t0min - CHIME_FIRST).num_seconds().max(0);
                let steps = elapsed / CHIME_EVERY.num_seconds() + 1;
                t0min + CHIME_FIRST + CHIME_EVERY * i32::try_from(steps).unwrap_or(i32::MAX)
            }
        }
    }

    /// The chime volume at instant `c`, ramping [`CHIME_LO`]→[`CHIME_HI`]
    /// over [`CHIME_RAMP`] from the earliest t₀, capped after.
    fn chime_volume(t0min: DateTime<Utc>, c: DateTime<Utc>) -> f32 {
        #[allow(clippy::cast_precision_loss)] // a seconds count on the ramp's scale
        let elapsed = (c - t0min).num_seconds() as f32;
        #[allow(clippy::cast_precision_loss)] // a constant seconds count
        let ramp = CHIME_RAMP.num_seconds() as f32;
        (CHIME_LO + (CHIME_HI - CHIME_LO) * (elapsed / ramp)).clamp(CHIME_LO, CHIME_HI)
    }
}

/// One insistence step: what is due NOW, and when to wake next. Pure:
/// in → (actions, bookkeeping transition, next deadline); no I/O, no
/// clock reads. `memory` is updated as part of the transition (actions
/// are recorded at their actual instants). Derivation rule: an action
/// is due iff its scheduled instant ≤ `now` and no equal-or-later
/// action of the same channel has been recorded — and at most one
/// action per channel per call fires even if several instants piled up
/// behind a descheduling (bounded: one re-toast per occurrence per
/// interval, D-5).
///
/// # Panics
/// Never: an empty awaiting set is the caller's contract to park on
/// (asserted by returning `next_due: None`).
#[must_use]
pub(crate) fn escalation_step(
    awaiting: &[Notification],
    memory: &mut LadderMemory,
    now: DateTime<Utc>,
) -> StepOutcome {
    if awaiting.is_empty() {
        // The Alarm channels' bookkeeping dies with the set (D-12); the
        // empty outcome never arms a timer. The completion `chimed` set
        // survives — a chimed timer still awaiting must not re-chime.
        memory.last_re_toast.clear();
        memory.last_chime = None;
        return StepOutcome::default();
    }
    memory.evict(awaiting);
    let t0min = LadderMemory::earliest_t0(awaiting);

    // The re-toast channel: the occurrence whose next scheduled instant
    // is earliest wins (at most one per call — D-5).
    let mut re_toast: Option<(DateTime<Utc>, usize)> = None;
    for (i, note) in awaiting.iter().enumerate() {
        let last = memory
            .last_re_toast
            .get(&(note.reminder, note.occurrence))
            .copied();
        let due = LadderMemory::next_re_toast_after(note.occurrence, last);
        if due <= now && re_toast.as_ref().is_none_or(|(best, _)| due < *best) {
            re_toast = Some((due, i));
        }
    }

    // The chime channel: one global schedule off the earliest t₀.
    let chime_due = LadderMemory::next_chime_after(t0min, memory.last_chime);
    let chime_pending = chime_due <= now;

    let mut actions = Vec::new();
    if let Some((_, i)) = re_toast {
        let note = &awaiting[i];
        memory
            .last_re_toast
            .insert((note.reminder, note.occurrence), now);
        actions.push(EscalationAction::ReToast(note.clone()));
    }
    let mut next_due = None;
    if chime_pending {
        memory.last_chime = Some(now);
        actions.push(EscalationAction::Chime {
            volume: LadderMemory::chime_volume(t0min, now),
        });
    }

    // The next wake: the earliest unrecorded scheduled instant across
    // both channels. Both ladders repeat forever while the set is
    // non-empty, so this is always `Some` here.
    for note in awaiting {
        let last = memory
            .last_re_toast
            .get(&(note.reminder, note.occurrence))
            .copied();
        let due = LadderMemory::next_re_toast_after(note.occurrence, last);
        if next_due.is_none_or(|best| due < best) {
            next_due = Some(due);
        }
    }
    let chime_next = LadderMemory::next_chime_after(t0min, memory.last_chime);
    if next_due.is_none_or(|best| chime_next < best) {
        next_due = Some(chime_next);
    }
    StepOutcome { actions, next_due }
}

/// One one-shot-channel step for the awaiting `Normal` firings: pure,
/// `escalation_step`'s one-shot sibling. A firing whose fire instant
/// t₀ has passed chimes exactly once (at [`ONE_SHOT_CHIME_VOLUME`]) —
/// at the first step at/after t₀, never again; exactly-once rides the
/// memory set, never the sink. A not-yet-due firing contributes only
/// its t₀ to `next_due` (the driver arms on it — D-10). Since #1438
/// (journey D-1, 2026-11-25) the Adhoc timer boundary no longer bounds
/// the channel: break and tracker `Normal` notes chime once like every
/// other Normal firing, on the shared synthesis (journey D-2).
///
/// Eviction runs here (D-12): a dismissed firing's one-shot record
/// dies with its membership (and a muted one re-chimes on unmute —
/// the muted gap evicted its record).
#[must_use]
pub(crate) fn one_shot_chimes(
    awaiting_normal: &[Notification],
    memory: &mut LadderMemory,
    now: DateTime<Utc>,
) -> StepOutcome {
    memory.evict_one_shots(awaiting_normal);
    let mut actions = Vec::new();
    let mut next_due = None;
    for note in awaiting_normal {
        if note.occurrence <= now {
            if memory.chimed.insert((note.reminder, note.occurrence)) {
                actions.push(EscalationAction::Chime {
                    volume: ONE_SHOT_CHIME_VOLUME,
                });
            }
        } else if next_due.is_none_or(|best| note.occurrence < best) {
            next_due = Some(note.occurrence);
        }
    }
    StepOutcome { actions, next_due }
}

// -- the driver task (process glue) -----------------------------------

/// Applies one action at the seams: a re-toast is withdraw-then-deliver
/// (D-3 — replacement, not stacking, at the tracked-handle boundary);
/// both results logged-and-dropped (one lost toast never kills the
/// task). A chime failure is logged-and-dropped (D-8).
async fn apply(sink: &dyn NotificationSink, chime: &dyn ChimeSink, action: EscalationAction) {
    match action {
        EscalationAction::ReToast(note) => {
            if let Err(err) = sink.withdraw(&note.reminder, &note.occurrence).await {
                tracing::debug!(
                    %err,
                    reminder = %note.reminder.text_form(),
                    "escalation: toast withdrawal failed (replacing)"
                );
            }
            if let Err(err) = sink.deliver(&note).await {
                tracing::warn!(
                    %err,
                    reminder = %note.reminder.text_form(),
                    "escalation: re-toast delivery failed"
                );
            }
        }
        EscalationAction::Chime { volume } => {
            if let Err(err) = chime.chime(volume) {
                tracing::warn!(%err, "escalation: chime failed (visual-only)");
            }
        }
    }
}

/// Spawns the escalation driver: parks on the engine-signal broadcast
/// with no armed timer while no awaiting notification (alarm ladder or
/// `Normal` one-shot) exists;
/// wakes on state changes (or its own cadence timer, armed only while
/// an alarm awaits) and steps the pure ladder. Exits when the engine's
/// broadcast closes (D-10); `Lagged` counts as change (the UI's
/// recorded semantics).
#[must_use]
pub fn spawn_escalation_driver(
    state: Arc<arc_swap::ArcSwap<AppState>>,
    offset: chrono::FixedOffset,
    sink: Arc<dyn NotificationSink>,
    chime: Arc<dyn ChimeSink>,
    mut signals: broadcast::Receiver<EngineSignal>,
    clock: Arc<dyn Clock>,
) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        tracing::debug!("escalation: driver started");
        let mut memory = LadderMemory::default();
        loop {
            let now = clock.now();
            // Per-iteration read: the defaults and the day-start time
            // ride the published settings (the publish fires
            // `StateUpdated`, which this driver already selects on).
            let snapshot = state.load();
            let awaiting = awaiting_alarms(&snapshot, offset, now);
            let one_shots = awaiting_one_shot_chimes(&snapshot, offset, now);
            if awaiting.is_empty() && one_shots.is_empty() {
                // Bookkeeping dies with the set (D-12); park on the
                // signal lane with NO timer armed.
                memory = LadderMemory::default();
                match signals.recv().await {
                    Ok(_) | Err(broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(broadcast::error::RecvError::Closed) => {
                        tracing::debug!("escalation: signal channel closed, driver exiting");
                        return;
                    }
                }
            }
            let mut actions = Vec::new();
            let mut next_due = None;
            if !awaiting.is_empty() {
                let outcome = escalation_step(&awaiting, &mut memory, now);
                actions = outcome.actions;
                next_due = outcome.next_due;
            }
            // The one-shot channel: one chime per Normal firing at its
            // t₀ (timers, break notes, tracker notes — #1438), through
            // the same audio owner (one `RodioChime`, D-4).
            let one_shot_step = one_shot_chimes(&one_shots, &mut memory, now);
            actions.extend(one_shot_step.actions);
            if next_due.is_none_or(|best| one_shot_step.next_due.is_some_and(|due| due < best)) {
                next_due = one_shot_step.next_due;
            }
            for action in actions {
                apply(sink.as_ref(), chime.as_ref(), action).await;
            }
            // The Alarm ladder repeats forever while its set is
            // non-empty (`Some` always); the one-shot channel parks
            // once every Normal firing has had its chime — the memory
            // is retained so a later signal never re-chimes a served
            // t₀.
            let Some(next_due) = next_due else {
                match signals.recv().await {
                    Ok(_) | Err(broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(broadcast::error::RecvError::Closed) => {
                        tracing::debug!("escalation: signal channel closed, driver exiting");
                        return;
                    }
                }
            };
            tokio::select! {
                () = tokio::time::sleep((next_due - now).to_std().unwrap_or_default()) => {}
                r = signals.recv() => match r {
                    Ok(_) | Err(broadcast::error::RecvError::Lagged(_)) => {}
                    Err(broadcast::error::RecvError::Closed) => {
                        tracing::debug!("escalation: signal channel closed, driver exiting");
                        return;
                    }
                },
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::Ordering;

    const T0: DateTime<Utc> =
        chrono::DateTime::<Utc>::from_timestamp(1_792_000_000, 0).expect("valid instant");

    fn alarm_note(label: &str, occurrence: DateTime<Utc>) -> Notification {
        let alarm = taskboard_domain::AdhocAlarmId::from_uuid(uuid::Uuid::now_v7());
        Notification {
            insistence: Insistence::Alarm,
            reminder: ReminderRef::Adhoc(alarm),
            anchor: taskboard_domain::ReminderAnchor::Alarm(alarm),
            title: label.to_owned(),
            occurrence,
        }
    }

    // -- M1: the pure ladder ------------------------------------------

    /// A break-anchored alarm note rides the ladder exactly like an
    /// alarm note (D-10): the ladder keys on the insistence snapshot,
    /// never on the anchor — no task affordance exists for a break row.
    #[test]
    fn a_break_anchored_alarm_note_rides_the_ladder() {
        let rule = taskboard_domain::BreakRuleId::from_uuid(uuid::Uuid::now_v7());
        let note = Notification {
            insistence: Insistence::Alarm,
            reminder: ReminderRef::Break(rule),
            anchor: taskboard_domain::ReminderAnchor::Break(rule),
            title: "time for a break".to_owned(),
            occurrence: T0,
        };
        let notes = [note];
        let mut memory = LadderMemory::default();
        // The alarm rung's re-toast schedule is anchor-blind: identical
        // instants for a break note and an alarm note.
        let alarm_only = [alarm_note("tea", T0)];
        let mut alarm_memory = LadderMemory::default();
        for delta in [59_i64, 60, 61, 300, 600] {
            let at = T0 + TimeDelta::seconds(delta);
            let break_fire = escalation_step(&notes, &mut memory, at);
            let alarm_fire = escalation_step(&alarm_only, &mut alarm_memory, at);
            assert_eq!(
                break_fire.actions.len(),
                alarm_fire.actions.len(),
                "the ladder is anchor-blind at +{delta}s"
            );
            assert_eq!(break_fire.next_due, alarm_fire.next_due);
        }
    }

    #[test]
    fn first_re_toast_opens_one_minute_after_the_occurrence() {
        let mut memory = LadderMemory::default();
        let notes = [alarm_note("tea", T0)];
        let early = escalation_step(&notes, &mut memory, T0 + TimeDelta::seconds(59));
        assert!(early.actions.is_empty(), "no action before the opener");
        assert_eq!(early.next_due, Some(T0 + RE_TOAST_FIRST));
        let at = escalation_step(&notes, &mut memory, T0 + RE_TOAST_FIRST);
        // Both insistence channels open at +1 min (the review fence),
        // so the chime rides — the re-toast is the asserted channel.
        assert_eq!(
            at.actions
                .iter()
                .filter(|a| matches!(a, EscalationAction::ReToast(_)))
                .count(),
            1
        );
        assert!(matches!(&at.actions[0], EscalationAction::ReToast(n) if n.occurrence == T0));
    }

    #[test]
    fn re_toasts_hold_the_two_minute_cadence() {
        let mut memory = LadderMemory::default();
        let notes = [alarm_note("tea", T0)];
        // The opener is consumed at +1m; the walk below checks the
        // two-minute cadence that follows it.
        let _ = escalation_step(&notes, &mut memory, T0 + RE_TOAST_FIRST);
        for offset in [3, 5, 7] {
            let step = escalation_step(
                &notes,
                &mut memory,
                T0 + TimeDelta::minutes(offset) - TimeDelta::seconds(1),
            );
            assert_eq!(
                step.actions
                    .iter()
                    .filter(|a| matches!(a, EscalationAction::ReToast(_)))
                    .count(),
                0,
                "no re-toast a second early at +{offset}m (the chime grid is its own channel)"
            );
            let at = escalation_step(&notes, &mut memory, T0 + TimeDelta::minutes(offset));
            assert_eq!(
                at.actions
                    .iter()
                    .filter(|a| matches!(a, EscalationAction::ReToast(_)))
                    .count(),
                1,
                "exactly one re-toast at t₀+{offset}m"
            );
        }
        // The memory transition: a second step at the same instant is
        // silent.
        let again = escalation_step(&notes, &mut memory, T0 + TimeDelta::minutes(7));
        assert!(
            again.actions.is_empty(),
            "the recorded instant deduplicates"
        );
    }

    #[test]
    fn first_chime_opens_one_minute_after_the_earliest_occurrence() {
        let mut memory = LadderMemory::default();
        // Two awaiting occurrences 10 s apart — the global channel keys
        // off the earlier t₀ and one chime serves both (D-4).
        let notes = [
            alarm_note("a", T0),
            alarm_note("b", T0 + TimeDelta::seconds(10)),
        ];
        let early = escalation_step(&notes, &mut memory, T0 + TimeDelta::seconds(59));
        assert_eq!(early.actions, [] as [EscalationAction; 0]);
        let at = escalation_step(&notes, &mut memory, T0 + CHIME_FIRST);
        assert_eq!(
            at.actions
                .iter()
                .filter(|a| matches!(a, EscalationAction::Chime { .. }))
                .count(),
            1,
            "one chime serves both occurrences"
        );
        // ...and the re-toast of the earlier occurrence rides along (its
        // opener coincides with the chime opener).
        assert!(
            at.actions
                .iter()
                .any(|a| matches!(a, EscalationAction::ReToast(_)))
        );
    }

    #[test]
    fn chimes_repeat_every_thirty_seconds() {
        let mut memory = LadderMemory::default();
        let notes = [alarm_note("tea", T0)];
        // The opener (shared with the re-toast) consumes the +1m chime;
        // the next lands at +1m30s.
        let _ = escalation_step(&notes, &mut memory, T0 + CHIME_FIRST);
        let step = escalation_step(
            &notes,
            &mut memory,
            T0 + CHIME_FIRST + CHIME_EVERY - TimeDelta::seconds(1),
        );
        assert!(
            !step
                .actions
                .iter()
                .any(|a| matches!(a, EscalationAction::Chime { .. }))
        );
        let at = escalation_step(&notes, &mut memory, T0 + CHIME_FIRST + CHIME_EVERY);
        assert_eq!(
            at.actions
                .iter()
                .filter(|a| matches!(a, EscalationAction::Chime { .. }))
                .count(),
            1
        );
    }

    #[test]
    fn volume_ramps_thirty_to_hundred_percent_over_five_minutes_capped() {
        let t0min = T0;
        for (offset, lo, hi) in [
            (TimeDelta::minutes(1), 0.43, 0.45),
            (TimeDelta::minutes(3), 0.71, 0.73),
            (TimeDelta::minutes(4) + TimeDelta::seconds(50), 0.97, 0.985),
            (TimeDelta::minutes(6), 1.0, 1.0),
        ] {
            let volume = LadderMemory::chime_volume(t0min, t0min + offset);
            assert!(
                volume >= lo - f32::EPSILON && volume <= hi + f32::EPSILON,
                "volume at +{offset:?}: {volume}"
            );
            if offset < CHIME_RAMP {
                assert!(volume < CHIME_HI, "still ramping at +{offset:?}");
            } else {
                assert!((volume - CHIME_HI).abs() < 1e-6, "capped at +{offset:?}");
            }
        }
    }

    #[test]
    fn a_descheduled_driver_never_bursts() {
        let mut memory = LadderMemory::default();
        let notes = [alarm_note("tea", T0)];
        // Nothing steps between t₀+1m and t₀+4m; one step then fires
        // exactly one re-toast + one chime (D-5) despite three due
        // re-toast instants and five chime instants.
        let step = escalation_step(&notes, &mut memory, T0 + TimeDelta::minutes(4));
        assert_eq!(step.actions.len(), 2);
        assert!(
            step.actions
                .iter()
                .any(|a| matches!(a, EscalationAction::ReToast(_)))
        );
        assert!(
            step.actions
                .iter()
                .any(|a| matches!(a, EscalationAction::Chime { .. }))
        );
        // The next wake lands on a real boundary, not in the past.
        assert!(
            step.next_due
                .is_some_and(|due| due > T0 + TimeDelta::minutes(4))
        );
    }

    #[test]
    fn memory_dies_with_the_awaiting_set() {
        let a = alarm_note("a", T0);
        let b = alarm_note("b", T0 + TimeDelta::seconds(10));
        let mut memory = LadderMemory::default();
        let both = [a.clone(), b.clone()];
        // One action per channel per call: the earlier occurrence's
        // opener lands first, the later one's ten seconds behind it.
        let _ = escalation_step(&both, &mut memory, T0 + TimeDelta::minutes(1));
        assert_eq!(memory.last_re_toast.len(), 1);
        let _ = escalation_step(
            &both,
            &mut memory,
            T0 + TimeDelta::minutes(1) + TimeDelta::seconds(10),
        );
        assert_eq!(memory.last_re_toast.len(), 2);

        // Dismiss one: its re-toast schedule stops (eviction), the
        // other continues.
        let only_b = [b.clone()];
        let step = escalation_step(
            &only_b,
            &mut memory,
            T0 + TimeDelta::minutes(3) + TimeDelta::seconds(10),
        );
        assert_eq!(
            step.actions
                .iter()
                .filter(|a| matches!(a, EscalationAction::ReToast(_)))
                .count(),
            1,
            "the surviving occurrence keeps its cadence"
        );
        assert_eq!(
            memory.last_re_toast.len(),
            1,
            "the dismissed key was evicted"
        );

        // Empty set: the whole memory dies.
        let _ = escalation_step(&[], &mut memory, T0 + TimeDelta::minutes(4));
        assert_eq!(memory.last_re_toast.len(), 0);
        assert_eq!(memory.last_chime, None);
    }

    // -- the completion channel (one-shot Normal timers) --------------

    fn normal_timer_note(label: &str, occurrence: DateTime<Utc>) -> Notification {
        let alarm = taskboard_domain::AdhocAlarmId::from_uuid(uuid::Uuid::now_v7());
        Notification {
            insistence: Insistence::Normal,
            reminder: ReminderRef::Adhoc(alarm),
            anchor: taskboard_domain::ReminderAnchor::Alarm(alarm),
            title: label.to_owned(),
            occurrence,
        }
    }

    #[test]
    fn a_timer_chimes_exactly_once_at_its_fire_instant() {
        let notes = [normal_timer_note("tea done", T0)];
        let mut memory = LadderMemory::default();
        // First step at/after t₀: the one-shot chime, at the named
        // constant volume.
        let at = one_shot_chimes(&notes, &mut memory, T0);
        assert_eq!(at.actions.len(), 1);
        assert!(matches!(
            &at.actions[0],
            EscalationAction::Chime { volume } if *volume == ONE_SHOT_CHIME_VOLUME
        ));
        // A second step (and any later ones): never again.
        for delta in [1_i64, 30, 300] {
            let later = one_shot_chimes(&notes, &mut memory, T0 + TimeDelta::seconds(delta));
            assert!(
                later.actions.is_empty(),
                "the one-shot never repeats at +{delta}s"
            );
            assert_eq!(later.next_due, None, "a served timer arms nothing");
        }
    }

    #[test]
    fn no_completion_chime_before_t0_but_the_driver_arms_on_it() {
        let notes = [normal_timer_note("tea done", T0)];
        let mut memory = LadderMemory::default();
        let early = one_shot_chimes(&notes, &mut memory, T0 - TimeDelta::seconds(1));
        assert!(early.actions.is_empty(), "nothing before the fire instant");
        assert_eq!(early.next_due, Some(T0), "the t₀ arms the driver (D-10)");
    }

    #[test]
    fn completion_memory_evicts_with_dismissal() {
        let a = normal_timer_note("a", T0);
        let b = normal_timer_note("b", T0);
        let mut memory = LadderMemory::default();
        let _ = one_shot_chimes(&[a.clone(), b.clone()], &mut memory, T0);
        assert_eq!(memory.chimed.len(), 2);
        // Dismiss `a`: its one-shot record dies with its membership…
        let _ = one_shot_chimes(
            std::slice::from_ref(&b),
            &mut memory,
            T0 + TimeDelta::seconds(1),
        );
        assert_eq!(memory.chimed.len(), 1);
        // …and the Alarm channels' empty-set reset does not resurrect
        // it: `b` stays served across any number of `escalation_step`s.
        let _ = escalation_step(&[alarm_note("alarm", T0)], &mut memory, T0 + CHIME_FIRST);
        let _ = escalation_step(&[], &mut memory, T0 + CHIME_FIRST);
        let again = one_shot_chimes(std::slice::from_ref(&b), &mut memory, T0 + CHIME_FIRST);
        assert!(again.actions.is_empty(), "a served timer never re-chimes");
        // The empty completion set (both dismissed) clears the set.
        let _ = one_shot_chimes(&[], &mut memory, T0 + CHIME_FIRST);
        assert_eq!(memory.chimed.len(), 0);
    }

    #[test]
    fn a_break_anchored_normal_note_chimes_once_like_a_timer() {
        // #1438 (journey D-1, 2026-11-25): the anchor no longer bounds
        // the one-shot channel — a break-anchored Normal note rides the
        // identical once-at-t₀ contract (the retired toast-only
        // exception's replacement pin).
        let rule = taskboard_domain::BreakRuleId::from_uuid(uuid::Uuid::now_v7());
        let break_note = Notification {
            insistence: Insistence::Normal,
            reminder: ReminderRef::Break(rule),
            anchor: taskboard_domain::ReminderAnchor::Break(rule),
            title: "posture".to_owned(),
            occurrence: T0,
        };
        let mut memory = LadderMemory::default();
        let step = one_shot_chimes(
            std::slice::from_ref(&break_note),
            &mut memory,
            T0 + TimeDelta::minutes(5),
        );
        assert_eq!(step.actions.len(), 1, "exactly the one-shot chime");
        assert!(matches!(
            &step.actions[0],
            EscalationAction::Chime { volume } if *volume == ONE_SHOT_CHIME_VOLUME
        ));
        assert_eq!(step.next_due, None, "a served firing arms nothing");
        // Never again, while it stays awaiting.
        let later = one_shot_chimes(&[break_note], &mut memory, T0 + TimeDelta::minutes(6));
        assert!(later.actions.is_empty(), "the one-shot never repeats");
    }

    #[test]
    fn the_one_shot_volume_is_a_named_fraction() {
        assert!(
            (0.0..=1.0).contains(&ONE_SHOT_CHIME_VOLUME),
            "the constant must be a valid playback volume"
        );
        assert_eq!(ONE_SHOT_CHIME_VOLUME, 0.5, "the plan-named value");
    }

    // -- M3: synthesis (structural, no audio device) ------------------

    #[test]
    fn chime_samples_are_structurally_sound() {
        let samples = chime_samples();
        assert_eq!(
            samples.len(),
            CHIME_TOTAL_SAMPLES,
            "length = the named constant"
        );
        let peak = samples.iter().fold(0.0_f32, |m, s| m.max(s.abs()));
        assert!(peak <= 1.0, "peak {peak} exceeds full scale");
        assert!(peak > 0.1, "the waveform is not silent");
        // The raised-cosine fades: both edges start/end near silence.
        assert!(samples[0].abs() < 0.01, "the fade-in starts silent");
        assert!(
            samples[samples.len() - 1].abs() < 0.01,
            "the fade-out ends silent"
        );
        // The two tones dominate the two halves: the mean square of each
        // half is well above a silent floor.
        for half in [&samples[..samples.len() / 2], &samples[samples.len() / 2..]] {
            let energy: f32 = half.iter().map(|s| s * s).sum();
            #[allow(clippy::cast_precision_loss)] // a mean over 13k samples
            let mean = energy / half.len() as f32;
            assert!(mean > 0.001, "the half carries a tone");
        }
    }

    // -- M3: the audio seam -------------------------------------------

    /// The typed open-failure class the mount seam feeds (the rodio
    /// cause string rides along; no rodio type leaks past this shape).
    fn rodio_error_string() -> String {
        rodio::stream::DeviceSinkError::NoDevice.to_string()
    }

    /// The pure gate matrix (US-60/AC-1+AC-2's trap pin): the
    /// `DesktopUi` ∧ Desktop-sink cell is allowed (the daemon-config ×
    /// desktop-GUI pair — today covered only implicitly, the issue's
    /// named verification gap); the log-resolved sink gates on the
    /// live choice; kiosk and headless gate on the frontend.
    #[test]
    fn the_audio_verdict_matrix_pins_the_trap_pair() {
        let cells = [
            (
                FrontendPosture::DesktopUi,
                SinkKind::Desktop,
                AudioGate::Allowed,
            ),
            (
                FrontendPosture::DesktopUi,
                SinkKind::Log,
                AudioGate::Gated(taskboard_ui_slint::presentation::AudioGateReason::SinkChoice),
            ),
            (
                FrontendPosture::Kiosk,
                SinkKind::Desktop,
                AudioGate::Gated(taskboard_ui_slint::presentation::AudioGateReason::Frontend),
            ),
            (
                FrontendPosture::Kiosk,
                SinkKind::Log,
                AudioGate::Gated(taskboard_ui_slint::presentation::AudioGateReason::Frontend),
            ),
            (
                FrontendPosture::Headless,
                SinkKind::Desktop,
                AudioGate::Gated(taskboard_ui_slint::presentation::AudioGateReason::Frontend),
            ),
            (
                FrontendPosture::Headless,
                SinkKind::Log,
                AudioGate::Gated(taskboard_ui_slint::presentation::AudioGateReason::Frontend),
            ),
        ];
        for (posture, sink, expected) in cells {
            assert_eq!(
                audio_verdict(posture, sink),
                expected,
                "{posture:?} x {sink:?}"
            );
        }
    }

    /// A published settings snapshot with the named sink choice (the
    /// gate's live input).
    fn sink_state(choice: taskboard_domain::ReminderSinkChoice) -> AppState {
        let mut state = AppState::default();
        state.settings.reminder_sink = choice;
        state
    }

    /// The mount matrix: the gated seed never invokes the factory (the
    /// muted contract — no device is touched) and the mounted sink
    /// answers the typed no-op; the allowed+ok seed delegates the
    /// first chime to the eager boot open.
    #[test]
    fn the_mount_matrix_seeds_the_watch_and_spares_the_device() {
        let clock = Arc::new(taskboard_domain::test_support::ManualClock::default());
        clock.set(T0);

        // Gated (kiosk): the factory is never invoked.
        let open_calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let factory_calls = Arc::clone(&open_calls);
        let (tx, rx) =
            tokio::sync::watch::channel(taskboard_ui_slint::presentation::AudioPosture::default());
        let mount = mount_chime(
            FrontendPosture::Kiosk,
            Arc::new(arc_swap::ArcSwap::from_pointee(sink_state(
                taskboard_domain::ReminderSinkChoice::Auto,
            ))),
            clock.clone(),
            tx,
            move || {
                factory_calls.fetch_add(1, Ordering::SeqCst);
                unreachable!("the gated seed never opens the device")
            },
        );
        assert_eq!(
            mount.posture,
            taskboard_ui_slint::presentation::AudioPosture::Gated {
                reason: taskboard_ui_slint::presentation::AudioGateReason::Frontend,
            }
        );
        assert_eq!(
            rx.borrow().to_owned(),
            taskboard_ui_slint::presentation::AudioPosture::Gated {
                reason: taskboard_ui_slint::presentation::AudioGateReason::Frontend,
            }
        );
        assert!(
            mount.sink.chime(ONE_SHOT_CHIME_VOLUME).is_ok(),
            "the gated mount is the typed no-op — never fails the caller"
        );
        assert_eq!(open_calls.load(Ordering::SeqCst), 0, "no device touched");

        // Allowed + ok: the eager boot open feeds the first chime.
        let inner = Arc::new(RecordingChime::default());
        let inner_for_factory = Arc::clone(&inner);
        let open_calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let factory_calls = Arc::clone(&open_calls);
        let (tx, rx) =
            tokio::sync::watch::channel(taskboard_ui_slint::presentation::AudioPosture::default());
        let mount = mount_chime(
            FrontendPosture::DesktopUi,
            Arc::new(arc_swap::ArcSwap::from_pointee(sink_state(
                taskboard_domain::ReminderSinkChoice::Desktop,
            ))),
            clock,
            tx,
            move || {
                factory_calls.fetch_add(1, Ordering::SeqCst);
                Ok(Arc::clone(&inner_for_factory) as Arc<dyn ChimeSink>)
            },
        );
        assert_eq!(
            mount.posture,
            taskboard_ui_slint::presentation::AudioPosture::Enabled
        );
        assert_eq!(
            rx.borrow().to_owned(),
            taskboard_ui_slint::presentation::AudioPosture::Enabled
        );
        mount
            .sink
            .chime(ONE_SHOT_CHIME_VOLUME)
            .expect("the live arc plays");
        assert_eq!(
            chime_calls(&inner),
            [ONE_SHOT_CHIME_VOLUME],
            "the chime delegated to the boot open's arc"
        );
        assert_eq!(open_calls.load(Ordering::SeqCst), 1, "one eager open");
    }

    /// The degrade is retryable (#1323, ruling 38a): a failed boot
    /// open seeds `Degraded` and refuses within the cool-down; after
    /// it, the next demand re-attempts — success re-publishes
    /// `Enabled` and later demands delegate without reopening. Manual
    /// clock, zero sleeps.
    #[test]
    fn audio_init_failure_degrades_then_retries_after_the_cool_down() {
        let fail = Arc::new(std::sync::atomic::AtomicBool::new(true));
        let inner = Arc::new(RecordingChime::default());
        let inner_for_factory = Arc::clone(&inner);
        let open_calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let factory_calls = Arc::clone(&open_calls);
        let fail_seam = Arc::clone(&fail);
        let clock = Arc::new(taskboard_domain::test_support::ManualClock::default());
        clock.set(T0);
        let (tx, rx) =
            tokio::sync::watch::channel(taskboard_ui_slint::presentation::AudioPosture::default());
        let mount = mount_chime(
            FrontendPosture::DesktopUi,
            Arc::new(arc_swap::ArcSwap::from_pointee(sink_state(
                taskboard_domain::ReminderSinkChoice::Desktop,
            ))),
            clock.clone(),
            tx,
            move || {
                factory_calls.fetch_add(1, Ordering::SeqCst);
                if fail_seam.load(Ordering::SeqCst) {
                    Err(AudioError::Open(rodio_error_string()))
                } else {
                    Ok(Arc::clone(&inner_for_factory) as Arc<dyn ChimeSink>)
                }
            },
        );
        // The boot failure: the degrade seed and the typed refusal.
        assert_eq!(
            mount.posture,
            taskboard_ui_slint::presentation::AudioPosture::Degraded
        );
        assert_eq!(
            rx.borrow().to_owned(),
            taskboard_ui_slint::presentation::AudioPosture::Degraded
        );
        assert!(
            mount.sink.chime(0.5).is_err(),
            "within the cool-down the demand refuses typed"
        );
        assert_eq!(
            chime_calls(&inner),
            [] as [f32; 0],
            "no playback reached any arc"
        );

        // The recovery leg: past the cool-down with the factory
        // healed, the next demand re-opens and plays.
        fail.store(false, Ordering::SeqCst);
        clock.set(T0 + RETRY_COOL_DOWN);
        mount
            .sink
            .chime(ONE_SHOT_CHIME_VOLUME)
            .expect("the late re-mount plays");
        assert_eq!(chime_calls(&inner), [ONE_SHOT_CHIME_VOLUME]);
        assert_eq!(
            rx.borrow().to_owned(),
            taskboard_ui_slint::presentation::AudioPosture::Enabled,
            "the successful late re-mount re-publishes Enabled"
        );
        // A further demand delegates to the live arc without another
        // open attempt.
        mount.sink.chime(0.25).expect("the live arc plays again");
        assert_eq!(chime_calls(&inner), [ONE_SHOT_CHIME_VOLUME, 0.25]);
        assert_eq!(
            open_calls.load(Ordering::SeqCst),
            2,
            "boot attempt + one retry — no reopen while live"
        );
    }

    /// The live flip (US-65/AC-1's audio half): a gated mount whose
    /// published sink choice flips to Desktop opens on the next chime
    /// demand and re-publishes `Enabled` — the gate is per-demand,
    /// never boot-frozen.
    #[test]
    fn the_gated_to_allowed_live_flip_opens_on_the_next_chime() {
        let state = Arc::new(arc_swap::ArcSwap::from_pointee(sink_state(
            taskboard_domain::ReminderSinkChoice::Log,
        )));
        let inner = Arc::new(RecordingChime::default());
        let inner_for_factory = Arc::clone(&inner);
        let open_calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let factory_calls = Arc::clone(&open_calls);
        let clock = Arc::new(taskboard_domain::test_support::ManualClock::default());
        clock.set(T0);
        let (tx, rx) =
            tokio::sync::watch::channel(taskboard_ui_slint::presentation::AudioPosture::default());
        let mount = mount_chime(
            FrontendPosture::DesktopUi,
            Arc::clone(&state),
            clock,
            tx,
            move || {
                factory_calls.fetch_add(1, Ordering::SeqCst);
                Ok(Arc::clone(&inner_for_factory) as Arc<dyn ChimeSink>)
            },
        );
        assert_eq!(
            mount.posture,
            taskboard_ui_slint::presentation::AudioPosture::Gated {
                reason: taskboard_ui_slint::presentation::AudioGateReason::SinkChoice,
            }
        );
        mount
            .sink
            .chime(0.5)
            .expect("the gated state is the typed no-op");
        assert_eq!(open_calls.load(Ordering::SeqCst), 0, "still gated");

        // The live sink flip: the next demand opens and plays.
        state.store(Arc::new(sink_state(
            taskboard_domain::ReminderSinkChoice::Desktop,
        )));
        mount
            .sink
            .chime(ONE_SHOT_CHIME_VOLUME)
            .expect("the flip re-opens the device");
        assert_eq!(open_calls.load(Ordering::SeqCst), 1);
        assert_eq!(chime_calls(&inner), [ONE_SHOT_CHIME_VOLUME]);
        assert_eq!(
            rx.borrow().to_owned(),
            taskboard_ui_slint::presentation::AudioPosture::Enabled
        );
    }

    // -- M2: the awaiting predicate + the driver loop -----------------

    fn awaiting_notification_state() -> (AppState, taskboard_domain::AdhocAlarmId) {
        let id = taskboard_domain::AdhocAlarmId::from_uuid(uuid::Uuid::now_v7());
        let mut state = AppState::default();
        state.reminders.alarms.insert(
            id,
            taskboard_domain::AdhocAlarm {
                insistence: Insistence::Alarm,
                id,
                label: "tea".to_owned(),
                fire_at: T0,
                created_at: T0 - TimeDelta::hours(1),
            },
        );
        state
            .reminders
            .deliveries
            .insert(taskboard_domain::ReminderDelivery {
                reminder: ReminderRef::Adhoc(id),
                occurrence: T0,
                delivered_at: T0,
            });
        (state, id)
    }

    /// A delivered, Normal-insistent tracker nudge rides the same
    /// notification lane the ladder filters — the genericity pin (#504
    /// D-6): the filter reads insistence, never the ref family.
    fn tracker_row_state() -> AppState {
        use taskboard_domain::habit::{Habit, HabitClocks, HabitTarget, NonZeroCount};
        let habit_id = taskboard_domain::HabitId::from_uuid(uuid::Uuid::now_v7());
        let mut state = AppState::default();
        state.habits.habits.insert(
            habit_id,
            Habit {
                id: habit_id,
                board: taskboard_domain::BoardId::from_uuid(uuid::Uuid::now_v7()),
                title: "stretch".to_owned(),
                description: String::new(),
                target: HabitTarget::PerDay(NonZeroCount::new(1).unwrap()),
                order: 0,
                anchor_time: Some(chrono::NaiveTime::from_hms_opt(0, 30, 0).unwrap()),
                anchor_day: None,
                scheduled_days: None,
                reminder: None,
                clocks: HabitClocks::all(T0 - TimeDelta::hours(1)),
                continued_from: None,
                deleted: false,
                by: None,

                paused_until: None,
                pause_span: None,
            },
        );
        let occurrence = T0 - chrono::TimeDelta::try_minutes(30).expect("30 min"); // the window's anchor reading (00:30, midnight day start)
        state
            .reminders
            .deliveries
            .insert(taskboard_domain::ReminderDelivery {
                reminder: ReminderRef::Tracker(habit_id),
                occurrence,
                delivered_at: occurrence,
            });
        state
    }

    #[test]
    fn a_normal_tracker_row_never_enters_the_awaiting_set_and_disturbs_no_alarm() {
        // The tracker row alone: the ladder sees nothing.
        assert_eq!(
            awaiting_alarms(&tracker_row_state(), utc(), T0 + TimeDelta::minutes(1)),
            [] as [taskboard_domain::Notification; 0]
        );
        // Beside an awaiting alarm: exactly the alarm, unperturbed.
        let (mut state, alarm_id) = awaiting_notification_state();
        let tracker = tracker_row_state();
        state.habits = tracker.habits.clone();
        state
            .reminders
            .deliveries
            .extend(tracker.reminders.deliveries.iter().copied());
        let awaiting = awaiting_alarms(&state, utc(), T0 + TimeDelta::minutes(1));
        assert_eq!(awaiting.len(), 1);
        assert!(
            matches!(awaiting[0].anchor, taskboard_domain::ReminderAnchor::Alarm(a) if a == alarm_id)
        );
    }

    fn utc() -> chrono::FixedOffset {
        chrono::FixedOffset::east_opt(0).unwrap()
    }

    /// The recording sink: ordered `(deliver | withdraw, reminder,
    /// occurrence)` records (the `CollectingSink` pattern).
    #[derive(Default)]
    struct FakeSink {
        records: std::sync::Mutex<Vec<(&'static str, ReminderRef, DateTime<Utc>)>>,
        fail_deliver: std::sync::atomic::AtomicBool,
    }

    impl std::fmt::Debug for FakeSink {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("FakeSink")
        }
    }

    impl NotificationSink for FakeSink {
        fn deliver<'a>(
            &'a self,
            notification: &'a Notification,
        ) -> std::pin::Pin<
            Box<
                dyn std::future::Future<Output = Result<(), crate::notifications::NotifyError>>
                    + Send
                    + 'a,
            >,
        > {
            Box::pin(async move {
                self.records.lock().expect("sink records").push((
                    "deliver",
                    notification.reminder,
                    notification.occurrence,
                ));
                if self.fail_deliver.load(Ordering::SeqCst) {
                    return Err(crate::notifications::NotifyError);
                }
                Ok(())
            })
        }

        fn withdraw<'a>(
            &'a self,
            reminder: &'a ReminderRef,
            occurrence: &'a DateTime<Utc>,
        ) -> std::pin::Pin<
            Box<
                dyn std::future::Future<Output = Result<(), crate::notifications::NotifyError>>
                    + Send
                    + 'a,
            >,
        > {
            Box::pin(async move {
                self.records.lock().expect("sink records").push((
                    "withdraw",
                    *reminder,
                    *occurrence,
                ));
                Ok(())
            })
        }
    }

    /// The recording chime fake (D-7's faked-sink seam): a mutex Vec
    /// of requested volumes — the typed trigger record, never audio
    /// output.
    #[derive(Default)]
    struct RecordingChime {
        calls: std::sync::Mutex<Vec<f32>>,
    }

    impl std::fmt::Debug for RecordingChime {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("RecordingChime")
        }
    }

    impl ChimeSink for RecordingChime {
        fn chime(&self, volume: f32) -> Result<(), AudioError> {
            self.calls.lock().expect("chime records").push(volume);
            Ok(())
        }
    }

    fn chime_calls(chime: &RecordingChime) -> Vec<f32> {
        chime.calls.lock().expect("chime records").clone()
    }

    /// The silent chime fake (the driver journeys' baseline: the
    /// retired `DisabledChime`'s typed no-op, as a test fake — fakes
    /// over production no-ops).
    #[derive(Debug, Default)]
    struct SilentChime;

    impl ChimeSink for SilentChime {
        fn chime(&self, _volume: f32) -> Result<(), AudioError> {
            Ok(())
        }
    }

    /// The delivered Normal ad-hoc timer state (the timer overlay's
    /// shape: `ReminderRef::Adhoc` ∧ `Insistence::Normal`).
    fn normal_timer_state() -> AppState {
        let id = taskboard_domain::AdhocAlarmId::from_uuid(uuid::Uuid::now_v7());
        let mut state = AppState::default();
        state.reminders.alarms.insert(
            id,
            taskboard_domain::AdhocAlarm {
                insistence: Insistence::Normal,
                id,
                label: "tea".to_owned(),
                fire_at: T0,
                created_at: T0 - TimeDelta::hours(1),
            },
        );
        state
            .reminders
            .deliveries
            .insert(taskboard_domain::ReminderDelivery {
                reminder: ReminderRef::Adhoc(id),
                occurrence: T0,
                delivered_at: T0,
            });
        state
    }

    #[test]
    fn awaiting_alarms_filters_the_domain_view_to_alarm() {
        let (mut state, id) = awaiting_notification_state();
        // A normal-insistence alarm alongside: filtered out.
        let normal = taskboard_domain::AdhocAlarmId::from_uuid(uuid::Uuid::now_v7());
        state.reminders.alarms.insert(
            normal,
            taskboard_domain::AdhocAlarm {
                insistence: Insistence::Normal,
                id: normal,
                label: "quiet".to_owned(),
                fire_at: T0,
                created_at: T0 - TimeDelta::hours(1),
            },
        );
        state
            .reminders
            .deliveries
            .insert(taskboard_domain::ReminderDelivery {
                reminder: ReminderRef::Adhoc(normal),
                occurrence: T0,
                delivered_at: T0,
            });
        let awaiting = awaiting_alarms(&state, utc(), T0 + TimeDelta::minutes(1));
        assert_eq!(awaiting.len(), 1, "only the alarm-insistent row survives");
        assert_eq!(awaiting[0].insistence, Insistence::Alarm);
        assert_eq!(awaiting[0].reminder, ReminderRef::Adhoc(id));
    }

    #[tokio::test(start_paused = true)]
    async fn re_toast_is_withdraw_then_deliver() {
        // D-3 pinned at the lowest layer: one ReToast's apply records
        // exactly [Withdraw, Deliver] for the same key.
        let sink = Arc::new(FakeSink::default());
        let notes = [alarm_note("tea", T0)];
        let mut memory = LadderMemory::default();
        let outcome = escalation_step(&notes, &mut memory, T0 + TimeDelta::minutes(1));
        let action = outcome
            .actions
            .iter()
            .find_map(|a| match a {
                EscalationAction::ReToast(n) => Some(n.clone()),
                EscalationAction::Chime { .. } => None,
            })
            .expect("a re-toast is due at the opener");
        apply(
            sink.as_ref(),
            &SilentChime,
            EscalationAction::ReToast(action),
        )
        .await;
        let records = sink.records.lock().expect("records").clone();
        assert_eq!(records.len(), 2);
        assert_eq!(records[0].0, "withdraw");
        assert_eq!(records[1].0, "deliver");
        assert_eq!(
            records[0].1, records[1].1,
            "the same (reminder, occurrence) key"
        );
        assert_eq!(records[0].2, records[1].2);
    }

    #[tokio::test(start_paused = true)]
    async fn failed_delivery_does_not_kill_the_driver() {
        // The D-R13 consumer discipline, one layer up: both cadence
        // actions still flow after the first delivery errs.
        let sink = Arc::new(FakeSink {
            fail_deliver: std::sync::atomic::AtomicBool::new(true),
            ..FakeSink::default()
        });
        let notes = [alarm_note("tea", T0)];
        let mut memory = LadderMemory::default();
        let outcome = escalation_step(&notes, &mut memory, T0 + TimeDelta::minutes(1));
        for action in outcome.actions {
            apply(sink.as_ref(), &SilentChime, action).await;
        }
        let records = sink.records.lock().expect("records").clone();
        assert_eq!(records.len(), 2, "withdraw + deliver both attempted");
        assert_eq!(records[1].0, "deliver");
    }

    #[tokio::test(start_paused = true)]
    async fn the_driver_wakes_only_while_an_alarm_awaits() {
        let state = Arc::new(arc_swap::ArcSwap::from_pointee(AppState::default()));
        let (signals_tx, _keepalive) = broadcast::channel::<EngineSignal>(8);
        let sink = Arc::new(FakeSink::default());
        let clock = Arc::new(taskboard_domain::test_support::ManualClock::default());
        clock.set(T0);
        let driver = spawn_escalation_driver(
            Arc::clone(&state),
            utc(),
            Arc::clone(&sink) as Arc<dyn NotificationSink>,
            Arc::new(SilentChime) as Arc<dyn ChimeSink>,
            signals_tx.subscribe(),
            clock.clone(),
        );

        // Idle: no awaiting alarm — advance 10 min of tokio time; the
        // parked driver never wakes, zero sink calls.
        clock.set(T0 + TimeDelta::minutes(10));
        tokio::time::advance(std::time::Duration::from_secs(600)).await;
        tokio::task::yield_now().await;
        assert!(
            sink.records.lock().expect("records").is_empty(),
            "parked while idle"
        );

        // Swap in an awaiting alarm state + signal: the ladder arms
        // (the fake clock rewinds to t₀ so the opener is a clean +1m
        // cadence from the arm).
        clock.set(T0);
        let (armed, _) = awaiting_notification_state();
        state.store(Arc::new(armed));
        signals_tx.send(EngineSignal::StateUpdated).expect("signal");
        tokio::time::advance(std::time::Duration::from_secs(1)).await;
        tokio::task::yield_now().await;

        // Advance to the opener: the re-toast lands (the chime rides
        // the disabled sink — the re-toast is the observable).
        clock.set(T0 + TimeDelta::minutes(1));
        tokio::time::advance(std::time::Duration::from_secs(60)).await;
        tokio::task::yield_now().await;
        let records = sink.records.lock().expect("records").clone();
        assert!(
            !records.is_empty(),
            "the re-toast landed after the opener: {records:?}"
        );
        assert!(
            records.iter().any(|(kind, _, _)| *kind == "deliver"),
            "a deliver among the records: {records:?}"
        );

        // Dismiss (swap the state back to empty) + signal: advancing
        // further produces nothing.
        state.store(Arc::new(AppState::default()));
        signals_tx.send(EngineSignal::StateUpdated).expect("signal");
        tokio::time::advance(std::time::Duration::from_secs(1)).await;
        tokio::task::yield_now().await;
        clock.set(T0 + TimeDelta::minutes(5));
        let before = sink.records.lock().expect("records").len();
        tokio::time::advance(std::time::Duration::from_secs(300)).await;
        tokio::task::yield_now().await;
        assert_eq!(
            sink.records.lock().expect("records").len(),
            before,
            "the dismissed occurrence's cadence died with its membership"
        );

        // Shut down: dropping the sender closes the broadcast; the
        // driver exits on Closed.
        driver.abort();
        let _ = driver.await;
    }

    #[tokio::test(start_paused = true)]
    async fn normal_insistence_never_escalates() {
        let id = taskboard_domain::AdhocAlarmId::from_uuid(uuid::Uuid::now_v7());
        let mut normal_state = AppState::default();
        normal_state.reminders.alarms.insert(
            id,
            taskboard_domain::AdhocAlarm {
                insistence: Insistence::Normal,
                id,
                label: "quiet".to_owned(),
                fire_at: T0,
                created_at: T0 - TimeDelta::hours(1),
            },
        );
        normal_state
            .reminders
            .deliveries
            .insert(taskboard_domain::ReminderDelivery {
                reminder: ReminderRef::Adhoc(id),
                occurrence: T0,
                delivered_at: T0,
            });
        let state = Arc::new(arc_swap::ArcSwap::from_pointee(normal_state));
        let (_, rx) = broadcast::channel::<EngineSignal>(8);
        let sink = Arc::new(FakeSink::default());
        let clock = Arc::new(taskboard_domain::test_support::ManualClock::default());
        clock.set(T0 + TimeDelta::minutes(30));
        let driver = spawn_escalation_driver(
            state,
            utc(),
            Arc::clone(&sink) as Arc<dyn NotificationSink>,
            Arc::new(SilentChime) as Arc<dyn ChimeSink>,
            rx,
            clock.clone(),
        );
        tokio::time::advance(std::time::Duration::from_mins(30)).await;
        tokio::task::yield_now().await;
        assert!(
            sink.records.lock().expect("records").is_empty(),
            "a normal-insistence awaiting notification never escalates"
        );
        driver.abort();
        let _ = driver.await;
    }

    /// The D-7 trigger pin (#1307): a delivered Normal ad-hoc timer
    /// awaiting produces exactly one chime record at its fire instant,
    /// and no later step produces more. Typed at the `ChimeSink` seam —
    /// the sink is faked, no audio output or log text is asserted.
    #[tokio::test(start_paused = true)]
    async fn a_normal_adhoc_timer_chimes_exactly_once_at_t0_through_the_sink() {
        let state = Arc::new(arc_swap::ArcSwap::from_pointee(normal_timer_state()));
        let (signals_tx, _keepalive) = broadcast::channel::<EngineSignal>(8);
        let sink = Arc::new(FakeSink::default());
        let chime = Arc::new(RecordingChime::default());
        let clock = Arc::new(taskboard_domain::test_support::ManualClock::default());
        clock.set(T0);
        let driver = spawn_escalation_driver(
            Arc::clone(&state),
            utc(),
            Arc::clone(&sink) as Arc<dyn NotificationSink>,
            Arc::clone(&chime) as Arc<dyn ChimeSink>,
            signals_tx.subscribe(),
            clock.clone(),
        );
        signals_tx.send(EngineSignal::StateUpdated).expect("signal");
        tokio::time::advance(std::time::Duration::from_secs(1)).await;
        tokio::task::yield_now().await;

        let calls = chime.calls.lock().expect("chime records").clone();
        assert_eq!(calls.len(), 1, "exactly one chime at t₀: {calls:?}");
        assert_eq!(calls[0], ONE_SHOT_CHIME_VOLUME);
        assert!(
            sink.records.lock().expect("records").is_empty(),
            "the completion channel is chime-only — no re-toast"
        );

        // A second step (and minutes of cadence time) produce no more.
        clock.set(T0 + TimeDelta::minutes(5));
        tokio::time::advance(std::time::Duration::from_secs(300)).await;
        tokio::task::yield_now().await;
        assert_eq!(
            chime.calls.lock().expect("chime records").len(),
            1,
            "the one-shot never repeats"
        );

        // Dismiss (state back to empty) + signal: still exactly one.
        state.store(Arc::new(AppState::default()));
        signals_tx.send(EngineSignal::StateUpdated).expect("signal");
        tokio::time::advance(std::time::Duration::from_secs(1)).await;
        tokio::task::yield_now().await;
        assert_eq!(chime.calls.lock().expect("chime records").len(), 1);
        driver.abort();
        let _ = driver.await;
    }

    /// R2's pin, on the real topology (D-10): a delivery marker exists
    /// only from the fire instant onward (the engine delivers *at* the
    /// due instant), so before t₀ the awaiting derivation sees nothing
    /// and the driver parks — no chime, no busy-wake. The fire's
    /// `StateUpdated` publish is the wake; the first step at/after t₀
    /// lands exactly the one-shot.
    #[tokio::test(start_paused = true)]
    async fn a_timer_is_signal_woken_at_its_fire_publish_and_never_chimes_early() {
        let state = Arc::new(arc_swap::ArcSwap::from_pointee(AppState::default()));
        let (signals_tx, _keepalive) = broadcast::channel::<EngineSignal>(8);
        let chime = Arc::new(RecordingChime::default());
        let clock = Arc::new(taskboard_domain::test_support::ManualClock::default());
        clock.set(T0 - TimeDelta::minutes(1));
        let driver = spawn_escalation_driver(
            Arc::clone(&state),
            utc(),
            Arc::new(crate::notifications::LogSink) as Arc<dyn NotificationSink>,
            Arc::clone(&chime) as Arc<dyn ChimeSink>,
            signals_tx.subscribe(),
            clock.clone(),
        );
        // Pre-t₀: idle state, a change signal, minutes of cadence time
        // — parked, nothing sounds.
        signals_tx.send(EngineSignal::StateUpdated).expect("signal");
        tokio::time::advance(std::time::Duration::from_secs(60)).await;
        tokio::task::yield_now().await;
        assert!(
            chime.calls.lock().expect("chime records").is_empty(),
            "nothing before t₀"
        );
        // The fire instant: the engine's delivery marker + publish.
        clock.set(T0);
        state.store(Arc::new(normal_timer_state()));
        signals_tx.send(EngineSignal::StateUpdated).expect("signal");
        tokio::time::advance(std::time::Duration::from_secs(1)).await;
        tokio::task::yield_now().await;
        let calls = chime.calls.lock().expect("chime records").clone();
        assert_eq!(calls.len(), 1, "exactly the one-shot at t₀: {calls:?}");
        assert_eq!(calls[0], ONE_SHOT_CHIME_VOLUME);
        driver.abort();
        let _ = driver.await;
    }

    #[tokio::test]
    async fn the_driver_exits_when_the_broadcast_closes() {
        let (_, rx) = broadcast::channel::<EngineSignal>(8);
        let state = Arc::new(arc_swap::ArcSwap::from_pointee(AppState::default()));
        let clock = Arc::new(taskboard_domain::test_support::ManualClock::default());
        let driver = spawn_escalation_driver(
            state,
            utc(),
            Arc::new(crate::notifications::LogSink) as Arc<dyn NotificationSink>,
            Arc::new(SilentChime) as Arc<dyn ChimeSink>,
            rx,
            clock,
        );
        // The only sender died at the channel's creation binding: the
        // broadcast is already closed, so the driver's first park
        // answers `Closed` and the task exits.
        tokio::time::timeout(std::time::Duration::from_secs(1), driver)
            .await
            .expect("the driver exits on Closed")
            .expect("clean exit");
    }
}
