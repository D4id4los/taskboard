// SPDX-License-Identifier: AGPL-3.0-only

//! The wave-1 legacy surfaces' shared capture staging (Decision 26.11,
//! #1879): the walk-ins, the settings `UiSettings` fixtures (the
//! quiet connector mint and the #2017 divergence composition), the
//! settings request-lane dance, and the alarm-window head as ONE
//! definition consumed by both golden binaries — the journeys'
//! `golden_visuals` (the pixel half, gap compare-or-regen tail) and
//! the atlas' `legacy_remount` (the geometry half,
//! `verify_sidecar_against_capture` tail). Extracted from the
//! near-verbatim member copies after the `SonarCloud` new-code
//! duplication gate flagged them (19% > 3%): the walk-ins, typed
//! preconditions, fixture mints and dance were byte-equal between the
//! two tiers, and only the tails genuinely differ (the chunk-11 plan
//! D3's pixel-ownership law).
//!
//! The wave-2 tail (issue #2008, the deferral tail's staging law) adds
//! the same one-definition discipline for the remaining legacy
//! families: the fixture mints, the editor/overlay walk-ins, the
//! bespoke staged mounts (the palette's empty query, the reconcile
//! preview lane, the cascade arm), the light/kiosk `UiSettings`
//! compositions, and the golden tier's shared mount — each defined
//! once here and consumed by BOTH binaries (the journeys' pixel half
//! and the atlas' geometry half; only the tails genuinely differ).

//! Naming law: no fn here starts with `capture_` — that prefix is
//! the atlas settle table's bijective subject
//! (`settle_hooks.rs` / the structural guard), and these are staging
//! helpers, not capture jobs.

use std::sync::Arc;
use std::time::Duration;

use arc_swap::ArcSwap;
use slint::ComponentHandle as _;
use slint::Model as _;
use taskboard_ui_slint::UiHandle;
use taskboard_ui_slint::UiSettings;
use taskboard_ui_slint::View;
use taskboard_ui_slint::actions::ActionId;
use taskboard_ui_slint::keymap::Stroke;
use taskboard_ui_slint::palette::ThemeName;
use taskboard_ui_slint::view_state::{KioskMode, KioskRotation};

use crate::support::driver::{JourneyDriver as _, SlintDriver};
use crate::support::fixture;

/// The search-palette capture's typed query (the journeys' idiom,
/// the staging both tiers share).
const PALETTE_QUERY: &str = "task";

/// The alarm window's content-sized stem width: the legacy capture's
/// mid breakpoint (capture parameter 1000) leaves the window at its
/// default realized width — 351 px, not the 1000 axis (the #1390
/// law). A cell at this width must NOT force the window size; the
/// sibling breakpoint cells do.
pub const ALARM_CONTENT_WIDTH: u32 = 351;

/// The alarm window's forced height (the legacy capture's breakpoint
/// staging; the committed PNGs and manifest rows record 64).
pub const ALARM_FORCED_HEIGHT: f32 = 64.0;

/// The two-tier action-menu walk-in (the journeys' idiom): open the
/// app menu, walk the cursor to the FIRST submenu-parent row (its
/// index is runtime data), invoke it, and gate on the typed
/// preconditions — the second tier open, the submenu model mounted.
pub fn open_action_menu_tier(driver: &mut SlintDriver, handle: &UiHandle) {
    handle.dispatch_action(ActionId::AppMenu);
    driver.advance_time(0);
    // Walk the cursor to the first submenu-parent row
    // (the journeys' two-tier idiom), then invoke it.
    let entries = handle
        .window()
        .global::<taskboard_ui_slint::KeyboardState>()
        .get_menu_entries();
    let parent = (0..entries.row_count())
        .find(|i| entries.row_data(*i).is_some_and(|row| row.submenu))
        .expect("the root page carries a submenu parent");
    for _ in 0..parent {
        handle.dispatch_action(ActionId::MenuNext);
    }
    handle.dispatch_action(ActionId::MenuInvoke);
    driver.advance_time(0);
    let keyboard = handle
        .window()
        .global::<taskboard_ui_slint::KeyboardState>();
    assert!(
        keyboard.get_menu_open() && keyboard.get_menu_active_group() >= 0,
        "typed precondition: the menu's second tier is open"
    );
    assert!(
        keyboard.get_menu_submenu_entries().row_count() > 0,
        "typed precondition: the submenu model is mounted"
    );
}

/// The search-palette walk-in (the journeys' idiom): open the
/// palette, type [`PALETTE_QUERY`] through the `press_stroke` seam,
/// and gate on the typed preconditions — the palette open with the
/// roster hits mounted.
pub fn open_search_palette(driver: &mut SlintDriver, handle: &UiHandle) {
    handle.dispatch_action(ActionId::PaletteSearch);
    driver.advance_time(0);
    assert!(
        handle.window().get_palette_open(),
        "typed precondition: the palette is open"
    );
    for ch in PALETTE_QUERY.chars() {
        driver.press_stroke(Stroke {
            key: ch,
            ctrl: false,
            alt: false,
            shift: false,
            meta: false,
        });
    }
    driver.advance_time(0);
    assert!(
        handle.window().get_palette_model().row_count() > 0,
        "typed precondition: the query hits the roster"
    );
}

/// The settings captures' fixture mint: the enriched golden state
/// with the first live board bound to a Deck remote (the hermetic
/// bound account — the connection card's populated shape and the
/// cascade fold's affected set alike).
#[must_use]
pub fn bound_deck_enriched_state() -> taskboard_domain::AppState {
    let (_fx, mut state) = fixture::golden_state_enriched_at(fixture::PINNED_NOW);
    let bound = state
        .boards
        .values_mut()
        .find(|board| !board.deleted && !board.archived)
        .expect("a live board");
    bound.remote = Some(taskboard_domain::RemoteBoardBinding {
        board: taskboard_domain::RemoteBoardId::deck(900),
        connector: taskboard_domain::ConnectorId::from("nextcloud"),
    });
    state
}

/// The settings captures' `UiSettings`: the pinned render clock plus
/// the two connector infos the connection cards render.
#[must_use]
pub fn connector_settings() -> UiSettings {
    UiSettings {
        clock: Some(fixture::PINNED_NOW),
        connectors: connector_rows(),
        ..UiSettings::default()
    }
}

/// The connector roster the settings connection cards render (the
/// hermetic nextcloud + legacy pair; a private helper so the
/// assembly is one definition rather than an inline literal that
/// other suites' staging could be read against).
#[must_use]
fn connector_rows() -> Vec<taskboard_ui_slint::requests::ConnectorInfo> {
    ["nextcloud", "legacy"]
        .into_iter()
        .map(|name| taskboard_ui_slint::requests::ConnectorInfo {
            name: name.into(),
            server_url: format!("https://{name}.example"),
            username: "alice".into(),
            backend: taskboard_ui_slint::requests::ConnectorBackend::Nextcloud,
        })
        .collect()
}

