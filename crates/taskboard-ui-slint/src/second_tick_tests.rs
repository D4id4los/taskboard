// SPDX-License-Identifier: AGPL-3.0-only
use crate::timers::SecondTick;

/// A6 — a 100 ms poll sequence over synthetic wall seconds: fires
/// exactly once per second while active, never while inactive,
/// and immediately on the first active second after
/// re-activation (no stale-second skip). The same boundary is
/// what routes the driver's `refresh_forced`; the alarm pass's
/// exclusion of the second boundary is the restructure's pinned
/// shape (`signal_dirty || minute_boundary` — review-enforced).
#[test]
fn the_second_tick_fires_once_per_second_never_while_inactive_and_on_reactivation() {
    // Ten polls per wall second, five seconds, active: one fire
    // per second (the very first poll fires — no cell history).
    let tick = SecondTick::default();
    let mut fires = 0;
    for second in 0..5i64 {
        for sub in 0..10 {
            let wall = second * 10 + sub;
            if tick.crossed(true, wall / 10) {
                fires += 1;
            }
        }
    }
    assert_eq!(fires, 5, "exactly one fire per wall second");

    // Inactive: crossings are absorbed, never fire.
    let tick = SecondTick::default();
    assert!(!tick.crossed(false, 0));
    assert!(!tick.crossed(false, 0));
    assert!(!tick.crossed(false, 1));

    // Re-activation: the cell kept tracking while inactive, so
    // the activation tick itself does not refire the current
    // second (the opening refresh already pushed it); the first
    // boundary that arrives while active fires at once.
    assert!(
        !tick.crossed(true, 1),
        "the activation tick never refires the current second"
    );
    assert!(
        tick.crossed(true, 2),
        "the first active boundary fires immediately"
    );
    assert!(!tick.crossed(true, 2), "the same second never fires twice");
}
