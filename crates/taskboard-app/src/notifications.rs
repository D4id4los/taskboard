// SPDX-License-Identifier: AGPL-3.0-only
//! The notification sink port (design §6): how a fired reminder
//! notification reaches the user. The v1 implementation is
//! [`LogSink`] — one `tracing` line per delivery; [`DesktopSink`]
//! renders the same payload as a passive desktop toast (D-R12) behind
//! the same unmoved port (D-R11); which one a process uses is
//! boot-time config (D-R13).
//!
//! The module also owns the focus-mode boundary surfaces (issue #600):
//! the [`crate::focus::FocusBoundarySink`] implementations and the
//! [`mount_focus_boundaries`] resolution, mirroring the reminder
//! sink's household — disabled / log / desktop (passive toast + one
//! gentle chime through the shared escalation chime arc). The trait
//! and its event live beside their consumer in `focus.rs`; the OS
//! plumbing lives here.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use chrono::{DateTime, Local, Utc};

use std::collections::HashMap;

use crate::config::{AppMode, SinkChoice};
use crate::escalation::ChimeSink;
use crate::focus::{FocusBoundary, FocusBoundarySink};

use taskboard_domain::{AppState, Notification, NotifierMessage, ReminderRef};
// The health snapshot is presentation-side data (one shared shape for
// the app actor and the dumb UI); the watch lane is app-owned.
use taskboard_ui_slint::presentation::DeliveryHealth;

/// Channel capacity of the notifier inbox (engine → sink consumer).
/// The engine's tick bursts are bounded by the firing evaluation, so 64
/// is far beyond v1's log-line deliveries; a future OS sink with
/// backpressure policy revisits the number with its design round.
pub const NOTIFIER_CAPACITY: usize = 64;

/// Delivery failure classes of a [`NotificationSink`]. Abstract for
/// now: `LogSink` cannot fail, but the port result must be fallible —
/// an OS toast sink can.
#[derive(Debug, thiserror::Error)]
#[error("notification delivery failed")]
pub struct NotifyError;

/// The port every notification consumer implements. The boxed future
/// keeps async implementors (a desktop sink awaits) possible without a
/// `futures` dependency — the std `Pin<Box<…>>` spelling of the same
/// contract.
pub trait NotificationSink: Send + Sync + std::fmt::Debug {
    /// Asks the sink to withdraw the OS toast for one dismissed
    /// occurrence (design D-10). Best-effort by contract in BOTH
    /// directions: a sink whose platform cannot withdraw returns
    /// `Ok(())` and does nothing, and a failed attempt surfaces
    /// [`NotifyError`] — logged and dropped by the consumer, never an
    /// error surface. Closing a toast natively is NOT a dismissal (the
    /// in-app surface is the universal source of truth).
    fn withdraw<'a>(
        &'a self,
        reminder: &'a ReminderRef,
        occurrence: &'a chrono::DateTime<chrono::Utc>,
    ) -> Pin<Box<dyn Future<Output = Result<(), NotifyError>> + Send + 'a>>;

    /// Delivers one reminder notification.
    ///
    /// # Errors
    ///
    /// [`NotifyError`] when the sink could not deliver; the consumer
    /// logs and continues (one lost toast must not kill the actor).
    fn deliver<'a>(
        &'a self,
        notification: &'a Notification,
    ) -> Pin<Box<dyn Future<Output = Result<(), NotifyError>> + Send + 'a>>;
}

/// The v1 sink: one `tracing::info!` line with typed fields per
/// delivery. It cannot fail.
#[derive(Debug, Default, Clone, Copy)]
pub struct LogSink;

impl NotificationSink for LogSink {
    fn deliver<'a>(
        &'a self,
        notification: &'a Notification,
    ) -> Pin<Box<dyn Future<Output = Result<(), NotifyError>> + Send + 'a>> {
        Box::pin(async move {
            // The typed anchor decides the id field: task firings render
            // `task=`, alarm firings `alarm=` (the DesktopSink of the
            // desktop-toast plan matches the same enum).
            match notification.anchor {
                taskboard_domain::ReminderAnchor::Task(task) => tracing::info!(
                    reminder = %notification.reminder.text_form(),
                    task = %task.as_uuid(),
                    title = %notification.title,
                    occurrence = %notification.occurrence.to_rfc3339(),
                    "reminder due"
                ),
                taskboard_domain::ReminderAnchor::Alarm(alarm) => tracing::info!(
                    reminder = %notification.reminder.text_form(),
                    alarm = %alarm.as_uuid(),
                    title = %notification.title,
                    occurrence = %notification.occurrence.to_rfc3339(),
                    "reminder due"
                ),
                taskboard_domain::ReminderAnchor::Tracker(habit) => tracing::info!(
                    reminder = %notification.reminder.text_form(),
                    habit = %habit.as_uuid(),
                    title = %notification.title,
                    occurrence = %notification.occurrence.to_rfc3339(),
                    "reminder due"
                ),
                taskboard_domain::ReminderAnchor::Break(rule) => tracing::info!(
                    reminder = %notification.reminder.text_form(),
                    break_rule = %rule.as_uuid(),
                    title = %notification.title,
                    occurrence = %notification.occurrence.to_rfc3339(),
                    "reminder due"
                ),
            }
            Ok(())
        })
    }

    fn withdraw<'a>(
        &'a self,
        _reminder: &'a ReminderRef,
        _occurrence: &'a chrono::DateTime<chrono::Utc>,
    ) -> Pin<Box<dyn Future<Output = Result<(), NotifyError>> + Send + 'a>> {
        Box::pin(async move { Ok(()) })
    }
}

/// The desktop-toast sink: renders the payload mapping (D-R11) and
/// hands it to the platform notification service. All DBus/session
/// discovery, per-platform quirks, timeouts, and the app identity
/// live here — the port and its other implementors stay OS-free.
/// Passive toasts except for one payload-driven datum (D-I9.1): an
/// `alarm`-insistent notification is marked platform-critical
/// (`urgency`); no actions, no sink-side sound, the platform's default
/// timeout — interactive snooze stays in-app (#444 fence). A failed delivery logs the backend cause and surfaces the
/// port's [`NotifyError`] — never retried, never fallback-sent
/// (D-R13).
///
/// # Withdrawal support (the D-10 platform matrix)
///
/// The sink remembers the platform toast handle of each fire, so a
/// later [`NotificationSink::withdraw`] can close it:
///
/// - **Linux / the BSDs (DBus/FDO)**: withdrawal works where the
///   notification server implements `CloseNotification` — the standard
///   case. Servers that keep toasts fire-and-forget simply ignore the
///   close; the attempt is best-effort and never surfaces.
/// - **Windows / macOS (the other release targets)**: fire-and-forget —
///   the backend's toast handles are not retained closable, so
///   `withdraw` is a typed no-op (the in-app surface clears).
///
/// Tracked handles are capped: past [`DesktopSink::TRACK_CAP`] live
/// toasts the tracked set is dropped and those toasts become
/// fire-and-forget. Closing a toast natively (the user, or the
/// desktop's timeout) is NOT a dismissal — the dismissal is the synced
/// engine fact (design D-10, issue #444 tracks native action buttons).
///
/// # DR-3 fence (round 3, chunk 7)
///
/// Settlement — the delivered-vs-dismissed lifecycle, prune/compaction
/// timing, and the in-app surface's persistence — is DR-3 chunk 1's
/// territory (landed on `main`); this module owns OS delivery and
/// delivery *visibility* only. Neither round re-times the other's fix:
/// the delivered-mark is intentionally unconditional on the sink
/// outcome (the mark is the local receipt guarding the in-app row,
/// the always-on fallback surface). Cross-ref: #474.
pub struct DesktopSink {
    /// The fire-time toast handles keyed by `(reminder, occurrence)` —
    /// exactly the identity a `Withdraw` message carries.
    recent: std::sync::Mutex<HashMap<ToastKey, ToastHandle>>,
    /// The OS boundary (the [`ToastBackend`] seam): every
    /// platform-touching call routes here, so tests substitute a
    /// recording fake instead of a session bus.
    backend: Arc<dyn ToastBackend>,
}

impl Default for DesktopSink {
    fn default() -> Self {
        Self {
            recent: std::sync::Mutex::default(),
            backend: platform_backend(),
        }
    }
}

impl DesktopSink {
    /// The test seam constructor: the sink logic over any backend.
    #[cfg(test)]
    fn with_backend(backend: Arc<dyn ToastBackend>) -> Self {
        Self {
            recent: std::sync::Mutex::default(),
            backend,
        }
    }
}

/// The tracked-toast key: the `(reminder, occurrence)` pair.
type ToastKey = (ReminderRef, chrono::DateTime<chrono::Utc>);

/// The withdrawal permit a [`ToastBackend`] mints per delivered toast.
/// The platform handle rides inside; fakes mint the empty shape (the
/// close is then a no-op the fake records).
#[derive(Debug)]
pub(crate) struct ToastHandle {
    platform: Option<PlatformToast>,
}

/// The platform toast handle, per target. Non-unix never mints one
/// ([`UnsupportedBackend`] refuses delivery), so the type is never
/// constructed there.
#[cfg(unix)]
type PlatformToast = notify_rust::NotificationHandle;
#[cfg(not(unix))]
type PlatformToast = std::convert::Infallible;

