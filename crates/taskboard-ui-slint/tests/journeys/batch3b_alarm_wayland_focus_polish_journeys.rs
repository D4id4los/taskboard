// SPDX-License-Identifier: AGPL-3.0-only

//! Batch 3b alarm, Wayland, focus & settings polish UX journeys (the
//! accepted UX journey plan's §8-nominated evidence file):
//! - US-59 (#1406, ruling 29b): the concentration overlay mounts on
//!   `ModalDialogHost` with the visible scrim; the scrim click and
//!   Escape close with zero commands; the dismissal grammar is
//!   exactly today's.
//! - US-60 (#1780): the full habit editor cancels with Escape (raw,
//!   insert-phase, Emacs `Ctrl+g`, the chevron click — one funnel)
//!   back to the recorded origin view with nothing dispatched, and
//!   the `Back` chevron advertises the dismiss binding (never the
//!   shadowed `NavFocusBoard` family).
//!
//! - US-61 (#1397, ruling 28a): the priority flyout stages headlessly
//!   through the counter mirror — the open edge fires, a pick
//!   commits and closes.
//!
//! (US-57's journeys live in `settings_surface_journeys.rs`; US-55's
//! and US-56's in `tests/probes/alarm_window_{drag,placement}_tests.rs`.)

include!(concat!(env!("OUT_DIR"), "/focus_overlay_host_probe.rs"));

use slint::Model as _;

use crate::habit_surface_journeys::state_habit;
use crate::support;
use support::driver::{DriverOptions, JourneyDriver as _};
use support::fixture;
use support::harness::Harness;
use taskboard_domain::StateCommand;
use taskboard_ui_slint::actions::ActionId;
use taskboard_ui_slint::keymap::stroke::parse;
use taskboard_ui_slint::keymap::{Keymap, Preset};

// -- US-59: the overlay speaks the dialog grammar (#1406) -------------

/// US-59/S1 (#1406 AC-3's scrim fact + the host mount): the host's
/// `scrim-color` observation seam reads the `Theme.scrim` token while
/// the overlay is open — the typed seam, never pixels — and the walk
/// mask arms with the host's `walk-stops: 1` (the migration's
/// idempotence with the composition's own ritual).
#[test]
fn us59_s1_overlay_mounts_on_the_host_with_the_scrim() {
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let window = FocusOverlayHostProbe::new()
                .expect("the probe window instantiates on the testing backend");
            window.show().expect("show on the testing platform");
            support::driver::advance_probe_clock(0);

            assert!(
                window.get_mask_extent() == 1,
                "the host armed the walk mask with its one walk stop"
            );
            assert_eq!(
                window.get_scrim_color(),
                window.get_theme_scrim(),
                "the dismissal layer paints the scrim token"
            );
            // The realized panel: the host's panel law produced real
            // geometry (the migration's pixel-equal placement claim,
            // typed as non-degenerate facts).
            assert!(window.get_panel_width() > 0.0);
            assert!(window.get_panel_height() > 0.0);
        },
    );
}

/// US-59/S2 (#1406 AC-2): a click on the scrim (outside the panel)
/// closes the overlay through the host's dismissal layer — the
/// retired backdrop's exact callback — with zero commands.
#[test]
fn us59_s2_scrim_click_closes_the_overlay() {
    let (_fixture, state) = focus_enabled_state_bound();
    support::harness::run_journey(state, move |harness| {
        harness.handle.dispatch_action(ActionId::FocusModeToggle);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_focus_overlay_open(),
            "the overlay opened"
        );

        // The scrim corner: the centered panel never reaches the
        // window's top-left region.
        harness.driver.click_at(10.0, 10.0);
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_focus_overlay_open(),
            "the scrim click closed the overlay"
        );
        harness.assert_commands(&[]);
    });
}

/// US-59/S3 (#1406 AC-1, the standing reachability re-proven on the
/// new mount): a raw Escape closes the overlay with zero commands —
/// the host carries no key handlers, the root capture layer routes.
#[test]
fn us59_s3_escape_closes_the_overlay_with_zero_commands() {
    let (_fixture, state) = focus_enabled_state_bound();
    support::harness::run_journey(state, move |harness| {
        harness.handle.dispatch_action(ActionId::FocusModeToggle);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_focus_overlay_open());

        harness.stroke(parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_focus_overlay_open(),
            "raw Escape closed the overlay"
        );
        harness.assert_commands(&[]);
    });
}

