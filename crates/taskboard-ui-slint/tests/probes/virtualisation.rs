// SPDX-License-Identifier: AGPL-3.0-only

//! The virtualisation engagement suite (#373 stage-1 plan D-3): the
//! slint compiler's `ListView` contract is undocumented and
//! version-pinned — a lost element name or a lost length property
//! makes every wrapped `for` silently render **eager**, goldens and
//! journeys cannot see it, and every virtualisation win is forfeited.
//! These probes guard the contract at runtime, forever (the
//! `pin_guard.rs` discipline, applied at runtime instead of manifest
//! level): they must never be `#[ignore]`d or fixture-starved.
//!
//! The observable is the **live-instantiation count** via the
//! backend's per-instance element query (one entry per live
//! repetition instance) — no production-markup hooks.
//!
//! All probes run the software renderer (`headless_renderer: true`):
//! the deep-board capture at the i16 crash scale needs it, and one
//! process holds one platform (#1016), so the whole module standardizes
//! on the renderer-on mode (merged into `probe_pixel.rs`). An eager shape
//! renders all N instances; an engaged shape renders only the
//! viewport window. The ratios asserted are failure detectors on the
//! eager garbage, deliberately not success ceilings: strictly better
//! virtualisation (a smaller window) still passes.

use crate::support;

use support::driver::{
    DriverOptions, SlintDriver, advance_probe_clock, find_all_by_id_on, find_by_label_on,
};

include!(concat!(env!("OUT_DIR"), "/virtualisation_probe.rs"));

use slint::{ComponentHandle as _, Model as _};

fn run_probe(job: impl FnOnce(&mut SlintDriver) + Send + 'static) {
    support::driver::run(
        DriverOptions {
            headless_renderer: true,
        },
        |driver| {
            job(driver);
        },
    );
}

fn model_of(n: usize) -> slint::ModelRc<slint::SharedString> {
    slint::ModelRc::new(slint::VecModel::from(
        (0..n)
            .map(|i| slint::format!("card-{i}"))
            .collect::<Vec<_>>(),
    ))
}

/// The eager control: 300 delegates in a 400 px viewport all exist —
/// the probe's counting path works and the eager shape is what we
/// think it is.
#[test]
fn the_eager_control_instantiates_every_delegate() {
    run_probe(|_driver| {
        let probe = EagerProbe::new().expect("the eager probe instantiates");
        probe.show().expect("show on the testing platform");
        probe.set_items(model_of(300));
        advance_probe_clock(0);

        let instances = find_all_by_id_on(&probe, "EagerProbe::item");
        eprintln!("eager instances: {}", instances.len());
        assert_eq!(
            instances.len(),
            300,
            "the plain `for` must instantiate every delegate (the eager control)"
        );
        let first = find_by_label_on(&probe, "card-0");
        assert!(first.is_some(), "the counting path addresses delegates");
    });
}

/// The engaged probe: the identical delegate inside the real
/// `ListView` renders a viewport-scale window, not 300 instances. A
/// lost element name or any lost length property re-arms the eager
/// shape and fails the ratio (a failure detector, never a success
/// ceiling: a smaller window passes). The labelled-element guard
/// rejects the degenerate "engaged but renders nothing" breakage.
#[test]
fn the_list_view_engages_the_virtual_repeater() {
    run_probe(|_driver| {
        let probe = ListViewProbe::new().expect("the list-view probe instantiates");
        probe.show().expect("show on the testing platform");
        probe.set_items(model_of(300));
        probe.set_total(300);
        advance_probe_clock(0);

        let instances = find_all_by_id_on(&probe, "ListViewProbe::item");
        assert!(
            !instances.is_empty(),
            "an engaged ListView still renders its viewport"
        );
        assert!(
            instances.len() * 4 < 300,
            "the ListView must engage the compiler's virtual repeater: got {} \
             live instances of 300 — the eager shape means the element name or \
             one of the five length properties (content-y/height/width, \
             visible-height/width) no longer satisfies the compiler contract",
            instances.len()
        );
        assert!(
            find_by_label_on(&probe, "card-0").is_some(),
            "the engaged viewport renders its first delegate"
        );
    });
}

/// The seek smoke: driving the nonce edge to a deep row makes that
/// row live and lands it inside the viewport (the focus-into-view
/// seam's runtime half — the top-anchor seek through the runtime's
/// own average-height divisor).
#[test]
fn the_seek_makes_a_deep_row_live_and_visible() {
    run_probe(|_driver| {
        let probe = ListViewProbe::new().expect("the list-view probe instantiates");
        probe.show().expect("show on the testing platform");
        probe.set_items(model_of(300));
        probe.set_total(300);
        advance_probe_clock(0);

        assert!(
            find_by_label_on(&probe, "card-250").is_none(),
            "before the seek the deep row is off-viewport (not instantiated)"
        );

        probe.set_req_row(250);
        probe.set_req_nonce(1);
        advance_probe_clock(0);

        let target = find_by_label_on(&probe, "card-250")
            .unwrap_or_else(|| panic!("the seek instantiates the target row"));
        let position = target.absolute_position();
        let size = target.size();
        assert!(
            position.y >= 0.0 && position.y + size.height <= 400.0,
            "the sought row sits fully inside the 400 px viewport, got y={} h={}",
            position.y,
            size.height
        );
    });
}

// -- the row-anchored compensation legs (#592 stage 2) ---------------------

/// The probe-side mount for the compensation contract: 300 uniform
/// 64 px rows in a 400 px viewport, seek-driven to a deep window.
fn mount_anchor_probe(
    driver: &mut SlintDriver,
    anchored: bool,
) -> (
    RowAnchoredProbe,
    std::rc::Rc<slint::VecModel<slint::SharedString>>,
) {
    let probe = RowAnchoredProbe::new().expect("the row-anchor probe instantiates");
    probe.show().expect("show on the testing platform");
    let model: std::rc::Rc<slint::VecModel<slint::SharedString>> =
        std::rc::Rc::new(slint::VecModel::from(
            (0..300)
                .map(|i| slint::format!("card-{i}"))
                .collect::<Vec<_>>(),
        ));
    probe.set_items(model.clone().into());
    probe.set_total(300);
    probe.set_anchored(anchored);
    driver.advance_time(0);
    // Seek deep: the window head lands at row 200.
    probe.set_req_row(200);
    probe.set_req_nonce(1);
    driver.advance_time(0);
    (probe, model)
}

/// The push discipline's removal shape at `index`: a `set_row_data`
/// rebind cascade from the change point down plus one tail remove
/// (models.rs's `diff_rows`, the M-A mechanism fact).
fn probe_remove_at(model: &slint::VecModel<slint::SharedString>, index: usize, n: usize) {
    for i in index..n - 1 {
        let successor = slint::format!("card-{}", i + 1);
        model.set_row_data(i, successor);
    }
    model.remove(n - 1);
}

fn probe_witness_y(probe: &RowAnchoredProbe, label: &str) -> f32 {
    find_by_label_on(probe, label)
        .unwrap_or_else(|| panic!("witness {label} must be live"))
        .absolute_position()
        .y
}

/// The mode-off contract at the widget level (#592, the M-B control
/// made permanent): a head-model removal under a stable content
/// offset reflows the live rows up by exactly the removed row's
/// extent — the content-anchored law the default (mode-off) shape is
/// pinned on. With the mode ON and the exact extent supplied, the
/// same change is pixel-still: the compensation write survives the
/// runtime's own per-pass content-y rewrite and settles (two further
/// stable passes move the witness by zero).
#[test]
fn the_row_anchored_mode_compensates_the_above_viewport_removal() {
    run_probe(|driver| {
        const N: usize = 300;
        // Mode off: the content-anchored law.
        let (probe, model) = mount_anchor_probe(driver, false);
        let rest = probe_witness_y(&probe, "card-203");
        probe_remove_at(&model, 0, N);
        driver.advance_time(0);
        let shifted = probe_witness_y(&probe, "card-203") - rest;
        assert_eq!(
            shifted, -64.0,
            "mode off: the head removal reflows up by the extent"
        );

        // Mode on, exact extent: pixel-still, and it settles.
        let (probe, model) = mount_anchor_probe(driver, true);
        let rest = probe_witness_y(&probe, "card-203");
        probe.set_anchor_first_change(0);
        probe.set_anchor_row_delta(-1);
        probe.set_anchor_extent(64.0_f32);
        probe_remove_at(&model, 0, N);
        probe.set_anchor_nonce(1);
        driver.advance_time(0);
        assert_eq!(
            probe_witness_y(&probe, "card-203"),
            rest,
            "mode on with the exact extent: the witness is pixel-still"
        );
        driver.advance_time(0);
        driver.advance_time(0);
        assert_eq!(
            probe_witness_y(&probe, "card-203"),
            rest,
            "the compensation settles: no oscillation on further passes"
        );
    });
}

/// The extent sources: a supplied non-average extent is used verbatim
/// (the compensation is exactly `-delta × extent`); an unobserved
/// extent (0 px) falls back to the runtime average — exact here
/// because the probe's rows are uniform.
#[test]
fn the_compensation_uses_the_supplied_extent_and_falls_back_to_the_average() {
    run_probe(|driver| {
        const N: usize = 300;
        let (probe, model) = mount_anchor_probe(driver, true);
        let rest = probe_witness_y(&probe, "card-203");
        probe.set_anchor_first_change(0);
        probe.set_anchor_row_delta(-1);
        probe.set_anchor_extent(48.0_f32);
        probe_remove_at(&model, 0, N);
        probe.set_anchor_nonce(1);
        driver.advance_time(0);
        // Under-compensated by 64 - 48 = 16 px.
        assert_eq!(
            probe_witness_y(&probe, "card-203") - rest,
            -16.0,
            "the supplied extent drives the compensation verbatim"
        );

        let (probe, model) = mount_anchor_probe(driver, true);
        let rest = probe_witness_y(&probe, "card-203");
        probe.set_anchor_first_change(0);
        probe.set_anchor_row_delta(-1);
        // extent stays 0px: never observed live
        probe_remove_at(&model, 0, N);
        probe.set_anchor_nonce(1);
        driver.advance_time(0);
        assert_eq!(
            probe_witness_y(&probe, "card-203"),
            rest,
            "an unobserved extent falls back to the runtime average"
        );
    });
}

