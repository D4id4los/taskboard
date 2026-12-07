// SPDX-License-Identifier: AGPL-3.0-only

//! The M3b overlay-stacking journeys (#1254 stage A): the raw-pointer
//! and raw-chord pins over the window-level host stacks — the sweep's
//! behavior halves on the real `AppWindow`.
//!
//! The pointer facts these journeys pin are the HOST GRAMMAR's
//! today-outcomes (the dismissal underlay of a later-mounted host is
//! hit-tested before every earlier host's panel). The operator has
//! since RULED R-1 (2026-12-04, the hybrid: the child surfaces nest,
//! the independents run one at a time) and C-4(a): stage B's chunks
//! flip the pinned outcomes those rulings replace and re-pin the
//! flipping journeys in the same commits. The flip-target pins carry
//! `currently_pins` names and read as stage-A debt until then
//! (`us1_s2` flips in B2a, `us2_s2` in B2b; the `us4_s2` setter
//! stacks were re-pinned by chunk B3 — the modality rule,
//! closes-the-other). No pin may be weakened to pass.
//!
//! Pair table: `tests/inventory/overlay_host_stacking_inventory.rs`;
//! doc annex: `docs/widget_interactions.org` ("Stacked window-level
//! overlay hosts", the stage-A record — the law text lands in B4).

use crate::journeys_support::{open_setter, press_preset, state_habit, walk_open, window_end_utc};
use crate::support;
use slint::ComponentHandle as _;
use slint::Model as _;
use support::driver::JourneyDriver as _;
use support::fixture;
use support::harness::Harness;

use taskboard_ui_slint::actions::ActionId;
use taskboard_ui_slint::keymap::Preset;

/// The recorded point of a labelled element's clickable surface (the
/// accessible-button match when a container shares the label),
/// captured BEFORE a newer host mount can cover it — never
/// element-query under a mounted overlay (#1023) — and after the
/// settle pass (the fresh-mount layout delivery: a clock tick plus a
/// parked hover, the menu-shell probe's recorded idiom).
fn point_of(harness: &mut Harness, label: &str) -> (f32, f32) {
    harness.driver.advance_time(0);
    harness.driver.hover_at(1.0, 99_999.0);
    harness.driver.advance_time(0);
    let candidates = harness.driver.find_all_by_label(label);
    let element = candidates
        .iter()
        .find(|e| e.is_accessible_button())
        .or_else(|| candidates.first())
        .unwrap_or_else(|| panic!("the element {label:?} is mounted"));
    support::driver::centre(element)
}

/// The `KeyboardState` menu mount bit (the `us4_s2` chord legs' read).
fn menu_open(harness: &Harness) -> bool {
    harness
        .handle
        .window()
        .global::<taskboard_ui_slint::KeyboardState>()
        .get_menu_open()
}

/// The `KeyboardState` undo-picker mount bit (the `us4_s2` chord
/// legs' read).
fn undo_picker_open(harness: &Harness) -> bool {
    harness
        .handle
        .window()
        .global::<taskboard_ui_slint::KeyboardState>()
        .get_undo_picker_open()
}

// -- US-1: the editor + picker pair (the #1206 contract face) ----------
// (The picker-mount re-anchoring's geometry pins live at the probe
// layer — the om suite's `om_us2_s2_*` disjointness / keep-alive
// tests; the journey layer adds the raw-click consumption, not a
// duplicate.)

/// `us1_s2` (US-1/S2, the ruled contract — M3b B2a): the picker is
/// the editor host's nested child panel (no underlay of its own), so
/// with the picker open ONE raw click aimed at the editor's clear
/// affordance reaches the affordance directly — the staged clear
/// routes `edited("")` on the first click, the editor stays armed,
/// and nothing dismisses. (Stage A pinned the two-click path through
/// the picker's window-level underlay; chunk B2a flipped it.)
#[test]
fn us1_s2_editor_affordance_click_reaches_editor_under_picker() {
    let (_fixture, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        // The editor opens with the picker default-open (r4 D25);
        // close it via the toggle so the buffer can be typed first.
        harness.driver.click_by_label("Edit due date");
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_task_model().date_picker_open);
        harness.driver.click_by_label("Calendar");
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        assert!(!harness.handle.window().get_task_model().date_picker_open);
        harness.clear_seeded();
        harness.type_text("2030-03-01");
        // Record the affordance's point while it is uncovered.
        let clear_point = point_of(harness, "Clear");
        harness.driver.click_by_label("Calendar");
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        {
            let window = harness.handle.window();
            assert!(window.get_task_model().date_picker_open);
            assert!(window.get_task_model().due_open, "the editor is armed");
            assert_eq!(window.get_task_model().due_text, "2030-03-01");
        }

        // ONE click: the child mounts no underlay, so the pointer
        // path delivers it to the affordance.
        harness.driver.click_at(clear_point.0, clear_point.1);
        harness.driver.advance_time(0);
        let window = harness.handle.window();
        assert!(
            window.get_task_model().due_text.is_empty(),
            "the first click reaches the clear affordance (the staged \
             clear routed edited(\"\"))"
        );
        assert!(
            window.get_task_model().due_open,
            "the affordance's click is never a dismissal: the editor stays armed"
        );
        assert!(
            window.get_task_model().date_picker_open,
            "the affordance's click never closes the child"
        );
    });
}

