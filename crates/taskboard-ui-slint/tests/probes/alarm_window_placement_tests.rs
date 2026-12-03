// SPDX-License-Identifier: AGPL-3.0-only

//! The alarm window's persisted-placement suite (US-56, #1321): the
//! delta-release capture, the hide-leg capture's live read, the
//! mount-time apply, and the mint's typed refusals — driven over
//! handwritten fakes (never a real window manager). The app-crate
//! halves (the config round-trip, the lenient hand-over mint, the
//! debounced persist lane) live beside their production code as named
//! twins (`config.rs`, `ui.rs`, `ui_requests.rs`). Assertions are
//! typed outcomes (`matches!`) — no log/message text (AGENTS §5).

use std::cell::Cell;
use std::rc::Rc;

use slint::ComponentHandle as _;
use taskboard_ui_slint::alarms::{
    AlarmPlacement, AlarmPlacementSink, CompositorMoveUnsupported, capture_alarm_placement,
};
use taskboard_ui_slint::requests::UiRequest;

/// The handwritten fake (AGENTS: fakes over mocks): a position sink
/// whose live position the test mutates — the capture's "never a
/// cached origin" law reads through it at call time.
struct RecordingSink {
    pos: Cell<(f32, f32)>,
    placements: std::cell::RefCell<Vec<(f32, f32)>>,
}

impl RecordingSink {
    fn new(x: f32, y: f32) -> Rc<Self> {
        Rc::new(Self {
            pos: Cell::new((x, y)),
            placements: std::cell::RefCell::new(Vec::new()),
        })
    }
}

impl AlarmPlacementSink for RecordingSink {
    fn position(&self) -> (f32, f32) {
        self.pos.get()
    }

    fn set_position(&self, x: f32, y: f32) {
        self.pos.set((x, y));
        self.placements.borrow_mut().push((x, y));
    }

    fn request_compositor_move(&self) -> Result<(), CompositorMoveUnsupported> {
        Ok(())
    }

    fn placement_available(&self) -> bool {
        true
    }
}

/// US-56/S1 (#1321 AC-3): the delta arm's release captures the LIVE
/// position — the drag moved the fake, the strip's `drag-end` seam
/// sends exactly one `AlarmWindowPlacementChanged` carrying the
/// post-drag coordinates (never the drag's origin).
#[test]
fn us56_s1_delta_release_sends_the_live_position() {
    crate::support::driver::run(
        crate::support::driver::DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let sink = RecordingSink::new(120.0, 80.0);
            let window = taskboard_ui_slint::AlarmWindow::new()
                .expect("the alarm window instantiates on the testing backend");
            let (tx, _rx) = tokio::sync::mpsc::channel::<taskboard_domain::StateCommand>(16);
            let (req_tx, mut req_rx) = tokio::sync::mpsc::channel::<UiRequest>(16);
            let rows = Rc::new(std::cell::RefCell::new(Vec::new()));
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
                FakeHandle(Rc::clone(&sink)),
                false, // the delta posture (X11/Windows): releases arrive client-side
                Some(&req_tx),
            );
            window.show().expect("show on the testing platform");
            crate::support::driver::advance_probe_clock(0);

            // The drag: press, one delta, release (the slint-level
            // seams — the strip's `up` arm invokes `drag-end`).
            window.invoke_drag_start();
            window.invoke_drag_by(30.0, 0.0);
            window.invoke_drag_end();
            crate::support::driver::advance_probe_clock(0);

            let UiRequest::AlarmWindowPlacementChanged { placement } =
                req_rx.try_recv().expect("the capture request sent")
            else {
                panic!("typed outcome expected");
            };
            assert_eq!(
                placement,
                AlarmPlacement::try_new(150.0, 80.0).expect("sane"),
                "the release captures the post-drag live position"
            );
            assert!(
                req_rx.try_recv().is_err(),
                "exactly one capture request per release"
            );
        },
    );
}

