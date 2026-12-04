// SPDX-License-Identifier: AGPL-3.0-only

//! Settings open/close/save, connector episodes, preset/scale/theme switch, send-reject reverts, scroll anchor, status auto-clear, password eye, validity, slider, and infotips journeys.

use crate::journeys_support::{no_rows, settle_auto_lists};
use crate::support;
use slint::ComponentHandle as _;
use slint::Model as _;
use support::driver::{DriverOptions, JourneyDriver, SlintDriver};
use support::fixture;
use support::harness::Harness;
use taskboard_ui_slint::actions::{ActionId, ContextId};
use taskboard_ui_slint::keymap::stroke::parse;
use taskboard_ui_slint::{FieldValidity, SettingsOutcome, UiSettings, View};

// ---------------------------------------------------------------------
// Round-1 chunk 3 (D5/D28b): the settings surface
// ---------------------------------------------------------------------

/// J1 — `Ctrl+,` from the board opens Settings; Escape closes onto the
/// board; the back affordance closes too. The opener is a toggle (D6.3)
/// — a second dispatch closes.
#[test]
fn settings_open_closes_and_toggles() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        assert_eq!(harness.handle.window().get_current_view(), View::Board);

        // The opener action through the same resolve-and-inject
        // path every journey uses (Ctrl+, in the standard preset).
        harness.press(ActionId::AppSettings);
        assert_eq!(
            harness.handle.window().get_current_view(),
            View::Settings,
            "the opener opened the settings surface"
        );
        assert_eq!(
            harness.chain(),
            vec![ContextId::Settings, ContextId::ViNormal, ContextId::Global],
            "the settings context heads the chain"
        );

        // Escape (the Settings-context binding) closes onto the
        // return view.
        harness.stroke(parse("Escape").expect("Escape"));
        assert_eq!(
            harness.handle.window().get_current_view(),
            View::Board,
            "Escape restored the exact previous view"
        );

        // Re-open, then the toggle: a second opener dispatch closes.
        harness.press(ActionId::AppSettings);
        assert_eq!(harness.handle.window().get_current_view(), View::Settings);
        harness.press(ActionId::AppSettings);
        assert_eq!(
            harness.handle.window().get_current_view(),
            View::Board,
            "the opener toggles"
        );

        // Re-open, then the back affordance closes too.
        harness.press(ActionId::AppSettings);
        assert_eq!(harness.handle.window().get_current_view(), View::Settings);
        harness.driver.click_by_label("Back");
        assert_eq!(
            harness.handle.window().get_current_view(),
            View::Board,
            "the back affordance routed the close"
        );
    });
}

/// J2 — the menu row invocation: the menu closes first, then Settings
/// opens (the D3 × D28b close-then-route rule).
#[test]
fn the_menu_row_closes_the_menu_then_opens_settings() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::AppMenu);
        assert!(
            harness
                .handle
                .window()
                .global::<taskboard_ui_slint::KeyboardState>()
                .get_menu_open()
        );

        // The "Open settings" row: index-resolved through the
        // window's pushed root model (the D2 id-table rule — no
        // text matching).
        let entries = harness
            .handle
            .window()
            .global::<taskboard_ui_slint::KeyboardState>()
            .get_menu_entries();
        let index = (0..entries.row_count())
            .find(|i| {
                entries
                    .row_data(*i)
                    .is_some_and(|row| row.action == "app.settings")
            })
            .unwrap_or_else(|| panic!("the settings row is in the root page"));
        harness
            .handle
            .window()
            .invoke_menu_entry_invoked(index.try_into().expect("index fits"));

        assert!(
            !harness
                .handle
                .window()
                .global::<taskboard_ui_slint::KeyboardState>()
                .get_menu_open(),
            "the menu closed first"
        );
        assert_eq!(
            harness.handle.window().get_current_view(),
            View::Settings,
            "then the settings surface opened"
        );
    });
}

/// J3 — from `StackDetail`: open → close returns to the **exact
/// previous view** (the recorded snapshot, not a cycle walk).
#[test]
fn settings_closes_onto_the_exact_previous_view() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavNextView);
        assert_eq!(
            harness.handle.window().get_current_view(),
            View::StackDetail
        );

        harness.press(ActionId::AppSettings);
        assert_eq!(harness.handle.window().get_current_view(), View::Settings);
        harness.press(ActionId::AppSettings);
        assert_eq!(
            harness.handle.window().get_current_view(),
            View::StackDetail,
            "the close restored StackDetail exactly"
        );
    });
}

/// J4 — cycle exclusion: with Settings open, the next/prev-view verbs
/// change nothing; from the return view, the full cycle never lands on
/// Settings.
#[test]
fn the_view_cycle_never_passes_through_settings() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::AppSettings);
        assert_eq!(harness.handle.window().get_current_view(), View::Settings);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavPrevView);
        assert_eq!(
            harness.handle.window().get_current_view(),
            View::Settings,
            "the cycle verbs are inert while Settings is open"
        );
        harness.press(ActionId::AppSettings);

        // A full cycle walk from the board: Settings is never a
        // member; Today is the cycle head (chunk 10 D2).
        for expected in [
            View::StackDetail,
            View::TaskDetail,
            View::Review,
            View::Today,
            View::Board,
        ] {
            harness.press(ActionId::NavNextView);
            assert_eq!(harness.handle.window().get_current_view(), expected);
        }
    });
}

/// J5 — the sign-in journey: the field mirrors ride the edited seams,
/// the Sign-in click routes `SaveConnection` on the drained lane with
/// the typed payload and an empty name (the app derives it, round-5
/// chunk 8); the request's `Debug` shows no secret. A sign-in with an
/// invalid draft routes nothing (the form's enablement gate).
#[test]
fn the_settings_form_routes_the_save_ceremony() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state.clone(), move |harness| {
        // An invalid draft (a bad server URL): the Sign-in click
        // is absorbed — nothing on the lane.
        harness.handle.window().invoke_settings_save_clicked(
            "not a url".into(),
            "alice".into(),
            "pw".into(),
        );
        assert!(harness.drain_requests().is_empty(), "the gate held");

        // Fill the fields through the edited seams (the mirror
        // path the real fields drive).
        let window = harness.handle.window();
        window.invoke_settings_field_edited(1, "https://c.example".into());
        window.invoke_settings_field_edited(2, "alice".into());
        window.invoke_settings_field_edited(3, "hunter2-secret".into());

        window.invoke_settings_save_clicked(
            "https://c.example".into(),
            "alice".into(),
            "hunter2-secret".into(),
        );
        let mut requests = harness.drain_requests();
        assert_eq!(requests.len(), 1, "one SaveConnection routed");
        assert!(
            matches!(
                &requests[0],
                taskboard_ui_slint::requests::UiRequest::SaveConnection {
                    profile,
                    ..
                } if profile.name.is_empty()
                    && profile.server_url == "https://c.example"
                    && profile.username == "alice"
                    && profile.password.0 == "hunter2-secret"
            ),
            "the typed payload carries the draft"
        );
        assert!(
            !format!("{:?}", requests[0]).contains("hunter2-secret"),
            "the request Debug never carries the secret"
        );

        // The app half answers (the A6 choreography); the drain
        // clears the pending state and lands the fresh rows.
        let taskboard_ui_slint::requests::UiRequest::SaveConnection { reply, .. } =
            requests.remove(0)
        else {
            panic!("the save request routed");
        };
        // The r2 D32 reply carries the full pair (boards +
        // connectors): both surfaces re-render from one reply.
        reply
            .send(Ok(taskboard_ui_slint::requests::ConnectionsSnapshot {
                boards: Vec::new(),
                connectors: vec![taskboard_ui_slint::requests::ConnectorInfo {
                    name: "home".into(),
                    server_url: "https://c.example".into(),
                    username: "alice".into(),
                    backend: taskboard_ui_slint::requests::ConnectorBackend::Nextcloud,
                }],
            }))
            .expect("the reply lane is alive");
        harness.handle.drain_setting_replies();
        let rows = window
            .global::<taskboard_ui_slint::SettingsModel>()
            .get_rows();
        assert_eq!(rows.row_count(), 1, "the reply's fresh list landed");
        assert_eq!(
            rows.row_data(0).expect("row").name,
            "home",
            "the reply payload is the secret-free row shape"
        );

        // A second sign-in routes the same name-less payload (the
        // app reuses or derives the name).
        window.invoke_settings_save_clicked(
            "https://other.example".into(),
            "alice".into(),
            "pw2".into(),
        );
        let requests = harness.drain_requests();
        assert_eq!(requests.len(), 1);
        assert!(matches!(
            &requests[0],
            taskboard_ui_slint::requests::UiRequest::SaveConnection {
                profile,
                ..
            } if profile.name.is_empty()
                && profile.server_url == "https://other.example"
        ));
    });
}

