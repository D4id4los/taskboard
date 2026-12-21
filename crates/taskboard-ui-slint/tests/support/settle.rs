// SPDX-License-Identifier: AGPL-3.0-only

//! The today settle loop's shared home (#1873): the quiescence settle
//! both golden corpora run, defined once — the per-binary verbatim
//! copies (`tests/atlas/settle_hooks.rs`'s and
//! `tests/journeys/golden_visuals.rs`'s, the chunk plan D-5 cost) are
//! retired. The census
//! (`harness_selftest::the_today_settle_loop_has_one_home`) pins the
//! single home.

use crate::support::driver::{JourneyDriver as _, SlintDriver};
use slint::ComponentHandle as _;

/// The `TodayClipFacts` halves as one tuple — the quiescence
/// comparison's unit (a report landing changes either half).
pub fn today_clip_facts(handle: &taskboard_ui_slint::UiHandle) -> [f32; 8] {
    let facts = handle
        .window()
        .global::<taskboard_ui_slint::TodayClipFacts>();
    [
        facts.get_e0(),
        facts.get_h0(),
        facts.get_e1(),
        facts.get_h1(),
        facts.get_e2(),
        facts.get_h2(),
        facts.get_e3(),
        facts.get_h3(),
    ]
}

/// The today sections' extent-report settle loop (the golden's and
/// the extent-law pin's shared oracle driver): advance on the mock
/// clock until the facts tuple holds unchanged across four
/// consecutive passes (two proved too tight under load, where an
/// in-flight report lands one pass later) or a 32-pass deadline.
pub fn settle_today_facts(driver: &mut SlintDriver, handle: &taskboard_ui_slint::UiHandle) {
    let mut previous = today_clip_facts(handle);
    let mut stable = 0;
    for _ in 0..32 {
        driver.advance_time(0);
        let current = today_clip_facts(handle);
        // Exact comparison is the point: the facts change only when a
        // report or a push lands, never by float noise (the quiescence
        // contract — a changed bit means work is still in flight).
        #[allow(clippy::float_cmp)]
        if current == previous {
            stable += 1;
        } else {
            stable = 0;
        }
        previous = current;
        if stable >= 4 {
            break;
        }
    }
}

/// The trivial settle: advance the mock clock once and pass — the
/// no-extent-report surfaces' settle (the `capture_golden`
/// trivial-settle argument: a surface without an extent-report
/// pipeline cannot observe the pass).
pub fn settle_trivial(driver: &mut SlintDriver) {
    driver.advance_time(0);
}
