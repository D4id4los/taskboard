// SPDX-License-Identifier: AGPL-3.0-only

//! Focus-origin restore, mask clamp, menu focused-open, notification keyboard, armed focus flags, N-4 stamping law, keyboard reorder, gap drop, multi-select, compact dropdown, and roster indicator journeys.

use crate::journeys_support::{
    bar_facts, keyboard, label_journey_mount, label_journey_state, state_board,
};
use crate::support;
use chrono::TimeDelta;
use chrono::TimeZone as _;
use slint::ComponentHandle as _;
use slint::Model as _;
use support::driver::{JourneyDriver, SlintDriver};
use support::fixture;
use support::harness::{Harness, focused_carries};
use taskboard_domain::{AppState, StateCommand};
use taskboard_ui_slint::actions::ActionId;
use taskboard_ui_slint::keymap::stroke::parse;

// === The focus-origin restore (round-8 chunk 2, the focus-restoration
// === plan US-1/W-1; the chunk plan §2 census table is the site list).

/// The `FocusFacts` tuple (seam, anchor kind, target a, target b,
/// nonce) — the restore's typed oracle.
fn focus_facts(harness: &Harness) -> (i32, i32, i32, i32, i32) {
    let facts = harness
        .handle
        .window()
        .global::<taskboard_ui_slint::FocusFacts>();
    (
        facts.get_seam_id(),
        facts.get_anchor_kind(),
        facts.get_target_a(),
        facts.get_target_b(),
        facts.get_nonce(),
    )
}

/// Whether the focused element ITSELF carries the element id (no
/// ancestor walk — the exact-holder probe; `key-root` is every
/// element's ancestor, so the ancestor walk cannot name it).
fn focused_self_carries(harness: &Harness, element_id: &str) -> bool {
    use i_slint_core::window::WindowInner;
    let Some(item) = WindowInner::from_pub(harness.handle.window().window())
        .focus_item
        .borrow()
        .upgrade()
    else {
        return false;
    };
    let count = item.element_count().unwrap_or(0);
    (0..count)
        .filter_map(|index| item.element_type_names_and_ids(index))
        .flatten()
        .any(|(_, id)| !id.is_empty() && id.rsplit("::").next() == Some(element_id))
}

/// US-4/S1: a walk step that switches the focused board parks the
/// slint focus where the walk left it (inside the walked surface) —
/// the identity-diff tail's view-scope re-anchor is suppressed for
/// the walk (the double handoff that re-anchored the key root over
/// the walked row is the #670 fix); the walked row is the emphasized
/// one on the crossed board.
#[test]
fn us4_s1_cross_board_walk_parks_focus_on_the_row() {
    let (_fixture, state, [_board_one_task, _board_two_task]) = fixture::today_overdue_state();
    support::driver::run(
        support::driver::DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = Harness::mount_no_escape(SlintDriver::default(), state);
            // The stay-on-today mount leaves the Today surface holding
            // slint focus (its init grab; the mount dispatch no tail
            // rides it) — the guard's letter is "the walk's focus
            // survives it", so the probe can read the holder directly.
            let emphasized_row = |harness: &Harness| {
                let sections = harness.handle.window().get_today_model().sections;
                let rows = sections.row_data(0).expect("overdue section").rows;
                (0..rows.row_count()).find(|r| rows.row_data(*r).expect("row").card.emphasis)
            };
            harness.press(ActionId::NavFocusDown);
            let before = emphasized_row(&harness).expect("the walk seeded a row");
            // The cross-board step: the walk switches boards, the
            // identity diff fires — and the walked row survives it.
            harness.press(ActionId::NavFocusDown);
            harness.driver.advance_time(0);
            let after = emphasized_row(&harness).expect("the walk crossed boards");
            assert_ne!(before, after, "the step crossed to the other board");
            assert!(
                !focused_self_carries(&harness, "key-root"),
                "the walked row kept the focus off the key root"
            );
        },
    );
}

/// US-1/S1+S2 (the census's picker family, rows 5/14): the priority
/// picker opened from the detail records the origin at open and
/// restores into the opener's own cell at Escape — the typed fact
/// lands and the cell physically holds slint focus. DATED
/// SUPERSESSION 2026-11-22 (round 5 chunk A2, #1205's per-seam
/// detail restore cells): the r8 pin recorded the title-cell
/// collapse (kind 4) — the census's single detail cell — which the
/// chunk law replaces with the opener's own cell (the importance
/// field, kind 9).
#[test]
fn us1_s1_picker_close_restores_the_invoking_field() {
    let (_fixture, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::TaskEdit);
        let facts_before = focus_facts(&*harness);
        harness.press(ActionId::TaskImportanceEdit);
        assert!(
            harness.handle.window().get_task_model().importance_open,
            "the picker opened"
        );
        // Escape's routing (the CancelMove arm) closes the picker.
        harness.press(ActionId::TaskMoveCancel);
        harness.engine.settle(&harness.handle);
        assert!(
            !harness.handle.window().get_task_model().importance_open,
            "the picker closed"
        );
        // The restore fact: seam PriorityDue (3), anchor kind 9 (the
        // importance cell — the opener's own cell, the A2 law), a
        // fresh nonce.
        let (seam, kind, a, b, nonce) = focus_facts(&*harness);
        assert_eq!((seam, kind, a, b), (3, 9, -1, -1), "the origin fact");
        assert_eq!(nonce, facts_before.4 + 1, "one-shot edge");
        assert!(
            focused_carries(&*harness, "field-scope"),
            "the importance cell's field holds slint focus"
        );
    });
}

/// US-1/S2 (the census's menu row 7): a menu opened over a walked row
/// restores the row anchor at the Escape close — the typed fact names
/// the row the walk emphasized.
#[test]
fn us1_s1_menu_close_restores_the_origin() {
    let (_fixture, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavFocusDown);
        let emphasized = harness
            .emphasized_card()
            .expect("the walk emphasized task0");
        harness.press(ActionId::AppMenu);
        assert!(keyboard(&*harness).get_menu_open(), "the menu opened");
        harness.press(ActionId::MenuDismiss);
        let (seam, kind, a, b, _) = focus_facts(&*harness);
        assert_eq!((seam, kind), (6, 1), "the menu origin fact");
        assert_eq!(
            (a, b),
            (
                i32::try_from(emphasized.0).expect("column index"),
                i32::try_from(emphasized.1).expect("row index")
            ),
            "the restoring row is the emphasized origin"
        );
        assert_eq!(
            harness.emphasized_card(),
            Some(emphasized),
            "the walked look landed back on the origin"
        );
    });
}

/// US-1/S2 (the overlay-escape family, census rows 8/9): the palette
/// with no row origin falls to the view scope (today's letter, now
/// pinned — first regression net); the capture overlay opened from a
/// walked row restores the row.
#[test]
fn us1_s1_overlay_escape_restores_the_origin() {
    let (_fixture, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness| {
        // The palette leg: no row focused → the view scope. The
        // restore fires with no element fact (the nonce and kind
        // stay where they were) and the key root re-anchors.
        harness.press(ActionId::PaletteSearch);
        assert!(
            harness.handle.window().get_palette_open(),
            "the palette opened"
        );
        harness.stroke(parse("Escape").expect("escape"));
        assert!(
            !harness.handle.window().get_palette_open(),
            "the palette closed"
        );
        let (_, kind, _, _, _) = focus_facts(&*harness);
        assert_eq!(kind, 0, "the view-scope letter for a View origin");
        assert!(
            focused_carries(&*harness, "key-root"),
            "the view scope re-anchored"
        );
        // The capture leg: opened from a walked row.
        harness.press(ActionId::NavFocusDown);
        let emphasized = harness
            .emphasized_card()
            .expect("the walk emphasized task0");
        harness.press(ActionId::CaptureQuick);
        harness.stroke(parse("Escape").expect("escape"));
        let (seam, kind, a, b, _) = focus_facts(&*harness);
        assert_eq!((seam, kind), (8, 1), "the capture origin fact");
        assert_eq!(
            (
                a,
                b,
                harness.emphasized_card().map(|card| (
                    i32::try_from(card.0).expect("column"),
                    i32::try_from(card.1).expect("row")
                ))
            ),
            (
                i32::try_from(emphasized.0).expect("column"),
                i32::try_from(emphasized.1).expect("row"),
                Some((
                    i32::try_from(emphasized.0).expect("column"),
                    i32::try_from(emphasized.1).expect("row")
                ))
            ),
            "the capture's origin row restored"
        );
    });
}