/// J6 — the live status projection (D8): the row's status flips on
/// `ConnectorLost` and restores on `ConnectorRestored` (the down
/// override wins; the restore falls back to the bound-phases fold).
#[test]
fn connector_episodes_flip_the_row_status() {
    use taskboard_ui_slint::SettingsRowStatus;
    let (_fixture, state) = fixture::golden_state();
    let settings = UiSettings {
        connectors: vec![
            taskboard_ui_slint::requests::ConnectorInfo {
                name: "nextcloud".into(),
                server_url: "https://c.example".into(),
                username: "alice".into(),
                backend: taskboard_ui_slint::requests::ConnectorBackend::Nextcloud,
            },
            // A second plain row (the two-row shape the status
            // episode below reads; the D4 read-only flag is gone with
            // round-3 D21 — every row is mutable).
            taskboard_ui_slint::requests::ConnectorInfo {
                name: "legacy".into(),
                server_url: "https://legacy.example".into(),
                username: "bob".into(),
                backend: taskboard_ui_slint::requests::ConnectorBackend::Nextcloud,
            },
        ],
        ..UiSettings::default()
    };
    support::harness::run_journey_with_settings(state, settings, move |harness| {
        harness.press(ActionId::AppSettings);
        assert_eq!(harness.handle.window().get_current_view(), View::Settings);

        let row_status = |harness: &Harness| {
            let rows = harness
                .handle
                .window()
                .global::<taskboard_ui_slint::SettingsModel>()
                .get_rows();
            let row = rows.row_data(0).expect("the seeded row");
            row.status
        };
        assert_eq!(row_status(&*harness), SettingsRowStatus::Idle);
        let rows = harness
            .handle
            .window()
            .global::<taskboard_ui_slint::SettingsModel>()
            .get_rows();
        assert_eq!(rows.row_count(), 2, "both rows arrive");

        harness
            .handle
            .observe_connector_episode(&taskboard_domain::SystemEvent::ConnectorLost(
                taskboard_domain::ConnectorId::from("nextcloud"),
            ));
        assert_eq!(row_status(&*harness), SettingsRowStatus::Down);

        harness.handle.observe_connector_episode(
            &taskboard_domain::SystemEvent::ConnectorRestored(taskboard_domain::ConnectorId::from(
                "nextcloud",
            )),
        );
        assert_eq!(
            row_status(&*harness),
            SettingsRowStatus::Idle,
            "the restore falls back to the fold (no bound boards → Idle)"
        );
    });
}

/// J7 — the preset flow's two halves: the pick routes
/// `SetKeymapPreset` on the lane; applying the reply through the drain
/// swaps the keymap live — vi's colon opener resolves in the settings
/// chain right after (T3's journey half).
#[test]
fn the_preset_pick_routes_and_the_reply_swaps_the_keymap_live() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        #[allow(unused_mut)]
        harness.press(ActionId::AppSettings);
        assert_eq!(harness.handle.window().get_current_view(), View::Settings);

        // Before: the standard preset has no colon binding — the
        // stroke falls through (unhandled) and the menu stays shut.
        harness.stroke(parse(":").expect("colon"));
        assert!(
            !harness
                .handle
                .window()
                .global::<taskboard_ui_slint::KeyboardState>()
                .get_menu_open()
        );

        // The pick routes the request.
        harness.handle.window().invoke_settings_preset_picked(2);
        let mut requests = harness.drain_requests();
        assert_eq!(requests.len(), 1);
        let taskboard_ui_slint::requests::UiRequest::SetKeymapPreset { preset, reply, .. } =
            requests.remove(0)
        else {
            panic!("the preset request routed");
        };
        assert_eq!(preset, taskboard_ui_slint::keymap::Preset::Vi);

        // The app half answers; the drain applies the swap live.
        reply
            .send(Ok(taskboard_ui_slint::requests::KeymapUpdate {
                keymap: taskboard_ui_slint::keymap::Keymap::from_preset(
                    taskboard_ui_slint::keymap::Preset::Vi,
                ),
                findings: 0,
                preset: taskboard_ui_slint::keymap::Preset::Vi,
            }))
            .expect("the reply lane is alive");
        harness.handle.drain_setting_replies();

        // After: vi's colon opens the menu through the same
        // settings-context chain (the live-apply fact, D9).
        harness.stroke(parse(":").expect("colon"));
        assert!(
            harness
                .handle
                .window()
                .global::<taskboard_ui_slint::KeyboardState>()
                .get_menu_open(),
            "the swapped keymap resolves vi's colon in the settings chain"
        );
    });
}

/// J8 — the selection echoes the *replied* preset, never the click
/// (r2 D27): the pick leaves the index untouched until the reply's
/// `KeymapUpdate.preset` lands through the drain, and a synthetic
/// reply for a different preset moves it again.
#[test]
fn the_preset_selection_echoes_the_replied_preset_not_the_click() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::AppSettings);
        assert_eq!(harness.handle.window().get_current_view(), View::Settings);

        let selection = |harness: &Harness| {
            harness
                .handle
                .window()
                .global::<taskboard_ui_slint::SettingsModel>()
                .get_preset_index()
        };
        // Mount: the standard preset, index 0.
        assert_eq!(selection(&*harness), 0);

        // The pick: the request routes, but the selection does NOT
        // move — no optimistic click-echo.
        harness.handle.window().invoke_settings_preset_picked(2);
        assert_eq!(
            selection(&*harness),
            0,
            "the click alone never moves the selection"
        );

        // The reply names vi; the drain echoes it.
        let mut requests = harness.drain_requests();
        assert_eq!(requests.len(), 1);
        let taskboard_ui_slint::requests::UiRequest::SetKeymapPreset { reply, .. } =
            requests.remove(0)
        else {
            panic!("the preset request routed");
        };
        reply
            .send(Ok(taskboard_ui_slint::requests::KeymapUpdate {
                keymap: taskboard_ui_slint::keymap::Keymap::from_preset(
                    taskboard_ui_slint::keymap::Preset::Vi,
                ),
                findings: 0,
                preset: taskboard_ui_slint::keymap::Preset::Vi,
            }))
            .expect("the reply lane is alive");
        harness.handle.drain_setting_replies();
        assert_eq!(selection(&*harness), 2, "the replied preset is echoed");

        // A second pick (now allowed — pending cleared) replies for
        // a different preset: the reply, not the click, moves the
        // selection again.
        harness.handle.window().invoke_settings_preset_picked(1);
        let mut requests = harness.drain_requests();
        assert_eq!(requests.len(), 1);
        let taskboard_ui_slint::requests::UiRequest::SetKeymapPreset { reply, .. } =
            requests.remove(0)
        else {
            panic!("the second preset request routed");
        };
        reply
            .send(Ok(taskboard_ui_slint::requests::KeymapUpdate {
                keymap: taskboard_ui_slint::keymap::Keymap::from_preset(
                    taskboard_ui_slint::keymap::Preset::Emacs,
                ),
                findings: 0,
                preset: taskboard_ui_slint::keymap::Preset::Emacs,
            }))
            .expect("the reply lane is still alive");
        harness.handle.drain_setting_replies();
        assert_eq!(selection(&*harness), 1, "a new reply re-echoes");
    });
}

