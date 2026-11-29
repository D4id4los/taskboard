// SPDX-License-Identifier: AGPL-3.0-only

//! The labels-palette geometry probe (labels-palette dispatch chunk
//! 2, the #1598 verifier): the REAL `AppWindow` on the shared testing
//! backend — the dialog host's width law is the subject, so the probe
//! mounts the real window over the golden fixture and opens the
//! create form at the narrowest reachable viewport. The typed
//! geometry oracle: the palette grid's rect stays inside the labels
//! panel's inner right edge (the #1598 overflow defect's pinned
//! negation — the old hand-rolled 27-cell row's 656 px min content
//! overflowed every dialog width). No pixel/text oracles.

use crate::support;

use support::driver::{DriverOptions, JourneyDriver as _, SlintDriver};
use support::fixture;
use support::harness::Harness;

use taskboard_ui_slint::UiSettings;

/// The grid tab stop's accessible address (an element address, never
/// assertion text).
const GRID_LABEL: &str = "Label colour palette";
/// The labels panel's accessible address (the overlay's region
/// label; the disambiguation against the header caption is by width —
/// the region spans the dialog).
const PANEL_LABEL: &str = "Labels";
/// The picker pair's accessible addresses (the widget's slider roles;
/// element addresses, never assertion text).
const SV_LABEL: &str = "Shade";
const HUE_LABEL: &str = "Hue";

/// The panel's `VerticalLayout` padding token at base-scale 1 (the
/// probe-tier literal convention).
const PADDING: f32 = 8.0;

/// US-40/S3 (AC-4, W-5) — at the smallest reachable dialog width the
/// grid stays inside the panel: with the form open at a 300 px
/// viewport (below the 376 px regime — the dialog bottoms at its 280
/// px floor, inner 264 px, §2.5's narrowest posture) the grid's right
/// edge sits at or inside the panel's inner right edge, and its left
/// edge at or inside the inner left edge — nothing clips or renders
/// off-panel.
#[test]
fn us40_s3_grid_stays_inside_the_panel_at_min_width() {
    let (_fx, state) = fixture::golden_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |driver: &mut SlintDriver| {
            let mut harness = Harness::mount_on_driver_no_escape_with_settings(
                std::mem::take(driver),
                state,
                UiSettings::default(),
            );
            // The labels dialog mounts over the board (the R-1 ruling's
            // row-set composition — no Today surface hosts label
            // editing), so the probe escapes the desktop Today default
            // like the board-level journeys do.
            harness
                .handle
                .dispatch_action(taskboard_ui_slint::actions::ActionId::NavFocusBoard);
            harness.driver.advance_time(0);
            let window = harness.handle.window();
            window.invoke_labels_manage_asked();
            harness.driver.advance_time(0);
            window.invoke_labels_overlay_add_requested();
            harness.driver.advance_time(0);
            // The narrowest reachable posture: the dialog host's width
            // law bottoms out here (viewport < 2·space-2 + 280).
            harness.driver.set_window_size(300, 800);
            harness.driver.advance_time(0);

            let grid = harness
                .driver
                .find_by_label(GRID_LABEL)
                .expect("the palette grid is mounted with the form open");
            let grid_pos = grid.absolute_position();
            let grid_size = grid.size();

            // The panel region: the widest "Labels" addressable element
            // (the region spans the dialog; the header caption does not).
            let panel = harness
                .driver
                .find_all_by_label(PANEL_LABEL)
                .into_iter()
                .max_by(|a, b| a.size().width.total_cmp(&b.size().width))
                .expect("the labels panel region is addressable");
            let panel_pos = panel.absolute_position();
            let panel_size = panel.size();

            // The panel's inner edges: the VerticalLayout's space-2
            // (8 logical px) padding at base-scale 1 (the probe-tier
            // literal convention).
            let inner_left = panel_pos.x + PADDING;
            let inner_right = panel_pos.x + panel_size.width - PADDING;
            let grid_right = grid_pos.x + grid_size.width;
            assert!(
                grid_right <= inner_right,
                "the grid's right edge ({grid_right}) must stay inside the \
                 panel's inner right edge ({inner_right}) — the #1598 overflow"
            );
            assert!(
                grid_pos.x >= inner_left,
                "the grid's left edge ({}) must stay inside the panel's \
                 inner left edge ({inner_left})",
                grid_pos.x
            );
        },
    );
}