/// The OS toast boundary (`#1369`'s seam): the only code that touches
/// the platform notification service. The sink logic above it —
/// payload mapping, handle tracking, cap eviction, the best-effort
/// withdraw contract — is testable against a recording fake.
trait ToastBackend: Send + Sync + std::fmt::Debug {
    /// Shows one toast from the mapped payload; the error is the
    /// platform's refusal (the sink logs the cause and surfaces the
    /// port's [`NotifyError`]).
    fn show<'a>(
        &'a self,
        payload: &'a ToastPayload,
    ) -> Pin<Box<dyn Future<Output = Result<ToastHandle, NotifyError>> + Send + 'a>>;

    /// Closes a delivered toast (the withdraw path). Best-effort by
    /// the port's contract — the sink ignores the outcome.
    fn close<'a>(&'a self, handle: ToastHandle) -> Pin<Box<dyn Future<Output = ()> + Send + 'a>>;
}

/// The production backend choice, per target: the real dbus surface on
/// unix; the typed-refusal stub elsewhere (issue #1664 — no silent
/// success).
#[cfg(unix)]
fn platform_backend() -> Arc<dyn ToastBackend> {
    Arc::new(NotifyRustBackend)
}

/// Non-unix production backend choice.
#[cfg(not(unix))]
fn platform_backend() -> Arc<dyn ToastBackend> {
    Arc::new(UnsupportedBackend)
}

/// The production backend: the only `notify-rust` call sites in the
/// workspace's delivery paths.
#[cfg(unix)]
#[derive(Debug, Default)]
struct NotifyRustBackend;

#[cfg(unix)]
impl ToastBackend for NotifyRustBackend {
    fn show<'a>(
        &'a self,
        payload: &'a ToastPayload,
    ) -> Pin<Box<dyn Future<Output = Result<ToastHandle, NotifyError>> + Send + 'a>> {
        Box::pin(async move {
            let mut toast = notify_rust::Notification::new();
            toast
                .appname(payload.appname)
                .summary(&payload.summary)
                .body(&payload.body);
            if payload.critical {
                // D-I9.1: the value expression is per-target (notify-rust
                // carries the three platform `urgency()` overloads).
                #[cfg(target_os = "macos")]
                toast.urgency(notify_rust::InterruptionLevel::Critical);
                #[cfg(not(target_os = "macos"))]
                toast.urgency(notify_rust::Urgency::Critical);
            }
            toast
                .show_async()
                .await
                .map(|handle| ToastHandle {
                    platform: Some(handle),
                })
                .map_err(|_| NotifyError)
        })
    }

    fn close<'a>(&'a self, handle: ToastHandle) -> Pin<Box<dyn Future<Output = ()> + Send + 'a>> {
        Box::pin(async move {
            if let Some(platform) = &handle.platform {
                platform.close_async().await;
            }
        })
    }
}

/// Non-unix backend (issue #1664): desktop toasts are unsupported on
/// this platform. The refusal is the port's typed [`NotifyError`]
/// (the sink logs it per attempt and the consumer drops it), with a
/// one-time warn naming the platform stance — no silent success.
#[cfg(not(unix))]
#[derive(Debug, Default)]
struct UnsupportedBackend;

#[cfg(not(unix))]
impl ToastBackend for UnsupportedBackend {
    fn show<'a>(
        &'a self,
        _payload: &'a ToastPayload,
    ) -> Pin<Box<dyn Future<Output = Result<ToastHandle, NotifyError>> + Send + 'a>> {
        Box::pin(async move {
            static STANCE: std::sync::Once = std::sync::Once::new();
            STANCE.call_once(|| {
                tracing::warn!(
                    "desktop toasts are unsupported on this platform; \
                     reminders surface in-app only"
                );
            });
            Err(NotifyError)
        })
    }

    fn close<'a>(&'a self, _handle: ToastHandle) -> Pin<Box<dyn Future<Output = ()> + Send + 'a>> {
        Box::pin(async move {})
    }
}

impl std::fmt::Debug for DesktopSink {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DesktopSink")
            .field("tracked", &self.recent.lock().map_or(0, |m| m.len()))
            .finish_non_exhaustive()
    }
}

impl DesktopSink {
    /// The tracked-toast cap (see the platform matrix above).
    const TRACK_CAP: usize = 256;
}

impl NotificationSink for DesktopSink {
    fn deliver<'a>(
        &'a self,
        notification: &'a Notification,
    ) -> Pin<Box<dyn Future<Output = Result<(), NotifyError>> + Send + 'a>> {
        Box::pin(async move {
            let payload = toast_payload(notification, Utc::now());
            // The anchor rides in the payload (the `Notification`
            // already carries it) and is rendered nowhere — ready for
            // #203's click-through.
            match self.backend.show(&payload).await {
                // The handle is the withdrawal permit (the platform
                // matrix above); drop it silently where the OS cannot
                // close toasts (fire-and-forget targets).
                Ok(handle) => {
                    if let Ok(mut recent) = self.recent.lock() {
                        if recent.len() >= Self::TRACK_CAP {
                            recent.clear();
                        }
                        recent.insert((notification.reminder, notification.occurrence), handle);
                    }
                    Ok(())
                }
                Err(err) => {
                    // `NotifyError` is a frozen unit struct (port
                    // discipline), so the backend cause is logged here
                    // before the typed class surfaces at the consumer.
                    tracing::warn!(
                        error = %err,
                        reminder = %notification.reminder.text_form(),
                        "desktop toast delivery failed"
                    );
                    Err(NotifyError)
                }
            }
        })
    }

    fn withdraw<'a>(
        &'a self,
        reminder: &'a ReminderRef,
        occurrence: &'a chrono::DateTime<chrono::Utc>,
    ) -> Pin<Box<dyn Future<Output = Result<(), NotifyError>> + Send + 'a>> {
        Box::pin(async move {
            // Remove first: one withdrawal per tracked toast, whatever
            // the close attempt's outcome (best-effort, never retried).
            let handle = self
                .recent
                .lock()
                .ok()
                .and_then(|mut recent| recent.remove(&(*reminder, *occurrence)));
            if let Some(handle) = handle {
                self.backend.close(handle).await;
            }
            Ok(())
        })
    }
}

/// The typed body decision the tests own: the normal one-tick case
/// (`DueNow`) versus an occurrence still in the future at delivery
/// time — clock drift or an early tick (`AtInstant`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BodyKind {
    DueNow,
    AtInstant,
}

fn body_kind(occurrence: DateTime<Utc>, now: DateTime<Utc>) -> BodyKind {
    if occurrence <= now {
        BodyKind::DueNow
    } else {
        BodyKind::AtInstant
    }
}

/// The toast payload as the OS boundary receives it: `summary` is the
/// notification's title snapshot (task title or alarm label, D-R6.5),
/// `body` renders the occurrence, `appname` is the fixed identity.
struct ToastPayload {
    summary: String,
    body: String,
    appname: &'static str,
    /// D-I9.1: the insistence snapshot marks the payload
    /// platform-critical — the sink's only urgency surface.
    critical: bool,
}

/// The pure payload mapping (D-R3 of the stage-1 plan): data-in,
/// data-out, unit-testable without a bus. Anchor-agnostic by
/// construction — both anchors ride the same title snapshot.
fn toast_payload(notification: &Notification, now: DateTime<Utc>) -> ToastPayload {
    let body = match body_kind(notification.occurrence, now) {
        BodyKind::DueNow => "due now".to_owned(),
        // The viewer's local wall time; the phrase text is never
        // asserted (only the typed edge above is).
        BodyKind::AtInstant => format!(
            "fires at {}",
            notification
                .occurrence
                .with_timezone(&Local)
                .format("%Y-%m-%d %H:%M %Z")
        ),
    };
    ToastPayload {
        summary: notification.title.clone(),
        body,
        appname: "taskboard",
        critical: notification.insistence == taskboard_domain::Insistence::Alarm,
    }
}

/// The resolved sink kind — the typed result of the D-R13 matrix.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SinkKind {
    Desktop,
    Log,
}

/// The D-R13 resolution: an explicit choice wins; `auto` consults the
/// mode — desktop toasts, daemon/kiosk keep the log trail. An explicit
/// `desktop` under daemon/kiosk is honored, not refused: the operator
/// who asks for toasts gets a sink whose failures are logged
/// [`NotifyError`]s (degradation governs delivery, not resolution).
pub(crate) fn resolve_sink(choice: SinkChoice, mode: AppMode) -> SinkKind {
    match (choice, mode) {
        (SinkChoice::Auto, AppMode::Desktop) | (SinkChoice::Desktop, _) => SinkKind::Desktop,
        (SinkChoice::Auto, AppMode::Daemon | AppMode::Kiosk) | (SinkChoice::Log, _) => {
            SinkKind::Log
        }
    }
}