/// `us1_s3` (US-1/S3's ladder leg, the ruled C-4(a) — M3b B2a): with
/// the picker open, a raw click OUTSIDE the editor panel closes only
/// the child (the editor host's underlay resolves child-first); the
/// editor and its typed buffer stay armed. The click that follows,
/// with the child gone, settles the editor (the pre-M3b law).
#[test]
fn us1_s3_outside_click_closes_only_the_picker_then_settles_the_editor() {
    let (fixture, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        harness.driver.click_by_label("Edit due date");
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_task_model().date_picker_open);
        harness.driver.click_by_label("Calendar");
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        assert!(!harness.handle.window().get_task_model().date_picker_open);
        harness.clear_seeded();
        harness.type_text("2030-03-01");
        harness.driver.click_by_label("Calendar");
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_task_model().date_picker_open);
        assert_eq!(
            harness.handle.window().get_task_model().due_text,
            "2030-03-01"
        );
        harness.engine.drain();

        // Click 1, outside the editor panel (the window's top-left
        // corner, above the detail surface's field rows).
        harness.driver.click_at(2.0, 2.0);
        harness.driver.advance_time(0);
        {
            let window = harness.handle.window();
            assert!(
                !window.get_task_model().date_picker_open,
                "the outside click closes the child"
            );
            assert!(
                window.get_task_model().due_open,
                "the outside click closes ONLY the child: the editor stays armed"
            );
            assert_eq!(
                window.get_task_model().due_text,
                "2030-03-01",
                "the typed buffer survives the child's dismissal"
            );
            assert!(
                harness.engine.drain().is_empty(),
                "closing the child dispatches nothing"
            );
        }

        // Click 2, the same point: the child is gone, so the parent
        // resolves — the parseable buffer commits.
        harness.driver.click_at(2.0, 2.0);
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_task_model().due_open,
            "the second outside click settles the editor"
        );
        harness.assert_commands(&[taskboard_domain::StateCommand::UpdateTask {
            id: fixture.task1,
            changes: taskboard_domain::TaskChanges {
                duedate: Some(Some(window_end_utc(2030, 3, 1))),
                ..taskboard_domain::TaskChanges::default()
            },
        }]);
    });
}

// -- US-2: the track panel + grid pair (the discriminating pair) ------

/// `us2_s2` (the sweep's discriminating pair): with the track form's
/// date grid open over the entries panel, a raw click on the panel
/// area the grid does not cover (the date row — the grid's own
/// anchor, uncovered by G-2) resolves through the grid's dismissal
/// underlay — the grid drops and the toggle does NOT act — and the
/// SECOND click at the same point reaches the panel's toggle (the
/// grid re-opens).
///
/// STAGE-A DEBT PIN (`currently_pins`, AGENTS §5): the operator has
/// ruled R-1 = the hybrid + C-4(a) (2026-12-04) — under the ruled
/// contract this click reaches the aimed panel control DIRECTLY (one
/// click, the nested child panel), and the UX plan's US-2/S2
/// acceptance names exactly that flip. Chunk B2b re-pins this
/// journey to the ruled outcome in its own commit; until then this
/// pins the two-click path the ruling retires.
#[test]
fn us2_s2_panel_click_currently_pins_dismiss_then_second_click_lands() {
    let (_fx, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        press_preset(&mut *harness, Preset::Standard, ActionId::NavFocusDown);
        press_preset(&mut *harness, Preset::Standard, ActionId::TaskEdit);
        harness.driver.click_by_label("Time entries");
        harness.driver.advance_time(0);
        harness.handle.window().invoke_track_form_add_requested();
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_track_form_open());

        // Record the toggle's point while the grid is closed.
        let toggle_point = point_of(harness, "Calendar");
        harness.driver.click_by_label("Calendar");
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_track_form_grid_open(),
            "the calendar toggle opened the grid overlay"
        );

        // Click 1 on the uncovered panel area: the grid's underlay
        // consumes it (the grid drops; the toggle does not act).
        harness.driver.click_at(toggle_point.0, toggle_point.1);
        harness.driver.advance_time(0);
        {
            let window = harness.handle.window();
            assert!(
                !window.get_track_form_grid_open(),
                "the panel click dismisses the grid first (the \
                 underlay law's two-click path)"
            );
            assert!(
                window.get_track_form_open(),
                "the form survives the grid's dismissal"
            );
        }

        // Click 2: the same point reaches the panel's toggle.
        harness.driver.click_at(toggle_point.0, toggle_point.1);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_track_form_grid_open(),
            "the second click lands on the panel (the grid re-opens)"
        );
    });
}

