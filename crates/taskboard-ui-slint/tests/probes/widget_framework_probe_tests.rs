// SPDX-License-Identifier: AGPL-3.0-only

//! The widget-framework probe's G-catalogue suite (round-9 W1, plan
//! §5): the geometry/law assertions G-1..G-13 over the two base hosts
//! (`ModalDialogHost`, `AnchoredOverlayHost`) mounted on the probe
//! fixture. Every observation is a typed root seam (facts in logical
//! px), every intent a counter — no text assertions, no clocks, no
//! quality ceilings.

use crate::support;

use slint::ComponentHandle as _;

use support::driver::advance_probe_clock;

include!(concat!(env!("OUT_DIR"), "/widget_framework_probe.rs"));

fn run_probe(job: impl FnOnce(&WidgetFrameworkProbeWindow) + Send + 'static) {
    support::driver::run(
        support::driver::DriverOptions {
            headless_renderer: false,
        },
        move |_driver| {
            let window = WidgetFrameworkProbeWindow::new().expect("the probe window instantiates");
            window.show().expect("show on the testing platform");
            job(&window);
        },
    );
}

fn open_modal(window: &WidgetFrameworkProbeWindow) {
    window.set_modal_open(true);
    advance_probe_clock(0);
    // A pointer move forces the testing backend's geometry pass so
    // the realized rects are current.
    window
        .window()
        .dispatch_event(slint::platform::WindowEvent::PointerMoved {
            position: slint::LogicalPosition::new(1.0, 1.0),
        });
    advance_probe_clock(0);
}

fn close_modal(window: &WidgetFrameworkProbeWindow) {
    window.set_modal_open(false);
    advance_probe_clock(0);
}

fn open_anchored(window: &WidgetFrameworkProbeWindow) {
    window.set_anchored_open(true);
    advance_probe_clock(0);
    // A pointer move forces the testing backend's geometry pass (the
    // modal opener's recorded idiom).
    window
        .window()
        .dispatch_event(slint::platform::WindowEvent::PointerMoved {
            position: slint::LogicalPosition::new(1.0, 1.0),
        });
    advance_probe_clock(0);
}

fn click(window: &WidgetFrameworkProbeWindow, x: f32, y: f32) {
    use slint::platform::{PointerEventButton, WindowEvent};
    let p = slint::LogicalPosition::new(x, y);
    window.window().dispatch_event(WindowEvent::PointerPressed {
        position: p,
        button: PointerEventButton::Left,
    });
    window
        .window()
        .dispatch_event(WindowEvent::PointerReleased {
            position: p,
            button: PointerEventButton::Left,
        });
    advance_probe_clock(0);
}

fn right_press(window: &WidgetFrameworkProbeWindow, x: f32, y: f32) {
    window
        .window()
        .dispatch_event(slint::platform::WindowEvent::PointerPressed {
            position: slint::LogicalPosition::new(x, y),
            button: slint::platform::PointerEventButton::Right,
        });
    advance_probe_clock(0);
}

fn press_tab(window: &WidgetFrameworkProbeWindow) {
    window
        .window()
        .dispatch_event(slint::platform::WindowEvent::KeyPressed {
            text: slint::platform::Key::Tab.into(),
        });
    advance_probe_clock(0);
}

/// The probe's adapter half: arms the mask and pushes one focus
/// index (the real adapter owns `armed`; the nonce bump flushes the
/// host's consumption edge).
fn push_focus(window: &WidgetFrameworkProbeWindow, armed: bool, index: i32) {
    let mask = window.global::<MaskWalkFacts>();
    mask.set_focus_index(index);
    mask.set_armed(armed);
    mask.set_nonce(mask.get_nonce() + 1);
    advance_probe_clock(0);
}

// The scrim corner: inside the window, far from the centered panel
// and the anchored fixture — the underlay's body.
fn scrim_corner(window: &WidgetFrameworkProbeWindow) -> (f32, f32) {
    (6.0, window.get_viewport_floor() - 6.0)
}

// The panel's dead-space centre (over the absorbing root or inert
// body children — never an interactive child).
fn modal_center(window: &WidgetFrameworkProbeWindow) -> (f32, f32) {
    (
        window.get_panel_x() + window.get_modal_panel_width() / 2.0,
        window.get_panel_y() + window.get_modal_panel_height() / 2.0,
    )
}

/// G-1: the modal panel is centered horizontally; y sits within the
/// `[space-4, floor - panel-h - space-2]` band (no layout shift is
/// G-9's witness).
#[test]
fn g1_modal_panel_is_centered_within_the_floor_band() {
    run_probe(|window| {
        open_modal(window);
        let expected_x = (window.get_win_w() - window.get_modal_panel_width()) / 2.0;
        assert!(
            (window.get_panel_x() - expected_x).abs() < 0.01,
            "panel-x centered: {} vs {}",
            window.get_panel_x(),
            expected_x
        );
        assert!(window.get_panel_y() >= 16.0, "y respects the top margin");
        assert!(
            window.get_panel_y()
                <= window.get_viewport_floor() - window.get_modal_panel_height() - 8.0,
            "y respects the floor"
        );
    });
}

/// G-6: the sizing law — preferred below the floor token lifts to
/// dialog-min-width, preferred above the cap token drops to
/// dialog-max-width, preferred between the bounds wins verbatim.
#[test]
fn g6_width_law_bounds_the_preferred_between_the_tokens() {
    run_probe(|window| {
        window.set_probe_preferred_width(100.0);
        open_modal(window);
        assert!(
            window.get_modal_panel_width() >= 280.0,
            "the floor lifts a tiny preferred: {}",
            window.get_modal_panel_width()
        );
        close_modal(window);

        window.set_probe_preferred_width(900.0);
        open_modal(window);
        assert!(
            window.get_modal_panel_width() <= 560.0,
            "the cap bounds a huge preferred: {}",
            window.get_modal_panel_width()
        );
        close_modal(window);

        window.set_probe_preferred_width(400.0);
        open_modal(window);
        assert!(
            (window.get_modal_panel_width() - 400.0).abs() < 0.01,
            "the preferred wins between the bounds: {}",
            window.get_modal_panel_width()
        );
    });
}

/// G-7: height by content, never stretched — a 1-row body and a
/// 20-row body both stay under the `floor - 2·space-4` cap.
#[test]
fn g7_height_tracks_content_and_never_crosses_the_cap() {
    run_probe(|window| {
        window.set_probe_body_height(32.0);
        open_modal(window);
        let one_row = window.get_modal_panel_height();
        close_modal(window);

        window.set_probe_body_height(20.0 * 24.0);
        open_modal(window);
        let twenty_rows = window.get_modal_panel_height();
        let cap = window.get_viewport_floor() - 2.0 * 16.0;
        assert!(
            twenty_rows > one_row,
            "the taller body renders taller: {twenty_rows} vs {one_row}"
        );
        assert!(
            one_row <= cap && twenty_rows <= cap,
            "both stay under the cap {cap}: {one_row}, {twenty_rows}"
        );
    });
}

/// G-8: the scrim paints `Theme.scrim` full-window and sits below the
/// panel in the hit test — a click on the panel dead space never
/// reaches the scrim's dismissal.
#[test]
fn g8_scrim_paints_and_yields_to_the_panel() {
    run_probe(|window| {
        open_modal(window);
        let expected = slint::Color::from_argb_u8(128, 11, 13, 18);
        assert_eq!(
            window.get_modal_scrim(),
            expected,
            "the scrim token paints the scrim"
        );
        let (x, y) = modal_center(window);
        click(window, x, y);
        assert_eq!(
            window.get_dismissed_count(),
            0,
            "a panel click never reaches the scrim"
        );
    });
}

/// G-11: the dismissal law — a scrim click closes, a right-button
/// down on the scrim closes, a panel-root click does not.
#[test]
fn g11_dismissal_law_left_click_right_click_inside_safe() {
    run_probe(|window| {
        open_modal(window);
        let (x, y) = modal_center(window);
        click(window, x, y);
        assert!(
            window.get_modal_open(),
            "inside click never closes (US-1/S3)"
        );

        let (cx, cy) = scrim_corner(window);
        click(window, cx, cy);
        assert_eq!(window.get_dismissed_count(), 1, "scrim click dismisses");
        assert!(!window.get_modal_open());

        open_modal(window);
        let before = window.get_dismissed_count();
        let (cx, cy) = scrim_corner(window);
        right_press(window, cx, cy);
        assert_eq!(
            window.get_dismissed_count() - before,
            1,
            "right-down on the scrim dismisses (the r4 D2 idiom)"
        );
        assert!(!window.get_modal_open());
    });
}

/// G-11/US-1 AC-3 (kind half): an edit-kind dialog resolves the
/// outside click as accept (R-4) — the same scrim click routes
/// `accepted` instead of `dismissed`.
#[test]
fn g11_edit_kind_outside_click_accepts() {
    run_probe(|window| {
        window.set_probe_kind(DialogKind::Edit);
        open_modal(window);
        let (cx, cy) = scrim_corner(window);
        click(window, cx, cy);
        assert_eq!(window.get_accepted_count(), 1, "edit outside = accept");
        assert_eq!(window.get_dismissed_count(), 0);
        assert!(!window.get_modal_open());
    });
}

/// G-12: after the dismissal routing the opener holds focus again
/// (the presentation half of the restore handshake) and the unmount
/// handshake counted exactly one close.
#[test]
fn g12_dismissal_restores_the_opener_focus() {
    run_probe(|window| {
        open_modal(window);
        let (cx, cy) = scrim_corner(window);
        click(window, cx, cy);
        assert!(window.get_opener_focused(), "the opener holds focus again");
        assert_eq!(window.get_closed_count(), 1, "one unmount handshake");
    });
}