/// The discriminator (G-2's widget half): a change whose first
/// changed row is at or below the estimated window head never
/// compensates — the within-viewport close-up and the boundary band
/// keep the mode-off geometry (ambiguity falls back, never worse).
#[test]
fn within_window_and_boundary_changes_never_compensate() {
    run_probe(|driver| {
        const N: usize = 300;
        // A within-window removal (first change 201, one row into
        // the window): the rows below close up by the extent, no
        // compensation fights it.
        let (probe, model) = mount_anchor_probe(driver, true);
        let below = probe_witness_y(&probe, "card-203");
        probe.set_anchor_first_change(201);
        probe.set_anchor_row_delta(-1);
        probe.set_anchor_extent(64.0_f32);
        probe_remove_at(&model, 201, N);
        probe.set_anchor_nonce(1);
        driver.advance_time(0);
        assert_eq!(
            probe_witness_y(&probe, "card-203") - below,
            -64.0,
            "a within-window removal closes the rows below uncompensated"
        );

        // The boundary guard band: a change exactly at the estimated
        // window head (row 200) does not compensate.
        let (probe, model) = mount_anchor_probe(driver, true);
        let rest = probe_witness_y(&probe, "card-203");
        probe.set_anchor_first_change(200);
        probe.set_anchor_row_delta(-1);
        probe.set_anchor_extent(64.0_f32);
        probe_remove_at(&model, 200, N);
        probe.set_anchor_nonce(1);
        driver.advance_time(0);
        assert_eq!(
            probe_witness_y(&probe, "card-203") - rest,
            -64.0,
            "the one-average-row guard band at the window head never compensates"
        );
    });
}

// -- the board legs (stage-1 plan §3.2, M2) -------------------------------

#[path = "../../benches/support/mod.rs"]
#[allow(dead_code)] // each binary consumes its own subset of the bench fixture
mod bench_support;

use std::sync::Arc;

use arc_swap::ArcSwap;
use support::driver::JourneyDriver as _;
use support::health::detached_audio;
use support::health::detached_health;
use taskboard_domain::{AppState, StateCommand};
use taskboard_ui_slint::actions::ActionId;
use taskboard_ui_slint::{UiHandle, UiSettings, mount};

use bench_support::build_state;
use taskboard_ui_slint::View;
use taskboard_ui_slint::actions::ActionId as A;

fn dummy_receiver() -> tokio::sync::broadcast::Receiver<taskboard_domain::EngineSignal> {
    let (_tx, rx) = tokio::sync::broadcast::channel(4);
    rx
}

fn dummy_system_receiver() -> tokio::sync::broadcast::Receiver<taskboard_domain::SystemEvent> {
    let (_tx, rx) = tokio::sync::broadcast::channel(4);
    rx
}

/// Mounts the bench fixture through the public `mount()`, escapes to
/// the board (the goldens' idiom — the desktop default view is
/// Today), sizes the window, and instantiates the conditional trees
/// on the mock clock.
fn mount_board(
    driver: &mut SlintDriver,
    n: usize,
    width: u32,
    height: u32,
) -> (UiHandle, support::fake_engine::FakeEngine) {
    let state = Arc::new(ArcSwap::from_pointee(build_state(n)));
    let (commands, engine) = support::fake_engine::FakeEngine::channel(Arc::clone(&state));
    let (requests_tx, _requests_rx) = tokio::sync::mpsc::channel(16);
    let handle = mount(
        state,
        dummy_receiver(),
        dummy_system_receiver(),
        commands,
        requests_tx,
        UiSettings::default(),
        detached_health(),
        detached_audio(),
        None,
    )
    .expect("mount succeeds on the testing backend");
    handle.dispatch_action(ActionId::NavFocusBoard);
    driver.bind(&handle);
    driver.set_window_size(width, height);
    driver.advance_time(0);
    (handle, engine)
}

/// The bench fixture's card label (the address the board tests use).
fn bench_label(i: usize) -> String {
    format!("Task {i:05} bench fixture")
}

/// Engagement, board regular leg: a 1 000-task fixture in a
/// 1 000×900 window instantiates a viewport-scale window of cards per
/// column, not all 1 000. A failure detector on the eager garbage —
/// strictly better virtualisation still passes.
#[test]
fn the_board_regular_leg_virtualises() {
    support::driver::run(
        DriverOptions {
            headless_renderer: true,
        },
        |driver| {
            let (_handle, _engine) = mount_board(driver, 1000, 1000, 900);
            let instances = driver.find_all_by_id("BoardLayout::drag-zone");
            assert!(
                !instances.is_empty(),
                "the engaged board still renders its head cards"
            );
            assert!(
                instances.len() * 4 < 1000,
                "the board's task loops must render viewport-scale, got {} live \
                 cards of 1000 — the eager shape means a leg lost the ListView",
                instances.len()
            );
            assert!(
                driver.find_by_label(&bench_label(0)).is_some(),
                "the first card of column 0 renders"
            );
        },
    );
}

/// Engagement, board compact leg: the single switcher column
/// virtualises the same way (D-4b).
#[test]
fn the_board_compact_leg_virtualises() {
    support::driver::run(
        DriverOptions {
            headless_renderer: true,
        },
        |driver| {
            let (_handle, _engine) = mount_board(driver, 1000, 600, 900);
            let instances = driver.find_all_by_id("BoardLayout::compact-task");
            assert!(
                !instances.is_empty(),
                "the engaged compact column still renders its head cards"
            );
            assert!(
                instances.len() * 4 < 1000,
                "the compact column must render viewport-scale, got {} live \
                 cards of 1000 — the eager shape means the compact leg lost \
                 the ListView",
                instances.len()
            );
        },
    );
}

/// The deep-board render pin (#462): at the recorded i16 crash scale
/// — four columns × 650 rows = 2 600 tasks, the empirical bracket's
/// panic point where the eager board's column geometry overflowed the
/// software renderer's i16 pixel space — the virtualised board
/// rasterizes a frame. The capture itself is the property: the former
/// failure mode was a process abort inside the raster pass. The
/// ×4 instance ratio is a failure detector on the eager shape, never
/// a success ceiling, and the labelled head card rejects the
/// degenerate "engaged but renders nothing" breakage. Regular leg
/// only: the recorded backtrace is the regular leg's drop-zone
/// repeater, and the compact leg's engagement is pinned above.
#[test]
fn a_board_beyond_the_i16_pixel_ceiling_renders() {
    support::driver::run(
        DriverOptions {
            headless_renderer: true,
        },
        |driver| {
            let (_handle, _engine) = mount_board(driver, 2600, 1366, 768);
            let snapshot = driver.snapshot();
            assert_eq!(
                (snapshot.width, snapshot.height),
                (1366, 768),
                "renderer-presence contract: the headless software renderer \
                 must capture the deep board at the exact window size"
            );
            let instances = driver.find_all_by_id("BoardLayout::drag-zone");
            assert!(
                !instances.is_empty(),
                "the engaged board still renders its head cards"
            );
            assert!(
                instances.len() * 4 < 2600,
                "the board must stay viewport-scale at the crash scale, got \
                 {} live cards of 2600 — the eager shape re-arms the #462 \
                 i16 overflow",
                instances.len()
            );
            assert!(
                driver.find_by_label(&bench_label(0)).is_some(),
                "the first card of column 0 renders at the crash scale"
            );
        },
    );
}

/// Focus-into-view, board regular leg (D-5's acceptance semantics): a
/// keyboard jump to the last card of the reading order makes the far
/// off-viewport card live and fully visible. Guarded first: the card
/// is not even instantiated before the move, so the move provably
/// scrolled.
#[test]
fn a_keyboard_jump_to_the_last_card_makes_it_fully_visible() {
    support::driver::run(
        DriverOptions {
            headless_renderer: true,
        },
        |driver| {
            let (handle, _engine) = mount_board(driver, 1000, 1000, 900);
            let last = bench_label(999);
            assert!(
                driver.find_by_label(&last).is_none(),
                "the reading order's last card starts off-viewport"
            );

            handle.dispatch_action(ActionId::NavFirstItem);
            driver.advance_time(0);
            handle.dispatch_action(ActionId::NavLastItem);
            driver.advance_time(0);

            let card = driver
                .find_by_label(&last)
                .unwrap_or_else(|| panic!("the seek made the last card live"));
            let position = card.absolute_position();
            let size = card.size();
            assert!(
                position.y >= 0.0 && position.y + size.height <= 900.0,
                "the focused card is fully visible, got y={} h={}",
                position.y,
                size.height
            );
        },
    );
}

/// Adjacent keyboard steps do not scroll away (the seek's
/// estimated-range guard): from the top, one `FocusNext` moves focus to
/// the second card while the first card stays at its rest position.
#[test]
fn an_adjacent_step_leaves_the_view_resting() {
    support::driver::run(
        DriverOptions {
            headless_renderer: true,
        },
        |driver| {
            let (handle, _engine) = mount_board(driver, 1000, 1000, 900);
            handle.dispatch_action(ActionId::NavFirstItem);
            driver.advance_time(0);
            let first = driver
                .find_by_label(&bench_label(0))
                .expect("the head card renders");
            let rest = first.absolute_position();

            handle.dispatch_action(ActionId::NavFocusDown);
            driver.advance_time(0);

            let first = driver
                .find_by_label(&bench_label(0))
                .expect("the head card stays live");
            assert_eq!(
                rest.y,
                first.absolute_position().y,
                "an adjacent step must not re-anchor the viewport"
            );
        },
    );
}

/// The drag seams keep global model indices through the virtualised
/// viewport: arming on a head card of column 0 and dropping on
/// column 1 dispatches the exact `MoveTasksToGap` the id tables
/// predict (`board_task(0, 0)`), at deep N where the columns are
/// virtualised.
#[test]
fn a_pointer_drag_across_virtualised_columns_moves_the_tabled_task() {
    support::driver::run(
        DriverOptions {
            headless_renderer: true,
        },
        |driver| {
            let (_handle, mut engine) = mount_board(driver, 1000, 1000, 900);
            let card = driver
                .find_by_label(&bench_label(0))
                .expect("the head card of column 0 renders");
            let (cx, cy) = support::driver::centre(&card);
            let header = driver
                .find_all_by_label("Stack 1")
                .into_iter()
                .find(support::driver::Element::is_accessible_button)
                .unwrap_or_else(|| panic!("the Stack 1 header is present"));
            let pos = header.absolute_position();
            let size = header.size();
            let (hx, hy) = (pos.x + size.width / 2.0, pos.y + size.height / 2.0);

            driver.press_at(cx, cy);
            driver.drag_move_to(hx, hy);
            driver.drag_move_to(hx, hy);
            driver.advance_time(0);
            driver.release_at(hx, hy);
            driver.advance_time(0);

            let moved: Vec<_> = engine
                .drain()
                .iter()
                .flat_map(|command| match command {
                    StateCommand::MoveTasksToGap { tasks, stack, .. } => {
                        tasks.iter().map(|id| (*id, *stack)).collect::<Vec<_>>()
                    }
                    _ => Vec::new(),
                })
                .collect();
            let state = build_state(1000);
            let mut stack_ids: Vec<_> = state.stacks.values().collect();
            stack_ids.sort_by_key(|stack| stack.order);
            let head = tables_state_head(&state);
            assert_eq!(
                moved,
                vec![(head, stack_ids[1].id)],
                "the drop moves the armed card (board_task(0, 0)) to column 1"
            );
        },
    );
}

