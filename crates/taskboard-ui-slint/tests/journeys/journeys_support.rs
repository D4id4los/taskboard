// SPDX-License-Identifier: AGPL-3.0-only

//! Shared harness, settings, review-walk, and label helpers consumed across
//! the per-suite journey modules split out of the former `tests/journeys.rs`
//! monolith (#1566).

use std::time::Duration;

use crate::support;

use chrono::TimeZone as _;
use slint::ComponentHandle as _;
use slint::Model as _;
use support::driver::JourneyDriver;
use support::fixture;
use support::harness::Harness;
use taskboard_domain::{
    AppState, Board, BoardClocks, BoardId, Color, HabitId, Stack, StackClocks, StackId, Task,
    TaskId,
};
use taskboard_ui_slint::UiSettings;
use taskboard_ui_slint::View;
use taskboard_ui_slint::actions::ActionId;
use taskboard_ui_slint::keymap::stroke::{self, parse};
use taskboard_ui_slint::requests::ConnectorInfo;
use taskboard_ui_slint::view_state::{KioskMode, KioskRotation};

/// The test-local read seams over the shared harness.
pub(crate) fn keyboard(harness: &Harness) -> taskboard_ui_slint::KeyboardState<'_> {
    harness
        .handle
        .window()
        .global::<taskboard_ui_slint::KeyboardState>()
}

pub(crate) fn model_snapshot(harness: &Harness) -> Vec<String> {
    let entries = keyboard(harness).get_menu_entries();
    (0..entries.row_count())
        .map(|i| entries.row_data(i).expect("row").action.to_string())
        .collect()
}

pub(crate) fn tooltip_state(harness: &Harness) -> taskboard_ui_slint::TooltipState<'_> {
    harness
        .handle
        .window()
        .global::<taskboard_ui_slint::TooltipState>()
}

pub(crate) fn facts(harness: &Harness) -> taskboard_ui_slint::MenuPanelFacts<'_> {
    harness
        .handle
        .window()
        .global::<taskboard_ui_slint::MenuPanelFacts>()
}

/// The device-local wall-clock's UTC instant (r4 D28): the journeys'
/// tz-invariant expectation helper — the grammar speaks the local
/// zone, storage stays UTC instants; the journey computes the seam
/// conversion the way the app does. Fixed dates/times only — never a
/// DST edge.
#[allow(clippy::too_many_arguments)]
pub(crate) fn local_wall(
    y: i32,
    mo: u32,
    d: u32,
    h: u32,
    mi: u32,
) -> chrono::DateTime<chrono::Utc> {
    chrono::Local
        .with_ymd_and_hms(y, mo, d, h, mi, 0)
        .single()
        .expect("a resolvable local wall-clock")
        .with_timezone(&chrono::Utc)
}

/// The bare start / scheduled stamping mint over the harness's
/// injected day facts (00:00 start, UTC boot offset) — the opening
/// instant of the named local day window (`day_first_instant`, #1764).
pub(crate) fn window_start_utc(y: i32, mo: u32, d: u32) -> chrono::DateTime<chrono::Utc> {
    taskboard_domain::days::day_first_instant(
        chrono::NaiveDate::from_ymd_opt(y, mo, d).expect("fixture date"),
        chrono::NaiveTime::MIN,
        chrono::FixedOffset::east_opt(0).expect("zero"),
    )
}

/// The N-4 stamping law's mint over the harness's injected day facts
/// (00:00 start, UTC boot offset) — the instant the commit funnels
/// produce for a bare due date (US-1/D-3, task-detail-editor UX plan,
/// 2026-11-17; superseded by #893, 2026-11-18: the mint is the
/// **last covered instant**, `window_end − 1ms`, not the raw window
/// end — the stamp survives the `[now, end)` today membership). The
/// pins that predate the law assert this, not the old local midnight.
pub(crate) fn window_end_utc(y: i32, mo: u32, d: u32) -> chrono::DateTime<chrono::Utc> {
    taskboard_domain::days::last_covered_instant(taskboard_domain::days::day_window_end(
        chrono::NaiveDate::from_ymd_opt(y, mo, d).expect("fixture date"),
        chrono::NaiveTime::MIN,
        chrono::FixedOffset::east_opt(0).expect("zero"),
    ))
}

pub(crate) fn local_midnight(y: i32, mo: u32, d: u32) -> chrono::DateTime<chrono::Utc> {
    local_wall(y, mo, d, 0, 0)
}

/// Presses one action through `preset`'s own binding table (the
/// `Harness::press` pattern with a non-default keymap): resolves the
/// chain-visible binding the same way the generated menu does and
/// injects each stroke.
pub(crate) fn press_preset(
    harness: &mut Harness,
    preset: taskboard_ui_slint::keymap::Preset,
    action: ActionId,
) {
    let keymap = taskboard_ui_slint::keymap::Keymap::from_preset(preset);
    let chain = harness.chain();
    let hint = keymap
        .first_binding_display(action, &chain)
        .unwrap_or_else(|| panic!("{action:?} is bound in the visible chain {chain:?}"));
    for spelling in &hint {
        let stroke = stroke::parse(spelling)
            .unwrap_or_else(|error| panic!("{action:?}'s hint {spelling:?}: {error}"));
        let presses = harness.driver.press_stroke(stroke);
        harness.guard.press_n(presses);
    }
}