/// The G-13 flag-level pin (#996): the autofocus flag is
/// authoritative — the Rust side derives the host's
/// `initial-focus-index` from the same button vec it builds (the lib
/// twin is `taskboard_ui_slint::models::initial_focus_index`; the
/// slint structs are per-binary, so the probe mirrors the derivation
/// over its own generated type) and focus lands on the flagged,
/// enabled row — no hand-declared site index.
#[test]
fn g13_button_model_routes_indices_and_lands_the_initial_focus() {
    run_probe(|window| {
        let buttons = vec![
            DialogButtonModel {
                label: "Cancel".into(),
                role: DialogButtonRole::Dismiss,
                enabled: true,
                autofocus: false,
            },
            DialogButtonModel {
                label: "Save".into(),
                role: DialogButtonRole::Accept,
                enabled: true,
                autofocus: true,
            },
        ];
        window.set_probe_buttons(std::rc::Rc::new(slint::VecModel::from(buttons.clone())).into());
        // The derivation (models::initial_focus_index's law over the
        // probe-local struct).
        window.set_probe_initial_focus_index(
            buttons
                .iter()
                .position(|button| button.enabled && button.autofocus)
                .map_or(-1, |index| i32::try_from(index).unwrap_or(-1)),
        );
        open_modal(window);
        assert_eq!(
            window.get_modal_focused_button(),
            1,
            "initial focus lands on the autofocus-flagged button"
        );

        // The Save button's centre: the cluster is at the panel's
        // bottom-right (buttons are space-6 tall, min-width 4·space-6).
        let save = (
            window.get_panel_x() + window.get_modal_panel_width() - 8.0 - 128.0 / 2.0,
            window.get_panel_y() + window.get_modal_panel_height() - 8.0 - 16.0,
        );
        click(window, save.0, save.1);
        assert_eq!(window.get_invoked_count(), 1);
        assert_eq!(window.get_invoked_index(), 1, "the index rides");

        // The Cancel button's centre (dismiss-role clusters left).
        let cancel = (window.get_panel_x() + 8.0 + 128.0 / 2.0, save.1);
        click(window, cancel.0, cancel.1);
        assert_eq!(window.get_invoked_count(), 2);
        assert_eq!(window.get_invoked_index(), 0);
        close_modal(window);
    });
}

/// G-13 (gating half, #996): the derivation skips disabled rows —
/// autofocus on a disabled entry never focuses it (the helper's law:
/// first *enabled* autofocus row, `-1` when none), and the disabled
/// click never invokes.
#[test]
fn g13_a_disabled_button_never_focuses_nor_invokes() {
    run_probe(|window| {
        let buttons = vec![
            DialogButtonModel {
                label: "Cancel".into(),
                role: DialogButtonRole::Dismiss,
                enabled: true,
                autofocus: false,
            },
            DialogButtonModel {
                label: "Save".into(),
                role: DialogButtonRole::Accept,
                enabled: false,
                autofocus: true,
            },
        ];
        window.set_probe_buttons(std::rc::Rc::new(slint::VecModel::from(buttons.clone())).into());
        // The derivation over a disabled autofocus row: -1 (no next
        // enabled autofocus row exists).
        window.set_probe_initial_focus_index(
            buttons
                .iter()
                .position(|button| button.enabled && button.autofocus)
                .map_or(-1, |index| i32::try_from(index).unwrap_or(-1)),
        );
        advance_probe_clock(0);
        open_modal(window);
        assert_eq!(
            window.get_modal_focused_button(),
            -1,
            "a disabled button never takes the initial focus"
        );
        let save = (
            window.get_panel_x() + window.get_modal_panel_width() - 8.0 - 128.0 / 2.0,
            window.get_panel_y() + window.get_modal_panel_height() - 8.0 - 16.0,
        );
        click(window, save.0, save.1);
        assert_eq!(
            window.get_invoked_count(),
            0,
            "a disabled click never invokes"
        );
        close_modal(window);
    });
}

/// G-10: walk containment — opening arms the mask with the declared
/// extent and a zeroed cursor; the adapter's focus push clamps into
/// `[0, walk-stops - 1]`; Tab from the body stop reaches the button
/// row (the walk stays inside the dialog).
#[test]
fn g10_the_mask_arms_on_open_and_clamps_the_push() {
    run_probe(|window| {
        window.set_probe_walk_stops(2);
        open_modal(window);
        assert_eq!(window.get_modal_mask_extent(), 2, "the extent is pushed");
        assert_eq!(window.get_modal_mask_cursor(), 0, "the cursor starts 0");

        push_focus(window, true, 7);
        assert_eq!(
            window.get_modal_mask_cursor(),
            1,
            "the push clamps at the last stop"
        );
        push_focus(window, true, -1);
        assert_eq!(
            window.get_modal_mask_cursor(),
            0,
            "a missing push clamps at the first stop"
        );
        push_focus(window, false, -1);
        close_modal(window);
    });
}

/// G-10 (#1053, button-row half): the walk mount's declared extent
/// counts the D-5 button row — the app-window walk arm composes the
/// body's own stop + every row + the buttons (the host mounts them
/// as `TextButton` tab stops); the host arms the mask with the
/// composed extent and the consumption edge clamps the adapter's
/// push into it.
#[test]
fn g10_the_walk_extent_counts_the_button_row() {
    run_probe(|window| {
        // The composed expression the walk host arm pushes: the
        // body's own stop + one row + the fixture's two buttons.
        window.set_probe_walk_stops(1 + 1 + 2);
        open_modal(window);
        assert_eq!(
            window.get_modal_mask_extent(),
            4,
            "the composed extent arms the mask"
        );
        push_focus(window, true, 99);
        assert_eq!(
            window.get_modal_mask_cursor(),
            3,
            "the push clamps at the last declared stop (the button row)"
        );
        push_focus(window, false, -1);
        close_modal(window);
    });
}

/// G-10 (walk half): Tab from the body stop walks into the button
/// row — the dialog's own stops hold the walk before any mask
/// arming.
#[test]
fn g10_tab_from_the_body_stop_reaches_the_buttons() {
    run_probe(|window| {
        window.set_probe_initial_focus_index(-1);
        open_modal(window);
        // The body stop's centre (panel top-left padding + half the
        // fixture body box): a click focuses it like a user's.
        let stop = (
            window.get_panel_x() + 8.0 + window.get_probe_body_width() / 2.0,
            window.get_panel_y() + 8.0 + window.get_probe_body_height() / 2.0,
        );
        click(window, stop.0, stop.1);
        assert!(
            window.get_body_stop_focused(),
            "the walk enters the body stop first"
        );
        press_tab(window);
        assert_eq!(
            window.get_modal_focused_button(),
            0,
            "the walk continues into the button row"
        );
    });
}

/// G-14: the dialog chrome (#1004) — the panel carries the focus-ring
/// border and the theme's elevation shadow (the capture composition's
/// pre-migration chrome, restored on the base widget so every dialog
/// gains it). Structural property reads off the host's out seams; a
/// border paints inside the rectangle and a shadow paints nothing
/// into layout, so the geometry pins above stay untouched.
#[test]
fn g14_the_panel_carries_the_dialog_chrome() {
    run_probe(|window| {
        open_modal(window);
        assert!(
            window.get_modal_panel_border_width() > 0.0,
            "the panel paints a border"
        );
        assert_eq!(
            window.get_modal_panel_border_color(),
            slint::Color::from_rgb_u8(0x7a, 0xa2, 0xf7),
            "the border is the focus-ring token"
        );
        assert!(
            window.get_modal_panel_shadow_blur() > 0.0,
            "the panel paints an elevation shadow"
        );
        close_modal(window);
    });
}

/// G-9: the layout-shift pin (J2 R-7) — the sibling witnesses' rects
/// are identical before, while, and after both overlays are open.
#[test]
fn g9_opening_either_overlay_shifts_no_layout() {
    run_probe(|window| {
        let (s0, s1) = (window.get_sib0_y(), window.get_sib1_y());
        open_anchored(window);
        assert_eq!(window.get_sib0_y(), s0);
        assert_eq!(window.get_sib1_y(), s1);
        open_modal(window);
        assert_eq!(window.get_sib0_y(), s0);
        assert_eq!(window.get_sib1_y(), s1);
        window.set_anchored_open(false);
        close_modal(window);
        assert_eq!(window.get_sib0_y(), s0);
        assert_eq!(window.get_sib1_y(), s1);
    });
}

/// G-2 (below): the overlay sits below the anchor with the gap and
/// never intersects the anchor rect (US-2 AC-1).
#[test]
fn g2_below_places_the_overlay_clear_of_the_anchor() {
    run_probe(|window| {
        let gap = 4.0;
        let anchor_bottom = window.get_anchor_y() + window.get_anchor_h();
        open_anchored(window);
        assert!(!window.get_a_flipped(), "the default resolves below");
        assert!(
            (window.get_a_panel_y() - (anchor_bottom + gap)).abs() < 0.01,
            "computed-y is anchor bottom + gap: {}",
            window.get_a_panel_y()
        );
        assert!(
            window.get_a_panel_y() >= anchor_bottom,
            "no intersection with the anchor (US-2 AC-1)"
        );
    });
}

/// G-2/G-3 (flip): with the anchor near the floor the overlay flips
/// above and still never intersects the anchor.
#[test]
fn g3_the_overlay_flips_above_near_the_floor() {
    run_probe(|window| {
        window.set_anchor_y(window.get_viewport_floor() - 40.0);
        let gap = 4.0;
        open_anchored(window);
        assert!(window.get_a_flipped(), "no room below flips above");
        assert!(
            window.get_a_panel_y() + window.get_a_panel_h() <= window.get_anchor_y(),
            "the flipped rect ends above the anchor top"
        );
        assert!(
            window.get_a_panel_y() <= window.get_anchor_y() - gap,
            "the gap is preserved above"
        );
    });
}

/// G-4: the clamp law — an anchor near the right edge keeps the
/// overlay inside the margins; the flip choice follows the
/// fits-below predicate exactly.
#[test]
fn g4_the_clamps_hold_at_both_edges() {
    run_probe(|window| {
        // Right-edge anchor (the dropdown-160 scenario): x clamps so
        // the panel never crosses `win-w - space-2`.
        window.set_anchor_x(window.get_win_w() - 24.0);
        open_anchored(window);
        assert!(
            window.get_a_panel_x() + window.get_a_panel_w() <= window.get_win_w() - 8.0,
            "x clamps at the right margin"
        );
        window.set_anchored_open(false);

        // Left-edge anchor: x clamps at the left margin.
        window.set_anchor_x(0.0);
        open_anchored(window);
        assert!(window.get_a_panel_x() >= 8.0, "x clamps at the left margin");
        window.set_anchored_open(false);

        // A partially off-window anchor (G-5) clamps the same way.
        window.set_anchor_x(window.get_win_w() + 10.0);
        open_anchored(window);
        assert!(
            window.get_a_panel_x() + window.get_a_panel_w() <= window.get_win_w() - 8.0,
            "the off-window anchor clamps to the margin"
        );
    });
}