/// The fixture's head card of column 0 (canonical order): the id the
/// drag prediction names. (A pure re-derivation, not a test
/// double — the same canonical sort the tables are built from.)
fn tables_state_head(state: &AppState) -> taskboard_domain::TaskId {
    let mut column0: Vec<_> = state
        .tasks
        .values()
        .filter(|task| {
            state
                .stacks
                .get(&task.stack)
                .is_some_and(|stack| stack.order == 0)
        })
        .collect();
    column0.sort_by_key(|task| (task.order, task.id));
    column0[0].id
}

// -- the today sections and stack detail (stage-1 plan §3.3, M3) ----------

/// Engagement, Today sections: a deep overdue fixture renders a
/// viewport-scale window of rows, not all of them.
#[test]
fn the_today_sections_virtualise() {
    support::driver::run(
        DriverOptions {
            headless_renderer: true,
        },
        |driver| {
            // The bench fixture's due dates are in the past: ~N/3 rows
            // land in the Overdue section.
            let state = Arc::new(ArcSwap::from_pointee(build_state(600)));
            let (commands, _engine) = support::fake_engine::FakeEngine::channel(Arc::clone(&state));
            let (requests_tx, _requests_rx) = tokio::sync::mpsc::channel(16);
            let handle = mount(
                state,
                dummy_receiver(),
                dummy_system_receiver(),
                commands,
                requests_tx,
                UiSettings::default(),
                detached_health(),
                detached_audio(),
                None,
            )
            .expect("mount succeeds on the testing backend");
            driver.bind(&handle);
            driver.set_window_size(1000, 900);
            driver.advance_time(0);

            let rows = driver.find_all_by_id("TodaySectionBlock::today-row");
            assert!(
                !rows.is_empty(),
                "the engaged Today view still renders its head rows"
            );
            assert!(
                rows.len() * 4 < 600,
                "the Today sections must render viewport-scale, got {} live \
                 rows of 600 — the eager shape means a section lost the \
                 ListView",
                rows.len()
            );
        },
    );
}

/// Engagement, stack detail: the stack's task list virtualises.
#[test]
fn the_stack_detail_list_virtualises() {
    support::driver::run(
        DriverOptions {
            headless_renderer: true,
        },
        |driver| {
            let (handle, _engine) = mount_board(driver, 1000, 1000, 900);
            // One view step from the board lands on the stack-detail
            // surface (the view cycle Today → Board → StackDetail →
            // TaskDetail).
            handle.dispatch_action(ActionId::NavNextView);
            driver.advance_time(0);

            // The stack delegates' element ids are not addressable on
            // the pinned slint (the id query returns them empty — the
            // board's and the today view's are fine), so the
            // engagement observable here is the labelled-card count:
            // half of the selected stack's 250 cards probed (i ≡ 0
            // mod 4, first 500 canonical positions). An eager list
            // has every probed head live and fails the ratio; an
            // engaged viewport keeps only its window.
            let mut live_heads = 0;
            let mut probed = 0;
            for i in (0..500).step_by(4) {
                probed += 1;
                if driver.find_by_label(&bench_label(i)).is_some() {
                    live_heads += 1;
                }
            }
            assert!(
                live_heads > 0,
                "the engaged stack list still renders its head cards"
            );
            assert!(
                live_heads * 4 < probed,
                "the stack list must render viewport-scale, got {live_heads} \
                 live head cards of the {probed} probed — the eager shape \
                 means the stack view lost the ListView",
            );

            // The focus-into-view seam reaches the stack surface too.
            // The regular stack view's keyboard walk roams the whole
            // reading order, so no stroke addresses a deep row of the
            // subject stack deterministically; the test writes the
            // hint global in the exact shape the adapter writes for a
            // focused subject-stack row (target-a = −1 — the stack
            // surface's shape per focus-scroll.slint; the adapter-side
            // resolution is `IdTables::stack_position`, unit-tested in
            // models.rs, and the board journeys exercise the full
            // adapter path end-to-end).
            assert!(
                driver.find_by_label(&bench_label(996)).is_none(),
                "the stack's last card starts off-viewport"
            );
            let hint = handle
                .window()
                .global::<taskboard_ui_slint::FocusScrollHint>();
            hint.set_target_a(-1);
            hint.set_target_b(249);
            hint.set_nonce(hint.get_nonce() + 1);
            driver.advance_time(0);

            let last = driver
                .find_by_label(&bench_label(996))
                .unwrap_or_else(|| panic!("the seek made the stack's last card live"));
            let position = last.absolute_position();
            let size = last.size();
            assert!(
                position.y >= 0.0 && position.y + size.height <= 900.0,
                "the focused stack card is fully visible, got y={} h={}",
                position.y,
                size.height
            );
        },
    );
}

/// A Done-section insertion must not disturb the Today viewport
/// (#461, landed with #511). Flipping the fixture's task 0 `done`
/// inserts it into the Done-today section — a separate, lower
/// `ListView` — and the pin asserts an in-window Overdue row rests.
/// Scope note (chunk 4.1 review): task 0 is fixture-`done` by the
/// every-10th pattern (`order % 10 == 0`), so this flip is **not** an
/// Overdue removal — the catalogue's real case-1 pin is
/// `a_true_removal_above_the_today_viewport_reflows_by_the_removed_extent`
/// (the slint 1.18.1 repeater is content-anchored, so an above-viewport
/// removal reflows the live rows by the removed extent). This pin's
/// surviving property is the cross-section one: a Done-section
/// insertion must neither move nor scroll the Overdue viewport.
#[test]
fn a_removal_above_the_today_viewport_leaves_the_rows_resting() {
    support::driver::run(
        DriverOptions {
            headless_renderer: true,
        },
        |driver| {
            let state = Arc::new(ArcSwap::from_pointee(build_state(600)));
            let (commands, _engine) = support::fake_engine::FakeEngine::channel(Arc::clone(&state));
            let (requests_tx, _requests_rx) = tokio::sync::mpsc::channel(16);
            let handle = mount(
                Arc::clone(&state),
                dummy_receiver(),
                dummy_system_receiver(),
                commands,
                requests_tx,
                UiSettings::default(),
                detached_health(),
                detached_audio(),
                None,
            )
            .expect("mount succeeds on the testing backend");
            driver.bind(&handle);
            driver.set_window_size(1000, 900);
            driver.advance_time(0);

            // Drive the walk deep: each stroke lands on the next row
            // of the today domain; past the viewport the seek
            // top-anchors, so the viewport ends far from row 0. (The
            // walk's 30 strokes end at overdue position 29 — order 99;
            // the position arithmetic is derived on the within-viewport
            // pin below. bench_label(87) is overdue position 26, live
            // mid-window — the pin's resting witness row.)
            for _ in 0..30 {
                handle.dispatch_action(ActionId::NavFocusDown);
                driver.advance_time(0);
            }

            let focused = driver
                .find_by_label(&bench_label(87))
                .unwrap_or_else(|| panic!("the witness card is live"));
            let rest = focused.absolute_position();

            // Flip the fixture's first task's `done`: order 0 is
            // fixture-built `done` by the every-10th pattern
            // (`rem_euclid(10) == 0`), so it was never an Overdue row;
            // re-stamping it inside today's window inserts it into the
            // Done-today section and leaves Overdue untouched.
            let mut next = (**state.load()).clone();
            let first = next
                .tasks
                .values()
                .find(|task| task.title == bench_label(0))
                .expect("the fixture's first task")
                .id;
            next.tasks.get_mut(&first).expect("task").done = Some(chrono::Utc::now());
            state.store(Arc::new(next));
            handle.refresh();
            driver.advance_time(0);

            let focused = driver
                .find_by_label(&bench_label(87))
                .unwrap_or_else(|| panic!("the witness card stays live across the flip"));
            let after = focused.absolute_position();
            assert_eq!(
                rest.y, after.y,
                "a Done-section insertion must not move the Overdue viewport's rows"
            );
        },
    );
}

/// Mounts the bench fixture on the desktop default view (Today) — the
/// anchor catalogue's shared fixture and mount (#461 stage-1 plan D-2:
/// `build_state(600)`, 1000×900 window, ~200 overdue rows).
fn mount_today(
    driver: &mut SlintDriver,
    n: usize,
) -> (
    UiHandle,
    support::fake_engine::FakeEngine,
    Arc<ArcSwap<taskboard_domain::AppState>>,
) {
    let state = Arc::new(ArcSwap::from_pointee(build_state(n)));
    let (commands, engine) = support::fake_engine::FakeEngine::channel(Arc::clone(&state));
    let (requests_tx, _requests_rx) = tokio::sync::mpsc::channel(16);
    let handle = mount(
        Arc::clone(&state),
        dummy_receiver(),
        dummy_system_receiver(),
        commands,
        requests_tx,
        UiSettings::default(),
        detached_health(),
        detached_audio(),
        None,
    )
    .expect("mount succeeds on the testing backend");
    driver.bind(&handle);
    driver.set_window_size(1000, 900);
    driver.advance_time(0);
    (handle, engine, state)
}