/// Click-focuses the element at `label`'s centre (a text input has no
/// AT default action; the pointer press is the field's focus seam —
/// the parse-miss journey's helper shape).
pub(crate) fn click_field_centre(harness: &mut Harness, label: &str) {
    let element = harness
        .driver
        .find_by_label(label)
        .unwrap_or_else(|| panic!("the field {label:?} is present"));
    let (x, y) = support::driver::centre(&element);
    harness.driver.click_at(x, y);
    // The focus-change notification (and so the D20 publish) rides
    // the clock's handler pass.
    harness.driver.advance_time(0);
}

/// The recorded point of a labelled element's clickable surface (the
/// accessible-button match when a container shares the label),
/// captured BEFORE a newer host mount can cover it — never
/// element-query under a mounted overlay (#1023) — and after the
/// settle pass (the fresh-mount layout delivery: a clock tick plus a
/// parked hover, the menu-shell probe's recorded idiom).
pub(crate) fn point_of(harness: &mut Harness, label: &str) -> (f32, f32) {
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

/// The raw right-button click at a labelled element's recorded point
/// (the right-route twin of the left-route helpers above): `point_of`
/// captures the point, the raw `right_click_at` delivers the real
/// right-button identity the widget's pointer arm reads (#2092), and
/// the settle pass delivers the menu mount.
pub(crate) fn right_click_by_label(harness: &mut Harness, label: &str) {
    let (x, y) = point_of(harness, label);
    harness.driver.right_click_at(x, y);
    harness.driver.advance_time(0);
}

/// The appended legs' view read (the earlier journeys' local helper
/// duplicated once for the chunk-10 block).
pub(crate) fn current_view(harness: &Harness) -> View {
    harness.handle.window().get_current_view()
}

/// The secret-free connector rows the tests hand over at mount.
pub(crate) fn connector_row(name: &str) -> ConnectorInfo {
    ConnectorInfo {
        name: name.to_owned(),
        server_url: "https://c.example".into(),
        username: "alice".into(),
        backend: taskboard_ui_slint::requests::ConnectorBackend::Nextcloud,
    }
}

/// Adds one board to the engine state (r4 D39: the selector projects
/// the STATE every pass — the tests seed boards here, the install
/// hand-over's boards half is subsumed).
pub(crate) fn state_board(
    state: &mut AppState,
    id: uuid::Uuid,
    title: &str,
    connector: Option<&str>,
) {
    use taskboard_domain::{
        Board, BoardClocks, BoardId, Color, ConnectorId, RemoteBoardBinding, RemoteBoardId,
    };
    state.boards.insert(
        BoardId::from_uuid(id),
        Board {
            id: BoardId::from_uuid(id),
            remote: connector.map(|c| RemoteBoardBinding {
                board: RemoteBoardId::deck(1),
                connector: ConnectorId::from(c),
            }),
            title: title.to_owned(),
            color: Color::new(""),
            archived: false,
            deleted: false,
            clocks: BoardClocks {
                title: BoardClocks::epoch(),
                color: BoardClocks::epoch(),
                archived: BoardClocks::epoch(),
                deleted: BoardClocks::epoch(),
            },
            authors: taskboard_domain::entities::BoardAuthors::default(),
            remote_seen: None,
        },
    );
}

/// The files-bound fixture (round-6 D-6.8 phase 2): the binding's
/// remote is the files id type — the lane tag is the payload (D-BF4),
/// the connector is the synthesized `files-sync` identity.
pub(crate) fn state_files_board(state: &mut AppState, id: uuid::Uuid, title: &str) {
    use taskboard_domain::{
        Board, BoardClocks, BoardId, Color, ConnectorId, RemoteBoardBinding, RemoteBoardId,
    };
    let id = BoardId::from_uuid(id);
    state.boards.insert(
        id,
        Board {
            id,
            remote: Some(RemoteBoardBinding {
                board: RemoteBoardId::files(uuid::Uuid::new_v4()),
                connector: ConnectorId::from("files-sync"),
            }),
            title: title.to_owned(),
            color: Color::new(""),
            archived: false,
            deleted: false,
            clocks: BoardClocks {
                title: BoardClocks::epoch(),
                color: BoardClocks::epoch(),
                archived: BoardClocks::epoch(),
                deleted: BoardClocks::epoch(),
            },
            authors: taskboard_domain::entities::BoardAuthors::default(),
            remote_seen: None,
        },
    );
}

/// The kiosk gate fixtures' habit (the lib `fixture_habit` twin — the
/// journeys build state directly).
pub(crate) fn state_habit(state: &mut AppState, board: taskboard_domain::BoardId) {
    let habit = taskboard_domain::habit::Habit {
        id: taskboard_domain::HabitId::from_uuid(uuid::Uuid::now_v7()),
        board,
        title: "water".into(),
        description: String::new(),
        target: taskboard_domain::HabitTarget::PerDay(
            taskboard_domain::NonZeroCount::new(2).unwrap(),
        ),
        order: 0,
        anchor_time: None,
        anchor_day: None,
        scheduled_days: None,
        reminder: None,
        clocks: taskboard_domain::habit::HabitClocks::all(chrono::Utc::now()),
        continued_from: None,
        deleted: false,
        by: None,

        paused_until: None,
        pause_span: None,
    };
    state.habits.habits.insert(habit.id, habit);
}

/// The pushed dropdown options (the journeys' model facts).
pub(crate) fn options(harness: &Harness) -> Vec<taskboard_ui_slint::DropdownRow> {
    let model = harness
        .handle
        .window()
        .global::<taskboard_ui_slint::SettingsModel>();
    let rows = model.get_board_options();
    (0..rows.row_count())
        .filter_map(|i| rows.row_data(i))
        .collect()
}

/// The settings model global, fresh per call (the global handle ties
/// to the window's borrow — module fns are lifetime-generic where
/// closures are not).
pub(crate) fn model(h: &Harness) -> taskboard_ui_slint::SettingsModel<'_> {
    h.handle
        .window()
        .global::<taskboard_ui_slint::SettingsModel>()
}

