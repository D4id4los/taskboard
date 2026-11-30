// SPDX-License-Identifier: AGPL-3.0-only
use slint::ComponentHandle as _;

use crate::fonts::register_bundled_fonts;
use crate::test_platform::on_slint_thread;

/// D11/D14 smoke: with the null platform registered, the bundled
/// fonts register, a window component instantiates (its font
/// properties resolve against the registered families' names), and
/// the instance drops cleanly — no panic anywhere in the cycle.
#[test]
fn registration_and_instantiation_smoke() {
    on_slint_thread(|| {
        register_bundled_fonts(); // idempotent; a second call is a no-op
        register_bundled_fonts();

        let window = crate::AppWindow::new().expect("window instantiates on the null platform");
        // The theme's Typography globals resolve their family names;
        // reading them exercises the generated global accessors.
        let _ = window.global::<crate::Typography>().get_family_sans();
        let _ = window.global::<crate::Typography>().get_family_mono();
        drop(window);
    });
}
