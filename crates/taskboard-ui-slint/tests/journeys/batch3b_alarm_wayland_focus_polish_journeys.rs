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
//!   commits and closes, a view leave closes through the counter
//!   (and a plain pass with no picker open never moves it).
//!
//! (US-55's and US-56's live in
//! `tests/probes/alarm_window_{drag,placement}_tests.rs`.)

include!(concat!(env!("OUT_DIR"), "/focus_overlay_host_probe.rs"));

use slint::Model as _;

use crate::habit_surface_journeys::state_habit;
use crate::journeys_support::{connector_row, items, no_rows, settle_auto_lists};
use crate::support;
use support::driver::{DriverOptions, JourneyDriver as _};
use support::fixture;
use support::harness::Harness;
use taskboard_domain::StateCommand;
use taskboard_ui_slint::UiSettings;
use taskboard_ui_slint::actions::{ActionId, ContextId};
use taskboard_ui_slint::keymap::stroke::parse;
use taskboard_ui_slint::keymap::{Keymap, Preset};
use taskboard_ui_slint::requests::{ApplySemantics, SettingsSnapshot};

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

/// The shared probe mount (the fit probe's one-helper-many-arms
/// shape): the probe window shown at its `window-default-*` preferred
/// size, then the arm's platform resize, then the clock advance.
fn run_at(width: f32, height: f32, job: impl FnOnce(&FocusOverlayHostProbe) + Send + 'static) {
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let window = FocusOverlayHostProbe::new()
                .expect("the probe window instantiates on the testing backend");
            window.show().expect("show on the testing platform");
            window
                .window()
                .set_size(slint::LogicalSize::new(width, height));
            support::driver::advance_probe_clock(0);
            job(&window);
        },
    );
}

/// US-59/S4 (#1793; code-side evidence only — `_s4` is not a UX-plan
/// step): the footer hint word-wraps within its band instead of
/// clipping mid-word. Typed geometry over the probe's seams: the
/// realized band exceeds the offscreen single-line reference (the
/// wrap happened), the band receives its full preferred demand
/// (nothing squeezes the caption), and the caption's bottom stays
/// inside the overlay's own bottom padding (nothing paints out — all
/// terms overlay-relative, so no coordinate spaces mix). Two arms —
/// the probe default (1024x640, the corpus-equivalent band:
/// 560 − 2·8 − 2·4 = 536 logical px) and a 500 px resize (the band
/// shrinks to ~460; the same three laws hold). Structural lengths
/// only; no text oracles.
#[test]
fn us59_s4_footer_hint_word_wraps_within_its_band() {
    run_at(1024.0, 640.0, |window| {
        let single_line = window.get_footer_hint_single_line_height();
        let height = window.get_footer_hint_height();
        assert!(
            height > single_line,
            "the footer hint wrapped to a second line (height {height} vs single line {single_line})"
        );
        assert_eq!(
            window.get_footer_hint_preferred_height(),
            height,
            "the band received its full preferred demand (nothing squeezed the caption)"
        );
        let bottom = window.get_footer_hint_bottom();
        let limit = window.get_overlay_height() - window.get_theme_space_1();
        assert!(
            bottom <= limit,
            "the hint stays inside the overlay's bottom padding (bottom {bottom} vs limit {limit})"
        );
    });
    run_at(500.0, 640.0, |window| {
        let single_line = window.get_footer_hint_single_line_height();
        let height = window.get_footer_hint_height();
        assert!(
            height > single_line,
            "the footer hint wrapped at the narrow band (height {height} vs single line {single_line})"
        );
        assert_eq!(
            window.get_footer_hint_preferred_height(),
            height,
            "the band received its full preferred demand at the narrow cell"
        );
        let bottom = window.get_footer_hint_bottom();
        let limit = window.get_overlay_height() - window.get_theme_space_1();
        assert!(
            bottom <= limit,
            "the hint stays inside the overlay's bottom padding at the narrow cell (bottom {bottom} vs limit {limit})"
        );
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
        // The MenuDismiss projection inside the editor: the keymap's
        // OWN projection (the #1724 shadow-aware display over the
        // editor's mask chain) — typed keymap data, never a keycap
        // literal.
        let dismiss_keys = nav_back_keys(harness);
        let expected = Keymap::from_preset(Preset::Emacs)
            .first_binding_display(
                ActionId::MenuDismiss,
                &[
                    ContextId::HabitEditor,
                    ContextId::ViInsert,
                    ContextId::Global,
                ],
            )
            .unwrap_or_default();
        assert_eq!(
            dismiss_keys.as_slice(),
            expected.as_slice(),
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

/// US-61/S4 (the Stage-3 review's close-lane pin, #1397): leaving the
/// view with a picker open delivers the close edge through the
/// counter (the leaving settle bumps it — the bare flag clear never
/// reaches Slint headless), and a plain pass with no picker open
/// never moves it (the counter is an edge channel, not a tick
/// mirror — every board/Today pass would otherwise fire the close
/// watches for nothing).
#[test]
fn us61_s4_leaving_the_view_closes_through_the_counter_and_plain_passes_stay_silent() {
    let (_fx, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        fn close_nonce(harness: &Harness) -> i32 {
            let facts = harness
                .handle
                .window()
                .global::<taskboard_ui_slint::PriorityPickerFacts>();
            facts.get_close_nonce()
        }

        harness.handle.dispatch_action(ActionId::NavFocusDown);
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::TaskEdit);
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::TaskImportanceEdit);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_task_model().importance_open,
            "the picker is open"
        );
        let opened_close_nonce = close_nonce(harness);

        // Leave the view by walk (NavFocusBoard's FocusBoard is a
        // leaving effect): the settle closes the picker THROUGH the
        // counter — the flyout actually closes headless.
        harness.handle.dispatch_action(ActionId::NavFocusBoard);
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_current_view(),
            taskboard_ui_slint::View::Board,
            "the walk left the detail view"
        );
        {
            let facts = harness
                .handle
                .window()
                .global::<taskboard_ui_slint::DropdownFacts>();
            assert!(
                !facts.get_open(),
                "the leaving close delivered: the flyout closed"
            );
        }
        assert_eq!(
            close_nonce(harness),
            opened_close_nonce + 1,
            "the leaving close bumped the counter exactly once"
        );

        // A plain pass with no picker open (the board's focus moves —
        // the subjectless ticks) never moves the counter.
        let settled_nonce = close_nonce(harness);
        harness.handle.dispatch_action(ActionId::NavFocusDown);
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::NavFocusDown);
        harness.driver.advance_time(0);
        assert_eq!(
            close_nonce(harness),
            settled_nonce,
            "a plain pass with no picker open never bumps the counter"
        );
    });
}

