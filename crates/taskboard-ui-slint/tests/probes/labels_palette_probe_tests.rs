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
