// SPDX-License-Identifier: AGPL-3.0-only

//! The menu-shell probe suite (round-9 W6, plan §4 G-1..G-3): the
//! `MenuRow` anatomy contract, the `MenuShell` chrome + height cap,
//! and the `AnchorMirror` publish edges. Every assertion is a typed root
//! seam, a debug-info element query, or a structural relation — no
//! text assertions, no clocks (AGENTS §5).

use crate::support;

use support::driver::{DriverOptions, advance_probe_clock, find_all_by_id_on, find_by_label_on};

include!(concat!(env!("OUT_DIR"), "/menu_shell_probe.rs"));

fn run_probe(job: impl FnOnce(&MenuShellProbe) + Send + 'static) {
    support::driver::run(
        DriverOptions {
            headless_renderer: false,
        },
        move |_driver| {
            let window = MenuShellProbe::new().expect("the probe window instantiates");
            window.show().expect("show on the testing platform");
            job(&window);
        },
    );
}

/// Forces the testing backend's geometry pass so the realized rects
/// are current (the widget-framework probe's recorded idiom).
fn settle(window: &MenuShellProbe) {
    advance_probe_clock(0);
    window
        .window()
        .dispatch_event(slint::platform::WindowEvent::PointerMoved {
            // The bottom edge: never on a probe row (a (1,1) park
            // would engage the top row's hover and pollute the
            // counters).
            position: slint::LogicalPosition::new(1.0, 99999.0),
        });
    advance_probe_clock(0);
}

/// Dispatches a synthetic left click at the window coordinates (the
/// labeled-value-row probe's recorded dispatch pattern): the mock
/// platform delivers the click on the tick between press and
/// release.
fn dispatch_press_at(
    window: &MenuShellProbe,
    x: f32,
    y: f32,
    button: slint::platform::PointerEventButton,
) {
    use slint::platform::WindowEvent;
    let p = slint::LogicalPosition::new(x, y);
    window
        .window()
        .dispatch_event(WindowEvent::PointerMoved { position: p });
    advance_probe_clock(1);
    window.window().dispatch_event(WindowEvent::PointerPressed {
        position: p,
        button,
    });
    advance_probe_clock(1);
}

fn click_at(window: &MenuShellProbe, x: f32, y: f32) {
    use slint::platform::PointerEventButton;
    dispatch_press_at(window, x, y, PointerEventButton::Left);
    window
        .window()
        .dispatch_event(slint::platform::WindowEvent::PointerReleased {
            position: slint::LogicalPosition::new(x, y),
            button: PointerEventButton::Left,
        });
    advance_probe_clock(1);
}

/// Dispatches a right-button press (the context seam's down half —
/// the row's `pointer-event` arm acts on the press, not the release).
fn right_press_at(window: &MenuShellProbe, x: f32, y: f32) {
    dispatch_press_at(window, x, y, slint::platform::PointerEventButton::Right);
}

// ---- G-1: MenuRow anatomy -------------------------------------------

/// The hover union: moving over the row arms `hovered` with the
/// row's realized window-space rect (the tooltip trigger's payload)
/// and leaving reports `unhovered` — the tooltip-outlives-row
/// contract. The background itself rides `highlighted` only (the
/// consumer's union binding), so a bare hover does not paint.
#[test]
fn the_row_hover_reports_the_rect_and_leaving_reports_unhovered() {
    run_probe(|window| {
        settle(window);
        assert_eq!(
            window.get_plain_row_background(),
            slint::Color::from_argb_encoded(0)
        );
        let (x, y, w, h) = (
            window.get_plain_row_x(),
            window.get_plain_row_y(),
            window.get_plain_row_width(),
            window.get_plain_row_height(),
        );
        window
            .window()
            .dispatch_event(slint::platform::WindowEvent::PointerMoved {
                position: slint::LogicalPosition::new(x + w / 2.0, y + h / 2.0),
            });
        // The changed-callback pass is synchronous with the event
        // (the dropdown probe's recorded delivery law).
        assert!(window.get_plain_row_hovered(), "the row reports its hover");
        assert!(!window.get_plain_row_highlighted());
        // The payload is the row's realized rect (the tooltip arms on
        // exactly today's shape).
        assert_eq!(window.get_plain_hovered_count(), 1);
        assert_eq!(window.get_plain_hover_x(), x);
        assert_eq!(window.get_plain_hover_y(), y);
        assert_eq!(window.get_plain_hover_width(), w);
        assert_eq!(window.get_plain_hover_height(), h);
        // Leaving the row reports the unhover (the tooltip dies).
        window
            .window()
            .dispatch_event(slint::platform::WindowEvent::PointerMoved {
                // Park off-surface: (1,1) is on the top probe row.
                position: slint::LogicalPosition::new(1.0, 99999.0),
            });
        assert_eq!(window.get_plain_unhovered_count(), 1);
        assert!(!window.get_plain_row_hovered());
    });
}