/// Anchor-on-insertion (#461 stage-1 plan D-2 case 2; extended by
/// #592's row-anchored mode): with the Today overdue viewport driven
/// deep by the keyboard walk, inserting a new head row into the
/// section (a synthetic task older than every fixture stamp — the
/// shape a capture landing at the Overdue head takes) must not scroll
/// the page (the section header rests) and must not reflow the live
/// rows by the full inserted extent. The mode compensates by the
/// runtime-average extent (the inserted row is new — never live, so
/// no observed extent exists; the C-2 sanctioned fallback), which
/// leaves a small residual: the witness shift is strictly smaller
/// than one ordinary row extent, uniformly across the window (the
/// mode-off shape shifted by the full inserted extent, ~1.3 row
/// extents — the stage-2 measurement's insert-head campaign case).
#[test]
fn an_insertion_above_the_today_viewport_reflows_less_than_one_extent() {
    support::driver::run(
        DriverOptions {
            headless_renderer: true,
        },
        |driver| {
            let (handle, _engine, state) = mount_today(driver, 600);

            // One ordinary row extent, measured while the section
            // head is on-screen (the residual's comparison scale).
            let head = driver
                .find_by_label(&bench_label(3))
                .unwrap_or_else(|| panic!("the Overdue head renders pre-walk"));
            let successor = driver
                .find_by_label(&bench_label(6))
                .unwrap_or_else(|| panic!("the Overdue head's successor renders pre-walk"));
            let extent = successor.absolute_position().y - head.absolute_position().y;

            // Drive the walk deep (the landed removal pin's setup):
            // 30 strokes enter at overdue row 0 and end at overdue
            // position 29 (order 99 — the arithmetic is derived on the
            // within-viewport pin below), so the window has left the
            // section head behind. bench_label(87) (position 26) is a
            // live mid-window anchor row.
            for _ in 0..30 {
                handle.dispatch_action(ActionId::NavFocusDown);
                driver.advance_time(0);
            }

            let focused = driver
                .find_by_label(&bench_label(87))
                .unwrap_or_else(|| panic!("the anchor card is live"));
            let rest = focused.absolute_position();
            let successor = driver
                .find_by_label(&bench_label(93))
                .unwrap_or_else(|| panic!("the successor row is live"));
            let successor_rest = successor.absolute_position().y;
            let header = driver
                .find_by_label("Overdue")
                .unwrap_or_else(|| panic!("the Overdue section header renders"));
            let header_rest = header.absolute_position();

            // Insert a synthetic strictly-older task: clone overdue
            // row 0's shape (live, open, duedate in the past, no
            // scheduled — fixture order 3 satisfies 3 % 4 != 1) with a
            // fresh id, order -1, and a duedate one second older. It
            // lands at Overdue index 0 by the `(order, id)` order —
            // above the viewport. Direct state mutation + `refresh()`
            // is the deterministic lever: no desktop verb inserts
            // above a scrolled viewport.
            let mut next = (**state.load()).clone();
            let head = next
                .tasks
                .values()
                .find(|task| task.title == bench_label(3))
                .expect("the fixture's oldest open overdue task")
                .clone();
            let mut insert = head.clone();
            insert.id = taskboard_domain::TaskId::from_uuid(uuid::Uuid::now_v7());
            insert.title = "Task probe insertion head".into();
            insert.order = -1;
            insert.duedate = head.duedate.map(|d| d - chrono::TimeDelta::seconds(1));
            insert.clocks = head.clocks;
            next.tasks.insert(insert.id, insert);
            state.store(Arc::new(next));
            handle.refresh();
            driver.advance_time(0);

            let focused = driver
                .find_by_label(&bench_label(87))
                .unwrap_or_else(|| panic!("the focused card stays live across the insertion"));
            let shifted = focused.absolute_position().y - rest.y;
            assert!(
                shifted.abs() < extent,
                "the compensated insertion reflows the live rows by less than one \
                 ordinary row extent (the average-estimator residual), got shift {shifted} \
                 against extent {extent}"
            );
            // The reflow is uniform: the anchor row and its
            // successor shift by the same extent (the section's list
            // moves as one under the fixed content offset).
            let successor = driver
                .find_by_label(&bench_label(93))
                .unwrap_or_else(|| panic!("the successor row stays live"));
            assert_eq!(
                focused.absolute_position().y - rest.y,
                successor.absolute_position().y - successor_rest,
                "the reflow shifts every live row by the same extent"
            );
            let header = driver
                .find_by_label("Overdue")
                .unwrap_or_else(|| panic!("the Overdue section header stays"));
            assert_eq!(
                header_rest.y,
                header.absolute_position().y,
                "the insertion must not scroll the page"
            );
        },
    );
}

/// Anchor-on-removal above the viewport (#461 stage-1 plan D-2 case
/// 1; extended to pixel-still by #592's row-anchored mode): the
/// catalogue's case 1 with a task that really sits in the Overdue
/// section. The landed
/// `a_removal_above_the_today_viewport_leaves_the_rows_resting` pin
/// flips the fixture's task 0, whose order (0) makes it `done` by the
/// fixture's every-10th pattern — it was never an Overdue row, so its
/// flip inserts into Done-today (a separate, lower `ListView`) and
/// pins nothing about this case. This pin flips the true Overdue head
/// (order 3): under the mode the compensation carries the removed
/// row's **observed** extent (it rendered on-screen at mount, so the
/// C-2 height cache is exact), and the live rows are **pixel-still**
/// — the witness rests at exactly its pre-change y (the mode-off
/// shape reflowed up by the removed extent; the stage-2 measurement's
/// remove-head campaign case). The page never scrolls (the header
/// rests).
#[test]
fn a_true_removal_above_the_today_viewport_is_pixel_still() {
    support::driver::run(
        DriverOptions {
            headless_renderer: true,
        },
        |driver| {
            let (handle, _engine, state) = mount_today(driver, 600);

            // Drive the walk deep: the window ends far from the
            // section head, so the removal is entirely above the
            // viewport.
            for _ in 0..30 {
                handle.dispatch_action(ActionId::NavFocusDown);
                driver.advance_time(0);
            }

            let focused = driver
                .find_by_label(&bench_label(87))
                .unwrap_or_else(|| panic!("the anchor card is live"));
            let rest = focused.absolute_position();
            let header = driver
                .find_by_label("Overdue")
                .unwrap_or_else(|| panic!("the Overdue section header renders"));
            let header_rest = header.absolute_position();

            // Flip the Overdue head's `done` to a fixed stamp outside
            // today's window (the bench's pure-removal lever): a
            // removal above the viewport, with no Done-section
            // insertion to confound the geometry.
            let mut next = (**state.load()).clone();
            let first = next
                .tasks
                .values()
                .find(|task| task.title == bench_label(3))
                .expect("the fixture's oldest open overdue task")
                .id;
            next.tasks.get_mut(&first).expect("task").done =
                Some(chrono::DateTime::from_timestamp(1_704_067_200, 0).expect("fixture stamp"));
            state.store(Arc::new(next));
            handle.refresh();
            driver.advance_time(0);

            let focused = driver
                .find_by_label(&bench_label(87))
                .unwrap_or_else(|| panic!("the focused card stays live across the removal"));
            let shifted = rest.y - focused.absolute_position().y;
            assert_eq!(
                shifted, 0.0,
                "the compensated removal above the viewport leaves the witness pixel-still \
                 (the removed row's observed extent is exact — it rendered at mount)"
            );
            let header = driver
                .find_by_label("Overdue")
                .unwrap_or_else(|| panic!("the Overdue section header stays"));
            assert_eq!(
                header_rest.y,
                header.absolute_position().y,
                "the removal must not scroll the page"
            );
        },
    );
}

/// Anchor-on-removal of a live in-window row (#461 stage-1 plan D-2
/// case 3): with the Today overdue viewport driven deep by the
/// keyboard walk, flipping a **live** row's `done` removes it from the
/// section in place — the rows **below** it close up by exactly the
/// removed row's extent (its successor takes its old position), the
/// rows above it rest, and the page does not scroll (the header
/// rests). This is the click-flip geometry: the list closes up under
/// the cursor. The done stamp is a fixed fixture-epoch value outside
/// today's window — the bench's pure-removal lever, with no
/// Done-section insertion to confound the geometry — and focus
/// follow-through is deliberately not asserted here (the walk journey
/// and the state-side focus pins own that behavior; this pin is the
/// geometry contract).
#[test]
fn a_removal_within_the_today_viewport_closes_the_rows_below_without_scrolling() {
    support::driver::run(
        DriverOptions {
            headless_renderer: true,
        },
        |driver| {
            let (handle, _engine, state) = mount_today(driver, 600);

            // Drive the walk deep (the landed removal pin's setup):
            // 30 strokes enter at overdue row 0. Overdue rows are the
            // fixture's multiples of 3 (duedate set) minus its
            // multiples of 10 (`has_done`), so overdue position p is
            // order 3·m with m − ⌊m/10⌋ = p + 1: the walk's end,
            // position 29, is order 99, and order 87 is position 26 —
            // mid-window, pinned because both a row above it
            // (order 75) and its successor (order 93; order 90 is
            // fixture-done, not a row) are live, so the close-up is
            // measurable on both sides.
            for _ in 0..30 {
                handle.dispatch_action(ActionId::NavFocusDown);
                driver.advance_time(0);
            }

            let focused = driver
                .find_by_label(&bench_label(87))
                .unwrap_or_else(|| panic!("the anchor card is live"));
            let rest = focused.absolute_position();
            let above = driver
                .find_by_label(&bench_label(75))
                .unwrap_or_else(|| panic!("a row above the removed one is live"));
            let above_rest = above.absolute_position();
            let header = driver
                .find_by_label("Overdue")
                .unwrap_or_else(|| panic!("the Overdue section header renders"));
            let header_rest = header.absolute_position();

            // Flip the pinned row's `done` to a fixed stamp
            // outside today's window: a removal within the viewport.
            let mut next = (**state.load()).clone();
            let pinned = next
                .tasks
                .values()
                .find(|task| task.title == bench_label(87))
                .expect("the pinned task")
                .id;
            next.tasks.get_mut(&pinned).expect("task").done =
                Some(chrono::DateTime::from_timestamp(1_704_067_200, 0).expect("fixture stamp"));
            state.store(Arc::new(next));
            handle.refresh();
            driver.advance_time(0);

            let successor = driver
                .find_by_label(&bench_label(93))
                .unwrap_or_else(|| panic!("the successor row closes up"));
            assert_eq!(
                rest.y,
                successor.absolute_position().y,
                "the successor row takes exactly the removed row's old position"
            );
            let above = driver
                .find_by_label(&bench_label(75))
                .unwrap_or_else(|| panic!("the row above the removed one stays live"));
            assert_eq!(
                above_rest.y,
                above.absolute_position().y,
                "the rows above the removed row do not move"
            );
            let header = driver
                .find_by_label("Overdue")
                .unwrap_or_else(|| panic!("the Overdue section header stays"));
            assert_eq!(
                header_rest.y,
                header.absolute_position().y,
                "the removal must not scroll the page"
            );
            assert!(
                driver.find_by_label(&bench_label(87)).is_none(),
                "the removed row is gone from the section"
            );
        },
    );
}

