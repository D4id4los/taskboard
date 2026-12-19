// SPDX-License-Identifier: AGPL-3.0-only

//! The alarm window's runtime surface (#1357 extraction): the repaint
//! driver's alarm half (`run_alarm_pass`), the attention channel, the
//! W-2 drag-position seam (the typed applier, its placement sink trait
//! and the real window sink), the window's callback wiring, and the
//! persisted placement's typed mint + capture/apply seams (#1321).

use std::sync::Arc;

use arc_swap::ArcSwap;
use slint::ComponentHandle as _;
use tokio::sync::mpsc;

use taskboard_domain::{AppState, StateCommand};

use crate::adapter::install_alarm_task_rule_seams;
use crate::presentation;
use crate::requests::UiRequest;
use crate::timers::install_alarm_tooltip;
use crate::{AlarmLanes, AlarmRowModel, AlarmWindow};

/// The persisted alarm-window placement (US-56, #1321): the dragged
/// top-left corner in logical pixels. Private fields (the A1
/// pattern): the only constructor is the fallible
/// [`AlarmPlacement::try_new`], so everything downstream of a mint
/// carries minted values — no validate-and-forget.
///
/// **Leniency contract** (the `geometry::WindowGeometry` shape):
/// non-finite coordinates and magnitudes beyond [`AlarmPlacement::
/// MAX_SPAN`] refuse — a value past any real desktop span is a
/// corrupt table, not a position; the mint's `None` degrades to the
/// compositor-default placement (the caller's `None` arm), never a
/// wrong-position bug. Negative coordinates deliberately mint
/// (left-of/above the primary monitor is legitimate desktop
/// geography).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AlarmPlacement {
    x: f32,
    y: f32,
}

impl AlarmPlacement {
    /// The minting ceiling: a coordinate whose magnitude exceeds one
    /// million logical px is beyond any real desktop span (the
    /// documented leniency — the mint refuses rather than clamps).
    pub const MAX_SPAN: f32 = 1.0e6;

    /// Mints a placement from raw logical-pixel values, `None` on
    /// refusal (non-finite, or beyond `MAX_SPAN` in either axis).
    #[must_use]
    pub fn try_new(x: f32, y: f32) -> Option<Self> {
        if !x.is_finite() || !y.is_finite() {
            return None;
        }
        if x.abs() > Self::MAX_SPAN || y.abs() > Self::MAX_SPAN {
            return None;
        }
        Some(Self { x, y })
    }

    /// The stored top-left corner's x, in logical px.
    #[must_use]
    pub const fn x(self) -> f32 {
        self.x
    }

    /// The stored top-left corner's y, in logical px.
    #[must_use]
    pub const fn y(self) -> f32 {
        self.y
    }
}

