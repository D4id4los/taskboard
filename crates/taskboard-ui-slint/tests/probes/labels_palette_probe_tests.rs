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
use support::harness::{Harness, focus_stop};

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

/// Inserts a label fixture on `board` (live or tombstoned) for the
/// labels-overlay and task-view probes.
fn seed_label(
    state: &mut taskboard_domain::AppState,
    board: taskboard_domain::BoardId,
    title: &str,
    deleted: bool,
) -> taskboard_domain::LabelId {
    let id = taskboard_domain::LabelId::from_uuid(uuid::Uuid::now_v7());
    let epoch = taskboard_domain::BoardClocks::epoch();
    state.labels.insert(
        id,
        taskboard_domain::Label {
            id,
            remote: None,
            board,
            title: title.into(),
            color: taskboard_domain::Color::new("31cc7c"),
            deleted,
            clocks: taskboard_domain::LabelClocks {
                title: epoch,
                color: epoch,
                deleted: epoch,
            },
            authors: taskboard_domain::entities::LabelAuthors::default(),
            remote_seen: None,
        },
    );
    id
}

/// #1691: hover-only row `TouchArea`s must sit before the content
/// layout holding `IconButton`s so a physical click at a button's
/// center reaches the button instead of being swallowed by the row
/// hover area. Exercises both the live roster row (edit button) and
/// the deleted-label row (restore button).
#[test]
fn hover_row_touch_area_does_not_swallow_roster_and_restore_button_clicks() {
    let (_fx, mut state) = fixture::golden_state();
    let board = *state.boards.keys().next().expect("fixture board");
    let _live_id = seed_label(&mut state, board, "urgent", false);
    let buried_id = seed_label(&mut state, board, "buried", true);
    state.roster.tombstoned_labels = vec![taskboard_domain::RestoreRow {
        id: buried_id,
        name: "buried".into(),
    }];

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
            harness.driver.set_window_size(1024, 800);
            harness.driver.advance_time(0);
            harness.handle.window().invoke_labels_manage_asked();
            harness.driver.advance_time(0);

            // Roster row edit button: physical click at its center
            // opens the edit form rather than being swallowed by
            // `row-touch`.
            let edit_btn = harness
                .driver
                .find_by_label("Edit label urgent")
                .expect("the roster edit button is mounted");
            let (ex, ey) = support::driver::centre(&edit_btn);
            harness.driver.click_at(ex, ey);
            harness.driver.advance_time(0);
            assert!(
                harness.handle.window().get_label_overlay_form_open(),
                "clicking the center of the roster edit button must open the edit form"
            );
            harness
                .handle
                .window()
                .invoke_labels_overlay_form_cancelled();
            harness.driver.advance_time(0);
            assert!(!harness.handle.window().get_label_overlay_form_open());

            // Deleted-label row restore button: physical click at its
            // center arms the restore strip rather than being
            // swallowed by `deleted-touch`.
            let restore_btn = harness
                .driver
                .find_by_label("Restore label buried")
                .expect("the deleted-label restore button is mounted");
            let (rx, ry) = support::driver::centre(&restore_btn);
            harness.driver.click_at(rx, ry);
            harness.driver.advance_time(0);
            assert_eq!(
                harness
                    .handle
                    .window()
                    .get_label_overlay_restore_armed_index(),
                0,
                "clicking the center of the deleted-label restore button must arm restore"
            );
        },
    );
}

/// #1704: applied-label chips on the task detail view must bind
/// `text: chip.title` (not render swatch-only with empty text).
#[test]
fn applied_label_chip_on_task_view_binds_the_label_title() {
    let (fx, mut state) = fixture::golden_state();
    let board = *state.boards.keys().next().expect("fixture board");
    let label_id = seed_label(&mut state, board, "production", false);
    let task_id = fx.task0;
    let task = state.tasks.get_mut(&task_id).expect("task present");
    task.label_memberships.insert(
        label_id,
        taskboard_domain::entities::MembershipState::Added {
            at: taskboard_domain::BoardClocks::epoch(),
        },
    );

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
            harness
                .handle
                .dispatch_action(taskboard_ui_slint::actions::ActionId::NavNextItem);
            harness.driver.advance_time(0);
            harness
                .handle
                .dispatch_action(taskboard_ui_slint::actions::ActionId::TaskEdit);
            harness.driver.advance_time(0);
            assert_eq!(
                harness.handle.window().get_current_view(),
                taskboard_ui_slint::View::TaskDetail,
                "precondition: TaskDetail view is mounted"
            );
            harness.driver.set_window_size(1000, 800);
            harness.driver.advance_time(0);

            assert!(
                harness.driver.find_by_label("production").is_some(),
                "the applied-label chip on TaskView must bind text: chip.title"
            );
        },
    );
}