/// US-1/AC-2 (the vanished-origin fallback): the move flow's anchor
/// task dies while the flow holds; the reconcile drops the flow (the
/// site closes) and the restore falls to the recorded container —
/// the stack header — never to no-control.
#[test]
fn us1_s2_vanished_origin_falls_to_the_container_anchor() {
    let (fixture, state) = fixture::journey_state();
    // The tombstone the engine applies mid-flow: the anchor removed
    // (the clone rides into the closure; the mount keeps the live one).
    let mut tomb = state.clone();
    tomb.tasks.remove(&fixture.task0);
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::TaskMove);
        // The anchor dies: the reconcile drops the flow, the site
        // closes, the restore falls to the container anchor.
        harness.engine.replace_state(tomb, &harness.handle);
        harness.engine.settle(&harness.handle);
        harness.handle.refresh();
        let (seam, kind, a, _, _) = focus_facts(&*harness);
        assert_eq!(seam, 14, "the move flow's origin seam");
        assert_eq!(kind, 2, "the container anchor (the stack header)");
        assert_eq!(a, 0, "stack a's column");
    });
}

/// US-1/AC-3 + the census's editor family (rows 14/15): the title
/// editor's *commit* exit restores into the subject's host cell —
/// the field is gone post-commit; the title cell is the anchor.
#[test]
fn us1_s3_commit_exit_restores_the_row_anchor() {
    let (_fixture, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::TaskEdit);
        harness.handle.dispatch_action(ActionId::TaskTitleEdit);
        harness.type_text("z");
        harness.stroke(parse("Return").expect("return"));
        harness.engine.settle(&harness.handle);
        let (seam, kind, _, _, _) = focus_facts(&*harness);
        assert_eq!((seam, kind), (12, 4), "the title editor's origin fact");
        assert!(
            focused_carries(&*harness, "value-stop"),
            "the title cell holds slint focus after the commit"
        );
    });
}

// === The control walk's mask clamp (round-8 chunk 2, the focus-
// === restoration plan US-2/W-2) =================================

/// The `MaskWalkFacts` triple (armed, extent, cursor) — the clamp's
/// typed oracle.
fn mask_facts(harness: &Harness) -> (bool, i32, i32) {
    let mask = harness
        .handle
        .window()
        .global::<taskboard_ui_slint::MaskWalkFacts>();
    (mask.get_armed(), mask.get_extent(), mask.get_cursor())
}

/// US-2/S1: inside the labels overlay (the armed `Labels` context's
/// host) Tab walks the panel's own controls in order and wraps at the
/// mask boundary — nothing under the mask ever receives focus; the
/// physical focus reads (the probe tier's oracle) ride the panel's
/// named controls.
#[test]
fn us2_s1_tab_wraps_inside_the_masked_context() {
    let (_fx, state, _green, _red) = label_journey_state();
    support::harness::run_journey(state, move |harness| {
        label_journey_mount(&mut *harness);
        harness.handle.window().invoke_labels_manage_asked();
        harness.driver.advance_time(0);
        // The host pushed the mask facts; the walk starts from the
        // host's stop 0 (the panel scope's own grab is its mount
        // hand-off — the clamp consumes the cursor, not the mount).
        assert_eq!(mask_facts(&*harness), (true, 3, 0), "the host facts");
        // Tab: panel → add (1).
        harness.stroke(parse("Tab").expect("tab"));
        harness.driver.advance_time(0);
        assert!(
            focused_carries(&*harness, "new-btn"),
            "stop 1 is the add button"
        );
        assert_eq!(mask_facts(&*harness).2, 1, "the cursor followed");
        // Tab: add → close (2).
        harness.stroke(parse("Tab").expect("tab"));
        harness.driver.advance_time(0);
        assert!(
            focused_carries(&*harness, "close-btn"),
            "stop 2 is the close button"
        );
        // Tab: close → wraps to the panel scope (3 % 3 = 0).
        harness.stroke(parse("Tab").expect("tab"));
        harness.driver.advance_time(0);
        assert!(
            focused_carries(&*harness, "panel-scope"),
            "the walk wrapped"
        );
        // Shift+Tab: panel → wraps backwards to close (2).
        harness.stroke(parse("Shift+Tab").expect("shift+tab"));
        harness.driver.advance_time(0);
        assert!(
            focused_carries(&*harness, "close-btn"),
            "the backwards walk wrapped"
        );
    });
}

/// US-2/AC-2 (the walk never leaks, #2090's restated shape; the
/// stage-3 review's full-ladder strengthening): the setter's masked
/// walk stays inside the panel — EVERY one of the panel's declared
/// stops is visited in the declared order (scope → the presets'
/// segments → the label field → the time row's four stops → the day
/// pair → the insistence pair → the commit), each landing asserted
/// to be exactly that stop (the typed label for the controls; the
/// D20 text-focus count + the walk cursor for the two fields, whose
/// focused inner `TextInput` publishes no a11y label), and the walk
/// wraps back onto the panel scope at the list's end. A stop skipped,
/// re-parked on the scope, or dropped to the view beneath the panel
/// fails here — the containment property is the contract. The former
/// pin in this seat (`walk-stops: 1` stays forever) was the #2090
/// defect's own shape — the degenerate clamp pinned every walked Tab
/// on the scope and the commit stop was unreachable — so the pin
/// rides the fix.
#[test]
fn us2_s2_the_setter_walk_stays_inside_the_panel() {
    fn step_tab(harness: &mut Harness) {
        harness.stroke(parse("Tab").expect("tab"));
        harness.driver.advance_time(0);
    }
    let (_fixture, state) = fixture::journey_state();
    // The Today root (no central board escape): the setter is
    // Today-born (#1905/#2234 — the view-binding belt disarms a
    // Today-born popover over any other view), and this pin is the
    // PANEL's walk containment, a view-agnostic property — the
    // fixture rides the popover's birth view. The escape variant's
    // board mount would arm the setter over Board, a state the ruled
    // belt closes on the arming pass itself.
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.handle.window().invoke_timers_setter_opened();
        harness.driver.advance_time(0);
        assert!(
            focused_carries(&*harness, "setter-scope"),
            "the setter opened on its scope"
        );
        let (armed, extent, _) = mask_facts(&*harness);
        assert!(
            armed && extent == 16,
            "the armed host pushed the panel's own extent (the default ladder + 11)"
        );

        // The presets' segments, stops 1..=5, in the pushed ladder's
        // order.
        for (stop, label) in [1, 2, 3, 4, 5]
            .into_iter()
            .zip(["1m", "5m", "10m", "25m", "1h"])
        {
            step_tab(&mut *harness);
            assert_eq!(
                harness.driver.focused_label().as_deref(),
                Some(label),
                "stop {stop} is the {label:?} preset segment"
            );
            assert_eq!(
                mask_facts(&*harness).2,
                stop,
                "the cursor followed onto stop {stop}"
            );
        }
        // The label field, stop 6: the focused inner TextInput
        // publishes no a11y label, so the D20 text focus and the walk
        // cursor carry the assert.
        step_tab(&mut *harness);
        assert_eq!(harness.text_focus_count(), 1, "stop 6 is the label field");
        assert_eq!(
            mask_facts(&*harness).2,
            6,
            "the cursor sat on the label field"
        );
        // The time row's input, stop 7 (the same field oracle).
        step_tab(&mut *harness);
        assert_eq!(harness.text_focus_count(), 1, "stop 7 is the time input");
        assert_eq!(
            mask_facts(&*harness).2,
            7,
            "the cursor sat on the time input"
        );
        // The row buttons, the day pair, the insistence pair and the
        // commit — stops 8..=15.
        let tail = [
            (8, "Step time back"),
            (9, "Step time forward"),
            (10, "Quick times"),
            (11, "Today"),
            (12, "Tomorrow"),
            (13, "Normal"),
            (14, "Alarm"),
            (15, "Set timer"),
        ];
        for (stop, label) in tail {
            step_tab(&mut *harness);
            assert_eq!(
                harness.driver.focused_label().as_deref(),
                Some(label),
                "stop {stop} is {label:?}"
            );
            assert_eq!(
                mask_facts(&*harness).2,
                stop,
                "the cursor followed onto stop {stop}"
            );
        }
        // The list's end wraps back onto the panel scope (16 % 16).
        step_tab(&mut *harness);
        assert!(
            focused_carries(&*harness, "setter-scope"),
            "the walk wrapped back onto the panel scope"
        );
        assert_eq!(
            mask_facts(&*harness).2,
            0,
            "the cursor wrapped with the scope"
        );
    });
}