/// `us2_s3`: with the grid open, a day-cell click lands the picked
/// date in the form's date field — the child picker completes (the
/// grid drops, its flag mirrors the ended level) and the parent form
/// formats the returned date into its date text.
#[test]
fn us2_s3_grid_day_click_lands_in_form_field() {
    let (_fx, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        press_preset(&mut *harness, Preset::Standard, ActionId::NavFocusDown);
        press_preset(&mut *harness, Preset::Standard, ActionId::TaskEdit);
        harness.driver.click_by_label("Time entries");
        harness.driver.advance_time(0);
        harness.handle.window().invoke_track_form_add_requested();
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        harness.driver.click_by_label("Calendar");
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_track_form_grid_open());

        // A day-cell click lands the date in the form's field (the
        // 15th is in-month for the seeded draft's grid, cell index
        // 1 + 14 — the row offset plus the month day).
        harness
            .handle
            .window()
            .invoke_track_form_day_clicked(1 + 14);
        harness.driver.advance_time(0);

        let window = harness.handle.window();
        assert!(
            !window.get_track_form_grid_open(),
            "the day click completes the child picker (the grid drops)"
        );
        assert!(
            !window.get_track_form_date_text().is_empty(),
            "the picked date lands in the form's date field"
        );
    });
}

// -- US-3: the modal + dropdown pair (#813's sanctioned order) --------

/// `us3_s1`: with the capture modal up, its target-board field arms
/// the ONE generic dropdown host — the deliberately-last mount (#813)
/// — whose flyout paints and hit-tests above the modal scrim.
#[test]
fn us3_s1_dropdown_mounts_above_modal_scrim() {
    let (state, _board_a, _board_b, _idx) = crate::journeys_support::two_board_state_pinned();
    support::harness::run_journey(state, move |harness| {
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::CaptureQuick);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_capture_open());

        harness.driver.click_by_label("Capture target");
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);

        let facts = harness
            .handle
            .window()
            .global::<taskboard_ui_slint::DropdownFacts>();
        assert!(facts.get_open(), "the field click armed the dropdown host");
        assert!(
            facts.get_consumer() == taskboard_ui_slint::DropdownConsumer::CaptureTarget,
            "the capture modal's consumer discriminates the flyout"
        );
        assert!(
            harness.handle.window().get_capture_open(),
            "the modal stays up under the flyout"
        );
    });
}

/// `us3_s2` (#813's behavioral face): with the capture modal up and
/// its dropdown flyout open, a raw click on a flyout row acts (the
/// pick lands) and never resolves the modal — no accept, no dismiss.
#[test]
fn us3_s2_flyout_row_click_reaches_row_above_modal() {
    let (state, _board_a, _board_b, idx) = crate::journeys_support::two_board_state_pinned();
    support::harness::run_journey(state, move |harness| {
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::CaptureQuick);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_capture_open());

        harness.driver.click_by_label("Capture target");
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        assert!(
            harness
                .handle
                .window()
                .global::<taskboard_ui_slint::DropdownFacts>()
                .get_open()
        );

        // The raw click on the flyout row (hit-tested above the
        // modal's scrim by the #813 mount order). The row's point
        // reads the host's mirrored facts, never the element query:
        // the virtualized ListView's fresh rows report stale geometry
        // (#1023's class). Rows are space-6 tall (the flyout's
        // one-space-6 pitch, `dropdown-flyout.slint`); the flyout's
        // rows ARE the capture options (option 0 is the inbox), so
        // the row index is the capture index.
        let facts = harness
            .handle
            .window()
            .global::<taskboard_ui_slint::DropdownFacts>();
        let row = usize::try_from(idx).expect("the capture index indexes the flyout");
        assert_eq!(
            facts
                .get_rows()
                .row_data(row)
                .expect("the flyout carries the board's row")
                .label
                .as_str(),
            "Zeta Project",
            "the flyout's row discriminates the second board"
        );
        let row_x = facts.get_anchor_x() + facts.get_anchor_width() / 2.0;
        #[allow(clippy::cast_precision_loss)] // a bounded row index into a pixel offset
        let row_y = facts.get_panel_y() + 24.0 * (row as f32 + 0.5);
        harness.driver.click_at(row_x, row_y);
        harness.driver.advance_time(0);

        let window = harness.handle.window();
        assert_eq!(
            window.get_capture_target_index(),
            idx,
            "the flyout row's click lands the pick above the modal"
        );
        assert!(
            window.get_capture_open(),
            "the row click never resolves the modal (no accept, no \
             dismiss — the modal is untouched)"
        );
        assert!(
            !window
                .global::<taskboard_ui_slint::DropdownFacts>()
                .get_open(),
            "the select-close drops the flyout"
        );
    });
}

// -- US-4: the modality rule (one independent overlay at a time) -----

/// The three independent popovers' open bits, read together.
#[derive(Debug, PartialEq, Eq)]
struct Popovers {
    setter: bool,
    quota: bool,
    pause: bool,
}

fn popovers(harness: &Harness) -> Popovers {
    let window = harness.handle.window();
    Popovers {
        setter: window.get_timer_setter_open(),
        quota: window.get_habits_quota_open(),
        pause: window.get_habits_pause_open(),
    }
}