/// Compact stack-switch remount (r2 D8): switching stacks by keyboard
/// re-mounts the single column's viewport cleanly — the new stack's
/// head card renders at the rest position, the old stack's cards are
/// gone.
#[test]
fn a_compact_stack_switch_remounts_the_viewport_cleanly() {
    support::driver::run(
        DriverOptions {
            headless_renderer: true,
        },
        |driver| {
            let (handle, _engine) = mount_board(driver, 1000, 600, 900);
            let old_head = bench_label(0);
            // Retreating from the top hands focus back to the switcher
            // (r2 D8) and the second stroke moves to the previous
            // stack — the last one — landing on its first task.
            let new_head = bench_label(3);
            assert!(
                driver.find_by_label(&old_head).is_some(),
                "the selected stack's head card renders"
            );

            handle.dispatch_action(ActionId::NavFocusUp);
            driver.advance_time(0);
            handle.dispatch_action(ActionId::NavFocusUp);
            driver.advance_time(0);

            let card = driver
                .find_by_label(&new_head)
                .expect("the new stack's head card renders after the switch");
            let position = card.absolute_position();
            assert!(
                position.y > 0.0 && position.y < 900.0,
                "the new stack's head card renders at its rest position"
            );
            assert!(
                driver.find_by_label(&old_head).is_none(),
                "the old stack's cards are gone from the viewport"
            );
        },
    );
}

// -- the today section-geometry pins (round-6 A1 D-1; #1310/#1304) --------
//
// The section viewport's height used to be *assigned* by `changed`
// handlers (an escape from the compiler's conservative
// height → content-height edge), which misses the value present at
// delegate instantiation and can pin a stale height forever. These
// pins hold the declarative contract: content-derived from the first
// frame, growing with content up to the window cap, never overlapping
// the neighbour section, and with the virtualizer's live-row window
// equal to the painted viewport. Structural facts only (extents and
// containment), never pixel-text — the round law.

use taskboard_domain::entities::{BoardAuthors, StackAuthors, TaskAuthors};

const GEO_WINDOW_W: u32 = 1000;
const GEO_WINDOW_H: u32 = 900;

fn geo_epoch() -> chrono::DateTime<chrono::Utc> {
    chrono::DateTime::<chrono::Utc>::UNIX_EPOCH
}

fn geo_board(id: taskboard_domain::BoardId) -> taskboard_domain::Board {
    taskboard_domain::Board {
        id,
        remote: None,
        title: "geo board".to_owned(),
        color: taskboard_domain::Color::new(""),
        archived: false,
        deleted: false,
        clocks: taskboard_domain::BoardClocks {
            title: geo_epoch(),
            color: geo_epoch(),
            archived: geo_epoch(),
            deleted: geo_epoch(),
        },
        authors: BoardAuthors::default(),
        remote_seen: None,
    }
}

fn geo_stack(
    id: taskboard_domain::StackId,
    board: taskboard_domain::BoardId,
) -> taskboard_domain::Stack {
    taskboard_domain::Stack {
        id,
        remote: None,
        board,
        title: "geo stack".to_owned(),
        order: 0,
        archived: false,
        deleted: false,
        clocks: taskboard_domain::StackClocks {
            title: geo_epoch(),
            order: geo_epoch(),
            deleted: geo_epoch(),
        },
        authors: StackAuthors::default(),
        remote_seen: None,
    }
}

fn geo_task(
    id: taskboard_domain::TaskId,
    stack: taskboard_domain::StackId,
    order: i64,
    title: &str,
) -> taskboard_domain::Task {
    taskboard_domain::Task {
        id,
        remote: None,
        title: title.to_owned(),
        description: String::new(),
        duedate: None,
        scheduled: None,
        done: None,
        stack,
        order,
        label_memberships: std::collections::BTreeMap::new(),
        effort: None,
        importance: None,
        urgency: None,
        recur: None,
        kind: taskboard_domain::entities::TaskKind::Standard,
        archived: false,
        deleted: false,
        clocks: taskboard_domain::TaskClocks {
            title: geo_epoch(),
            description: geo_epoch(),
            duedate: geo_epoch(),
            scheduled: geo_epoch(),
            done: geo_epoch(),
            position: geo_epoch(),
            effort: geo_epoch(),
            importance: geo_epoch(),
            urgency: geo_epoch(),
            recur: geo_epoch(),
            kind: geo_epoch(),
            archived: geo_epoch(),
            deleted: geo_epoch(),
        },
        authors: TaskAuthors::default(),
        remote_seen: None,
        remote_baseline: None,
    }
}

fn geo_habit(
    id: taskboard_domain::HabitId,
    board: taskboard_domain::BoardId,
    order: i64,
) -> taskboard_domain::Habit {
    taskboard_domain::Habit {
        id,
        board,
        title: format!("geo-habit-{order}"),
        description: String::new(),
        target: taskboard_domain::HabitTarget::PerDay(
            taskboard_domain::NonZeroCount::new(1).unwrap(),
        ),
        order,
        anchor_time: None,
        anchor_day: None,
        scheduled_days: None,
        reminder: None,
        clocks: taskboard_domain::HabitClocks::all(geo_epoch()),
        continued_from: None,
        deleted: false,
        by: None,
        paused_until: None,
        pause_span: None,
    }
}

/// A Today fixture with exact section volumes: `overdue` tasks in the
/// Overdue section (due inside the past hour) and `scheduled` tasks in
/// Scheduled (scheduled inside today's window, the harness calendar's
/// UTC offset making the window wall-clock-proof), plus `habits` live
/// habits on the board. One board, one stack — the geometry pins'
/// row-source variable is the section volumes only.
#[allow(clippy::too_many_arguments)]
fn today_geometry_state(
    now: chrono::DateTime<chrono::Utc>,
    overdue: usize,
    scheduled: usize,
    habits: usize,
) -> taskboard_domain::AppState {
    let mut state = taskboard_domain::AppState::default();
    let board = taskboard_domain::BoardId::from_uuid(uuid::Uuid::now_v7());
    let stack = taskboard_domain::StackId::from_uuid(uuid::Uuid::now_v7());
    state.boards.insert(board, geo_board(board));
    state.stacks.insert(stack, geo_stack(stack, board));
    let calendar = crate::support::fixture::harness_calendar();
    let window = taskboard_domain::days::day_window(now, calendar.day_start_time, calendar.offset);
    let (window_start, window_end) = window;
    for i in 0..overdue {
        let id = taskboard_domain::TaskId::from_uuid(uuid::Uuid::now_v7());
        let mut task = geo_task(
            id,
            stack,
            i64::try_from(i).unwrap_or(i64::MAX),
            &format!("geo-overdue-{i}"),
        );
        task.duedate = Some(now - chrono::TimeDelta::hours(1));
        state.tasks.insert(id, task);
    }
    for i in 0..scheduled {
        let id = taskboard_domain::TaskId::from_uuid(uuid::Uuid::now_v7());
        let mut task = geo_task(
            id,
            stack,
            i64::try_from(i).unwrap_or(i64::MAX),
            &format!("geo-sched-{i}"),
        );
        // Half an hour into the window: inside [start, end) for every
        // window the calendar derives from `now` (a day window is far
        // longer than the offset from `now` to its start).
        let slot = window_start
            + (chrono::TimeDelta::hours(6)
                + chrono::TimeDelta::minutes(i64::try_from(i).unwrap_or(i64::MAX) % 30));
        debug_assert!(slot >= window_start && slot < window_end);
        let _ = window_end;
        task.scheduled = Some(slot);
        state.tasks.insert(id, task);
    }
    for i in 0..habits {
        let id = taskboard_domain::HabitId::from_uuid(uuid::Uuid::now_v7());
        state.habits.habits.insert(
            id,
            geo_habit(id, board, i64::try_from(i).unwrap_or(i64::MAX)),
        );
    }
    taskboard_domain::derive_sync_states(
        &state.boards,
        &state.stacks,
        &state.tasks,
        &state.labels,
        &[],
        &mut state.sync,
    );
    state
}

/// The row-extent tests' shared staging (#2120's face, #2112's pin):
/// the base geometry state plus the due-today row (due at the
/// midpoint between the captured now and the wall — inside the
/// `>= now ∧ < end` classification band, robust to the pass's own
/// clock read) and the born-done row (completed inside today's
/// window, never mounted before — the cache-miss class). The caller
/// derives `derive_sync_states` after any further edits (#2112's pin
/// shapes the overdue row first) and mounts via `mount_geo`.
fn geo_state_with_born_done_row(now: chrono::DateTime<chrono::Utc>) -> taskboard_domain::AppState {
    let mut state = today_geometry_state(now, 1, 1, 0);
    let stack = *state.stacks.keys().next().expect("the fixture stack");
    let calendar = crate::support::fixture::harness_calendar();
    let window = taskboard_domain::days::day_window(now, calendar.day_start_time, calendar.offset);
    let id = taskboard_domain::TaskId::from_uuid(uuid::Uuid::now_v7());
    let mut due = geo_task(id, stack, 200, "geo-due-0");
    due.duedate = Some(now + (window.1 - now) / 2);
    state.tasks.insert(id, due);
    let id = taskboard_domain::TaskId::from_uuid(uuid::Uuid::now_v7());
    let mut done = geo_task(id, stack, 300, "geo-done-0");
    done.done = Some(window.0 + chrono::TimeDelta::hours(1));
    state.tasks.insert(id, done);
    state
}

/// Mounts a geometry fixture on the desktop default view (Today), the
/// `mount_today` idiom with the caller's exact state.
fn mount_geo(
    driver: &mut SlintDriver,
    state: taskboard_domain::AppState,
) -> (
    UiHandle,
    support::fake_engine::FakeEngine,
    Arc<ArcSwap<taskboard_domain::AppState>>,
) {
    let state = Arc::new(ArcSwap::from_pointee(state));
    let (commands, engine) = support::fake_engine::FakeEngine::channel(Arc::clone(&state));
    let (requests_tx, _requests_rx) = tokio::sync::mpsc::channel(16);
    let handle = mount(
        Arc::clone(&state),
        dummy_receiver(),
        dummy_system_receiver(),
        commands,
        requests_tx,
        UiSettings::default(),
        detached_health(),
        detached_audio(),
        None,
    )
    .expect("mount succeeds on the testing backend");
    driver.bind(&handle);
    driver.set_window_size(GEO_WINDOW_W, GEO_WINDOW_H);
    driver.advance_time(0);
    (handle, engine, state)
}

