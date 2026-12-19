// SPDX-License-Identifier: AGPL-3.0-only

//! The roaming settings consumption journeys (the #701 UI chunk):
//! US-5's adopt ladder (S1 dispatch, S2 busy refusal, S3 the
//! posture-less typed refusal, S4 the settled re-render). Assertion
//! discipline as everywhere: typed model properties, the fold's tone
//! variants, and the drained requests; label/status text is never
//! matched.

use crate::journeys_support::{no_rows, settle_auto_lists};
use crate::support;
use crate::support::driver::JourneyDriver as _;
use slint::ComponentHandle as _;
use slint::Model as _;
use support::driver::{DriverOptions, SlintDriver};
use support::fixture;
use support::harness::Harness;
use taskboard_domain::AppState;
use taskboard_domain::RoamingPosture;
use taskboard_ui_slint::UiSettings;
use taskboard_ui_slint::actions::ActionId;
use taskboard_ui_slint::requests::{RoamingDivergence, SettingsSnapshot};

// ---------------------------------------------------------------------
// The divergence fixtures (the Task-1 data lane's shape): typed
// postures only — the fold is an enum end to end, and the journeys
// assert tones/presence/counts, never the badge or caption text.

/// Two differing keys (`day_start_time` + `reminders_enabled`), one
/// converged key (`due_soon_days`); every other name stays MISSING
/// from the map (the defensive quiet arm rides the fold). The local
/// literals are the echo forms the fixtures' default snapshot mints
/// (Decision 56's faithful-literal rule).
fn divergent_snapshot() -> SettingsSnapshot {
    SettingsSnapshot {
        roaming: [
            (
                "day_start_time",
                RoamingPosture::BothPresent { differs: true },
                "08:30",
                "00:00",
            ),
            (
                "reminders_enabled",
                RoamingPosture::BothPresent { differs: true },
                "true",
                "false",
            ),
            (
                "due_soon_days",
                RoamingPosture::BothPresent { differs: false },
                "1",
                "1",
            ),
        ]
        .into_iter()
        .map(|(name, posture, fleet, local)| {
            (
                name.to_owned(),
                RoamingDivergence {
                    posture,
                    fleet_value: fleet.to_owned(),
                    local_value: local.to_owned(),
                },
            )
        })
        .collect(),
        ..SettingsSnapshot::default()
    }
}

/// The ring-of-one fixture: exactly one differing key.
fn single_differs_snapshot() -> SettingsSnapshot {
    SettingsSnapshot {
        roaming: [(
            "day_start_time",
            RoamingPosture::BothPresent { differs: true },
            "08:30",
            "00:00",
        )]
        .into_iter()
        .map(|(name, posture, fleet, local)| {
            (
                name.to_owned(),
                RoamingDivergence {
                    posture,
                    fleet_value: fleet.to_owned(),
                    local_value: local.to_owned(),
                },
            )
        })
        .collect(),
        ..SettingsSnapshot::default()
    }
}

/// The focus-timing summary-line fixture (ruling 2026-12-19, Decision
/// 41): the one many-to-one setting differs — its furniture mounts on
/// the summary line under the Focus section header. The fleet literal
/// carries the one producer's Decision-42 human form; the echoed
/// minute fields carry the device's DIFFERING local durations
/// (25/5/15/4) so the Decision-56 pin exercises the badge's value
/// half against a genuinely different fleet value (30). Fixtures mint
/// the lane data directly, so the strings are representative, never
/// asserted.
fn focus_timing_differs_snapshot() -> SettingsSnapshot {
    SettingsSnapshot {
        focus_work_mins: 25,
        focus_break_mins: 5,
        focus_long_break_mins: 15,
        focus_long_break_every: 4,
        roaming: [(
            "focus_timing",
            RoamingPosture::BothPresent { differs: true },
            "30 / 5 / 15 minutes every 4 blocks",
            // The local half in the SAME one-producer form (Decision
            // 56): the badge composes this string verbatim.
            "25 / 5 / 15 minutes every 4 blocks",
        )]
        .into_iter()
        .map(|(name, posture, fleet, local)| {
            (
                name.to_owned(),
                RoamingDivergence {
                    posture,
                    fleet_value: fleet.to_owned(),
                    local_value: local.to_owned(),
                },
            )
        })
        .collect(),
        ..SettingsSnapshot::default()
    }
}