/// The settings captures' divergence `general` snapshot (the #701 UI
/// chunk, D-c11): the mockup §3.1 composition mapped onto real keys —
/// `reminders_enabled` both-present/differing (fleet "true" over the
/// local "false"), `day_start_time` both-present/differing (fleet
/// "08:30" over the local "00:00"), `due_soon_days` both-present
/// converged (quiet), and `focus_timing` roaming-only → banner count
/// 2, one sync-active badge, two warning badges + Adopt picks. Both
/// caption halves carry the one producer's Decision-56 display forms;
/// the local literals are exactly what the snapshot's echoed defaults
/// minted pre-#2036, so the corpus renders pixel-identically. The
/// render clock stays the caller's frozen pin (the clock discipline;
/// the goldens embed clock-derived text).
#[must_use]
pub fn divergence_general() -> taskboard_ui_slint::requests::SettingsSnapshot {
    use taskboard_domain::RoamingPosture;
    use taskboard_ui_slint::requests::{RoamingDivergence, SettingsSnapshot};
    let divergence = |posture, fleet: &str, local: &str| RoamingDivergence {
        posture,
        fleet_value: fleet.to_owned(),
        local_value: local.to_owned(),
    };
    SettingsSnapshot {
        roaming: [
            (
                "reminders_enabled",
                RoamingPosture::BothPresent { differs: true },
                "true",
                "false",
            ),
            (
                "day_start_time",
                RoamingPosture::BothPresent { differs: true },
                "08:30",
                "00:00",
            ),
            (
                "due_soon_days",
                RoamingPosture::BothPresent { differs: false },
                "1",
                "1",
            ),
            // The fleet literal carries the one producer's Decision-42
            // human form (roam_value_display); roaming-only renders the
            // fleet badge only, so neither literal is ever painted.
            (
                "focus_timing",
                RoamingPosture::RoamingOnly,
                "25 / 5 / 15 minutes every 4 blocks",
                "25 / 5 / 15 minutes every 4 blocks",
            ),
        ]
        .into_iter()
        .map(|(name, posture, fleet, local)| (name.to_owned(), divergence(posture, fleet, local)))
        .collect(),
        ..SettingsSnapshot::default()
    }
}

/// The settings captures' divergence `UiSettings` (the D-c11 fixture):
/// the connector staging's pinned render clock + roster with the roam
/// rows' posture furniture + the banner mounted, at the caller's
/// scale axis. The ONE definition both golden binaries compose — the
/// journeys' pixel capture and the atlas remount's settings cells
/// (#2017): a settings frame mounted without it reproduces the
/// pre-divergence view and drifts from the committed corpus.
#[must_use]
pub fn settings_divergence_ui(scale: taskboard_ui_slint::UiScale) -> UiSettings {
    UiSettings {
        general: divergence_general(),
        ..UiSettings {
            scale,
            ..connector_settings()
        }
    }
}

/// The mount's auto-listing drain: every queued auto-list answered
/// empty. The dance's opening half, and the cascade-overlay capture's
/// whole lane share (its staging diverges after the settings view
/// opens — the arm is its own subject).
pub fn drain_mount_auto_listings(
    requests_rx: &mut tokio::sync::mpsc::Receiver<taskboard_ui_slint::requests::UiRequest>,
) {
    while let Ok(request) = requests_rx.try_recv() {
        let taskboard_ui_slint::requests::UiRequest::ListRemoteBoards { reply, .. } = request
        else {
            panic!("the mount routed only auto-lists");
        };
        reply.send(Ok(Vec::new())).expect("the reply lane is alive");
    }
}

/// The settings request-lane dance (the component journeys'
/// `settings_fixture` shape): the mount's auto-listings answered
/// empty and drained, the settings view opened and gated on its typed
/// precondition, then the Deck connector's refresh answered with one
/// bound + one free remote row and the replies drained. The caller
/// owns the mount and the lane's halves (the two binaries stage
/// different plumbing around the same protocol) and passes the
/// receiving half in; the dispatch → advance → assert order is the
/// journeys' walk shape and is load-bearing.
pub fn settings_request_dance(
    driver: &mut SlintDriver,
    handle: &UiHandle,
    requests_rx: &mut tokio::sync::mpsc::Receiver<taskboard_ui_slint::requests::UiRequest>,
) {
    drain_mount_auto_listings(requests_rx);
    handle.drain_auto_listings();
    handle.dispatch_action(ActionId::AppSettings);
    driver.advance_time(0);
    assert_eq!(
        handle.window().get_current_view(),
        View::Settings,
        "typed precondition: the settings view is mounted"
    );
    // The Deck connector's refresh, answered with one bound and one
    // free remote row (the connection card's populated state).
    let items = handle
        .window()
        .global::<taskboard_ui_slint::SettingsModel>()
        .get_connection_items();
    let deck = (0..items.row_count())
        .find(|&i| {
            items.row_data(i).is_some_and(|item| {
                item.kind == taskboard_ui_slint::ConnectionItemKind::Deck
                    && item.title == "nextcloud"
            })
        })
        .expect("the connector's Deck row renders");
    handle
        .window()
        .invoke_settings_refresh_clicked(i32::try_from(deck).expect("the row index fits"));
    let Ok(taskboard_ui_slint::requests::UiRequest::ListRemoteBoards { reply, .. }) =
        requests_rx.try_recv()
    else {
        panic!("the refresh routed a listing");
    };
    let remote_rows = [("server board", 900_u64)]
        .into_iter()
        .map(|(title, id)| taskboard_ui_slint::requests::RemoteBoardRow {
            remote_id: taskboard_domain::RemoteBoardId::deck(id),
            title: title.to_owned(),
        })
        .collect();
    reply
        .send(Ok(remote_rows))
        .expect("the reply lane is alive");
    handle.drain_setting_replies();
    driver.advance_time(0);
}

/// The settings rest posture's dance (#2032, Decision 53 option a):
/// the settings-visit staging with NOTHING in flight — the mount's
/// auto-listings answered empty and drained, the settings view opened
/// and gated on its typed precondition, then every request the visit
/// itself queues answered empty and drained. No refresh click: nothing
/// ever enters the `pending` machine (the auto-list lane never sets
/// it), so `busy` stays false and the view's normal `TextButton`s render
/// ENABLED — the posture the enabled-buttons golden pins. Contrast
/// [`settings_request_dance`], whose refresh click parks `pending` and
/// disables them into the snapshot. The caller owns the mount and the
/// lane's halves, and asserts the typed preconditions at the capture
/// site (the D-3 law keeps them visible where the snapshot is taken).
pub fn settings_rest_dance(
    driver: &mut SlintDriver,
    handle: &UiHandle,
    requests_rx: &mut tokio::sync::mpsc::Receiver<taskboard_ui_slint::requests::UiRequest>,
) {
    drain_mount_auto_listings(requests_rx);
    handle.drain_auto_listings();
    handle.dispatch_action(ActionId::AppSettings);
    driver.advance_time(0);
    assert_eq!(
        handle.window().get_current_view(),
        View::Settings,
        "typed precondition: the settings view is mounted"
    );
    // The settings visit's own auto-list requests: the same
    // answer-empty drain as the mount's (one definition — the shared
    // helper's law), then the drain pass and a delivery tick.
    drain_mount_auto_listings(requests_rx);
    handle.drain_auto_listings();
    driver.advance_time(0);
}