/// The board selector's facts global, fresh per call.
pub(crate) fn board_facts(h: &Harness) -> taskboard_ui_slint::SettingsBoardFacts<'_> {
    h.handle
        .window()
        .global::<taskboard_ui_slint::SettingsBoardFacts>()
}

/// The board bar's facts global, fresh per call (the lifetime pattern
/// above — the global handle ties to the window's borrow).
pub(crate) fn bar_facts(h: &Harness) -> taskboard_ui_slint::BoardBarFacts<'_> {
    h.handle
        .window()
        .global::<taskboard_ui_slint::BoardBarFacts>()
}

/// Dispatches one raw key event to the focused element (the widget
/// ladder's ladder — the action layer never sees these strokes).
pub(crate) fn raw_key(harness: &Harness, key: slint::platform::Key) {
    harness
        .handle
        .window()
        .window()
        .dispatch_event(slint::platform::WindowEvent::KeyPressed { text: key.into() });
}

/// The pushed connections items (the account cards' walk-ordered
/// projection — the journeys' model facts).
pub(crate) fn items(harness: &Harness) -> Vec<taskboard_ui_slint::ConnectionItem> {
    let rows = model(harness).get_connection_items();
    (0..rows.row_count())
        .filter_map(|i| rows.row_data(i))
        .collect()
}

/// The index of the first item of `kind` titled `title` (data identity:
/// titles are the fixture's keys, never presentation copy).
pub(crate) fn item_at(
    harness: &Harness,
    kind: taskboard_ui_slint::ConnectionItemKind,
    title: &str,
) -> i32 {
    let index = items(harness)
        .iter()
        .position(|item| item.kind == kind && item.title == title)
        .unwrap_or_else(|| panic!("a {kind:?} item titled {title} renders"));
    i32::try_from(index).expect("index fits")
}

/// The empty listing reply (the settle helper's happy-path argument).
#[allow(clippy::unnecessary_wraps)] // the settle helper's signature twin
pub(crate) fn no_rows() -> Result<
    Vec<taskboard_ui_slint::requests::RemoteBoardRow>,
    taskboard_ui_slint::requests::SettingsError,
> {
    Ok(Vec::new())
}

pub(crate) fn remote_row(id: u64, title: &str) -> taskboard_ui_slint::requests::RemoteBoardRow {
    taskboard_ui_slint::requests::RemoteBoardRow {
        remote_id: taskboard_domain::RemoteBoardId::deck(id),
        title: title.to_owned(),
    }
}

/// Answers the mount auto-lists (round-6 D-6.7) with `make`'s typed
/// outcome and drains the auto lane — afterwards the request lane is
/// clear for the test's own requests. Mount routes nothing but
/// auto-lists, so a non-listing request in the lane is a drift, not a
/// silent drop.
pub(crate) fn settle_auto_lists(
    harness: &Harness,
    make: impl Fn() -> Result<
        Vec<taskboard_ui_slint::requests::RemoteBoardRow>,
        taskboard_ui_slint::requests::SettingsError,
    >,
) {
    for request in harness.drain_requests() {
        let taskboard_ui_slint::requests::UiRequest::ListRemoteBoards { reply, .. } = request
        else {
            panic!("the mount routed only auto-lists");
        };
        reply.send(make()).expect("the reply lane is alive");
    }
    harness.handle.drain_auto_listings();
}