// ---------------------------------------------------------------------
// r4 D38: the scale release commit (the preview arm is gone)
// ---------------------------------------------------------------------

/// The scale drag moves nothing until release (r4 D38): the gesture
/// holds between press and release — the theme, the echo, and the
/// lane are all untouched (the drag itself is the widget's own, the
/// grab probe's p4); release emits exactly one `SetScale` carrying
/// the final value, the theme moves once, and the echo re-renders the
/// canonical commit.
#[test]
fn the_scale_drag_moves_nothing_until_release() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);
        let window = harness.handle.window();
        let model = || window.global::<taskboard_ui_slint::SettingsModel>();
        let scale = || {
            window
                .global::<taskboard_ui_slint::Theme>()
                .get_base_scale()
        };
        assert_eq!(scale(), 1.0);

        // Mid-gesture: nothing observable moves.
        window.invoke_settings_scale_pressed();
        assert_eq!(scale(), 1.0, "the theme holds the committed scale");
        assert_eq!(
            model().get_scale_echo(),
            "1.0",
            "the echo holds the committed scale"
        );
        assert!(
            harness.drain_requests().is_empty(),
            "no request mid-gesture"
        );

        // Release: one request, one theme move, the canonical echo.
        window.invoke_settings_scale_released(1.7);
        let mut requests = harness.drain_requests();
        assert_eq!(requests.len(), 1, "exactly one SetScale per gesture");
        // The seam's f32 hand-over pins the comparison term: the
        // committed value is exactly `f64::from(1.7f32)`.
        assert!(matches!(
            &requests[0],
            taskboard_ui_slint::requests::UiRequest::SetScale { scale, .. }
                if scale.total_cmp(&f64::from(1.7f32)) == std::cmp::Ordering::Equal
        ));
        assert!(
            (scale() - 1.7).abs() < 0.001,
            "the theme moves once, on release"
        );
        assert_eq!(
            model().get_scale_echo(),
            "1.7",
            "the echo re-renders the commit"
        );
        let taskboard_ui_slint::requests::UiRequest::SetScale { reply, .. } = requests.remove(0)
        else {
            panic!("the scale request routed");
        };
        reply.send(Ok(())).expect("the reply lane is alive");
        harness.handle.drain_setting_replies();
        assert_eq!(
            model().get_last_outcome(),
            taskboard_ui_slint::SettingsOutcome::Ok,
        );
    });
}

/// The scale echo renders the committed scale (r4 D38): mount echo;
/// a typed draft survives a concurrent drag (nothing writes the echo
/// mid-gesture anymore); focus loss discards the draft and re-syncs
/// to the committed scale; a commit re-renders the canonical echo and
/// an Err reply follows the revert; a Return-less draft never
/// survives the surface (plan §5.1 draft invariants).
#[test]
fn the_scale_echo_renders_the_committed_scale() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);
        let window = harness.handle.window();
        let model = || window.global::<taskboard_ui_slint::SettingsModel>();
        let scale = || {
            window
                .global::<taskboard_ui_slint::Theme>()
                .get_base_scale()
        };

        // Mount: the canonical echo of the live scale.
        assert_eq!(model().get_scale_echo(), "1.0");

        // A typed draft survives a concurrent drag: mid-gesture
        // nothing writes the echo (the preview writer is gone).
        window.invoke_settings_field_edited(4, "2.2".into());
        assert_eq!(model().get_scale_echo(), "2.2", "the draft is the echo");
        window.invoke_settings_scale_pressed();
        assert_eq!(
            model().get_scale_echo(),
            "2.2",
            "the drag never touches the typed draft"
        );
        assert_eq!(scale(), 1.0, "the theme holds until release");

        // Focus loss discards the Return-less edit and re-syncs
        // to the committed scale (unchanged by the gesture).
        window.invoke_settings_scale_focus_lost();
        assert_eq!(
            model().get_scale_echo(),
            "1.0",
            "the echo re-syncs to the committed scale"
        );

        // Commit "2": canonical echo, one request, Err reverts.
        window.invoke_settings_field_edited(4, "2".into());
        window.invoke_settings_scale_committed("2".into());
        let mut requests = harness.drain_requests();
        assert_eq!(requests.len(), 1, "one SetScale");
        assert_eq!(model().get_scale_echo(), "2.0", "the canonical echo");
        let taskboard_ui_slint::requests::UiRequest::SetScale { reply, .. } = requests.remove(0)
        else {
            panic!("the scale request routed");
        };
        reply
            .send(Err(
                taskboard_ui_slint::requests::SettingsError::PersistFailed,
            ))
            .expect("the reply lane is alive");
        harness.handle.drain_setting_replies();
        assert!(
            (scale() - 1.0).abs() < 0.001,
            "the Err reply reverts the theme"
        );
        assert_eq!(
            model().get_scale_echo(),
            "1.0",
            "the echo follows the reverted committed scale"
        );

        // A Return-less draft never survives the surface: close
        // and reopen settings, and the mount re-renders the
        // canonical live echo (plan §5.1 draft invariants).
        window.invoke_settings_field_edited(4, "9.9".into());
        assert_eq!(model().get_scale_echo(), "9.9", "the draft renders");
        harness.press(ActionId::AppSettings);
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);
        let window = harness.handle.window();
        assert_eq!(
            window
                .global::<taskboard_ui_slint::SettingsModel>()
                .get_scale_echo(),
            "1.0",
            "the mount discards the stale draft"
        );
    });
}

// ---------------------------------------------------------------------
// #1437 D3/D4: the theme row's switch journey
// ---------------------------------------------------------------------

/// The theme pick's journey (#1437): the segmented control routes
/// exactly one typed `SetTheme`, the palette live-applies on the pick
/// itself (D4 — before any reply), the echoed index follows the
/// reply (the reply, never the click, is the selection's source), and
/// an `Err` reply reverts the palette. Typed outcomes only: the
/// palette values and the model index, never status text.
#[test]
fn a_theme_pick_routes_one_set_theme_and_an_err_reply_reverts_the_palette() {
    let (_fixture, state) = fixture::golden_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |driver: &mut SlintDriver| {
            use taskboard_ui_slint::palette::{Palette, ThemeName};

            // The generated getters return slint `Color`s; the
            // byte-splitting shifts are exact (masked palette words).
            let color = |rgb: u32| {
                #[allow(clippy::cast_possible_truncation)]
                slint::Color::from_rgb_u8(
                    ((rgb >> 16) & 0xff) as u8,
                    ((rgb >> 8) & 0xff) as u8,
                    (rgb & 0xff) as u8,
                )
            };
            let harness = Harness::mount(SlintDriver::default(), state);
            driver.bind(&harness.handle);
            driver.set_window_size(1000, 900);
            let window = harness.handle.window();
            let theme = || window.global::<taskboard_ui_slint::Theme>();
            let semantic = || window.global::<taskboard_ui_slint::Semantic>();
            let model = || window.global::<taskboard_ui_slint::SettingsModel>();

            // Mount: the dark defaults, the echoed index seeded.
            assert_eq!(model().get_theme_index(), 0);
            assert_eq!(theme().get_background(), color(Palette::DARK.background));

            // Pick Light: the palette live-applies BEFORE any reply
            // (D4), the echo still reads dark, one typed request.
            window.invoke_settings_theme_picked(1);
            assert_eq!(
                theme().get_background(),
                color(Palette::LIGHT.background),
                "the live push re-renders immediately"
            );
            assert_eq!(
                semantic().get_success(),
                color(Palette::LIGHT.success),
                "the semantic layer pushes too"
            );
            assert_eq!(model().get_theme_index(), 0, "the echo waits for the reply");
            let mut requests = harness.drain_requests();
            assert_eq!(requests.len(), 1, "one SetTheme per pick");
            let taskboard_ui_slint::requests::UiRequest::SetTheme {
                theme: chosen,
                reply,
            } = requests.remove(0)
            else {
                panic!("the theme request routed");
            };
            assert_eq!(chosen, ThemeName::LIGHT, "the choice rides typed");
            reply.send(Ok(())).expect("the reply lane is alive");
            harness.handle.drain_setting_replies();
            driver.advance_time(0);
            assert_eq!(model().get_theme_index(), 1, "the reply commits the echo");

            // Pick Dark again; the persist fails: the palette reverts
            // to the persisted theme (light) and the echo keeps the
            // persisted selection.
            window.invoke_settings_theme_picked(0);
            assert_eq!(theme().get_background(), color(Palette::DARK.background));
            let mut requests = harness.drain_requests();
            assert_eq!(requests.len(), 1, "one SetTheme per pick");
            let taskboard_ui_slint::requests::UiRequest::SetTheme { reply, .. } =
                requests.remove(0)
            else {
                panic!("the second theme request routed");
            };
            reply
                .send(Err(
                    taskboard_ui_slint::requests::SettingsError::PersistFailed,
                ))
                .expect("the reply lane is alive");
            harness.handle.drain_setting_replies();
            driver.advance_time(0);
            assert_eq!(
                theme().get_background(),
                color(Palette::LIGHT.background),
                "the Err reply reverts the palette"
            );
            assert_eq!(
                model().get_theme_index(),
                1,
                "the echo keeps the persisted theme"
            );
        },
    );
}