/// The adopt settle's reply shape (US-5/S4): the adopted key lands
/// roaming-only — the post-adopt fold.
fn adopted_snapshot() -> SettingsSnapshot {
    let mut snapshot = divergent_snapshot();
    snapshot.roaming.insert(
        "day_start_time".to_owned(),
        RoamingDivergence {
            posture: RoamingPosture::RoamingOnly,
            fleet_value: "08:30".to_owned(),
            local_value: "00:00".to_owned(),
        },
    );
    snapshot
}

fn roaming_harness(state: AppState, snapshot: SettingsSnapshot) -> Harness {
    let settings = UiSettings {
        general: snapshot,
        ..UiSettings::default()
    };
    Harness::mount_with_settings(SlintDriver::default(), state, settings)
}

/// US-5/S1: the Adopt pick dispatches exactly one typed adopt request
/// addressed to the roam setting's first dotted key (D-c5), and the
/// lane arms busy (the outcome's structural projection).
#[test]
fn us5_s1_adopt_pick_dispatches_per_key_request() {
    let (_fixture, state) = fixture::golden_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = roaming_harness(state, divergent_snapshot());
            harness.press(ActionId::AppSettings);
            settle_auto_lists(&harness, no_rows);
            let window = harness.handle.window();

            // Pick the first differing row (index 0 = day_start_time).
            window.invoke_settings_roaming_adopt_picked(0);
            let mut requests = harness.drain_requests();
            assert_eq!(requests.len(), 1, "exactly one adopt request staged");
            match requests.remove(0) {
                taskboard_ui_slint::requests::UiRequest::AdoptRoamingSetting { key, reply } => {
                    assert_eq!(
                        key, "preferences.day_start_time",
                        "the request addresses the roam setting's first dotted key"
                    );
                    // Settle the lane cleanly (the reply shape is S4's
                    // subject; here it just parks and drains).
                    let _ = reply.send(Ok(divergent_snapshot()));
                }
                other => {
                    panic!("the adopt pick routes the adopt request, got {other:?}")
                }
            }
            assert_eq!(
                window
                    .global::<taskboard_ui_slint::SettingsModel>()
                    .get_last_outcome(),
                taskboard_ui_slint::SettingsOutcome::Busy,
                "the lane arms busy on the staged adopt"
            );
        },
    );
}

/// US-5/S2: a second pick under a parked adopt refuses typed through
/// the busy lane — zero new requests, the `RequestPending` detail
/// class renders (the T-38 grammar).
#[test]
fn us5_s2_adopt_refuses_while_request_pending() {
    let (_fixture, state) = fixture::golden_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = roaming_harness(state, divergent_snapshot());
            harness.press(ActionId::AppSettings);
            settle_auto_lists(&harness, no_rows);
            let window = harness.handle.window();
            let model = || window.global::<taskboard_ui_slint::SettingsModel>();

            window.invoke_settings_roaming_adopt_picked(0);
            assert_eq!(harness.drain_requests().len(), 1, "the first pick routed");
            // The reply stays deliberately parked: the lane is busy.
            window.invoke_settings_roaming_adopt_picked(0);
            assert!(
                harness.drain_requests().is_empty(),
                "the busy pick routes nothing"
            );
            assert_eq!(
                model().get_last_outcome(),
                taskboard_ui_slint::SettingsOutcome::Rejected
            );
            assert!(
                model().get_last_error_request_pending(),
                "the typed busy posture renders"
            );
        },
    );
}

/// US-5/S3: the pick on a quiet/posture-less key refuses typed BEFORE
/// staging — zero requests, `Rejected`, and the row's facts unchanged
/// (the validate-before-staging gate; the "somehow dispatched" arm).
#[test]
fn us5_s3_adopt_without_a_roaming_row_refuses_typed() {
    let (_fixture, state) = fixture::golden_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = roaming_harness(state, divergent_snapshot());
            harness.press(ActionId::AppSettings);
            settle_auto_lists(&harness, no_rows);
            let window = harness.handle.window();
            let model = || window.global::<taskboard_ui_slint::SettingsModel>();

            // Index 13 = focus_chain: MISSING from the fixture's map —
            // the quiet arm.
            window.invoke_settings_roaming_adopt_picked(13);
            assert!(
                harness.drain_requests().is_empty(),
                "a posture-less key never stages"
            );
            assert_eq!(
                model().get_last_outcome(),
                taskboard_ui_slint::SettingsOutcome::Rejected
            );
            let rows = model().get_roaming_rows();
            let row = rows.row_data(13).expect("the 15-entry model holds");
            assert!(
                row.badge_text.is_empty() && !row.adopt_visible,
                "the quiet row's facts are unchanged by the refusal"
            );
        },
    );
}