/// Clicks the named connector's Refresh and answers the listing with
/// `rows` (the fake lane's half of `ListRemoteBoards`).
pub(crate) fn refresh_with(
    harness: &Harness,
    connector: &str,
    rows: Vec<taskboard_ui_slint::requests::RemoteBoardRow>,
) {
    let deck = item_at(
        harness,
        taskboard_ui_slint::ConnectionItemKind::Deck,
        connector,
    );
    harness
        .handle
        .window()
        .invoke_settings_refresh_clicked(deck);
    let mut requests = harness.drain_requests();
    assert_eq!(requests.len(), 1, "one listing routed");
    let taskboard_ui_slint::requests::UiRequest::ListRemoteBoards {
        connector: listed,
        reply,
    } = requests.remove(0)
    else {
        panic!("the refresh routes ListRemoteBoards");
    };
    assert_eq!(
        listed, connector,
        "the listing addresses the row's connector"
    );
    reply.send(Ok(rows)).expect("the reply lane is alive");
    harness.handle.drain_setting_replies();
}

pub(crate) fn identity_row(name: &str, server: &str, user: &str) -> ConnectorInfo {
    ConnectorInfo {
        name: name.into(),
        server_url: server.into(),
        username: user.into(),
        backend: taskboard_ui_slint::requests::ConnectorBackend::Nextcloud,
    }
}

pub(crate) fn standalone_row(name: &str, server: &str, user: &str) -> ConnectorInfo {
    ConnectorInfo {
        backend: taskboard_ui_slint::requests::ConnectorBackend::Standalone,
        ..identity_row(name, server, user)
    }
}

/// The two-card fixtures' settings hand-over: two Nextcloud
/// identities (two account cards), the files lane on and anchored to
/// card A's connector — exactly one card renders the lane On.
pub(crate) fn two_card_settings() -> UiSettings {
    UiSettings {
        connectors: vec![
            identity_row("a", "https://x.example", "alice"),
            identity_row("b", "https://y.example", "bob"),
        ],
        general: taskboard_ui_slint::requests::SettingsSnapshot {
            files_sync_enabled: true,
            files_sync_poll_secs: None,
            files_sync_anchor: Some("a".into()),
            ..taskboard_ui_slint::requests::SettingsSnapshot::default()
        },
        ..UiSettings::default()
    }
}

/// The roster rows' indexes: one row per board per card, so a title
/// yields one index per card in card order (the walk's positional
/// truth — data identity, titles are the fixture's keys).
pub(crate) fn roster_indexes(
    harness: &Harness,
    kind: taskboard_ui_slint::ConnectionItemKind,
    title: &str,
) -> Vec<usize> {
    items(harness)
        .iter()
        .enumerate()
        .filter(|(_, item)| item.kind == kind && item.title == title)
        .map(|(index, _)| index)
        .collect()
}

/// The K13 rotation hand-over: board ⇄ today, 30 s dwell. Built
/// directly (the journeys bypass config; the typed surface is the
/// same `UiSettings` field the appliance hands over).
pub(crate) fn rotation_settings() -> UiSettings {
    UiSettings {
        kiosk: true,
        kiosk_rotation: Some(
            KioskRotation::new(
                vec![KioskMode::Board, KioskMode::Today],
                Duration::from_secs(30),
            )
            .expect("two distinct modes mint"),
        ),
        ..UiSettings::default()
    }
}

/// The today sections' per-row counts (the pinned-board filter's
/// surface witness).
pub(crate) fn today_section_counts(harness: &Harness) -> Vec<usize> {
    let today = harness.handle.window().get_today_model();
    (0..today.sections.row_count())
        .map(|section| {
            usize::try_from(today.sections.row_data(section).expect("section").count)
                .expect("section count fits")
        })
        .collect()
}

/// Drives one popover leg: opens via the header button and returns the
/// harness. The popover's label field shares its a11y address with the
/// inline form's (both say "Timer label" — the D33-pinned copy); the
/// popover mounts last in the tree, so the *last* match is the
/// popover's (the ordered-fixture discipline, asserted by the legs
/// below behaving: text typed into the wrong field would fail the
/// captured-command shapes).
pub(crate) fn open_setter(harness: &mut Harness) {
    harness.driver.click_by_label("Set a timer");
    harness.driver.advance_time(0);
    assert!(
        harness.handle.window().get_timer_setter_open(),
        "the header button opened the popover"
    );
}

/// Tabs (raw) until the stop labelled `label` holds focus. The bound
/// is structural (the settings stop count with headroom).
pub(crate) fn tab_to(harness: &mut Harness, label: &str) {
    for _ in 0..200 {
        if harness.driver.focused_label().as_deref() == Some(label) {
            return;
        }
        harness.stroke(parse("Tab").expect("tab"));
        harness.driver.advance_time(0);
    }
    panic!("the walk never reached the stop {label:?}");
}

/// The `MaskWalkFacts` triple (armed, extent, cursor) — the walk
/// clamp's typed oracle, shared by the walk families (the focus
/// restore's and labels palette's file-local shape, promoted so the
/// quota walk's legs (#2102) call ONE definition).
pub(crate) fn mask_facts(harness: &Harness) -> (bool, i32, i32) {
    let mask = harness
        .handle
        .window()
        .global::<taskboard_ui_slint::MaskWalkFacts>();
    (mask.get_armed(), mask.get_extent(), mask.get_cursor())
}