/// G-5: the anchored dismissal — an outside click (scrim corner)
/// closes through the underlay, an inside click never does.
#[test]
fn g5_anchored_inside_safe_outside_closes() {
    run_probe(|window| {
        open_anchored(window);
        let inside = (
            window.get_a_panel_x() + window.get_a_panel_w() / 2.0,
            window.get_a_panel_y() + window.get_a_panel_h() / 2.0,
        );
        click(window, inside.0, inside.1);
        assert!(
            window.get_anchored_open(),
            "an inside click never closes the popover"
        );
        let (cx, cy) = scrim_corner(window);
        click(window, cx, cy);
        assert_eq!(window.get_anchored_dismissed_count(), 1);
        assert!(!window.get_anchored_open());
    });
}

/// G-10 (anchored half): the anchored host arms its mask too —
/// containment is a property of being an overlay (D-W1-4).
#[test]
fn g10_the_anchored_host_arms_the_mask_as_well() {
    run_probe(|window| {
        open_anchored(window);
        assert_eq!(window.get_a_mask_extent(), 1);
        window.set_anchored_open(false);
    });
}

/// G-2 in both placements plus the closed state: with both overlays
/// shut the probe fixture renders nothing over the anchors (the
/// mount gating works — no lingering anatomy).
#[test]
fn the_closed_hosts_leave_no_anatomy_behind() {
    run_probe(|window| {
        open_modal(window);
        let (cx, cy) = scrim_corner(window);
        click(window, cx, cy);
        assert!(!window.get_modal_open());
        // The closed host's dismissal layer is inert: the opener
        // click lands.
        click(window, 32.0, 32.0);
        assert_eq!(window.get_dismissed_count(), 1, "no lingering scrim");
        assert_eq!(window.get_anchored_dismissed_count(), 0);
    });
}

// ---- #1406: the panel width cap and the on-anchor placement arm ----

/// Forces the testing backend's geometry pass after a property push
/// (the `open_anchored` idiom, minus the open bit).
fn settle(window: &WidgetFrameworkProbeWindow) {
    advance_probe_clock(0);
    window
        .window()
        .dispatch_event(slint::platform::WindowEvent::PointerMoved {
            position: slint::LogicalPosition::new(1.0, 1.0),
        });
    advance_probe_clock(0);
}

/// Re-arms the on-anchor host for the next band press.
fn reopen_on_anchor(window: &WidgetFrameworkProbeWindow) {
    window.set_on_anchor_open(true);
    settle(window);
}

/// The width law's cap term (#1406): by default (the effectively
/// unbounded severing token) content lifts the panel to its natural
/// width; an explicit `panel-max-width` bounds only that growth term;
/// the outer viewport margin still wins on narrow windows.
#[test]
fn g_anchored_panel_max_width_caps_content_growth_while_default_is_uncapped() {
    run_probe(|window| {
        window
            .window()
            .set_size(slint::LogicalSize::new(1000.0, 900.0));
        window.set_probe_content_width(700.0);
        window.set_probe_overlay_preferred(320.0);
        open_anchored(window);
        // The default cap leaves the content lift untouched.
        assert!(
            (window.get_a_panel_w() - 700.0).abs() < 0.01,
            "the default cap is unbounded: {}",
            window.get_a_panel_w()
        );
        // The cap bounds the content term; the preferred floor stays.
        window.set_probe_overlay_max_width(560.0);
        settle(window);
        assert!(
            (window.get_a_panel_w() - 560.0).abs() < 0.01,
            "the cap bounds the content growth: {}",
            window.get_a_panel_w()
        );
        // The outer viewport margin still wins on narrow windows.
        window
            .window()
            .set_size(slint::LogicalSize::new(320.0, 900.0));
        settle(window);
        assert!(
            (window.get_a_panel_w() - 304.0).abs() < 0.01,
            "the narrow fallback spans the window minus margins: {}",
            window.get_a_panel_w()
        );
    });
}

/// The on-anchor placement arm (#1406): the panel pins to the exact
/// anchor rect (never flips), an inside click passes through the
/// transparent TouchArea-free panel to the live element beneath, and
/// each of the four outside bands (plus a right-down) dismisses
/// exactly once and closes.
#[test]
fn g_anchored_on_anchor_places_on_rect_passes_inside_clicks_and_dismisses_on_all_four_strips() {
    run_probe(|window| {
        window
            .window()
            .set_size(slint::LogicalSize::new(1000.0, 900.0));
        window.set_on_anchor_open(true);
        settle(window);
        // The panel is the anchor rect, verbatim.
        assert_eq!(window.get_oa_panel_x(), window.get_anchor_x());
        assert_eq!(window.get_oa_panel_y(), window.get_anchor_y());
        assert_eq!(window.get_oa_panel_w(), window.get_anchor_w());
        assert_eq!(window.get_oa_panel_h(), window.get_anchor_h());
        assert!(!window.get_oa_flipped(), "on-anchor never flips");
        // The inside click passes through to the live anchor control.
        let cx = window.get_anchor_x() + window.get_anchor_w() / 2.0;
        let cy = window.get_anchor_y() + window.get_anchor_h() / 2.0;
        click(window, cx, cy);
        assert_eq!(
            window.get_anchor_clicked_count(),
            1,
            "the inside click reaches the live anchor control"
        );
        assert_eq!(
            window.get_on_anchor_dismissed_count(),
            0,
            "the inside click never dismisses"
        );
        assert!(window.get_on_anchor_open(), "the host stays open");

        // Each outside band: the press dismisses exactly once (no
        // double-fire), the close lands, and the host re-arms for the
        // next band.
        let (ax, ay, aw, ah) = (
            window.get_anchor_x(),
            window.get_anchor_y(),
            window.get_anchor_w(),
            window.get_anchor_h(),
        );
        // Above.
        reopen_on_anchor(window);
        click(window, cx, ay - 4.0);
        assert_eq!(window.get_on_anchor_dismissed_count(), 1);
        assert!(!window.get_on_anchor_open(), "the above strip closes");
        // Below.
        reopen_on_anchor(window);
        click(window, cx, ay + ah + 4.0);
        assert_eq!(window.get_on_anchor_dismissed_count(), 2);
        assert!(!window.get_on_anchor_open(), "the below strip closes");
        // Left.
        reopen_on_anchor(window);
        click(window, ax - 4.0, cy);
        assert_eq!(window.get_on_anchor_dismissed_count(), 3);
        assert!(!window.get_on_anchor_open(), "the left strip closes");
        // Right.
        reopen_on_anchor(window);
        click(window, ax + aw + 4.0, cy);
        assert_eq!(window.get_on_anchor_dismissed_count(), 4);
        assert!(!window.get_on_anchor_open(), "the right strip closes");
        // Right-down outside (the r4 D2 parity): fires on the down
        // half, once.
        reopen_on_anchor(window);
        right_press(window, 500.0, 500.0);
        assert_eq!(window.get_on_anchor_dismissed_count(), 5);
        assert!(!window.get_on_anchor_open(), "the right-down closes");
    });
}

/// The closed on-anchor host leaves no dismissal anatomy: with the
/// host shut, neither an outside click nor a right-down fires
/// `dismissed` — and after an open/close round-trip the strips are
/// unmounted with it.
#[test]
fn g_anchored_on_anchor_closed_leaves_no_dismiss_strips() {
    run_probe(|window| {
        // Never opened: any outside click lands inert.
        click(window, 500.0, 500.0);
        assert_eq!(window.get_on_anchor_dismissed_count(), 0);
        right_press(window, 500.0, 500.0);
        assert_eq!(window.get_on_anchor_dismissed_count(), 0);
        // One open/close round-trip through the below strip: the
        // follow-up click finds no lingering strip.
        window.set_on_anchor_open(true);
        settle(window);
        click(window, 500.0, 500.0);
        assert_eq!(window.get_on_anchor_dismissed_count(), 1);
        assert!(!window.get_on_anchor_open());
        click(window, 500.0, 500.0);
        assert_eq!(
            window.get_on_anchor_dismissed_count(),
            1,
            "no lingering strips after the close"
        );
    });
}

// ---- W3: the TextButton catalogue (plan §7 step 1; #950) ----------
// The button grammar's laws on the primitive: the tab stop + the
// `Return`/`Space` activation (the single keyboard copy), the one gate
// shared by pointer/keys/AT, the click-through ceremony (r2 D34),
// and the request-focus forward (the `DialogButton` autofocus half).

fn button_center(window: &WidgetFrameworkProbeWindow) -> (f32, f32) {
    (
        window.get_button_x() + window.get_button_w() / 2.0,
        window.get_button_y() + window.get_button_h() / 2.0,
    )
}

fn press_key(window: &WidgetFrameworkProbeWindow, key: slint::platform::Key) {
    use slint::platform::WindowEvent;
    window
        .window()
        .dispatch_event(WindowEvent::KeyPressed { text: key.into() });
    window
        .window()
        .dispatch_event(WindowEvent::KeyReleased { text: key.into() });
    advance_probe_clock(0);
}

/// The `TextButton` is a real tab stop: from the fixture opener, one
/// synthetic `Tab` reaches the button and `Return` activates it (the
/// grammar's keyboard half — every absorbed variant's law, and the
/// gain B-1 records for `VerbButton`).
#[test]
fn g_button_tab_stop_and_return_activates() {
    run_probe(|window| {
        press_tab(window);
        assert!(
            window.get_opener_focused(),
            "precondition: the opener holds focus"
        );
        press_tab(window);
        advance_probe_clock(0);
        assert!(
            window.get_button_focused(),
            "one more tab lands on the `TextButton`"
        );
        let before = window.get_button_clicked_count();
        press_key(window, slint::platform::Key::Return);
        assert_eq!(
            window.get_button_clicked_count() - before,
            1,
            "`Return` activates the focused `TextButton`"
        );
    });
}

/// A disabled button refuses every channel with one gate: the
/// pointer click is swallowed and the `Return`/`Space` activations are
/// gated (the AT channel shares the same `enabled || click-through`
/// gate — the accessible-enabled + gated default-action shape).
#[test]
fn g_disabled_swallows_all_three_channels() {
    run_probe(|window| {
        window.set_probe_button_enabled(false);
        advance_probe_clock(0);

        let before = window.get_button_clicked_count();
        let (x, y) = button_center(window);
        click(window, x, y);
        assert_eq!(
            window.get_button_clicked_count(),
            before,
            "the pointer channel refuses while disabled"
        );

        window.invoke_probe_request_button_focus();
        advance_probe_clock(0);
        assert!(
            window.get_button_focused(),
            "the disabled button is still addressable"
        );
        press_key(window, slint::platform::Key::Return);
        press_key(window, slint::platform::Key::Space);
        assert_eq!(
            window.get_button_clicked_count(),
            before,
            "the key channels refuse while disabled"
        );
    });
}