/// The `highlighted` driver paints the hover-union background: the
/// consumer's union binding (`self.hovered || ladder match`) is the
/// only input.
#[test]
fn the_highlighted_driver_paints_the_hover_background() {
    run_probe(|window| {
        settle(window);
        window.set_plain_row_highlight_driver(true);
        settle(window);
        assert_eq!(
            window.get_plain_row_background(),
            window.get_theme_surface_hover()
        );
        window.set_plain_row_highlight_driver(false);
        settle(window);
        assert_eq!(
            window.get_plain_row_background(),
            slint::Color::from_argb_encoded(0)
        );
    });
}

/// The click invokes (the pointer path) and the right-button press
/// routes the context seam with the pointer position in logical
/// pixels (the flyout rows' (/1px) conversion, verbatim).
#[test]
fn the_row_routes_invoked_and_context_edges() {
    run_probe(|window| {
        settle(window);
        let (x, y) = (window.get_plain_row_x(), window.get_plain_row_y());
        let (cx, cy) = (x + 8.0, y + 8.0);
        click_at(window, cx, cy);
        settle(window);
        assert_eq!(window.get_plain_invoked_count(), 1);
        right_press_at(window, cx, cy);
        settle(window);
        assert_eq!(window.get_plain_context_count(), 1);
        // The payload is the pointer position (the /1px conversion);
        // the comparison stays in the payload's integer space.
        #[allow(
            clippy::cast_precision_loss,
            clippy::cast_possible_truncation,
            clippy::similar_names
        )]
        let (press_x, press_y) = (cx as i32, cy as i32);
        assert_eq!(window.get_plain_context_x(), press_x);
        assert_eq!(window.get_plain_context_y(), press_y);
    });
}

/// The disabled law: the touch is dead (a click never invokes) and
/// hover cannot engage (`has-hover` needs an enabled `TouchArea`).
#[test]
fn the_disabled_row_never_invokes_and_never_hovers() {
    run_probe(|window| {
        settle(window);
        // The disabled row sits second in the probe column: one
        // space-6 row pitch below the plain row.
        let y = window.get_plain_row_y() + window.get_plain_row_height();
        click_at(window, window.get_plain_row_x() + 8.0, y + 8.0);
        settle(window);
        assert_eq!(window.get_disabled_invoked_count(), 0);
        assert!(!window.get_disabled_row_hoverable());
    });
}

/// The check glyph renders only where `selected` is pushed (the
/// dropdown class's law — menus pass nothing, D-12's glyph scope).
#[test]
fn the_check_glyph_is_selected_only() {
    run_probe(|window| {
        settle(window);
        let glyphs = find_all_by_id_on(window, "MenuRow::check-glyph");
        assert_eq!(glyphs.len(), 1, "the one selected row's glyph");
    });
}

/// The submenu chevron mounts only on `submenu` rows, and the
/// leading slot follows the busy-over-glyph precedence with the
/// collapse law (menus carry no slot at all).
#[test]
fn the_chevron_and_leading_slot_follow_their_laws() {
    run_probe(|window| {
        settle(window);
        let chevrons = find_all_by_id_on(window, "MenuRow::submenu-chevron");
        assert_eq!(chevrons.len(), 1, "the plain row's chevron");
        // The busy row carries the dot, never the glyph; the glyph
        // row carries the indicator; the plain row carries neither.
        let dots = find_all_by_id_on(window, "MenuRow::busy-dot");
        assert_eq!(dots.len(), 1, "the busy row's pulse dot");
        let glyph_icons = find_all_by_id_on(window, "MenuRow::leading-glyph-icon");
        assert_eq!(glyph_icons.len(), 1, "the glyph row's indicator");
    });
}