/// The focus fixture bound for the harness journeys (the fixture
/// tuple flattened; the golden fixture's board carries the focus
/// session's live entry).
fn focus_enabled_state_bound() -> (support::fixture::Fixture, taskboard_domain::AppState) {
    let (fx, mut state) = fixture::golden_state();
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
    (fx, state)
}

// -- US-60: the habit editor cancels with Escape (#1780) --------------

/// The editor-mount preamble: the fixture habit on the Today card
/// (Today first — the journey fixture mounts the Board root), the
/// habit editor variant mounted (the `habit_surface` journeys'
/// `us6_open_editor` shape over a Standard keymap harness).
fn open_habit_editor(harness: &mut Harness) {
    harness.handle.dispatch_action(ActionId::ViewToday);
    harness.driver.advance_time(0);
    let window = harness.handle.window();
    window.invoke_habits_row_activated(0);
    harness.driver.advance_time(0);
    harness.handle.dispatch_action(ActionId::HabitEdit);
    harness.driver.advance_time(0);
    assert_eq!(
        window.get_current_view(),
        taskboard_ui_slint::View::TaskDetail,
        "the editor mounts as the TaskDetail root"
    );
}

/// US-60/S1 (#1780): the editor mounts over the RECORDED origin (the
/// `#1303` law) — Today beneath, the habit subject seated.
#[test]
fn us60_s1_editor_mounts_over_the_recorded_origin() {
    let (_fx, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    let _habit = state_habit(&mut state, board);
    support::harness::run_journey(state, move |harness| {
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::ViewToday);
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_current_view(),
            taskboard_ui_slint::View::Today,
            "the origin view is Today"
        );
        open_habit_editor(&mut *harness);
        // The editor's own affordances seat the subject; the cancel
        // grammar's proof is US-60/S2's.
    });
}

/// US-60/S2 (#1780 AC-1): raw Escape cancels back to the recorded
/// origin with zero commands — and an armed shared edit flow discards
/// its buffer with the cancel (the funnel's `discard_edit`; the
/// re-opened editor mints the fresh draft from the stored row).
#[test]
fn us60_s2_escape_cancels_back_to_origin_with_zero_commands() {
    let (_fx, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    let habit = state_habit(&mut state, board);
    let stored_title = state
        .habits
        .habits
        .get(&habit)
        .map(|row| row.title.clone())
        .expect("fixture habit");
    support::harness::run_journey(state, move |harness| {
        harness.driver.advance_time(0);

        // Leg 1: the raw stroke over the clean mount.
        open_habit_editor(&mut *harness);
        harness.stroke(parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_current_view(),
            taskboard_ui_slint::View::Today,
            "the recorded origin restored"
        );
        assert_eq!(harness.engine.drain(), [], "zero commands");

        // Leg 2: the armed title flow discards with the cancel. The
        // arming pass drops the headless slint focus (the driver's
        // raw-stroke caveat: a raw stroke needs a focus owner), so
        // the funnel leg rides the binding's typed action — the raw
        // stroke grammar is leg 1 and the reachability probe's.
        open_habit_editor(&mut *harness);
        harness
            .handle
            .window()
            .invoke_habit_title_edited("changed title".into());
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::MenuDismiss);
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_current_view(),
            taskboard_ui_slint::View::Today,
            "the armed flow's cancel restored the origin"
        );
        assert!(
            harness.engine.drain().is_empty(),
            "the cancel commits nothing"
        );

        // The discard, observed: the re-opened editor mints the fresh
        // draft from the STORED row — the armed buffer died.
        open_habit_editor(&mut *harness);
        assert_eq!(
            harness.handle.window().get_habit_model().title,
            stored_title,
            "the armed buffer discarded with the cancel"
        );
    });
}