/// The click-through ceremony (r2 D34): with `click-through` the
/// click fires regardless of enablement — pointer and keys both —
/// while the disabled affordance still renders.
#[test]
fn g_click_through_fires_while_disabled() {
    run_probe(|window| {
        window.set_probe_button_enabled(false);
        window.set_probe_button_click_through(true);
        advance_probe_clock(0);

        let (x, y) = button_center(window);
        click(window, x, y);
        assert_eq!(
            window.get_button_clicked_count(),
            1,
            "the pointer channel fires through"
        );

        window.invoke_probe_request_button_focus();
        advance_probe_clock(0);
        press_key(window, slint::platform::Key::Return);
        press_key(window, slint::platform::Key::Space);
        assert_eq!(
            window.get_button_clicked_count(),
            3,
            "the key channels fire through too"
        );
    });
}

/// The autofocus half: `request-focus()` forwards to the internal
/// scope and the `focused` out property observes it (`DialogButton`'s
/// mount-focus seam rides this).
#[test]
fn g_focus_forwards_to_request_focus() {
    run_probe(|window| {
        assert!(!window.get_button_focused());
        window.invoke_probe_request_button_focus();
        advance_probe_clock(0);
        assert!(
            window.get_button_focused(),
            "request-focus lands on the internal scope"
        );
    });
}

// ---- W3: the CheckBox catalogue (plan §7 step 3; #953) ------------
// The state-less check anatomy: the model bit is the single source of
// truth, the toggle intent is the only emission, and the focusable
// flag carries the card's no-tab-stop posture.

fn check_center(window: &WidgetFrameworkProbeWindow) -> (f32, f32) {
    (
        window.get_check_x() + window.get_check_w() / 2.0,
        window.get_check_y() + window.get_check_h() / 2.0,
    )
}

/// State-less rendering: a pointer toggle only emits the intent — the
/// rendered check bit follows the model property alone (a local
/// checked state anywhere would flip the render before the model).
#[test]
fn g_check_renders_model_bit_statelessly() {
    run_probe(|window| {
        assert!(!window.get_check_shows_check(), "precondition: unchecked");
        let (x, y) = check_center(window);
        click(window, x, y);
        assert_eq!(
            window.get_check_toggled_count(),
            1,
            "the click emits toggled"
        );
        assert!(
            !window.get_check_shows_check(),
            "the render does not move until the model bit does"
        );

        window.set_probe_check_checked(true);
        advance_probe_clock(0);
        assert!(
            window.get_check_shows_check(),
            "the model push is the single writer of the render"
        );
        assert_eq!(
            window.get_check_toggled_count(),
            1,
            "no intent from a model push"
        );
    });
}

/// The keyboard and pointer channels land on the same `toggled` seam:
/// `Return` and `Space` on the tab-reachable box, then the click.
#[test]
fn g_check_keyboard_and_pointer_toggled() {
    run_probe(|window| {
        press_tab(window);
        press_tab(window);
        press_tab(window);
        advance_probe_clock(0);
        assert!(
            window.get_check_focused(),
            "three tabs land on the view-side box"
        );

        press_key(window, slint::platform::Key::Return);
        press_key(window, slint::platform::Key::Space);
        assert_eq!(window.get_check_toggled_count(), 2, "both keys toggle");

        let (x, y) = check_center(window);
        click(window, x, y);
        assert_eq!(
            window.get_check_toggled_count(),
            3,
            "the pointer toggles too"
        );
    });
}

/// The card posture: `focusable: false` removes the box from the tab
/// walk — after the view-side box, no synthetic tab ever lands on it.
#[test]
fn g_unfocusable_variant_is_no_tab_stop() {
    run_probe(|window| {
        press_tab(window);
        press_tab(window);
        press_tab(window);
        advance_probe_clock(0);
        assert!(
            window.get_check_focused(),
            "precondition: the first box holds focus"
        );
        press_tab(window);
        advance_probe_clock(0);
        assert!(
            !window.get_check2_focused(),
            "the unfocusable variant never takes the tab"
        );
    });
}

/// The out-property seams: `focused` and `hovered` are observable —
/// the exact surface the view-side facts mirroring and the card's
/// done-hover re-expression consume.
#[test]
fn g_focus_and_hover_are_observable() {
    run_probe(|window| {
        assert!(!window.get_check_focused() && !window.get_check_hovered());
        press_tab(window);
        press_tab(window);
        press_tab(window);
        advance_probe_clock(0);
        assert!(window.get_check_focused(), "focus rides the tab walk");

        let (x, y) = check_center(window);
        window
            .window()
            .dispatch_event(slint::platform::WindowEvent::PointerMoved {
                position: slint::LogicalPosition::new(x, y),
            });
        advance_probe_clock(0);
        assert!(
            window.get_check_hovered(),
            "hover is observable on the seam"
        );

        window
            .window()
            .dispatch_event(slint::platform::WindowEvent::PointerMoved {
                position: slint::LogicalPosition::new(1.0, 1.0),
            });
        advance_probe_clock(0);
        assert!(!window.get_check_hovered(), "leave clears the hover seam");
    });
}

// ---- W3: the ToggleStrip catalogue (plan §7 step 5; #953) ---------
// The strip is a thin composition over the check IconButton row: the
// slot geometry is the canonical square plus the strip's spacing, and
// a click reports the picked index while the checked render follows
// the pushed mask alone.

/// Clicking slot k reports index k — one `picked` intent per click,
/// the index identifying the slot (the weekday-toggled seam).
#[test]
fn g_strip_reports_picked_index() {
    run_probe(|window| {
        // The slot square is space-6 (32 px at the probe's base
        // scale) and the strip's spacing is space-1 (4 px).
        let slot = 32.0_f32;
        let spacing = 4.0_f32;
        for k in 0..3 {
            // The probe runs at base scale; the small loop index's
            // f32 conversion is exact by construction.
            #[allow(clippy::cast_precision_loss)]
            let x = window.get_strip_x() + (slot + spacing) * k as f32 + slot / 2.0;
            let y = window.get_strip_y() + slot / 2.0;
            click(window, x, y);
            assert_eq!(
                window.get_strip_picked_count(),
                k + 1,
                "one intent per click"
            );
            assert_eq!(
                window.get_strip_picked_index(),
                k,
                "the click names its slot"
            );
        }

        // The checked render follows the pushed mask alone (the
        // strip is as stateless as the box): the mask flip re-tones
        // the slots without any intent.
        window.set_probe_strip_flip(true);
        advance_probe_clock(0);
        assert_eq!(
            window.get_strip_picked_count(),
            3,
            "a mask push emits nothing"
        );
    });
}

/// #1465 (ruling 1 default): the founding state-toggle posture gates
/// the check glyph by the pushed bit — the unchecked slot renders the
/// empty 32 px square, the checked slot the check glyph — and the
/// strip's realized extents are invariant under the mask flip (the
/// empty-square law). A slot with a pushed semantic icon shows it in
/// BOTH states: those glyphs are identities, not state signals.
#[test]
fn g_strip_gates_the_check_glyph_by_the_checked_bit() {
    run_probe(|window| {
        // The founding mask (flip false): slot0 unchecked, slot1
        // checked.
        assert!(
            !window.get_strip_slot0_shows_icon(),
            "the unchecked slot renders the empty square"
        );
        assert!(
            window.get_strip_slot1_shows_icon(),
            "the checked slot renders the check glyph"
        );
        let (w, h) = (window.get_strip_w(), window.get_strip_h());

        // The mask flip re-gates the glyphs and moves nothing (the
        // slot geometry is the IconButton square plus the spacing).
        window.set_probe_strip_flip(true);
        advance_probe_clock(0);
        assert!(window.get_strip_slot0_shows_icon());
        assert!(!window.get_strip_slot1_shows_icon());
        assert_eq!(
            window.get_strip_w(),
            w,
            "the strip width is invariant under the mask flip"
        );
        assert_eq!(
            window.get_strip_h(),
            h,
            "the strip height is invariant under the mask flip"
        );

        // The mode-selector posture: a pushed semantic icon renders in
        // both states, on every slot.
        let icons = slint::VecModel::from(vec![
            IconKind::CalendarDays,
            IconKind::AlarmClock,
            IconKind::CalendarDays,
        ]);
        window.set_probe_strip_icons(slint::ModelRc::new(icons));
        window.set_probe_strip_flip(true);
        advance_probe_clock(0);
        assert!(
            window.get_strip_slot0_shows_icon()
                && window.get_strip_slot1_shows_icon()
                && window.get_strip_slot2_shows_icon(),
            "semantic icons render checked"
        );
        window.set_probe_strip_flip(false);
        advance_probe_clock(0);
        assert!(
            window.get_strip_slot0_shows_icon()
                && window.get_strip_slot1_shows_icon()
                && window.get_strip_slot2_shows_icon(),
            "semantic icons render unchecked too"
        );
    });
}

// ---- #1474: the SegmentedControl description seam ------------------
// The group description arms the tooltip only when non-empty (the
// blanket rule: defaulting call sites stay tip-less); hover never
// emits a pick nor moves the caller's selection.

fn seg_first_segment_center(window: &WidgetFrameworkProbeWindow) -> (f32, f32) {
    (
        window.get_seg_x() + window.get_seg_w() / 4.0,
        window.get_seg_y() + window.get_seg_h() / 2.0,
    )
}

fn hover(window: &WidgetFrameworkProbeWindow, x: f32, y: f32) {
    window
        .window()
        .dispatch_event(slint::platform::WindowEvent::PointerMoved {
            position: slint::LogicalPosition::new(x, y),
        });
    advance_probe_clock(0);
}

#[test]
fn g_segmented_control_arms_the_tooltip_only_with_a_description() {
    run_probe(|window| {
        let state = window.global::<TooltipState>();
        let (x, y) = seg_first_segment_center(window);

        // The default posture: empty description, no arm.
        hover(window, x, y);
        assert!(
            !state.get_pending(),
            "the tip-less default never arms the tooltip"
        );

        // The armed posture: a non-empty description arms on hover,
        // anchored to the hovered segment, without emitting a pick or
        // moving the selection (the selection is the caller's int).
        // Leave and re-enter first: the pointer is still inside the
        // control, and a `changed` arm needs a transition.
        window.set_probe_seg_description("picks the keymap preset".into());
        advance_probe_clock(0);
        hover(window, 1.0, 1.0);
        hover(window, x, y);
        assert!(state.get_pending(), "the description arms the tooltip");
        let picks = window.get_seg_picked_count();
        assert_eq!(picks, 0, "hover emits no pick");
        assert_eq!(window.get_seg_selected(), 0, "hover moves no selection");

        hover(window, 1.0, 1.0);
        assert!(!state.get_pending(), "leave disarms");
        assert_eq!(window.get_seg_picked_count(), picks);
    });
}

