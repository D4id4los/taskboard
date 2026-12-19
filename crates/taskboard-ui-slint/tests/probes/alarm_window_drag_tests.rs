// SPDX-License-Identifier: AGPL-3.0-only

//! The alarm window's drag-applier seam suite (W-2, #1308 US-2/S2):
//! the delta accumulator and the platform arms, driven over
//! handwritten fakes — never a real window manager (the round law:
//! the drag pin is the delta-accumulator seam test). Assertions are
//! typed outcomes (`matches!`) — no log/message text (AGENTS §5).
//!
//! Platform postures under test:
//! - **delta arm** (X11/Windows): per-event read-modify-write against
//!   the sink's live position;
//! - **Wayland arm** (R-2 as amended 2026-11-24): the press requests
//!   the compositor-driven interactive move; client deltas are
//!   dropped for the gesture's duration;
//! - **fallback arm**: no placement channel (non-winit backend, or a
//!   Wayland refusal) — the typed no-op, never a wrong position.
//!
//! The third posture (#1767, US-55): the **compositor arm's grab
//! teardown**. A granted compositor move never delivers the matching
//! `PointerUp`, so the wiring layer arms a zero-duration one-shot
//! `Timer` dispatching a synthetic `PointerExited` (the
//! `teardown_runtime_drag` precedent) — Slint's synthetic grab on the
//! strip releases and the window's buttons stay clickable. The
//! mounted-window legs drive the real `AlarmWindow` through
//! `install_alarm_callbacks_with_sink` (the injected-fake seam; the
//! production wiring is the same body over the real sink).

use std::cell::Cell;
use std::rc::Rc;

use taskboard_ui_slint::{
    AlarmPlacementSink, CompositorMoveUnsupported, DragApplier, DragApply, DragArm,
};

/// The handwritten fake (AGENTS: fakes over mocks): a position sink
/// recording every `set_position` call, configurable per posture —
/// `compositor_grants` decides whether the interactive-move request
/// succeeds.
struct FakeSink {
    pos: Cell<(f32, f32)>,
    placements: std::cell::RefCell<Vec<(f32, f32)>>,
    compositor_grants: bool,
}

impl FakeSink {
    fn granted(compositor_grants: bool) -> Rc<Self> {
        Rc::new(Self {
            pos: Cell::new((0.0, 0.0)),
            placements: std::cell::RefCell::new(Vec::new()),
            compositor_grants,
        })
    }
}

impl AlarmPlacementSink for FakeSink {
    fn position(&self) -> (f32, f32) {
        self.pos.get()
    }

    fn set_position(&self, x: f32, y: f32) {
        self.pos.set((x, y));
        self.placements.borrow_mut().push((x, y));
    }

    fn request_compositor_move(&self) -> Result<(), CompositorMoveUnsupported> {
        if self.compositor_grants {
            Ok(())
        } else {
            Err(CompositorMoveUnsupported)
        }
    }

    fn placement_available(&self) -> bool {
        true
    }
}

/// Owned-sink adapter over the shared fake (the applier takes the
/// sink by value; the tests share the recording fake through `Rc`).
#[derive(Clone)]
struct SinkHandle(Rc<FakeSink>);

impl AlarmPlacementSink for SinkHandle {
    fn position(&self) -> (f32, f32) {
        self.0.position()
    }
    fn set_position(&self, x: f32, y: f32) {
        self.0.set_position(x, y);
    }
    fn request_compositor_move(&self) -> Result<(), CompositorMoveUnsupported> {
        self.0.request_compositor_move()
    }
    fn placement_available(&self) -> bool {
        self.0.placement_available()
    }
}