// ---------------------------------------------------------------------
// #1515 D1: the send-rejection reverts (journey US-3/S4 + the scale
// law's twin — a closed lane leaves no optimistic apply standing)
// ---------------------------------------------------------------------

/// US-3/S4 (#1515, plan D1): a pick whose send is rejected (the
/// request lane closed — nothing parked, no later event will arrive)
/// reverts the optimistic palette push synchronously at the seam, the
/// echo keeps the persisted index, and the typed `Failed` outcome
/// renders. No pending state is left: the follow-up pick reaches the
/// seam again (refused as `Failed`, never wedged as `RequestPending`).
#[test]
fn us3_s4_a_send_rejected_theme_pick_reverts_the_palette_and_reports_failed() {
    let (_fixture, state) = fixture::golden_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |driver: &mut SlintDriver| {
            use taskboard_ui_slint::palette::Palette;

            let color = |rgb: u32| {
                #[allow(clippy::cast_possible_truncation)]
                slint::Color::from_rgb_u8(
                    ((rgb >> 16) & 0xff) as u8,
                    ((rgb >> 8) & 0xff) as u8,
                    (rgb & 0xff) as u8,
                )
            };
            let harness = Harness::mount(SlintDriver::default(), state);
            driver.bind(&harness.handle);
            driver.set_window_size(1000, 900);
            let window = harness.handle.window();
            let theme = || window.global::<taskboard_ui_slint::Theme>();
            let semantic = || window.global::<taskboard_ui_slint::Semantic>();
            let model = || window.global::<taskboard_ui_slint::SettingsModel>();

            assert_eq!(model().get_theme_index(), 0);
            assert_eq!(theme().get_background(), color(Palette::DARK.background));

            harness.close_request_lane();
            window.invoke_settings_theme_picked(1);
            assert_eq!(
                theme().get_background(),
                color(Palette::DARK.background),
                "the rejected send reverts the optimistic push"
            );
            assert_eq!(
                semantic().get_success(),
                color(Palette::DARK.success),
                "the semantic layer reverts with the palette"
            );
            assert_eq!(
                model().get_theme_index(),
                0,
                "the echo keeps the persisted theme"
            );
            assert_eq!(
                model().get_last_outcome(),
                taskboard_ui_slint::SettingsOutcome::Failed,
                "the typed Failed outcome renders"
            );
            assert!(
                harness.drain_requests().is_empty(),
                "the closed lane routes nothing"
            );

            // No pending state survived: the follow-up pick reaches
            // the seam again and fails the same honest way (never a
            // `RequestPending` wedge).
            window.invoke_settings_theme_picked(0);
            assert_eq!(
                model().get_last_outcome(),
                taskboard_ui_slint::SettingsOutcome::Failed,
                "the seam is not wedged by the rejected pick"
            );
            assert_eq!(theme().get_background(), color(Palette::DARK.background));
            assert_eq!(model().get_theme_index(), 0);
        },
    );
}

/// The scale commit's twin of the send-rejection law (#1515, plan D1
/// — the scale journeys predate the UX mandate, so this is named for
/// the law, not a journey token): a commit whose send is rejected
/// reverts the live base scale synchronously and reports the typed
/// `Failed` outcome; the live value never lies about what persisted.
#[test]
fn a_scale_send_rejection_reverts_the_live_scale_and_reports_failed() {
    let (_fixture, state) = fixture::golden_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |driver: &mut SlintDriver| {
            let mut harness = Harness::mount(SlintDriver::default(), state);
            driver.bind(&harness.handle);
            driver.set_window_size(1000, 900);
            harness.press(ActionId::AppSettings);
            settle_auto_lists(&harness, no_rows);
            let window = harness.handle.window();
            let theme = || window.global::<taskboard_ui_slint::Theme>();
            let model = || window.global::<taskboard_ui_slint::SettingsModel>();

            harness.close_request_lane();
            window.invoke_settings_scale_committed("3.0".into());
            #[allow(clippy::float_cmp)]
            {
                assert!(
                    (theme().get_base_scale() - 1.0).abs() < 0.001,
                    "the rejected send reverts the live base scale"
                );
            }
            assert_eq!(
                model().get_last_outcome(),
                taskboard_ui_slint::SettingsOutcome::Failed,
                "the typed Failed outcome renders"
            );
            assert!(
                harness.drain_requests().is_empty(),
                "the closed lane routes nothing"
            );
        },
    );
}

// ---------------------------------------------------------------------
// r3 D20c: the scale commit's scroll anchor
// ---------------------------------------------------------------------