/// `us4_s1` (UX plan §4 US-4/S1 — re-pinned by chunk B3 to the ruled
/// modality, closes-the-other): one independent overlay at a time is a
/// STRUCTURAL ADAPTER INVARIANT, not an accident of the pointer
/// grammar. Each opener of the popover family settles its armed
/// siblings before it arms itself — the setter's open seam closes an
/// armed quota and an armed pause editor, the quota's arming arm
/// closes an armed setter and pause, the pause opener's arms close an
/// armed setter and quota. The openers fire through their existing
/// seams (the direct pointer route is underlay-exclusive: the first
/// host's layer consumes the second opener's click — the leg below
/// keeps that fact).
#[test]
fn us4_s1_exclusive_pair_opener_pinned() {
    let (_fx, mut state) = fixture::journey_state();
    let board = taskboard_domain::order::live_boards(&state)[0].id;
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);
        let quota_point = point_of(harness, "0/2");
        open_setter(harness);
        assert_eq!(
            popovers(harness),
            Popovers {
                setter: true,
                quota: false,
                pause: false
            }
        );

        // The pointer face (unchanged by B3): with the setter armed,
        // the quota opener's click is consumed by the setter's host
        // layer — the quota never arms while the setter stays.
        harness.driver.click_at(quota_point.0, quota_point.1);
        harness.driver.advance_time(0);
        assert!(!harness.handle.window().get_habits_quota_open());

        // The setter's Escape doorway arm dismisses it; the same
        // click then arms the quota (no dead zone).
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert!(!harness.handle.window().get_timer_setter_open());
        harness.driver.click_at(quota_point.0, quota_point.1);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_habits_quota_open());

        // The structural invariant, the setter's open seam over the
        // armed quota: the quota closes, the setter arms.
        harness.handle.window().invoke_timers_setter_opened();
        harness.driver.advance_time(0);
        assert_eq!(
            popovers(harness),
            Popovers {
                setter: true,
                quota: false,
                pause: false
            },
            "the setter's open seam closes the armed quota (closes-the-other)"
        );

        // The pause opener's seam over the armed setter: the setter
        // closes, the pause editor arms.
        harness.handle.window().invoke_habits_pause_asked(0);
        harness.driver.advance_time(0);
        assert_eq!(
            popovers(harness),
            Popovers {
                setter: false,
                quota: false,
                pause: true
            },
            "the pause opener closes the armed setter (closes-the-other)"
        );

        // The quota's arming arm over the armed pause editor: the
        // pause closes, the quota arms.
        harness.handle.window().invoke_habits_quota_edit_asked(0);
        harness.driver.advance_time(0);
        assert_eq!(
            popovers(harness),
            Popovers {
                setter: false,
                quota: true,
                pause: false
            },
            "the quota's arming arm closes the armed pause editor (closes-the-other)"
        );

        // The pause opener's EFFECT arm (the chord/menu route) over
        // the armed quota: the quota closes, the pause editor arms.
        harness.handle.dispatch_action(ActionId::HabitPause);
        harness.driver.advance_time(0);
        assert_eq!(
            popovers(harness),
            Popovers {
                setter: false,
                quota: false,
                pause: true
            },
            "the HabitPauseOpen effect closes the armed quota (closes-the-other)"
        );
    });
}

/// `us4_s1`, the remaining ordered pairs (the same structural
/// invariant, the other opener arms): the pause opener's SEAM arm
/// over the armed quota, the setter's open seam over the armed pause
/// editor, the quota's arming seam over the armed setter — each
/// closes the armed sibling before it arms.
#[test]
fn us4_s1_the_remaining_opener_arms_close_their_siblings() {
    let (_fx, mut state) = fixture::journey_state();
    let board = taskboard_domain::order::live_boards(&state)[0].id;
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);
        harness.handle.window().invoke_habits_quota_edit_asked(0);
        harness.driver.advance_time(0);
        assert_eq!(
            popovers(harness),
            Popovers {
                setter: false,
                quota: true,
                pause: false
            }
        );

        // The pause opener's SEAM arm over the armed quota: the quota
        // closes, the pause editor arms.
        harness.handle.window().invoke_habits_pause_asked(0);
        harness.driver.advance_time(0);
        assert_eq!(
            popovers(harness),
            Popovers {
                setter: false,
                quota: false,
                pause: true
            },
            "the pause seam closes the armed quota (closes-the-other)"
        );

        // The setter's open seam over the armed pause editor: the
        // pause closes, the setter arms.
        harness.handle.window().invoke_timers_setter_opened();
        harness.driver.advance_time(0);
        assert_eq!(
            popovers(harness),
            Popovers {
                setter: true,
                quota: false,
                pause: false
            },
            "the setter's open seam closes the armed pause editor (closes-the-other)"
        );

        // The quota's arming seam over the armed setter: the setter
        // closes, the quota arms.
        harness.handle.window().invoke_habits_quota_edit_asked(0);
        harness.driver.advance_time(0);
        assert_eq!(
            popovers(harness),
            Popovers {
                setter: false,
                quota: true,
                pause: false
            },
            "the quota's arming arm closes the armed setter (closes-the-other)"
        );

        // Escape leaves the quota (its own dismissal).
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert_eq!(
            popovers(harness),
            Popovers {
                setter: false,
                quota: false,
                pause: false
            }
        );
    });
}