/// One raw Tab hop plus its delivery tick (the walk legs' one-hop
/// step — the quota ladder's order is the contract, so its legs
/// assert every landing; [`tab_to`] is the unbounded reach form).
pub(crate) fn step_tab(harness: &mut Harness) {
    harness.stroke(parse("Tab").expect("tab"));
    harness.driver.advance_time(0);
}

/// One raw Shift+Tab hop plus its delivery tick (the backwards face
/// of [`step_tab`]).
pub(crate) fn step_shift_tab(harness: &mut Harness) {
    harness.stroke(parse("Shift+Tab").expect("shift+tab"));
    harness.driver.advance_time(0);
}

#[allow(clippy::too_many_lines)] // one fixture builder, kept flat
/// The walk fixtures' global Inbox board plus its triage stack,
/// inserted into `state` — the shared substrate of `walk_fixture_state`
/// and `walk_empty_carry_state`. Returns `(board, stack)` ids.
pub(crate) fn insert_inbox_board_and_stack(state: &mut AppState) -> (BoardId, StackId) {
    let inbox = BoardId::from_uuid(uuid::Uuid::new_v4());
    state.boards.insert(
        inbox,
        Board {
            id: inbox,
            remote: None,
            title: "Inbox".to_owned(),
            color: Color::new(""),
            archived: false,
            deleted: false,
            clocks: BoardClocks {
                title: BoardClocks::epoch(),
                color: BoardClocks::epoch(),
                archived: BoardClocks::epoch(),
                deleted: BoardClocks::epoch(),
            },
            authors: taskboard_domain::entities::BoardAuthors::default(),
            remote_seen: None,
        },
    );
    let inbox_stack = StackId::from_uuid(uuid::Uuid::new_v4());
    state.stacks.insert(
        inbox_stack,
        Stack {
            id: inbox_stack,
            remote: None,
            board: inbox,
            title: "Inbox".to_owned(),
            order: 0,
            archived: false,
            deleted: false,
            clocks: StackClocks {
                title: BoardClocks::epoch(),
                order: BoardClocks::epoch(),
                deleted: BoardClocks::epoch(),
            },
            authors: taskboard_domain::entities::StackAuthors::default(),
            remote_seen: None,
        },
    );
    (inbox, inbox_stack)
}

/// A fresh triage row on `stack` — the shared task literal of the
/// walk fixtures' `mk` closures.
pub(crate) fn walk_new_task(
    stack: StackId,
    title: &str,
    scheduled: Option<chrono::DateTime<chrono::Utc>>,
) -> Task {
    Task {
        id: TaskId::from_uuid(uuid::Uuid::now_v7()),
        remote: None,
        label_memberships: std::collections::BTreeMap::new(),
        title: title.to_owned(),
        description: String::new(),
        duedate: None,
        scheduled,
        done: None,
        stack,
        order: 0,
        effort: None,
        importance: None,
        urgency: None,
        recur: None,
        kind: taskboard_domain::entities::TaskKind::Standard,
        archived: false,
        deleted: false,
        clocks: taskboard_domain::TaskClocks {
            title: BoardClocks::epoch(),
            description: BoardClocks::epoch(),
            duedate: BoardClocks::epoch(),
            scheduled: BoardClocks::epoch(),
            done: BoardClocks::epoch(),
            position: BoardClocks::epoch(),
            effort: BoardClocks::epoch(),
            importance: BoardClocks::epoch(),
            urgency: BoardClocks::epoch(),
            recur: BoardClocks::epoch(),
            kind: BoardClocks::epoch(),
            archived: BoardClocks::epoch(),
            deleted: BoardClocks::epoch(),
        },
        authors: taskboard_domain::entities::TaskAuthors::default(),
        remote_seen: None,
        remote_baseline: None,
    }
}

/// The walk fixture: the golden state plus the global Inbox board
/// (P1's capture home) with two triage rows, and task0 scheduled
/// inside yesterday's window (a carry row). Returns the fixture ids
/// and the state.
pub(crate) fn walk_fixture_state() -> (fixture::Fixture, AppState, StackId, Vec<TaskId>) {
    let (fixture, mut state) = fixture::golden_state();
    // The golden state pins the review card away (wall-clock text in
    // goldens is the forbidden class); the walk journeys need the due
    // state — clear the pin.
    state.reflection.entries.clear();
    let (_inbox, inbox_stack) = insert_inbox_board_and_stack(&mut state);
    let mut inbox_ids = Vec::new();
    for title in ["triage-me", "triage-me-too"] {
        let task = walk_new_task(inbox_stack, title, None);
        inbox_ids.push(task.id);
        state.tasks.insert(task.id, task);
    }
    // task0 carries a scheduled anchor inside yesterday's window (the
    // midnight-aligned convention: the journey harness's wall-clock
    // anchor reads the default day-start pair).
    let day_start = (
        taskboard_domain::SettingsSnapshot::default().day_start_time,
        UiSettings::default().boot_offset,
    );
    let now = chrono::Utc::now();
    let calendar = taskboard_domain::DayCalendar {
        day_start_time: day_start.0,
        offset: day_start.1,
    };
    let yesterday = calendar.today(now).pred_opt().expect("yesterday");
    let carry = calendar.instant(
        yesterday,
        chrono::NaiveTime::from_hms_opt(9, 0, 0).expect("9:00"),
    );
    let mut task0 = state.tasks.get(&fixture.task0).expect("task0").clone();
    task0.scheduled = Some(carry);
    state.tasks.insert(fixture.task0, task0);
    (fixture, state, inbox_stack, inbox_ids)
}