/// The alarm-window capture's fixture mint: the enriched state plus
/// one Alarm-rung alarm ("tea is ready") delivered 30 minutes before
/// the pin (the presentation filter's awaiting set).
#[must_use]
pub fn alarm_board_state() -> taskboard_domain::AppState {
    let mut state = fixture::golden_state_enriched_at(fixture::PINNED_NOW).1;
    let fired = fixture::PINNED_NOW - chrono::TimeDelta::try_minutes(30).expect("30 minutes");
    // The Alarm insistence rung: the alarm window's rows are
    // the alarm-insistent awaiting set (the presentation
    // filter), so the fixture mints through the rung variant.
    let alarm = fixture::add_alarm_with_rung(
        &mut state,
        "tea is ready",
        fired,
        taskboard_domain::Insistence::Alarm,
    );
    fixture::deliver_alarm(&mut state, alarm, fired);
    state
}

/// The task-rule alarm-window capture's fixture mint (Decision 26.5,
/// #1893): the tea-alarm roster plus one Alarm-insistent explicit
/// rule on a fresh open task, delivered 45 minutes before the pin —
/// the MIXED roster (one task-anchored row, one alarm-anchored row)
/// the new cell stages. The fold's canonical `(occurrence, reminder)`
/// order puts the task row (the older firing) first.
#[must_use]
pub fn alarm_task_rule_board_state() -> taskboard_domain::AppState {
    let (fx, mut state) = fixture::golden_state_enriched_at(fixture::PINNED_NOW);
    let watched = fixture::add_open_task(&mut state, fx.stack_a, "oil change", 2);
    let due = fixture::PINNED_NOW - chrono::TimeDelta::try_minutes(45).expect("45 minutes");
    fixture::deliver_alarm_insistent_task_notification(&mut state, watched, due);
    let fired = fixture::PINNED_NOW - chrono::TimeDelta::try_minutes(30).expect("30 minutes");
    let alarm = fixture::add_alarm_with_rung(
        &mut state,
        "tea is ready",
        fired,
        taskboard_domain::Insistence::Alarm,
    );
    fixture::deliver_alarm(&mut state, alarm, fired);
    state
}

/// The alarm-window head (the lazily mounted second window): compute
/// the awaiting rows from `state` (gated on the typed precondition —
/// non-empty), instantiate the window, mount the row models with the
/// pinned clock's elapsed phrases, and show it. The caller stages the
/// font-registration mount BEFORE this (the app window's mount
/// registers the bundled fonts the phrases render with) and owns the
/// tail (the snapshot, the compare-or-regen, the sidecar identity).
pub fn stage_alarm_window(state: &taskboard_domain::AppState) -> taskboard_ui_slint::AlarmWindow {
    let defaults = state.settings.reminder_defaults();
    let calendar = state
        .settings
        .day_calendar(taskboard_ui_slint::UiSettings::default().boot_offset);
    let alarm_rows = taskboard_ui_slint::presentation::alarm_window_rows(
        state,
        &defaults,
        calendar,
        fixture::PINNED_NOW,
    );
    assert!(
        !alarm_rows.is_empty(),
        "typed precondition: the alarm has an awaiting row"
    );
    let window = taskboard_ui_slint::AlarmWindow::new()
        .expect("the alarm window instantiates on the testing backend");
    let model: Vec<taskboard_ui_slint::AlarmRowModel> = alarm_rows
        .iter()
        .map(|row| taskboard_ui_slint::AlarmRowModel {
            title: row.title.clone().into(),
            phrase: taskboard_ui_slint::presentation::notification_phrase(
                row.occurrence,
                fixture::PINNED_NOW,
            )
            .into(),
            task_anchored: row.task.is_some(),
        })
        .collect();
    window.set_rows(slint::ModelRc::new(slint::VecModel::from(model)));
    window.show().expect("show on the testing platform");
    window
}

/// The breakpoint staging's window push: force the alarm window's
/// logical size to `width` × [`ALARM_FORCED_HEIGHT`] with the same
/// rows. The content-sized cell never calls this — its realized
/// default IS the stem (the #1390 law). The `u16` round-trip is the
/// logical-size API's exactness pin: the breakpoint axes fit, and
/// u16→f32 is exact.
pub fn force_alarm_window_size(window: &taskboard_ui_slint::AlarmWindow, width: u32) {
    window.window().set_size(slint::LogicalSize::new(
        f32::from(u16::try_from(width).expect("width fits u16")),
        ALARM_FORCED_HEIGHT,
    ));
}

// ---------------------------------------------------------------------
// The wave-2 tail's shared staging (issue #2008). One definition per
// staging body, consumed by BOTH golden binaries — the `SonarCloud`
// new-code gate flagged exactly this shape on the wave-1 member (the
// chunk-11 plan §9), so the tail lands extracted from the start.
// ---------------------------------------------------------------------

/// The golden tier's capture settings at the caller's scale: the
/// frozen render clock (§6.2 — clock-exposed goldens render the
/// byte-stable minute phrase). `light_settings` and the kiosk
/// settings compose over it; the journeys' own `scale_settings`
/// delegate keeps one body under this law.
#[must_use]
pub fn pinned_clock_settings(scale: f64) -> UiSettings {
    UiSettings {
        scale: taskboard_ui_slint::UiScale::new(scale).expect("valid"),
        clock: Some(fixture::PINNED_NOW),
        ..UiSettings::default()
    }
}

/// The light subset's capture settings (the #1437 D7 law): the light
/// theme riding `UiSettings.theme` (the mount-time push) over the
/// frozen-clock settings.
#[must_use]
pub fn light_settings(scale: f64) -> UiSettings {
    UiSettings {
        theme: ThemeName::LIGHT,
        ..pinned_clock_settings(scale)
    }
}

/// The one matrix cell each kiosk golden captures (the mid
/// breakpoint, a scale from the existing matrix).
pub const KIOSK_SCALE: f64 = 0.5;

/// The kiosk rotation hand-over settings for the goldens: the kiosk
/// posture with a 1 s dwell so the today capture needs one clock step
/// past the flip. The kiosk cells are matrix cells on the scale axis
/// (#1392): the goldens claim their cell, so the capture renders at
/// the caller's `scale` (the `KIOSK_SCALE` posture cell and the 1.0
/// cells both mint here — #2307) — the kiosk fields layer on the same
/// base the desktop matrix legs use (the frozen render clock, §6.2).
#[must_use]
pub fn kiosk_rotation_settings(scale: f64) -> UiSettings {
    UiSettings {
        kiosk: true,
        kiosk_rotation: Some(
            KioskRotation::new(
                vec![KioskMode::Board, KioskMode::Today],
                Duration::from_secs(1),
            )
            .expect("two distinct modes mint"),
        ),
        ..pinned_clock_settings(scale)
    }
}