/// The section viewports' extents `(y, height)`, top-sorted, empty
/// sections (collapsed or zero-height) excluded — the rendered
/// sections only.
/// The section viewports' realized extents, read through the
/// `TodayClipFacts` root seam (the #1023 law: element-query geometry
/// on freshly materialized repeater subtrees is unreliable, so the
/// mount pushes its realized geometry out and the tests read that).
fn geo_clip_facts(handle: &UiHandle) -> [f32; 4] {
    let facts = handle
        .window()
        .global::<taskboard_ui_slint::TodayClipFacts>();
    [
        facts.get_h0(),
        facts.get_h1(),
        facts.get_h2(),
        facts.get_h3(),
    ]
}

/// The pushed sections' (count, measured extent) — the extent rides
/// the `TodayClipFacts` global's per-section input property (the
/// adapter's push pass writes it; see the global's comment).
fn geo_section_model(handle: &UiHandle) -> [(i32, f32); 4] {
    let model = handle.window().get_today_model();
    let facts = handle
        .window()
        .global::<taskboard_ui_slint::TodayClipFacts>();
    let extent = |i: usize| match i {
        0 => facts.get_e0(),
        1 => facts.get_e1(),
        2 => facts.get_e2(),
        _ => facts.get_e3(),
    };
    let mut out = [(0, 0.0_f32); 4];
    for (i, slot) in out.iter_mut().enumerate().take(model.sections.row_count()) {
        let sec = model.sections.row_data(i).unwrap();
        *slot = (sec.count, extent(i));
    }
    out
}

/// The section viewport cap: window height minus the page's side
/// padding (2 × `Theme.space-3`, scale-aware — the slint page-cap
/// expression's Rust mirror for the oracle).
fn geo_page_cap(handle: &UiHandle) -> f32 {
    let viewport = handle
        .window()
        .global::<taskboard_ui_slint::TodayViewport>()
        .get_height();
    let scale = handle
        .window()
        .global::<taskboard_ui_slint::Theme>()
        .get_base_scale();
    (viewport - 24.0 * scale).max(0.0)
}

/// The settled contract shared by the geometry probes: every
/// populated section's realized viewport height equals its
/// content-derived min (model extent, window cap). Returns the
/// settled facts, or None on timeout (the caller asserts).
fn geo_settled(handle: &UiHandle, driver: &mut SlintDriver) -> Option<[f32; 4]> {
    // Quiescence, not just the settled predicate: a row batch's
    // reports can be in flight when the predicate first holds (each
    // report -> refresh -> push cycle grows the extent further), so
    // the loop ends only after the facts tuple is unchanged across
    // six consecutive passes (under a loaded workspace run two and
    // four proved too tight).
    let mut previous = geo_clip_facts(handle);
    let mut stable = 0;
    let mut settled = false;
    // The budget covers the report -> refresh -> push chain of a
    // 20-row section under a loaded workspace run (each report's
    // synchronous extent write re-derives on the same pass; the newly
    // revealed rows report on the pass after).
    for _ in 0..128 {
        driver.advance_time(0);
        let facts = geo_clip_facts(handle);
        // Exact comparison is the point: the facts change only when a
        // report or a push lands (the quiescence contract).
        #[allow(clippy::float_cmp)]
        let unchanged = facts == previous;
        let cap = geo_page_cap(handle);
        let model = geo_section_model(handle);
        settled = (0..4).all(|i| {
            let (count, extent) = model[i];
            let expected = extent.min(cap);
            count == 0 || (facts[i] - expected).abs() <= 0.5
        });
        previous = facts;
        if unchanged {
            stable += 1;
        } else {
            stable = 0;
        }
        if settled && stable >= 6 {
            break;
        }
    }
    if settled {
        Some(geo_clip_facts(handle))
    } else {
        eprintln!(
            "DBG settle-fail facts={:?} model={:?} cap={}",
            geo_clip_facts(handle),
            geo_section_model(handle),
            geo_page_cap(handle)
        );
        None
    }
}

/// G1 `sections_never_overlap_at_any_content_volume`: at one, five,
/// and twenty rows per section, both populated sections' viewports
/// settle to the content-derived min — never a layout-default or
/// stretched height, so the sections cannot overlap (the #1310
/// symptom was Overdue's viewport painting across the Scheduled
/// slot; correct heights + the page layout's sequential stacking
/// make overlap unrepresentable). Realized geometry only (the facts
/// seam); never pixel-text — the round law.
#[test]
fn sections_never_overlap_at_any_content_volume() {
    for (overdue, scheduled) in [(1usize, 1usize), (5, 5), (20, 20)] {
        support::driver::run(
            DriverOptions {
                headless_renderer: true,
            },
            move |driver| {
                let now = chrono::Utc::now();
                let (handle, _engine, _state) =
                    mount_geo(driver, today_geometry_state(now, overdue, scheduled, 0));
                let model = geo_section_model(&handle);
                let heights = geo_settled(&handle, driver)
                    .unwrap_or_else(|| panic!("the viewports must settle content-derived"));
                let populated = (0..4).filter(|i| model[*i].0 > 0).count();
                assert_eq!(
                    populated, 2,
                    "both populated sections render a viewport \
                     (overdue={overdue}, scheduled={scheduled}): model \
                     {model:?} heights {heights:?}"
                );
                for i in 0..4 {
                    if model[i].0 > 0 {
                        assert!(
                            heights[i] > 1.0,
                            "populated section {i} renders a viewport, \
                             got heights {heights:?}"
                        );
                    }
                }
            },
        );
    }
}

/// #2112's pin: every task-section row shape reports its extent
/// without a content change. The init evaluation is a pre-layout
/// partial read for EVERY shape (measured 2026-12-21: the same 51 px
/// partial on all four shapes), and every shape's height then changes
/// to its final value on the mount's own passes — the `changed
/// height` edge fires for every shape, so no init seed is needed.
/// The shapes here are the ones the geo fixture never mounts: the
/// overdue row carries a label chip and an effort chip, the Done leg
/// rides a born-done row (its report lands in its own slot per
/// #2120's fix, landed first in this batch). G1's settled floor
/// generalized across the shape matrix; the empty Upcoming's height
/// is NOT asserted here — #2120's geo test owns that face.
#[test]
fn every_row_shape_reports_its_extent_without_a_content_change() {
    support::driver::run(
        DriverOptions {
            headless_renderer: true,
        },
        |driver| {
            let now = chrono::Utc::now();
            let mut state = geo_state_with_born_done_row(now);
            // The overdue row's chip shapes (the journeys_support
            // fixture idiom): one board label the task is Added to,
            // plus an effort estimate.
            let board = *state.boards.keys().next().expect("the fixture board");
            let label = taskboard_domain::LabelId::from_uuid(uuid::Uuid::now_v7());
            state.labels.insert(
                label,
                taskboard_domain::Label {
                    id: label,
                    remote: None,
                    board,
                    title: "geo-label".to_owned(),
                    color: taskboard_domain::Color::new("31cc7c"),
                    deleted: false,
                    clocks: taskboard_domain::LabelClocks {
                        title: taskboard_domain::BoardClocks::epoch(),
                        color: taskboard_domain::BoardClocks::epoch(),
                        deleted: taskboard_domain::BoardClocks::epoch(),
                    },
                    authors: taskboard_domain::entities::LabelAuthors::default(),
                    remote_seen: None,
                },
            );
            let overdue = state
                .tasks
                .values_mut()
                .find(|task| task.title == "geo-overdue-0")
                .expect("the fixture overdue row");
            overdue.label_memberships.insert(
                label,
                taskboard_domain::entities::MembershipState::Added {
                    at: taskboard_domain::BoardClocks::epoch(),
                },
            );
            overdue.effort = Some(taskboard_domain::Effort::new(3600));
            taskboard_domain::derive_sync_states(
                &state.boards,
                &state.stacks,
                &state.tasks,
                &state.labels,
                &[],
                &mut state.sync,
            );
            let (handle, _engine, _state) = mount_geo(driver, state);
            let heights = geo_settled(&handle, driver)
                .unwrap_or_else(|| panic!("the viewports must settle content-derived"));
            let model = geo_section_model(&handle);
            for slot in 0..3 {
                assert_eq!(model[slot].0, 1, "section {slot} mounts exactly one row");
                assert!(
                    heights[slot] > 1.0,
                    "every populated section's single row must report its \
                     extent (slot {slot}: settled {})",
                    heights[slot]
                );
            }
            // The Done leg: slot 4 reads the globals — the section
            // array and witness array cover slots 0..3 only.
            let facts = handle
                .window()
                .global::<taskboard_ui_slint::TodayClipFacts>();
            assert!(
                facts.get_h4() > 1.0,
                "the done row's extent report lands in its own slot (h4 = {})",
                facts.get_h4()
            );
            let done_section = handle
                .window()
                .get_today_model()
                .sections
                .row_data(4)
                .expect("the Done section");
            assert_eq!(
                done_section.count, 1,
                "the Done section mounts exactly one row"
            );
        },
    );
}

/// G2 `viewport_grows_with_content`: 1/5/20 scheduled rows — the
/// section height strictly tracks content up to the window cap, and
/// the capped section's full content reports (every row of the
/// capped section instantiated — the "stuck at one visible row"
/// convergence trap pinned dead: the extent only converges if the
/// virtualizer keeps instantiating rows as the clip grows).
#[test]
fn the_scheduled_viewport_grows_with_content() {
    let mut heights: Vec<(usize, f32)> = Vec::new();
    for scheduled in [1usize, 5, 20] {
        let measured = support::driver::run(
            DriverOptions {
                headless_renderer: true,
            },
            move |driver| {
                let now = chrono::Utc::now();
                let (handle, _engine, _state) =
                    mount_geo(driver, today_geometry_state(now, 0, scheduled, 0));
                let heights = geo_settled(&handle, driver)
                    .unwrap_or_else(|| panic!("Scheduled's viewport must settle"));
                let cap = geo_page_cap(&handle);
                // Only Scheduled is populated (model index 1).
                let measured = (scheduled, heights[1]);
                assert!(
                    measured.1 > 1.0,
                    "Scheduled renders a viewport, got heights {heights:?}"
                );
                assert!(
                    measured.1 <= cap + 0.5,
                    "the viewport respects the window cap: {} vs cap {cap}",
                    measured.1
                );
                measured
            },
        );
        heights.push(measured);
    }
    for pair in heights.windows(2) {
        assert!(
            pair[0].1 < pair[1].1,
            "the viewport height must grow with content: \
             {} rows -> {}px, {} rows -> {}px",
            pair[0].0,
            pair[0].1,
            pair[1].0,
            pair[1].1
        );
    }
}

