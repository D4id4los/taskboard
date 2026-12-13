// SPDX-License-Identifier: AGPL-3.0-only

//! Lowest-layer structural geometry probes for `CascadeConfirm` mounted
//! inside `ModalDialogHost` (#700 PR #1881 operator review fixes):
//! panel-budget discipline on overflowing lists, button clearance inside
//! the dialog border, vertical separation between the board list and the
//! button row, `Badge` primitive usage, and scrollbar gutter clearance.

use crate::support;

use slint::ComponentHandle as _;
use support::atlas_dump::Rect;
use support::driver::{Element, advance_probe_clock, find_all_by_id_on};

include!(concat!(env!("OUT_DIR"), "/cascade_confirm_probe.rs"));

fn run_probe(job: impl FnOnce(&CascadeConfirmProbeWindow) + Send + 'static) {
    support::driver::run(
        support::driver::DriverOptions {
            headless_renderer: false,
        },
        move |_driver| {
            let window =
                CascadeConfirmProbeWindow::new().expect("the cascade probe window instantiates");
            window.show().expect("show on the testing platform");
            job(&window);
        },
    );
}

fn settle(window: &CascadeConfirmProbeWindow) {
    advance_probe_clock(0);
    window
        .window()
        .dispatch_event(slint::platform::WindowEvent::PointerMoved {
            position: slint::LogicalPosition::new(1.0, 1.0),
        });
    advance_probe_clock(0);
    advance_probe_clock(0);
}

fn rect_of(element: &Element) -> Rect {
    let pos = element.absolute_position();
    let size = element.size();
    Rect {
        x: pos.x,
        y: pos.y,
        w: size.width,
        h: size.height,
    }
}

fn cascade_buttons() -> slint::ModelRc<DialogButtonModel> {
    std::rc::Rc::new(slint::VecModel::from(vec![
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
    ]))
    .into()
}

fn make_boards(count: usize) -> slint::ModelRc<CascadeBoardRow> {
    let mut rows = Vec::with_capacity(count);
    for i in 0..count {
        let title = match i {
            1 => "Pantry inventory and seasonal restock — consolidated shopping lists, vendor contacts, and the shelving audit across all three storage rooms".to_owned(),
            3 => "Second rider with a moderately long descriptive title for wrap checking".to_owned(),
            _ => format!("Board {i}"),
        };
        let connector = if i % 3 == 0 { "files" } else { "nextcloud" };
        rows.push(CascadeBoardRow {
            title: title.into(),
            connector: connector.into(),
        });
    }
    std::rc::Rc::new(slint::VecModel::from(rows)).into()
}

fn button_rects(window: &CascadeConfirmProbeWindow) -> Vec<Rect> {
    let mut rects: Vec<_> = find_all_by_id_on(window, "DialogButton::btn")
        .iter()
        .map(rect_of)
        .collect();
    rects.sort_by(|a, b| a.x.total_cmp(&b.x));
    rects
}

fn assert_buttons_inside_panel(window: &CascadeConfirmProbeWindow, buttons: &[Rect], scale: f32) {
    let panel_x = window.get_panel_x();
    let panel_y = window.get_panel_y();
    let panel_w = window.get_panel_w();
    let panel_h = window.get_panel_h();
    let border = window.get_panel_border_width();
    for (i, btn) in buttons.iter().enumerate() {
        assert!(
            btn.x >= panel_x + border + 1.0,
            "scale {scale} btn {i} left clearance: btn.x={} inner_left={}",
            btn.x,
            panel_x + border
        );
        assert!(
            btn.x + btn.w <= panel_x + panel_w - border - 1.0,
            "scale {scale} btn {i} right clearance: btn.right={} inner_right={}",
            btn.x + btn.w,
            panel_x + panel_w - border
        );
        assert!(
            btn.y >= panel_y + border + 1.0,
            "scale {scale} btn {i} top clearance"
        );
        assert!(
            btn.y + btn.h <= panel_y + panel_h - border - 1.0,
            "scale {scale} btn {i} bottom clearance: btn_bottom={} inner_bottom={}",
            btn.y + btn.h,
            panel_y + panel_h - border
        );
    }
}

