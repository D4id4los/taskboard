// SPDX-License-Identifier: AGPL-3.0-only

//! The M2c option-switcher chrome journeys (UX plan
//! `.artifacts/plans/2026-12-04-m2c-option-switcher-chrome-ux-plan.md`,
//! #1708; stage 2's claimed rows US-90/91/92, stage 3's US-93, and
//! stage 4's US-94/US-95): the re-chromed presentation re-verified
//! through the real surface — the pre-round dispatch grammar unchanged
//! (US-90/S2, US-91/S2, US-93/S2, US-94/S5, US-95/S3), the disabled
//! swallow re-verified through the chrome change (US-90/S4, US-91/S3),
//! the ruled geometry folding over the kiosk/desktop scales and the
//! live palette push (US-92/S1–S3), and the one-ring language's
//! open/ladder/commit/escape grammar routed through the re-chromed
//! surfaces via the user channels (US-94/S3–S6, US-95/S1–S3 —
//! #1938's modal law kept: no journey mounts on a `ModalDialogHost`
//! surface). The chrome's own token facts live in the widget probes
//! (`widget_framework_probe_tests.rs::us90_s1`/`us90_s3`/
//! `us91_s1`/`us93_s1`/`us93_s3`/`us93_s4`,
//! `dropdown_probe_tests.rs::us94_s1`/`us94_s2`/`us94_s3`,
//! `menu_shell_probe_tests.rs::us94_s4`/`us94_s5`,
//! `colour_picker_assembly_probe_tests.rs::us95_s4`); this suite
//! drives the mounted app.

use crate::habit_surface_journeys::state_habit_weekly;
use crate::journeys_support::{local_midnight, no_rows, settle_auto_lists, tab_to};
use crate::support;

use slint::ComponentHandle as _;
use slint::Model as _;
use support::driver::{Element, JourneyDriver as _};
use support::fixture;
use support::harness::{Harness, run_journey, run_journey_with_settings};
use taskboard_domain::StateCommand;
use taskboard_ui_slint::actions::{ActionId, ContextId};
use taskboard_ui_slint::keymap::Preset;
use taskboard_ui_slint::keymap::stroke::parse;
use taskboard_ui_slint::requests::UiRequest;
use taskboard_ui_slint::{
    DropdownConsumer, DropdownFacts, DropdownLadder, MaskWalkFacts, TimeFieldFacts, UiScale,
    UiSettings, View,
};

/// The toolbar switcher's segment stop for `label`.
///
/// The a11y address; the label's non-radio twins (captions, cards)
/// never carry the `RadioButton` role.
fn segmented_radio(harness: &Harness, label: &str) -> Element {
    harness
        .driver
        .find_all_by_label(label)
        .into_iter()
        .find(support::driver::Element::is_radio_button)
        .unwrap_or_else(|| panic!("the {label:?} segment's radio stop renders"))
}

/// The switcher's row-inset fold (US-92's law): the realized segment
/// row starts one scaled focus-ring-width inside the radio group's box
/// (`2px * base-scale`) and every segment rect stays inside that inset
/// row — the geometry the re-baselined scale-axis goldens pin on the
/// pixel tier.
fn assert_switcher_inset_fold(harness: &Harness, inset: f32) {
    let group = harness
        .driver
        .find_by_label("View")
        .expect("the toolbar switcher's radio group renders");
    let (gx, gy, gw, gh) = {
        let pos = group.absolute_position();
        let size = group.size();
        (pos.x, pos.y, size.width, size.height)
    };
    assert!(
        gw > 0.0 && gh > 0.0,
        "precondition: the group element realizes a box"
    );
    let near = |a: f32, b: f32| (a - b).abs() < 0.5;
    for label in ["Board", "Today"] {
        let radio = segmented_radio(harness, label);
        let pos = radio.absolute_position();
        let size = radio.size();
        if label == "Board" {
            // The first slot: the exact realized inset origin.
            assert!(
                near(pos.x, gx + inset),
                "the segment row folds one scaled focus-ring-width inside the group's \
                 left edge (x {}, expected {})",
                pos.x,
                gx + inset
            );
        }
        assert!(
            pos.y >= gy + inset - 0.5 && pos.y + size.height <= gy + gh - inset + 0.5,
            "{label}: the segment rect stays inside the inset row vertically"
        );
        assert!(
            pos.x >= gx + inset - 0.5 && pos.x + size.width <= gx + gw - inset + 0.5,
            "{label}: the segment rect stays inside the inset row horizontally"
        );
    }
}