/// US-2/AC-2's backwards face (#2090; the stage-3 review's addition —
/// the family held no backwards pin over the setter): Shift+Tab from
/// the panel scope wraps onto the walk's LAST stop (the commit), and
/// the next Shift+Tab steps back onto the insistence pair's last
/// segment. The arm's shift bit is the direction — flipping it walks
/// forward instead and fails the first assert.
#[test]
fn us2_s2_shift_tab_wraps_backwards_onto_the_commit_stop() {
    let (_fixture, state) = fixture::journey_state();
    // The Today root (no central board escape) — the setter is
    // Today-born (#1905/#2234), the twin pin's fixture alignment.
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.handle.window().invoke_timers_setter_opened();
        harness.driver.advance_time(0);
        assert!(
            focused_carries(&*harness, "setter-scope"),
            "the setter opened on its scope"
        );
        let (armed, extent, _) = mask_facts(&*harness);
        assert!(
            armed && extent == 16,
            "the armed host pushed the panel's own extent"
        );
        // Shift+Tab from the scope wraps backwards onto the commit.
        harness.stroke(parse("Shift+Tab").expect("shift+tab"));
        harness.driver.advance_time(0);
        assert_eq!(
            harness.driver.focused_label().as_deref(),
            Some("Set timer"),
            "the backwards walk wrapped onto the commit stop"
        );
        assert_eq!(
            mask_facts(&*harness).2,
            15,
            "the cursor wrapped to the last stop"
        );
        // The next Shift+Tab steps back onto the insistence pair's
        // last segment.
        harness.stroke(parse("Shift+Tab").expect("shift+tab"));
        harness.driver.advance_time(0);
        assert_eq!(
            harness.driver.focused_label().as_deref(),
            Some("Alarm"),
            "the backwards walk stepped onto the insistence pair's last segment"
        );
        assert_eq!(
            mask_facts(&*harness).2,
            14,
            "the cursor stepped back a stop"
        );
    });
}

// === The menu's focused-open (round-8 chunk 2, the focus-restoration
// === plan US-3/W-3) =============================================

/// US-3/S1+S2: the menu opens focused on its rows — the walk starts
/// inside the menu at the remembered/first row (the shell cursor's
/// pre-selection, the focused-control fact), the arrow walk moves
/// rows in place, and Return invokes the walked row (one keypress
/// from invocation). Recorded deviation (D-M3's physical letter): the
/// rows' scopes do not take slint focus — the menu panel lives
/// outside the single key scope (§5.1), and a focus move there
/// dead-ends the raw key path on platforms whose layout loop has not
/// realized the panel (slint's invisible-focus reset); the walk
/// starts inside the menu through the shell cursor instead, which is
/// the acceptance behavior's substance.
#[test]
fn us3_s1_menu_open_lands_focus_on_the_menu() {
    let (_fixture, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::AppMenu);
        assert_eq!(
            keyboard(&*harness).get_menu_selected_index(),
            0,
            "the menu opens on its first row (the focused-control fact)"
        );
        // The walk: Down moves the shell's cursor in place — the
        // walk is inside the menu (the panel stays mounted).
        harness.press(ActionId::MenuNext);
        assert_eq!(
            keyboard(&*harness).get_menu_selected_index(),
            1,
            "the arrow walk moves the rows"
        );
        assert!(
            keyboard(&*harness).get_menu_open(),
            "the walk stays in the menu"
        );
        // Return invokes the walked row: the menu closes and the
        // invocation's own dispatch routes.
        harness.press(ActionId::MenuInvoke);
        assert!(
            !keyboard(&*harness).get_menu_open(),
            "the invocation closed the menu"
        );
    });
}

// === The notification surface's keyboard grammar (round-8 chunk 2,
// === the focus-restoration plan US-6/W-6) =======================

/// The notification harness: one delivered task notification (the
/// anchor table's task-anchored row) over the golden fixture, mounted
/// in the driver job (the ten-step mount shape; the tests run whole
/// in `driver::run`).
fn notification_harness() -> (fixture::Fixture, AppState) {
    let (fixture, mut state) = fixture::golden_state();
    let due = chrono::Utc::now() - TimeDelta::minutes(5);
    fixture::deliver_task_notification(&mut state, fixture.task1, due);
    (fixture, state)
}

/// One raw key press through the public dispatch path (the lib test
/// press's shape; the journeys driver's stroke spelling can't name
/// the navigation codepoints).
fn press_raw(handle: &taskboard_ui_slint::UiHandle, text: &str) {
    handle
        .window()
        .window()
        .dispatch_event(slint::platform::WindowEvent::KeyPressed { text: text.into() });
}

/// US-6/S1: the first walk stroke arms the surface and selects row 0
/// (the AC-1 pre-selection); the second clamps at the end — the walk
/// never wraps past the last row, and the highlight follows the
/// cursor (the selected-index push).
#[test]
fn us6_s1_notification_walk_selects_and_clamps() {
    let (_fixture, state) = notification_harness();
    support::harness::run_journey(state, move |harness| {
        // Onto Settings: the fallback-arming stage (the recorded
        // posture revision — a dead key arms; the bound keys keep
        // their ambient claims, the focus overlay's walk being
        // the recorded bar). Settings binds no plain Down/Up.
        harness.press(ActionId::AppSettings);
        let window = harness.handle.window();
        assert_eq!(window.get_notification_model().row_count(), 1);
        assert_eq!(window.get_notification_selected(), -1, "disengaged");
        // The arming stroke: Down arms and pre-selects row 0.
        press_raw(&harness.handle, "\u{F701}");
        assert_eq!(window.get_notification_selected(), 0, "the arm pre-selects");
        // The clamp: a second Down stays on the last row (no wrap).
        press_raw(&harness.handle, "\u{F701}");
        assert_eq!(window.get_notification_selected(), 0, "the walk clamps");
        // Up walks back (still row 0 — the single-row clamp at the head).
        press_raw(&harness.handle, "\u{F700}");
        assert_eq!(window.get_notification_selected(), 0, "the head clamp");
    });
}

/// US-6/S2 (the click ≡ key law): the `d` verb dispatches exactly the
/// command the row's dismiss button seam sends — the structural
/// equality over two fresh harnesses.
#[test]
fn us6_s2_notification_verb_id_matches_the_button_command() {
    let (_fixture, state) = notification_harness();
    support::driver::run(
        support::driver::DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            // The key leg: one fresh harness drives the `d` verb.
            let key_commands = {
                let mut harness = Harness::mount(SlintDriver::default(), state.clone());
                press_raw(&harness.handle, "d");
                harness.engine.drain()
            };
            // The click leg: a second fresh harness drives the seam.
            let click_commands = {
                let mut harness = Harness::mount(SlintDriver::default(), state.clone());
                harness
                    .handle
                    .window()
                    .invoke_notification_dismiss_clicked(0);
                harness.engine.drain()
            };
            assert_eq!(
                key_commands, click_commands,
                "the key verb and the button seam dispatch identically"
            );
            assert!(
                matches!(
                    &key_commands[..],
                    [taskboard_domain::StateCommand::DismissReminder { .. }]
                ),
                "the dismissal command's shape"
            );
        },
    );
}