/// The scale commit anchors the scroll on the scale row (r3 D20c,
/// dispatch §5 g): scrolled to the bottom at scale 1.0 in a window
/// that overflows (driven by REAL wheel events — the production
/// scroll path), an UPWARD commit to 3.0 preserves the row's viewport
/// position (within a row height), the downward commit back to 1.0
/// leaves the viewport within bounds (no blank screen, finding 25),
/// and manual scrolling afterwards is never fought (one commit, one
/// consume).
#[test]
fn a_scale_commit_anchors_the_scroll_on_the_scale_row() {
    let (_fixture, state) = fixture::golden_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |driver: &mut SlintDriver| {
            let mut harness = Harness::mount(SlintDriver::default(), state);
            driver.bind(&harness.handle);
            driver.set_window_size(480, 460);
            harness.press(ActionId::AppSettings);
            settle_auto_lists(&harness, no_rows);
            let window = harness.handle.window();
            let facts = window.global::<taskboard_ui_slint::SettingsScrollFacts>();
            driver.advance_time(0);
            assert!(
                facts.get_content_height() > facts.get_viewport_height(),
                "the overflow exists at scale 1.0 in the small window: {} vs {}",
                facts.get_content_height(),
                facts.get_viewport_height()
            );

            // Scroll to the bottom with real wheel events (the
            // production scroll path — the flickable processes them,
            // severing any property bindings on content-y exactly as
            // in production; the anchor must survive that).
            for _ in 0..48 {
                window
                    .window()
                    .dispatch_event(slint::platform::WindowEvent::PointerScrolled {
                        position: slint::LogicalPosition::new(240.0, 230.0),
                        delta_x: 0.0,
                        delta_y: -60.0,
                    });
                driver.advance_time(30);
            }
            let overflow = facts.get_content_height() - facts.get_viewport_height();
            assert!(
                (facts.get_viewport_y() + overflow).abs() < 20.0,
                "the wheel reached the bottom"
            );

            // The row's viewport offset before the commit.
            let offset_before = facts.get_scale_row_y() + facts.get_viewport_y();

            // Commit UP via the field; the Ok reply settles.
            window.invoke_settings_field_edited(4, "3.0".into());
            window.invoke_settings_scale_committed("3.0".into());
            // The #412 capture rides the same ticked lane: this
            // journey's resized window legitimately emitted one
            // geometry snapshot on the first tick after the resize.
            // Drained here per the plan's stray-capture rule (the
            // test counts the commit's own lane, never the capture's).
            let mut requests: Vec<_> = harness
                .drain_requests()
                .into_iter()
                .filter(|request| {
                    !matches!(
                        request,
                        taskboard_ui_slint::requests::UiRequest::WindowGeometryChanged { .. }
                    )
                })
                .collect();
            assert_eq!(requests.len(), 1);
            let taskboard_ui_slint::requests::UiRequest::SetScale { reply, .. } =
                requests.remove(0)
            else {
                panic!("the scale request routed");
            };
            reply.send(Ok(())).expect("the reply lane is alive");
            harness.handle.drain_setting_replies();
            driver.advance_time(0);

            // Up-leg: the row's viewport offset is preserved within a
            // row height.
            let offset_after = facts.get_scale_row_y() + facts.get_viewport_y();
            assert!(
                (offset_after - offset_before).abs() <= 60.0,
                "the scale row stayed put across the up-commit: {offset_before} -> {offset_after}"
            );
            let vy = facts.get_viewport_y();
            let min_vy = (facts.get_viewport_height() - facts.get_content_height()).min(0.0);
            assert!(
                vy >= min_vy - 0.01 && vy <= 0.01,
                "in bounds after the up-commit"
            );

            // Commit DOWN again; the viewport must land within bounds
            // (no blank screen — the finding-25 direction).
            window.invoke_settings_field_edited(4, "1.0".into());
            window.invoke_settings_scale_committed("1.0".into());
            let mut requests = harness.drain_requests();
            assert_eq!(requests.len(), 1);
            let taskboard_ui_slint::requests::UiRequest::SetScale { reply, .. } =
                requests.remove(0)
            else {
                panic!("the second scale request routed");
            };
            reply.send(Ok(())).expect("the reply lane is alive");
            harness.handle.drain_setting_replies();
            driver.advance_time(0);
            let vy = facts.get_viewport_y();
            let min_vy = (facts.get_viewport_height() - facts.get_content_height()).min(0.0);
            assert!(
                vy >= min_vy - 0.01 && vy <= 0.01,
                "the viewport is within bounds after the down-commit (no blank): {vy} in [{min_vy}, 0]"
            );

            // Manual scrolling afterwards is never fought: a wheel
            // event moves the viewport (the anchor consumed once).
            window
                .window()
                .dispatch_event(slint::platform::WindowEvent::PointerScrolled {
                    position: slint::LogicalPosition::new(240.0, 230.0),
                    delta_x: 0.0,
                    delta_y: -60.0,
                });
            driver.advance_time(30);
            assert!(
                facts.get_viewport_y() < vy,
                "the manual wheel scroll stuck (the anchor consumed once)"
            );
        },
    );
}

// ---------------------------------------------------------------------
// r3 D18: the status line's pinned placement
// ---------------------------------------------------------------------

/// The status line sits outside the scroll viewport (r3 D18, dispatch
/// §5 c): at scale 3.0 in the min-floor window, triggering an outcome
/// renders the pinned row above the Flickable's band — readable
/// without scrolling (finding 20) — while the pinned header stays
/// put; the hidden state leaves the scroll geometry untouched
/// (layouts skip invisible children).
#[test]
fn the_status_line_pins_above_the_scroll_viewport() {
    let (_fixture, state) = fixture::golden_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |driver: &mut SlintDriver| {
            let settings = UiSettings {
                scale: taskboard_ui_slint::UiScale::new(3.0).expect("valid"),
                ..UiSettings::default()
            };
            let mut harness = Harness::mount_with_settings(SlintDriver::default(), state, settings);
            driver.bind(&harness.handle);
            driver.set_window_size(480 * 3, 400 * 3);
            harness.press(ActionId::AppSettings);
            settle_auto_lists(&harness, no_rows);
            let window = harness.handle.window();
            let model = || window.global::<taskboard_ui_slint::SettingsModel>();
            driver.advance_time(0);

            // Hidden mount: no outcome, and the scroll host occupies
            // its geometry.
            assert_eq!(
                model().get_last_outcome(),
                taskboard_ui_slint::SettingsOutcome::None
            );
            let back_y = |driver: &SlintDriver| {
                driver
                    .find_by_label("Back")
                    .expect("the pinned Back affordance")
                    .absolute_position()
                    .y
            };
            let back_hidden = back_y(driver);

            // Trigger an outcome (the seam-local scale refusal).
            window.invoke_settings_scale_committed("not a number".into());
            driver.advance_time(0);
            assert_ne!(
                model().get_last_outcome(),
                taskboard_ui_slint::SettingsOutcome::None,
                "the outcome landed"
            );

            // The status row renders OUTSIDE the Flickable's band:
            // entirely above the viewport's top edge (measured after
            // the outcome — a visible row legitimately shrinks the
            // viewport, the fix).
            let flick_y = driver
                .find_all_by_id("SettingsView::flick")
                .into_iter()
                .next()
                .expect("the scroll host")
                .absolute_position()
                .y;
            let status = driver
                .find_all_by_id("SettingsView::status-line")
                .into_iter()
                .next()
                .expect("the pinned status line");
            let pos = status.absolute_position();
            let size = status.size();
            assert!(
                pos.y + size.height <= flick_y,
                "the status row (y {}, h {}) sits above the viewport top {}",
                pos.y,
                size.height,
                flick_y
            );

            // The pinned header never moved.
            assert_eq!(back_y(driver), back_hidden, "the header stays pinned");
        },
    );
}

// ---------------------------------------------------------------------
// r3 D16: the password eye toggle
// ---------------------------------------------------------------------

/// The eye toggle (r3 D16, dispatch §5 a): the secret field carries a
/// discoverable a11y button beside it; toggling is markup-local —
/// every model property stays untouched and the lane stays silent.
/// The reveal state itself (dots vs plaintext) is a Tier-4 visual,
/// not harness-pinned; the write-only redaction contract (the
/// emptiness oracle, nothing secret on any model/Debug) is pinned by
/// the save ceremony journey and the adapter's draft mirror.
#[test]
fn the_eye_toggles_locally_without_leaking_the_secret() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state.clone(), move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);
        let window = harness.handle.window();
        let model = || window.global::<taskboard_ui_slint::SettingsModel>();

        // Type a secret through the mirror path.
        window.invoke_settings_field_edited(3, "hunter2-secret".into());
        let model_snapshot = (
            model().get_draft_server(),
            model().get_draft_username(),
            model().get_save_enabled(),
        );

        // The eye is discoverable as an accessible button beside
        // the password field.
        let eyes: Vec<_> = harness
            .driver
            .find_all_by_label("Reveal")
            .into_iter()
            .filter(support::driver::Element::is_accessible_button)
            .collect();
        assert_eq!(eyes.len(), 1, "exactly one eye on the form");

        // Toggle: no model property moves, the lane stays silent.
        eyes.into_iter()
            .next()
            .expect("the eye")
            .invoke_default_action();
        harness.driver.advance_time(0);
        assert_eq!(
            (
                model().get_draft_server(),
                model().get_draft_username(),
                model().get_save_enabled(),
            ),
            model_snapshot,
            "the toggle touched nothing but the field's local state"
        );
        assert!(harness.drain_requests().is_empty(), "zero lane traffic");

        // Re-toggle: the label swaps with the state.
        let concealed: Vec<_> = harness
            .driver
            .find_all_by_label("Conceal")
            .into_iter()
            .filter(support::driver::Element::is_accessible_button)
            .collect();
        assert_eq!(concealed.len(), 1, "the eye relabels with the state");
        concealed
            .into_iter()
            .next()
            .expect("the relabelled eye")
            .invoke_default_action();
        harness.driver.advance_time(0);
        assert_eq!(
            (
                model().get_draft_server(),
                model().get_draft_username(),
                model().get_save_enabled(),
            ),
            model_snapshot,
            "the second toggle is equally local"
        );
    });
}