/// US-5/S4: the settled adopt reply re-renders the row's posture —
/// the tone flips sync-active, the pick disappears (the reply, never
/// the click, is the render's source; the data lane's drain arm).
#[test]
fn us5_s4_adopt_rerenders_roaming_only_posture() {
    let (_fixture, state) = fixture::golden_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = roaming_harness(state, divergent_snapshot());
            harness.press(ActionId::AppSettings);
            settle_auto_lists(&harness, no_rows);
            let window = harness.handle.window();
            let model = || window.global::<taskboard_ui_slint::SettingsModel>();

            window.invoke_settings_roaming_adopt_picked(0);
            let mut requests = harness.drain_requests();
            assert_eq!(requests.len(), 1, "the adopt staged");
            let taskboard_ui_slint::requests::UiRequest::AdoptRoamingSetting { reply, .. } =
                requests.remove(0)
            else {
                panic!("the adopt pick routes the adopt request");
            };
            reply
                .send(Ok(adopted_snapshot()))
                .expect("the reply lane is alive");
            harness.handle.drain_setting_replies();

            // The banner's count re-derives from the same live fold:
            // the adopted key left the differing set (2 → 1).
            assert_eq!(model().get_roaming_banner_count(), 1);
            assert!(model().get_roaming_banner_visible());

            let rows = model().get_roaming_rows();
            let row = rows.row_data(0).expect("the 15-entry model holds");
            assert_eq!(
                row.badge_tone,
                taskboard_ui_slint::Tone::SyncActive,
                "the adopted row re-derives roaming-only"
            );
            assert!(
                !row.badge_text.is_empty(),
                "the fleet badge still renders (the fleet value runs now)"
            );
            assert!(!row.adopt_visible, "the pick disappears on the re-render");
        },
    );
}

/// US-4/S1 (the focus-timing mount, ruling 2026-12-19, Decision 41):
/// the focus timing is ONE fleet-synced setting spread over the four
/// minute fields, so its divergence furniture mounts on its own
/// summary line DIRECTLY under the Focus section header — above the
/// focus-mode pick row, the section's next member — and the four
/// fields stay clean. The y slots are the mount's typed oracle: the
/// old first-field mount mirrored BELOW the focus-mode row, so the
/// ordering pin fails on the retired mount. The summary line's Adopt
/// pick dispatches the same typed request as any row's pick (index 12
/// → the setting's first dotted key).
#[test]
fn us4_s1_focus_timing_furniture_mounts_on_the_summary_line() {
    let (_fixture, state) = fixture::golden_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |driver| {
            let mut harness = roaming_harness(state, focus_timing_differs_snapshot());
            harness.press(ActionId::AppSettings);
            settle_auto_lists(&harness, no_rows);
            driver.advance_time(0);
            let window = harness.handle.window();
            let facts = || window.global::<taskboard_ui_slint::SettingsRoamingFacts>();

            let summary_y = facts().get_y_focus_timing();
            assert!(
                summary_y > 0.0,
                "the summary line mounts and mirrors its content-space y"
            );
            assert!(
                summary_y < facts().get_y_focus_enabled(),
                "the summary line sits directly under the Focus section header, \
                 above the focus-mode pick row"
            );

            // The summary line's Adopt pick (roam index 12) stages the
            // same typed adopt request as every row's pick.
            window.invoke_settings_roaming_adopt_picked(12);
            let mut requests = harness.drain_requests();
            assert_eq!(
                requests.len(),
                1,
                "the summary line's pick stages one adopt"
            );
            match requests.remove(0) {
                taskboard_ui_slint::requests::UiRequest::AdoptRoamingSetting { key, reply } => {
                    assert_eq!(
                        key, "focus.work_mins",
                        "the request addresses the focus_timing setting's first dotted key"
                    );
                    // Settle the lane cleanly (the reply's re-render is
                    // S4's subject; here it parks and drains).
                    let _ = reply.send(Ok(focus_timing_differs_snapshot()));
                }
                other => {
                    panic!("the adopt pick routes the adopt request, got {other:?}")
                }
            }
            assert_eq!(
                window
                    .global::<taskboard_ui_slint::SettingsModel>()
                    .get_last_outcome(),
                taskboard_ui_slint::SettingsOutcome::Busy,
                "the lane arms busy on the staged adopt"
            );
        },
    );
}