/// #1674 Step 2b (2026-12-13 Option 1 ruling): disabled `TextButton` labels
/// render in `Theme.text-secondary` for both `normal` and `cta` emphasis
/// (retiring the old `Theme.border` CTA disabled-label rule, whose dark
/// contrast on `Theme.surface` was 4.25:1).
#[test]
fn g_disabled_cta_text_button_label_uses_text_secondary() {
    run_probe(|window| {
        assert_ne!(
            window.get_theme_text_secondary(),
            window.get_theme_border(),
            "precondition: Theme.text-secondary and Theme.border are distinct tokens"
        );
        let expected_by_state = [
            (true, window.get_theme_text_primary()),
            (false, window.get_theme_text_secondary()),
        ];
        for emphasis in [TextButtonEmphasis::Normal, TextButtonEmphasis::Cta] {
            window.set_probe_button_emphasis(emphasis);
            for (enabled, expected) in expected_by_state {
                window.set_probe_button_enabled(enabled);
                advance_probe_clock(0);
                assert_eq!(
                    window.get_button_label_color(),
                    expected,
                    "TextButton ({emphasis:?}, enabled={enabled}) label ink must never use Theme.border"
                );
            }
        }
    });
}

/// #1674 Step 2b (2026-12-13 Option 1 ruling): disabled `SegmentedControl`
/// segments render their label in `Theme.text-secondary` (matching unselected
/// enabled segments and clearing AA Body >= 4.5:1 on both dark and light
/// `surface` and `surface-sunken`), while the selected segment stays
/// `Theme.text-primary`.
#[test]
fn g_disabled_segmented_control_label_uses_text_secondary() {
    run_probe(|window| {
        assert_ne!(
            window.get_theme_text_secondary(),
            window.get_theme_border(),
            "precondition: Theme.text-secondary and Theme.border are distinct tokens"
        );
        for (phase, seg_enabled) in [
            ("all enabled", None),
            ("slot 1 disabled", Some(vec![true, false])),
        ] {
            if let Some(flags) = seg_enabled {
                window.set_probe_seg_enabled(slint::ModelRc::new(slint::VecModel::from(flags)));
                advance_probe_clock(0);
            }
            assert_eq!(
                window.get_seg_label_color_0(),
                window.get_theme_text_primary(),
                "selected segment stays Theme.text-primary ({phase})"
            );
            assert_eq!(
                window.get_seg_label_color_1(),
                window.get_theme_text_secondary(),
                "unselected/disabled segment renders in Theme.text-secondary, never Theme.border ({phase})"
            );
        }
    });
}

/// #995 currently pins: the raw focus restoration across a
/// visibility toggle. A scope that held focus is disabled and its
/// panel hidden and re-shown — the recorded behavior of the testing
/// backend's restore is pinned verbatim (structural `has-focus`
/// reads only). Named as debt: an upstream i-slint fix flips this
/// loudly into a triage, not a regression.
#[test]
fn the_disabled_scope_raw_focus_restoration_currently_pins_the_recorded_behavior() {
    run_probe(|window| {
        window.invoke_probe_request_restore_focus();
        advance_probe_clock(0);
        assert!(
            window.get_restore_scope_focused(),
            "the scope holds raw focus while enabled"
        );
        // Disable, hide the panel, re-show it: the backend's restore
        // path runs against a now-disabled scope.
        window.set_restore_scope_disabled(true);
        advance_probe_clock(0);
        window.set_restore_panel_visible(false);
        advance_probe_clock(0);
        window.set_restore_panel_visible(true);
        advance_probe_clock(0);
        // The recorded quirk (observed 2026-11-20, i-slint 1.18.1):
        // the restore puts raw focus back onto the now-disabled scope
        // — `has-focus` reads true on an element the walk must never
        // enter. The widget-level gates (the enabled bit, the seam
        // write guard) hold the observable law; the invalidation/
        // exclusion fix belongs upstream (#954's chunk-17 focus
        // work), so this pins the debt instead of papering it.
        assert!(
            window.get_restore_scope_focused(),
            "the recorded restore lands raw focus on the disabled scope"
        );
    });
}

// ---- #700 PR #1881 review fixes: DialogButton sizing & role layout ----

fn rect_of(element: &support::driver::Element) -> support::atlas_dump::Rect {
    let pos = element.absolute_position();
    let size = element.size();
    support::atlas_dump::Rect {
        x: pos.x,
        y: pos.y,
        w: size.width,
        h: size.height,
    }
}

/// Reads all currently mounted `DialogButton::btn` rects sorted left-to-right.
fn dialog_button_rects(window: &WidgetFrameworkProbeWindow) -> Vec<support::atlas_dump::Rect> {
    let mut rects: Vec<_> = support::driver::find_all_by_id_on(window, "DialogButton::btn")
        .iter()
        .map(rect_of)
        .collect();
    rects.sort_by(|a, b| a.x.total_cmp(&b.x));
    rects
}

/// Every `ModalDialogHost` button border sits strictly inside the
/// dialog's inner border with >= 1 px clearance on all four sides (at
/// both 1.0 and 0.5 scale), stays contained inside `buttons-row` (no
/// vertical overflow), and clears `body` without overlap.
#[test]
fn g13_dialog_buttons_sit_strictly_inside_panel_inner_border_and_clear_body() {
    for scale in [1.0_f32, 0.5_f32] {
        run_probe(move |window| {
            window.set_probe_scale(scale);
            window
                .window()
                .set_size(slint::LogicalSize::new(1000.0, 900.0));
            window.set_probe_preferred_width(560.0 * scale);
            open_modal(window);

            let body = rect_of(
                support::driver::find_all_by_id_on(window, "ModalDialogHost::body")
                    .first()
                    .expect("ModalDialogHost::body mounts"),
            );
            let buttons_row = rect_of(
                support::driver::find_all_by_id_on(window, "ModalDialogHost::buttons-row")
                    .first()
                    .expect("ModalDialogHost::buttons-row mounts"),
            );
            let buttons = dialog_button_rects(window);
            assert_eq!(buttons.len(), 2, "two buttons mount at scale {scale}");

            let panel_x = window.get_panel_x();
            let panel_y = window.get_panel_y();
            let panel_w = window.get_modal_panel_width();
            let panel_h = window.get_modal_panel_height();
            let border = window.get_modal_panel_border_width();
            let inner_left = panel_x + border;
            let inner_right = panel_x + panel_w - border;
            let inner_top = panel_y + border;
            let inner_bottom = panel_y + panel_h - border;

            for (i, btn) in buttons.iter().enumerate() {
                assert!(
                    btn.x >= inner_left + 1.0,
                    "scale {scale} btn {i} left clearance: btn.x={} inner_left={inner_left}",
                    btn.x
                );
                assert!(
                    btn.x + btn.w <= inner_right - 1.0,
                    "scale {scale} btn {i} right clearance: btn.right={} inner_right={inner_right}",
                    btn.x + btn.w
                );
                assert!(
                    btn.y >= inner_top + 1.0,
                    "scale {scale} btn {i} top clearance: btn.y={} inner_top={inner_top}",
                    btn.y
                );
                assert!(
                    btn.y + btn.h <= inner_bottom - 1.0,
                    "scale {scale} btn {i} bottom clearance: btn.bottom={} inner_bottom={inner_bottom}",
                    btn.y + btn.h
                );
                assert!(
                    btn.y >= buttons_row.y - 0.01
                        && btn.y + btn.h <= buttons_row.y + buttons_row.h + 0.01,
                    "scale {scale} btn {i} stays inside buttons-row: btn=({},{}) row=({},{})",
                    btn.y,
                    btn.h,
                    buttons_row.y,
                    buttons_row.h
                );
                let gap = btn.y - (body.y + body.h);
                assert!(
                    gap >= 8.0 * scale - 0.01,
                    "scale {scale} btn {i} clears body by >= space-2: gap={gap}"
                );
            }
            close_modal(window);
        });
    }
}

fn assert_dismiss_left_confirm_right(
    window: &WidgetFrameworkProbeWindow,
    expected_left_index: i32,
    expected_right_index: i32,
) {
    let btns = dialog_button_rects(window);
    assert_eq!(btns.len(), 2);
    let (left, right) = (btns[0], btns[1]);
    let panel_x = window.get_panel_x();
    let panel_w = window.get_modal_panel_width();
    assert!(
        (left.x - (panel_x + 8.0)).abs() < 0.01,
        "dismiss button sits flush at left padding: left.x={} expected={}",
        left.x,
        panel_x + 8.0
    );
    assert!(
        ((right.x + right.w) - (panel_x + panel_w - 8.0)).abs() < 0.01,
        "confirm button sits flush at right padding: right.end={} expected={}",
        right.x + right.w,
        panel_x + panel_w - 8.0
    );
    assert!(
        right.x - (left.x + left.w) > 8.0,
        "spacer separates left dismiss and right confirm: left_end={} right_x={}",
        left.x + left.w,
        right.x
    );
    click(window, left.x + left.w / 2.0, left.y + left.h / 2.0);
    assert_eq!(
        window.get_invoked_index(),
        expected_left_index,
        "left click preserves dismiss model index"
    );
    click(window, right.x + right.w / 2.0, right.y + right.h / 2.0);
    assert_eq!(
        window.get_invoked_index(),
        expected_right_index,
        "right click preserves confirm model index"
    );
}