/// The a11y posture: the button-role row carries its accessible
/// label and default action (the driver finds and invokes it — the
/// action menu's surface); the list-item rows' posture is the
/// instantiation's declaration (not re-asserted here — the flyout
/// journeys cover it at the mount).
#[test]
fn the_button_row_carries_the_accessible_label_and_default_action() {
    run_probe(|window| {
        settle(window);
        let row = find_by_label_on(window, "Plain probe row").expect("the button row mounts");
        row.invoke_default_action();
        settle(window);
        assert_eq!(window.get_plain_invoked_count(), 1);
    });
}

/// The flyout row's height law: one space-6 pitch (the consumer's
/// pin — the action menu's rows stay content-sized).
#[test]
fn the_flyout_row_is_one_space_six_pitch() {
    run_probe(|window| {
        settle(window);
        assert_eq!(window.get_list_row_height(), window.get_theme_space_6());
    });
}

// ---- G-2: MenuShell chrome + cap ------------------------------------

/// The chrome: raised surface, focus-ring border, the consumer's
/// corner radius, clip, and the drop shadow (the flyouts' exact
/// paint).
#[test]
fn the_shell_paints_the_flyout_chrome() {
    run_probe(|window| {
        settle(window);
        assert_eq!(
            window.get_shell_background(),
            window.get_theme_surface_raised()
        );
        assert_eq!(
            window.get_shell_border_width(),
            window.get_theme_focus_ring_width()
        );
        assert_eq!(window.get_shell_radius(), window.get_theme_radius_small());
        assert!(window.get_shell_clips());
        // The drop shadow's blur is not a readable seam on the
        // testing backend (the getter reflects no value) — the
        // shadow's identity evidence is the verbatim chrome move plus
        // the flyout goldens, not a typed read here.
    });
}

/// The height cap: below the six-row threshold the shell hugs the
/// row count; at and above it the cap pins at space-6·6.
#[test]
fn the_shell_caps_at_six_rows() {
    run_probe(|window| {
        settle(window);
        let row = window.get_theme_space_6();
        // Below: 3 rows → 3·space-6.
        window.set_shell_row_count(3);
        settle(window);
        assert_eq!(window.get_shell_height(), row * 3.0);
        // At: 6 rows → 6·space-6 (the cap boundary).
        window.set_shell_row_count(6);
        settle(window);
        assert_eq!(window.get_shell_height(), row * 6.0);
        // Above: 9 rows → still 6·space-6.
        window.set_shell_row_count(9);
        settle(window);
        assert_eq!(window.get_shell_height(), row * 6.0);
    });
}

// ---- US-94: the one-ring language (#1708 stage 4) --------------------

/// US-94/S4 (W-17, Q4/Q6): the shell's panel ring is the GREY
/// `Theme.border` — the flyout family's panel chrome (`DropdownFlyout`
/// and `QuickListFlyout` inherit it). RED until the re-point: the
/// pre-round shell wore the permanent focus-blue.
#[test]
fn us94_s4_shell_panel_ring_is_grey() {
    run_probe(|window| {
        settle(window);
        assert_eq!(
            window.get_shell_border_color(),
            window.get_theme_border(),
            "the panel ring is the grey border token"
        );
    });
}