/// `us4_s2` (the stage-A record of the CHORD ROUTES over armed
/// independent popovers — the stage-3 review's sweep revision, the
/// journey oracle that refuted the original sweep's quota claim):
/// the resolution walks the mask-truncated chain (`visible_chain`,
/// D11/D12), so the two armed popovers split. This journey pins the
/// QUOTA face; the setter face is the sibling journey's.
///
/// The habit QUOTA arms a TOTAL mask (`ContextId::HabitQuota` is in
/// every preset's masks list; the visible chain truncates to
/// `[HabitQuota]`) — the Global-bound menu and undo-picker chords
/// CANNOT resolve over it: the quota is keyboard-exclusive with
/// every chord-opened host (the pair table's `ExclusiveByMask` rows;
/// the pointer route is underlay-exclusive the same way). These
/// outcomes are the mask law, not a takeover gap — chunk B3 does not
/// flip them.
#[test]
fn us4_s2_the_quota_mask_blocks_the_chords() {
    let (_fx, mut state) = fixture::journey_state();
    let board = taskboard_domain::order::live_boards(&state)[0].id;
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);

        // Arm the quota (the card's quota-phrase affordance), then
        // NEITHER Global chord resolves — no menu, no picker, the
        // quota stays armed and owns the keyboard.
        let quota_point = point_of(harness, "0/2");
        harness.driver.click_at(quota_point.0, quota_point.1);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_habits_quota_open());
        harness.stroke(
            taskboard_ui_slint::keymap::stroke::parse("Ctrl+Shift+m").expect("chord parses"),
        );
        harness.driver.advance_time(0);
        assert!(
            !menu_open(harness),
            "the menu chord never resolves over the armed quota (the \
             total mask truncates the chain below HabitQuota)"
        );
        harness.stroke(
            taskboard_ui_slint::keymap::stroke::parse("Ctrl+Shift+e").expect("chord parses"),
        );
        harness.driver.advance_time(0);
        assert!(
            !undo_picker_open(harness),
            "the undo-picker chord never resolves over the armed \
             quota (the same mask truncation)"
        );
        assert!(harness.handle.window().get_habits_quota_open());
        // The quota's own dismissal (its mask head's Escape binding).
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert!(!harness.handle.window().get_habits_quota_open());
    });
}

/// `us4_s2` (UX plan §4 US-4/S2 — re-pinned by chunk B3 to the ruled
/// modality): the timer SETTER arms NO key mask, so the Global-bound
/// menu and undo-picker chords resolve over it — and the chords'
/// takeover settles the armed popover BEFORE the host mounts. The
/// stage-A `StackedAccepted` stacks are gone: the setter is closed once
/// the chord's host is up, and bare Escape then reaches the host's
/// own scope (the stage-A doorway wrinkle — the first Escape closing
/// the SETTER under the floating host — is retired with the stack).
#[test]
fn us4_s2_chord_takeover_closes_armed_vm_modal() {
    let (_fx, mut state) = fixture::journey_state();
    let board = taskboard_domain::order::live_boards(&state)[0].id;
    state_habit(&mut state, board);
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);

        // The menu chord over the armed setter.
        open_setter(harness);
        assert!(harness.handle.window().get_timer_setter_open());
        harness.stroke(
            taskboard_ui_slint::keymap::stroke::parse("Ctrl+Shift+m").expect("chord parses"),
        );
        harness.driver.advance_time(0);
        assert!(
            menu_open(harness),
            "the menu chord resolves over the mask-less setter"
        );
        assert!(
            !harness.handle.window().get_timer_setter_open(),
            "the OpenMenu takeover closes the armed setter before the \\
             menu mounts (ExclusiveByAdapter — no stack)"
        );
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert!(
            !menu_open(harness),
            "with the setter closed, bare Escape reaches the menu's own \\
             scope and closes it"
        );

        // The undo-picker chord over a re-armed setter.
        open_setter(harness);
        assert!(harness.handle.window().get_timer_setter_open());
        harness.stroke(
            taskboard_ui_slint::keymap::stroke::parse("Ctrl+Shift+e").expect("chord parses"),
        );
        harness.driver.advance_time(0);
        assert!(
            undo_picker_open(harness),
            "the undo-picker chord resolves over the mask-less setter"
        );
        assert!(
            !harness.handle.window().get_timer_setter_open(),
            "the UndoBranchesOpen takeover closes the armed setter \\
             (ExclusiveByAdapter — no stack)"
        );
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert!(
            !undo_picker_open(harness),
            "bare Escape reaches the picker's own scope and closes it"
        );
        assert!(!harness.handle.window().get_timer_setter_open());

        // The armed PAUSE EDITOR arms no key mask either (the
        // setter's shape): both chords resolve over it and the
        // takeovers close it before the host mounts.
        harness.handle.window().invoke_habits_pause_asked(0);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_habits_pause_open());
        harness.stroke(
            taskboard_ui_slint::keymap::stroke::parse("Ctrl+Shift+m").expect("chord parses"),
        );
        harness.driver.advance_time(0);
        assert!(
            menu_open(harness),
            "the menu chord resolves over the mask-less pause editor"
        );
        assert!(
            !harness.handle.window().get_habits_pause_open(),
            "the OpenMenu takeover closes the armed pause editor \
             (ExclusiveByAdapter — no stack)"
        );
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert!(
            !menu_open(harness),
            "bare Escape reaches the menu's own scope and closes it"
        );

        harness.handle.window().invoke_habits_pause_asked(0);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_habits_pause_open());
        harness.stroke(
            taskboard_ui_slint::keymap::stroke::parse("Ctrl+Shift+e").expect("chord parses"),
        );
        harness.driver.advance_time(0);
        assert!(
            undo_picker_open(harness),
            "the undo-picker chord resolves over the mask-less pause editor"
        );
        assert!(
            !harness.handle.window().get_habits_pause_open(),
            "the UndoBranchesOpen takeover closes the armed pause editor \
             (ExclusiveByAdapter — no stack)"
        );
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert!(
            !undo_picker_open(harness),
            "bare Escape reaches the picker's own scope and closes it"
        );
        assert!(!harness.handle.window().get_habits_pause_open());
    });
}