/// Dismiss-role buttons cluster on the left and accept/destructive
/// buttons cluster on the right, separated by the horizontal stretch
/// spacer, while preserving each button's original model index for
/// invocation, autofocus, and focus-slot observation regardless of
/// model order.
#[test]
fn g13_dismiss_clusters_left_and_confirm_right_preserving_indices() {
    run_probe(|window| {
        window
            .window()
            .set_size(slint::LogicalSize::new(1000.0, 900.0));
        window.set_probe_preferred_width(560.0);

        // Standard order: [Dismiss (0), Destructive (1)].
        let standard = vec![
            DialogButtonModel {
                label: "Cancel".into(),
                role: DialogButtonRole::Dismiss,
                enabled: true,
                autofocus: true,
            },
            DialogButtonModel {
                label: "Confirm remove".into(),
                role: DialogButtonRole::Destructive,
                enabled: true,
                autofocus: false,
            },
        ];
        window.set_probe_buttons(std::rc::Rc::new(slint::VecModel::from(standard)).into());
        window.set_probe_initial_focus_index(0);
        open_modal(window);
        assert_eq!(
            window.get_modal_focused_button(),
            0,
            "dismiss focuses at index 0"
        );
        assert_dismiss_left_confirm_right(window, 0, 1);
        close_modal(window);

        // Reversed model order: [Accept (0), Dismiss (1)].
        let reversed = vec![
            DialogButtonModel {
                label: "Save".into(),
                role: DialogButtonRole::Accept,
                enabled: true,
                autofocus: false,
            },
            DialogButtonModel {
                label: "Cancel".into(),
                role: DialogButtonRole::Dismiss,
                enabled: true,
                autofocus: true,
            },
        ];
        window.set_probe_buttons(std::rc::Rc::new(slint::VecModel::from(reversed)).into());
        window.set_probe_initial_focus_index(1);
        open_modal(window);
        assert_eq!(
            window.get_modal_focused_button(),
            1,
            "reversed dismiss keeps original focus-slot index 1"
        );
        assert_dismiss_left_confirm_right(window, 1, 0);
        close_modal(window);

        // Single accept button sits flush right (review-walk Step 1 shape).
        let single = vec![DialogButtonModel {
            label: "Next".into(),
            role: DialogButtonRole::Accept,
            enabled: true,
            autofocus: false,
        }];
        window.set_probe_buttons(std::rc::Rc::new(slint::VecModel::from(single)).into());
        window.set_probe_initial_focus_index(-1);
        open_modal(window);
        let btns = dialog_button_rects(window);
        assert_eq!(btns.len(), 1);
        let expected_right = window.get_panel_x() + window.get_modal_panel_width() - 8.0;
        assert!(
            ((btns[0].x + btns[0].w) - expected_right).abs() < 0.01,
            "single accept button sits flush right: end={}",
            btns[0].x + btns[0].w
        );
        close_modal(window);
    });
}

/// Long button labels widen past the 4*space-6 floor without clipping
/// or crossing the panel inner border across 0.5 / 1.0 / 3.0 scales.
#[test]
fn g13_long_dialog_button_labels_widen_without_escaping_panel_across_scales() {
    for scale in [0.5_f32, 1.0_f32, 3.0_f32] {
        run_probe(move |window| {
            window.set_probe_scale(scale);
            window
                .window()
                .set_size(slint::LogicalSize::new(1000.0 * scale, 900.0 * scale));
            window.set_probe_preferred_width(560.0 * scale);
            let buttons = vec![
                DialogButtonModel {
                    label: "Cancel".into(),
                    role: DialogButtonRole::Dismiss,
                    enabled: true,
                    autofocus: false,
                },
                DialogButtonModel {
                    label: "Confirm permanent unbind now".into(),
                    role: DialogButtonRole::Destructive,
                    enabled: true,
                    autofocus: false,
                },
            ];
            window.set_probe_buttons(std::rc::Rc::new(slint::VecModel::from(buttons)).into());
            open_modal(window);

            let btns = dialog_button_rects(window);
            assert_eq!(btns.len(), 2);
            let (left, right) = (btns[0], btns[1]);
            let border = window.get_modal_panel_border_width();
            let inner_left = window.get_panel_x() + border;
            let inner_right = window.get_panel_x() + window.get_modal_panel_width() - border;
            let inner_bottom = window.get_panel_y() + window.get_modal_panel_height() - border;

            assert!(
                right.w > 128.0 * scale,
                "scale {scale}: long label widens past 4*space-6 floor ({}), got {}",
                128.0 * scale,
                right.w
            );
            assert!(left.x >= inner_left + 1.0);
            assert!(right.x + right.w <= inner_right - 1.0);
            assert!(left.x + left.w + 8.0 * scale <= right.x + 0.01);
            assert!(right.y + right.h <= inner_bottom - 1.0);
            close_modal(window);
        });
    }
}

// ---- M2c stage 2 (#1708): the segmented control's ruled chrome -----
// One ring language (US-90/91/92): a continuous grey container ring
// around a sunken track, the segment row inset past the border, the
// selected fill painting `selection-fill` inside it, the blue focus
// ring just inside the selection while the grey ring stays visible.

/// The segmented control's `RadioStop` element for `label` (the a11y
/// address — the stop fills its segment rect, so its realized geometry
/// is the row-inset oracle; `is_radio_button` skips the sibling
/// `RoleText` label that shares the option text).
fn m2c_seg_radio(window: &WidgetFrameworkProbeWindow, label: &str) -> support::driver::Element {
    support::driver::find_all_by_label_on(window, label)
        .into_iter()
        .find(support::driver::Element::is_radio_button)
        .unwrap_or_else(|| panic!("the {label:?} segment's radio stop renders"))
}

/// The row-inset law (M2c §2.1): the realized segment row starts one
/// focus-ring-width inside the container's every edge, so each segment
/// — and the focus ring painted on its border — sits strictly inside
/// the grey ring, never over it. The first slot's exact realized
/// origin is the widget's own `segment-row-x` seam; the element rects
/// are asserted bounded inside the inset row (the child-box arithmetic
/// under a painted border is Slint's, not the law's).
fn m2c_assert_row_inset(window: &WidgetFrameworkProbeWindow, label: &str, what: &str) {
    let inset = window.get_theme_focus_ring_width();
    let radio = m2c_seg_radio(window, label);
    let pos = radio.absolute_position();
    let size = radio.size();
    let (gx, gy, gw, gh) = (
        window.get_seg_x(),
        window.get_seg_y(),
        window.get_seg_w(),
        window.get_seg_h(),
    );
    let near = |a: f32, b: f32| (a - b).abs() < 0.5;
    assert!(
        pos.x >= gx + inset - 0.5 && pos.x + size.width <= gx + gw - inset + 0.5,
        "{what}: the {label:?} segment's rect stays inside the inset row \
         (x {}..{}, row {}..{})",
        pos.x,
        pos.x + size.width,
        gx + inset,
        gx + gw - inset
    );
    assert!(
        pos.y >= gy + inset - 0.5 && pos.y + size.height <= gy + gh - inset + 0.5,
        "{what}: the {label:?} segment's rect stays inside the inset row vertically \
         (y {}..{}, row {}..{})",
        pos.y,
        pos.y + size.height,
        gy + inset,
        gy + gh - inset
    );
    // The exact realized inset origin (the widget's own seam): the
    // first slot starts one focus-ring-width past the container edge.
    assert!(
        near(
            m2c_seg_radio(window, "Left").absolute_position().x,
            gx + inset
        ),
        "{what}: the segment row starts one focus-ring-width inside the container's left edge \
         (x {}, expected {})",
        m2c_seg_radio(window, "Left").absolute_position().x,
        gx + inset
    );
}

/// US-90/S1 (M2c §2.1): at rest the control rings the sunken track
/// continuously, the selection paints `Theme.selection-fill` inside
/// the ring at `Theme.radius-inner`, the label tones flip
/// primary/secondary, and the segment row is inset past the border.
#[test]
fn us90_s1_segmented_rest_rings_track_and_selection_fills() {
    run_probe(|window| {
        // The container ring: 2px Theme.border at radius-small.
        assert_eq!(window.get_seg_border_color(), window.get_theme_border());
        assert_eq!(
            window.get_seg_border_width(),
            window.get_theme_focus_ring_width()
        );
        assert_eq!(
            window.get_seg_border_radius(),
            window.get_theme_radius_small()
        );
        // The inner-radius recipe on every segment fill (D-1).
        assert_eq!(
            window.get_seg_segment_radius(),
            window.get_theme_radius_inner()
        );
        // The track: the sunken step under the unselected segments.
        assert_eq!(
            window.get_seg_track_color(),
            window.get_theme_surface_sunken()
        );
        // The fills (the widget's own resolution): the selected slot
        // paints the selection anchor; the unselected slot shows the
        // track through.
        assert_eq!(
            window.get_seg_selected_fill(),
            window.get_theme_selection_fill()
        );
        assert_eq!(
            window.get_seg_unselected_fill(),
            slint::Color::from_argb_encoded(0),
            "the unselected slot paints nothing over the track at rest"
        );
        // The label tones (the #1674 seams): selected primary,
        // unselected secondary.
        assert_eq!(
            window.get_seg_label_color_0(),
            window.get_theme_text_primary()
        );
        assert_eq!(
            window.get_seg_label_color_1(),
            window.get_theme_text_secondary()
        );
        // The row-inset geometry, on the widget's own realized seam
        // and on the radio rects at rest.
        assert_eq!(window.get_seg_row_x(), window.get_theme_focus_ring_width());
        m2c_assert_row_inset(window, "Left", "US-90/S1 rest");
        m2c_assert_row_inset(window, "Right", "US-90/S1 rest");
    });
}

/// US-90/S3 (M2c §2.1, D-3): hovering an unselected segment washes
/// `Theme.surface-hover` over the track and lifts the label to the
/// primary tone — a cue visible on both palettes; unhover restores.
#[test]
fn us90_s3_unselected_hover_washes_and_lifts_label() {
    run_probe(|window| {
        // Slot 1's centre (the unselected segment).
        let x = window.get_seg_x() + 3.0 * window.get_seg_w() / 4.0;
        let y = window.get_seg_y() + window.get_seg_h() / 2.0;

        hover(window, x, y);
        // The fill wash rides the widget's own resolution.
        assert_eq!(
            window.get_seg_unselected_fill(),
            window.get_theme_surface_hover(),
            "US-90/S3: the hovered unselected slot washes surface-hover"
        );
        // The label lift.
        assert_eq!(
            window.get_seg_label_color_1(),
            window.get_theme_text_primary(),
            "US-90/S3: the hovered unselected label lifts to text-primary"
        );

        hover(window, 1.0, 1.0);
        assert_eq!(
            window.get_seg_unselected_fill(),
            slint::Color::from_argb_encoded(0),
            "US-90/S3: unhover restores the track"
        );
        assert_eq!(
            window.get_seg_label_color_1(),
            window.get_theme_text_secondary(),
            "US-90/S3: unhover restores the rest tone"
        );
    });
}