/// US-94/S5 (W-18, D-4): the highlighted (cursor) row carries the
/// 2px blue focus border OVER the unchanged hover fill — the kept Q4
/// mapping. RED until the edit: the pre-round row had no border at
/// all. The un-highlighted row carries no border (the cursor is the
/// only blue on the panel).
#[test]
fn us94_s5_cursor_row_carries_blue_border_over_hover_fill() {
    run_probe(|window| {
        settle(window);
        window.set_plain_row_highlight_driver(true);
        settle(window);
        assert_eq!(
            window.get_plain_row_border_width(),
            window.get_theme_focus_ring_width(),
            "the cursor row's border is the ring width"
        );
        assert_eq!(
            window.get_plain_row_border_color(),
            window.get_semantic_focus_ring(),
            "the cursor row's border is the blue focus token"
        );
        assert_eq!(
            window.get_plain_row_background(),
            window.get_theme_surface_hover(),
            "the hover fill stays under the cursor border"
        );
        window.set_plain_row_highlight_driver(false);
        settle(window);
        assert_eq!(
            window.get_plain_row_border_width(),
            0.0,
            "the un-highlighted row carries no border"
        );
    });
}

// ---- G-3: AnchorMirror edges ----------------------------------------

/// The publish edges: `published` fires once on init with the bound
/// rect (the mount-time publish), and on every source change (the
/// keep-alive contract) with the full four-tuple.
#[test]
fn the_mirror_publishes_on_init_and_on_every_source_change() {
    run_probe(|window| {
        settle(window);
        // Init: one publish with the initial binding values.
        assert_eq!(window.get_mirror_publish_count(), 1);
        assert_eq!(window.get_mirror_last_x(), window.get_mirror_source_x());
        assert_eq!(window.get_mirror_last_y(), window.get_mirror_source_y());
        assert_eq!(
            window.get_mirror_last_width(),
            window.get_mirror_source_width()
        );
        assert_eq!(
            window.get_mirror_last_height(),
            window.get_mirror_source_height()
        );
        // Each source change re-publishes the full rect (the value
        // rides the token arithmetic: one space-6 step per change).
        let step = window.get_theme_space_6();
        window.set_mirror_source_x(window.get_mirror_source_x() + step);
        settle(window);
        assert_eq!(window.get_mirror_publish_count(), 2);
        assert_eq!(window.get_mirror_last_x(), window.get_mirror_source_x());
        window.set_mirror_source_height(window.get_mirror_source_height() + step);
        settle(window);
        assert_eq!(window.get_mirror_publish_count(), 3);
        assert_eq!(
            window.get_mirror_last_height(),
            window.get_mirror_source_height()
        );
    });
}

// ---- G-4: the host-law fixtures (the two D-9 mounts) -----------------

/// The track-entries mount law on the host: for arbitrary anchors the
/// host's placed rect equals the old hand mount's exact expressions —
/// below when it fits, flipped above near the floor, clamped when the
/// anchor hangs off the edge (plan §4 G-4, the flip probe's oracle).
#[test]
fn the_track_law_on_the_host_equals_the_old_expressions() {
    run_probe(|window| {
        settle(window);
        window.set_track_host_open(true);
        settle(window);
        // Below fits (anchor high).
        window.set_law_anchor_x(100.0);
        window.set_law_anchor_y(60.0);
        window.set_law_floor(600.0);
        settle(window);
        assert!(!window.get_law_track_flipped());
        assert_eq!(window.get_law_track_x(), window.get_law_track_old_x());
        assert_eq!(window.get_law_track_y(), window.get_law_track_old_y());
        // Near the floor: the flip leg.
        window.set_law_anchor_y(520.0);
        window.set_law_floor(600.0);
        settle(window);
        assert!(window.get_law_track_flipped());
        assert_eq!(window.get_law_track_x(), window.get_law_track_old_x());
        assert_eq!(window.get_law_track_y(), window.get_law_track_old_y());
        // The anchor hangs off the right edge: the clamp leg.
        window.set_law_anchor_y(60.0);
        window.set_law_anchor_x(window.get_probe_width() + 50.0);
        settle(window);
        assert_eq!(window.get_law_track_x(), window.get_law_track_old_x());
        assert_eq!(window.get_law_track_y(), window.get_law_track_old_y());
    });
}