/// US-90/S2 (W-4): the pointer pick still routes the exact pre-round
/// view switch — the toolbar's Today/Board segments dispatch the same
/// `NavFocusBoard`/`ViewToday` actions the keyboard uses, the echo
/// follows the pick, and no engine command joins the ride (zero-delta,
/// a presentation round).
#[test]
fn us90_s2_pointer_pick_still_dispatches_existing_command() {
    let (_fixture, state) = fixture::golden_state();
    run_journey(state, move |harness| {
        assert_eq!(
            harness.handle.window().get_current_view(),
            View::Board,
            "the mount escapes to the board (the switcher's Board segment lit)"
        );

        segmented_radio(harness, "Today").invoke_default_action();
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_current_view(),
            View::Today,
            "the Today pick routes the pre-round ViewToday switch"
        );
        assert_eq!(
            harness.handle.window().get_switcher_index(),
            1,
            "the echo follows"
        );
        harness.assert_commands(&[]);

        segmented_radio(harness, "Board").invoke_default_action();
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_current_view(),
            View::Board,
            "the Board pick routes the pre-round NavFocusBoard switch"
        );
        assert_eq!(
            harness.handle.window().get_switcher_index(),
            0,
            "the echo follows"
        );
        harness.assert_commands(&[]);
    });
}

/// US-90/S4 (W-3): a disabled segment renders dimmed (the a11y
/// enabled=false state — the dimmed label tone itself is the widget
/// probes' colour seam) and its pick is swallowed with zero
/// dispatches (the settings Backend picker's `segment-enabled`
/// mount, r2 D32).
#[test]
fn us90_s4_disabled_segment_renders_dimmed_and_swallows_pick() {
    let (_fixture, state) = fixture::golden_state();
    run_journey(state, move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);

        let standalone = segmented_radio(harness, "Standalone");
        assert_eq!(
            standalone.accessible_enabled(),
            Some(false),
            "the disabled segment renders the a11y disabled state"
        );
        standalone.invoke_default_action();
        harness.driver.advance_time(0);
        assert!(
            harness.drain_requests().is_empty(),
            "the disabled segment's pick is swallowed"
        );
        harness.assert_commands(&[]);
        assert!(
            !segmented_radio(harness, "Standalone").is_checked(),
            "the pick moved no selection"
        );
    });
}

/// Walks onto the settings keymap picker's `label` segment, presses
/// `key`, and asserts exactly one typed outcome — the focused stop
/// routed `SetKeymapPreset { preset: expected }` and nothing else
/// joined the ride. The parameterized spelling keeps the walk's
/// tokens distinct from the planner suite's inline pin of the same
/// dispatch (the Sonar new-code duplication gate, #1922's law).
fn stroke_picks_focused_segment(harness: &mut Harness, label: &str, key: &str, expected: Preset) {
    tab_to(harness, label);
    harness.stroke(parse(key).expect("the stroke parses"));
    harness.driver.advance_time(0);
    let requests = harness.drain_requests();
    let [UiRequest::SetKeymapPreset { preset, .. }] = requests.as_slice() else {
        panic!("the stroke picked the focused segment: {requests:?}")
    };
    assert_eq!(*preset, expected, "the stroke picked the expected preset");
    drop(requests);
    harness.handle.drain_setting_replies();
    harness.assert_commands(&[]);
}

/// US-91/S2 (W-6): `Return` and `Space` pick the focused segment — the
/// `RadioStop` raw-key half, re-verified through the chrome change on
/// the settings keymap picker (the segmented mount whose chain leaves
/// `Return`/`Space` unbound, so the strokes reach the focused stop; on
/// view chains the app's capture layer binds both strokes, the
/// recorded reason this journey speaks through the settings surface).
#[test]
fn us91_s2_return_space_picks_focused_segment() {
    let (_fixture, state) = fixture::golden_state();
    run_journey(state, move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);

        stroke_picks_focused_segment(harness, "Emacs", "Return", Preset::Emacs);
        stroke_picks_focused_segment(harness, "Vi", "Space", Preset::Vi);
    });
}