/// The "Calendar grid" scope's realized window-space origin and size
/// (the picker panel's rect: the grid scope is the picker's root).
fn picker_grid_origin(harness: &Harness) -> (f32, f32) {
    let grid = harness
        .driver
        .find_by_label("Calendar grid")
        .expect("the picker's grid scope mounts while the picker is open");
    let origin = grid.absolute_position();
    (origin.x, origin.y)
}

/// The reading-order index of the grid's first blank cell (the
/// model's flat grid and the mounted `day-cell` repetition share the
/// order).
fn first_blank_cell(harness: &Harness) -> Option<usize> {
    harness
        .handle
        .window()
        .get_task_model()
        .date_grid
        .iter()
        .flat_map(|row| row.iter().collect::<Vec<_>>())
        .position(|cell| cell.blank)
}

/// The scheduled editor with a junk buffer and its default-open
/// picker — the mount the dead-space legs address (the due editor's
/// picker sits below the detail's field rows; this one lies over
/// them). Returns the harness seeded.
fn scheduled_editor_with_junk(harness: &mut Harness) {
    harness.press(ActionId::NavFocusDown);
    harness.press(ActionId::NavFocusDown);
    harness.press(ActionId::NavNextView);
    harness.press(ActionId::NavNextView);
    harness.driver.click_by_label("Edit start date");
    harness.driver.advance_time(0);
    harness.type_text("soon");
    let window = harness.handle.window();
    assert!(
        window.get_task_model().scheduled_open && window.get_task_model().date_picker_open,
        "the scheduled editor arms with its default-open picker"
    );
    assert_eq!(
        window.get_task_model().scheduled_text,
        "soon",
        "the junk buffer is typed"
    );
    assert!(
        harness.engine.drain().is_empty(),
        "typing junk dispatches nothing"
    );
}

/// The armed-with-junk oracle after a press inside the picker's dead
/// space: the child closes, the editor and its buffer stay, nothing
/// dispatches.
fn assert_child_only_closed(harness: &mut Harness) {
    harness.driver.advance_time(0);
    {
        let window = harness.handle.window();
        assert!(
            !window.get_task_model().date_picker_open,
            "the dead-space click closes the child"
        );
        assert!(
            window.get_task_model().scheduled_open,
            "a click INSIDE the picker never settles the editor"
        );
        assert_eq!(
            window.get_task_model().scheduled_text,
            "soon",
            "the junk buffer survives — it is not click-away"
        );
    }
    assert!(
        harness.engine.drain().is_empty(),
        "closing the child dispatches nothing"
    );
}

/// `us1_s3`, the child's own dead space (the C-4(a) ladder, M3b B2a —
/// the stage-3 review's find): a press on the picker panel's padding
/// falls through the no-underlay child to the editor host's layers and
/// closes ONLY the child. (With the grid scope's click-to-focus on, the
/// same press moved focus into the grid and the field's `focus-lost`
/// settled the editor — junk discarded under a click inside the picker.)
#[test]
fn us1_s3_picker_padding_click_closes_only_the_picker() {
    let (_fixture, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness| {
        scheduled_editor_with_junk(harness);
        let (x, y) = picker_grid_origin(harness);
        harness.driver.click_at(x + 2.0, y + 2.0);
        assert_child_only_closed(harness);
    });
}

/// `us1_s3`, the blank-cell leg of the same ladder: a blank grid cell
/// mounts no live touch area, so the press is the picker's dead space —
/// it closes ONLY the child and leaves the junk buffer armed.
#[test]
fn us1_s3_blank_cell_click_closes_only_the_picker() {
    let (_fixture, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness| {
        scheduled_editor_with_junk(harness);
        let index = first_blank_cell(harness).expect("the grid mounts blank cells");
        let cells = harness.driver.find_all_by_id("DatePicker::day-cell");
        let point = support::driver::centre(
            cells
                .get(index)
                .unwrap_or_else(|| panic!("day cell {index} mounts")),
        );
        harness.driver.click_at(point.0, point.1);
        assert_child_only_closed(harness);
    });
}