/// G3 `first_frame_geometry_is_declared`: Overdue and Scheduled
/// materialize together from an empty mount (the refresh/rollover
/// path the `changed`-handler miss breaks). No further model edits
/// after the refresh: the settle's passes are pure layout/report
/// passes, so the pin is that the declarative bindings CONVERGE from
/// the refresh alone — the retired `changed`-assigned shape could
/// pin a stale height forever here (the no-refire trap).
#[test]
fn first_frame_geometry_is_declared() {
    support::driver::run(
        DriverOptions {
            headless_renderer: true,
        },
        |driver| {
            let now = chrono::Utc::now();
            let (handle, _engine, state) = mount_geo(driver, today_geometry_state(now, 0, 0, 0));
            assert!(
                geo_section_model(&handle)
                    .iter()
                    .all(|(count, _)| *count == 0),
                "the empty mount has no populated sections"
            );

            // One refresh populates BOTH sections together (the day
            // rollover / refresh-from-empty shape).
            let mut next = (**state.load()).clone();
            let calendar = crate::support::fixture::harness_calendar();
            let window =
                taskboard_domain::days::day_window(now, calendar.day_start_time, calendar.offset);
            let stack = *next.stacks.keys().next().expect("the fixture stack");
            for i in 0..5usize {
                let id = taskboard_domain::TaskId::from_uuid(uuid::Uuid::now_v7());
                let mut overdue = geo_task(
                    id,
                    stack,
                    i64::try_from(i).unwrap_or(i64::MAX),
                    &format!("ff-overdue-{i}"),
                );
                overdue.duedate = Some(now - chrono::TimeDelta::hours(1));
                next.tasks.insert(id, overdue);
                let id = taskboard_domain::TaskId::from_uuid(uuid::Uuid::now_v7());
                let mut sched = geo_task(
                    id,
                    stack,
                    100 + i64::try_from(i).unwrap_or(i64::MAX),
                    &format!("ff-sched-{i}"),
                );
                sched.scheduled = Some(window.0 + chrono::TimeDelta::hours(6));
                next.tasks.insert(id, sched);
            }
            taskboard_domain::derive_sync_states(
                &next.boards,
                &next.stacks,
                &next.tasks,
                &next.labels,
                &[],
                &mut next.sync,
            );
            state.store(Arc::new(next));
            handle.refresh();
            driver.advance_time(0);

            let model = geo_section_model(&handle);
            let heights = geo_settled(&handle, driver)
                .unwrap_or_else(|| panic!("the viewports must settle from the refresh alone"));
            let populated = (0..4).filter(|i| model[*i].0 > 0).count();
            assert_eq!(
                populated, 2,
                "both sections settle viewports after the refresh: \
                 model {model:?} heights {heights:?}"
            );
        },
    );
}

/// G4 `visible_height_matches_painted_viewport`: in the capped
/// regime both sections' viewports sit exactly at the cap while the
/// content strictly overflows it — the virtualizer's live-row window
/// (`visible-height`, the same cap) equals the painted viewport, so
/// every instantiated row paints inside its clip; the pre-fix
/// window/viewport mismatch cannot engage.
#[test]
fn every_live_row_paints_inside_its_section_viewport() {
    support::driver::run(
        DriverOptions {
            headless_renderer: true,
        },
        |driver| {
            let now = chrono::Utc::now();
            let (handle, _engine, _state) = mount_geo(driver, today_geometry_state(now, 20, 20, 0));
            let model = geo_section_model(&handle);
            let cap = geo_page_cap(&handle);
            let heights = geo_settled(&handle, driver)
                .unwrap_or_else(|| panic!("both capped sections settle viewports"));
            for i in 0..2 {
                assert_eq!(model[i].0, 20, "both sections populated");
                assert!(
                    model[i].1 > cap,
                    "the content overflows the cap (capped regime): \
                     extent {} vs cap {cap}",
                    model[i].1
                );
                assert!(
                    (heights[i] - cap).abs() <= 0.5,
                    "the viewport sits at the cap, got {} vs {cap} \
                     (heights {heights:?})",
                    heights[i]
                );
            }
        },
    );
}

/// #2120's user-visible face: a born-done task's first extent report
/// is a cache miss (no earlier mount cached the row), and the stale
/// four-section spelling routed the Done section's incremental write
/// into Upcoming's clip slot — the Done viewport stayed at 0 while
/// the empty, ungated Upcoming viewport painted the row's height as
/// a dead band below Due today. The witness array covers slots 0..3
/// only; the Done slot reads the `TodayClipFacts` global.
#[test]
fn a_born_done_row_realizes_its_section_viewport() {
    support::driver::run(
        DriverOptions {
            headless_renderer: true,
        },
        |driver| {
            let now = chrono::Utc::now();
            let mut state = geo_state_with_born_done_row(now);
            taskboard_domain::derive_sync_states(
                &state.boards,
                &state.stacks,
                &state.tasks,
                &state.labels,
                &[],
                &mut state.sync,
            );
            let (handle, _engine, _state) = mount_geo(driver, state);
            let heights =
                geo_settled(&handle, driver).unwrap_or_else(|| panic!("the viewports must settle"));
            assert!(
                heights[3] <= 0.5,
                "the empty Upcoming section paints no dead band, got h3={}",
                heights[3]
            );
            let facts = handle
                .window()
                .global::<taskboard_ui_slint::TodayClipFacts>();
            assert!(
                facts.get_h4() > 1.0,
                "the Done viewport realizes the born-done row's height, \
                 got h4={}",
                facts.get_h4()
            );
        },
    );
}

// -- A5a: the focus-into-view page seek (#1302, D-3) ------------------
//
// Structural pins only (element visibility / position within the
// visible window), never pixel-text. The oracle is the same the board
// seek pins use: the focused element's absolute position inside the
// window bounds. Red pre-fix on the incomplete paths: the page
// Flickable never adjusted for a focus landing, so any landing whose
// section sat below the fold sought the row off-window.

/// A focused card's full-visibility fact inside the window bounds.
fn fully_visible(card: &support::driver::Element, window_w: u32, window_h: u32, what: &str) {
    let position = card.absolute_position();
    let size = card.size();
    #[allow(clippy::cast_precision_loss)]
    let (window_w, window_h) = (window_w as f32, window_h as f32);
    assert!(
        position.x >= 0.0
            && position.y >= 0.0
            && position.x + size.width <= window_w
            && position.y + size.height <= window_h,
        "{what} must sit fully inside the visible window, got x={} y={} \
         w={} h={} (window {window_w}x{window_h})",
        position.x,
        position.y,
        size.width,
        size.height
    );
}

/// T-1 (`today_walk_past_the_fold_brings_the_section_into_view`): a
/// day whose Overdue section fills the window and a Scheduled section
/// below the fold — the jump to the reading order's last row (a
/// Scheduled row) scrolls the PAGE so the focused card is fully
/// visible; the jump back to the first row scrolls the page back up.
/// Red pre-fix: the page never sought, so the Scheduled landing sat
/// below the window's bottom edge.
#[test]
fn today_walk_past_the_fold_brings_the_section_into_view() {
    support::driver::run(
        DriverOptions {
            headless_renderer: true,
        },
        |driver| {
            let now = chrono::Utc::now();
            let (handle, _engine, _state) = mount_geo(driver, today_geometry_state(now, 10, 4, 0));
            let last = "geo-sched-3";
            assert!(
                driver.find_by_label(last).is_none(),
                "the scheduled rows start below the fold (not instantiated)"
            );

            handle.dispatch_action(ActionId::NavLastItem);
            driver.advance_time(0);

            let card = driver
                .find_by_label(last)
                .unwrap_or_else(|| panic!("the page seek made the focused card live"));
            fully_visible(
                &card,
                GEO_WINDOW_W,
                GEO_WINDOW_H,
                "the focused scheduled card",
            );

            // The reverse direction: back to the first row scrolls the
            // page back up so the Overdue head is visible again.
            handle.dispatch_action(ActionId::NavFirstItem);
            driver.advance_time(0);
            let head = driver
                .find_by_label("geo-overdue-0")
                .expect("the overdue head card renders");
            fully_visible(
                &head,
                GEO_WINDOW_W,
                GEO_WINDOW_H,
                "the re-focused head card",
            );
        },
    );
}

/// The timers-block filler (A5a T-2/T-3): the timers/habits/roster
/// blocks sit at the TOP of the today page, so "below the fold" for
/// them can only be caused by the timers rows above — the fixture
/// mints a window-filling alarm roster (content-sized, no inner
/// scroll) and the visibility assert below is the pre-fix red.
fn fold_timers(state: &mut taskboard_domain::AppState, now: chrono::DateTime<chrono::Utc>) {
    for i in 0..30 {
        let _ = support::fixture::add_alarm(
            state,
            &format!("geo-alarm-{i}"),
            now + chrono::TimeDelta::hours(i64::from(i) + 1),
        );
    }
}

/// T-2 (`habit_row_focus_becomes_visible`): with the habits section
/// below the fold (a window-filling timers roster above it), the
/// walk's landing on a habit row brings the habits block into the
/// window. Red pre-fix: the habit landing armed no hint at all (the
/// dark seam) and the page never sought.
#[test]
fn habit_row_focus_becomes_visible() {
    support::driver::run(
        DriverOptions {
            headless_renderer: true,
        },
        |driver| {
            let now = chrono::Utc::now();
            let mut state = today_geometry_state(now, 2, 0, 2);
            fold_timers(&mut state, now);
            let (handle, _engine, _state) = mount_geo(driver, state);
            let habit = "geo-habit-1";

            // The walk's last row is the second habit (tasks, then
            // habits — the today walk domain).
            handle.dispatch_action(ActionId::NavLastItem);
            driver.advance_time(0);

            let card = driver
                .find_by_label(habit)
                .unwrap_or_else(|| panic!("the page seek made the focused habit live"));
            fully_visible(&card, GEO_WINDOW_W, GEO_WINDOW_H, "the focused habit card");
        },
    );
}