// ---------------------------------------------------------------------
// r3 D19: the validity flavour (per-field, per keystroke)
// ---------------------------------------------------------------------

/// The validity flavour tracks every field per keystroke (r3 D19,
/// dispatch §5 d): empty renders neutral with no error line, a
/// failing field renders invalid with a non-empty error element, a
/// passing field renders valid — and the Save gate (the same ladder,
/// one source of truth) tracks the draft throughout. The error copy
/// itself is presentation text and is never asserted (§7-R3).
#[test]
fn the_validity_flavour_tracks_each_field_per_keystroke() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);
        let window = harness.handle.window();
        let model = || window.global::<taskboard_ui_slint::SettingsModel>();

        // The empty mount: every field neutral, no error line.
        assert_eq!(model().get_validity_server(), FieldValidity::Neutral);
        assert_eq!(model().get_error_server(), "");
        assert!(
            harness
                .driver
                .find_all_by_id("LabeledField::error-line")
                .is_empty(),
            "no error line renders on the empty mount"
        );

        // A bad URL: invalid flavour + non-empty error element, the
        // Save gate closed.
        window.invoke_settings_field_edited(1, "not a url".into());
        assert_eq!(model().get_validity_server(), FieldValidity::Invalid);
        assert_ne!(model().get_error_server(), "");
        assert_eq!(model().get_validity_username(), FieldValidity::Neutral);
        assert!(!model().get_save_enabled(), "the gate follows the ladder");

        // Fixed: valid flavour, the line gone.
        window.invoke_settings_field_edited(1, "https://c.example".into());
        assert_eq!(model().get_validity_server(), FieldValidity::Valid);
        assert_eq!(model().get_error_server(), "");

        // Empty again: back to neutral, never an error line.
        window.invoke_settings_field_edited(1, "".into());
        assert_eq!(model().get_validity_server(), FieldValidity::Neutral);
        assert_eq!(model().get_error_server(), "");
        window.invoke_settings_field_edited(1, "https://c.example".into());

        // The username: whitespace-only is invalid (the trimmed
        // ladder rule), a name valid.
        window.invoke_settings_field_edited(2, "   ".into());
        assert_eq!(model().get_validity_username(), FieldValidity::Invalid);
        window.invoke_settings_field_edited(2, "alice".into());
        assert_eq!(model().get_validity_username(), FieldValidity::Valid);

        // The password rides the draft mirror: typed text is
        // valid; the redaction contract is pinned by the save
        // ceremony journey.
        window.invoke_settings_field_edited(3, "pw".into());
        assert_eq!(model().get_validity_password(), FieldValidity::Valid);

        // All fields pass: the gate opened.
        assert!(model().get_save_enabled(), "the valid draft enables Save");
    });
}

/// The scale field's flavour carries the typed detail (r3 D20a): a
/// parse miss on Return renders the invalid flavour + error line and
/// the status Rejected *with* the typed scale detail (the recorded
/// decision upgrading the r2 pins' detail-less Rejected), and the
/// typo stays in the field.
#[test]
fn a_scale_parse_miss_renders_the_invalid_flavour_and_typed_detail() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);
        let window = harness.handle.window();
        let model = || window.global::<taskboard_ui_slint::SettingsModel>();

        // The typed draft rides the edited seam (the field's
        // per-keystroke path), then Return.
        window.invoke_settings_field_edited(4, "abc".into());
        window.invoke_settings_scale_committed("abc".into());
        assert_eq!(model().get_last_outcome(), SettingsOutcome::Rejected);
        assert_eq!(model().get_validity_scale(), FieldValidity::Invalid);
        assert_ne!(model().get_error_scale(), "", "the error line renders");
        assert_eq!(
            model().get_scale_echo(),
            "abc",
            "the typo stays visible under the flavour"
        );

        // A typed Err reply's revert and a successful commit are
        // pinned by the scale trio journeys.
    });
}

// ---------------------------------------------------------------------
// r2 D28: the status line's text and auto-clear lifetime
// ---------------------------------------------------------------------

/// Terminal status shows mapped text and auto-clears under the mock
/// clock (r2 D28): the seam-local Rejected (a scale parse miss — no
/// lane round-trip; recorded decision, r3 D20a: since then it also
/// carries the typed `Invalid{Scale, NotKebab}` detail and the field
/// flavour — these pins assert outcome lifetime only) is visible for
/// `STATUS_VISIBLE_MS`, then returns to
/// hidden (outcome None, text empty — the VM cleared, so no refresh
/// can resurrect it).
#[test]
fn a_terminal_status_shows_text_then_auto_clears_under_the_mock_clock() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::AppSettings);
        let model = || {
            harness
                .handle
                .window()
                .global::<taskboard_ui_slint::SettingsModel>()
        };
        assert_eq!(
            model().get_last_outcome(),
            taskboard_ui_slint::SettingsOutcome::None,
            "the mount starts hidden"
        );

        harness
            .handle
            .window()
            .invoke_settings_scale_committed("not a number".into());
        assert_eq!(
            model().get_last_outcome(),
            taskboard_ui_slint::SettingsOutcome::Rejected,
            "the terminal outcome landed"
        );
        assert_ne!(
            model().get_status_text(),
            "",
            "the status shows its mapped text"
        );

        harness
            .driver
            .advance_time(taskboard_ui_slint::settings_status::STATUS_VISIBLE_MS - 1);
        assert_ne!(
            model().get_last_outcome(),
            taskboard_ui_slint::SettingsOutcome::None,
            "still visible one tick before the deadline"
        );
        harness.driver.advance_time(1);
        assert_eq!(
            model().get_last_outcome(),
            taskboard_ui_slint::SettingsOutcome::None,
            "the auto-clear fired at the deadline"
        );
        assert_eq!(model().get_status_text(), "", "the text cleared with it");
    });
}

/// A new outcome re-arms the auto-clear (r2 D28; the scale commit's
/// typed detail arrived later, r3 D20a — recorded decision, the pins
/// here assert outcome lifetime only): seven seconds after
/// the first terminal outcome a second one landed three seconds in —
/// the status must still be visible, clearing only `STATUS_VISIBLE_MS`
/// after the *second* outcome (the tooltip-restart pin's shape).
#[test]
fn a_new_outcome_re_arms_the_status_clear() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::AppSettings);
        let model = || {
            harness
                .handle
                .window()
                .global::<taskboard_ui_slint::SettingsModel>()
        };
        let window = harness.handle.window();

        window.invoke_settings_scale_committed("not a number".into());
        harness
            .driver
            .advance_time(taskboard_ui_slint::settings_status::STATUS_VISIBLE_MS - 2_000);
        window.invoke_settings_scale_committed("0.0".into());
        harness
            .driver
            .advance_time(taskboard_ui_slint::settings_status::STATUS_VISIBLE_MS - 2_000);
        assert_ne!(
            model().get_last_outcome(),
            taskboard_ui_slint::SettingsOutcome::None,
            "still visible past the FIRST outcome's deadline — the re-arm reset it"
        );
        harness.driver.advance_time(2_000);
        assert_eq!(
            model().get_last_outcome(),
            taskboard_ui_slint::SettingsOutcome::None,
            "the clear rides the second outcome's deadline"
        );
    });
}