/// The *live* sink resolution (ruling 66a, #1768 — the per-event
/// consult): the published snapshot's sink choice resolved against the
/// frontend posture's effective mode. Same matrix as [`resolve_sink`],
/// over the domain's live snapshot type — the chime gate and the
/// boundary surface consult this per demand, never boot-frozen.
#[must_use]
pub(crate) fn resolve_sink_kind_live(
    choice: taskboard_domain::ReminderSinkChoice,
    posture: crate::ui::FrontendPosture,
) -> SinkKind {
    use taskboard_domain::ReminderSinkChoice as Choice;
    let mode = crate::ui::effective_mode(posture);
    match (choice, mode) {
        (Choice::Auto, AppMode::Desktop) | (Choice::Desktop, _) => SinkKind::Desktop,
        (Choice::Auto, AppMode::Daemon | AppMode::Kiosk) | (Choice::Log, _) => SinkKind::Log,
    }
}

/// One delivery-pipeline observation (app-owned, ui-safe data). The
/// consumer emits one event per sink call around every deliver/withdraw;
/// observers turn the stream into logs, health, or test pins. Carries
/// no error cause by design: the backend cause stays where it is
/// readable — the [`DesktopSink`] warn — while this event is the typed
/// record (the chip says *degraded*, the log says *why*).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DeliveryEvent {
    Attempted {
        reminder: ReminderRef,
        occurrence: DateTime<Utc>,
    },
    Delivered {
        reminder: ReminderRef,
        occurrence: DateTime<Utc>,
    },
    Failed {
        reminder: ReminderRef,
        occurrence: DateTime<Utc>,
    },
    Withdrawn {
        reminder: ReminderRef,
        occurrence: DateTime<Utc>,
    },
    WithdrawFailed {
        reminder: ReminderRef,
        occurrence: DateTime<Utc>,
    },
}

/// The seam every delivery observation flows through (round-3 D31):
/// implementors may log, tally health, or collect for tests. One
/// stream for every [`NotificationSink`] implementor — the CI fakes
/// included — with no daemon.
pub trait DeliveryObserver: Send + Sync + std::fmt::Debug {
    fn on_event(&self, event: DeliveryEvent);
}

/// The default observer: the seam's optionality — tests and callers
/// that do not care about delivery health compile `spawn_notifier`
/// unchanged with this.
#[derive(Debug, Default, Clone, Copy)]
pub struct NoopObserver;

impl DeliveryObserver for NoopObserver {
    fn on_event(&self, _: DeliveryEvent) {}
}

/// The trait-object default ([`NoopObserver`] behind the `Arc`).
#[must_use]
pub fn no_op_observer() -> Arc<dyn DeliveryObserver> {
    Arc::new(NoopObserver)
}

/// The production observer (round-3 D31): tallies the event stream
/// into a [`DeliveryHealth`] snapshot and publishes it on a
/// `tokio::sync::watch` — the status-bar chip's data lane. Withdraw
/// events are best-effort by contract and never move the health.
#[derive(Debug)]
pub(crate) struct HealthTracker {
    health: std::sync::Mutex<DeliveryHealth>,
    tx: tokio::sync::watch::Sender<DeliveryHealth>,
}

impl HealthTracker {
    pub(crate) fn new(tx: tokio::sync::watch::Sender<DeliveryHealth>) -> Self {
        Self {
            health: std::sync::Mutex::new(DeliveryHealth::default()),
            tx,
        }
    }

    /// Applies one event to the tally and publishes the snapshot.
    /// Timestamps are wall-clock telemetry at the consumer (delivery
    /// timing, not engine logic); tests assert the transitions, never
    /// the stamps.
    pub(crate) fn apply(&self, event: &DeliveryEvent) {
        let mut health = self.health.lock().expect("delivery health mutex poisoned");
        match event {
            DeliveryEvent::Attempted { .. } => health.last_attempt = Some(Utc::now()),
            DeliveryEvent::Delivered { .. } => {
                health.last_success = Some(Utc::now());
                health.consecutive_failures = 0;
            }
            DeliveryEvent::Failed { .. } => {
                health.last_failure = Some(Utc::now());
                health.consecutive_failures = health.consecutive_failures.saturating_add(1);
            }
            // Withdraw is best-effort by contract (D-10): neither
            // outcome is a delivery health fact.
            DeliveryEvent::Withdrawn { .. } | DeliveryEvent::WithdrawFailed { .. } => {}
        }
        let _ = self.tx.send(health.clone());
    }
}

impl DeliveryObserver for HealthTracker {
    fn on_event(&self, event: DeliveryEvent) {
        self.apply(&event);
    }
}

/// The live notifier sink (ruling 66a, #1768): one wrapper around the
/// desktop leg and the log leg that resolves **which** leg serves each
/// deliver/withdraw from the *published* snapshot's sink choice — a
/// `reminders.sink` flip reroutes the very next fire, no restart, no
/// actor respawn. The notifier consumer, the escalation driver's
/// re-toasts, and the boundary surface share one wrapper (one sink
/// chain, the D-R13 single-Arc discipline).
pub(crate) struct LiveNotificationSink {
    /// The desktop-toast leg: the posture-resolved arc bootstrap
    /// constructs (under the headless/kiosk hand-overs it may itself
    /// be the `LogSink` — an explicit desktop choice there keeps
    /// today's degrade semantics, the D-R13 honor-not-refuse rule).
    desktop: Arc<dyn NotificationSink>,
    /// The log-trail leg.
    log: Arc<dyn NotificationSink>,
    /// The published settings (the live choice's source).
    state: Arc<arc_swap::ArcSwap<AppState>>,
    /// The frontend posture (ruling 36a): the resolution's second
    /// input, boot-fixed — the frontend never changes in-session.
    posture: crate::ui::FrontendPosture,
}

impl std::fmt::Debug for LiveNotificationSink {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LiveNotificationSink")
            .field("desktop", &self.desktop)
            .field("log", &self.log)
            .finish_non_exhaustive()
    }
}

impl LiveNotificationSink {
    /// The boot mount (bootstrap's one construction site): the caller's
    /// posture-resolved arc is the desktop leg, `LogSink` the log leg;
    /// the published snapshot picks the leg per call.
    pub(crate) fn new(
        desktop: Arc<dyn NotificationSink>,
        state: Arc<arc_swap::ArcSwap<AppState>>,
        posture: crate::ui::FrontendPosture,
    ) -> Self {
        Self {
            desktop,
            log: Arc::new(LogSink),
            state,
            posture,
        }
    }

    /// The live leg: the published choice resolved against the posture.
    fn leg(&self) -> &Arc<dyn NotificationSink> {
        let choice = self.state.load().settings.reminder_sink;
        match resolve_sink_kind_live(choice, self.posture) {
            SinkKind::Desktop => &self.desktop,
            SinkKind::Log => &self.log,
        }
    }
}

impl NotificationSink for LiveNotificationSink {
    fn deliver<'a>(
        &'a self,
        notification: &'a Notification,
    ) -> Pin<Box<dyn Future<Output = Result<(), NotifyError>> + Send + 'a>> {
        Box::pin(async move { self.leg().deliver(notification).await })
    }

    fn withdraw<'a>(
        &'a self,
        reminder: &'a ReminderRef,
        occurrence: &'a DateTime<Utc>,
    ) -> Pin<Box<dyn Future<Output = Result<(), NotifyError>> + Send + 'a>> {
        Box::pin(async move { self.leg().withdraw(reminder, occurrence).await })
    }
}

/// Spawns the notifier consumer: drains the engine's notification
/// channel into `sink` until the channel closes (the engine task owns
/// the only sender clone; its exit closes the channel). Every sink
/// call is bracketed by [`DeliveryEvent`]s for `observer`; a failed
/// delivery is observed and skipped — never fatal. Fire failures keep
/// no consumer log of their own: the sink logs the backend cause, the
/// event stream is the typed record; a withdrawal failure stays at
/// debug (best-effort — no health, no surface).
#[must_use]
pub fn spawn_notifier(
    mut notifications: tokio::sync::mpsc::Receiver<NotifierMessage>,
    sink: Arc<dyn NotificationSink>,
    observer: Arc<dyn DeliveryObserver>,
) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        tracing::debug!("notifier: consumer started");
        while let Some(message) = notifications.recv().await {
            match message {
                NotifierMessage::Fire(notification) => {
                    observer.on_event(DeliveryEvent::Attempted {
                        reminder: notification.reminder,
                        occurrence: notification.occurrence,
                    });
                    if sink.deliver(&notification).await.is_err() {
                        observer.on_event(DeliveryEvent::Failed {
                            reminder: notification.reminder,
                            occurrence: notification.occurrence,
                        });
                    } else {
                        observer.on_event(DeliveryEvent::Delivered {
                            reminder: notification.reminder,
                            occurrence: notification.occurrence,
                        });
                    }
                }
                // Withdrawal failures are observed as best-effort and
                // logged at debug — neither outcome moves the delivery
                // health or any user-visible surface (the in-app
                // notification is the source of truth).
                NotifierMessage::Withdraw {
                    reminder,
                    occurrence,
                } => {
                    if let Err(err) = sink.withdraw(&reminder, &occurrence).await {
                        tracing::debug!(
                            ?err,
                            reminder = %reminder.text_form(),
                            "toast withdrawal failed"
                        );
                        observer.on_event(DeliveryEvent::WithdrawFailed {
                            reminder,
                            occurrence,
                        });
                    } else {
                        observer.on_event(DeliveryEvent::Withdrawn {
                            reminder,
                            occurrence,
                        });
                    }
                }
            }
        }
        tracing::debug!("notifier: channel closed, consumer exiting");
    })
}