/// The repaint driver's alarm half, detached from `UiHandle` so the
/// closure can hold cheap clones: derive + open/hide + attention (see
/// the mount tests, which drive it directly).
pub(crate) fn run_alarm_pass(
    lanes: &std::rc::Rc<AlarmLanes>,
    state: &Arc<ArcSwap<AppState>>,
    minute_boundary: bool,
) {
    let now = chrono::Utc::now();
    let published = state.load();
    // The snooze hop's pass mirror (#1698): the click-time read in the
    // verb callbacks always sees the published setting's value.
    lanes
        .snooze
        .set(published.settings.alarm_window_snooze_mins.delta());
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
                    install_alarm_callbacks_with_sink(
                        &window,
                        &lanes.commands,
                        &lanes.rows,
                        &lanes.keymap,
                        &lanes.snooze,
                        AlarmWindowSink {
                            window: window.as_weak(),
                        },
                        wayland_session(),
                        Some(&lanes.requests),
                    );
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
        // The placement restore (US-56/S3, #1321): the stored logical
        // position applies at the FIRST mount — through the placement
        // sink (the only position channel; `placement_available() ==
        // false` on a non-winit backend keeps the arm structurally
        // inert and the compositor default stands) — before the
        // show, and exactly once (the apply-once latch: a later pass
        // never re-teleports a dragged window).
        if let Some(placement) = lanes.placement.filter(|_| !lanes.placement_sent.get()) {
            let applied = apply_stored_placement(
                &AlarmWindowSink {
                    window: window.as_weak(),
                },
                placement,
            );
            if !applied {
                tracing::debug!(
                    "alarm window: no placement channel; the compositor default stands"
                );
            }
            lanes.placement_sent.set(true);
        }
        let model: Vec<AlarmRowModel> = rows
            .iter()
            .map(|row| AlarmRowModel {
                title: row.title.clone().into(),
                phrase: presentation::notification_phrase(row.occurrence, now).into(),
                task_anchored: row.task.is_some(),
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
    } else if let Some(window) = lanes.window.borrow_mut().take() {
        // The hide leg's placement capture (US-56/S2, #1321): the
        // compositor arm has no client-side end event, so this read
        // of the LIVE sink position is the only honest capture of a
        // compositor-dragged session (the trap-3 law: never a cached
        // origin). Taken before the hide — the window must still be
        // alive to read.
        capture_alarm_placement(
            &lanes.requests,
            &AlarmWindowSink {
                window: window.as_weak(),
            },
        );
        if let Err(err) = window.hide() {
            tracing::warn!(%err, "alarm window: hide failed");
            // Dropped: a drained set tears the window down again.
        }
    }
    *lanes.rows.borrow_mut() = rows;
}

/// The placement capture (US-56/S1–S2, #1321): reads the sink's LIVE
/// position (never a cached origin), mints it, and sends one
/// `UiRequest::AlarmWindowPlacementChanged` — the debounced lane's
/// latest-wins input. A no-placement-channel sink (non-winit
/// backend — `position()` would read a placeholder) and a refusing
/// mint are typed skips, never a bogus persist; a full/closed inbox
/// logs the drop (the lane's standing posture). The seam the delta
/// arm's drag-end wiring and the pass's hide leg share (one body —
/// the capture points can never drift apart).
pub fn capture_alarm_placement(requests: &mpsc::Sender<UiRequest>, sink: &impl AlarmPlacementSink) {
    if !sink.placement_available() {
        tracing::debug!("alarm window: no placement channel; placement capture skipped");
        return;
    }
    let (x, y) = sink.position();
    let Some(placement) = AlarmPlacement::try_new(x, y) else {
        tracing::warn!(
            "alarm window: live position refused by the placement mint; capture skipped"
        );
        return;
    };
    if requests
        .try_send(UiRequest::AlarmWindowPlacementChanged { placement })
        .is_err()
    {
        tracing::warn!("alarm window: placement request dropped (inbox full or closed)");
    }
}

/// The mount-time placement apply (US-56/S3, #1321): moves the window
/// to the stored logical position through the placement sink — the
/// only position channel — before the first show. `false` when no
/// placement channel exists (a non-winit backend: the compositor
/// default stands; the caller's latch consumes either way —
/// apply-once). The seam the pass's lazy-build arm and the probe
/// suite share.
pub fn apply_stored_placement(sink: &impl AlarmPlacementSink, placement: AlarmPlacement) -> bool {
    if !sink.placement_available() {
        return false;
    }
    sink.set_position(placement.x(), placement.y());
    true
}

/// The attention channel (D-6): request — never focus. The types come
/// through slint's own `unstable-winit-030` re-export (no direct winit
/// dependency enters any manifest); a non-winit backend fails
/// `has_winit_window` and the channel no-ops structurally.
pub(crate) fn request_attention(window: &AlarmWindow) {
    use slint::winit_030::{WinitWindowAccessor, winit};
    let slint_window = window.window();
    if !slint_window.has_winit_window() {
        return;
    }
    slint_window.with_winit_window(|w| {
        w.request_user_attention(Some(winit::window::UserAttentionType::Critical));
    });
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
pub(crate) fn wayland_session() -> bool {
    std::env::var_os("WAYLAND_DISPLAY").is_some() || std::env::var_os("WAYLAND_SOCKET").is_some()
}

/// The real placement sink over the lazily mounted alarm window: the
/// weak handle upgrades per call (the window is torn down by a
/// drained roster at any moment; the drag dies with it).
#[derive(Clone)]
pub(crate) struct AlarmWindowSink {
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

/// The W-2 drag seams (US-2/S1–S2): the press decides the platform
/// arm, the moves accumulate through the applier. The applier state
/// rides a shared cell (the two callbacks split the press from the
/// moves); `request_attention` is never armed by drag motion — the
/// applier touches only the window position.
///
/// #1767: the compositor arm's grab teardown. Under a granting
/// Wayland compositor the press hands the gesture to
/// `xdg_toplevel.move` and no client `PointerUp` is ever delivered —
/// Slint's synthetic mouse grab would hold the strip's `TouchArea`
/// forever, deadening every later click. The Compositor arm therefore
/// arms a zero-duration one-shot `Timer` dispatching a synthetic
/// `PointerExited` (the `teardown_runtime_drag` precedent,
/// `adapter/interpret.rs`): the runtime tears the in-flight drag down
/// outside the callback, and the `TouchArea` Exit arm clears
/// pressed/hover. Only the Compositor arm tears down — the delta and
/// fallback arms keep today's posture (a real release arrives there).
/// `DragApplier` itself stays pure: the teardown is the wiring
/// layer's concern (the seam/probe split the file already documents).
/// The `Rc<Timer>` is held by the closure (the adapter's
/// `drag_teardown_timer` field precedent — a dropped `Timer` never
/// fires). `requests` arms the placement capture (#1321): the strip's
/// release seam (US-56/S1 — the delta arm's end-of-gesture point)
/// reads the sink's LIVE position through the shared capture body
/// ([`capture_alarm_placement`]).
fn install_drag_seams(
    window: &AlarmWindow,
    sink: impl AlarmPlacementSink + Clone + 'static,
    wayland_session: bool,
    requests: Option<&mpsc::Sender<UiRequest>>,
) {
    // The capture's own sink instance first (the release seam reads
    // through it); the applier then consumes the original.
    let capture_sink = sink.clone();
    let applier = std::rc::Rc::new(std::cell::RefCell::new(DragApplier::with_session(
        sink,
        wayland_session,
    )));
    let teardown_timer = std::rc::Rc::new(slint::Timer::default());
    let press = std::rc::Rc::clone(&applier);
    let weak = window.as_weak();
    window.on_drag_start(move || {
        let arm = press.borrow_mut().press();
        tracing::debug!(?arm, "alarm window drag: strip press");
        if arm == DragArm::Compositor {
            // Deferred onto the zero-duration one-shot (the #1751
            // `dispatch_traversal` precedent): the dispatch runs
            // outside this callback, never re-entering the strip
            // mid-press.
            let weak = weak.clone();
            teardown_timer.start(
                slint::TimerMode::SingleShot,
                std::time::Duration::ZERO,
                move || {
                    if let Some(w) = weak.upgrade() {
                        w.window()
                            .dispatch_event(slint::platform::WindowEvent::PointerExited);
                    }
                },
            );
        }
    });
    window.on_drag_by(move |dx, dy| {
        applier.borrow_mut().drag_by(dx, dy);
    });
    if let Some(requests) = requests {
        // The release capture (US-56/S1, #1321): every strip release
        // reads the LIVE position (the sink's own read — never a
        // cached origin); the debounced lane coalesces bursts and the
        // capture skips typed when no placement channel exists.
        let requests = requests.clone();
        window.on_drag_end(move || {
            capture_alarm_placement(&requests, &capture_sink);
        });
    }
}

/// The alarm window's callback wiring: the three verbs index-keyed
/// over the shared rows cell, each dispatching exactly one engine
/// command (D-I8); the Escape arm; the W-2 drag seams over the
/// position applier; the W-3 tooltip driver. Public for the journey
/// suites (the established component-journey seam pattern — the
/// golden-visuals host mounts the same window directly). A full
/// inbox degrades to a logged drop, never a panic. The placement
/// capture (#1321) is NOT wired here — the pass builds through
/// [`install_alarm_callbacks_with_sink`] with the request lane.
pub fn install_alarm_callbacks(
    window: &AlarmWindow,
    commands: &mpsc::Sender<StateCommand>,
    rows: &std::rc::Rc<std::cell::RefCell<Vec<presentation::AlarmRow>>>,
    keymap: &crate::keymap::Keymap,
    snooze: &std::rc::Rc<std::cell::Cell<chrono::TimeDelta>>,
) {
    install_alarm_callbacks_with_sink(
        window,
        commands,
        rows,
        keymap,
        snooze,
        AlarmWindowSink {
            window: window.as_weak(),
        },
        wayland_session(),
        None,
    );
}

/// Builds the alarm window's index-keyed row applier — ONE definition
/// for the wiring entry's timer verbs and the task-rule seam family's
/// Done / Mute pair (hoisted from the two verbatim nested copies
/// after the `SonarCloud` new-code duplication gate flagged them):
/// resolves the button index to its row (a stray index degrades to a
/// no-op), then dispatches one command; a kind-refusing constructor
/// (Decision 26.5's R-1 guards — the typed `None`) and a full inbox
/// are the same logged-drop degradation family.
pub(crate) fn alarm_row_applier(
    rows: &std::rc::Rc<std::cell::RefCell<Vec<presentation::AlarmRow>>>,
    sender: &mpsc::Sender<StateCommand>,
    action: &'static str,
    command: impl Fn(&presentation::AlarmRow) -> Option<StateCommand> + 'static,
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
        let Some(command) = command(&row) else {
            return;
        };
        if let Err(err) = sender.try_send(command) {
            tracing::warn!(%err, "alarm window: {action} command dropped");
        }
    }
}

/// The same wiring over an injected placement sink + session posture:
/// the probe suites' seam (#1767 — the compositor arm is unreachable
/// on the testing backend, where the real sink has no winit window
/// and `wayland_session()` reads the CI env). Production
/// [`install_alarm_callbacks`] delegates with the real sink and the
/// detected posture; the two must stay behaviorally identical (one
/// body, two constructors). `requests` arms the placement capture
/// (#1321): the strip's release seam reads the sink's LIVE position
/// and sends one `AlarmWindowPlacementChanged` (`None` = no capture
/// wiring — the detached journey mounts).
#[allow(clippy::too_many_lines)] // one seam block, kept flat
#[allow(clippy::too_many_arguments)] // the wiring seam's own shape: window, the three shared lanes, the snooze hop (#1698), the placement sink + posture + request lane (#1321)
pub fn install_alarm_callbacks_with_sink(
    window: &AlarmWindow,
    commands: &mpsc::Sender<StateCommand>,
    rows: &std::rc::Rc<std::cell::RefCell<Vec<presentation::AlarmRow>>>,
    keymap: &crate::keymap::Keymap,
    snooze: &std::rc::Rc<std::cell::Cell<chrono::TimeDelta>>,
    sink: impl AlarmPlacementSink + Clone + 'static,
    wayland_session: bool,
    requests: Option<&mpsc::Sender<UiRequest>>,
) {
    // The click-time lane read (#1698): each closure clones the lane
    // Rc (the 'static capture), so a pass-mirrored setting lands at
    // the NEXT click without re-wiring.
    window.on_dismiss(alarm_row_applier(rows, commands, "dismiss", {
        let snooze = std::rc::Rc::clone(snooze);
        move |row| {
            presentation::alarm_command_with_snooze(
                row,
                presentation::AlarmVerb::Dismiss,
                snooze.get(),
            )
        }
    }));
    window.on_snooze(alarm_row_applier(rows, commands, "snooze", {
        let snooze = std::rc::Rc::clone(snooze);
        move |row| {
            presentation::alarm_command_with_snooze(
                row,
                presentation::AlarmVerb::Snooze,
                snooze.get(),
            )
        }
    }));
    window.on_cancel(alarm_row_applier(rows, commands, "cancel", {
        let snooze = std::rc::Rc::clone(snooze);
        move |row| {
            presentation::alarm_command_with_snooze(
                row,
                presentation::AlarmVerb::Cancel,
                snooze.get(),
            )
        }
    }));
    // The task-anchored pair (Decision 26.5, #1893, W-1/W-2): the
    // Done / Mute index-keyed appliers — the seam-family home, one
    // call from the window's single wiring entry.
    install_alarm_task_rule_seams(window, commands, rows);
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
    // The W-2 drag seams (US-2/S1–S2) — see [`install_drag_seams`].
    install_drag_seams(window, sink, wayland_session, requests);
    // Single-source-of-truth keyboard ladder (#1360): resolve every
    // AlarmWindow keystroke through `Keymap::resolve` over the total-mask
    // `[ContextId::AlarmWindow]` chain, then dispatch to the same window
    // callbacks the buttons invoke (click ≡ key, and user `taskboard.toml`
    // overrides apply automatically).
    {
        let weak = window.as_weak();
        let keymap = keymap.clone();
        window.on_intercept_key(move |text, modifiers| {
            let Some(stroke) = crate::adapter::to_stroke(&text, modifiers) else {
                return false;
            };
            let Some(action) = keymap.resolve(&[crate::actions::ContextId::AlarmWindow], &[stroke])
            else {
                return false;
            };
            let Some(w) = weak.upgrade() else {
                return false;
            };
            match action {
                crate::actions::ActionId::MenuPrevious => {
                    w.invoke_select(-1);
                    true
                }
                crate::actions::ActionId::MenuNext => {
                    w.invoke_select(1);
                    true
                }
                crate::actions::ActionId::AlarmDismiss => {
                    w.invoke_dismiss(w.get_selected_row());
                    true
                }
                crate::actions::ActionId::AlarmSnooze => {
                    w.invoke_snooze(w.get_selected_row());
                    true
                }
                crate::actions::ActionId::AlarmCancel => {
                    w.invoke_cancel(w.get_selected_row());
                    true
                }
                crate::actions::ActionId::MenuDismiss => {
                    w.invoke_escape_requested();
                    true
                }
                _ => false,
            }
        });
    }
    // The W-3 tooltip driver (US-3): the delay timer, the size
    // hand-off and the placement run against this window; the panel
    // mounts Slint-side when the raised state pends.
    install_alarm_tooltip(window);
}