/// The delta arm (X11/Windows): each strip move lands the accumulated
/// delta — every apply is a read-modify-write against the sink's live
/// position, so the sum of the increments is exact and no update is
/// lost (US-2/AC-1).
#[test]
fn us2_s2_drag_by_applies_the_accumulated_delta() {
    let sink = FakeSink::granted(false);
    sink.pos.set((120.0, 80.0));
    let mut applier = DragApplier::with_session(SinkHandle(Rc::clone(&sink)), false);
    assert!(
        matches!(applier.press(), DragArm::Delta),
        "the X11 posture arms the delta accumulator"
    );
    assert!(matches!(
        applier.drag_by(15.0, 0.0),
        DragApply::Delta { x: 135.0, y: 80.0 }
    ));
    assert!(matches!(
        applier.drag_by(0.0, 7.5),
        DragApply::Delta { x: 135.0, y: 87.5 }
    ));
    let placements = sink.placements.borrow();
    assert_eq!(
        placements.as_slice(),
        [(135.0, 80.0), (135.0, 87.5)],
        "each move applied exactly its accumulated delta"
    );
}

/// The Wayland arm (R-2 amended): the press requests the
/// compositor-driven interactive move, and the drag deltas are
/// dropped while the compositor owns the gesture (US-2/AC-2) — the
/// typed outcome, faked seam: the request happened.
#[test]
fn us2_s2_wayland_arm_requests_the_compositor_move() {
    let sink = FakeSink::granted(true);
    sink.pos.set((10.0, 10.0));
    let mut applier = DragApplier::with_session(SinkHandle(Rc::clone(&sink)), true);
    assert!(
        matches!(applier.press(), DragArm::Compositor),
        "the Wayland posture requests the compositor-driven move"
    );
    assert!(
        matches!(applier.drag_by(40.0, 0.0), DragApply::CompositorMove),
        "a client delta under the compositor arm is dropped"
    );
    assert!(
        sink.placements.borrow().is_empty(),
        "the compositor arm never drives client placements"
    );
}

/// The fallback arm: without a placement channel (non-winit backend)
/// the press lands the typed no-op and no placement ever fires —
/// never a panic, never a wrong position.
#[test]
fn us2_s2_wayland_arm_falls_back_to_a_noop() {
    struct NoChannel;
    impl AlarmPlacementSink for NoChannel {
        fn position(&self) -> (f32, f32) {
            (0.0, 0.0)
        }
        fn set_position(&self, _x: f32, _y: f32) {
            panic!("the fallback arm never places");
        }
        fn request_compositor_move(&self) -> Result<(), CompositorMoveUnsupported> {
            Err(CompositorMoveUnsupported)
        }
        fn placement_available(&self) -> bool {
            false
        }
    }
    let mut applier = DragApplier::with_session(NoChannel, true);
    assert!(
        matches!(applier.press(), DragArm::Noop),
        "no placement channel: the fallback arm"
    );
    assert!(matches!(applier.drag_by(5.0, 5.0), DragApply::Noop));
}

/// The Wayland refusal arm: a compositor that refuses the
/// interactive move degrades to the fallback no-op too — never to a
/// client-side delta apply that would no-op into a wrong position
/// (R-2 amended).
#[test]
fn us2_s2_wayland_refusal_degrades_to_the_fallback_noop() {
    let sink = FakeSink::granted(false);
    let mut applier = DragApplier::with_session(SinkHandle(Rc::clone(&sink)), true);
    assert!(
        matches!(applier.press(), DragArm::Noop),
        "a Wayland compositor refusal degrades to the fallback no-op"
    );
    assert!(matches!(applier.drag_by(5.0, 5.0), DragApply::Noop));
    assert!(sink.placements.borrow().is_empty());
}

// -- the #1767 mounted-window legs (US-55): the compositor arm's
//    grab teardown over the real `AlarmWindow` -----------------------

use slint::ComponentHandle as _;
use taskboard_ui_slint::AlarmWindow;

