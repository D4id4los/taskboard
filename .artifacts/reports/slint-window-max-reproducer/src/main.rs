// SPDX-License-Identifier: MIT OR Apache-2.0

use i_slint_backend_testing::testing_backend::{
    TestingBackend, TestingBackendOptions, mock_elapsed_time,
};
use slint::ComponentHandle as _;

slint::include_modules!();

fn measure_horizontal_layout<C: slint::ComponentHandle>(
    window: &C,
    instantiate: bool,
) -> i_slint_core::layout::LayoutInfo {
    let inner = i_slint_core::window::WindowInner::from_pub(window.window());
    let rc = inner.component();
    if instantiate {
        i_slint_core::item_tree::ensure_item_tree_instantiated(&rc);
    }
    let comp = i_slint_core::item_tree::ItemTreeRc::borrow_pin(&rc);
    comp.as_ref()
        .layout_info(i_slint_core::layout::Orientation::Horizontal)
}

fn format_max(max: f32) -> String {
    if max > 1e30 {
        format!("{max:.3e} (f32::MAX / unbounded)")
    } else {
        format!("{max:.1}")
    }
}

fn run_headless_probe() {
    slint::platform::set_platform(Box::new(TestingBackend::new(TestingBackendOptions {
        mock_time: true,
        threading: false,
    })))
    .expect("register testing platform");

    // 1. Unsevered window: starts with conditional bounded-max row hidden, then
    //    flips it on at runtime (matching opening a task with the add-repeat row).
    let win = ReproWindow::new().expect("instantiate ReproWindow");
    win.show().expect("show ReproWindow");
    mock_elapsed_time(0);
    let h_hidden = measure_horizontal_layout(&win, true);
    println!(
        "Unsevered (row hidden):                       min={:.1} preferred={:.1} max={}",
        h_hidden.min,
        h_hidden.preferred,
        format_max(h_hidden.max)
    );

    win.set_show_bounded_row(true);
    let h_pre = measure_horizontal_layout(&win, false);
    println!(
        "Unsevered (row shown, pre-materialization):   min={:.1} preferred={:.1} max={}",
        h_pre.min,
        h_pre.preferred,
        format_max(h_pre.max)
    );

    mock_elapsed_time(0);
    let h_32 = measure_horizontal_layout(&win, true);
    println!(
        "Unsevered (row shown, 32px, materialized):    min={:.1} preferred={:.1} max={}",
        h_32.min,
        h_32.preferred,
        format_max(h_32.max)
    );

    win.set_bounded_row_width(96.0);
    mock_elapsed_time(0);
    let h_96 = measure_horizontal_layout(&win, true);
    println!(
        "Unsevered (row shown, 96px, materialized):    min={:.1} preferred={:.1} max={}",
        h_96.min,
        h_96.preferred,
        format_max(h_96.max)
    );

    // 2. Workaround window (explicit root `max-width: 99999px`) with bounded-max row shown.
    let severed = WorkaroundWindow::new().expect("instantiate WorkaroundWindow");
    severed.set_show_bounded_row(true);
    severed.show().expect("show WorkaroundWindow");
    mock_elapsed_time(0);
    let h_severed = measure_horizontal_layout(&severed, true);
    println!(
        "Severed   (row shown, 32px, materialized):    min={:.1} preferred={:.1} max={}",
        h_severed.min,
        h_severed.preferred,
        format_max(h_severed.max)
    );
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--window") {
        let win = if args.iter().any(|a| a == "--workaround") {
            let w = WorkaroundWindow::new().expect("instantiate WorkaroundWindow");
            w.set_show_bounded_row(true);
            w.run()
        } else {
            let w = ReproWindow::new().expect("instantiate ReproWindow");
            w.set_show_bounded_row(true);
            w.run()
        };
        win.expect("run interactive window");
    } else {
        run_headless_probe();
    }
}