/// US-5/S1 (#1445): typing a valid hex colour with < 3:1 contrast against
/// the card surface sets `label_overlay_colour_low_contrast` and mounts
/// the shared assembly's caption
/// (`ColourPickerAssembly::low-contrast-warning`) while keeping form
/// commit enabled (non-blocking); a high-contrast colour clears the
/// warning.
#[test]
fn us5_s1_labels_low_contrast_warning_non_blocking() {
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
            harness.handle.window().invoke_labels_manage_asked();
            harness.driver.advance_time(0);
            harness
                .handle
                .window()
                .invoke_labels_overlay_add_requested();
            harness.driver.advance_time(0);

            // Low-contrast dark colour against #262a35 card surface (< 3:1).
            harness
                .handle
                .window()
                .invoke_labels_overlay_colour_edited("2a2e39".into());
            harness.driver.advance_time(0);
            assert!(
                harness.handle.window().get_label_overlay_colour_valid(),
                "low-contrast hex is still valid (non-blocking)"
            );
            assert!(
                harness
                    .handle
                    .window()
                    .get_label_overlay_colour_low_contrast(),
                "low-contrast flag must engage below 3:1"
            );
            assert!(
                !harness
                    .driver
                    .find_all_by_id("ColourPickerAssembly::low-contrast-warning")
                    .is_empty(),
                "warning caption must mount for low-contrast colour"
            );

            // High-contrast bright colour clears the warning.
            harness
                .handle
                .window()
                .invoke_labels_overlay_colour_edited("31cc7c".into());
            harness.driver.advance_time(0);
            assert!(
                !harness
                    .handle
                    .window()
                    .get_label_overlay_colour_low_contrast(),
                "high-contrast colour must clear low-contrast flag"
            );
            assert!(
                harness
                    .driver
                    .find_all_by_id("ColourPickerAssembly::low-contrast-warning")
                    .is_empty(),
                "warning caption must unmount for high-contrast colour"
            );
        },
    );
}

/// #1445 light-theme parity: surface-contrast warning evaluates against the
/// active theme's `Theme.surface-raised` (`#eef0f2` in light theme), so
/// near-white colours warn and dark colours clear.
#[test]
fn labels_low_contrast_warning_tracks_active_light_theme_surface() {
    let (_fx, state) = fixture::golden_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |driver: &mut SlintDriver| {
            let mut harness = Harness::mount_on_driver_no_escape_with_settings(
                std::mem::take(driver),
                state,
                UiSettings {
                    theme: taskboard_ui_slint::palette::ThemeName::LIGHT,
                    ..UiSettings::default()
                },
            );
            harness
                .handle
                .dispatch_action(taskboard_ui_slint::actions::ActionId::NavFocusBoard);
            harness.driver.advance_time(0);
            harness.handle.window().invoke_labels_manage_asked();
            harness.driver.advance_time(0);
            harness
                .handle
                .window()
                .invoke_labels_overlay_add_requested();
            harness.driver.advance_time(0);

            // Near-white on light surface (#eef0f2) has < 3:1 contrast.
            harness
                .handle
                .window()
                .invoke_labels_overlay_colour_edited("f5f5f5".into());
            harness.driver.advance_time(0);
            assert!(
                harness
                    .handle
                    .window()
                    .get_label_overlay_colour_low_contrast(),
                "near-white colour must warn on light theme"
            );

            // Dark slate has high contrast on light surface (#eef0f2).
            harness
                .handle
                .window()
                .invoke_labels_overlay_colour_edited("262a35".into());
            harness.driver.advance_time(0);
            assert!(
                !harness
                    .handle
                    .window()
                    .get_label_overlay_colour_low_contrast(),
                "dark colour must clear low-contrast warning on light theme"
            );
        },
    );
}