/// The board color strip's mount law on the host: pinned below (no
/// flip leg), the same x clamp, the y clamp against the window
/// bottom.
#[test]
fn the_strip_law_on_the_host_equals_the_old_expressions() {
    run_probe(|window| {
        settle(window);
        window.set_strip_host_open(true);
        settle(window);
        assert_eq!(window.get_law_strip_x(), window.get_law_strip_old_x());
        assert_eq!(window.get_law_strip_y(), window.get_law_strip_old_y());
        // The anchor near the window bottom: the clamp leg keeps the
        // strip inside.
        window.set_strip_anchor_y(window.get_probe_height() - 20.0);
        settle(window);
        assert_eq!(window.get_law_strip_x(), window.get_law_strip_old_x());
        assert_eq!(window.get_law_strip_y(), window.get_law_strip_old_y());
    });
}

/// The dismissal layer routing per arm: an outside click routes the
/// mount's dismissal seam; a click on the panel's non-interactive
/// area is absorbed (the host's dead-space law) — the hand backdrops'
/// exact routing, one layer per arm.
#[test]
fn the_host_layers_route_outside_clicks_and_absorb_panel_clicks() {
    run_probe(|window| {
        settle(window);
        // Arm one family at a time: the later sibling's underlay
        // would otherwise shadow the earlier one's (the stacked
        // overlay grammar); the hosts default closed so the row
        // fixtures above stay hit-testable.
        window.set_strip_host_open(false);
        window.set_track_host_open(true);
        settle(window);
        // Outside: the top-left corner is under the track host's
        // underlay (the panel sits at the anchor, rightward).
        click_at(window, 2.0, 2.0);
        settle(window);
        assert_eq!(window.get_track_dismiss_count(), 1);
        // The panel's own blank area absorbs (no dismissal from the
        // click that lands inside the panel rect).
        let (px, py, pw, ph) = (
            window.get_law_track_x(),
            window.get_law_track_y(),
            window.get_law_track_width(),
            window.get_law_track_height(),
        );
        click_at(window, px + pw / 2.0, py + ph / 2.0);
        settle(window);
        assert_eq!(window.get_track_dismiss_count(), 1);
        // The strip's own underlay routes its seam once it is the
        // armed family.
        window.set_track_host_open(false);
        window.set_strip_host_open(true);
        window.set_strip_anchor_x(window.get_probe_width() - 260.0);
        settle(window);
        click_at(window, 2.0, window.get_probe_height() / 2.0);
        settle(window);
        assert_eq!(window.get_strip_dismiss_count(), 1);
    });
}

// ---- US-1 (#1689): ActionMenu full-bleed hit coverage & disabled hover ----

/// US-1/S1 (#1689): clicking near the left/right edges of `ActionMenu` or
/// on the seam between two adjacent rows invokes the target row with zero
/// dead-band misses.
#[test]
fn us1_s1_action_menu_full_bleed_hit_coverage() {
    run_probe(|window| {
        let entries = slint::ModelRc::new(slint::VecModel::from(vec![
            MenuEntryModel {
                action: "act.first".into(),
                label: "First row".into(),
                description: "First".into(),
                enabled: true,
                hint: slint::ModelRc::default(),
                submenu: false,
                check_state: 0,
                has_swatch: false,
                swatch: slint::Color::from_argb_u8(0, 0, 0, 0),
            },
            MenuEntryModel {
                action: "act.second".into(),
                label: "Second row".into(),
                description: "Second".into(),
                enabled: true,
                hint: slint::ModelRc::default(),
                submenu: false,
                check_state: 0,
                has_swatch: false,
                swatch: slint::Color::from_argb_u8(0, 0, 0, 0),
            },
        ]));
        window.set_action_menu_entries(entries);
        window.set_action_menu_open(true);
        settle(window);

        let mx = window.get_action_menu_x();
        let my = window.get_action_menu_y();
        let mw = window.get_action_menu_width();
        let mh = window.get_action_menu_height();
        let row_h = mh / 2.0;

        // Left outer edge of row 0 (1px inside panel left border).
        click_at(window, mx + 1.0, my + 2.0);
        settle(window);
        assert_eq!(window.get_action_menu_invoke_count(), 1);
        assert_eq!(window.get_action_menu_last_invoked(), 0);

        // Right outer edge of row 0 (1px inside panel right border).
        click_at(window, mx + mw - 1.0, my + row_h - 1.0);
        settle(window);
        assert_eq!(window.get_action_menu_invoke_count(), 2);
        assert_eq!(window.get_action_menu_last_invoked(), 0);

        // Top edge of row 1 (immediately across the seam from row 0).
        click_at(window, mx + 1.0, my + row_h + 1.0);
        settle(window);
        assert_eq!(window.get_action_menu_invoke_count(), 3);
        assert_eq!(window.get_action_menu_last_invoked(), 1);

        // Bottom-right outer edge of row 1.
        click_at(window, mx + mw - 1.0, my + mh - 1.0);
        settle(window);
        assert_eq!(window.get_action_menu_invoke_count(), 4);
        assert_eq!(window.get_action_menu_last_invoked(), 1);
    });
}