/// US-6/S3: Escape closes the engaged surface dispatching nothing
/// (the rows keep their delivery state) and disarms — the follow-up
/// grammar stroke is ambient again (the `d` key dispatches nothing
/// once disengaged).
#[test]
fn us6_s3_notification_escape_closes_without_dispatch() {
    let (_fixture, state) = notification_harness();
    support::harness::run_journey(state, move |harness| {
        // Onto Settings (the fallback-arming stage: a dead Down
        // arms — see us6_s1's recorded posture revision).
        harness.press(ActionId::AppSettings);
        press_raw(&harness.handle, "\u{F701}");
        assert_eq!(
            harness.handle.window().get_notification_selected(),
            0,
            "engaged"
        );
        press_raw(&harness.handle, "\u{1b}");
        assert!(
            harness.engine.drain().is_empty(),
            "the Escape close dispatches nothing"
        );
        // The disarm: the grammar may re-arm on its own keys
        // (D-N1's arming letter), but an AMBIENT key claims
        // nothing — the unbound `x` dispatches nothing and the
        // context chain no longer heads the surface.
        press_raw(&harness.handle, "x");
        assert!(
            harness.engine.drain().is_empty(),
            "the disarmed surface is ambient again"
        );
        assert_eq!(
            harness.handle.window().get_notification_selected(),
            -1,
            "the surface disengaged"
        );
    });
}

// === The armed fields' focus flags (round-8 chunk 2, the focus-
// === restoration plan US-5/W-5) =================================

/// The task model's (title-armed, description-armed) pair — the
/// US-5 flag oracle.
fn detail_flags(harness: &Harness) -> (bool, bool) {
    let model = harness.handle.window().get_task_model();
    (model.title_armed, model.description_armed)
}

/// US-5/S1: the arm paths carry the per-field focus flag on the task
/// model — the title editor's arm sets `title-armed`, the description
/// editor's arm sets `description-armed`, and the discards clear
/// them; the closed cells' rings read the flags beside their own
/// has-focus (typed model reads, per field).
#[test]
fn us5_s1_the_title_and_description_fields_carry_the_focus_flag() {
    let (_fixture, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::TaskEdit);
        assert_eq!(
            detail_flags(&*harness),
            (false, false),
            "the closed cells start unarmed"
        );
        // The title arm (F2's route).
        harness.handle.dispatch_action(ActionId::TaskTitleEdit);
        assert!(detail_flags(&*harness).0, "the title arm sets the flag");
        // Discard (Escape's letter), then the description arm.
        harness.stroke(parse("Escape").expect("escape"));
        assert_eq!(
            detail_flags(&*harness),
            (false, false),
            "the discard clears the flag"
        );
        harness
            .handle
            .window()
            .invoke_task_description_edit_opened();
        assert!(
            detail_flags(&*harness).1,
            "the description arm sets the flag"
        );
        harness.stroke(parse("Escape").expect("escape"));
        assert_eq!(
            detail_flags(&*harness),
            (false, false),
            "the discard clears the flag"
        );
    });
}

/// The journey fixture's Today-nonempty-by-construction contract
/// (#843, clock-discipline §6.1): given `journey_state_at(now)`, the
/// domain oracle `today_sections` classifies `task1` into the overdue
/// section for every pass instant across the today window — the same
/// classification the harness's day pass derives, so fixture and pass
/// agree by construction. Typed set-membership, no mount.
#[test]
fn the_journey_fixture_is_today_nonempty_by_construction() {
    let now = chrono::Utc::now();
    let (fixture, state) = fixture::journey_state_at(now);
    let calendar = taskboard_domain::DayCalendar {
        day_start_time: chrono::NaiveTime::MIN,
        offset: chrono::FixedOffset::east_opt(0).expect("utc"),
    };
    let today = calendar.today(now);
    let window =
        taskboard_domain::review_window(taskboard_domain::ReviewCadence::Day, today, calendar);
    // The pass reads its window per repaint: every instant the pass
    // can observe, from the captured `now` through the today window's
    // end, must classify task1 overdue.
    let pass_instants = [
        now,
        window.end() - chrono::TimeDelta::try_minutes(1).expect("one minute"),
        window.end(),
    ];
    for pass in pass_instants {
        let sections = taskboard_domain::days::today_sections(&state.tasks, pass, window.bounds());
        assert!(
            sections.overdue.contains(&fixture.task1),
            "task1 is overdue at pass instant {pass}"
        );
    }
}

// -- task-detail-editor UX plan US-1 (dispatch chunk 3): the N-4
// -- stamping law — date-only due entries commit the day's last
// -- covered instant (#893, 2026-11-18: not the raw window end, which
// -- the `[now, end)` today membership excludes).

/// US-1/S1: a bare `YYYY-MM-DD` typed into the due field and committed
/// dispatches the day's last covered instant (the whole configured
/// day counts) — the fixture's default boundary (`00:00`, boot offset
/// UTC) makes the law's mint the named date's literal
/// `23:59:59.999` local, never 00:00 of the named date and never the
/// excluded window end.
#[test]
fn us1_s1_bare_date_commits_the_last_covered_instant() {
    let (_fx, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        label_journey_mount(&mut *harness);
        let window = harness.handle.window();
        window.invoke_task_due_edit_opened();
        harness.driver.advance_time(0);
        window.invoke_task_date_accepted(slint::SharedString::from("2030-02-28"));
        harness.driver.advance_time(0);
        // #893 (2026-11-18): the mint is the last covered instant —
        // the raw window end is excluded by its own `[now, end)`
        // membership.
        let expected =
            taskboard_domain::days::last_covered_instant(taskboard_domain::days::day_window_end(
                chrono::NaiveDate::from_ymd_opt(2030, 2, 28).expect("fixture date"),
                chrono::NaiveTime::MIN,
                chrono::FixedOffset::east_opt(0).expect("zero"),
            ));
        let drained = harness.engine.drain();
        assert!(matches!(
            &drained[..],
            [taskboard_domain::StateCommand::UpdateTask {
                changes: taskboard_domain::TaskChanges {
                    duedate: Some(Some(instant)),
                    scheduled: None,
                    ..
                },
                ..
            }] if *instant == expected
        ));
    });
}

/// US-1/S2: the explicit-time form commits the typed time — the law is
/// date-only (AC-4; the grammar's contrast arm).
#[test]
fn us1_s2_explicit_time_commits_the_typed_time() {
    let (_fx, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        label_journey_mount(&mut *harness);
        let window = harness.handle.window();
        window.invoke_task_due_edit_opened();
        harness.driver.advance_time(0);
        window.invoke_task_date_accepted(slint::SharedString::from("2030-02-28 14:30"));
        harness.driver.advance_time(0);
        let drained = harness.engine.drain();
        assert!(matches!(
            &drained[..],
            [taskboard_domain::StateCommand::UpdateTask {
                changes: taskboard_domain::TaskChanges {
                    duedate: Some(Some(instant)),
                    ..
                },
                ..
            }] if *instant == chrono::Utc
                .with_ymd_and_hms(2030, 2, 28, 14, 30, 0)
                .single()
                .expect("fixture instant")
        ));
    });
}