/// A busy status never auto-clears mid-flight (r2 D28): the Save
/// click's Busy holds past twice the clear window; the Ok reply arms
/// the clear, which then fires.
#[test]
fn busy_status_holds_until_the_reply_lands() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::AppSettings);
        let model = || {
            harness
                .handle
                .window()
                .global::<taskboard_ui_slint::SettingsModel>()
        };

        // A valid draft: the Save click routes the ceremony.
        let window = harness.handle.window();
        window.invoke_settings_field_edited(1, "https://c.example".into());
        window.invoke_settings_field_edited(2, "alice".into());
        window.invoke_settings_field_edited(3, "hunter2-secret".into());
        window.invoke_settings_save_clicked(
            "https://c.example".into(),
            "alice".into(),
            "hunter2-secret".into(),
        );
        assert_eq!(
            model().get_last_outcome(),
            taskboard_ui_slint::SettingsOutcome::Busy,
        );

        // Twice the clear window: the busy status holds (the
        // timer was stopped, never armed).
        harness
            .driver
            .advance_time(2 * taskboard_ui_slint::settings_status::STATUS_VISIBLE_MS);
        assert_eq!(
            model().get_last_outcome(),
            taskboard_ui_slint::SettingsOutcome::Busy,
            "busy never auto-clears mid-flight"
        );

        // The reply lands through the drain: Ok, the clear armed.
        let mut requests = harness.drain_requests();
        let taskboard_ui_slint::requests::UiRequest::SaveConnection { reply, .. } =
            requests.remove(0)
        else {
            panic!("the save request routed");
        };
        // The r2 D32 reply carries the full pair (boards +
        // connectors): both surfaces re-render from one reply.
        reply
            .send(Ok(taskboard_ui_slint::requests::ConnectionsSnapshot {
                boards: Vec::new(),
                connectors: vec![taskboard_ui_slint::requests::ConnectorInfo {
                    name: "home".into(),
                    server_url: "https://c.example".into(),
                    username: "alice".into(),
                    backend: taskboard_ui_slint::requests::ConnectorBackend::Nextcloud,
                }],
            }))
            .expect("the reply lane is alive");
        harness.handle.drain_setting_replies();
        assert_eq!(
            model().get_last_outcome(),
            taskboard_ui_slint::SettingsOutcome::Ok,
            "the Ok reply is visible"
        );
        harness
            .driver
            .advance_time(taskboard_ui_slint::settings_status::STATUS_VISIBLE_MS);
        assert_eq!(
            model().get_last_outcome(),
            taskboard_ui_slint::SettingsOutcome::None,
            "the Ok status auto-clears"
        );
    });
}

// ---------------------------------------------------------------------
// r2 D29, r4 D38: the scale slider's gesture (press / release)
// ---------------------------------------------------------------------

/// The slider's release commits once per gesture (r2 D29, r4 D38):
/// release routes exactly one `SetScale` carrying the final value,
/// whose Ok reply leaves the outcome Ok and the scale persisted; the
/// lane sees nothing before the release.
#[test]
fn the_slider_holds_the_gesture_and_commits_once_on_release() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);
        let window = harness.handle.window();
        let scale = || {
            window
                .global::<taskboard_ui_slint::Theme>()
                .get_base_scale()
        };

        window.invoke_settings_scale_pressed();
        assert!(
            harness.drain_requests().is_empty(),
            "the held gesture writes no lane request"
        );

        window.invoke_settings_scale_released(2.0);
        let mut requests = harness.drain_requests();
        assert_eq!(requests.len(), 1, "exactly one SetScale per gesture");
        // 2.0 is exactly representable — the guard pattern keeps
        // clippy's float_cmp appeased without a magic margin.
        assert!(matches!(
            &requests[0],
            taskboard_ui_slint::requests::UiRequest::SetScale { scale, .. }
                if scale.total_cmp(&2.0) == std::cmp::Ordering::Equal
        ));
        let model = || window.global::<taskboard_ui_slint::SettingsModel>();
        assert_eq!(
            model().get_last_outcome(),
            taskboard_ui_slint::SettingsOutcome::Busy,
        );
        let taskboard_ui_slint::requests::UiRequest::SetScale { reply, .. } = requests.remove(0)
        else {
            panic!("the scale request routed");
        };
        reply.send(Ok(())).expect("the reply lane is alive");
        harness.handle.drain_setting_replies();
        assert_eq!(
            model().get_last_outcome(),
            taskboard_ui_slint::SettingsOutcome::Ok,
        );
        assert_eq!(scale(), 2.0, "the committed scale stands");
    });
}

/// A slider gesture is inert while an operation is pending (r2 D29):
/// the silent pending gate absorbs press and release — no `SetScale`,
/// no scale movement, no outcome change.
#[test]
fn a_slider_gesture_is_inert_while_an_op_is_pending() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);
        let window = harness.handle.window();
        let scale = || {
            window
                .global::<taskboard_ui_slint::Theme>()
                .get_base_scale()
        };
        let model = || window.global::<taskboard_ui_slint::SettingsModel>();

        // Make an op pending (the preset pick; the request rides
        // the lane and stays unanswered — pending is the state).
        window.invoke_settings_preset_picked(2);
        assert_eq!(harness.drain_requests().len(), 1);
        assert_eq!(
            model().get_last_outcome(),
            taskboard_ui_slint::SettingsOutcome::Busy,
        );
        assert_eq!(scale(), 1.0, "the mount scale stands");

        window.invoke_settings_scale_pressed();
        window.invoke_settings_scale_released(2.0);
        assert!(
            harness.drain_requests().is_empty(),
            "no SetScale while pending"
        );
        assert_eq!(scale(), 1.0, "the scale never moved");
        assert_eq!(
            model().get_last_outcome(),
            taskboard_ui_slint::SettingsOutcome::Busy,
            "the outcome is untouched"
        );
    });
}

/// A slider commit reverts on a typed error reply (r2 D29): the
/// Err reply restores the pre-**gesture** scale, and the outcome is
/// the typed fold of the error — outcome-agnostic revert.
#[test]
fn a_slider_commit_reverts_on_a_typed_error_reply() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);
        let window = harness.handle.window();
        let scale = || {
            window
                .global::<taskboard_ui_slint::Theme>()
                .get_base_scale()
        };
        let model = || window.global::<taskboard_ui_slint::SettingsModel>();
        assert_eq!(scale(), 1.0);

        window.invoke_settings_scale_pressed();
        window.invoke_settings_scale_released(2.0);
        let mut requests = harness.drain_requests();
        let taskboard_ui_slint::requests::UiRequest::SetScale { reply, .. } = requests.remove(0)
        else {
            panic!("the scale request routed");
        };
        reply
            .send(Err(
                taskboard_ui_slint::requests::SettingsError::PersistFailed,
            ))
            .expect("the reply lane is alive");
        harness.handle.drain_setting_replies();
        assert_eq!(
            scale(),
            1.0,
            "the revert restores the persisted scale, not the preview"
        );
        assert_eq!(
            model().get_last_outcome(),
            taskboard_ui_slint::SettingsOutcome::Failed,
            "the typed error folds to its outcome"
        );
    });
}

// ---------------------------------------------------------------------
// r2 D30: the settings content scrolls under the pinned header
// ---------------------------------------------------------------------