/// US-91/S3 (W-7): the focused disabled segment absorbs the
/// activation stroke — `Return` and `Space` both route zero dispatches
/// (the r2 D32 pick gate re-verified through the chrome change).
#[test]
fn us91_s3_disabled_focused_segment_swallows_activation() {
    let (_fixture, state) = fixture::golden_state();
    run_journey(state, move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);

        tab_to(&mut *harness, "Standalone");
        assert_eq!(
            segmented_radio(harness, "Standalone").accessible_enabled(),
            Some(false),
            "the focused stop is the disabled segment"
        );
        for key in ["Return", "Space"] {
            harness.stroke(parse(key).expect("the stroke parses"));
            harness.driver.advance_time(0);
            assert!(
                harness.drain_requests().is_empty(),
                "{key} on the focused disabled segment routes no request"
            );
            harness.assert_commands(&[]);
        }
    });
}

/// US-92/S1 (W-8): at the kiosk base-scale (0.5) the ruled geometry
/// folds — every chrome dimension scales over `base-scale`, the
/// segment row still starts one scaled focus-ring-width inside the
/// ring (1px at 0.5).
#[test]
fn us92_s1_half_scale_geometry_folds_and_golden_holds() {
    let (_fixture, state) = fixture::golden_state();
    let settings = UiSettings {
        scale: UiScale::new(0.5).expect("valid"),
        ..UiSettings::default()
    };
    run_journey_with_settings(state, settings, move |harness| {
        assert_switcher_inset_fold(harness, 1.0);
    });
}

/// US-92/S2 (W-9): the same recipe folds at the desktop 3.0 scale
/// (6px ring, 6px inset) — the 3.0-axis goldens hold on the pixel
/// tier.
#[test]
fn us92_s2_triple_scale_geometry_folds_and_golden_holds() {
    let (_fixture, state) = fixture::golden_state();
    let settings = UiSettings {
        scale: UiScale::new(3.0).expect("valid"),
        ..UiSettings::default()
    };
    run_journey_with_settings(state, settings, move |harness| {
        assert_switcher_inset_fold(harness, 6.0);
    });
}

/// US-92/S3 (W-10): the light palette rides the settings picker's
/// existing `SetTheme` request — the selection fill token becomes the
/// white island, the track the light sunken grey; switching back
/// restores the dark values byte-identically (the push is total).
#[test]
fn us92_s3_light_palette_pair_and_live_switch() {
    use taskboard_ui_slint::palette::{Palette, ThemeName};

    // The generated getters return slint `Color`s; the byte-splitting
    // shifts are exact (masked palette words).
    let color = |rgb: u32| {
        #[allow(clippy::cast_possible_truncation)]
        slint::Color::from_rgb_u8(
            ((rgb >> 16) & 0xff) as u8,
            ((rgb >> 8) & 0xff) as u8,
            (rgb & 0xff) as u8,
        )
    };
    let (_fixture, state) = fixture::golden_state();
    run_journey(state, move |harness| {
        let window = harness.handle.window();
        let theme = || window.global::<taskboard_ui_slint::Theme>();

        // Mount: the dark pair (the D-1 numbers' dark leg).
        assert_eq!(
            theme().get_surface_sunken(),
            color(Palette::DARK.surface_sunken)
        );
        assert_eq!(
            theme().get_selection_fill(),
            color(Palette::DARK.selection_fill)
        );

        // Pick Light: the palette live-applies on the pick (D4), one
        // typed request rides.
        window.invoke_settings_theme_picked(1);
        assert_eq!(
            theme().get_surface_sunken(),
            color(Palette::LIGHT.surface_sunken),
            "the live push swaps the track to the light sunken grey"
        );
        assert_eq!(
            theme().get_selection_fill(),
            color(Palette::LIGHT.selection_fill),
            "the live push swaps the selection fill to the white island"
        );
        let mut requests = harness.drain_requests();
        assert_eq!(requests.len(), 1, "one SetTheme per pick");
        let UiRequest::SetTheme {
            theme: chosen,
            reply,
        } = requests.remove(0)
        else {
            panic!("the theme request routed");
        };
        assert_eq!(chosen, ThemeName::LIGHT, "the choice rides typed");
        reply.send(Ok(())).expect("the reply lane is alive");
        harness.handle.drain_setting_replies();
        harness.driver.advance_time(0);

        // Switch back: the push is total — the dark values restore.
        window.invoke_settings_theme_picked(0);
        assert_eq!(
            theme().get_surface_sunken(),
            color(Palette::DARK.surface_sunken)
        );
        assert_eq!(
            theme().get_selection_fill(),
            color(Palette::DARK.selection_fill)
        );
        let mut requests = harness.drain_requests();
        assert_eq!(requests.len(), 1, "one SetTheme per pick");
        let UiRequest::SetTheme { reply, .. } = requests.remove(0) else {
            panic!("the second theme request routed");
        };
        reply.send(Ok(())).expect("the reply lane is alive");
        harness.handle.drain_setting_replies();
        harness.driver.advance_time(0);
    });
}