/// US-60/S2's insert-phase leg: with the shared title flow armed
/// (the field's `SetMode` insert phase — the resolver's mode tail
/// flipped under the editor), the dismiss verb still cancels cleanly:
/// the mask head wins over `ViInsert`'s `ModeNormal`. The
/// resolution-level proof is the keyscope unit pin
/// (`us60_s2_the_mask_head_wins_over_the_insert_phase`); the
/// journey-level leg rides the binding's typed action because the
/// arming pass drops the headless slint focus (the driver's raw-
/// stroke caveat) — the raw-stroke grammar is the reachability
/// probe's and the clean-mount leg's.
#[test]
fn us60_s2_insert_phase_escape_still_cancels() {
    let (_fx, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    state_habit(&mut state, board);
    support::harness::run_journey(state, move |harness| {
        harness.driver.advance_time(0);
        open_habit_editor(&mut *harness);

        // The field's keystroke arms the shared flow (mode Insert —
        // the resolver's mode tail flips under the editor).
        harness
            .handle
            .window()
            .invoke_habit_title_edited("typed".into());
        harness.driver.advance_time(0);

        harness.handle.dispatch_action(ActionId::MenuDismiss);
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_current_view(),
            taskboard_ui_slint::View::Today,
            "the insert phase does not swallow the editor's dismiss"
        );
        assert_eq!(harness.engine.drain(), [], "zero commands");
    });
}

/// US-60/S3 (#1780 AC-2 + AC-3): Emacs `Ctrl+g` ≡ raw Escape ≡ the
/// chevron click — one cancel funnel, the funnel's effect observed
/// once per gesture (origin restore, zero commands).
#[test]
fn us60_s3_chevron_click_escape_and_ctrl_g_share_one_funnel() {
    let (_fx, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    state_habit(&mut state, board);
    let settings = taskboard_ui_slint::UiSettings {
        keymap: Keymap::from_preset(Preset::Emacs),
        keymap_preset: Preset::Emacs,
        ..taskboard_ui_slint::UiSettings::default()
    };
    support::harness::run_journey_with_settings(state, settings, move |harness| {
        harness.driver.advance_time(0);

        // Leg 1: raw Escape.
        open_habit_editor(&mut *harness);
        harness.stroke(parse("Escape").expect("Escape parses"));
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_current_view(),
            taskboard_ui_slint::View::Today,
            "Escape cancelled"
        );
        assert_eq!(harness.engine.drain(), [], "zero commands");

        // Leg 2: Emacs `Ctrl+g`.
        open_habit_editor(&mut *harness);
        harness.stroke(parse("Ctrl+g").expect("Ctrl+g parses"));
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_current_view(),
            taskboard_ui_slint::View::Today,
            "Ctrl+g cancelled"
        );
        assert_eq!(harness.engine.drain(), [], "zero commands");

        // Leg 3: the chevron click (the same `habit-editor-cancelled`
        // seam body the funnel extracted).
        open_habit_editor(&mut *harness);
        harness.handle.window().invoke_habit_editor_cancelled();
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_current_view(),
            taskboard_ui_slint::View::Today,
            "the chevron click cancelled"
        );
        assert_eq!(harness.engine.drain(), [], "zero commands");
    });
}