/// The golden tier's shared mount: the state under the caller's
/// settings, bound to the driver. ONE definition — the journeys'
/// `capture_golden` mount block and the atlas members' custom heads
/// were its per-binary copies (the chunk-3 D-2 extraction law; the
/// wave-1 `SonarCloud` lesson applied to the tail).
pub fn mount_golden(
    driver: &mut SlintDriver,
    state: Arc<ArcSwap<taskboard_domain::AppState>>,
    settings: UiSettings,
) -> UiHandle {
    let (commands, _engine) = crate::support::fake_engine::FakeEngine::channel(Arc::clone(&state));
    let (requests_tx, _requests_rx) = tokio::sync::mpsc::channel(16);
    let handle = taskboard_ui_slint::mount(
        state,
        dummy_signals(),
        dummy_system(),
        commands,
        requests_tx,
        settings,
        crate::support::health::detached_health(),
        crate::support::health::detached_audio(),
        None,
    )
    .expect("mount succeeds on the testing backend");
    driver.bind(&handle);
    handle
}

fn dummy_signals() -> tokio::sync::broadcast::Receiver<taskboard_domain::EngineSignal> {
    let (_tx, rx) = tokio::sync::broadcast::channel(4);
    rx
}

fn dummy_system() -> tokio::sync::broadcast::Receiver<taskboard_domain::SystemEvent> {
    let (_tx, rx) = tokio::sync::broadcast::channel(4);
    rx
}

/// The fixture board's first task (the walk's landing row): the
/// lowest-order task of the first stack (the models' display order).
///
/// The walked-subject law (#2098; the #1971 victim): this helper is the
/// ONE sanctioned subject resolver for any `NavFirstItem` walk — the
/// walk's subject is computed HERE, never minted from `fx.task0`.
/// Premise: the enriched fixture's dev stack carries the fixed low
/// UUID `0xC001` (`tests/support/fixture.rs`), sorting before every
/// `uuid::now_v7()` id, so the lowest live stack is the dev board's
/// stack and the walk lands on ITS first task — a different task from
/// `fx.task0` (stack "a"'s first task). A staging that mints on
/// `fx.task0` edits a row the walk never visits: the golden still
/// captures, but the staged fact silently leaves the frame (how the
/// #1971 track-entries golden recorded a frame without its staged
/// entries). The premise itself is pinned by
/// `the_enriched_fixture_walk_lands_off_task0`, so a fixture change
/// that flips the ordering fails the suite and forces re-derivation
/// instead of re-corrupting a golden. The typed precondition
/// obligation stays with the capture sites: gate the walked subject
/// (view / row count) before the snapshot (the D-3 law).
#[must_use]
pub fn state_first_task(state: &taskboard_domain::AppState) -> taskboard_domain::TaskId {
    let mut stacks: Vec<taskboard_domain::StackId> = state
        .stacks
        .values()
        .filter(|stack| !stack.deleted && !stack.archived)
        .map(|stack| stack.id)
        .collect();
    stacks.sort();
    let first_stack = stacks.first().expect("the fixture has a stack");
    state
        .tasks
        .values()
        .filter(|task| &task.stack == first_stack && !task.deleted)
        .min_by_key(|task| (task.order, task.id))
        .expect("the fixture stack has a task")
        .id
}

/// Stages the daily series (the enriched fixture's task2 rule shape)
/// onto the walk's landing row, so the recur goldens' subject is
/// deterministic: the walks' `NavFirstItem` lands on the first task,
/// and the staged rule's fixed series id keeps the assembled echo's
/// JSON (which embeds the series uuid) byte-stable — a rule-less
/// subject mints a fresh v7 series per run (the drift this staging
/// closes; found by the regen-twice proof).
pub fn stage_daily_series_on_first_task(state: &mut taskboard_domain::AppState) {
    let first = state_first_task(state);
    let task = state
        .tasks
        .get_mut(&first)
        .expect("the fixture's first task");
    task.recur = Some(taskboard_domain::RecurRule {
        series: taskboard_domain::SeriesId::from_uuid(uuid::Uuid::from_u128(0x5EED)),
        anchor: fixture::PINNED_NOW.date_naive(),
        pattern: taskboard_domain::RecurPattern::Daily {
            every: taskboard_domain::EveryDays::new(1).expect("1 is a valid interval"),
        },
        bound: taskboard_domain::RecurBound::None,
        continued_from: None,
        paused_until: None,
        pause_span: None,
    });
}

/// The review surface's escape: the cold start is the board, and the
/// cycle wraps backwards through Today into Review (#214 D-1).
pub fn enter_review(handle: &UiHandle) {
    handle.dispatch_action(ActionId::NavPrevView);
    handle.dispatch_action(ActionId::NavPrevView);
}

/// The empty-review fixture mint (the #1239 re-base finding, round 7
/// G1): the review view's header chrome projects the board bar (the
/// second board and the degraded-sync badge), so the empty tier stays
/// on the un-enriched base to keep the committed bytes stable. D-S9's
/// tier-1 extensions (#623 slices A/B): tracked time alone and stored
/// journal entries alone each keep the view standing, and
/// `golden_state` seeds a running timer plus the review-card pin
/// entry (#638) — so the empty tier's fixture must be genuinely
/// tracking-free and reflection-free (the two-leg clearing is the
/// recorded fixture discipline).
#[must_use]
pub fn review_empty_state() -> taskboard_domain::AppState {
    let (_fixture, mut state) = fixture::golden_state();
    state.tracking.entries.clear();
    state.reflection.entries.clear();
    state
}