/// Opens the walk over the fixture (the card click — J1's route).
pub(crate) fn open_walk(harness: &mut Harness) {
    // The card lives on the Today view — mount it first (a no-op when
    // the walk is opened from there).
    harness.press(ActionId::ViewToday);
    harness.driver.advance_time(0);
    assert!(
        harness.handle.window().get_review_card_visible(),
        "the surfacing card is visible"
    );
    let label = format!(
        "Review {}",
        chrono::Utc::now()
            .date_naive()
            .pred_opt()
            .expect("yesterday")
    );
    // The a11y tree exposes the freshly mounted card on a later
    // tick (the view-mount settle; the planner pool row's retry).
    let mut card = None;
    for _ in 0..20 {
        harness.driver.advance_time(0);
        if let Some(found) = harness.driver.find_by_label(&label) {
            card = Some(found);
            break;
        }
    }
    let card = card.unwrap_or_else(|| panic!("the surfacing card renders"));
    card.invoke_default_action();
    harness.driver.advance_time(0);
}

pub(crate) fn walk_open(harness: &Harness) -> bool {
    harness.handle.window().get_walk_model().open
}

pub(crate) fn walk_stage(harness: &Harness) -> i32 {
    harness.handle.window().get_walk_model().stage_kind
}

/// Seeds two labels on the fixture's board and assigns `green` to the
/// subject task (US-14/US-15's vocabulary).
pub(crate) fn label_journey_state() -> (
    fixture::Fixture,
    AppState,
    taskboard_domain::LabelId,
    taskboard_domain::LabelId,
) {
    let (fx, mut state) = fixture::golden_state();
    let board = state
        .stacks
        .get(&state.tasks.get(&fx.task0).expect("task").stack)
        .expect("stack")
        .board;
    let (green, red) = (
        taskboard_domain::LabelId::from_uuid(uuid::Uuid::now_v7()),
        taskboard_domain::LabelId::from_uuid(uuid::Uuid::now_v7()),
    );
    for (id, title, color) in [(green, "green", "31cc7c"), (red, "red", "3a70d6")] {
        state.labels.insert(
            id,
            taskboard_domain::Label {
                id,
                remote: None,
                board,
                title: title.to_owned(),
                color: taskboard_domain::Color::new(color),
                deleted: false,
                clocks: taskboard_domain::LabelClocks {
                    title: taskboard_domain::BoardClocks::epoch(),
                    color: taskboard_domain::BoardClocks::epoch(),
                    deleted: taskboard_domain::BoardClocks::epoch(),
                },
                authors: taskboard_domain::entities::LabelAuthors::default(),
                remote_seen: None,
            },
        );
    }
    if let Some(task) = state.tasks.get_mut(&fx.task0) {
        task.label_memberships.insert(
            green,
            taskboard_domain::entities::MembershipState::Added {
                at: taskboard_domain::BoardClocks::epoch(),
            },
        );
    }
    (fx, state, green, red)
}

/// Arms the task-detail view over the fixture's subject task.
pub(crate) fn label_journey_mount(harness: &mut Harness) {
    press_preset(
        harness,
        taskboard_ui_slint::keymap::Preset::Standard,
        ActionId::NavFocusDown,
    );
    press_preset(
        harness,
        taskboard_ui_slint::keymap::Preset::Standard,
        ActionId::TaskEdit,
    );
    harness.driver.advance_time(0);
}

/// A `Daily { every: 2 }` head rule on the fixture task (the recur
/// editor and the pause chord arm against a recurring task).
pub(crate) fn seed_daily_recur(state: &mut AppState, task: TaskId) {
    let recur = taskboard_domain::RecurRule {
        series: taskboard_domain::ids::SeriesId::from_uuid(uuid::Uuid::from_u128(42)),
        anchor: chrono::NaiveDate::from_ymd_opt(2026, 10, 5).expect("fixture date"),
        pattern: taskboard_domain::RecurPattern::Daily {
            every: taskboard_domain::EveryDays::new(2).expect("valid interval"),
        },
        bound: taskboard_domain::RecurBound::None,
        continued_from: None,
        paused_until: None,
        pause_span: None,
    };
    state.tasks.get_mut(&task).expect("fixture task").recur = Some(recur);
}

/// The pin's running day under the harness calendar (the seeds' and
/// expectations' shared date vocabulary — never the wall clock).
///
/// One definition workspace-wide since #2189 (promoted verbatim from
/// the `pause_span_journeys` file-local helper).
pub(crate) fn pinned_today() -> chrono::NaiveDate {
    fixture::harness_calendar().today(fixture::PINNED_NOW)
}