/// US-1/S5 (AC-5's quick-set forms, the chunk plan D-3 mapping; #893
/// supersedes the mint): the picker's day click — the date-only commit
/// path — stamps the law (the last covered instant), while the same
/// picker holding a time (a quick-list pick) commits the picked time
/// verbatim: the law applies exactly when no time component exists
/// anywhere in the entry path.
#[test]
fn us1_s5_quick_set_forms_follow_the_law() {
    let (_fx, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        label_journey_mount(&mut *harness);
        let window = harness.handle.window();
        let date = chrono::NaiveDate::from_ymd_opt(2030, 2, 28).expect("fixture date");
        // February 2030: Feb 1 is a Friday — Monday-first index 4,
        // so day 28 sits at grid cell 4 + 27 = 31.
        let cell = 31_i32;
        let expected_end =
            taskboard_domain::days::last_covered_instant(taskboard_domain::days::day_window_end(
                date,
                chrono::NaiveTime::MIN,
                chrono::FixedOffset::east_opt(0).expect("zero"),
            ));
        // Arm the editor and type the date: the Buffer-source sync
        // seeds the picker's cursor onto the typed date (date-only).
        window.invoke_task_due_edit_opened();
        harness.driver.advance_time(0);
        window.invoke_task_date_edited(slint::SharedString::from("2030-02-28"));
        harness.driver.advance_time(0);
        window.invoke_task_date_day_clicked(cell);
        harness.driver.advance_time(0);
        // The date-only commit carried the law's mint.
        let first = harness.engine.drain();
        assert!(matches!(
            &first[..],
            [taskboard_domain::StateCommand::UpdateTask {
                changes: taskboard_domain::TaskChanges {
                    duedate: Some(Some(instant)),
                    ..
                },
                ..
            }] if *instant == expected_end
        ));
        // Re-open: the stored mint is `23:59:59.999` local (#893),
        // so the seeded buffer carries `· 23:59` — the D3.3 suffix
        // consequence. Typing the bare date again re-aims the
        // cursor date-only (the Buffer-source sync), keeping the
        // contrast arm's grid address the same cell.
        window.invoke_task_due_edit_opened();
        harness.driver.advance_time(0);
        window.invoke_task_date_edited(slint::SharedString::from("2030-02-28"));
        harness.driver.advance_time(0);
        // The quick list's pick arms the picker with a time; the
        // day click now commits the picked time verbatim (the
        // contrast arm — a time component exists). The timed
        // commit resolves in the device zone (the r4 D28
        // convention — the adapter passes `chrono::Local`), so the
        // oracle mirrors that zone; the date-only arm above is the
        // boot-offset law's mint.
        window.invoke_task_date_time_picked(570); // 09:30
        harness.driver.advance_time(0);
        window.invoke_task_date_day_clicked(cell);
        harness.driver.advance_time(0);
        let drained = harness.engine.drain();
        assert!(matches!(
            &drained[..],
            [taskboard_domain::StateCommand::UpdateTask {
                changes: taskboard_domain::TaskChanges {
                    duedate: Some(Some(instant)),
                    ..
                },
                ..
            }] if *instant == chrono::Local
                .from_local_datetime(&chrono::NaiveDateTime::new(
                    date,
                    chrono::NaiveTime::from_hms_opt(9, 30, 0).expect("09:30"),
                ))
                .single()
                .expect("resolvable local wall-clock")
                .with_timezone(&chrono::Utc)
        ));
    });
}

// ---------------------------------------------------------------------------
// UX round 8, chunk 4 — board interaction (the origin plan §8's
// step-token names; the board-interaction plan is the authority).

/// US-1/S1–S3 — the keyboard reorder commits the exact slot move:
/// arm (M), walk to a same-stack slot, confirm → exactly one
/// `MoveTasksToGap { tasks, stack, gap }` (ruling 39a, 2026-12-03,
/// #1695 + #1355 — the slot mint is a gap index, never an order
/// value); the flow ends.
#[test]
fn us1_s3_keyboard_reorder_commits_the_exact_move() {
    let (fixture, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavFocusDown);
        assert_eq!(harness.emphasized_card(), Some((0, 0)), "task0 focused");

        // Arm: the slot after task0's own position in stack a.
        harness.press(ActionId::TaskMove);
        assert_eq!(
            harness.handle.window().get_board_model().move_target,
            0,
            "the flow arms on the task's own stack"
        );
        // Walk back one slot: (stack a, gap 0) — before the first.
        harness.stroke(parse("Up").expect("Up"));
        harness.stroke(parse("Return").expect("Return"));
        harness.assert_commands(&[StateCommand::MoveTasksToGap {
            tasks: vec![fixture.task0],
            stack: fixture.stack_a,
            gap: 0,
        }]);
        assert_eq!(
            harness.handle.window().get_board_model().move_target,
            -1,
            "the confirm ends the flow"
        );
        assert!(
            !harness.handle.window().get_flow_hint_model().visible,
            "the flow hint clears with the flow"
        );
        harness.engine.settle(&harness.handle);
    });
}

/// US-1/S2 — the flow's escape: arm, stroke, Escape → zero commands,
/// the ring cleared (the settle law; AC-2).
#[test]
fn us1_s2_flow_escape_dispatches_nothing() {
    let (_fixture, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::TaskMove);
        harness.stroke(parse("Down").expect("Down"));
        assert_ne!(
            harness.handle.window().get_board_model().move_target,
            -1,
            "the walk moved the ring"
        );
        harness.press(ActionId::TaskMoveCancel);
        harness.assert_commands(&[]);
        assert_eq!(
            harness.handle.window().get_board_model().move_target,
            -1,
            "the ring cleared"
        );
    });
}

/// US-2/S1–S2 (the US-71/S3 alias host) — the gap drop commits the
/// aimed move: drag armed, gap hover, gap drop → one
/// `MoveTasksToGap` at the aimed gap (ruling 39a, 2026-12-03, #1695 +
/// #1355 — same-stack and cross-stack alike mint the gap command; the
/// B3 TaskReorder/MoveTask split is retired from every UI path); the
/// in-place release dispatches nothing (AC-2); a stale (column, gap)
/// drop settles (the F8 twin). EXTENDED (US-71/S3 + US-71/S1's
/// landing half): the cross-stack gap 0 aim lands before the target's
/// first row, and the interior cross-stack aim lands AT the gap — the
/// settled board reads back the spliced order.
#[test]
fn us2_s2_gap_drop_commits_the_insertion_order() {
    let (fixture, mut state) = fixture::golden_state();
    let task1 = state
        .tasks
        .values()
        .find(|task| task.title == "task-1")
        .map(|task| task.id)
        .expect("the fixture's second task");
    // Distinct-titled rows on both stacks: the interior legs move a
    // uniquely-titled card, so the settled board's title sequence
    // names the exact landing (the fixture titles derive from the
    // order, so stack a's task-0 and stack b's task-2 share a title).
    let _third = fixture::add_open_task(&mut state, fixture.stack_a, "task-8", 2);
    let _tail = fixture::add_open_task(&mut state, fixture.stack_b, "task-9", 1);
    let task8 = state
        .tasks
        .values()
        .find(|task| task.title == "task-8")
        .map(|task| task.id)
        .expect("the seeded stack-a third row");
    let stack_a = fixture.stack_a;
    let stack_b = fixture.stack_b;
    support::harness::run_journey(state, move |harness| {
        // The commit leg: arm the drag on task1 (column 0, row 1),
        // aim the gap before task0 (column 0, gap 0), release.
        harness.handle.window().invoke_board_card_drag_armed(0, 1);
        harness.handle.window().invoke_board_gap_hovered(0, 0);
        harness.handle.window().invoke_board_gap_dropped(0, 0);
        harness.assert_commands(&[StateCommand::MoveTasksToGap {
            tasks: vec![task1],
            stack: stack_a,
            gap: 0,
        }]);
        harness.engine.settle(&harness.handle);

        // The in-place release (AC-2): re-arm task1 (now column 0's
        // first row), release back on its own gap (its occupied
        // position) — dispatches nothing, the flow ends.
        harness.handle.window().invoke_board_card_drag_armed(0, 0);
        harness.handle.window().invoke_board_gap_hovered(0, 1);
        harness.handle.window().invoke_board_gap_dropped(0, 1);
        harness.assert_commands(&[]);
        assert!(
            !harness.handle.window().get_board_drag_open(),
            "the in-place release ends the drag"
        );

        // The stale drop (the F8 twin): a column past the tables
        // settles the flow — nothing dispatched, no ghost.
        harness.handle.window().invoke_board_card_drag_armed(0, 0);
        harness
            .handle
            .window()
            .invoke_board_gap_dropped(i32::try_from(usize::MAX).unwrap_or(i32::MAX), 0);
        harness.assert_commands(&[]);
        assert!(
            !harness.handle.window().get_board_drag_open(),
            "the stale drop settles the drag"
        );

        // US-71/S3 — the cross-stack gap 0 aim: task1 drops above
        // stack b's first row (the old first-position end arm, now the
        // same command shape).
        harness.handle.window().invoke_board_card_drag_armed(0, 0);
        harness.handle.window().invoke_board_gap_hovered(1, 0);
        harness.handle.window().invoke_board_gap_dropped(1, 0);
        harness.assert_commands(&[StateCommand::MoveTasksToGap {
            tasks: vec![task1],
            stack: stack_b,
            gap: 0,
        }]);
        harness.engine.settle(&harness.handle);
        assert_eq!(
            harness.board_shape(),
            vec![2, 3],
            "task1 joined stack b's top"
        );

        // US-71/S1's landing half — the interior cross-stack aim:
        // task8 (stack a's remaining row 1) drops at stack b's gap 1,
        // BETWEEN its two live rows, and the settled board reads back
        // the spliced order (the #1695 defect's user-visible face).
        harness.handle.window().invoke_board_card_drag_armed(0, 1);
        harness.handle.window().invoke_board_gap_hovered(1, 1);
        harness.handle.window().invoke_board_gap_dropped(1, 1);
        harness.assert_commands(&[StateCommand::MoveTasksToGap {
            tasks: vec![task8],
            stack: stack_b,
            gap: 1,
        }]);
        harness.engine.settle(&harness.handle);
        assert_eq!(harness.board_shape(), vec![1, 4], "task-8 joined stack b");
        let column = harness.handle.window().get_board_model().stacks;
        let b = column.row_data(1).expect("stack b");
        let titles: Vec<String> = (0..b.tasks.row_count())
            .map(|row| b.tasks.row_data(row).expect("card").title.to_string())
            .collect();
        assert_eq!(
            titles,
            vec!["task-1", "task-8", "task-0", "task-9"],
            "the interior aim lands between the bracketing rows"
        );
    });
}