/// US-93/S2 (W-12): a `ToggleStrip` chip pick routes the exact pre-round
/// grammar through the chrome change — the click flips the editor's
/// draft bit (the draft is the single writer; `picked(int)` and the
/// anchor-seam routing are untouched) and no engine command or request
/// joins the ride until the save; the save mints exactly the landed
/// anchor-day update, and a second pick over a fresh draft mints its
/// own change the same way. The
/// surface is the habit editor's anchor-day strip (the UX plan's US-93
/// second entry point, `task-view.slint`'s weekday strip —
/// single-select-over-multi is the same mask mechanism): the recur
/// weekly arm's modal content is unreachable through the driver's
/// pointer/a11y/key channels (the modal-driver gap, #1938; the same
/// channels no-op on the modal's own `SegmentedControl` radio — a
/// pre-existing surface fact this round does not change). The paint
/// half of S2 lives at the probe tier
/// (`widget_framework_probe_tests.rs::us93_s1`'s checked arm and
/// glyph tone — the decided Q3-check); this journey owns the dispatch
/// half.
#[test]
fn us93_s2_chip_toggle_paints_success_and_dispatches() {
    let (_fixture, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    state_habit_weekly(&mut state, board);
    run_journey(state, move |harness| {
        // Mount the habit editor over the fixture's Today-card habit.
        harness.handle.window().invoke_habits_row_activated(0);
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::HabitEdit);
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_habit_model().weekday,
            2,
            "typed precondition: the editor seeds the stored Wednesday anchor"
        );

        // The chip pick (the AT default action lands on the same
        // `picked` the click hits): the draft takes Thursday — the
        // pick itself routes nothing (the exact pre-round grammar).
        harness.driver.click_by_label("Thu");
        harness.driver.advance_time(0);
        assert!(
            harness.drain_requests().is_empty(),
            "the chip pick routes no request"
        );
        harness.assert_commands(&[]);
        // The save mints exactly the landed anchor-day update — the
        // change rides typed, nothing else joins.
        harness.handle.window().invoke_habit_save_clicked();
        harness.driver.advance_time(0);
        match harness.engine.drain().as_slice() {
            [StateCommand::UpdateHabit { changes, .. }] => {
                assert_eq!(
                    changes.anchor_day,
                    Some(Some(taskboard_domain::habit::AnchorDay::Weekday(
                        chrono::Weekday::Thu
                    ))),
                    "the chip pick mints the landed anchor-day change"
                );
            }
            other => panic!("the save routes the update, got {other:?}"),
        }

        // The second pick re-dispatches over a fresh draft (the fake
        // engine is a command boundary, not an applier — the reopen
        // re-seeds the stored Wednesday anchor, the us12_s7 record):
        // Friday mints its own anchor change — the pick grammar
        // re-routes through the chrome change with no state carried.
        harness.handle.window().invoke_habits_row_activated(0);
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::HabitEdit);
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_habit_model().weekday,
            2,
            "typed precondition: the reopen re-seeds the stored Wednesday anchor"
        );
        harness.driver.click_by_label("Fri");
        harness.driver.advance_time(0);
        assert!(
            harness.drain_requests().is_empty(),
            "the second chip pick routes no request"
        );
        harness.handle.window().invoke_habit_save_clicked();
        harness.driver.advance_time(0);
        match harness.engine.drain().as_slice() {
            [StateCommand::UpdateHabit { changes, .. }] => {
                assert_eq!(
                    changes.anchor_day,
                    Some(Some(taskboard_domain::habit::AnchorDay::Weekday(
                        chrono::Weekday::Fri
                    ))),
                    "the second pick mints its own anchor-day change"
                );
            }
            other => panic!("the save routes the update, got {other:?}"),
        }
    });
}