/// The series-pause legs' recur rule (the #2189 recipe's mint): a
/// fresh v7 series id, the daily every-1 pattern anchored on the
/// caller's date, unbounded, nothing paused.
pub(crate) fn daily_recur_rule(anchor: chrono::NaiveDate) -> taskboard_domain::RecurRule {
    taskboard_domain::RecurRule {
        series: taskboard_domain::SeriesId::from_uuid(uuid::Uuid::now_v7()),
        anchor,
        pattern: taskboard_domain::RecurPattern::Daily {
            every: taskboard_domain::EveryDays::new(1).expect("1 is a valid interval"),
        },
        bound: taskboard_domain::RecurBound::None,
        continued_from: None,
        paused_until: None,
        pause_span: None,
    }
}

/// The series-pause legs' shared staging (#2189 — the four inline
/// copies in `pause_span_journeys` hoisted into ONE recipe): a fresh
/// `journey_state_at(PINNED_NOW)` mint per call (fresh UUIDs — every
/// leg drives its own fixture instance) with the daily every-1 recur
/// rule anchored on `pinned_today` inserted on the fixture's `task0`,
/// run over the frozen render clock. The leg closure receives the
/// harness with the task-detail mounted and the recur-pause editor
/// armed (`recur_pause_open` holds).
pub(crate) fn run_series_pause_journey<R>(leg: impl FnOnce(&mut Harness) -> R + Send + 'static) -> R
where
    R: Send + 'static,
{
    let (fx, mut state) = fixture::journey_state_at(fixture::PINNED_NOW);
    let task = fx.task0;
    let mut row = state.tasks.get(&task).expect("fixture task").clone();
    row.recur = Some(daily_recur_rule(pinned_today()));
    state.tasks.insert(task, row);
    let settings = UiSettings {
        clock: Some(fixture::PINNED_NOW),
        ..UiSettings::default()
    };
    support::harness::run_journey_with_settings(state, settings, move |harness| {
        // The task-detail mount (the entries-overlay golden cell's
        // capture idiom, minus the overlay open).
        for action in [
            ActionId::NavFocusBoard,
            ActionId::NavFirstItem,
            ActionId::TaskEdit,
        ] {
            harness.handle.dispatch_action(action);
        }
        harness.driver.advance_time(0);
        let window = harness.handle.window();
        window.invoke_task_recur_pause_asked();
        harness.driver.advance_time(0);
        assert!(
            window.get_task_model().recur_pause_open,
            "the editor mounted"
        );
        leg(harness)
    })
}

/// The review journal ledger with exactly one live Day entry of known
/// attributes (the strip leg's fixture; the surfacing-card pin's own
/// entry cleared — the ledger pins a single known row).
pub(crate) fn journal_ledger_state() -> (taskboard_domain::ReflectionId, AppState) {
    let now = chrono::Utc::now();
    let (_fixture, mut state) = fixture::golden_state_at(now);
    state.reflection.entries.clear();
    let attributes = taskboard_domain::ReflectionAttributes {
        mood: taskboard_domain::reflection::Rating::try_new(3).ok(),
        energy: None,
        flags: std::collections::BTreeSet::from([taskboard_domain::HealthFlag::GoodDay]),
        extra_flags: std::collections::BTreeSet::default(),
    };
    let entry_id = fixture::add_reflection(&mut state, "steady day", attributes, now);
    (entry_id, state)
}

/// The capture journey's second live board ("Zeta Project"), the
/// batch3a1 picker fixture's builder — the capture-target dropdown's
/// non-inbox row, clock-pinned at the fixture's `PINNED_NOW` (the
/// batch3a1 date-picker legs' oracle; the dropdown legs reuse the
/// builder verbatim and assert only flag/index outcomes). Shared by
/// the batch3a1 suite and the m3b overlay journeys (the copy-paste
/// dedupe, `#1817`'s `SonarCloud` verdict).
pub(crate) fn two_board_state_pinned() -> (AppState, BoardId, BoardId, i32) {
    let (_fx, mut state) = fixture::journey_state_at(fixture::PINNED_NOW);
    let board_a = taskboard_domain::order::live_boards(&state)[0].id;
    let board_b = BoardId::from_uuid(uuid::Uuid::from_u128(0xB3A1_0002));
    let mut second = state.boards[&board_a].clone();
    second.id = board_b;
    "Zeta Project".clone_into(&mut second.title);
    state.boards.insert(board_b, second);
    let live = taskboard_domain::order::live_boards(&state);
    let board_b_pos = live
        .iter()
        .position(|b| b.id == board_b)
        .expect("board_b is live");
    let board_b_capture_idx = i32::try_from(board_b_pos + 1).expect("fits i32");
    (state, board_a, board_b, board_b_capture_idx)
}

/// The habit journeys' weekly-habit fixture mint (the
/// `habits_journey.rs::weekly_habit` shape, hoisted with the board-move
/// journeys' adoption — one builder, the Sonar new-code dedupe): a
/// `PerWeek`-2 "long run" habit on the named board, clock-pinned
/// stamps, a random id (no assertion reads it — the journeys address
/// the subject through the Today row and the editor).
pub(crate) fn weekly_habit_on(state: &mut AppState, board: BoardId) -> HabitId {
    let habit = taskboard_domain::habit::Habit {
        id: HabitId::from_uuid(uuid::Uuid::now_v7()),
        board,
        title: "long run".into(),
        description: String::new(),
        target: taskboard_domain::HabitTarget::PerWeek(
            taskboard_domain::NonZeroCount::new(2).unwrap(),
        ),
        order: 0,
        anchor_time: None,
        anchor_day: None,
        scheduled_days: None,
        reminder: None,
        clocks: taskboard_domain::habit::HabitClocks::all(fixture::PINNED_NOW),
        continued_from: None,
        deleted: false,
        by: None,
        paused_until: None,
        pause_span: None,
    };
    let id = habit.id;
    state.habits.habits.insert(habit.id, habit);
    id
}

/// The detached alarm-window mount (the batch-2b shape): the fold's
/// rows projected into the widened model (the pinned "now" phrase),
/// the callbacks installed over the shared rows cell with the
/// caller's keymap, and the engine faked as the returned journey rx.
/// ONE definition for every detached `AlarmWindow` journey mount —
/// the batch-2b keyboard legs and the task-rule journeys (Decision
/// 26.5, #1893) — hoisted from the two verbatim member copies after
/// the `SonarCloud` new-code duplication gate flagged them.
pub(crate) fn mount_alarm_window(
    rows: Vec<taskboard_ui_slint::presentation::AlarmRow>,
    keymap: &taskboard_ui_slint::keymap::Keymap,
) -> (
    taskboard_ui_slint::AlarmWindow,
    tokio::sync::mpsc::Receiver<taskboard_domain::StateCommand>,
) {
    let window = taskboard_ui_slint::AlarmWindow::new().expect("AlarmWindow instantiates");
    let (tx, rx) = tokio::sync::mpsc::channel::<taskboard_domain::StateCommand>(16);
    let model: Vec<taskboard_ui_slint::AlarmRowModel> = rows
        .iter()
        .map(|row| taskboard_ui_slint::AlarmRowModel {
            title: row.title.clone().into(),
            phrase: "now".into(),
            task_anchored: row.task.is_some(),
        })
        .collect();
    let shared_rows = std::rc::Rc::new(std::cell::RefCell::new(rows));
    let snooze_lane = std::rc::Rc::new(std::cell::Cell::new(
        taskboard_ui_slint::presentation::ALARM_WINDOW_SNOOZE,
    ));
    taskboard_ui_slint::install_alarm_callbacks(&window, &tx, &shared_rows, keymap, &snooze_lane);
    window.set_rows(slint::ModelRc::new(slint::VecModel::from(model)));
    window.show().expect("show");
    support::driver::advance_probe_clock(0);
    (window, rx)
}

/// The scroll idiom's event budget — the review editor's `0..20` (the
/// settings day-start leg pins a measured smaller bound; its call
/// site cites the measurement). Exported because a caller whose fold
/// sits deeper than the budget's reach may pin a measured smaller
/// bound instead (plan §2.5's fallback): a blind bound that
/// over-scrolls a clamped Flickable can push a shallow row out of the
/// band's top.
pub(crate) const SCROLL_INTO_VIEW_TRIES: usize = 20;

/// The below-fold read law's shared idiom (#2276 —
/// `docs/testing_strategy.org`, "Journey accessibility reads"): scrolls
/// the mounted surface with `scroll_events` real `PointerScrolled`
/// wheel events, each followed by its mock-time tick (the flickable's
/// settle pass), and ONLY THEN performs the labelled read filtered by
/// `role`. The loop is blind by design: breaking at first
/// materialisation stops the scroll while the row hugs the viewport
/// edge, where a coordinate click on the row can miss the band clip —
/// one idiom serves the value-read and the click-target callers. Zero
/// role-filtered matches at the bound is the below-fold fingerprint
/// failing; the panic names the law.
///
/// `role` takes one of the driver's role predicates
/// (`support::driver::Element::is_text_input`,
/// `support::driver::Element::is_slider`): a label string echoes on
/// the static `Text` node beside the node it names (#1324, #1765),
/// so an unfiltered read can address the wrong node.
pub(crate) fn scroll_until_labelled(
    harness: &mut Harness,
    label: &str,
    role: fn(&support::driver::Element) -> bool,
    scroll_events: usize,
) -> support::driver::Element {
    for _ in 0..scroll_events {
        harness.handle.window().window().dispatch_event(
            slint::platform::WindowEvent::PointerScrolled {
                position: slint::LogicalPosition::new(240.0, 300.0),
                delta_x: 0.0,
                delta_y: -80.0,
            },
        );
        harness.driver.advance_time(16);
    }
    harness
        .driver
        .find_all_by_label(label)
        .into_iter()
        .find(role)
        .unwrap_or_else(|| {
            panic!(
                "the labelled read for {label:?} matched no role-filtered \
                 element after {scroll_events} scroll events — zero matches \
                 is the below-fold fingerprint (docs/testing_strategy.org, \
                 journey accessibility reads #2276)"
            )
        })
}