/// One fixture alarm row (the batch2b alarm-window journeys' shape).
fn sample_alarm_row() -> taskboard_ui_slint::presentation::AlarmRow {
    use taskboard_domain::{AdhocAlarmId, ReminderRef};
    let id = AdhocAlarmId::from_uuid(uuid::Uuid::from_u128(0x1767_0001));
    taskboard_ui_slint::presentation::AlarmRow {
        alarm: Some(id),
        task: None,
        reminder: ReminderRef::Adhoc(id),
        occurrence: crate::support::fixture::PINNED_NOW,
        title: "tea is ready".into(),
    }
}

/// Mounts the real `AlarmWindow` over the injected fake (the
/// golden-visuals host pattern): one command channel, one shared row,
/// the production wiring body through the sink seam, shown and
/// settled on the mock clock.
fn mount_with_sink(
    sink: &Rc<FakeSink>,
    wayland: bool,
) -> (
    AlarmWindow,
    tokio::sync::mpsc::Receiver<taskboard_domain::StateCommand>,
) {
    let window = AlarmWindow::new().expect("the alarm window instantiates");
    let (tx, rx) = tokio::sync::mpsc::channel::<taskboard_domain::StateCommand>(16);
    let rows = Rc::new(std::cell::RefCell::new(vec![sample_alarm_row()]));
    let snooze_lane = Rc::new(std::cell::Cell::new(
        taskboard_ui_slint::presentation::ALARM_WINDOW_SNOOZE,
    ));
    taskboard_ui_slint::install_alarm_callbacks_with_sink(
        &window,
        &tx,
        &rows,
        &taskboard_ui_slint::keymap::Keymap::from_preset(
            taskboard_ui_slint::keymap::Preset::Standard,
        ),
        &snooze_lane,
        SinkHandle(Rc::clone(sink)),
        wayland,
        None,
    );
    let model = vec![taskboard_ui_slint::AlarmRowModel {
        title: "tea is ready".into(),
        phrase: "now".into(),
        task_anchored: false,
    }];
    window.set_rows(slint::ModelRc::new(slint::VecModel::from(model)));
    window.show().expect("show on the testing platform");
    crate::support::driver::advance_probe_clock(0);
    (window, rx)
}

/// A real pointer press on the strip's mid-point: the strip is the
/// first layout child (top padding `Theme.space-2` = 8 px, strip
/// height `Theme.space-2` = 8 px at the default scale), so the
/// mid-point is (20, 12) — the move-press pattern the probe suites
/// use, one clock tick between the phases. NO tick after the press:
/// the compositor arm's teardown is a zero-duration timer whose shot
/// the caller advances deliberately (the grab must still be observed
/// armed first).
fn press_strip(window: &AlarmWindow) {
    use slint::platform::{PointerEventButton, WindowEvent};
    let p = slint::LogicalPosition::new(20.0_f32, 12.0_f32);
    window
        .window()
        .dispatch_event(WindowEvent::PointerMoved { position: p });
    crate::support::driver::advance_probe_clock(1);
    window.window().dispatch_event(WindowEvent::PointerPressed {
        position: p,
        button: PointerEventButton::Left,
    });
}

/// A real pointer release at the strip's mid-point (the delta/no-op
/// arms' end-of-gesture — the grab clears as today).
fn release_strip(window: &AlarmWindow) {
    use slint::platform::{PointerEventButton, WindowEvent};
    let p = slint::LogicalPosition::new(20.0_f32, 12.0_f32);
    window
        .window()
        .dispatch_event(WindowEvent::PointerReleased {
            position: p,
            button: PointerEventButton::Left,
        });
    crate::support::driver::advance_probe_clock(1);
}