// -- stage 4: the dropdown + sibling panels' one-ring language ----------
// (US-94/US-95, Q4/Q5/Q6; plan
// `.artifacts/plans/2026-12-14-m2c-stage4-dropdown-sibling-chrome-plan.md`
// §4.3). The grammar is the pre-round's — these journeys route it
// through the re-chromed surfaces via the USER channels (walk + raw
// strokes + a11y default actions), the round's zero-delta proof; the
// chrome tokens live at the probe tier and the pixel tier (the
// re-baselined goldens). Every surface here is driver-reachable (the
// plan §1.3 verdicts): no ModalDialogHost mount.

/// The enriched detail fixture: task-0 carries both priority levels so
/// the importance/urgency dropdowns mount with real rows and a
/// mid-ladder anchor (the detail-focus suite's fixture shape). Returns
/// the state and task-0's id (the pick journeys' exact-command pin).
fn priority_fixture() -> (taskboard_domain::AppState, taskboard_domain::TaskId) {
    let (_fixture, mut state) = fixture::golden_state();
    let mut task0 = state
        .tasks
        .values()
        .find(|t| t.title == "task-0")
        .expect("fixture task-0")
        .clone();
    task0.importance = Some(taskboard_domain::Importance::Normal);
    task0.urgency = Some(taskboard_domain::Urgency::Low);
    let id = task0.id;
    state.tasks.insert(id, task0);
    (state, id)
}

/// Opens the task detail over the fixture's first board card (the
/// detail-focus suite's shared preamble over the default keymap).
fn open_detail_first_card(harness: &mut Harness) {
    harness.press(ActionId::NavFocusDown);
    harness.press(ActionId::TaskEdit);
    harness.driver.advance_time(0);
    assert_eq!(
        harness.handle.window().get_current_view(),
        View::TaskDetail,
        "the detail is open"
    );
}

/// Walks the detail's control ladder until the addressed cell holds
/// focus (labels are element addresses): the directional verb in the
/// normal chain, the native Tab under insert mode (a ladder step onto
/// a text field engages insert — the in-field guard lawfully consumes
/// the chords there; the detail-focus suite's recorded grammar).
fn walk_to(harness: &mut Harness, address: &str) {
    let mut guard = 0;
    while harness.driver.focused_label().as_deref() != Some(address) {
        assert!(
            guard < 60,
            "the walk never landed on {address:?} (at {:?})",
            harness.driver.focused_label()
        );
        if harness.chain().contains(&ContextId::ViInsert) {
            harness.stroke(parse("Tab").expect("Tab parses"));
        } else {
            harness.press(ActionId::NavFocusDown);
        }
        harness.driver.advance_time(0);
        guard += 1;
    }
}

/// US-94/S3 (W-17): the open dropdown pair renders the ruled ring
/// language — the field keeps its grey ring, the flyout panel wears
/// the `MenuShell`'s grey ring, and blue appears only on the cursor
/// row. The view does not expose the realized border colours (the
/// plan §4.3's fallback), so the token facts are the probe tier's
/// (`dropdown_probe_tests.rs::us94_s3`,
/// `menu_shell_probe_tests.rs::us94_s4`) and the pixel tier's (the
/// re-baselined task-view family); this journey owns the USER-CHANNEL
/// open — the walk lands the field, the field's Return routes the
/// external intent, the adapter arms the picker — with zero engine
/// traffic (a display-only row).
#[test]
fn us94_s3_open_state_grey_field_ring_and_grey_panel() {
    let (state, _task0) = priority_fixture();
    run_journey(state, move |harness| {
        open_detail_first_card(&mut *harness);
        walk_to(&mut *harness, "Importance");
        harness.stroke(parse("Return").expect("Return parses"));
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().global::<DropdownFacts>().get_open(),
            "the field's Return opened the picker through the routed intent"
        );
        assert_eq!(
            harness
                .handle
                .window()
                .global::<DropdownFacts>()
                .get_consumer(),
            DropdownConsumer::TaskImportance,
            "the importance kind opened"
        );
        assert!(
            harness.handle.window().get_task_model().importance_open,
            "the adapter armed the picker"
        );
        harness.assert_commands(&[]);
        assert!(
            harness.drain_requests().is_empty(),
            "the open routed no request"
        );
    });
}