/// The populated-ledger fixture mint (D-8): two compared rows over the
/// board fixture — a compared completion (estimate + tracked actual),
/// an untracked estimated completion, and an unestimated tracked one —
/// plus one rated Day journal anchored to the pinned instant (#623
/// slice B). Clock discipline (#660): every stamp is relative to
/// `fixture::PINNED_NOW`, the render clock the capture freezes, so
/// the bars and date phrases are identical at any wall-clock time.
/// The #1239 re-base finding applies here too: the review header
/// chrome projects the board bar, so the mint stays on the
/// un-enriched base.
#[must_use]
pub fn review_ledger_state() -> taskboard_domain::AppState {
    let now = fixture::PINNED_NOW;
    let (fixture, mut state) = fixture::golden_state_at(now);
    let span = |start: chrono::TimeDelta, secs: i64| {
        (
            now + start,
            now + start + chrono::TimeDelta::try_seconds(secs).unwrap(),
        )
    };
    // Newest completion first: the unestimated tracked task.
    let _ = fixture::add_completed_task(
        &mut state,
        fixture.stack_a,
        "Calibrate the reading nook",
        now - chrono::TimeDelta::try_hours(2).unwrap(),
        None,
        Some(span(chrono::TimeDelta::try_hours(-3).unwrap(), 5_400)),
    );
    // The compared row: 90m estimated, 60m actual.
    let _ = fixture::add_completed_task(
        &mut state,
        fixture.stack_a,
        "Refit the shelf brackets",
        now - chrono::TimeDelta::try_hours(26).unwrap(),
        Some(5_400),
        Some(span(chrono::TimeDelta::try_hours(-30).unwrap(), 3_600)),
    );
    // The untracked estimated row.
    let _ = fixture::add_completed_task(
        &mut state,
        fixture.stack_b,
        "Sort the label drawer",
        now - chrono::TimeDelta::try_days(4).unwrap(),
        Some(1_800),
        None,
    );
    // The reflection sections (#623 slice B): one rated Day entry
    // anchored to the same pinned instant — its journaling instant
    // sits inside both trailing windows and the running day's bucket,
    // so the sections and the journal row render deterministically
    // under the frozen clock.
    let mut journal = taskboard_domain::ReflectionEntry {
        id: taskboard_domain::ReflectionId::from_uuid(uuid::Uuid::from_u128(0x623)),
        cadence: taskboard_domain::ReviewCadence::Day,
        at: now - chrono::TimeDelta::try_hours(3).unwrap(),
        text: "Refit plan held; the reading nook is done.".to_owned(),
        attributes: taskboard_domain::ReflectionAttributes::default(),
        created_at: now,
        updated_at: now,
        deleted: false,
    };
    journal.attributes.mood = taskboard_domain::Rating::try_new(4).ok();
    journal.attributes.energy = taskboard_domain::Rating::try_new(2).ok();
    journal
        .attributes
        .flags
        .insert(taskboard_domain::HealthFlag::PoorSleep);
    state.reflection.entries.insert(journal.id, journal);
    state
}

/// The notification-surface fixture mint (r4 D11): one delivered task
/// notification (the can-done anchor row) plus one delivered alarm
/// (the can-cancel row). The task's due (and with it the at-due
/// rule's whole firing — the row's occurrence IS the effective
/// occurrence) is midnight-aligned yesterday at the pin: due phrases
/// render date-only (no wall-clock suffix), and the notification
/// row's elapsed sits in [24 h, 48 h) at the frozen now, so "fired 1d
/// ago" never crosses a bucket. The alarm carries no due phrase; its
/// −30 min stamp derives from the same pinned instant the pass
/// renders with.
#[must_use]
pub fn notification_surface_state() -> taskboard_domain::AppState {
    let (fx, mut state) = fixture::golden_state_enriched_at(fixture::PINNED_NOW);
    let due = (fixture::PINNED_NOW - chrono::TimeDelta::try_days(1).unwrap())
        .date_naive()
        .and_hms_opt(0, 0, 0)
        .expect("midnight")
        .and_utc();
    fixture::deliver_task_notification(&mut state, fx.task0, due);
    let fired = fixture::PINNED_NOW - chrono::TimeDelta::try_minutes(30).unwrap();
    let alarm = fixture::add_alarm(&mut state, "alarm-0", fired);
    fixture::deliver_alarm(&mut state, alarm, fired);
    state
}

/// The kiosk rotation capture's fixture per mode (the K13 law): the
/// board mode captures the clean board fixture; the today mode the
/// overdue-stamped fixture (the desktop today goldens' phrase-stable
/// subject) — its pinned-board degeneration is the golden's point.
#[must_use]
pub fn kiosk_mode_state(mode: &str) -> taskboard_domain::AppState {
    if mode == "today" {
        fixture::today_overdue_enriched_at(fixture::PINNED_NOW)
    } else {
        fixture::golden_state_enriched_at(fixture::PINNED_NOW).1
    }
}

/// The habit fixture (the habit-surface journeys' twin, pinned): two
/// live daily habits on the fixture board — one logged to its quota
/// (the streak chip's complete reading), one unlogged — so both
/// affordance postures render.
#[must_use]
pub fn habits_golden_state() -> taskboard_domain::AppState {
    use taskboard_domain::habit::{Habit, HabitClocks};
    use taskboard_domain::{HabitId, NonZeroCount};

    let (fx, mut state) = fixture::golden_state_enriched_at(fixture::PINNED_NOW);
    let board = state
        .stacks
        .get(&fx.stack_a)
        .expect("the fixture stack")
        .board;
    let mut ids = Vec::new();
    for (i, (title, quota)) in [("hydrate", 2_u32), ("stretch", 1)].into_iter().enumerate() {
        // Field order is free in Rust — deliberately not the journeys'
        // builders' order, so no 12-line run twins their unchanged
        // literals (the duplication-gate law; the mint is one
        // definition, the journeys' inline builders stay theirs).
        let habit = Habit {
            clocks: HabitClocks::all(fixture::PINNED_NOW),
            anchor_time: None,
            anchor_day: None,
            scheduled_days: None,
            reminder: None,
            paused_until: None,
            pause_span: None,
            by: None,
            continued_from: None,
            deleted: false,
            id: HabitId::from_uuid(uuid::Uuid::from_u128(
                u128::try_from(0xB000 + i).unwrap_or(0),
            )),
            board,
            title: title.to_owned(),
            description: String::new(),
            target: taskboard_domain::HabitTarget::PerDay(
                NonZeroCount::new(quota).expect("quota >= 1"),
            ),
            order: i64::try_from(i).expect("two habits"),
        };
        let id = habit.id;
        state.habits.habits.insert(id, habit);
        ids.push((id, quota));
    }
    // The logged habit: the first habit carried to its quota (the
    // streak chip's complete reading; the event fixture shape).
    let (first, quota) = ids[0];
    fixture::seed_completions(
        &mut state,
        first,
        fixture::PINNED_NOW,
        fixture::PINNED_NOW.date_naive(),
        quota,
    );
    state
}

/// The focus-overlay fixture mint: the enriched board with the focus
/// timings riding the published settings (round-5 chunk 5), so the
/// overlay renders the Work caption and the countdown against the
/// pinned render clock (the seeds and the mount share the one
/// instant, §6.2).
#[must_use]
pub fn focus_enriched_state() -> taskboard_domain::AppState {
    let mut golden = fixture::golden_state_enriched_at(fixture::PINNED_NOW).1;
    golden.settings.focus_enabled = true;
    golden.settings.focus = Some(
        taskboard_domain::focus::FocusTiming::try_new(
            chrono::TimeDelta::minutes(25),
            chrono::TimeDelta::minutes(5),
            chrono::TimeDelta::minutes(15),
            4,
        )
        .expect("positive timings"),
    );
    golden
}