/// US-4/S3: the banner mounts iff ≥1 key differs — the flag rides the
/// structural count (0/1/2 differing fixtures); zero differences
/// leave the mount absent (the true-absence conditional).
#[test]
fn us4_s3_banner_mounts_iff_a_key_differs() {
    let (_fixture, state) = fixture::golden_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            for (snapshot, expected_count) in [
                (divergent_snapshot(), 2),
                (single_differs_snapshot(), 1),
                (SettingsSnapshot::default(), 0),
            ] {
                let mut harness = roaming_harness(state.clone(), snapshot);
                harness.press(ActionId::AppSettings);
                settle_auto_lists(&harness, no_rows);
                let model = harness
                    .handle
                    .window()
                    .global::<taskboard_ui_slint::SettingsModel>();
                assert_eq!(
                    model.get_roaming_banner_count(),
                    expected_count,
                    "the count is the differing-key count"
                );
                assert_eq!(
                    model.get_roaming_banner_visible(),
                    expected_count > 0,
                    "the banner mounts iff ≥1 key differs"
                );
            }
        },
    );
}

/// US-4/S4: the banner's ring button scrolls to and focuses the next
/// differing row — roam-set order, wrapping; a ring of one re-picks
/// the same key. Pure navigation: no request ever dispatches.
#[test]
fn us4_s4_ring_button_scrolls_and_focuses_the_next_differing_row() {
    let (_fixture, state) = fixture::golden_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |driver| {
            let mut harness = roaming_harness(state.clone(), divergent_snapshot());
            harness.press(ActionId::AppSettings);
            settle_auto_lists(&harness, no_rows);
            let window = harness.handle.window();
            let facts = || window.global::<taskboard_ui_slint::SettingsRoamingFacts>();
            let scroll = || window.global::<taskboard_ui_slint::SettingsScrollFacts>();

            assert_eq!(
                facts().get_ring_target_key(),
                -1,
                "no ring pick has landed yet"
            );

            // Pick 1: the first differing row (day_start_time).
            window.invoke_settings_roaming_differs_next_picked();
            assert_eq!(
                facts().get_ring_target_key(),
                0,
                "the first pick targets the first differing row in roam-set order"
            );
            driver.advance_time(0);
            assert_eq!(
                facts().get_focused_key(),
                0,
                "the targeted row's control holds focus"
            );
            assert_eq!(
                scroll().get_viewport_y(),
                -facts().get_ring_target_y(),
                "the viewport sits at the target row (in range: the exact top-of-row scroll)"
            );

            // Pick 2: the second differing row (reminders_enabled).
            window.invoke_settings_roaming_differs_next_picked();
            assert_eq!(facts().get_ring_target_key(), 1);
            driver.advance_time(0);
            assert_eq!(facts().get_focused_key(), 1);

            // Pick 3: wraps to the first.
            window.invoke_settings_roaming_differs_next_picked();
            assert_eq!(facts().get_ring_target_key(), 0, "the ring wraps");
            driver.advance_time(0);
            assert_eq!(facts().get_focused_key(), 0);

            assert!(
                harness.drain_requests().is_empty(),
                "the ring is pure navigation: no request dispatches"
            );

            // A ring of one re-picks the same key.
            let mut harness = roaming_harness(state, single_differs_snapshot());
            harness.press(ActionId::AppSettings);
            settle_auto_lists(&harness, no_rows);
            let window = harness.handle.window();
            let facts = || window.global::<taskboard_ui_slint::SettingsRoamingFacts>();
            window.invoke_settings_roaming_differs_next_picked();
            window.invoke_settings_roaming_differs_next_picked();
            assert_eq!(
                facts().get_ring_target_key(),
                0,
                "a ring of one re-picks its only key"
            );
            assert!(harness.drain_requests().is_empty());
        },
    );
}