/// US-40/S4 (AC-5, W-7) — at the default (reachable) dialog width the
/// palette is FULL, not merely inside (`us40_s3`'s invariant): the
/// grid's tab stop reads its complete 32 px lattice (9 columns ×
/// 32 px + 8 gaps × 4 px = 320 px), the SV tone area and the hue bar
/// each span the dialog body's inner width (360 px dialog minus the
/// 2 × 8 px padding = 344 px), the bands carry their token heights
/// (64 px / 24 px), and the bar sits below the area (the accepted
/// ruling). Focus-seam rects only — the #1023-safe geometry read.
#[test]
#[allow(clippy::float_cmp)] // exact token facts are the point
fn us40_s4_grid_and_picker_fill_the_dialog_body() {
    // The base-scale-1 token arithmetic (the probe-tier literal
    // convention, chunk-2 D-3): 9 × space-6 + 8 × space-1 (the grid's
    // full lattice); the pair's realizable inner width = 360
    // (menu-max) − 2 × space-2 (the host body padding) − 2 × space-2
    // (the panel's own padding); the pair's space-8 / space-5 bands.
    const LATTICE: f32 = 320.0;
    const BAND_INNER: f32 = 328.0;
    const SV_HEIGHT: f32 = 64.0;
    const BAR_HEIGHT: f32 = 24.0;

    let (_fx, state) = fixture::golden_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |driver: &mut SlintDriver| {
            let mut harness = Harness::mount_on_driver_no_escape_with_settings(
                std::mem::take(driver),
                state,
                UiSettings::default(),
            );
            harness
                .handle
                .dispatch_action(taskboard_ui_slint::actions::ActionId::NavFocusBoard);
            harness.driver.advance_time(0);
            let window = harness.handle.window();
            window.invoke_labels_manage_asked();
            harness.driver.advance_time(0);
            window.invoke_labels_overlay_add_requested();
            harness.driver.advance_time(0);
            // A reachable desktop posture (the app window's minimum is
            // 480 px; this pins the default wide dialog, not the
            // unreachable sub-376 px compression regime).
            harness.driver.set_window_size(1024, 800);
            harness.driver.advance_time(0);

            let grid_rect = focus_stop(&mut harness, GRID_LABEL);
            let sv_rect = focus_stop(&mut harness, SV_LABEL);
            let bar_rect = focus_stop(&mut harness, HUE_LABEL);
            // A floor, never a ceiling: the scope may stretch past the
            // lattice; the lattice itself must FIT at the full cells.
            assert!(
                grid_rect.2 >= LATTICE,
                "the grid lattice fits at the full 32 px cells ({})",
                grid_rect.2
            );
            assert_eq!(grid_rect.3, 104.0, "the grid is the full 3-row lattice");
            assert_eq!(
                sv_rect.2, BAND_INNER,
                "the SV band spans the body's inner width"
            );
            assert_eq!(sv_rect.3, SV_HEIGHT, "the SV band is the space-8 band");
            assert_eq!(
                bar_rect.2, BAND_INNER,
                "the hue bar spans the body's inner width"
            );
            assert_eq!(bar_rect.3, BAR_HEIGHT, "the hue bar is the space-5 band");
            assert!(
                bar_rect.1 > sv_rect.1,
                "the hue bar sits below the SV area (the accepted ruling)"
            );
        },
    );
}

/// Walks Tab (bounded loop) until the addressed stop holds focus and
/// returns its settled window-space rect (the journeys' `focus_stop`
/// shape, probe-tier copy — the harness types differ).
fn focus_stop(harness: &mut Harness, address: &str) -> (f32, f32, f32, f32) {
    use taskboard_ui_slint::keymap::stroke;
    for _ in 0..24 {
        harness.stroke(stroke::parse("Tab").expect("Tab parses"));
        harness.driver.advance_time(0);
        if harness.driver.focused_label().as_deref() == Some(address) {
            let mut previous: Option<(f32, f32, f32, f32)> = None;
            let mut stable = 0;
            for _ in 0..64 {
                harness.driver.advance_time(0);
                let current = harness.driver.focused_rect();
                #[allow(clippy::float_cmp)] // exact quiescence contract
                if current.is_some() && current == previous {
                    stable += 1;
                } else {
                    stable = 0;
                }
                previous = current;
                if stable >= 3 {
                    return previous.expect("a settled rect");
                }
            }
            panic!("the {address:?} rect settles within the deadline");
        }
    }
    panic!("the {address:?} stop is reachable as a tab stop");
}