/// The scale-3.0 reachability contract (r2 D30, dispatch §6 f): at
/// scale 3.0 in the scale-multiplied min-floor window the content
/// overflows, the scroll reaches the scale controls (the content's
/// tail), the pinned header never moves, and the Window size
/// invariant holds throughout.
#[test]
fn settings_scroll_reaches_the_scale_controls_at_scale_3() {
    let (_fixture, state) = fixture::golden_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |driver: &mut SlintDriver| {
            let settings = UiSettings {
                scale: taskboard_ui_slint::UiScale::new(3.0).expect("valid"),
                ..UiSettings::default()
            };
            let mut harness = Harness::mount_with_settings(SlintDriver::default(), state, settings);
            driver.bind(&harness.handle);
            driver.set_window_size(480 * 3, 400 * 3);
            harness.press(ActionId::AppSettings);
            assert_eq!(harness.handle.window().get_current_view(), View::Settings);

            let window = harness.handle.window();
            let facts = harness
                .handle
                .window()
                .global::<taskboard_ui_slint::SettingsScrollFacts>();
            assert!(
                facts.get_content_height() > facts.get_viewport_height(),
                "the overflow exists at scale 3.0 in the min-floor window"
            );

            let back_y = |driver: &mut SlintDriver| {
                driver
                    .find_by_label("Back")
                    .expect("the pinned Back affordance")
                    .absolute_position()
                    .y
            };
            let before = back_y(driver);

            // Scroll to the bottom: the content's tail — the scale
            // row and the status row — becomes reachable.
            let overflow = facts.get_content_height() - facts.get_viewport_height();
            facts.set_viewport_y(-overflow);
            driver.advance_time(0);
            assert!(
                (facts.get_viewport_y() + overflow).abs() < 0.01,
                "the write-back landed (the two-way binding)"
            );

            // The content's tail moved past the scale row (the GUI
            // settings editor's sections joined below it): the
            // time-constants block's last field is the deepest
            // labelled addressable, and it sits inside the window
            // after the scroll.
            let tail_field = driver
                .find_by_label("Timer presets (minutes)")
                .expect("the display field is addressable");
            let pos = tail_field.absolute_position();
            let size = tail_field.size();
            assert!(
                pos.y >= 0.0 && pos.y + size.height <= 400.0 * 3.0,
                "the content tail sits inside the window after the scroll"
            );
            // The status row is the content's last child: with the
            // viewport at the bottom the content's bottom edge is
            // exactly the viewport's bottom edge, so the tail is on
            // screen by construction.
            assert!(
                (facts.get_viewport_y() + facts.get_content_height() - facts.get_viewport_height())
                    .abs()
                    < 0.01,
                "the content tail (the status row) is reachable"
            );

            // The pinned header: the Back affordance's y never moved.
            assert_eq!(back_y(driver), before, "the header never scrolls away");

            // The Window invariant: no width/height binding may react
            // to the scale — the dims out-properties are unchanged
            // across the whole journey.
            assert_eq!(window.get_window_w(), 480.0 * 3.0);
            assert_eq!(window.get_window_h(), 400.0 * 3.0);
        },
    );
}

// ---------------------------------------------------------------------
// r2 D31: the InfoTip help affordances
// ---------------------------------------------------------------------

/// Every settings field carries its `InfoTip` (r2 D31): with one seeded
/// connector row the seven placements resolve by element id — the
/// four `LabeledField` tips (Name, Server, Username, App password),
/// the scale row's, the keymap header's, and the connection row's.
/// Role-less elements have no accessible-label address, hence id
/// addressing; the count pins the placements, never the text.
#[test]
fn every_settings_field_carries_its_info_tip() {
    let (_fixture, state) = fixture::golden_state();
    let settings = UiSettings {
        connectors: vec![taskboard_ui_slint::requests::ConnectorInfo {
            name: "nextcloud".into(),
            server_url: "https://c.example".into(),
            username: "alice".into(),
            backend: taskboard_ui_slint::requests::ConnectorBackend::Nextcloud,
        }],
        ..UiSettings::default()
    };
    support::harness::run_journey_with_settings(state, settings, move |harness| {
        harness.press(ActionId::AppSettings);
        // The general fields' tips sit deep in the scroll: the
        // testing backend addresses laid-out elements only, so
        // the window grows tall enough to lay every placement out
        // on screen (the id addressing, not visibility, is the
        // pin's subject).
        harness.driver.set_window_size(1000, 2400);
        harness.driver.advance_time(0);
        assert_eq!(harness.handle.window().get_current_view(), View::Settings);
        let driver = &mut harness.driver;
        driver.advance_time(0);

        // The backend's id match reports the tip's subtree too
        // (the chain carries the id), so every count pins DISTINCT
        // physical squares — one per placement.
        let distinct_spots = |driver: &SlintDriver, id: &str| {
            let mut spots: Vec<(f32, f32)> = driver
                .find_all_by_id(id)
                .iter()
                .map(|tip| {
                    let p = tip.absolute_position();
                    (p.x, p.y)
                })
                .collect();
            spots.sort_by(|a, b| a.partial_cmp(b).expect("no NaN positions"));
            spots.dedup();
            spots.len()
        };
        assert_eq!(
            distinct_spots(driver, "LabeledField::help-tip"),
            22,
            "the three sign-in fields, the fifteen general fields (the \
                 Files row's poll cadence field, #1083, and the seven \
                 #1698 time-constant rows included), and the four focus \
                 minute fields each carry a tip"
        );
        for id in [
            "SettingsView::help-scale",
            "SettingsView::help-keymap",
            "SettingsView::help-rows",
        ] {
            assert_eq!(distinct_spots(driver, id), 1, "exactly one tip at {id}");
        }
    });
}

/// A hover on an `InfoTip` arms the generalized tooltip (r2 D31): the
/// pending state arms immediately, the mock clock's 600 ms delay
/// shows it with a non-empty description (the help fact — content
/// never asserted), and moving away hides it.
#[test]
fn an_info_tip_hover_arms_the_generalized_tooltip() {
    let (_fixture, mut state) = fixture::golden_state();
    // The golden fixture now seeds a running timer (DR-5/4, D-TU12);
    // its chip control trips the testing backend's element traversal
    // (a second conditional control in the status row makes the
    // SettingsView query return empty — backend limitation, not
    // behavior: the settings journeys pass with the chip mounted).
    // The tooltip machinery is this test's subject; it runs on a
    // chip-free chrome. Issue-worthy against the backend harness.
    state.tracking.entries.clear();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |driver: &mut SlintDriver| {
            let mut harness = Harness::mount(SlintDriver::default(), state);
            harness.press(ActionId::AppSettings);
            driver.bind(&harness.handle);
            // The regular/expansive breakpoint: at the compact
            // default the backend's element traversal returns empty
            // over the selector's label-above branch (the recorded
            // chip-free-chrome limitation, extended by one branch).
            driver.set_window_size(1000, 900);
            driver.advance_time(0);

            let tip = driver
                .find_all_by_id("SettingsView::help-scale")
                .into_iter()
                .next()
                .expect("the scale tip is present");
            let pos = tip.absolute_position();
            let size = tip.size();
            driver.hover_at(pos.x + size.width / 2.0, pos.y + size.height / 2.0);

            let tooltip = harness
                .handle
                .window()
                .global::<taskboard_ui_slint::TooltipState>();
            assert!(tooltip.get_pending(), "the hover armed the delay");
            driver.advance_time(600);
            assert!(tooltip.get_visible(), "the delay fired");
            assert_ne!(
                tooltip.get_description(),
                "",
                "the help fact rides the description slot"
            );

            // Moving away dismisses (the D13 lifecycle).
            driver.hover_at(4.0, 4.0);
            assert!(!tooltip.get_pending());
            assert!(!tooltip.get_visible());
        },
    );
}

// -- US-57: the OnRestart knob commit marks the outcome (#819) -------

use taskboard_ui_slint::requests::{ApplySemantics, SettingsSnapshot};

/// The journey hand-over's general snapshot: the editable lattice's
/// fixture values with `reminders.sink`/`reminders.tick_secs` in the
/// applies map (`reminders.sink` `OnRestart` — the registry's real
/// verdict; `reminders.tick_secs` Live).
fn restart_marker_snapshot() -> SettingsSnapshot {
    let mut snapshot = SettingsSnapshot::default();
    snapshot.applies.insert(
        "reminders.sink".to_owned(),
        ApplySemantics::on_restart("fixture"),
    );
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

            // The OnRestart knob: the sink pick commits through the
            // segment seam; the reply carries the fresh snapshot whose
            // applies map is the verdict authority.
            window.invoke_settings_sink_picked(2);
            let mut requests = harness.drain_requests();
            let taskboard_ui_slint::requests::UiRequest::SetReminderSink { sink, reply } =
                requests.remove(0)
            else {
                panic!("the sink intent routed");
            };
            assert_eq!(sink, taskboard_ui_slint::requests::ReminderSink::Desktop);
            let mut fresh = restart_marker_snapshot();
            fresh.reminder_sink = taskboard_ui_slint::requests::ReminderSink::Desktop;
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

            // Arm the marker with an OnRestart commit (the S2 leg,
            // compressed to its reply).
            window.invoke_settings_sink_picked(2);
            let mut requests = harness.drain_requests();
            let taskboard_ui_slint::requests::UiRequest::SetReminderSink { reply, .. } =
                requests.remove(0)
            else {
                panic!("the sink intent routed");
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