/// US-4/S4 (the focus-timing mount, ruling 2026-12-19, Decision 41):
/// the ring lands on the summary line — the walk's target key is 12
/// and the line's Adopt pick holds focus (the line's focused-key
/// mirror, not the first minute field's: the four fields stay clean).
/// Pure navigation, as for every key: no request dispatches.
#[test]
fn us4_s4_ring_lands_on_the_focus_timing_summary_line() {
    let (_fixture, state) = fixture::golden_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |driver| {
            let mut harness = roaming_harness(state, focus_timing_differs_snapshot());
            harness.press(ActionId::AppSettings);
            settle_auto_lists(&harness, no_rows);
            let window = harness.handle.window();
            let facts = || window.global::<taskboard_ui_slint::SettingsRoamingFacts>();
            let scroll = || window.global::<taskboard_ui_slint::SettingsScrollFacts>();

            window.invoke_settings_roaming_differs_next_picked();
            assert_eq!(
                facts().get_ring_target_key(),
                12,
                "the ring targets the focus-timing summary line"
            );
            driver.advance_time(0);
            assert_eq!(
                facts().get_focused_key(),
                12,
                "the walk's focus lands on the summary line's pick"
            );
            assert_eq!(
                scroll().get_viewport_y(),
                -facts().get_ring_target_y(),
                "the viewport sits at the summary line (in range: the exact top-of-row scroll)"
            );
            assert!(
                harness.drain_requests().is_empty(),
                "the ring is pure navigation: no request dispatches"
            );
        },
    );
}

/// US-4/S1: the row furniture folds the typed enum — all four
/// postures across four keys through a real mount, plus the
/// missing-entry quiet arm; per-row tone/presence/adopt-visible
/// assertions (typed facts only, never the badge or caption text).
#[test]
fn us4_s1_posture_badge_folds_the_typed_enum() {
    let (_fixture, state) = fixture::golden_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut snapshot = SettingsSnapshot::default();
            let divergence = |posture| RoamingDivergence {
                posture,
                fleet_value: "7".to_owned(),
                local_value: "7".to_owned(),
            };
            snapshot.roaming.insert(
                "day_start_time".to_owned(),
                divergence(RoamingPosture::LocalOnly),
            );
            snapshot.roaming.insert(
                "reminders_enabled".to_owned(),
                divergence(RoamingPosture::RoamingOnly),
            );
            snapshot.roaming.insert(
                "due_soon_days".to_owned(),
                divergence(RoamingPosture::BothPresent { differs: false }),
            );
            snapshot.roaming.insert(
                "upcoming_days".to_owned(),
                divergence(RoamingPosture::BothPresent { differs: true }),
            );
            // `review_window_short_days` (index 5) stays MISSING: the
            // defensive quiet arm.
            let mut harness = roaming_harness(state, snapshot);
            harness.press(ActionId::AppSettings);
            settle_auto_lists(&harness, no_rows);
            let model = harness
                .handle
                .window()
                .global::<taskboard_ui_slint::SettingsModel>();
            let rows = model.get_roaming_rows();
            assert_eq!(
                rows.row_count(),
                15,
                "the model is total over the pinned roam set"
            );
            let quiet = |row: &taskboard_ui_slint::RoamingRowFacts| {
                row.badge_text.is_empty() && row.fleet_text.is_empty() && !row.adopt_visible
            };
            // LocalOnly: quiet.
            assert!(quiet(&rows.row_data(0).expect("row 0")));
            // RoamingOnly: the sync-active fleet badge, no pick.
            let row = rows.row_data(1).expect("row 1");
            assert_eq!(row.badge_tone, taskboard_ui_slint::Tone::SyncActive);
            assert!(!row.badge_text.is_empty());
            assert!(!row.adopt_visible);
            // Both-present converged: quiet (Q3's provisional reading).
            assert!(quiet(&rows.row_data(3).expect("row 3")));
            // Both-present differing: the warning badge, the fleet
            // caption, the pick.
            let row = rows.row_data(4).expect("row 4");
            assert_eq!(row.badge_tone, taskboard_ui_slint::Tone::Warning);
            assert!(!row.badge_text.is_empty());
            assert!(!row.fleet_text.is_empty());
            assert!(row.adopt_visible);
            // The missing entry: the quiet arm.
            assert!(quiet(&rows.row_data(5).expect("row 5")));
        },
    );
}