/// T-3 (`roster_row_focus_becomes_visible`): with the break-rule
/// roster below the fold, the walk's roster landing brings the timers
/// block into the window. Red pre-fix: the roster landing armed no
/// hint (the dark seam).
#[test]
fn roster_row_focus_becomes_visible() {
    support::driver::run(
        DriverOptions {
            headless_renderer: true,
        },
        |driver| {
            let now = chrono::Utc::now();
            let mut state = today_geometry_state(now, 2, 0, 0);
            fold_timers(&mut state, now);
            let board = *state.boards.keys().next().expect("geo board");
            let rule = taskboard_domain::BreakRuleId::from_uuid(uuid::Uuid::now_v7());
            state.reminders.break_rules.insert(
                rule,
                taskboard_domain::BreakRule {
                    id: rule,
                    board,
                    label: "geo-break-rule".to_owned(),
                    threshold: taskboard_domain::WorkThreshold::try_new(
                        chrono::TimeDelta::minutes(90),
                    )
                    .expect("positive threshold"),
                    insistence: taskboard_domain::Insistence::Alarm,
                    created_at: now,
                    by: None,
                },
            );
            let (handle, _engine, _state) = mount_geo(driver, state);
            // The roster is content-sized (eager, outside every
            // ListView), so the row is instantiated below the fold —
            // the pre-fix red is the visibility assert below.

            // The walk's last row is the roster row (tasks, then the
            // roster — desktop-only section).
            handle.dispatch_action(ActionId::NavLastItem);
            driver.advance_time(0);

            let row = driver
                .find_by_label("geo-break-rule")
                .unwrap_or_else(|| panic!("the page seek made the focused roster row live"));
            fully_visible(&row, GEO_WINDOW_W, GEO_WINDOW_H, "the focused roster row");
        },
    );
}

/// T-4 (`inner_and_outer_seek_compose`): a day whose SECOND section
/// overflows the window cap — the jump to its last row must scroll
/// BOTH levels: the page brings the Scheduled block into the window
/// (outer) and the section's `ListView` brings the row into its
/// viewport (inner, the existing seam). Red pre-fix: the outer half
/// never sought, so the composed landing sat below the window.
#[test]
fn inner_and_outer_seek_compose() {
    support::driver::run(
        DriverOptions {
            headless_renderer: true,
        },
        |driver| {
            let now = chrono::Utc::now();
            // Overdue 2 rows (fits), Scheduled 20 rows (caps at the
            // window cap — the capped regime A1's geometry pins use).
            let (handle, _engine, _state) = mount_geo(driver, today_geometry_state(now, 2, 20, 0));
            let last = "geo-sched-19";
            assert!(
                driver.find_by_label(last).is_none(),
                "the deep scheduled rows start uninstantiated"
            );

            handle.dispatch_action(ActionId::NavLastItem);
            driver.advance_time(0);

            let card = driver
                .find_by_label(last)
                .unwrap_or_else(|| panic!("the composed seek made the deep row live"));
            fully_visible(&card, GEO_WINDOW_W, GEO_WINDOW_H, "the deep focused card");
        },
    );
}

/// T-5 (`stale_hint_decays_after_remount`, K-2): a hint armed before
/// the view unmounts must not seek on remount — the nonce edge is a
/// change, and the remount's initial evaluation is not one, so the
/// stale hint decays unused (kiosk rotation safety by construction).
/// The decay fact is structural: the head row keeps its exact rest
/// position (the page content-y did not move).
#[test]
fn a_stale_hint_decays_after_remount() {
    support::driver::run(
        DriverOptions {
            headless_renderer: true,
        },
        |driver| {
            let now = chrono::Utc::now();
            let (handle, _engine, _state) = mount_geo(driver, today_geometry_state(now, 10, 4, 2));
            // Arm a real hint (a below-the-fold landing): the page
            // seeks; the nonce goes live.
            handle.dispatch_action(ActionId::NavLastItem);
            driver.advance_time(0);
            let focused = driver
                .find_by_label("geo-habit-1")
                .expect("the first landing seeked to the habit");
            let _ = focused;

            // Remount the view family (away and back).
            handle.dispatch_action(ActionId::NavNextView);
            driver.advance_time(0);
            handle.dispatch_action(ActionId::NavPrevView);
            driver.advance_time(0);

            // The stale hint decayed: the page is back at its rest
            // (content-y 0) — the head row sits exactly where a fresh
            // mount puts it (its unscrolled rest), fully visible.
            let head = driver
                .find_by_label("geo-overdue-0")
                .expect("the head card renders after remount");
            let position = head.absolute_position();
            assert!(
                position.y >= 0.0,
                "the stale hint must not misfire the remounted page, \
                 got y={}",
                position.y
            );
        },
    );
}

// -- A5a S-pins: the no-gap surfaces and the typed inerts (#1302) ----

/// S-5 (no-gap pin, compact leg): the switcher-level landing swaps
/// the whole visible column — after a `StackNext`, the newly selected
/// stack's head card renders and is fully visible (the column swap IS
/// the seek; there is no inner scroll to fight). Structural: element
/// visibility inside the window bounds.
#[test]
fn compact_switcher_landing_shows_the_selected_column() {
    support::driver::run(
        DriverOptions {
            headless_renderer: true,
        },
        |driver| {
            let (handle, _engine) = mount_board(driver, 1000, 1000, 600);
            // Stack 1's head task (task i lives on stack i % 4).
            let next_stack_head = bench_label(1);
            handle.dispatch_action(taskboard_ui_slint::actions::ActionId::StackNext);

            driver.advance_time(0);

            let card = driver
                .find_by_label(&next_stack_head)
                .unwrap_or_else(|| panic!("the switcher landing swaps to the next stack"));
            fully_visible(&card, 1000, 600, "the newly selected stack's head card");
        },
    );
}

/// S-6 (unregression guard pin, stack detail): the existing
/// `(target-a = −1, row)` seek survives the seam — the jump to the
/// reading order's last card makes the far off-viewport stack-detail
/// row live and fully visible. Guard, not new behavior.
#[test]
fn stack_detail_seek_unregressed() {
    support::driver::run(
        DriverOptions {
            headless_renderer: true,
        },
        |driver| {
            let (handle, _engine) = mount_board(driver, 1000, 1000, 900);
            // Board -> StackDetail (the view cycle's next leg).
            handle.dispatch_action(taskboard_ui_slint::actions::ActionId::NavNextView);
            driver.advance_time(0);
            // The stack detail walk shares the reading-order domain:
            // enter at the head row, then walk 100 rows down — deep
            // past the viewport (task i lives on stack i % 4, so the
            // reading order's row 100 is stack 0's task 400).
            let last = bench_label(400);
            assert!(
                driver.find_by_label(&last).is_none(),
                "the deep stack detail row starts off-viewport"
            );
            for _ in 0..100 {
                handle.dispatch_action(taskboard_ui_slint::actions::ActionId::NavFocusDown);
            }
            driver.advance_time(0);

            let card = driver
                .find_by_label(&last)
                .unwrap_or_else(|| panic!("the seek made the stack detail's last row live"));
            fully_visible(&card, 1000, 900, "the focused stack detail card");
        },
    );
}

/// S-7 (typed inerts stay inerts): on every inert surface (task
/// detail, review, settings, plan-next-day, status) the focus jumps
/// arm no hint — the `FocusScrollHint` nonce stays exactly where it
/// was (typed outcome on the globals, no offset reads). Board and
/// stack detail remain the counter-check: a landing there DOES
/// advance the nonce (the suite's other pins).
#[test]
fn inert_surfaces_arm_no_hint() {
    support::driver::run(
        DriverOptions {
            headless_renderer: true,
        },
        |driver| {
            let (handle, _engine) = mount_board(driver, 1000, 1000, 900);
            let nonce = || {
                handle
                    .window()
                    .global::<taskboard_ui_slint::FocusScrollHint>()
                    .get_nonce()
            };
            let view = || handle.window().get_current_view();

            // A subject: the walk's entry lands on the first card, so
            // the view cycle can reach the task detail.
            handle.dispatch_action(A::NavFocusDown);
            driver.advance_time(0);
            handle.dispatch_action(A::NavNextView);
            driver.advance_time(0);
            handle.dispatch_action(A::NavNextView);
            driver.advance_time(0);
            assert_eq!(view(), View::TaskDetail, "the cycle reaches the detail");

            // The detail: the jumps are the retired no-op — the nonce
            // holds.
            let before = nonce();
            handle.dispatch_action(A::NavFirstItem);
            driver.advance_time(0);
            handle.dispatch_action(A::NavLastItem);
            driver.advance_time(0);
            assert_eq!(nonce(), before, "the task detail arms nothing");

            // Settings (toggle open, jump, toggle closed).
            handle.dispatch_action(A::AppSettings);
            driver.advance_time(0);
            assert_eq!(view(), View::Settings, "settings opens");
            handle.dispatch_action(A::NavFirstItem);
            driver.advance_time(0);
            handle.dispatch_action(A::NavLastItem);
            driver.advance_time(0);
            assert_eq!(nonce(), before, "settings arms nothing");
            handle.dispatch_action(A::AppSettings);
            driver.advance_time(0);

            // Plan next day (toggle open, jump, toggle closed).
            handle.dispatch_action(A::ViewPlanNextDay);
            driver.advance_time(0);
            assert_eq!(view(), View::PlanNextDay, "the planner opens");
            handle.dispatch_action(A::NavFirstItem);
            driver.advance_time(0);
            handle.dispatch_action(A::NavLastItem);
            driver.advance_time(0);
            assert_eq!(nonce(), before, "the planner arms nothing");
            handle.dispatch_action(A::ViewPlanNextDay);
            driver.advance_time(0);

            // Status (toggle open, jump, toggle closed).
            handle.dispatch_action(A::StatusPanelOpen);
            driver.advance_time(0);
            assert_eq!(view(), View::Status, "the status panel opens");
            handle.dispatch_action(A::NavFirstItem);
            driver.advance_time(0);
            handle.dispatch_action(A::NavLastItem);
            driver.advance_time(0);
            assert_eq!(nonce(), before, "the status panel arms nothing");
            handle.dispatch_action(A::StatusPanelOpen);
            driver.advance_time(0);

            // Review (via the view cycle; jumps inert).
            for _ in 0..8 {
                handle.dispatch_action(A::NavNextView);
                driver.advance_time(0);
                if view() == View::Review {
                    break;
                }
            }
            assert_eq!(view(), View::Review, "the cycle reaches the review");
            handle.dispatch_action(A::NavFirstItem);
            driver.advance_time(0);
            handle.dispatch_action(A::NavLastItem);
            driver.advance_time(0);
            assert_eq!(
                nonce(),
                before,
                "no inert surface arms the hint (the typed inerts hold)"
            );
        },
    );
}