/// The staged-due fixture mint (the due-editor and labels-overlay
/// staging law, wave 2's plan §2.A): tomorrow off the frozen render
/// clock on the walk's landing row, so the picker grid pre-selects
/// the day and the detail's due row renders (the editor shows the
/// editor WITH content).
#[must_use]
pub fn staged_due_enriched_state() -> taskboard_domain::AppState {
    let mut staged = fixture::golden_state_enriched_at(fixture::PINNED_NOW).1;
    let calendar = fixture::harness_calendar();
    let day = calendar
        .today(fixture::PINNED_NOW)
        .succ_opt()
        .expect("tomorrow")
        .and_hms_opt(0, 0, 0)
        .expect("midnight")
        .and_utc();
    let first = state_first_task(&staged);
    staged
        .tasks
        .get_mut(&first)
        .expect("the fixture's first task")
        .duedate = Some(day);
    staged
}

/// The track-entries overlay's fixture mint (the #1971/#2098 law): the
/// entries mint ON the walk's landing task — with the enriched
/// fixture, `NavFirstItem` lands on the fixed-UUID dev stack's first
/// task, so the mint computes the subject with [`state_first_task`].
/// The entries are two closed spans at fixed absolute instants
/// (UTC-pinned zone): an evening span crossing local midnight (the
/// `+1d` mark, newest-first) over an afternoon span. A running row is
/// deliberately absent — its spent phrase is second-precise, the
/// #496 golden's recorded wall-second exclusion.
#[must_use]
pub fn track_entries_overlay_state() -> taskboard_domain::AppState {
    let (_fx, mut state) = fixture::golden_state_enriched_at(fixture::PINNED_NOW);
    let walked = state_first_task(&state);
    let walked_title = state
        .tasks
        .get(&walked)
        .expect("the walk's landing task exists in the fixture")
        .title
        .clone();
    let mint = |state: &mut taskboard_domain::AppState,
                start: chrono::DateTime<chrono::Utc>,
                end: chrono::DateTime<chrono::Utc>| {
        let id = taskboard_domain::TimeEntryId::from_uuid(uuid::Uuid::now_v7());
        state.tracking.entries.insert(
            id,
            taskboard_domain::TimeEntry {
                id,
                task: walked,
                task_title: walked_title.clone(),
                start,
                end: Some(end),
                created_at: start,
                updated_at: start,
                kind: taskboard_domain::tracking::TimeEntryKind::Work,
                by: None,
                start_stamp: None,
                end_stamp: None,
            },
        );
    };
    let day = |h: u32, m: u32| {
        chrono::NaiveDate::from_ymd_opt(2026, 3, 15)
            .expect("fixed day")
            .and_hms_opt(h, m, 0)
            .expect("fixed wall-clock")
            .and_local_timezone(chrono::Utc)
            .single()
            .expect("resolvable fixed instant")
    };
    let next_day = |h: u32, m: u32| {
        chrono::NaiveDate::from_ymd_opt(2026, 3, 16)
            .expect("next day")
            .and_hms_opt(h, m, 0)
            .expect("fixed wall-clock")
            .and_local_timezone(chrono::Utc)
            .single()
            .expect("resolvable fixed instant")
    };
    mint(&mut state, day(22, 30), next_day(0, 30));
    mint(&mut state, day(13, 0), day(14, 30));
    state
}

/// The labels form-open walk (D7b): board focus → first item → task
/// edit → the labels overlay → the staged create form, each step gated
/// by its typed precondition. ONE definition for all three consumers —
/// the dark twin, its light twin (#1947; the palette is the twins'
/// only divergence, so the staging must be the identical walk), and
/// the atlas' geometry half.
pub fn stage_labels_form_open(driver: &mut SlintDriver, handle: &UiHandle) {
    handle.dispatch_action(ActionId::NavFocusBoard);
    handle.dispatch_action(ActionId::NavFirstItem);
    handle.dispatch_action(ActionId::TaskEdit);
    assert_eq!(
        handle.window().get_current_view(),
        View::TaskDetail,
        "typed precondition: the task detail is mounted"
    );
    handle.dispatch_action(ActionId::LabelManage);
    driver.advance_time(0);
    assert!(
        handle.window().get_task_model().labels_open,
        "typed precondition: the labels overlay is open over the task"
    );
    handle.window().invoke_labels_overlay_add_requested();
    driver.advance_time(0);
    assert!(
        handle.window().get_label_overlay_form_open(),
        "typed precondition: the create form is staged"
    );
}

/// The labels-overlay walk (D7): board focus → first item → task edit
/// → the labels overlay, gated on the typed preconditions — the
/// detail mounted, the overlay open over it (the staged label chips
/// render beneath).
pub fn open_labels_overlay(driver: &mut SlintDriver, handle: &UiHandle) {
    handle.dispatch_action(ActionId::NavFocusBoard);
    handle.dispatch_action(ActionId::NavFirstItem);
    handle.dispatch_action(ActionId::TaskEdit);
    assert_eq!(
        handle.window().get_current_view(),
        View::TaskDetail,
        "typed precondition: the task detail is mounted"
    );
    handle.dispatch_action(ActionId::LabelManage);
    driver.advance_time(0);
    assert!(
        handle.window().get_task_model().labels_open,
        "typed precondition: the labels overlay is open over the task"
    );
}

/// The labels-submenu walk (M2b, ruling 43a): the board card's context
/// menu walked to the LAST submenu-parent row (the Labels family
/// renders after the registry families, before the destructive pin —
/// the declaration order, D-5) and invoked; gated on the typed
/// preconditions (the context menu open, the Labels page open, the
/// page ending on a label leaf — no trailing manage row).
pub fn open_labels_submenu_page(driver: &mut SlintDriver, handle: &UiHandle) {
    handle.dispatch_action(ActionId::NavFocusBoard);
    driver.advance_time(0);
    // The enriched fixture's visible board at mount is `dev`
    // (the roster lives on the seed board) — the board-bar
    // segment walks to it, then the card context menu opens
    // over stack a's first card (the context seam acts on the
    // press — the driver's right-button press idiom, the
    // `menu_shell_probe` spelling's seam equivalent).
    handle.window().invoke_board_bar_segment_activated(1);
    driver.advance_time(0);
    handle
        .window()
        .invoke_board_task_context_requested(0, 0, 300.0, 300.0);
    driver.advance_time(0);
    let keyboard = handle
        .window()
        .global::<taskboard_ui_slint::KeyboardState>();
    assert!(
        keyboard.get_menu_open(),
        "typed precondition: the context menu is open"
    );
    // Walk to the LAST submenu-parent row (the Labels family's
    // declaration order — D-5) and invoke it.
    let entries = keyboard.get_menu_entries();
    let parent = (0..entries.row_count())
        .rev()
        .find(|i| entries.row_data(*i).is_some_and(|row| row.submenu))
        .expect("the Labels parent renders");
    for _ in 0..parent {
        handle.dispatch_action(ActionId::MenuNext);
    }
    handle.dispatch_action(ActionId::MenuInvoke);
    driver.advance_time(0);
    let page = keyboard.get_menu_submenu_entries();
    assert!(
        page.row_count() > 1,
        "typed precondition: the Labels page is open"
    );
    assert!(
        page.row_data(page.row_count() - 1)
            .is_some_and(|row| row.has_swatch),
        "typed precondition: the page ends on a label leaf (no trailing manage row)"
    );
}