/// An overflowing 22-board `CascadeConfirm` respects the host's panel
/// cap at both 1.0 and 0.5 scale: buttons stay strictly inside the
/// dialog's inner border with >= 1 px clearance, the list clears the
/// buttons by at least `Theme.space-2`, Dismiss sits left and Confirm
/// sits right, every row uses the `Badge` primitive, and when the scroll
/// indicator mounts it never overlaps any connector `Badge`.
#[test]
fn cascade_confirm_overflowing_list_respects_budget_clears_buttons_and_scrollbar() {
    for scale in [1.0_f32, 0.5_f32] {
        run_probe(move |window| {
            window.set_probe_scale(scale);
            window
                .window()
                .set_size(slint::LogicalSize::new(1000.0, 900.0));
            window.set_probe_model(CascadeConfirmModel {
                account: "alice @ https://nextcloud.example".into(),
                boards: make_boards(22),
                buttons: cascade_buttons(),
                initial_focus_index: 0,
            });
            settle(window);

            let cap = window.get_viewport_floor() - 2.0 * 16.0 * scale;
            let panel_h = window.get_panel_h();
            assert!(
                panel_h <= cap + 0.01,
                "scale {scale}: panel height {panel_h} stays within cap {cap}"
            );

            let buttons = button_rects(window);
            assert_eq!(buttons.len(), 2, "two dialog buttons mount");
            let (left, right) = (buttons[0], buttons[1]);
            assert!(
                left.x + left.w + 8.0 * scale < right.x,
                "scale {scale}: dismiss sits left and confirm right: left_end={} right_x={}",
                left.x + left.w,
                right.x
            );
            assert_buttons_inside_panel(window, &buttons, scale);

            let list_well = rect_of(
                find_all_by_id_on(window, "CascadeConfirm::list-well")
                    .first()
                    .expect("CascadeConfirm::list-well mounts"),
            );
            let list_gap = left.y - (list_well.y + list_well.h);
            assert!(
                list_gap >= 8.0 * scale - 0.01,
                "scale {scale}: clear vertical gap between list and buttons: gap={list_gap}"
            );

            let badges = find_all_by_id_on(window, "BoardRow::connector-badge");
            assert!(
                !badges.is_empty(),
                "scale {scale}: visible board rows mount Badge primitives"
            );
            for badge in &badges {
                assert_eq!(
                    badge.type_name().as_deref(),
                    Some("Badge"),
                    "connector chip uses the Badge widget"
                );
            }

            // At 1.0 scale in 1000x900, 22 boards overflow the capped
            // viewport (so fewer than 22 rows are visible at once) and
            // the scroll indicator must mount strictly right of every
            // visible Badge. At 0.5 scale all 22 fit without scrolling.
            if (scale - 1.0).abs() < 0.01 {
                assert!(
                    badges.len() < 22,
                    "scale 1.0: 22-board list overflows and clips inside flick (visible={})",
                    badges.len()
                );
                let indicator = rect_of(
                    find_all_by_id_on(window, "CascadeConfirm::scroll-indicator")
                        .first()
                        .expect("overflowing list mounts the scroll indicator"),
                );
                for (i, badge) in badges.iter().enumerate() {
                    let b = rect_of(badge);
                    assert!(
                        b.x + b.w <= indicator.x - 1.0,
                        "badge {i} clears scroll indicator: badge_right={} indicator_x={}",
                        b.x + b.w,
                        indicator.x
                    );
                }
            } else {
                assert_eq!(
                    badges.len(),
                    22,
                    "scale {scale}: all 22 board rows fit visible without clipping"
                );
                assert!(
                    find_all_by_id_on(window, "CascadeConfirm::scroll-indicator").is_empty(),
                    "scale {scale}: non-overflowing list omits the scroll indicator"
                );
            }
        });
    }
}

/// A short 2-board `CascadeConfirm` hugs its content (below panel cap),
/// clears buttons cleanly, mounts `Badge` primitives, and omits the
/// scroll indicator.
#[test]
fn cascade_confirm_short_list_hugs_content_uses_badge_and_omits_scrollbar() {
    run_probe(|window| {
        window.set_probe_scale(1.0);
        window
            .window()
            .set_size(slint::LogicalSize::new(1000.0, 900.0));
        window.set_probe_model(CascadeConfirmModel {
            account: "alice @ https://nextcloud.example".into(),
            boards: make_boards(2),
            buttons: cascade_buttons(),
            initial_focus_index: 0,
        });
        settle(window);

        let cap = window.get_viewport_floor() - 32.0;
        let panel_y = window.get_panel_y();
        let panel_h = window.get_panel_h();
        let border = window.get_panel_border_width();
        assert!(panel_h < cap, "short list hugs content below cap");

        let buttons = button_rects(window);
        assert_eq!(buttons.len(), 2);
        for btn in &buttons {
            assert!(
                btn.y + btn.h <= panel_y + panel_h - border - 1.0,
                "button stays strictly inside panel inner border"
            );
        }

        let list_well = rect_of(
            find_all_by_id_on(window, "CascadeConfirm::list-well")
                .first()
                .expect("CascadeConfirm::list-well mounts"),
        );
        assert!(
            buttons[0].y - (list_well.y + list_well.h) >= 8.0 - 0.01,
            "clear vertical gap between short list and buttons"
        );

        let badges = find_all_by_id_on(window, "BoardRow::connector-badge");
        assert_eq!(badges.len(), 2, "both rows use the Badge primitive");
        for badge in &badges {
            assert_eq!(
                badge.type_name().as_deref(),
                Some("Badge"),
                "connector chip uses the Badge widget"
            );
        }
        assert!(
            find_all_by_id_on(window, "CascadeConfirm::scroll-indicator").is_empty(),
            "non-overflowing list mounts no scroll indicator"
        );
    });
}