// -- US-57: the OnRestart knob commit marks the outcome (#819) -------

/// The journey hand-over's general snapshot: the editable lattice's
/// fixture values with the registry's real verdicts — `files_sync.enabled`
/// is the registry's `OnRestart` example (`settings_apply_registry` in
/// `crates/taskboard-app/src/ui.rs`); the sink and the tick are `Live`.
fn restart_marker_snapshot() -> SettingsSnapshot {
    let mut snapshot = SettingsSnapshot::default();
    snapshot.applies.insert(
        "files_sync.enabled".to_owned(),
        ApplySemantics::on_restart("fixture"),
    );
    snapshot
        .applies
        .insert("reminders.sink".to_owned(), ApplySemantics::live());
    snapshot
        .applies
        .insert("reminders.tick_secs".to_owned(), ApplySemantics::live());
    snapshot
}

/// US-57/S1 (#819): committing a knob sends the typed intent and arms
/// the busy strip — the marker lane stays unset while the reply is
/// in flight (the busy outcome, not a premature restart fact).
#[test]
fn us57_s1_commit_sends_and_arms_the_busy_strip() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey_with_settings(
        state,
        UiSettings {
            general: restart_marker_snapshot(),
            ..UiSettings::default()
        },
        move |harness| {
            harness.press(ActionId::AppSettings);
            settle_auto_lists(&*harness, no_rows);
            let window = harness.handle.window();
            let model = || window.global::<taskboard_ui_slint::SettingsModel>();

            window.invoke_settings_sink_picked(2);
            assert_eq!(
                model().get_last_outcome(),
                taskboard_ui_slint::SettingsOutcome::Busy,
                "the send arms the busy strip"
            );
            assert!(
                !model().get_restart_pending(),
                "the marker stays unset while the reply is in flight"
            );
            let mut requests = harness.drain_requests();
            assert_eq!(requests.len(), 1, "exactly one typed intent");
            assert!(matches!(
                requests.remove(0),
                taskboard_ui_slint::requests::UiRequest::SetReminderSink { .. }
            ));
        },
    );
}