/// US-91/S1 (M2c §2.1, Q2): with a segment focused, the blue ring
/// paints on the inset segment rect — just inside the selection,
/// while the container's grey ring stays visible.
#[test]
fn us91_s1_focus_ring_sits_inside_with_grey_ring_visible() {
    run_probe(|window| {
        // Walk onto the control (bounded — the fixture's stop count
        // is finite); the mirror reports which slot holds focus.
        let mut walked = 0;
        while !window.get_seg_focus_active() && walked < 32 {
            press_tab(window);
            walked += 1;
        }
        assert!(
            window.get_seg_focus_active(),
            "the walk reaches a segment stop"
        );
        assert_eq!(
            window.get_seg_focused_slot(),
            0,
            "the walk lands on the first stop"
        );
        // The ring's realized facts (the widget's own gate): one
        // focus-ring-width wide, on the focused slot only.
        assert_eq!(
            window.get_seg_focus_border_width_0(),
            window.get_theme_focus_ring_width(),
            "US-91/S1: the focused slot's ring is one focus-ring-width wide"
        );
        assert_eq!(
            window.get_seg_focus_border_color_0(),
            window.get_semantic_focus_ring(),
            "US-91/S1: the focused slot's ring paints Semantic.focus-ring"
        );
        assert_eq!(
            window.get_seg_focus_border_width_1(),
            0.0,
            "US-91/S1: the unfocused slot paints no ring"
        );
        assert_eq!(
            window.get_seg_focus_border_color_1(),
            slint::Color::from_argb_encoded(0),
            "US-91/S1: the unfocused slot paints no ring colour"
        );
        // The container ring stays grey (never swapped for the focus
        // blue, never overpainted) over the sunken track, the inset is
        // invariant under focus, and the focused segment's rect — the
        // ring's paint rect — sits inside the grey ring.
        assert_eq!(
            window.get_seg_track_color(),
            window.get_theme_surface_sunken()
        );
        assert_eq!(
            window.get_seg_border_color(),
            window.get_theme_border(),
            "US-91/S1: the container's grey ring stays visible while a segment holds focus"
        );
        assert_eq!(window.get_seg_row_x(), window.get_theme_focus_ring_width());
        m2c_assert_row_inset(window, "Left", "US-91/S1 focused");
    });
}

// ---- M2c stage 3 (#1708): the ToggleStrip chips' ruled chrome ------
// The CheckBox grammar's outlined chips (Q3-B + the decided
// Q3-check): a 1px `Theme.border` rest outline, a 2px
// `Semantic.success` checked border, the checked glyph colourized
// `Semantic.success`, and the blue focus ring painting just inside
// the outline — the outline stays visible.

/// US-93/S1 (M2c §3.1, Q3-B): the chip outline follows the pushed bit
/// — the unchecked arm is one hairline-width of `Theme.border` around
/// the empty square (the #1465 gate), the checked arm one
/// focus-ring-width of `Semantic.success` — at `radius-small`, and
/// the glyph tone colourizes `Semantic.success` when checked (the
/// decided Q3-check; the paint half of US-93/S2). The paint tier of
/// the S2 story: the dispatch half is the journey suite's
/// `us93_s2_chip_toggle_paints_success_and_dispatches`.
#[test]
fn us93_s1_unchecked_chip_carries_rest_outline() {
    run_probe(|window| {
        // The founding mask (flip false): slot 1 checked, slots 0/2
        // unchecked.
        assert!(
            !window.get_strip_chip_checked_0() && !window.get_strip_chip_checked_2(),
            "the unchecked slots render"
        );
        assert!(
            window.get_strip_chip_checked_1(),
            "the checked slot renders"
        );
        // The unchecked arm: the hairline rest outline.
        assert_eq!(
            window.get_strip_chip_border_width_0(),
            window.get_theme_hairline_width(),
            "US-93/S1: the unchecked chip's outline is one hairline-width"
        );
        assert_eq!(
            window.get_strip_chip_border_color_0(),
            window.get_theme_border(),
            "US-93/S1: the unchecked chip's outline paints Theme.border"
        );
        assert_eq!(
            window.get_strip_chip_border_width_2(),
            window.get_theme_hairline_width(),
            "US-93/S1: every unchecked chip carries the rest outline"
        );
        assert_eq!(
            window.get_strip_chip_border_color_2(),
            window.get_theme_border(),
            "US-93/S1: every unchecked chip's outline paints Theme.border"
        );
        // The checked arm: the 2px success outline (the contrast the
        // rest outline is read against).
        assert_eq!(
            window.get_strip_chip_border_width_1(),
            window.get_theme_focus_ring_width(),
            "US-93/S1: the checked chip's outline is one focus-ring-width"
        );
        assert_eq!(
            window.get_strip_chip_border_color_1(),
            window.get_semantic_success(),
            "US-93/S1: the checked chip's outline paints Semantic.success"
        );
        // The corners: radius-small on the chip chrome.
        assert_eq!(
            window.get_strip_chip_radius(),
            window.get_theme_radius_small(),
            "US-93/S1: the chip outline rounds at radius-small"
        );
        // The empty square rides the same chrome (the #1465 gate):
        // the unchecked slot renders no glyph.
        assert!(
            !window.get_strip_slot2_shows_icon(),
            "US-93/S1: the unchecked slot stays the empty square"
        );
        // The decided Q3-check: the checked arm's glyph tone.
        assert_eq!(
            window.get_strip_slot1_tone(),
            Tone::Success,
            "US-93/S1: the checked chip's glyph tone is success (the Q3-check)"
        );
        assert_eq!(
            window.get_strip_slot0_tone(),
            Tone::Neutral,
            "US-93/S1: the unchecked chip's glyph tone stays neutral"
        );

        // The flip swaps the outline arms with the pushed bits — the
        // grammar reads the mask alone (the strip stays stateless).
        window.set_probe_strip_flip(true);
        advance_probe_clock(0);
        assert_eq!(
            window.get_strip_chip_border_width_0(),
            window.get_theme_focus_ring_width(),
            "US-93/S1: the flipped-on slot takes the checked outline width"
        );
        assert_eq!(
            window.get_strip_chip_border_color_0(),
            window.get_semantic_success(),
            "US-93/S1: the flipped-on slot takes the success outline"
        );
        assert_eq!(
            window.get_strip_chip_border_width_1(),
            window.get_theme_hairline_width(),
            "US-93/S1: the flipped-off slot restores the rest outline"
        );
        assert_eq!(
            window.get_strip_chip_border_color_1(),
            window.get_theme_border(),
            "US-93/S1: the flipped-off slot restores the grey outline"
        );
    });
}

/// US-93/S3 (M2c §3.1, the Q2 inside law on the chip): with a slot
/// focused, the blue ring paints just inside the chip outline — one
/// focus-ring-width of `Semantic.focus-ring` on the focused slot
/// only, its rect inset by exactly the outline's own width, and the
/// outline stays visible outside it (grey at rest, success when
/// checked).
#[test]
fn us93_s3_chip_focus_ring_inside_outline() {
    run_probe(|window| {
        // Walk onto the strip (the IconButton slots are tab stops;
        // bounded walk — the fixture's stop count is finite); the
        // mirror reports which slot holds focus.
        let mut walked = 0;
        while !window.get_strip_focus_active() && walked < 32 {
            press_tab(window);
            walked += 1;
        }
        assert!(
            window.get_strip_focus_active(),
            "the walk reaches a strip slot"
        );
        assert_eq!(
            window.get_strip_focused_slot(),
            0,
            "the walk lands on slot 0"
        );
        // The ring: one focus-ring-width of Semantic.focus-ring, on
        // the focused slot only.
        assert_eq!(
            window.get_strip_chip_focus_ring_width_0(),
            window.get_theme_focus_ring_width(),
            "US-93/S3: the focused slot's ring is one focus-ring-width"
        );
        assert_eq!(
            window.get_strip_chip_focus_ring_color_0(),
            window.get_semantic_focus_ring(),
            "US-93/S3: the focused slot's ring paints Semantic.focus-ring"
        );
        assert_eq!(
            window.get_strip_chip_focus_ring_width_1(),
            0.0,
            "US-93/S3: the unfocused slot paints no ring"
        );
        assert_eq!(
            window.get_strip_chip_focus_ring_color_1(),
            slint::Color::from_argb_encoded(0),
            "US-93/S3: the unfocused slot paints no ring colour"
        );
        // The outline stays visible outside the ring: the focused
        // (unchecked) slot still carries the hairline grey outline,
        // and the ring's rect insets by exactly that outline — just
        // inside, never replacing it.
        assert_eq!(
            window.get_strip_chip_border_width_0(),
            window.get_theme_hairline_width(),
            "US-93/S3: the rest outline stays visible under the ring"
        );
        assert_eq!(
            window.get_strip_chip_border_color_0(),
            window.get_theme_border(),
            "US-93/S3: the rest outline keeps its grey under the ring"
        );
        assert_eq!(
            window.get_strip_chip_focus_ring_inset_0(),
            window.get_strip_chip_border_width_0(),
            "US-93/S3: the ring's rect is inset by exactly the outline"
        );

        // The checked arm under focus: the success outline stays
        // visible and the inset follows the thicker arm — the ring
        // hugs whichever outline is present.
        window.set_probe_strip_flip(true);
        advance_probe_clock(0);
        assert_eq!(
            window.get_strip_chip_border_width_0(),
            window.get_theme_focus_ring_width(),
            "US-93/S3: the checked outline stays visible under the ring"
        );
        assert_eq!(
            window.get_strip_chip_border_color_0(),
            window.get_semantic_success(),
            "US-93/S3: the checked outline keeps its success colour under the ring"
        );
        assert_eq!(
            window.get_strip_chip_focus_ring_inset_0(),
            window.get_strip_chip_border_width_0(),
            "US-93/S3: the ring's inset follows the checked arm's width"
        );
    });
}