// -- the focus boundary household (issue #600) ------------------------

/// The resolved focus-boundary surface — the typed result of the
/// D-R13-shaped matrix (`notify` knob, reminder sink kind).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BoundarySurface {
    /// `notify = false`: the honest no-op.
    Disabled,
    /// The daemon-auto surface: one typed log line per boundary.
    Log,
    /// The desktop surface: passive toast + one gentle chime.
    Desktop,
}

/// The boundary posture resolution: `notify = false` disables the
/// whole bundle (one knob opts out — D-FF8); otherwise the reminder
/// sink kind decides — kiosk and the log choice keep the log trail
/// (the kiosk matrix: even a future kiosk runtime could only ever
/// reach the log surface).
#[must_use]
pub(crate) fn resolve_boundary_surface(notify: bool, kind: SinkKind) -> BoundarySurface {
    match (notify, kind) {
        (false, _) => BoundarySurface::Disabled,
        (true, SinkKind::Log) => BoundarySurface::Log,
        (true, SinkKind::Desktop) => BoundarySurface::Desktop,
    }
}

/// The honest no-op: the `notify = false` mount (and the tests'
/// baseline). A no-op that cannot fail — the typed no-op pattern.
#[derive(Debug, Default)]
pub(crate) struct DisabledBoundaries;

impl FocusBoundarySink for DisabledBoundaries {
    fn boundary<'a>(
        &'a self,
        _event: &'a FocusBoundary,
    ) -> Pin<Box<dyn Future<Output = ()> + Send + 'a>> {
        Box::pin(async move {})
    }
}

/// The daemon-auto surface: one `tracing` line with typed fields per
/// boundary event (the `LogSink` pattern).
#[derive(Debug, Default)]
pub(crate) struct LogBoundaries;

impl FocusBoundarySink for LogBoundaries {
    fn boundary<'a>(
        &'a self,
        event: &'a FocusBoundary,
    ) -> Pin<Box<dyn Future<Output = ()> + Send + 'a>> {
        Box::pin(async move {
            tracing::info!(?event, "focus: phase boundary");
        })
    }
}

/// The desktop surface (D-FF7): a passive `notify-rust` toast plus one
/// chime through the *shared* escalation [`ChimeSink`] arc — no
/// insistence, no re-toast cadence, no volume ramp, no occurrence
/// keys, nothing to withdraw (P12-gentle by construction). Failures
/// are logged and dropped, never propagated.
pub(crate) struct DesktopBoundaries {
    chime: Arc<dyn ChimeSink>,
    backend: Arc<dyn ToastBackend>,
}

impl DesktopBoundaries {
    /// The test seam constructor (`#1369`): the boundary logic over a
    /// recording backend.
    #[cfg(test)]
    fn with_backend(chime: Arc<dyn ChimeSink>, backend: Arc<dyn ToastBackend>) -> Self {
        Self { chime, backend }
    }
}

impl std::fmt::Debug for DesktopBoundaries {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DesktopBoundaries").finish_non_exhaustive()
    }
}

/// The typed phrase pair (summary, body) for one boundary. Text is
/// never asserted in tests — the typed [`FocusBoundary`] is the
/// contract; these phrases are the toast's human rendering.
fn boundary_phrases(event: &FocusBoundary) -> (&'static str, &'static str) {
    match event {
        FocusBoundary::BreakBegan { long: true } => {
            ("Focus block complete", "Time for a long break.")
        }
        FocusBoundary::BreakBegan { long: false } => {
            ("Focus block complete", "Time for a short break.")
        }
        FocusBoundary::FocusResumed => ("Break over", "The next focus block has started."),
        FocusBoundary::SessionIdle => ("Break over", "The focus session is idle."),
    }
}

impl FocusBoundarySink for DesktopBoundaries {
    fn boundary<'a>(
        &'a self,
        event: &'a FocusBoundary,
    ) -> Pin<Box<dyn Future<Output = ()> + Send + 'a>> {
        Box::pin(async move {
            let (summary, body) = boundary_phrases(event);
            // Fire-and-forget: no urgency, no handle tracking, nothing
            // to withdraw — the platform's default timeout.
            let payload = ToastPayload {
                summary: summary.to_owned(),
                body: body.to_owned(),
                appname: "taskboard",
                critical: false,
            };
            if let Err(err) = self.backend.show(&payload).await {
                tracing::warn!(error = %err, ?event, "focus boundary toast failed");
            }
            if let Err(err) = self.chime.chime(crate::focus::FOCUS_CHIME_VOLUME) {
                tracing::warn!(error = %err, ?event, "focus boundary chime failed");
            }
        })
    }
}

/// The live boundary surface (ruling 66a's consult, #1768): the pure
/// per-event fold over the published snapshot — `notify` off
/// disables, otherwise the live sink kind decides. The boot read dies
/// with this wrapper: both knobs are consulted per boundary event.
#[must_use]
pub(crate) fn live_boundary_surface(
    snapshot: &taskboard_domain::SettingsSnapshot,
    posture: crate::ui::FrontendPosture,
) -> BoundarySurface {
    resolve_boundary_surface(
        snapshot.focus_notify,
        resolve_sink_kind_live(snapshot.reminder_sink, posture),
    )
}

/// The live boundary mount (ruling 66a, #1768): one sink that
/// re-adjudicates the surface **per boundary event** from the
/// published snapshot (`focus.notify` and the sink choice are both
/// Live now) — the three strategy impls stay as the per-event bodies.
/// The chime arc is the process's shared one (bootstrap mounted it
/// through `mount_chime` before the focus spawn site; no second
/// `RodioChime`, ever).
#[must_use]
pub(crate) fn mount_focus_boundaries(
    state: Arc<arc_swap::ArcSwap<AppState>>,
    posture: crate::ui::FrontendPosture,
    chime: Arc<dyn ChimeSink>,
) -> Arc<dyn FocusBoundarySink> {
    Arc::new(LiveBoundaries {
        state,
        posture,
        desktop: DesktopBoundaries {
            chime,
            backend: platform_backend(),
        },
    })
}

/// The live boundary sink: re-reads the published snapshot per event
/// and delegates to the matching strategy body — the honest no-op,
/// the log trail, or the desktop surface (toast + gentle chime).
struct LiveBoundaries {
    state: Arc<arc_swap::ArcSwap<AppState>>,
    posture: crate::ui::FrontendPosture,
    desktop: DesktopBoundaries,
}

impl std::fmt::Debug for LiveBoundaries {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LiveBoundaries")
            .field("posture", &self.posture)
            .finish_non_exhaustive()
    }
}