/// US-71/S1 — a single cross-stack move lands at the aimed interior
/// gap (ruling 39a, #1695): the drop the UI paints is the landing the
/// engine splices, on a two-row target stack. The mover is the
/// uniquely-titled stack-a second row (the fixture titles derive from
/// the order, so the reads never collide).
#[test]
fn us71_s1_cross_stack_interior_gap_drop_lands_at_the_gap() {
    let (fixture, mut state) = fixture::golden_state();
    let task1 = state
        .tasks
        .values()
        .find(|task| task.title == "task-1")
        .map(|task| task.id)
        .expect("the fixture's second task");
    let _tail = fixture::add_open_task(&mut state, fixture.stack_b, "task-9", 1);
    let stack_b = fixture.stack_b;
    support::harness::run_journey(state, move |harness| {
        harness.handle.window().invoke_board_card_drag_armed(0, 1);
        harness.handle.window().invoke_board_gap_hovered(1, 1);
        harness.handle.window().invoke_board_gap_dropped(1, 1);
        harness.assert_commands(&[StateCommand::MoveTasksToGap {
            tasks: vec![task1],
            stack: stack_b,
            gap: 1,
        }]);
        harness.engine.settle(&harness.handle);
        assert_eq!(harness.board_shape(), vec![1, 3], "the mover left stack a");
        let column = harness.handle.window().get_board_model().stacks;
        let b = column.row_data(1).expect("stack b");
        let titles: Vec<String> = (0..b.tasks.row_count())
            .map(|row| b.tasks.row_data(row).expect("card").title.to_string())
            .collect();
        assert_eq!(
            titles,
            vec!["task-0", "task-1", "task-9"],
            "the mover landed between the bracketing rows"
        );
    });
}

/// US-72/S2 — the ruling 39a regression's journey half (#1695 +
/// #1355): a 2-of-3 selection dropped at its OWN stack's gap 0 above
/// the remaining neighbour lands the block on top — the pre-fix
/// multi-move arithmetic panicked here (`remaining[gap - 1]` under
/// `gap == 0`).
#[test]
fn us72_s2_selection_drop_at_gap_zero_lands_the_block_at_the_top() {
    let (fixture, mut state) = fixture::golden_state();
    let task1 = state
        .tasks
        .values()
        .find(|task| task.title == "task-1")
        .map(|task| task.id)
        .expect("the fixture's second task");
    let third = fixture::add_open_task(&mut state, fixture.stack_a, "task-9", 2);
    let stack_a = fixture.stack_a;
    support::harness::run_journey(state, move |harness| {
        // Build the pair: shift+click rows 1 and 2 (anchor task1).
        harness
            .handle
            .window()
            .invoke_board_task_clicked_modifiers(0, 1, true, false);
        harness
            .handle
            .window()
            .invoke_board_task_clicked_modifiers(0, 2, true, false);

        // Arm from the anchor, aim the stack's own gap 0 (above the
        // remaining task0), release: ONE command for the block.
        harness.handle.window().invoke_board_card_drag_armed(0, 1);
        harness.handle.window().invoke_board_gap_hovered(0, 0);
        harness.handle.window().invoke_board_gap_dropped(0, 0);
        harness.assert_commands(&[StateCommand::MoveTasksToGap {
            tasks: vec![task1, third],
            stack: stack_a,
            gap: 0,
        }]);
        harness.engine.settle(&harness.handle);
        let column = harness.handle.window().get_board_model().stacks;
        let a = column.row_data(0).expect("stack a");
        let titles: Vec<String> = (0..a.tasks.row_count())
            .map(|row| a.tasks.row_data(row).expect("card").title.to_string())
            .collect();
        assert_eq!(
            titles,
            vec!["task-1", "task-9", "task-0"],
            "the block landed above the remaining row, anchor order"
        );
    });
}

/// US-2/AC-3's seam half — the indicator's data path: a gap hover
/// arms the aimed column's `aim-gap` (the delegate paints at that
/// index); the column-level hover carries no gap (−1 on every
/// column); the flow's end clears it.
#[test]
fn us2_s1_gap_hover_arms_the_indicator_state() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        let aim_gap = |harness: &Harness, column: usize| {
            harness
                .handle
                .window()
                .get_board_model()
                .stacks
                .row_data(column)
                .expect("column")
                .aim_gap
        };
        harness.handle.window().invoke_board_card_drag_armed(0, 0);
        assert_eq!(
            aim_gap(&*harness, 0),
            -1,
            "the column-level arm aims no gap"
        );
        harness.handle.window().invoke_board_gap_hovered(0, 1);
        assert_eq!(
            aim_gap(&*harness, 0),
            1,
            "the hovered gap lands on the aimed column"
        );
        assert_eq!(aim_gap(&*harness, 1), -1, "the unaimed column stays clear");
        harness
            .handle
            .window()
            .invoke_board_card_drag_finished(0, 0, false);
        harness.driver.advance_time(0);
        assert_eq!(aim_gap(&*harness, 0), -1, "the flow's end clears the aim");
    });
}