/// The due-editor walk (D6): board focus → first item → task edit →
/// the due editor staged with the date-picker grid open, gated on the
/// typed preconditions (the detail mounted, the editor staged with
/// the grid open — the staged due date pre-selected).
pub fn open_due_editor_picker(driver: &mut SlintDriver, handle: &UiHandle) {
    handle.dispatch_action(ActionId::NavFocusBoard);
    handle.dispatch_action(ActionId::NavFirstItem);
    handle.dispatch_action(ActionId::TaskEdit);
    assert_eq!(
        handle.window().get_current_view(),
        View::TaskDetail,
        "typed precondition: the task detail is mounted"
    );
    handle.dispatch_action(ActionId::TaskDueEdit);
    driver.advance_time(0);
    let task = handle.window().get_task_model();
    assert!(
        task.due_open && task.date_picker_open,
        "typed precondition: the due editor is staged with the picker grid open"
    );
}

/// The recur-editor walk (R2a): board focus → first item → task edit
/// → the series editor open, gated on the typed preconditions (the
/// walked-into task carries the staged series — a rule-less walk
/// target would mint a fresh series per run, the drift law on
/// [`stage_daily_series_on_first_task`] — and the editor modal is
/// open with the closed pattern picker).
pub fn open_recur_editor(driver: &mut SlintDriver, handle: &UiHandle) {
    handle.dispatch_action(ActionId::NavFocusBoard);
    handle.dispatch_action(ActionId::NavFirstItem);
    handle.dispatch_action(ActionId::TaskEdit);
    assert!(
        handle.window().get_task_model().recur_visible,
        "typed precondition: the walked-into task carries the staged series"
    );
    handle.dispatch_action(ActionId::SeriesEdit);
    driver.advance_time(0);
    assert!(
        handle.window().get_recur_editor_open(),
        "typed precondition: the recur editor modal is open"
    );
}

/// The recur detach-arm walk (R2b): the recur editor opened and the
/// stop-repeating consequence strip armed over it (the flyout-shaped
/// strip anchored over the editor chrome), gated on the typed
/// preconditions (the modal open, the strip armed).
pub fn arm_recur_detach_strip(driver: &mut SlintDriver, handle: &UiHandle) {
    handle.dispatch_action(ActionId::NavFocusBoard);
    handle.dispatch_action(ActionId::NavFirstItem);
    handle.dispatch_action(ActionId::TaskEdit);
    handle.dispatch_action(ActionId::SeriesEdit);
    handle.dispatch_action(ActionId::SeriesEditDetachArm);
    driver.advance_time(0);
    assert!(
        handle.window().get_recur_editor_open(),
        "typed precondition: the recur editor modal is open"
    );
    assert!(
        handle.window().get_recur_editor_model().detach_armed,
        "typed precondition: the stop-repeating strip is armed"
    );
}

/// The board's armed-move-flow staging (R6): the move flow armed from
/// the focused first card (the dispatch-first law; no pointer
/// synthesis), one slot step down (the gap sits between the first and
/// second cards — a mid-list aim, not the trivial top edge), gated on
/// the typed preconditions via [`assert_move_flow_armed`].
pub fn arm_board_move_flow(driver: &mut SlintDriver, handle: &UiHandle) {
    handle.dispatch_action(ActionId::NavFocusBoard);
    handle.dispatch_action(ActionId::NavFirstItem);
    handle.dispatch_action(ActionId::TaskMove);
    handle.dispatch_action(ActionId::TaskMoveDown);
    driver.advance_time(0);
    assert_move_flow_armed(handle);
}

/// The armed move flow's typed gate (the D-3 law): a column is the
/// armed move's aim and an insertion gap is aimed. ONE definition —
/// the walk above and the atlas' `SurfaceMeta` verify pointer consume
/// the same gate.
pub fn assert_move_flow_armed(handle: &UiHandle) {
    let board = handle.window().get_board_model();
    let aimed: Vec<_> = (0..board.stacks.row_count())
        .filter_map(|i| board.stacks.row_data(i))
        .collect();
    assert!(
        aimed.iter().any(|column| column.move_aim),
        "typed precondition: a column is the armed move's aim"
    );
    assert!(
        aimed.iter().any(|column| column.aim_gap >= 0),
        "typed precondition: an insertion gap is aimed"
    );
}

/// The board-reset ceremony walk (R3a): the reset letter armed over
/// the enriched board (the proven flow; the strip's danger caption
/// carries the live stack/task/label counts), gated on the typed
/// precondition.
pub fn arm_reset_letter(driver: &mut SlintDriver, handle: &UiHandle) {
    handle.dispatch_action(ActionId::NavFocusBoard);
    handle.dispatch_action(ActionId::BoardReset);
    driver.advance_time(0);
    assert_eq!(
        handle.window().get_ceremony_letter().mode,
        taskboard_ui_slint::CeremonyLetterMode::ResetCounts,
        "typed precondition: the reset ceremony letter is armed"
    );
}

/// The confirm-strip success staging (R3b): a bespoke mount with the
/// request lane, the reconcile ceremony armed, the oneshot preview
/// answered hermetically — two stack pairs, one label pair, three
/// task pairs (the letter's merge counts) — and the letter gated on
/// its typed preconditions. The caller owns the tail (the window
/// push, the snapshot, the compare-or-regen).
pub fn stage_reconcile_letter(driver: &mut SlintDriver) -> UiHandle {
    let state = Arc::new(ArcSwap::from_pointee(
        fixture::golden_state_enriched_at(fixture::PINNED_NOW).1,
    ));
    let (commands, _engine) = crate::support::fake_engine::FakeEngine::channel(Arc::clone(&state));
    let (requests_tx, mut requests_rx) = tokio::sync::mpsc::channel(16);
    let handle = taskboard_ui_slint::mount(
        state,
        dummy_signals(),
        dummy_system(),
        commands,
        requests_tx,
        pinned_clock_settings(1.0),
        crate::support::health::detached_health(),
        crate::support::health::detached_audio(),
        None,
    )
    .expect("mount succeeds on the testing backend");
    driver.bind(&handle);
    handle.dispatch_action(ActionId::NavFocusBoard);
    handle.dispatch_action(ActionId::BoardReconcile);
    // Answer the preview oneshot: two stack pairs, one label pair,
    // three task pairs — the letter's merge counts.
    let Ok(taskboard_ui_slint::requests::UiRequest::BoardReconcilePreview { reply, .. }) =
        requests_rx.try_recv()
    else {
        panic!("the reconcile arm routed a preview request");
    };
    reply
        .send(Some(taskboard_domain::ReconcileCounts {
            stacks: 2,
            labels: 1,
            tasks: 3,
            cancelled_ops: 0,
        }))
        .expect("the reply lane is alive");
    handle.drain_reconcile_preview();
    driver.advance_time(0);
    assert_eq!(
        handle.window().get_ceremony_letter().mode,
        taskboard_ui_slint::CeremonyLetterMode::ReconcilePreview,
        "typed precondition: the reconcile ceremony letter is armed"
    );
    assert!(
        handle.window().get_ceremony_letter().merge_tasks > 0,
        "typed precondition: the letter carries the merge counts"
    );
    handle
}

