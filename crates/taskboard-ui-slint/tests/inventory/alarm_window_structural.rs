// SPDX-License-Identifier: AGPL-3.0-only

//! The alarm window's W-3 tooltip-host structural fold (US-3/S1–S2,
//! #1308 — the `view_mount_inventory` precedent: a source assertion
//! over the mount markup, whose failure mode is a missing line of
//! markup). Two-sided: the window imports the tooltip mechanism and
//! mounts the panel under the same `pending || visible` condition the
//! main window uses, and the Rust side arms the alarm tooltip driver
//! (the delay + size hand-off + placement) — without which a pending
//! state would never become visible.

const ALARM_WINDOW_SOURCE: &str = include_str!("../../ui/alarm-window.slint");

/// #1353 (D-1353a/D-1353b): the drag strip's at-rest grip cue — a
/// three-dot row whose binding states the token transition (rest
/// `Theme.border`, pressed `Theme.surface-raised`; never transparent,
/// never a raw color). The markup fold the element API cannot read
/// (a background color is not an accessible property) rides the
/// module's source-assertion precedent; the instantiated cue's
/// count/size facts are the probe mount's
/// (`alarm_window_max_probe_tests::alarm_window_carries_the_grip_dot_
/// cue`).
#[test]
fn the_alarm_drag_strip_carries_the_grip_cue_binding() {
    assert!(
        ALARM_WINDOW_SOURCE
            .contains("background: strip-ta.pressed ? Theme.surface-raised : Theme.border;"),
        "the grip dots state the pressed-state token transition"
    );
    assert!(
        ALARM_WINDOW_SOURCE.contains("for _dot in 3: grip-dot := Rectangle {"),
        "the cue is the three-dot row"
    );
}
const TIMERS_SOURCE: &str = include_str!("../../src/timers.rs");
const ALARMS_SOURCE: &str = include_str!("../../src/alarms.rs");

/// US-3/S1 (W-3): the alarm window mounts its own `TooltipPanel` —
/// the shared `TooltipState` global is the seam (the verb
/// `IconButton`s already raise it), and the panel's mount condition
/// matches the main window's host (`pending || visible`), so a hover
/// renders inside the alarm window itself and unmounts with the
/// state (US-3/S2's clear arm rides the same condition).
#[test]
fn us3_s1_alarm_window_mounts_its_own_tooltip_panel() {
    assert!(
        ALARM_WINDOW_SOURCE
            .contains("import { TooltipState, TooltipPanel } from \"widgets/tooltip.slint\";"),
        "the alarm window imports the tooltip mechanism"
    );
    assert!(
        ALARM_WINDOW_SOURCE
            .contains("if (TooltipState.pending || TooltipState.visible): TooltipPanel {"),
        "the window mounts the panel under the pending||visible host condition"
    );
    // The Rust half of the fold: the alarm driver arms the delay
    // timer, the size hand-off and the placement — the wiring that
    // turns a pending hover into a placed, visible tooltip.
    assert!(
        TIMERS_SOURCE.contains("fn install_alarm_tooltip(window: &AlarmWindow)"),
        "the alarm tooltip delay driver exists"
    );
    assert!(
        ALARMS_SOURCE.contains("install_alarm_tooltip(window);"),
        "the callback installer arms the alarm tooltip driver"
    );
}

/// Decision 26.5 (#1893, W-4): the row template carries BOTH kinds —
/// the landed Dismiss / Snooze / Cancel triple conditioned on the
/// row-model bit (the alarm-anchored branch; the committed goldens
/// exercise it), and the task-anchored Done / Mute pair under the
/// mirrored condition. The source fold the element API cannot read
/// (the conditional's shape is markup) rides the module's
/// source-assertion precedent.
#[test]
fn us1_s4_alarm_window_row_template_carries_both_kinds() {
    assert!(
        ALARM_WINDOW_SOURCE.contains("if (!row.task-anchored): VerticalLayout {"),
        "the alarm-anchored triple is conditioned on the row kind's bit"
    );
    assert!(
        ALARM_WINDOW_SOURCE.contains("if (row.task-anchored): VerticalLayout {"),
        "the task-anchored pair is conditioned on the row kind's bit"
    );
    assert!(
        ALARM_WINDOW_SOURCE.contains("clicked => root.alarm-row-done(row-index);"),
        "Done addresses the row index (the window's command-target convention)"
    );
    assert!(
        ALARM_WINDOW_SOURCE.contains("clicked => root.alarm-row-mute(row-index);"),
        "Mute addresses the row index (the window's command-target convention)"
    );
    // R-1's structural half: the pair's callbacks exist exactly once
    // each — no Done/Mute leak onto the alarm-anchored branch, which
    // routes only the three timer callbacks.
    assert_eq!(
        ALARM_WINDOW_SOURCE.matches("root.alarm-row-done(").count(),
        1,
        "Done is wired exactly once (the task-anchored branch)"
    );
    assert_eq!(
        ALARM_WINDOW_SOURCE.matches("root.alarm-row-mute(").count(),
        1,
        "Mute is wired exactly once (the task-anchored branch)"
    );
    assert_eq!(
        ALARM_WINDOW_SOURCE
            .matches("root.dismiss(row-index);")
            .count(),
        1,
        "Dismiss is wired exactly once (the alarm-anchored branch)"
    );
    assert_eq!(
        ALARM_WINDOW_SOURCE
            .matches("root.cancel(row-index);")
            .count(),
        1,
        "Cancel is wired exactly once (the alarm-anchored branch)"
    );
}