/// US-55/S1 (#1767 AC-1's arming half + AC-2): the compositor arm's
/// press grabs the strip (tearing the deferred `PointerExited` down
/// is the next step); the refusing (no-op) and delta arms arm NO
/// teardown — their grab survives the clock pass and clears only on
/// a real release, today's posture byte-identical.
#[test]
fn us55_s1_compositor_press_arms_the_teardown() {
    crate::support::driver::run(
        crate::support::driver::DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            // The compositor arm (a granting fake, the Wayland
            // posture): the press grabs the strip.
            let sink = FakeSink::granted(true);
            let (window, _rx) = mount_with_sink(&sink, true);
            press_strip(&window);
            assert!(
                window.get_strip_grabbed(),
                "the compositor arm's press grabs the strip (the teardown fires next)"
            );

            // The refusing arm (the Wayland posture over a refusing
            // fake — the fallback no-op) and the delta arm (the
            // X11/Windows posture): no teardown dispatch — the grab
            // stays past the clock pass and a real release clears it.
            for (sink, wayland) in [
                (FakeSink::granted(false), true),
                (FakeSink::granted(false), false),
            ] {
                let (arm_window, _rx) = mount_with_sink(&sink, wayland);
                press_strip(&arm_window);
                crate::support::driver::advance_probe_clock(0);
                assert!(
                    arm_window.get_strip_grabbed(),
                    "no teardown dispatch on the no-op/delta arm"
                );
                release_strip(&arm_window);
                assert!(
                    !arm_window.get_strip_grabbed(),
                    "the real release clears the grab (today's posture)"
                );
            }
        },
    );
}

/// US-55/S2 (#1767 AC-1's release half): after the compositor arm's
/// press, the zero-duration one-shot timer fires and the deferred
/// `PointerExited` tears the synthetic grab down — the strip's
/// pressed state clears with no `PointerUp` ever delivered.
#[test]
fn us55_s2_compositor_press_releases_the_strip_grab() {
    crate::support::driver::run(
        crate::support::driver::DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let sink = FakeSink::granted(true);
            let (window, _rx) = mount_with_sink(&sink, true);
            press_strip(&window);
            assert!(window.get_strip_grabbed(), "the press grabbed first");
            // The zero-duration timer fires on the mock clock pass.
            crate::support::driver::advance_probe_clock(0);
            assert!(
                !window.get_strip_grabbed(),
                "the deferred PointerExited released the strip grab"
            );
        },
    );
}

/// US-55/S3 (#1767 AC-1's click-through): after the teardown, a
/// synthesized click on the Dismiss button's mirrored center lands —
/// exactly one dismiss command dispatches (the click the stuck grab
/// used to deaden).
#[test]
fn us55_s3_click_through_dispatches_dismiss() {
    use slint::platform::{PointerEventButton, WindowEvent};
    crate::support::driver::run(
        crate::support::driver::DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let sink = FakeSink::granted(true);
            let (window, mut rx) = mount_with_sink(&sink, true);
            press_strip(&window);
            crate::support::driver::advance_probe_clock(0);
            assert!(!window.get_strip_grabbed(), "the grab is gone");

            // The click-through: press + release at the button's own
            // mirrored center (the typed probe seam — never a
            // Rust-side layout guess).
            let p =
                slint::LogicalPosition::new(window.get_dismiss_btn_x(), window.get_dismiss_btn_y());
            window
                .window()
                .dispatch_event(WindowEvent::PointerMoved { position: p });
            crate::support::driver::advance_probe_clock(1);
            window.window().dispatch_event(WindowEvent::PointerPressed {
                position: p,
                button: PointerEventButton::Left,
            });
            crate::support::driver::advance_probe_clock(1);
            window
                .window()
                .dispatch_event(WindowEvent::PointerReleased {
                    position: p,
                    button: PointerEventButton::Left,
                });
            crate::support::driver::advance_probe_clock(1);

            // Exactly one dismiss command (the typed variant, the
            // rows-cell row's own ids).
            let row = sample_alarm_row();
            let command = rx.try_recv().expect("the dismiss command dispatched");
            assert!(
                matches!(
                    command,
                    taskboard_domain::StateCommand::DismissReminder {
                        reminder,
                        occurrence
                    } if reminder == row.reminder && occurrence == row.occurrence
                ),
                "the click-through dispatches the dismiss command"
            );
            assert!(rx.try_recv().is_err(), "exactly one command dispatched");
        },
    );
}