/// US-94/S4 (W-18): the ladder keys move the cursor over the
/// re-chromed rows — the highlighted row carries the blue focus
/// border over the hover fill at the probe tier
/// (`menu_shell_probe_tests.rs::us94_s5`); here the ladder's routing
/// re-verifies through the chrome change: the arrows move the class
/// facts' highlight and bump the typed ladder counter, dispatching
/// nothing.
#[test]
fn us94_s4_cursor_row_carries_blue_focus_border() {
    let (state, _task0) = priority_fixture();
    run_journey(state, move |harness| {
        open_detail_first_card(&mut *harness);
        walk_to(&mut *harness, "Importance");
        harness.stroke(parse("Return").expect("Return parses"));
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().global::<DropdownFacts>().get_open(),
            "the picker is open"
        );
        let anchor = harness
            .handle
            .window()
            .global::<DropdownFacts>()
            .get_highlight();
        let moves = harness
            .handle
            .window()
            .global::<DropdownLadder>()
            .get_moves();
        harness.stroke(parse("Down").expect("Down parses"));
        harness.driver.advance_time(0);
        assert_eq!(
            harness
                .handle
                .window()
                .global::<DropdownFacts>()
                .get_highlight(),
            anchor + 1,
            "Down moved the cursor"
        );
        assert!(
            harness
                .handle
                .window()
                .global::<DropdownLadder>()
                .get_moves()
                > moves,
            "the move bumped the typed ladder counter"
        );
        harness.stroke(parse("Up").expect("Up parses"));
        harness.driver.advance_time(0);
        assert_eq!(
            harness
                .handle
                .window()
                .global::<DropdownFacts>()
                .get_highlight(),
            anchor,
            "Up moved the cursor back"
        );
        harness.assert_commands(&[]);
        assert!(
            harness.drain_requests().is_empty(),
            "the ladder dispatched nothing"
        );
    });
}

/// US-94/S5 (W-19): activating a row routes the exact pre-round
/// command, closes with the select-close, and refocuses the field —
/// the pick grammar re-verified through the re-chromed rows on the
/// task-view mount (the plan §1.3's re-homing of the capture-mount
/// seam journey: #1938 keeps the capture overlay's content out of the
/// user channels' reach). The slot order is the presentation's
/// [unset, `VeryLow`, `Low`, `Normal`, `High`, `VeryHigh`]: the fixture's Normal
/// anchors slot 3, Down arms slot 4, Return commits exactly
/// `Importance::High`.
#[test]
fn us94_s5_pick_selects_closes_and_dispatches() {
    let (state, task0) = priority_fixture();
    run_journey(state, move |harness| {
        open_detail_first_card(&mut *harness);
        walk_to(&mut *harness, "Importance");
        harness.stroke(parse("Return").expect("Return parses"));
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().global::<DropdownFacts>().get_open(),
            "the picker opened"
        );
        harness.stroke(parse("Down").expect("Down parses"));
        harness.driver.advance_time(0);
        harness.stroke(parse("Return").expect("Return parses"));
        harness.driver.advance_time(0);
        match harness.engine.drain().as_slice() {
            [StateCommand::UpdateTask { id, changes }] => {
                assert_eq!(*id, task0, "the update named the open task");
                assert_eq!(
                    changes.importance,
                    Some(Some(taskboard_domain::Importance::High)),
                    "the pick committed the exact importance slot"
                );
                assert_eq!(changes.urgency, None, "the sibling mask stayed untouched");
            }
            other => panic!("the pick routed the update, got {other:?}"),
        }
        assert!(
            !harness.handle.window().global::<DropdownFacts>().get_open(),
            "the select-close ended the flyout"
        );
        assert!(
            !harness.handle.window().get_task_model().importance_open,
            "the adapter settled the picker"
        );
        assert_eq!(
            harness.driver.focused_label().as_deref(),
            Some("Importance"),
            "the field refocuses after the select-close"
        );
        assert!(
            harness.drain_requests().is_empty(),
            "the pick routed no request"
        );
    });
}

/// US-94/S6 (W-20): Escape closes the open picker without dispatching
/// — the zero-dispatch contract re-verified through the chrome change
/// on the user-channel path (the seam-opened twin is the labels
/// suite's `us6_s2`; the dismissal restore's deep assertions stay
/// there — one behavior, one test). The modal-dismiss reachability
/// inventory re-verifies green in the structural suite (expected: zero
/// changes — the escape grammar is untouched).
#[test]
fn us94_s6_escape_closes_without_dispatch() {
    let (state, _task0) = priority_fixture();
    run_journey(state, move |harness| {
        open_detail_first_card(&mut *harness);
        walk_to(&mut *harness, "Importance");
        harness.stroke(parse("Return").expect("Return parses"));
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().global::<DropdownFacts>().get_open(),
            "the picker opened"
        );
        harness.stroke(parse("Down").expect("Down parses"));
        harness.driver.advance_time(0);
        harness.stroke(parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().global::<DropdownFacts>().get_open(),
            "Escape closed the flyout"
        );
        assert!(
            !harness.handle.window().get_task_model().importance_open,
            "the adapter settled the dismissal"
        );
        harness.assert_commands(&[]);
        assert!(harness.drain_requests().is_empty(), "Escape never selects");
    });
}