/// US-60/S3's hint leg (#1780 AC-3): the pushed `nav-back-hint` model
/// reads the `MenuDismiss` projection while the editor is mounted and
/// the `NavFocusBoard` projection while not — typed model facts, never
/// key-cap text.
#[test]
fn us60_s3_back_chevron_hint_advertises_the_dismiss_binding() {
    let (_fx, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    state_habit(&mut state, board);
    let settings = taskboard_ui_slint::UiSettings {
        keymap: Keymap::from_preset(Preset::Emacs),
        keymap_preset: Preset::Emacs,
        ..taskboard_ui_slint::UiSettings::default()
    };
    support::harness::run_journey_with_settings(state, settings, move |harness| {
        fn nav_back_keys(harness: &Harness) -> Vec<String> {
            let model = harness.handle.window().get_nav_back_hint();
            (0..model.row_count())
                .map(|i| model.row_data(i).expect("row").to_string())
                .collect()
        }
        harness.driver.advance_time(0);

        // Unmounted: Today's back hint projects the nav verb's own
        // binding (the Emacs preset's nav chord, one or two keys).
        let nav_keys = nav_back_keys(harness);
        assert!(
            !nav_keys.is_empty(),
            "the nav binding projects outside the editor"
        );

        open_habit_editor(&mut *harness);
        // The MenuDismiss projection inside the editor: the Escape
        // keycap's text form (the #1724 shadow-aware projection).
        let dismiss_keys = nav_back_keys(harness);
        assert_eq!(
            dismiss_keys.as_slice(),
            ["Escape"],
            "the editor's chevron advertises the dismiss binding"
        );
        assert_ne!(
            nav_keys, dismiss_keys,
            "the mounted projection flipped to the dismiss binding"
        );
    });
}

/// US-60/S4 (#1780's contrast case): the save path is unregressed —
/// the save seam still commits the sparse `UpdateHabit` and closes
/// back to the origin.
#[test]
fn us60_s4_save_path_unregressed() {
    let (_fx, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    let habit = state_habit(&mut state, board);
    support::harness::run_journey(state, move |harness| {
        harness.driver.advance_time(0);
        open_habit_editor(&mut *harness);
        let window = harness.handle.window();
        window.invoke_habit_title_edited("renamed by save".into());
        harness.driver.advance_time(0);
        window.invoke_habit_save_clicked();
        harness.driver.advance_time(0);
        assert_eq!(
            window.get_current_view(),
            taskboard_ui_slint::View::Today,
            "the save closed back to the origin"
        );
        match harness.engine.drain().as_slice() {
            [StateCommand::UpdateHabit { habit: edited, .. }] => assert_eq!(*edited, habit),
            other => panic!("the save commits the sparse update, got {other:?}"),
        }
    });
}
// -- US-61: the priority flyout stages headlessly (#1397) -------------

/// US-61/S1 (#1397 AC-1): the adapter armed the importance open (the
/// existing `TaskImportanceEdit` route); the headless harness
/// advances and the counter mirror delivers the edge — the flyout is
/// open (the staging the old struct-field mirror could never
/// deliver).
#[test]
fn us61_s1_staged_open_opens_the_flyout_headless() {
    let (_fx, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.handle.dispatch_action(ActionId::NavFocusDown);
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::TaskEdit);
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_current_view(),
            taskboard_ui_slint::View::TaskDetail,
            "fixture task owns TaskDetail"
        );

        harness.handle.dispatch_action(ActionId::TaskImportanceEdit);
        harness.driver.advance_time(0);
        // The delivery fact: the flyout's window-level mount reads
        // open with the task-importance consumer (the model flag
        // alone flips regardless — the edge delivery is the fact).
        {
            let facts = harness
                .handle
                .window()
                .global::<taskboard_ui_slint::DropdownFacts>();
            assert!(
                facts.get_open(),
                "the staged open delivered: the flyout is open headless"
            );
            assert!(
                matches!(
                    facts.get_consumer(),
                    taskboard_ui_slint::DropdownConsumer::TaskImportance
                ),
                "the importance flyout is the open instance"
            );
        }
    });
}

/// US-61/S2 (#1397 AC-2): a row pick commits the same command as
/// today and closes the flyout via the close counter.
#[test]
fn us61_s2_pick_commits_and_closes() {
    let (_fx, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.handle.dispatch_action(ActionId::NavFocusDown);
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::TaskEdit);
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::TaskImportanceEdit);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_task_model().importance_open);

        // The pick: slot 3 (the third importance level) through the
        // standing commit seam.
        harness.handle.window().invoke_priority_slot_clicked(3);
        harness.driver.advance_time(0);
        {
            let facts = harness
                .handle
                .window()
                .global::<taskboard_ui_slint::DropdownFacts>();
            assert!(
                !facts.get_open(),
                "the close counter delivered the close edge"
            );
        }
        assert!(
            !harness.handle.window().get_task_model().importance_open,
            "the model flag closed with the pick"
        );
        let drained = harness.engine.drain();
        assert!(
            matches!(
                drained.as_slice(),
                [StateCommand::UpdateTask { changes, .. }]
                    if changes.importance.is_some()
            ),
            "the pick commits the importance command: {drained:?}"
        );
    });
}
