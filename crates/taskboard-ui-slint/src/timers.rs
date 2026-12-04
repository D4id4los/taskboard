// SPDX-License-Identifier: AGPL-3.0-only

//! The UI's timer machinery (#1357 extraction): the D1 repaint driver
//! (signal/system drain, the wall-minute and wall-second boundaries),
//! the wall-second boundary detector, and the tooltip delay/placement
//! drivers shared by the main and alarm windows. No behaviour change —
//! moved verbatim from `lib.rs`, visibility widened to `pub(crate)`
//! where a root-side caller or test needs it.

use std::rc::Rc;
use std::sync::Arc;

use slint::ComponentHandle as _;
use tokio::sync::broadcast;

use taskboard_domain::{EngineSignal, SystemEvent};

use crate::{AlarmWindow, AppWindow, Theme, TooltipState, UiHandle, adapter, tooltip};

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
pub(crate) fn install_tooltip_delay(window: &AppWindow) -> std::rc::Rc<slint::Timer> {
    install_tooltip_driver(window)
}

/// Arms the alarm window's tooltip driver (W-3, US-3): the same
/// [`install_tooltip_driver`] over the alarm window's host facts.
/// The panel mounts Slint-side; without this driver the pending
/// state would never become visible (the placement hand-off would
/// never land).
pub(crate) fn install_alarm_tooltip(window: &AlarmWindow) -> std::rc::Rc<slint::Timer> {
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

/// Starts the D1 repaint driver: a repeating slint `Timer` on the
/// slint thread that drains the engine-signal and system-event
/// receivers (non-blocking; `Lagged` counts as changed — chunk 1's
/// recorded semantics), detects the wall-minute boundary (the
/// reminders §7 time repaint) and the wall-second boundary (r4 D17's
/// per-second tick, gated on [`adapter::Adapter`]'s
/// `seconds_surfaces_active`), and refreshes when anything fired.
#[allow(clippy::too_many_lines)] // the cadence tick: one flat pass, every drain in lane order
pub(crate) fn start_repaint_driver(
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
            // Coalesce all reply drains, fold callbacks, and the
            // trailing signal/time refresh into at most one
            // `models::push` pass per cadence tick (#1751).
            adapter.borrow_mut().begin_refresh_batch();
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
            // The audio-posture drain (ruling 37a, #1322): the same
            // non-blocking poll — a changed posture snapshot repaints
            // the chip, the Settings caption, and the StatusPanel row
            // within the tick.
            if adapter.borrow_mut().drain_audio_posture(&window) {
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
            // The Test chime reply drain (US-62, ruling 36a): the same
            // non-blocking poll — a settled typed outcome folds the
            // settings status line and the `chime-test-outcome-shown`
            // seam fires outside the adapter borrow (the re-entrancy
            // law).
            if adapter.borrow_mut().poll_chime_test(&window) {
                window.invoke_chime_test_outcome_shown();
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
            adapter.borrow_mut().end_refresh_batch(&window);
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
                crate::run_alarm_pass(lanes, &state, minute_boundary);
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
    pub(crate) fn crossed(&self, active: bool, wall_second: i64) -> bool {
        let changed = self.0.get() != Some(wall_second);
        if changed {
            self.0.set(Some(wall_second));
        }
        active && changed
    }
}