/// US-57/S2 (#819 AC-1 + AC-2): the write reply's settle stamps the
/// committed key's registry verdict — an `OnRestart` key renders the
/// marker beside the Ok outcome; a Live key never does.
#[test]
fn us57_s2_on_restart_commit_marks_the_outcome() {
    use taskboard_ui_slint::ConnectionItemKind as K;
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey_with_settings(
        state,
        UiSettings {
            general: restart_marker_snapshot(),
            connectors: vec![connector_row("work")],
            ..UiSettings::default()
        },
        move |harness| {
            harness.press(ActionId::AppSettings);
            settle_auto_lists(&*harness, no_rows);
            let window = harness.handle.window();
            let model = || window.global::<taskboard_ui_slint::SettingsModel>();

            // The OnRestart knob: `files_sync.enabled` commits through
            // the Files toggle (the registry's genuinely-OnRestart
            // key, the D-8.6 commit-on-pick seam); the reply carries
            // the fresh snapshot whose applies map is the verdict
            // authority.
            #[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
            let files_pick = items(&*harness)
                .iter()
                .position(|item| item.kind == K::Files)
                .expect("the Files row renders") as i32;
            window.invoke_settings_files_picked(files_pick, 0);
            let mut requests = harness.drain_requests();
            let taskboard_ui_slint::requests::UiRequest::SetFilesSyncEnabled { reply, .. } =
                requests.remove(0)
            else {
                panic!("the files intent routed");
            };
            let mut fresh = restart_marker_snapshot();
            fresh.files_sync_enabled = true;
            fresh.files_sync_anchor = Some("work".into());
            reply.send(Ok(fresh)).expect("the reply lane is alive");
            harness.handle.drain_setting_replies();
            assert_eq!(
                model().get_last_outcome(),
                taskboard_ui_slint::SettingsOutcome::Ok
            );
            assert!(
                model().get_restart_pending(),
                "an OnRestart key marks the outcome"
            );

            // The Live knob: the tick field commits; the reply's own
            // verdict renders no marker.
            window.invoke_settings_field_edited(6, "45".into());
            window.invoke_settings_general_committed(6, "45".into());
            let mut requests = harness.drain_requests();
            let taskboard_ui_slint::requests::UiRequest::SetReminderTick { secs, reply } =
                requests.remove(0)
            else {
                panic!("the tick intent routed");
            };
            assert_eq!(secs, 45);
            let fresh = restart_marker_snapshot();
            reply.send(Ok(fresh)).expect("the reply lane is alive");
            harness.handle.drain_setting_replies();
            assert_eq!(
                model().get_last_outcome(),
                taskboard_ui_slint::SettingsOutcome::Ok
            );
            assert!(
                !model().get_restart_pending(),
                "a Live key never marks the outcome"
            );
        },
    );
}

/// US-57/S3 (#819 AC-3): the next commit's send clears the marker
/// (one outstanding edit's fact, never a stale banner); a refused
/// commit renders the typed refusal and never arms the marker.
#[test]
fn us57_s3_next_send_clears_the_marker() {
    use taskboard_ui_slint::ConnectionItemKind as K;
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey_with_settings(
        state,
        UiSettings {
            general: restart_marker_snapshot(),
            connectors: vec![connector_row("work")],
            ..UiSettings::default()
        },
        move |harness| {
            harness.press(ActionId::AppSettings);
            settle_auto_lists(&*harness, no_rows);
            let window = harness.handle.window();
            let model = || window.global::<taskboard_ui_slint::SettingsModel>();

            // Arm the marker with an OnRestart commit (the S2 leg,
            // compressed to its reply): the Files toggle commits the
            // registry's OnRestart key; the plain snapshot's verdict
            // arms it.
            #[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
            let files_pick = items(&*harness)
                .iter()
                .position(|item| item.kind == K::Files)
                .expect("the Files row renders") as i32;
            window.invoke_settings_files_picked(files_pick, 0);
            let mut requests = harness.drain_requests();
            let taskboard_ui_slint::requests::UiRequest::SetFilesSyncEnabled { reply, .. } =
                requests.remove(0)
            else {
                panic!("the files intent routed");
            };
            reply
                .send(Ok(restart_marker_snapshot()))
                .expect("the reply lane is alive");
            harness.handle.drain_setting_replies();
            assert!(model().get_restart_pending(), "the marker armed");

            // The next send clears it with the send itself — before
            // any reply lands.
            window.invoke_settings_reminders_picked(1);
            assert!(
                !model().get_restart_pending(),
                "the next send clears the marker"
            );
            let mut requests = harness.drain_requests();
            let taskboard_ui_slint::requests::UiRequest::SetRemindersEnabled { reply, .. } =
                requests.remove(0)
            else {
                panic!("the toggle intent routed");
            };
            reply.send(Ok(restart_marker_snapshot())).expect("alive");
            harness.handle.drain_setting_replies();
            assert!(!model().get_restart_pending(), "the Live key stays clear");

            // A refused commit never arms: the unparseable tick
            // refuses at the seam (no lane traffic).
            window.invoke_settings_field_edited(6, "abc".into());
            window.invoke_settings_general_committed(6, "abc".into());
            assert!(
                harness.drain_requests().is_empty(),
                "a refusal routes nothing"
            );
            assert_eq!(
                model().get_last_outcome(),
                taskboard_ui_slint::SettingsOutcome::Rejected
            );
            assert!(
                !model().get_restart_pending(),
                "a non-Ok fold never arms the marker"
            );
        },
    );
}