/// US-93/S4 (M2c §3.1): the icons posture renders the semantic glyph
/// in BOTH states inside the same chip chrome — the pushed icons gate
/// no outline, and the mask flip moves the outline arms without ever
/// gating the glyph (the mode-selector grammar, unchanged).
#[test]
fn us93_s4_mode_icons_render_in_both_states() {
    run_probe(|window| {
        let icons = slint::VecModel::from(vec![
            IconKind::CalendarDays,
            IconKind::AlarmClock,
            IconKind::CalendarDays,
        ]);
        window.set_probe_strip_icons(slint::ModelRc::new(icons));
        advance_probe_clock(0);
        // flip false: slot 1 checked, slots 0/2 unchecked — every
        // slot shows its semantic icon, and the chrome follows the
        // mask exactly as in the founding posture.
        assert!(
            window.get_strip_slot0_shows_icon()
                && window.get_strip_slot1_shows_icon()
                && window.get_strip_slot2_shows_icon(),
            "US-93/S4: the semantic icons render in the unchecked-arm state"
        );
        assert_eq!(
            window.get_strip_chip_border_width_0(),
            window.get_theme_hairline_width(),
            "US-93/S4: the icons posture keeps the rest outline on the unchecked slot"
        );
        assert_eq!(
            window.get_strip_chip_border_color_1(),
            window.get_semantic_success(),
            "US-93/S4: the icons posture keeps the checked outline on the checked slot"
        );

        // The flip: the outline arms swap, the icons never gate.
        window.set_probe_strip_flip(true);
        advance_probe_clock(0);
        assert!(
            window.get_strip_slot0_shows_icon()
                && window.get_strip_slot1_shows_icon()
                && window.get_strip_slot2_shows_icon(),
            "US-93/S4: the semantic icons render in the checked-arm state too"
        );
        assert_eq!(
            window.get_strip_chip_border_color_0(),
            window.get_semantic_success(),
            "US-93/S4: the flipped-on icon slot takes the success outline"
        );
        assert_eq!(
            window.get_strip_chip_border_width_1(),
            window.get_theme_hairline_width(),
            "US-93/S4: the flipped-off icon slot takes the rest outline"
        );
    });
}

// ---- M2c stage-3 amendment (operator ruling, 2026-12-14) -----------
// The short visible labels: a per-slot short name rendered in FRONT
// of the chip while the accessible name stays the (long) option —
// the recur weekday strip's grammar (Mon..Sun beside the chips).

/// US-93/S5 (M2c stage-3 amendment): with `short-labels` pushed, each
/// slot renders its short visible text in FRONT of the chip — the
/// label element leads the chip's own box — while the chip button's
/// accessible name stays the long option (no a11y regression) and the
/// founding/labelled postures are unchanged when the list is empty.
#[test]
fn us93_s5_short_labels_render_in_front_and_keep_long_a11y_names() {
    run_probe(|window| {
        // The default posture: no short labels — the resolution stays
        // empty and the founding render is unchanged.
        assert_eq!(
            window.get_strip_short_label_0(),
            "",
            "US-93/S5: the default posture renders no short label"
        );

        // Push the short names: the resolution hands each slot its
        // short text.
        let shorts = slint::VecModel::from(vec![
            slint::SharedString::from("Aj"),
            slint::SharedString::from("Bj"),
            slint::SharedString::from("Cj"),
        ]);
        window.set_probe_strip_short_labels(slint::ModelRc::new(shorts));
        advance_probe_clock(0);
        assert_eq!(
            window.get_strip_short_label_0(),
            "Aj",
            "US-93/S5: slot 0 resolves its pushed short label"
        );
        assert_eq!(
            window.get_strip_short_label_2(),
            "Cj",
            "US-93/S5: slot 2 resolves its pushed short label"
        );

        // The leading label renders as its own static text element,
        // positioned IN FRONT of the chip (its rect leads the chip
        // button's rect), while the chip button's accessible name
        // stays the long option — both addressed through the a11y
        // tree (the labels' typed presence, the geometry law).
        let label = support::driver::find_all_by_label_on(window, "Bj")
            .into_iter()
            .next()
            .unwrap_or_else(|| panic!("US-93/S5: the slot-1 short label renders"));
        // The label's a11y role stays static text — never a button, so
        // it neither toggles on click nor joins the focus walk (the
        // display-only law; the labelled posture's trailing labels
        // share the grammar).
        assert!(
            !label.is_accessible_button(),
            "US-93/S5: the short label carries no button role (display-only)"
        );
        let chip = support::driver::find_all_by_label_on(window, "Two")
            .into_iter()
            .find(support::driver::Element::is_accessible_button)
            .unwrap_or_else(|| panic!("US-93/S5: the slot-1 chip keeps its long a11y name"));
        assert!(
            label.absolute_position().x + label.size().width <= chip.absolute_position().x + 0.5,
            "US-93/S5: the short label leads its chip (label {:?} ends at {}, chip starts at {})",
            "Bj",
            label.absolute_position().x + label.size().width,
            chip.absolute_position().x
        );
        assert!(
            (label.absolute_position().y - chip.absolute_position().y).abs() < 1.0,
            "US-93/S5: the short label rides the chip's row (no label-above layout)"
        );
    });
}

// -- The border posture pins (Decision 26.4, #1867; UX plan US-1 AC-1)
//
// Typed reads of the realized `border-width`/`border-color` off the
// mounted `TextButton` (the `seg-border-*` seam idiom — the bindings
// evaluate on read, no renderer) against the `theme-border` /
// `semantic-focus-ring` / `theme-focus-ring-width` seams: the
// widget-state law, no pixel or text assertions. The normal+regular
// rest pin is the ruling's evidence (RED before the arm change: width
// 0, focus-ring colour); the others pin the postures the ruling
// freezes — cta/compact always-on, disabled borderless at rest, the
// hover/focus lift unchanged.

fn assert_rest_ring(window: &WidgetFrameworkProbeWindow, context: &str) {
    assert_eq!(
        window.get_button_border_width(),
        window.get_theme_focus_ring_width(),
        "{context}: the border width is the always-on focus-ring-width token"
    );
    assert_eq!(
        window.get_button_border_color(),
        window.get_theme_border(),
        "{context}: the at-rest border colour is Theme.border (the sheet's drawing)"
    );
}

fn assert_borderless(window: &WidgetFrameworkProbeWindow, context: &str) {
    assert_eq!(
        window.get_button_border_width(),
        0.0,
        "{context}: no border paints"
    );
}

fn assert_lift_colour(window: &WidgetFrameworkProbeWindow, context: &str) {
    assert_eq!(
        window.get_button_border_color(),
        window.get_semantic_focus_ring(),
        "{context}: the hover/focus lift keeps the focus-ring colour"
    );
}

#[test]
fn the_normal_regular_text_button_paints_its_border_at_rest() {
    run_probe(|window| {
        advance_probe_clock(0);
        assert!(
            !window.get_button_focused(),
            "precondition: the rest state holds no focus"
        );
        assert_rest_ring(window, "normal regular at rest");
    });
}

#[test]
fn the_disabled_normal_button_keeps_the_borderless_rest_posture() {
    run_probe(|window| {
        window.set_probe_button_enabled(false);
        advance_probe_clock(0);
        assert_borderless(window, "disabled normal at rest (R-1: not pressable)");
    });
}

#[test]
fn the_normal_hover_lift_stays_the_focus_ring_colour() {
    run_probe(|window| {
        advance_probe_clock(0);
        let (x, y) = button_center(window);
        window
            .window()
            .dispatch_event(slint::platform::WindowEvent::PointerMoved {
                position: slint::LogicalPosition::new(x, y),
            });
        advance_probe_clock(0);
        assert_eq!(
            window.get_button_border_width(),
            window.get_theme_focus_ring_width(),
            "normal hovered: the border width is the focus-ring-width token"
        );
        assert_lift_colour(window, "normal hovered");
    });
}

#[test]
fn the_normal_focus_lift_stays_the_focus_ring_colour() {
    run_probe(|window| {
        window.invoke_probe_request_button_focus();
        advance_probe_clock(0);
        assert!(
            window.get_button_focused(),
            "precondition: the button holds focus"
        );
        assert_eq!(
            window.get_button_border_width(),
            window.get_theme_focus_ring_width(),
            "normal focused: the border width is the focus-ring-width token"
        );
        assert_lift_colour(window, "normal focused");
    });
}

#[test]
fn the_cta_posture_is_unchanged() {
    run_probe(|window| {
        window.set_probe_button_emphasis(TextButtonEmphasis::Cta);
        advance_probe_clock(0);
        assert_rest_ring(window, "cta at rest");

        window.set_probe_button_enabled(false);
        advance_probe_clock(0);
        assert_eq!(
            window.get_button_border_width(),
            window.get_theme_focus_ring_width(),
            "cta disabled: the always-on border width survives (existing law)"
        );
        assert_eq!(
            window.get_button_border_color(),
            window.get_theme_border(),
            "cta disabled: the border stays Theme.border (existing law)"
        );
    });
}

#[test]
fn the_compact_posture_is_unchanged() {
    run_probe(|window| {
        window.set_probe_button_size(TextButtonSize::Compact);
        advance_probe_clock(0);
        assert_eq!(
            window.get_button_border_width(),
            window.get_theme_focus_ring_width(),
            "compact at rest: the always-on border width (existing law)"
        );
        assert_lift_colour(
            window,
            "compact at rest (the existing focus-ring rest colour)",
        );
    });
}

/// (#2204): a regular `TextButton`'s min-width carries the horizontal
/// inset — the always-on rest border (Decision 26.4) must not sit
/// against the label ink. The pin reads the min-width law off the
/// `button-min-width` seam (§3b): the absolutely positioned mount
/// fills the window (§2b clause iii — measured 1024), so realized
/// width is not the law's oracle; the realized-inset proof is the
/// golden ledger (§7). The label's preferred width rides
/// the #1674-style observation seam.
#[test]
fn the_content_sized_regular_button_carries_its_horizontal_inset() {
    run_probe(|window| {
        advance_probe_clock(0);
        let inset = 2.0 * window.get_theme_space_2();
        let label = window.get_button_label_preferred_width();
        let width = window.get_button_min_width();
        assert!(
            width + 0.5 >= label + inset,
            "the regular button's min-width ({width}) must carry the \
             horizontal inset ({inset}) over its label ({label})"
        );
    });
}

/// (#2204): the inset is posture-independent — disabling a regular
/// button (the settings rows' `busy` gates) must not change its
/// width, or every enable/disable toggle would shift the row. The
/// pin reads the same `button-min-width` seam; it is a green-
/// MECHANISM pin: green before the fix, after the fix and through
/// the bite-proof (the min-width binding carries no `enabled`
/// term) — never present it as a RED.
#[test]
fn the_regular_button_width_does_not_jump_on_disable() {
    run_probe(|window| {
        advance_probe_clock(0);
        let enabled_width = window.get_button_min_width();
        window.set_probe_button_enabled(false);
        advance_probe_clock(0);
        assert_eq!(
            window.get_button_min_width(),
            enabled_width,
            "the disabled regular button keeps the enabled width (no layout jump on toggle)"
        );
    });
}