/// The walk mask with the nested picker open (the stage-3 review's
/// pin on the retired picker-host arming, #1254): the mask is armed by
/// the `EditDate` flow alone (the adapter's site table) and its extent
/// is the degenerate one — the editor host's `walk-stops: 1` and the
/// grid scope's own push agree — in BOTH phases (the field's and the
/// grid's). A clamped control walk therefore never leaves the editor
/// unit, with or without the window-level picker host that used to
/// re-arm the same facts at its mount.
#[test]
fn us1_the_editor_unit_holds_the_degenerate_walk_mask_with_the_picker_open() {
    let (_fixture, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness| {
        let facts = |harness: &Harness| {
            let mask = harness
                .handle
                .window()
                .global::<taskboard_ui_slint::MaskWalkFacts>();
            (mask.get_armed(), mask.get_extent(), mask.get_cursor())
        };
        let grid_holds_focus = |harness: &Harness| {
            harness
                .handle
                .window()
                .global::<taskboard_ui_slint::KeyboardState>()
                .get_date_picker_grid()
        };
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        harness.driver.click_by_label("Edit due date");
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_task_model().date_picker_open,
            "the picker is default-open"
        );
        assert!(!grid_holds_focus(harness), "the field phase");
        assert_eq!(
            facts(harness),
            (true, 1, 0),
            "the field phase: armed, degenerate extent"
        );
        // The phase step back: the grid takes focus (the Down-in-field
        // hand-over), the editor and its picker stay.
        harness.stroke(taskboard_ui_slint::keymap::stroke::parse("Down").expect("Down"));
        harness.driver.advance_time(0);
        assert!(grid_holds_focus(harness), "the grid phase");
        {
            let window = harness.handle.window();
            assert!(
                window.get_task_model().due_open && window.get_task_model().date_picker_open,
                "the hand-over keeps the editor unit open"
            );
        }
        assert_eq!(
            facts(harness),
            (true, 1, 0),
            "the grid phase: armed, degenerate extent"
        );
        harness.assert_commands(&[]);
    });
}