/// US-4/S1 (ruling 2026-12-19, Decision 56, issue #2036): the
/// differing row's `local:` badge renders the LOCAL value in the SAME
/// human form the fleet caption uses — one producer's display rules,
/// never a UI-side re-format. Pinned structurally, never by wording:
/// the badge's four digit runs in the view's field order, and the raw
/// comma-joined token's absence (no digit-adjacent comma in the badge
/// — the fleet caption's separator shape), against a fleet value that
/// DIFFERS from the local one (the row exists because the values
/// differ; the pin is form-sharing, never value-equality).
#[test]
fn us4_s1_local_badge_shares_the_fleet_captions_human_form() {
    let (_fixture, state) = fixture::golden_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = roaming_harness(state, focus_timing_differs_snapshot());
            harness.press(ActionId::AppSettings);
            settle_auto_lists(&harness, no_rows);
            let model = harness
                .handle
                .window()
                .global::<taskboard_ui_slint::SettingsModel>();
            let row = model
                .get_roaming_rows()
                .row_data(12)
                .expect("the 15-entry model holds");
            assert_eq!(
                row.badge_tone,
                taskboard_ui_slint::Tone::Warning,
                "the differing focus_timing row carries the warning badge"
            );
            // The digit-run walk and the comma-adjacency probe: the
            // structural shape facts (the Decision 42 pin's style).
            let digit_runs = |text: &str| -> Vec<u64> {
                text.split(|ch: char| !ch.is_ascii_digit())
                    .filter_map(|run| run.parse::<u64>().ok())
                    .collect()
            };
            let comma_joined = |text: &str| -> bool {
                text.chars()
                    .zip(text.chars().skip(1))
                    .any(|(ch, next)| ch.is_ascii_digit() && next == ',')
            };
            assert_eq!(
                digit_runs(&row.badge_text),
                [25, 5, 15, 4],
                "the badge carries the local durations in the view's field order"
            );
            assert!(
                !comma_joined(&row.badge_text),
                "the badge renders the fleet form's separator shape — \
                 no raw comma-joined token (Decision 56)"
            );
            assert_eq!(
                digit_runs(&row.fleet_text),
                [30, 5, 15, 4],
                "the fleet caption carries its own (differing) durations in field order"
            );
            assert!(
                !comma_joined(&row.fleet_text),
                "the fleet caption is the human form (the oracle anchor)"
            );
        },
    );
}

/// US-6/S2: the kiosk gate — a divergence-carrying snapshot renders
/// NO divergence affordance on the appliance: the banner flag false,
/// every row's badge and pick absent, the count 0, and the ring and
/// adopt seams route nothing — while the editors' echoes still render
/// (the gate pins the FURNITURE's absence, not the view's; Decision
/// 24). A structural pin, never a skip.
#[test]
fn us6_s2_kiosk_mounts_no_settings_affordance() {
    let (_fixture, state) = fixture::golden_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |driver| {
            let settings = UiSettings {
                kiosk: true,
                general: divergent_snapshot(),
                ..UiSettings::default()
            };
            let harness = Harness::mount_with_settings(SlintDriver::default(), state, settings);
            let mut harness = harness;
            harness.press(ActionId::AppSettings);
            settle_auto_lists(&harness, no_rows);
            driver.advance_time(0);
            let window = harness.handle.window();
            let model = || window.global::<taskboard_ui_slint::SettingsModel>();

            assert!(!model().get_roaming_banner_visible(), "no banner on kiosk");
            assert_eq!(model().get_roaming_banner_count(), 0);
            let rows = model().get_roaming_rows();
            assert_eq!(rows.row_count(), 15, "the model stays total");
            for i in 0..rows.row_count() {
                let row = rows.row_data(i).expect("the 15-entry model holds");
                assert!(
                    row.badge_text.is_empty() && !row.adopt_visible,
                    "row {i} folds quiet on the appliance"
                );
            }
            // The focus-timing summary line never mounts on the
            // appliance (ruling 2026-12-19, Decision 41): its y mirror
            // never fires, while the always-mounted editor rows'
            // mirrors prove the fact machinery still runs on kiosk.
            let facts = window.global::<taskboard_ui_slint::SettingsRoamingFacts>();
            assert_eq!(
                facts.get_y_focus_timing(),
                0.0,
                "no focus-timing summary line mounts on kiosk"
            );
            assert!(
                facts.get_y_focus_enabled() > 0.0,
                "the editor rows still mirror their content-space y"
            );
            // The editors still render and publish (Decision 24): the
            // row's echo is live.
            assert!(
                !model().get_day_start_echo().is_empty(),
                "the editors' echoes still render"
            );
            // The affordances' seams route nothing on the appliance.
            window.invoke_settings_roaming_differs_next_picked();
            assert_eq!(
                window
                    .global::<taskboard_ui_slint::SettingsRoamingFacts>()
                    .get_ring_target_key(),
                -1,
                "the ring never addresses a row on kiosk"
            );
            window.invoke_settings_roaming_adopt_picked(0);
            assert!(
                harness.drain_requests().is_empty(),
                "the adopt never stages on kiosk"
            );
        },
    );
}