/// US-3/S1–S2 — the compact segment drop moves the card: compact arm,
/// segment hover + drop → one append `MoveTask` (R-3); the selected
/// stack's own segment release dispatches nothing (AC-2); a stale
/// segment index settles. AC-3 (a drop that never enters a segment
/// keeps the in-column grammar) is the us2 journey's column leg.
#[test]
fn us3_s2_compact_segment_drop_moves_the_card() {
    let (fixture, state) = fixture::golden_state();
    let task0 = state
        .tasks
        .values()
        .find(|task| task.title == "task-0")
        .map(|task| task.id)
        .expect("the fixture's first task");
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(600, 800);
        assert!(
            harness.handle.window().get_compact_active(),
            "600 px is the compact breakpoint"
        );

        // The commit leg: arm on the selected stack's first card,
        // hover the second stack's segment, release.
        harness.handle.window().invoke_board_card_drag_armed(0, 0);
        harness
            .handle
            .window()
            .invoke_board_switcher_drop_hovered(1);
        assert_eq!(
            harness.handle.window().get_board_model().move_target,
            1,
            "the hovered segment highlights (the move-target paint)"
        );
        harness
            .handle
            .window()
            .invoke_board_switcher_card_dropped(1);
        harness.assert_commands(&[StateCommand::MoveTasksToGap {
            tasks: vec![task0],
            stack: fixture.stack_b,
            gap: 1,
        }]);
        harness.engine.settle(&harness.handle);

        // AC-2: the selected stack's own segment is a no-op.
        harness.handle.window().invoke_board_card_drag_armed(0, 0);
        harness
            .handle
            .window()
            .invoke_board_switcher_drop_hovered(0);
        harness
            .handle
            .window()
            .invoke_board_switcher_card_dropped(0);
        harness.assert_commands(&[]);
        assert!(
            !harness.handle.window().get_board_drag_open(),
            "the same-stack segment release ends the drag"
        );

        // The stale segment index settles (never guesses).
        harness.handle.window().invoke_board_card_drag_armed(0, 0);
        harness
            .handle
            .window()
            .invoke_board_switcher_card_dropped(i32::try_from(usize::MAX).unwrap_or(i32::MAX));
        harness.assert_commands(&[]);
        assert!(
            !harness.handle.window().get_board_drag_open(),
            "the stale segment settles the drag"
        );
    });
}

/// US-4/S1 — the modifier clicks build the selection: Ctrl+Click
/// toggles (the first becomes the anchor), Shift+Click spans the
/// reading-order range, plain click resets, Shift+walk extends.
/// Typed model reads: the cards' `selected` / `anchor` bits.
#[test]
fn us4_s1_modifier_clicks_build_the_selection() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        let sel = |harness: &Harness, column: usize, row: usize| {
            let board = harness.handle.window().get_board_model();
            let column = board.stacks.row_data(column).expect("column");
            let card = column.tasks.row_data(row).expect("card");
            (card.selected, card.anchor)
        };

        // Shift+Click card (0,0): the anchor singleton.
        harness
            .handle
            .window()
            .invoke_board_task_clicked_modifiers(0, 0, true, false);
        assert_eq!(sel(&*harness, 0, 0), (true, true), "the anchor is marked");
        harness.assert_commands(&[]);

        // Shift+Click card (0,1): the reading-order span.
        harness
            .handle
            .window()
            .invoke_board_task_clicked_modifiers(0, 1, true, false);
        assert_eq!(sel(&*harness, 0, 0), (true, true));
        assert_eq!(sel(&*harness, 0, 1), (true, false), "the span member");
        harness.assert_commands(&[]);

        // Ctrl+Click card (1,0): toggles it into the set.
        harness
            .handle
            .window()
            .invoke_board_task_clicked_modifiers(1, 0, false, true);
        assert_eq!(sel(&*harness, 1, 0), (true, false), "the ctrl member");
        harness.assert_commands(&[]);

        // Shift+walk (the named-key rows with shift): the plain
        // walk moves focus (the selection rides), then the shift
        // stroke extends to the newly focused card.
        harness.press(ActionId::NavFocusDown);
        harness.stroke(parse("Shift+Down").expect("Shift+Down"));
        assert_eq!(
            sel(&*harness, 0, 1),
            (true, false),
            "the walk extended to the newly focused card"
        );
        harness.assert_commands(&[]);

        // Plain click resets.
        harness.handle.window().invoke_board_task_clicked(0, 0);
        assert_eq!(sel(&*harness, 0, 0), (false, false), "the reset");
        assert_eq!(sel(&*harness, 0, 1), (false, false));
        assert_eq!(sel(&*harness, 1, 0), (false, false));
        harness.assert_commands(&[]);
    });
}

/// US-4/S4 + AC-4 — Escape clears the selection without dispatch,
/// and a foreign settle clears the same.
#[test]
fn us4_s4_escape_clears_the_selection_without_dispatch() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        let selected = |harness: &Harness| {
            let board = harness.handle.window().get_board_model();
            let mut any = false;
            for column in 0..board.stacks.row_count() {
                let column = board.stacks.row_data(column).expect("column");
                for row in 0..column.tasks.row_count() {
                    any = any || column.tasks.row_data(row).expect("card").selected;
                }
            }
            any
        };

        harness
            .handle
            .window()
            .invoke_board_task_clicked_modifiers(0, 0, true, false);
        harness
            .handle
            .window()
            .invoke_board_task_clicked_modifiers(0, 1, true, false);
        assert!(selected(&*harness), "the selection built");

        // Escape: the move-cancel stroke with no flow — the
        // settle arm clears the selection, nothing dispatches.
        harness.press(ActionId::TaskMoveCancel);
        harness.assert_commands(&[]);
        assert!(!selected(&*harness), "Escape cleared the selection");

        // Rebuild, then a foreign settle (the app menu's open
        // settles a foreign flow/selection by the modal rule).
        harness
            .handle
            .window()
            .invoke_board_task_clicked_modifiers(0, 0, true, false);
        assert!(selected(&*harness));
        harness.press(ActionId::AppMenu);
        harness.assert_commands(&[]);
        assert!(
            !selected(&*harness),
            "the foreign settle cleared the selection"
        );
    });
}

/// US-4/S2 (the US-72/S1 alias host) — the selection drag moves all
/// in anchor order: N≥2 selection, gap drop → ONE `MoveTasksToGap`
/// for the whole block (ruling 39a — today's per-member sequence
/// collapsed), anchor order as the payload order, relative order
/// kept.
#[test]
fn us4_s2_selection_drag_moves_all_in_anchor_order() {
    let (fixture, state) = fixture::golden_state();
    let task0 = state
        .tasks
        .values()
        .find(|task| task.title == "task-0")
        .map(|task| task.id)
        .expect("the fixture's first task");
    let task1 = state
        .tasks
        .values()
        .find(|task| task.title == "task-1")
        .map(|task| task.id)
        .expect("the fixture's second task");
    support::harness::run_journey(state, move |harness| {
        // Build the pair: shift+click both cards (anchor task0).
        harness
            .handle
            .window()
            .invoke_board_task_clicked_modifiers(0, 0, true, false);
        harness
            .handle
            .window()
            .invoke_board_task_clicked_modifiers(0, 1, true, false);

        // Drag from a member to stack b's gap 0: ONE command for the
        // set, the members in anchor order.
        harness.handle.window().invoke_board_card_drag_armed(0, 0);
        harness.handle.window().invoke_board_gap_hovered(1, 0);
        harness.handle.window().invoke_board_gap_dropped(1, 0);
        harness.assert_commands(&[StateCommand::MoveTasksToGap {
            tasks: vec![task0, task1],
            stack: fixture.stack_b,
            gap: 0,
        }]);
        harness.engine.settle(&harness.handle);
        assert_eq!(
            harness.board_shape(),
            vec![0, 3],
            "the set landed in stack b"
        );
        assert!(
            !harness.handle.window().get_board_drag_open(),
            "the drop ends the drag"
        );
    });
}