/// US-56/S2 (#1321 AC-3): the hide leg's capture reads the sink's
/// LIVE position — the same capture body the pass's hide leg runs;
/// mutating the sink between calls proves the read is at call time
/// (never a cached origin), and the latest position is the one the
/// lane carries.
#[test]
fn us56_s2_hide_leg_sends_the_live_position() {
    let sink = RecordingSink::new(10.0, 20.0);
    let (req_tx, mut req_rx) = tokio::sync::mpsc::channel::<UiRequest>(16);

    capture_alarm_placement(&req_tx, sink.as_ref());
    // The user drags further (the compositor-owned gesture moves the
    // window; no client-side event ever fires) — the live read sees it.
    sink.pos.set((400.0, 300.0));
    capture_alarm_placement(&req_tx, sink.as_ref());

    let UiRequest::AlarmWindowPlacementChanged { placement: first } =
        req_rx.try_recv().expect("the first capture sent")
    else {
        panic!("typed outcome expected");
    };
    let UiRequest::AlarmWindowPlacementChanged { placement: second } =
        req_rx.try_recv().expect("the second capture sent")
    else {
        panic!("typed outcome expected");
    };
    assert_eq!(
        first,
        AlarmPlacement::try_new(10.0, 20.0).expect("sane"),
        "the first capture read the position at its call time"
    );
    assert_eq!(
        second,
        AlarmPlacement::try_new(400.0, 300.0).expect("sane"),
        "the hide leg's read is live, never a cached origin"
    );
}

/// US-56/S3 (#1321 AC-1): the mount-time apply moves the window
/// through the placement sink — the recorded fake carries the stored
/// logical position verbatim, negative coordinates included (left-of
/// primary is legitimate geography).
#[test]
fn us56_s3_mount_applies_the_stored_placement() {
    let sink = RecordingSink::new(0.0, 0.0);
    let placement = AlarmPlacement::try_new(-300.5, 120.0).expect("negative coordinates mint");
    assert!(
        taskboard_ui_slint::alarms::apply_stored_placement(sink.as_ref(), placement),
        "an available sink applies the placement"
    );
    assert_eq!(
        sink.placements.borrow().as_slice(),
        &[(-300.5, 120.0)],
        "the mount applied exactly the stored position"
    );
}

/// US-56/S4 (#1321 AC-2, the UI-crate half): the mint refuses the
/// hostile raw values — non-finite and beyond-any-desktop coordinates
/// mint `None` (the compositor default stands); negative coordinates
/// mint. The app-crate halves of this refusal live beside the
/// hand-over (`ui.rs::resolve_mints_the_alarm_placement_leniently`)
/// and the config decode (`config.rs`'s round-trip twins).
#[test]
fn us56_s4_hostile_table_degrades_to_the_compositor_default() {
    assert_eq!(AlarmPlacement::try_new(f32::NAN, 0.0), None, "NaN refuses");
    assert_eq!(
        AlarmPlacement::try_new(0.0, f32::INFINITY),
        None,
        "inf refuses"
    );
    assert_eq!(
        AlarmPlacement::try_new(AlarmPlacement::MAX_SPAN * 2.0, 0.0),
        None,
        "beyond-any-desktop refuses"
    );
    assert_eq!(
        AlarmPlacement::try_new(0.0, -AlarmPlacement::MAX_SPAN * 2.0),
        None,
        "beyond-any-desktop refuses on either axis"
    );
    assert!(
        AlarmPlacement::try_new(-300.5, 120.0).is_some(),
        "negative coordinates are legitimate geography"
    );
    assert!(
        AlarmPlacement::try_new(AlarmPlacement::MAX_SPAN, AlarmPlacement::MAX_SPAN).is_some(),
        "the documented ceiling itself mints"
    );
}

/// Owned-sink adapter over the shared fake (the wiring takes the
/// sink by value; the test shares the recording fake through `Rc`).
#[derive(Clone)]
struct FakeHandle(Rc<RecordingSink>);

impl AlarmPlacementSink for FakeHandle {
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