/// `us4_s2`, chunk B3b (the operator's ruling Q28(a): NO exceptions —
/// every independent overlay opener closes any armed VM modal): the
/// REMAINING Global-bound openers — the command palette, the export
/// dialog, and the flow chords (quick capture, the focus overlay, the
/// review walk) — all resolve over the mask-less setter and pause
/// editor, and each closes the armed popover BEFORE its own surface
/// mounts (`ExclusiveByAdapter` — no stack). Each leg re-arms the
/// victim, fires the opener, asserts the victim closed with the
/// opener's surface up, then dismisses the opener's surface so the
/// next leg starts clean.
#[test]
#[allow(clippy::too_many_lines)]
fn us4_s2_the_remaining_global_openers_close_the_armed_vm_modal() {
    let (_fx, mut state) = fixture::journey_state();
    let board = taskboard_domain::order::live_boards(&state)[0].id;
    state_habit(&mut state, board);
    // The focus overlay mounts only over enabled focus settings (the
    // batch3b fixture's gate — `models.rs` mirrors the flow live only
    // when the timing exists), so the fixture carries them.
    let timing = taskboard_domain::focus::FocusTiming::try_new(
        chrono::TimeDelta::minutes(25),
        chrono::TimeDelta::minutes(5),
        chrono::TimeDelta::minutes(15),
        4,
    )
    .expect("positive timings");
    state.settings = taskboard_domain::SettingsSnapshot {
        focus_enabled: true,
        focus: Some(timing),
        ..taskboard_domain::SettingsSnapshot::default()
    };
    support::harness::run_journey_no_escape(state, move |harness| {
        harness.driver.advance_time(0);
        let escape = taskboard_ui_slint::keymap::stroke::parse("Escape").expect("Escape parses");

        // The palette chord over the armed setter.
        open_setter(harness);
        assert!(harness.handle.window().get_timer_setter_open());
        harness.handle.dispatch_action(ActionId::PaletteSearch);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_palette_open(),
            "the palette chord resolves over the mask-less setter"
        );
        assert!(
            !harness.handle.window().get_timer_setter_open(),
            "the OpenPalette arm closes the armed setter before the \
             palette mounts (ExclusiveByAdapter — no stack)"
        );
        harness.stroke(escape);
        harness.driver.advance_time(0);
        assert!(!harness.handle.window().get_palette_open());

        // The export dialog over the armed setter.
        open_setter(harness);
        assert!(harness.handle.window().get_timer_setter_open());
        harness.handle.dispatch_action(ActionId::ExportDialogOpen);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_export_dialog_mounted(),
            "the export dialog mounts"
        );
        assert!(
            !harness.handle.window().get_timer_setter_open(),
            "the ExportDialogOpen arm closes the armed setter before \
             the dialog mounts (ExclusiveByAdapter — no stack)"
        );
        harness.handle.dispatch_action(ActionId::ExportDialogClose);
        harness.driver.advance_time(0);
        assert!(!harness.handle.window().get_export_dialog_mounted());

        // The quick-capture chord over the armed setter.
        open_setter(harness);
        assert!(harness.handle.window().get_timer_setter_open());
        harness.handle.dispatch_action(ActionId::CaptureQuick);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_capture_open(),
            "the capture chord resolves over the mask-less setter"
        );
        assert!(
            !harness.handle.window().get_timer_setter_open(),
            "the BeginCapture arm closes the armed setter before the \
             capture overlay mounts (ExclusiveByAdapter — no stack)"
        );
        harness.stroke(escape);
        harness.driver.advance_time(0);
        assert!(!harness.handle.window().get_capture_open());

        // The focus-overlay toggle over the armed setter.
        open_setter(harness);
        assert!(harness.handle.window().get_timer_setter_open());
        harness.handle.dispatch_action(ActionId::FocusModeToggle);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_focus_overlay_open(),
            "the focus toggle resolves over the mask-less setter"
        );
        assert!(
            !harness.handle.window().get_timer_setter_open(),
            "the ToggleFocusMode open arm closes the armed setter \
             before the overlay mounts (ExclusiveByAdapter — no stack)"
        );
        harness.handle.dispatch_action(ActionId::FocusModeToggle);
        harness.driver.advance_time(0);
        assert!(!harness.handle.window().get_focus_overlay_open());

        // The review-walk chord over the armed setter.
        open_setter(harness);
        assert!(harness.handle.window().get_timer_setter_open());
        harness.handle.dispatch_action(ActionId::ReviewOpen);
        harness.driver.advance_time(0);
        assert!(
            walk_open(harness),
            "the review chord resolves over the mask-less setter"
        );
        assert!(
            !harness.handle.window().get_timer_setter_open(),
            "the OpenReviewWalk arm closes the armed setter before the \
             walk mounts (ExclusiveByAdapter — no stack)"
        );
        harness.stroke(escape);
        harness.driver.advance_time(0);
        assert!(!walk_open(harness));

        // The same five openers over the armed PAUSE EDITOR (the
        // setter's mask-less shape — the pair table's combined row).
        for opener in ["palette", "export", "capture", "focus", "review"] {
            harness.handle.window().invoke_habits_pause_asked(0);
            harness.driver.advance_time(0);
            assert!(harness.handle.window().get_habits_pause_open());
            match opener {
                "palette" => {
                    harness.handle.dispatch_action(ActionId::PaletteSearch);
                    harness.driver.advance_time(0);
                    assert!(
                        harness.handle.window().get_palette_open()
                            && !harness.handle.window().get_habits_pause_open(),
                        "the palette opener closes the armed pause editor"
                    );
                    harness.stroke(escape);
                    harness.driver.advance_time(0);
                    assert!(!harness.handle.window().get_palette_open());
                }
                "export" => {
                    harness.handle.dispatch_action(ActionId::ExportDialogOpen);
                    harness.driver.advance_time(0);
                    assert!(
                        harness.handle.window().get_export_dialog_mounted()
                            && !harness.handle.window().get_habits_pause_open(),
                        "the export opener closes the armed pause editor"
                    );
                    harness.handle.dispatch_action(ActionId::ExportDialogClose);
                    harness.driver.advance_time(0);
                    assert!(!harness.handle.window().get_export_dialog_mounted());
                }
                "capture" => {
                    harness.handle.dispatch_action(ActionId::CaptureQuick);
                    harness.driver.advance_time(0);
                    assert!(
                        harness.handle.window().get_capture_open()
                            && !harness.handle.window().get_habits_pause_open(),
                        "the capture opener closes the armed pause editor"
                    );
                    harness.stroke(escape);
                    harness.driver.advance_time(0);
                    assert!(!harness.handle.window().get_capture_open());
                }
                "focus" => {
                    harness.handle.dispatch_action(ActionId::FocusModeToggle);
                    harness.driver.advance_time(0);
                    assert!(
                        harness.handle.window().get_focus_overlay_open()
                            && !harness.handle.window().get_habits_pause_open(),
                        "the focus opener closes the armed pause editor"
                    );
                    harness.handle.dispatch_action(ActionId::FocusModeToggle);
                    harness.driver.advance_time(0);
                    assert!(!harness.handle.window().get_focus_overlay_open());
                }
                _ => {
                    harness.handle.dispatch_action(ActionId::ReviewOpen);
                    harness.driver.advance_time(0);
                    assert!(
                        walk_open(harness) && !harness.handle.window().get_habits_pause_open(),
                        "the review-walk opener closes the armed pause editor"
                    );
                    harness.stroke(escape);
                    harness.driver.advance_time(0);
                    assert!(!walk_open(harness));
                }
            }
        }
        assert!(!harness.handle.window().get_habits_pause_open());
    });
}