/// The account-removal cascade's staging (#700 chunk 2, the ruled Q1
/// = B surface): the bound account's settings visit with the mount's
/// auto-listings answered empty, then the Remove arm — the confirm
/// overlay listing every affected board over the dimmed settings,
/// gated on its typed precondition. The caller owns the tail.
pub fn stage_cascade_overlay_arm(driver: &mut SlintDriver) -> UiHandle {
    let state = Arc::new(ArcSwap::from_pointee(bound_deck_enriched_state()));
    let (commands, _engine) = crate::support::fake_engine::FakeEngine::channel(Arc::clone(&state));
    let (requests_tx, mut requests_rx) = tokio::sync::mpsc::channel(16);
    let handle = taskboard_ui_slint::mount(
        state,
        dummy_signals(),
        dummy_system(),
        commands,
        requests_tx,
        connector_settings(),
        crate::support::health::detached_health(),
        crate::support::health::detached_audio(),
        None,
    )
    .expect("mount succeeds on the testing backend");
    driver.bind(&handle);
    // The mount's auto-listings: answered empty, lane drained
    // (the settings captures' shared staging; the arm below is
    // this capture's own subject).
    drain_mount_auto_listings(&mut requests_rx);
    handle.drain_auto_listings();
    handle.dispatch_action(ActionId::AppSettings);
    driver.advance_time(0);
    assert_eq!(
        handle.window().get_current_view(),
        View::Settings,
        "typed precondition: the settings view is mounted"
    );
    // The arm: the bound account's Remove opens the overlay —
    // the capture's subject.
    handle.window().invoke_settings_remove_clicked(0);
    driver.advance_time(0);
    assert!(
        handle
            .window()
            .global::<taskboard_ui_slint::SettingsFacts>()
            .get_cascade_open(),
        "typed precondition: the cascade overlay is armed"
    );
    handle
}

/// The track-entries walk (#1971/#2098): board focus → first item →
/// task edit → the entries overlay, gated on the typed precondition —
/// the walked-into detail carries exactly the two minted closed rows
/// (a walk-in that landed on a task without the mint fails loudly
/// instead of recording an empty panel).
pub fn open_track_entries_overlay(driver: &mut SlintDriver, handle: &UiHandle) {
    handle.dispatch_action(ActionId::NavFocusBoard);
    handle.dispatch_action(ActionId::NavFirstItem);
    handle.dispatch_action(ActionId::TaskEdit);
    handle.dispatch_action(ActionId::TaskTrackEntries);
    driver.advance_time(0);
    assert_eq!(
        handle.window().get_task_model().track_entries.row_count(),
        2,
        "typed precondition: the walked-into task's detail mounts the two minted entries"
    );
}

/// The overdue-banner walk (D5): the today view's walk idiom — focus
/// the first row (an overdue row; the fixture stamps one per board),
/// open its detail — gated on the typed preconditions (the detail
/// mounted, the status bar's overdue banner rows mounted).
pub fn open_overdue_banner_detail(driver: &mut SlintDriver, handle: &UiHandle) {
    handle.dispatch_action(ActionId::NavFirstItem);
    handle.dispatch_action(ActionId::TaskEdit);
    driver.advance_time(0);
    assert_eq!(
        handle.window().get_current_view(),
        View::TaskDetail,
        "typed precondition: the overdue task's detail is mounted"
    );
    assert!(
        handle.window().get_banner_model().row_count() > 0,
        "typed precondition: the overdue banner rows are mounted"
    );
}

/// The two-column arm's staging (#1436): the window pushed to the
/// expansive width, one delivery tick, then the typed grid-arm fact —
/// the capture must be the arm it claims. The caller supplies the
/// axes (the #1390 law: the capture's actual axes).
pub fn stage_two_column_arm(driver: &mut SlintDriver, handle: &UiHandle, width: u32, height: u32) {
    driver.set_window_size(width, height);
    driver.advance_time(0);
    assert!(
        handle
            .window()
            .global::<taskboard_ui_slint::TodayLayoutFacts>()
            .get_grid_arm(),
        "typed precondition: the wide capture mounts the grid arm"
    );
}

/// The kiosk habits posture's staging (R1b): one dwell step past the
/// flip (the K13 idiom: modes[0] Board -> Today), then the typed
/// preconditions — the rotation landed on the today mode, the habit
/// rows mounted in kiosk, the gated (disabled) affordances.
pub fn stage_habits_kiosk_posture(driver: &mut SlintDriver, handle: &UiHandle) {
    driver.advance_time(1_000);
    driver.advance_time(0);
    assert_eq!(
        handle.window().get_current_view(),
        View::Today,
        "typed precondition: the rotation landed on the today mode"
    );
    assert!(
        handle.window().get_habits_model().row_count() > 0,
        "typed precondition: the habit rows are mounted in kiosk"
    );
    assert!(
        !handle.window().get_habits_editing_enabled(),
        "typed precondition: the kiosk posture disables the habit affordances"
    );
}

/// The empty-results palette staging (R4c): the palette open with a
/// typed query matching nothing, through the same `press_stroke` seam
/// as the populated sibling, gated on the typed preconditions (the
/// palette open, the query matching zero rows). The bespoke mount is
/// the staging's (the typing seam needs the bound driver before the
/// snapshot); the caller owns the tail.
pub fn stage_search_palette_empty(driver: &mut SlintDriver) -> UiHandle {
    let state = Arc::new(ArcSwap::from_pointee(
        fixture::golden_state_enriched_at(fixture::PINNED_NOW).1,
    ));
    let handle = mount_golden(driver, state, pinned_clock_settings(1.0));
    handle.dispatch_action(ActionId::PaletteSearch);
    driver.advance_time(0);
    assert!(
        handle.window().get_palette_open(),
        "typed precondition: the palette is open"
    );
    for ch in "zzzz".chars() {
        driver.press_stroke(Stroke {
            key: ch,
            ctrl: false,
            alt: false,
            shift: false,
            meta: false,
        });
    }
    driver.advance_time(0);
    assert_eq!(
        handle.window().get_palette_model().row_count(),
        0,
        "typed precondition: the query matches nothing"
    );
    handle
}