/// US-4/S3 — the multi-selection menu withholds the single-target
/// rows: a member invocation opens the `TASK_CONTEXT_MULTI` row set
/// (structural: the armed rows' `ActionIds`), Complete dispatches the
/// per-task sequence, the Delete arm confirms per task and Escape
/// disarms.
#[test]
fn us4_s3_multi_menu_withholds_single_target_rows() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        // Build the pair, then open the context menu on a member.
        harness
            .handle
            .window()
            .invoke_board_task_clicked_modifiers(0, 0, true, false);
        harness
            .handle
            .window()
            .invoke_board_task_clicked_modifiers(0, 1, true, false);
        harness
            .handle
            .window()
            .invoke_board_task_context_requested(0, 1, 300.0, 300.0);
        let keyboard = harness
            .handle
            .window()
            .global::<taskboard_ui_slint::KeyboardState>();
        assert!(keyboard.get_menu_open(), "the menu opened");
        let rows: Vec<String> = {
            let entries = keyboard.get_menu_entries();
            (0..entries.row_count())
                .map(|i| entries.row_data(i).expect("row").action.to_string())
                .collect()
        };
        // The multi row set (structural; D-11: the selection
        // survived the menu's settle).
        assert_eq!(
            rows,
            vec![
                "task.complete".to_owned(),
                "task.start-today".to_owned(),
                "task.delete".to_owned()
            ],
            "the multi grammar: complete, start-today (#1448), delete (destructive last)"
        );

        // Complete via the menu's row: the per-task sequence
        // (drained before the engine's apply — settle drains).
        harness.press(ActionId::MenuInvoke);
        let drained = harness.engine.drain();
        assert_eq!(drained.len(), 2, "one SetTaskDone per member, in order");
        harness.engine.settle(&harness.handle);
        assert!(
            drained
                .iter()
                .all(|c| matches!(c, StateCommand::SetTaskDone { done: true, .. }))
        );

        // The armed multi delete via the preset stroke: the arm
        // dispatches nothing; the repeat confirms; Escape disarms.
        harness
            .handle
            .window()
            .invoke_board_task_clicked_modifiers(0, 0, true, false);
        harness.press(ActionId::TaskDelete);
        harness.assert_commands(&[]);
        harness.press(ActionId::TaskMoveCancel);
        harness.assert_commands(&[]);
    });
}

/// US-5/S1–S2 — the move-aim bit drives the badge's labelled state:
/// the bit is set exactly on the aimed column with its label twin
/// non-empty; no aim gesture → no column carries the bit and every
/// label derivation is empty (AC-2's guard). Typed flags — the label
/// text is never asserted.
#[test]
fn us5_s1_the_move_aim_bit_drives_the_badge_state() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        let badge = |harness: &Harness, column: usize| {
            let board = harness.handle.window().get_board_model();
            let column = board.stacks.row_data(column).expect("column");
            (column.move_aim, column.badge_label.is_empty())
        };

        // AC-2's guard: no gesture, no bit.
        assert_eq!(badge(&*harness, 0), (false, true), "idle: no aim");
        assert_eq!(badge(&*harness, 1), (false, true));

        // The keyboard flow's aim: the armed slot's column only.
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::TaskMove);
        harness.stroke(parse("Down").expect("Down"));
        harness.stroke(parse("Down").expect("Down"));
        harness.stroke(parse("Down").expect("Down"));
        assert_eq!(
            badge(&*harness, 1),
            (true, false),
            "the aimed column carries the bit and its label"
        );
        assert_eq!(
            badge(&*harness, 0),
            (false, true),
            "the unaimed column stays clear"
        );

        // The flow's end clears the bit (the settle/confirm path).
        harness.press(ActionId::TaskMoveCancel);
        assert_eq!(badge(&*harness, 1), (false, true), "the aim cleared");
    });
}

/// US-6/S1–S2 — the compact title dropdown switches boards: the title
/// field's click opens the flyout (nothing dispatches), Escape closes
/// with nothing dispatched (AC-2), a walked row's Return routes the
/// `BoardSelect` seam (the segment click's route, AC-1).
#[test]
fn us6_s2_compact_title_dropdown_switches_board() {
    let (_fixture, state) = fixture::two_board_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(600, 800);
        assert!(
            harness.handle.window().get_compact_active(),
            "600 px is the compact breakpoint"
        );

        // S1: the title field's click opens the flyout (the raw
        // pointer click at the field — the widget's TouchArea is
        // the open toggle; the a11y default action is not the
        // open arm).
        harness.driver.advance_time(0);
        let field = harness
            .driver
            .find_by_label("Boards")
            .expect("the compact bar's dropdown field renders");
        let pos = field.absolute_position();
        let size = field.size();
        harness
            .driver
            .click_at(pos.x + size.width / 2.0, pos.y + size.height / 2.0);
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        assert!(
            bar_facts(&*harness).get_open(),
            "the title click opened the flyout"
        );
        harness.assert_commands(&[]);

        // AC-2: Escape closes with nothing dispatched.
        harness.stroke(parse("Escape").expect("Escape"));
        harness.assert_commands(&[]);
        assert!(!bar_facts(&*harness).get_open(), "Escape closed");

        // S2: re-open, walk, Return routes the selection.
        harness
            .driver
            .click_at(pos.x + size.width / 2.0, pos.y + size.height / 2.0);
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        harness.stroke(parse("Down").expect("Down"));
        let walked = bar_facts(&*harness).get_highlight();
        harness.stroke(parse("Return").expect("Return"));
        assert_eq!(
            harness.handle.window().get_board_bar_model().selected,
            walked,
            "the walked row is the selection"
        );
        assert!(
            !bar_facts(&*harness).get_open(),
            "the activation closed the flyout"
        );
        harness.assert_commands(&[]);
    });
}

/// US-6/S3 — the target-free `BoardSelect` stroke opens the same flyout
/// in the compact leg (the r4 US-2/S4 flow's compact reach: the
/// compact leg now mounts the bar instance that receives the edge);
/// walk + Return routes the same seam.
#[test]
fn us6_s3_target_free_stroke_opens_the_compact_flyout() {
    let (_fixture, state) = fixture::two_board_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(600, 800);
        assert!(harness.handle.window().get_compact_active());

        // The target-free stroke: the compact leg's mounted bar
        // receives the switcher-request edge.
        harness.press(ActionId::BoardSelect);
        assert!(
            bar_facts(&*harness).get_open(),
            "the stroke opened the compact flyout"
        );
        harness.stroke(parse("Down").expect("Down"));
        let walked = bar_facts(&*harness).get_highlight();
        harness.stroke(parse("Return").expect("Return"));
        assert_eq!(
            harness.handle.window().get_board_bar_model().selected,
            walked,
            "the walked row is the selection"
        );
        harness.assert_commands(&[]);
    });
}

/// US-7/S1 — the roster indicator carries the glyph flag: the model's
/// `archived-cue` is true exactly when the archived set is non-empty
/// (the flag drives the Dropdown's field glyph; typed flag, never
/// text).
#[test]
fn us7_s1_the_roster_indicator_carries_the_glyph_flag() {
    // A live board plus an archived one: the roster mounts, the cue
    // rides.
    let mut state = AppState::default();
    state_board(
        &mut state,
        uuid::uuid!("00000000-0000-0000-0000-00000000000e"),
        "kept",
        None,
    );
    state_board(
        &mut state,
        uuid::uuid!("00000000-0000-0000-0000-00000000000f"),
        "shelved",
        None,
    );
    let shelved =
        taskboard_domain::BoardId::from_uuid(uuid::uuid!("00000000-0000-0000-0000-00000000000f"));
    let board = state.boards.get_mut(&shelved).expect("board");
    board.archived = true;
    board.clocks.archived = taskboard_domain::BoardClocks::epoch();

    support::harness::run_journey(state, move |harness| {
        let bar = harness.handle.window().get_board_bar_model();
        assert!(
            bar.archived_cue,
            "a non-empty archive carries the recognition cue"
        );
        assert_eq!(
            bar.archived_rows.row_count(),
            1,
            "the roster mounts exactly when the cue rides"
        );
    });

    // The empty archive: no cue (the AC-1 negation — the indicator
    // never renders a bare mystery digit).
    let mut state = AppState::default();
    state_board(
        &mut state,
        uuid::uuid!("00000000-0000-0000-0000-000000000010"),
        "only",
        None,
    );
    support::harness::run_journey(state, move |harness| {
        let bar = harness.handle.window().get_board_bar_model();
        assert!(!bar.archived_cue, "an empty archive carries no cue");
        assert_eq!(bar.archived_rows.row_count(), 0);
    });
}