/// US-1/S2 (#1689): hovering a disabled `MenuRow` engages `hover-now`
/// (allowing tooltip/feedback), while clicking it is a no-op.
#[test]
fn us1_s2_disabled_menu_row_hover_without_invoke() {
    run_probe(|window| {
        settle(window);
        let x = window.get_plain_row_x() + 8.0;
        let y = window.get_plain_row_y() + window.get_plain_row_height() + 8.0;
        window
            .window()
            .dispatch_event(slint::platform::WindowEvent::PointerMoved {
                position: slint::LogicalPosition::new(x, y),
            });
        advance_probe_clock(1);
        assert!(
            window.get_disabled_row_hoverable(),
            "disabled MenuRow must allow hover for tooltip/feedback"
        );
        click_at(window, x, y);
        assert_eq!(
            window.get_disabled_invoked_count(),
            0,
            "clicking a disabled MenuRow must be a no-op"
        );
    });
}

// ---- T6: the D-M3 physical-grab probe (#870 stage A's evidence) -----

/// Dispatches one raw key press through the window's real delivery
/// path (the journey driver's injection shape, scoped to the probe).
fn dispatch_key_press(window: &MenuShellProbe, key: &str) {
    window
        .window()
        .dispatch_event(slint::platform::WindowEvent::KeyPressed {
            text: slint::SharedString::from(key),
        });
}

/// `#870` stage A's U-1 evidence: the D-M3 grab (the ui-r8 US-3/W-3
/// attempt — an init grab plus a nonce re-grab onto a menu row scope,
/// removed in round-9 chunk 17) against the hosted-mount grammar on
/// the null platform. The probe mounts the host fresh (the grab fires
/// in the mount frame), settles the layout, and delivers one raw key.
///
/// The LAW assertion: the root capture ALWAYS sees the key — the
/// capture tunnel visits the focused item's ancestors (§5.1), so a
/// physically focused row inside the key scope never dead-ends the
/// single key path. A zero capture count would be the D-M3 dead-end
/// reproduced on the hosted mount — the finding that routes back to
/// the operator (this assert fails loudly; it is never weakened).
/// The grab's stickiness is recorded, not judged: either outcome
/// feeds #870's residual ruling.
///
/// Recorded outcome (2026-12-04, this box, the null platform): the
/// probe PASSES — the capture receives the raw key with the grab
/// armed (observed with and without the root scope's init focus), so
/// the D-M3 dead-end does NOT reproduce on the hosted-mount grammar
/// and the #870 residual shrinks per the M3b menu key-scope plan's
/// stage-A step 2 (close-as-resolved is the firming recommendation).
#[test]
fn the_dm3_grab_never_dead_ends_the_root_capture_on_the_hosted_mount() {
    run_probe(|window| {
        window.set_grab_host_open(true);
        settle(window);
        let grab_stuck = window.get_grab_row_focused();

        dispatch_key_press(window, "j");
        advance_probe_clock(0);
        let capture_saw = window.get_grab_capture_count();
        let row_saw = window.get_grab_row_key_count();

        assert!(
            capture_saw >= 1,
            "the raw key never reached the root capture with the D-M3 \
             grab armed (grab stuck: {grab_stuck}, row's own handler \
             saw: {row_saw}) — the #870 dead-end reproduces on the \
             hosted-mount grammar"
        );
    });
}