impl FocusBoundarySink for LiveBoundaries {
    fn boundary<'a>(
        &'a self,
        event: &'a FocusBoundary,
    ) -> Pin<Box<dyn Future<Output = ()> + Send + 'a>> {
        Box::pin(async move {
            match live_boundary_surface(&self.state.load().settings, self.posture) {
                BoundarySurface::Disabled => DisabledBoundaries.boundary(event).await,
                BoundarySurface::Log => LogBoundaries.boundary(event).await,
                BoundarySurface::Desktop => self.desktop.boundary(event).await,
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::Ordering;
    use taskboard_domain::{AdhocAlarmId, NotifierMessage, ReminderAnchor, ReminderRef, TaskId};

    const FIRED_AT: DateTime<Utc> =
        chrono::DateTime::<Utc>::from_timestamp(1_792_000_000, 0).expect("valid instant");

    fn notification(anchor: ReminderAnchor) -> Notification {
        let reminder = match &anchor {
            ReminderAnchor::Task(task) => ReminderRef::Default(*task),
            ReminderAnchor::Alarm(alarm) => ReminderRef::Adhoc(*alarm),
            ReminderAnchor::Break(rule) => ReminderRef::Break(*rule),
            ReminderAnchor::Tracker(habit) => ReminderRef::Tracker(*habit),
        };
        Notification {
            insistence: taskboard_domain::Insistence::Normal,
            reminder,
            anchor,
            title: "ship it".into(),
            occurrence: FIRED_AT,
        }
    }

    #[test]
    fn toast_payload_passes_the_title_snapshot_through_for_task_anchors() {
        let payload = toast_payload(
            &notification(ReminderAnchor::Task(TaskId::from_uuid(
                uuid::Uuid::from_u128(4),
            ))),
            FIRED_AT,
        );
        assert_eq!(payload.summary, "ship it");
        assert_eq!(payload.appname, "taskboard");
        assert_ne!(payload.body, "");
    }

    #[test]
    fn toast_payload_passes_the_alarm_label_through_for_alarm_anchors() {
        let payload = toast_payload(
            &notification(ReminderAnchor::Alarm(AdhocAlarmId::from_uuid(
                uuid::Uuid::from_u128(5),
            ))),
            FIRED_AT,
        );
        assert_eq!(payload.summary, "ship it");
        assert_eq!(payload.appname, "taskboard");
        assert_ne!(payload.body, "");
    }

    #[test]
    fn alarm_insistence_marks_the_payload_critical() {
        let mut note = notification(ReminderAnchor::Alarm(AdhocAlarmId::from_uuid(
            uuid::Uuid::from_u128(5),
        )));
        note.insistence = taskboard_domain::Insistence::Alarm;
        assert!(toast_payload(&note, FIRED_AT).critical);
    }

    #[test]
    fn normal_insistence_keeps_the_default_urgency() {
        assert!(
            !toast_payload(
                &notification(ReminderAnchor::Task(TaskId::from_uuid(
                    uuid::Uuid::from_u128(4)
                ))),
                FIRED_AT
            )
            .critical
        );
    }

    #[test]
    fn resolve_boundary_surface_matrix_stands() {
        // notify = false ⇒ disabled, whatever the sink kind.
        assert_eq!(
            resolve_boundary_surface(false, SinkKind::Desktop),
            BoundarySurface::Disabled
        );
        assert_eq!(
            resolve_boundary_surface(false, SinkKind::Log),
            BoundarySurface::Disabled
        );
        // The log kind keeps the log trail.
        assert_eq!(
            resolve_boundary_surface(true, SinkKind::Log),
            BoundarySurface::Log
        );
        // Desktop resolves desktop (the chime arc rides the mount).
        assert_eq!(
            resolve_boundary_surface(true, SinkKind::Desktop),
            BoundarySurface::Desktop
        );
    }

    /// The live consult's pure matrix (ruling 66a, #1768): the
    /// published snapshot's `focus_notify` and sink choice + the
    /// frontend posture decide per event — the kiosk/headless
    /// postures cap the desktop cell (D-FF12's live form).
    #[test]
    fn live_boundary_surface_follows_the_published_snapshot() {
        use crate::ui::FrontendPosture;
        use taskboard_domain::ReminderSinkChoice;
        let base = || taskboard_domain::SettingsSnapshot::default();
        // Notify off: disabled under every posture and choice.
        for posture in [
            FrontendPosture::DesktopUi,
            FrontendPosture::Kiosk,
            FrontendPosture::Headless,
        ] {
            for choice in [
                ReminderSinkChoice::Auto,
                ReminderSinkChoice::Log,
                ReminderSinkChoice::Desktop,
            ] {
                let mut snapshot = base();
                snapshot.focus_notify = false;
                snapshot.reminder_sink = choice;
                assert_eq!(
                    live_boundary_surface(&snapshot, posture),
                    BoundarySurface::Disabled,
                    "notify=false x {choice:?} x {posture:?}"
                );
            }
        }
        // Notify on: the desktop posture + desktop-resolved choice is
        // the desktop cell; every kiosk/headless cell caps at log;
        // the log choice keeps the log trail.
        let mut snapshot = base();
        snapshot.focus_notify = true;
        snapshot.reminder_sink = ReminderSinkChoice::Auto;
        assert_eq!(
            live_boundary_surface(&snapshot, FrontendPosture::DesktopUi),
            BoundarySurface::Desktop
        );
        assert_eq!(
            live_boundary_surface(&snapshot, FrontendPosture::Kiosk),
            BoundarySurface::Log
        );
        assert_eq!(
            live_boundary_surface(&snapshot, FrontendPosture::Headless),
            BoundarySurface::Log
        );
        snapshot.reminder_sink = ReminderSinkChoice::Log;
        assert_eq!(
            live_boundary_surface(&snapshot, FrontendPosture::DesktopUi),
            BoundarySurface::Log
        );
    }

    /// The live mount follows the published flips (US-64's and
    /// US-65's boundary halves): notify off ⇒ no surface; the live
    /// enable publishes ⇒ the next boundary fires the desktop surface;
    /// the sink flip to log ⇒ the next boundary is the log trail. The
    /// toast backend and the chime fake are the observables.
    #[tokio::test]
    async fn the_live_boundaries_reroute_on_the_published_flips() {
        use crate::ui::FrontendPosture;
        use taskboard_domain::{AppState, SettingsSnapshot};
        let state = Arc::new(arc_swap::ArcSwap::from_pointee(AppState::default()));
        let chime = Arc::new(RecordingChime::default());
        let backend = Arc::new(RecordingBackend::default());
        // The test seam constructor (the `#1369` pattern): the live
        // wrapper around a recording backend — no platform code.
        let boundaries = LiveBoundaries {
            state: Arc::clone(&state),
            posture: FrontendPosture::DesktopUi,
            desktop: DesktopBoundaries::with_backend(
                Arc::clone(&chime) as Arc<dyn ChimeSink>,
                Arc::clone(&backend) as Arc<dyn ToastBackend>,
            ),
        };
        let event = FocusBoundary::FocusResumed;

        // Boot: notify off (the default snapshot) — the honest no-op.
        boundaries.boundary(&event).await;
        assert_eq!(backend.shown().len(), 0, "no toast while notify is off");
        assert_eq!(chime.chimed.load(Ordering::SeqCst), 0, "no chime");

        // The live enable (+ desktop choice): the next boundary fires
        // the desktop surface.
        let enabled = AppState {
            settings: SettingsSnapshot {
                focus_notify: true,
                reminder_sink: taskboard_domain::ReminderSinkChoice::Desktop,
                ..SettingsSnapshot::default()
            },
            ..AppState::default()
        };
        state.store(Arc::new(enabled));
        boundaries.boundary(&event).await;
        assert_eq!(
            backend.shown().len(),
            1,
            "the enabled notify fires the toast"
        );
        assert_eq!(chime.chimed.load(Ordering::SeqCst), 1, "and the chime");

        // The live sink flip to log: the next boundary is the log
        // trail — neither observable moves.
        let mut log_sink = state.load().as_ref().clone();
        log_sink.settings.reminder_sink = taskboard_domain::ReminderSinkChoice::Log;
        state.store(Arc::new(log_sink));
        boundaries.boundary(&event).await;
        assert_eq!(backend.shown().len(), 1, "no second toast");
        assert_eq!(chime.chimed.load(Ordering::SeqCst), 1, "no second chime");
    }

    /// The live wrapper's reroute (ruling 66a, #1768 — US-65's
    /// notifier half, the boundaries flip test's twin): the leg
    /// follows the published snapshot's choice per call — the log
    /// choice keeps the recording desktop leg at zero, the live flip
    /// to desktop routes the next fire into it, and the flip back
    /// stops it again. Same wrapper arc throughout — no respawn.
    #[tokio::test]
    async fn the_live_notifier_sink_reroutes_on_the_published_flips() {
        use crate::ui::FrontendPosture;
        use taskboard_domain::{AppState, SettingsSnapshot};

        #[derive(Default)]
        struct RecordingSink {
            fires: std::sync::atomic::AtomicUsize,
        }
        impl NotificationSink for RecordingSink {
            fn withdraw<'a>(
                &'a self,
                _: &'a ReminderRef,
                _: &'a chrono::DateTime<chrono::Utc>,
            ) -> Pin<Box<dyn Future<Output = Result<(), NotifyError>> + Send + 'a>> {
                Box::pin(async move { Ok(()) })
            }
            fn deliver<'a>(
                &'a self,
                _: &'a Notification,
            ) -> Pin<Box<dyn Future<Output = Result<(), NotifyError>> + Send + 'a>> {
                Box::pin(async move {
                    self.fires.fetch_add(1, Ordering::SeqCst);
                    Ok(())
                })
            }
        }
        impl std::fmt::Debug for RecordingSink {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.debug_struct("RecordingSink")
                    .field("fires", &self.fires.load(Ordering::SeqCst))
                    .finish_non_exhaustive()
            }
        }

        let state = Arc::new(arc_swap::ArcSwap::from_pointee(AppState {
            settings: SettingsSnapshot {
                reminder_sink: taskboard_domain::ReminderSinkChoice::Log,
                ..SettingsSnapshot::default()
            },
            ..AppState::default()
        }));
        let desktop = Arc::new(RecordingSink::default());
        let sink = LiveNotificationSink::new(
            Arc::clone(&desktop) as Arc<dyn NotificationSink>,
            Arc::clone(&state),
            FrontendPosture::DesktopUi,
        );
        let note = notification(ReminderAnchor::Task(TaskId::from_uuid(
            uuid::Uuid::from_u128(9),
        )));

        // Boot: the log choice — the desktop leg never fires.
        sink.deliver(&note).await.expect("the log leg delivers");
        assert_eq!(desktop.fires.load(Ordering::SeqCst), 0, "log leg served");

        // The live flip to desktop: the next fire reroutes into the
        // recording leg.
        let mut desktop_choice = state.load().as_ref().clone();
        desktop_choice.settings.reminder_sink = taskboard_domain::ReminderSinkChoice::Desktop;
        state.store(Arc::new(desktop_choice));
        sink.deliver(&note).await.expect("the desktop leg delivers");
        assert_eq!(
            desktop.fires.load(Ordering::SeqCst),
            1,
            "the flip rerouted the fire into the desktop leg"
        );

        // The flip back to log: the desktop leg stops again.
        let mut log_choice = state.load().as_ref().clone();
        log_choice.settings.reminder_sink = taskboard_domain::ReminderSinkChoice::Log;
        state.store(Arc::new(log_choice));
        sink.deliver(&note).await.expect("the log leg delivers");
        assert_eq!(
            desktop.fires.load(Ordering::SeqCst),
            1,
            "the flip back took the desktop leg out of the path"
        );
    }

    #[test]
    fn body_kind_edges() {
        // At the instant and in the past: the normal one-tick case.
        assert!(matches!(body_kind(FIRED_AT, FIRED_AT), BodyKind::DueNow));
        assert!(matches!(
            body_kind(FIRED_AT, FIRED_AT + chrono::Duration::minutes(1)),
            BodyKind::DueNow
        ));
        // In the future: clock drift / early tick.
        assert!(matches!(
            body_kind(FIRED_AT, FIRED_AT - chrono::Duration::minutes(1)),
            BodyKind::AtInstant
        ));
    }

    #[tokio::test]
    async fn log_sink_withdraw_is_the_contracted_no_op() {
        // D-10: a sink that cannot withdraw answers Ok and does nothing;
        // `LogSink` is that sink on every platform.
        let outcome = LogSink
            .withdraw(
                &ReminderRef::Default(TaskId::from_uuid(uuid::Uuid::from_u128(8))),
                &FIRED_AT,
            )
            .await;
        assert!(outcome.is_ok());
    }

    #[tokio::test]
    async fn the_consumer_routes_withdraw_to_the_sink() {
        // The two-variant channel contract (D-10): Fire reaches
        // `deliver`, Withdraw reaches `withdraw`, in order.
        #[derive(Default)]
        struct CollectingSink {
            fires: std::sync::atomic::AtomicUsize,
            withdrawals: std::sync::atomic::AtomicUsize,
        }
        impl NotificationSink for CollectingSink {
            fn deliver<'a>(
                &'a self,
                _: &'a Notification,
            ) -> Pin<Box<dyn Future<Output = Result<(), NotifyError>> + Send + 'a>> {
                Box::pin(async move {
                    self.fires.fetch_add(1, Ordering::SeqCst);
                    Ok(())
                })
            }
            fn withdraw<'a>(
                &'a self,
                _: &'a ReminderRef,
                _: &'a chrono::DateTime<chrono::Utc>,
            ) -> Pin<Box<dyn Future<Output = Result<(), NotifyError>> + Send + 'a>> {
                Box::pin(async move {
                    self.withdrawals.fetch_add(1, Ordering::SeqCst);
                    Ok(())
                })
            }
        }
        impl std::fmt::Debug for CollectingSink {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("CollectingSink")
            }
        }

        let sink = Arc::new(CollectingSink::default());
        let (tx, rx) = tokio::sync::mpsc::channel(NOTIFIER_CAPACITY);
        let consumer = spawn_notifier(
            rx,
            Arc::clone(&sink) as Arc<dyn NotificationSink>,
            no_op_observer(),
        );
        tx.send(NotifierMessage::Fire(notification(ReminderAnchor::Task(
            TaskId::from_uuid(uuid::Uuid::from_u128(9)),
        ))))
        .await
        .expect("fire send");
        tx.send(NotifierMessage::Withdraw {
            reminder: ReminderRef::Default(TaskId::from_uuid(uuid::Uuid::from_u128(9))),
            occurrence: FIRED_AT,
        })
        .await
        .expect("withdraw send");
        drop(tx);
        consumer.await.expect("consumer survives both variants");
        assert_eq!(sink.fires.load(Ordering::SeqCst), 1);
        assert_eq!(sink.withdrawals.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn resolve_sink_matrix() {
        use AppMode::{Daemon, Desktop, Kiosk};
        // auto resolves by mode; an explicit choice wins over any mode.
        let cells = [
            (SinkChoice::Auto, Daemon, SinkKind::Log),
            (SinkChoice::Auto, Desktop, SinkKind::Desktop),
            (SinkChoice::Auto, Kiosk, SinkKind::Log),
            (SinkChoice::Log, Daemon, SinkKind::Log),
            (SinkChoice::Log, Desktop, SinkKind::Log),
            (SinkChoice::Log, Kiosk, SinkKind::Log),
            (SinkChoice::Desktop, Daemon, SinkKind::Desktop),
            (SinkChoice::Desktop, Desktop, SinkKind::Desktop),
            (SinkChoice::Desktop, Kiosk, SinkKind::Desktop),
        ];
        for (choice, mode, expected) in cells {
            assert_eq!(
                resolve_sink(choice, mode),
                expected,
                "{choice:?} x {mode:?}"
            );
        }
    }

    /// The live matrix (ruling 66a's consult, #1768): the same D-R13
    /// cells over the published snapshot's choice and the frontend
    /// posture — the desktop-posture × auto/desktop cells resolve
    /// Desktop (the #236-trap pair among them), everything else keeps
    /// the log trail.
    #[test]
    fn resolve_sink_kind_live_matrix() {
        use crate::ui::FrontendPosture;
        use taskboard_domain::ReminderSinkChoice;
        let cells = [
            (
                ReminderSinkChoice::Auto,
                FrontendPosture::DesktopUi,
                SinkKind::Desktop,
            ),
            (
                ReminderSinkChoice::Auto,
                FrontendPosture::Kiosk,
                SinkKind::Log,
            ),
            (
                ReminderSinkChoice::Auto,
                FrontendPosture::Headless,
                SinkKind::Log,
            ),
            (
                ReminderSinkChoice::Log,
                FrontendPosture::DesktopUi,
                SinkKind::Log,
            ),
            (
                ReminderSinkChoice::Desktop,
                FrontendPosture::DesktopUi,
                SinkKind::Desktop,
            ),
            (
                ReminderSinkChoice::Desktop,
                FrontendPosture::Headless,
                SinkKind::Desktop,
            ),
        ];
        for (choice, posture, expected) in cells {
            assert_eq!(
                resolve_sink_kind_live(choice, posture),
                expected,
                "{choice:?} x {posture:?}"
            );
        }
    }

    #[tokio::test]
    async fn failed_delivery_does_not_kill_the_consumer() {
        // D-R13's "never fatal" contract, pinned at its lowest layer:
        // the first delivery errs, the consumer logs and continues, the
        // second lands. Deterministic: channels + join, no sleeps.
        struct FailingSink {
            calls: std::sync::atomic::AtomicUsize,
            failures: std::sync::atomic::AtomicUsize,
            deliveries: std::sync::atomic::AtomicUsize,
        }
        impl NotificationSink for FailingSink {
            fn deliver<'a>(
                &'a self,
                _notification: &'a Notification,
            ) -> Pin<Box<dyn Future<Output = Result<(), NotifyError>> + Send + 'a>> {
                Box::pin(async move {
                    if self.calls.fetch_add(1, Ordering::SeqCst) == 0 {
                        self.failures.fetch_add(1, Ordering::SeqCst);
                        return Err(NotifyError);
                    }
                    self.deliveries.fetch_add(1, Ordering::SeqCst);
                    Ok(())
                })
            }

            fn withdraw<'a>(
                &'a self,
                _: &'a ReminderRef,
                _: &'a chrono::DateTime<chrono::Utc>,
            ) -> Pin<Box<dyn Future<Output = Result<(), NotifyError>> + Send + 'a>> {
                Box::pin(async move { Ok(()) })
            }
        }
        impl std::fmt::Debug for FailingSink {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("FailingSink")
            }
        }

        let sink = Arc::new(FailingSink {
            calls: std::sync::atomic::AtomicUsize::new(0),
            failures: std::sync::atomic::AtomicUsize::new(0),
            deliveries: std::sync::atomic::AtomicUsize::new(0),
        });
        let (tx, rx) = tokio::sync::mpsc::channel(NOTIFIER_CAPACITY);
        let consumer = spawn_notifier(
            rx,
            Arc::clone(&sink) as Arc<dyn NotificationSink>,
            no_op_observer(),
        );
        let fire = |u: u128| {
            NotifierMessage::Fire(notification(ReminderAnchor::Task(TaskId::from_uuid(
                uuid::Uuid::from_u128(u),
            ))))
        };
        tx.send(fire(6)).await.expect("first send");
        tx.send(fire(7)).await.expect("second send");
        drop(tx);
        consumer.await.expect("consumer survives a failed delivery");
        // Both notifications were offered, exactly the first failed,
        // the second was delivered.
        assert_eq!(sink.calls.load(Ordering::SeqCst), 2);
        assert_eq!(sink.failures.load(Ordering::SeqCst), 1);
        assert_eq!(sink.deliveries.load(Ordering::SeqCst), 1);
    }

    /// The seam-test observer: forwards every event into an unbounded
    /// channel, so a test joins the consumer and drains the stream
    /// (channels + join, no sleeps).
    #[derive(Debug)]
    struct CollectingObserver(tokio::sync::mpsc::UnboundedSender<DeliveryEvent>);

    impl DeliveryObserver for CollectingObserver {
        fn on_event(&self, event: DeliveryEvent) {
            let _ = self.0.send(event);
        }
    }

    fn collecting_observer() -> (
        Arc<dyn DeliveryObserver>,
        tokio::sync::mpsc::UnboundedReceiver<DeliveryEvent>,
    ) {
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        (Arc::new(CollectingObserver(tx)), rx)
    }

    fn fire_of(u: u128) -> NotifierMessage {
        NotifierMessage::Fire(notification(ReminderAnchor::Task(TaskId::from_uuid(
            uuid::Uuid::from_u128(u),
        ))))
    }

    fn expected(
        event: impl FnOnce(ReminderRef, DateTime<Utc>) -> DeliveryEvent,
        u: u128,
    ) -> DeliveryEvent {
        event(
            ReminderRef::Default(TaskId::from_uuid(uuid::Uuid::from_u128(u))),
            FIRED_AT,
        )
    }

    fn attempted(r: ReminderRef, o: DateTime<Utc>) -> DeliveryEvent {
        DeliveryEvent::Attempted {
            reminder: r,
            occurrence: o,
        }
    }

    fn delivered(r: ReminderRef, o: DateTime<Utc>) -> DeliveryEvent {
        DeliveryEvent::Delivered {
            reminder: r,
            occurrence: o,
        }
    }

    fn failed(r: ReminderRef, o: DateTime<Utc>) -> DeliveryEvent {
        DeliveryEvent::Failed {
            reminder: r,
            occurrence: o,
        }
    }

    fn withdrawn(r: ReminderRef, o: DateTime<Utc>) -> DeliveryEvent {
        DeliveryEvent::Withdrawn {
            reminder: r,
            occurrence: o,
        }
    }

    fn withdraw_failed(r: ReminderRef, o: DateTime<Utc>) -> DeliveryEvent {
        DeliveryEvent::WithdrawFailed {
            reminder: r,
            occurrence: o,
        }
    }

    #[tokio::test]
    async fn the_consumer_emits_attempt_then_delivered_for_a_landing_fire() {
        let (observer, mut events) = collecting_observer();
        let (tx, rx) = tokio::sync::mpsc::channel(NOTIFIER_CAPACITY);
        let consumer = spawn_notifier(rx, Arc::new(LogSink), observer);
        tx.send(fire_of(11)).await.expect("fire send");
        drop(tx);
        consumer.await.expect("consumer joins");
        let mut seen = Vec::new();
        while let Ok(event) = events.try_recv() {
            seen.push(event);
        }
        assert_eq!(
            seen,
            vec![expected(attempted, 11), expected(delivered, 11),]
        );
    }

    #[tokio::test]
    async fn the_consumer_emits_attempt_then_failed_for_a_refusing_sink() {
        // The first fire errs, the second lands: exactly one
        // Attempted→Failed bracket, then Attempted→Delivered — and the
        // consumer survives (the never-fatal contract, re-pinned
        // through the seam).
        struct RefusingSink {
            calls: std::sync::atomic::AtomicUsize,
        }
        impl NotificationSink for RefusingSink {
            fn deliver<'a>(
                &'a self,
                _: &'a Notification,
            ) -> Pin<Box<dyn Future<Output = Result<(), NotifyError>> + Send + 'a>> {
                Box::pin(async move {
                    if self.calls.fetch_add(1, Ordering::SeqCst) == 0 {
                        return Err(NotifyError);
                    }
                    Ok(())
                })
            }
            fn withdraw<'a>(
                &'a self,
                _: &'a ReminderRef,
                _: &'a chrono::DateTime<chrono::Utc>,
            ) -> Pin<Box<dyn Future<Output = Result<(), NotifyError>> + Send + 'a>> {
                Box::pin(async move { Ok(()) })
            }
        }
        impl std::fmt::Debug for RefusingSink {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("RefusingSink")
            }
        }

        let (observer, mut events) = collecting_observer();
        let (tx, rx) = tokio::sync::mpsc::channel(NOTIFIER_CAPACITY);
        let consumer = spawn_notifier(
            rx,
            Arc::new(RefusingSink {
                calls: std::sync::atomic::AtomicUsize::new(0),
            }),
            observer,
        );
        tx.send(fire_of(12)).await.expect("first send");
        tx.send(fire_of(13)).await.expect("second send");
        drop(tx);
        consumer.await.expect("consumer survives a failed delivery");
        let mut seen = Vec::new();
        while let Ok(event) = events.try_recv() {
            seen.push(event);
        }
        assert_eq!(
            seen,
            vec![
                expected(attempted, 12),
                expected(failed, 12),
                expected(attempted, 13),
                expected(delivered, 13),
            ]
        );
    }

    #[tokio::test]
    async fn withdraw_outcomes_are_observed_as_best_effort() {
        struct WithdrawSink {
            fail: bool,
        }
        impl NotificationSink for WithdrawSink {
            fn deliver<'a>(
                &'a self,
                _: &'a Notification,
            ) -> Pin<Box<dyn Future<Output = Result<(), NotifyError>> + Send + 'a>> {
                Box::pin(async move { Ok(()) })
            }
            fn withdraw<'a>(
                &'a self,
                _: &'a ReminderRef,
                _: &'a chrono::DateTime<chrono::Utc>,
            ) -> Pin<Box<dyn Future<Output = Result<(), NotifyError>> + Send + 'a>> {
                Box::pin(async move { if self.fail { Err(NotifyError) } else { Ok(()) } })
            }
        }
        impl std::fmt::Debug for WithdrawSink {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("WithdrawSink")
            }
        }

        let (observer, mut events) = collecting_observer();
        let (tx, rx) = tokio::sync::mpsc::channel(NOTIFIER_CAPACITY);
        let consumer = spawn_notifier(rx, Arc::new(WithdrawSink { fail: false }), observer);
        tx.send(NotifierMessage::Withdraw {
            reminder: ReminderRef::Default(TaskId::from_uuid(uuid::Uuid::from_u128(14))),
            occurrence: FIRED_AT,
        })
        .await
        .expect("withdraw send");
        drop(tx);
        consumer.await.expect("consumer joins");
        let mut seen = Vec::new();
        while let Ok(event) = events.try_recv() {
            seen.push(event);
        }
        assert_eq!(seen, vec![expected(withdrawn, 14)]);

        // The failing close surfaces WithdrawFailed — and moves no
        // delivery health (withdraw is best-effort by contract).
        let (observer, mut events) = collecting_observer();
        let (tx, rx) = tokio::sync::mpsc::channel(NOTIFIER_CAPACITY);
        let consumer = spawn_notifier(rx, Arc::new(WithdrawSink { fail: true }), observer);
        tx.send(NotifierMessage::Withdraw {
            reminder: ReminderRef::Default(TaskId::from_uuid(uuid::Uuid::from_u128(15))),
            occurrence: FIRED_AT,
        })
        .await
        .expect("withdraw send");
        drop(tx);
        consumer.await.expect("consumer joins");
        let mut seen = Vec::new();
        while let Ok(event) = events.try_recv() {
            seen.push(event);
        }
        assert_eq!(seen, vec![expected(withdraw_failed, 15)]);

        let (health_tx, health_rx) = tokio::sync::watch::channel(DeliveryHealth::default());
        let tracker = HealthTracker::new(health_tx);
        tracker.apply(&expected(withdraw_failed, 15));
        assert!(!health_rx.borrow().degraded());
    }

    #[test]
    fn health_tracker_transitions_degraded_on_failure_and_clears_on_success() {
        let (health_tx, health_rx) = tokio::sync::watch::channel(DeliveryHealth::default());
        let tracker = HealthTracker::new(health_tx);
        assert!(!health_rx.borrow().degraded());
        tracker.apply(&expected(attempted, 16));
        tracker.apply(&expected(failed, 16));
        {
            let health = health_rx.borrow();
            assert!(health.degraded());
            assert_eq!(health.consecutive_failures, 1);
        }
        tracker.apply(&expected(attempted, 16));
        tracker.apply(&expected(delivered, 16));
        {
            let health = health_rx.borrow();
            assert!(!health.degraded());
            assert_eq!(health.consecutive_failures, 0);
        }
    }

    #[test]
    fn no_op_observer_is_a_no_op() {
        // The seam's optionality: the default observer swallows the
        // stream without effect.
        NoopObserver.on_event(expected(attempted, 17));
    }

    // -- the ToastBackend seam suite (#1369) --------------------------

    /// One shown toast, as the OS boundary received it (the mapped
    /// payload fields — the fake's exact observable).
    #[derive(Debug, Clone, PartialEq, Eq)]
    struct RecordedToast {
        summary: String,
        body: String,
        appname: &'static str,
        critical: bool,
    }

    /// The handwritten fake (`#1369` D4.2): records every shown
    /// payload, counts closes, hands out opaque handles, and carries a
    /// toggleable failure mode for the `NotifyError` path. No bus, no
    /// `DBus`, no platform code.
    #[derive(Default)]
    struct RecordingBackend {
        fails: std::sync::atomic::AtomicBool,
        shown: std::sync::Mutex<Vec<RecordedToast>>,
        closes: std::sync::atomic::AtomicUsize,
    }

    impl std::fmt::Debug for RecordingBackend {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("RecordingBackend")
        }
    }

    impl RecordingBackend {
        fn shown(&self) -> Vec<RecordedToast> {
            self.shown.lock().expect("fake lock").clone()
        }

        fn closes(&self) -> usize {
            self.closes.load(Ordering::SeqCst)
        }
    }

    impl ToastBackend for RecordingBackend {
        fn show<'a>(
            &'a self,
            payload: &'a ToastPayload,
        ) -> Pin<Box<dyn Future<Output = Result<ToastHandle, NotifyError>> + Send + 'a>> {
            Box::pin(async move {
                if self.fails.load(Ordering::SeqCst) {
                    return Err(NotifyError);
                }
                self.shown.lock().expect("fake lock").push(RecordedToast {
                    summary: payload.summary.clone(),
                    body: payload.body.clone(),
                    appname: payload.appname,
                    critical: payload.critical,
                });
                Ok(ToastHandle { platform: None })
            })
        }

        fn close<'a>(
            &'a self,
            _handle: ToastHandle,
        ) -> Pin<Box<dyn Future<Output = ()> + Send + 'a>> {
            Box::pin(async move {
                self.closes.fetch_add(1, Ordering::SeqCst);
            })
        }
    }

    /// The recording chime fake (the escalation suite's
    /// `RecordingChime` pattern, local to this module's boundary tests).
    #[derive(Default)]
    struct RecordingChime {
        chimed: std::sync::atomic::AtomicUsize,
    }

    impl std::fmt::Debug for RecordingChime {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("RecordingChime")
        }
    }

    impl ChimeSink for RecordingChime {
        fn chime(&self, _: f32) -> Result<(), crate::escalation::AudioError> {
            self.chimed.fetch_add(1, Ordering::SeqCst);
            Ok(())
        }
    }

    /// Kills: the `payload.critical` inversion and the tracking-insert
    /// drop. Normal insistence shows the default posture; Alarm
    /// insistence shows the critical one; the minted handle is tracked
    /// under `(reminder, occurrence)` — the withdraw of exactly that
    /// key closes it.
    #[tokio::test]
    async fn deliver_maps_insistence_to_the_critical_posture_and_tracks_the_handle() {
        let backend = Arc::new(RecordingBackend::default());
        let sink = DesktopSink::with_backend(Arc::clone(&backend) as Arc<dyn ToastBackend>);

        sink.deliver(&notification(ReminderAnchor::Task(TaskId::from_uuid(
            uuid::Uuid::from_u128(21),
        ))))
        .await
        .expect("the normal delivery lands");
        let mut alarm = notification(ReminderAnchor::Alarm(AdhocAlarmId::from_uuid(
            uuid::Uuid::from_u128(22),
        )));
        alarm.insistence = taskboard_domain::Insistence::Alarm;
        sink.deliver(&alarm)
            .await
            .expect("the alarm delivery lands");

        let shown = backend.shown();
        assert_eq!(shown.len(), 2, "both toasts reached the backend");
        assert!(!shown[0].critical, "Normal stays the default posture");
        assert!(shown[1].critical, "Alarm insistence maps critical (D-I9.1)");
        assert_eq!(backend.closes(), 0, "nothing withdrawn yet");

        let alarm_key_occurrence = alarm.occurrence;
        sink.withdraw(&alarm.reminder, &alarm_key_occurrence)
            .await
            .expect("the tracked toast withdraws");
        assert_eq!(
            backend.closes(),
            1,
            "the tracked handle was closed exactly once"
        );
    }

    /// Kills: the map-removal drop (a second withdraw would close
    /// twice) and the best-effort contract (an unknown key answers Ok
    /// and closes nothing).
    #[tokio::test]
    async fn withdraw_removes_the_tracked_handle_and_unknown_keys_are_ok() {
        let backend = Arc::new(RecordingBackend::default());
        let sink = DesktopSink::with_backend(Arc::clone(&backend) as Arc<dyn ToastBackend>);
        let note = notification(ReminderAnchor::Task(TaskId::from_uuid(
            uuid::Uuid::from_u128(23),
        )));
        sink.deliver(&note).await.expect("delivery lands");

        sink.withdraw(&note.reminder, &note.occurrence)
            .await
            .expect("the tracked toast withdraws");
        sink.withdraw(&note.reminder, &note.occurrence)
            .await
            .expect("the repeat withdraw is still Ok (best-effort contract)");
        sink.withdraw(
            &ReminderRef::Default(TaskId::from_uuid(uuid::Uuid::from_u128(99))),
            &note.occurrence,
        )
        .await
        .expect("the unknown key is Ok too");
        assert_eq!(
            backend.closes(),
            1,
            "one close total: the removal made the repeat a no-op"
        );
    }

    /// Kills: the `len() >= TRACK_CAP` arithmetic (`>` vs `>=`, the
    /// off-by-one). The 257th deliver clears the tracked set — so the
    /// first toast's key withdraws to no close, while the 257th's own
    /// key (re-inserted after the clear) still withdraws to one close.
    #[tokio::test]
    async fn deliver_past_the_track_cap_clears_the_tracked_set() {
        let backend = Arc::new(RecordingBackend::default());
        let sink = DesktopSink::with_backend(Arc::clone(&backend) as Arc<dyn ToastBackend>);
        let mut notes = Vec::new();
        for (u, secs) in (0..=256usize).zip(0i64..) {
            let mut note = notification(ReminderAnchor::Task(TaskId::from_uuid(
                uuid::Uuid::from_u128(1_000 + u as u128),
            )));
            // Distinct occurrences: the key is the (reminder,
            // occurrence) pair, so each fire tracks independently.
            note.occurrence = FIRED_AT + chrono::Duration::seconds(secs);
            sink.deliver(&note).await.expect("delivery lands");
            notes.push(note);
        }
        sink.withdraw(&notes[0].reminder, &notes[0].occurrence)
            .await
            .expect("evicted key withdraws Ok");
        assert_eq!(
            backend.closes(),
            0,
            "the cap cleared the tracked set: toast 1's handle is fire-and-forget"
        );
        let last = notes.last().expect("the 257th toast");
        sink.withdraw(&last.reminder, &last.occurrence)
            .await
            .expect("the re-tracked toast withdraws");
        assert_eq!(
            backend.closes(),
            1,
            "the 257th deliver tracked its handle after the clear"
        );
    }

    /// Kills: swallowing the typed error (the port must surface
    /// `NotifyError`) and tracking a handle for a failed show.
    #[tokio::test]
    async fn a_failing_backend_surfaces_notifyerror_and_does_not_track() {
        let backend = Arc::new(RecordingBackend::default());
        backend.fails.store(true, Ordering::SeqCst);
        let sink = DesktopSink::with_backend(Arc::clone(&backend) as Arc<dyn ToastBackend>);
        let note = notification(ReminderAnchor::Task(TaskId::from_uuid(
            uuid::Uuid::from_u128(24),
        )));
        let outcome = sink.deliver(&note).await;
        assert!(
            matches!(outcome, Err(NotifyError)),
            "the typed delivery failure surfaces: {outcome:?}"
        );
        sink.withdraw(&note.reminder, &note.occurrence)
            .await
            .expect("the failed delivery never tracked — withdraw stays Ok");
        assert_eq!(
            backend.closes(),
            0,
            "no handle was tracked for a failed show"
        );
    }

    /// The pure phrase table (`#1369` D4.3-5): each `FocusBoundary`
    /// variant maps to its typed pair; the pairs are the artifact under
    /// test (the toast's human rendering, pinned like the
    /// `toast_payload` title pins — a swap breaks the table).
    #[test]
    fn boundary_phrases_map_each_focus_boundary_variant() {
        let long = boundary_phrases(&FocusBoundary::BreakBegan { long: true });
        let short = boundary_phrases(&FocusBoundary::BreakBegan { long: false });
        let resumed = boundary_phrases(&FocusBoundary::FocusResumed);
        let idle = boundary_phrases(&FocusBoundary::SessionIdle);
        assert_eq!(
            long,
            ("Focus block complete", "Time for a long break."),
            "the long-break pair"
        );
        assert_eq!(
            short,
            ("Focus block complete", "Time for a short break."),
            "the short-break pair (same summary, distinct body)"
        );
        assert_eq!(
            resumed,
            ("Break over", "The next focus block has started."),
            "the resume pair"
        );
        assert_eq!(
            idle,
            ("Break over", "The focus session is idle."),
            "the idle pair (same summary, distinct body)"
        );
        assert_ne!(long, short, "the break length is distinguishable");
        assert_ne!(resumed, idle, "resume and idle are distinguishable");
    }

    /// Kills: dropping the chime call, skipping the toast on backend
    /// failure (the logged-and-dropped contract, D-R13), and a
    /// propagating panic. One boundary event = one toast + one chime
    /// through the shared sink; a failing backend still chimes.
    #[tokio::test]
    async fn desktop_boundaries_toasts_once_and_chimes_through_the_shared_sink() {
        let backend = Arc::new(RecordingBackend::default());
        let chime = Arc::new(RecordingChime::default());
        let boundaries = DesktopBoundaries::with_backend(
            Arc::clone(&chime) as Arc<dyn ChimeSink>,
            Arc::clone(&backend) as Arc<dyn ToastBackend>,
        );

        boundaries.boundary(&FocusBoundary::FocusResumed).await;
        let shown = backend.shown();
        assert_eq!(shown.len(), 1, "exactly one toast per boundary event");
        assert!(!shown[0].critical, "the boundary toast is passive (P12)");
        assert_eq!(
            chime.chimed.load(Ordering::SeqCst),
            1,
            "exactly one chime per boundary event"
        );

        // The failure leg: the toast refusal is logged-and-dropped and
        // never skips the chime.
        backend.fails.store(true, Ordering::SeqCst);
        boundaries.boundary(&FocusBoundary::SessionIdle).await;
        assert_eq!(
            chime.chimed.load(Ordering::SeqCst),
            2,
            "the chime survives a backend refusal"
        );
        assert_eq!(
            backend.shown().len(),
            1,
            "the failed show added no toast record"
        );
    }
}