/// Opens the due editor over the fixture's first card through the
/// pointer channel (the action-roundup suite's preamble: the today
/// view's card affordance).
fn open_due_editor(harness: &mut Harness) {
    harness.press(ActionId::NavFocusDown);
    harness.press(ActionId::NavNextView);
    harness.press(ActionId::NavNextView);
    harness.driver.click_by_label("Edit due date");
    harness.driver.advance_time(0);
}

/// US-95/S1 (W-21): the time-field quick list opens through its
/// chevron's user channel, its rows mount window-side, and the panel
/// `FocusScope`'s ladder is unchanged — the arrows move the class
/// facts' highlight, Escape closes the topmost child only (the editor
/// survives), zero dispatches. The grey panel ring + blue cursor rows
/// are the MenuShell/MenuRow absorption's pixels: the probe tier's
/// seams (`menu_shell_probe_tests.rs::us94_s4`/`us94_s5`) and the
/// quick-list goldens' re-baseline own them.
///
/// CLOCK CONSTRAINT (the §6.1 law): the quick list's open-time
/// highlight anchors on the nearest quarter-hour slot to the editor's
/// captured seed — the device now's local time-of-day unless a
/// picker-held time exists (r4 D26/N-6's scroll-to-nearest;
/// `src/adapter/refresh.rs`'s `time_open_seed`). Without the frozen
/// clock a run whose wall clock falls in 23:45–24:00 anchors on the
/// LAST slot (95 of 96) and the Down clamp keeps it there — the
/// CI-only `left: 95 / right: 96` failure of 2026-12-15. The frozen
/// clock seam (`fixture::PINNED_NOW`, 12:00 UTC) pins the seed to a
/// mid-list quarter on every machine and zone, so the asserted
/// `anchor + 1` (the ladder's routing, the anchor read is the driven
/// state) always has room to move.
#[test]
fn us95_s1_quick_list_flyout_grey_ring_blue_cursor() {
    let (_fixture, mut state) = fixture::journey_state();
    let task0_id = *state.tasks.keys().next().expect("fixture task");
    state
        .tasks
        .get_mut(&task0_id)
        .expect("fixture task")
        .duedate = Some(local_midnight(2030, 1, 30));
    let settings = UiSettings {
        clock: Some(fixture::PINNED_NOW),
        ..UiSettings::default()
    };
    run_journey_with_settings(state, settings, move |harness| {
        open_due_editor(&mut *harness);
        assert!(
            harness.handle.window().get_task_model().date_picker_open,
            "the due editor opened with its picker"
        );
        harness.driver.click_by_label("Quick times");
        harness.driver.advance_time(0);
        assert!(
            harness
                .handle
                .window()
                .global::<TimeFieldFacts>()
                .get_open(),
            "the chevron opened the quick list"
        );
        let rows = harness.driver.find_all_by_id("QuickListFlyout::flyout-row");
        assert!(!rows.is_empty(), "the quick-list rows mount while open");
        let anchor = harness
            .handle
            .window()
            .global::<TimeFieldFacts>()
            .get_highlight();
        harness.stroke(parse("Down").expect("Down parses"));
        harness.driver.advance_time(0);
        assert_eq!(
            harness
                .handle
                .window()
                .global::<TimeFieldFacts>()
                .get_highlight(),
            anchor + 1,
            "the panel FocusScope ladder still moves the highlight"
        );
        harness.stroke(parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert!(
            !harness
                .handle
                .window()
                .global::<TimeFieldFacts>()
                .get_open(),
            "Escape closed the quick list"
        );
        assert!(
            harness.handle.window().get_task_model().due_open,
            "the editor survived the child's close (topmost only)"
        );
        harness.assert_commands(&[]);
        assert!(
            harness.drain_requests().is_empty(),
            "the quick list routed nothing on its own"
        );
    });
}

/// US-95/S2 (W-22): the due editor's date-picker panel opens through
/// the editor path and its cell grammar is unchanged — the cursor
/// anchors on the seeded due (January 2030's deterministic grid), the
/// picker's arrows move it a day, Escape closes the editor clean, and
/// zero commands ride. The grey panel ring is the re-point's pixel
/// (the re-baselined `due-editor-datepicker` golden) — the panel's
/// border colour is not exposed as a journey seam.
#[test]
fn us95_s2_date_picker_panel_grey_ring() {
    let (fixture, mut state) = fixture::journey_state();
    state
        .tasks
        .get_mut(&fixture.task0)
        .expect("fixture task")
        .duedate = Some(local_midnight(2030, 1, 30));
    run_journey(state, move |harness| {
        open_due_editor(&mut *harness);
        assert!(
            harness.handle.window().get_task_model().date_picker_open,
            "the picker is default-open"
        );
        let cursor_index = |harness: &Harness| -> Option<usize> {
            let grid = harness.handle.window().get_task_model().date_grid;
            let mut flat = 0usize;
            for r in 0..grid.row_count() {
                let row = grid.row_data(r).expect("row");
                for c in 0..row.row_count() {
                    if row.row_data(c).expect("cell").cursor {
                        return Some(flat);
                    }
                    flat += 1;
                }
            }
            None
        };
        // January 2030 opens on a Tuesday: one Monday-first leading
        // blank puts the 30th at flat index 30 (the roundup suite's
        // deterministic anchor).
        assert_eq!(cursor_index(&*harness), Some(30), "the due anchors");
        // Down-in-field hands focus to the grid (the chunk-3
        // focus-on-mount seam) and arms the DatePicker context —
        // PickerRight resolves only there (the roundup suite's
        // recorded grammar).
        harness.stroke(parse("Down").expect("Down parses"));
        harness.driver.advance_time(0);
        harness.press(ActionId::PickerRight);
        harness.driver.advance_time(0);
        assert_eq!(cursor_index(&*harness), Some(31), "one day forward");
        harness.stroke(parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_task_model().date_picker_open,
            "the editor closed clean"
        );
        harness.assert_commands(&[]);
        assert!(
            harness.drain_requests().is_empty(),
            "the picker's grammar routed nothing on its own"
        );
    });
}

/// US-95/S3 (W-23): the board colour strip arms through the action,
/// the masked walk reaches the grid stop, and a Return picks the
/// armed swatch — routing the exact pre-round `SetBoardColor` and
/// ending the flow (the pointer-pick twin is the m3b suite's
/// `us1_s2`; this journey owns the keyboard path through the
/// re-chromed panel). The grid's cursor arms on the armed board's
/// palette index (recognition over recall); the fixture board's empty
/// colour echoes no ring, so the cursor clamps to slot 0. The
/// selected swatch's selection-ink ring is the probe tier's
/// (`colour_picker_assembly_probe_tests.rs::us95_s4`) plus the
/// strip/labels goldens' re-baseline.
#[test]
fn us95_s3_board_colour_strip_grey_ring_and_selected_swatch() {
    let (_fixture, state) = fixture::journey_state();
    let board = state.boards.values().next().expect("fixture board").id;
    let armed_hex = state
        .boards
        .get(&board)
        .expect("the armed board")
        .color
        .as_str()
        .to_owned();
    let derived = taskboard_ui_slint::presentation::derived_swatches();
    let armed_index = derived
        .iter()
        .position(|hex| *hex == armed_hex)
        .unwrap_or(0);
    let expected = derived[armed_index].clone();
    run_journey(state, move |harness| {
        harness.press(ActionId::BoardColorEdit);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_board_color_strip_open(),
            "the action armed the strip"
        );
        // The masked walk reaches the grid stop (the strip's stop 4 —
        // panel scope, entry field, SV, hue, grid; the m3b suite's
        // raw-Tab walk idiom).
        tab_to(&mut *harness, "Board colour palette");
        assert_eq!(
            harness
                .handle
                .window()
                .global::<MaskWalkFacts>()
                .get_cursor(),
            4,
            "the walk's cursor sits on the grid stop"
        );
        harness.stroke(parse("Return").expect("Return parses"));
        harness.driver.advance_time(0);
        harness.assert_commands(&[StateCommand::SetBoardColor {
            board,
            color: taskboard_domain::Color::new(&expected),
        }]);
        assert!(
            !harness.handle.window().get_board_color_strip_open(),
            "the commit ends the flow"
        );
        assert!(
            harness.drain_requests().is_empty(),
            "the pick routed no request"
        );
    });
}
