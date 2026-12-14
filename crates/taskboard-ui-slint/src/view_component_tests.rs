// SPDX-License-Identifier: AGPL-3.0-only
use super::*;
use crate::actions::ContextId;
use crate::test_platform::on_slint_thread;
use chrono::TimeDelta;

use std::sync::Arc;

use slint::Model as _;

type Handover = (UiHandle, mpsc::Receiver<StateCommand>);

fn epoch() -> chrono::DateTime<chrono::Utc> {
    taskboard_domain::BoardClocks::epoch()
}

fn task_clocks() -> taskboard_domain::TaskClocks {
    taskboard_domain::TaskClocks {
        title: epoch(),
        description: epoch(),
        duedate: epoch(),
        scheduled: epoch(),
        done: epoch(),
        position: epoch(),
        effort: epoch(),
        importance: epoch(),
        urgency: epoch(),
        recur: epoch(),
        kind: epoch(),

        archived: epoch(),
        deleted: epoch(),
    }
}

fn task(
    id: taskboard_domain::TaskId,
    stack: taskboard_domain::StackId,
    order: i64,
) -> taskboard_domain::Task {
    taskboard_domain::Task {
        id,
        remote: None,
        label_memberships: std::collections::BTreeMap::new(),
        title: format!("task-{order}"),
        description: String::new(),
        duedate: None,
        scheduled: None,
        done: None,
        stack,
        order,
        effort: None,
        importance: None,
        urgency: None,
        recur: None,
        kind: taskboard_domain::entities::TaskKind::Standard,

        archived: false,
        deleted: false,
        clocks: task_clocks(),
        authors: taskboard_domain::entities::TaskAuthors::default(),
        remote_seen: None,
        remote_baseline: None,
    }
}

fn stack(
    id: taskboard_domain::StackId,
    board: taskboard_domain::BoardId,
    order: i64,
) -> taskboard_domain::Stack {
    taskboard_domain::Stack {
        id,
        remote: None,
        board,
        title: format!("stack-{order}"),
        order,
        archived: false,
        deleted: false,
        clocks: taskboard_domain::StackClocks {
            title: epoch(),
            order: epoch(),
            deleted: epoch(),
        },
        authors: taskboard_domain::entities::StackAuthors::default(),
        remote_seen: None,
    }
}

fn board(id: taskboard_domain::BoardId) -> taskboard_domain::Board {
    taskboard_domain::Board {
        id,
        remote: None,
        title: "board".to_owned(),
        color: taskboard_domain::Color::new(""),
        archived: false,
        deleted: false,
        clocks: taskboard_domain::BoardClocks {
            title: epoch(),
            color: epoch(),
            archived: epoch(),
            deleted: epoch(),
        },
        authors: taskboard_domain::entities::BoardAuthors::default(),
        remote_seen: None,
    }
}

/// Marks the fixture's sync offline with `pending` derived pending
/// ops (the projection is derived; the ops are fabrication-only).
fn sync_offline_pending(state: &mut taskboard_domain::AppState, pending: u32) {
    use taskboard_domain::{LocalOp, OpId, PendingOp};
    let board = *state.boards.keys().next().expect("fixture board");
    let task = *state.tasks.keys().next().expect("fixture task");
    state
        .sync
        .set_stored(board, taskboard_domain::SyncPhase::Offline, None);
    let ops: Vec<PendingOp> = (0..pending)
        .map(|i| PendingOp {
            op_id: OpId(uuid::Uuid::from_u128(u128::from(0x9000 + i))),
            op: LocalOp::UpdateTask(task),
            queued_at: chrono::Utc::now(),
        })
        .collect();
    taskboard_domain::derive_sync_states(
        &state.boards,
        &state.stacks,
        &state.tasks,
        &state.labels,
        &ops,
        &mut state.sync,
    );
}

/// Two stacks (a: tasks 0,1; b: task 2), task 1 overdue, sync idle.
pub(super) fn fixture_state() -> taskboard_domain::AppState {
    let board_id = taskboard_domain::BoardId::from_uuid(uuid::Uuid::now_v7());
    let s0 = taskboard_domain::StackId::from_uuid(uuid::Uuid::now_v7());
    let s1 = taskboard_domain::StackId::from_uuid(uuid::Uuid::now_v7());
    let mut state = taskboard_domain::AppState::default();
    state.boards.insert(board_id, board(board_id));
    state.stacks.insert(s0, stack(s0, board_id, 0));
    state.stacks.insert(s1, stack(s1, board_id, 1));
    let t0 = taskboard_domain::TaskId::from_uuid(uuid::Uuid::now_v7());
    let t1 = taskboard_domain::TaskId::from_uuid(uuid::Uuid::now_v7());
    let t2 = taskboard_domain::TaskId::from_uuid(uuid::Uuid::now_v7());
    let mut overdue = task(t1, s0, 1);
    overdue.duedate = Some(chrono::Utc::now() - TimeDelta::hours(2));
    state.tasks.insert(t0, task(t0, s0, 0));
    state.tasks.insert(t1, overdue);
    state.tasks.insert(t2, task(t2, s1, 0));
    state
}

fn handover_with(state: taskboard_domain::AppState, keymap: keymap::Keymap) -> Handover {
    let (commands_tx, commands_rx) = mpsc::channel(16);
    let (requests_tx, _requests_rx) = mpsc::channel(16);
    let (system_tx, system_rx) = broadcast::channel(16);
    let (signals_tx, signals_rx) = broadcast::channel(16);
    drop(system_tx);
    drop(signals_tx);
    let (_health_tx, health) =
        tokio::sync::watch::channel(crate::presentation::DeliveryHealth::default());
    let handle = mount(
        Arc::new(ArcSwap::from_pointee(state)),
        signals_rx,
        system_rx,
        commands_tx,
        requests_tx,
        UiSettings {
            keymap,
            ..UiSettings::default()
        },
        health,
        crate::detached_audio_posture(),
        None,
    )
    .expect("mount succeeds on the null platform");
    // The desktop default is Today (chunk 10 D2); these component
    // tests target board mechanics, so they escape centrally the
    // way the journeys do — one `nav.focus-board` after mount.
    route_action(&handle, crate::actions::ActionId::NavFocusBoard);
    (handle, commands_rx)
}

/// Dispatches one action through the adapter's route (the
/// component-test-sized analogue of the journeys' press).
pub(super) fn route_action(handle: &UiHandle, action: crate::actions::ActionId) {
    handle.dispatch_action(action);
}

fn press(handle: &UiHandle, text: &str) {
    // The event-loop turn: due timers (the #1490 re-grab among
    // them) run between real key events; the injected path pumps
    // the same turn.
    i_slint_backend_testing::mock_elapsed_time(std::time::Duration::ZERO);
    handle
        .window
        .window()
        .dispatch_event(slint::platform::WindowEvent::KeyPressed { text: text.into() });
}

fn replace_state(handle: &UiHandle, state: taskboard_domain::AppState) {
    handle.state.store(Arc::new(state));
    handle.refresh();
}

fn vi_keymap() -> keymap::Keymap {
    keymap::Keymap::from_preset(keymap::Preset::Vi)
}

/// §6 test 1 — refresh from a fake `AppState`: column count,
/// per-column card counts, banner row count, sync badge phase —
/// structural facts, no engine involved.
#[test]
fn refresh_pushes_the_board_structure_from_a_fake_state() {
    on_slint_thread(|| {
        let mut state = fixture_state();
        sync_offline_pending(&mut state, 2);
        let (handle, _commands) = handover_with(state, UiSettings::default().keymap);

        let board = handle.window.get_board_model();
        assert_eq!(board.stacks.row_count(), 2, "one column per stack");
        let column0 = board.stacks.row_data(0).expect("column");
        assert_eq!(column0.tasks.row_count(), 2, "canonical tasks");
        let column1 = board.stacks.row_data(1).expect("column");
        assert_eq!(column1.tasks.row_count(), 1);

        assert_eq!(
            handle.window.get_banner_model().row_count(),
            1,
            "one overdue banner row"
        );
        assert_eq!(handle.window.get_sync_model().phase, SyncPhaseUi::Offline);
        assert_eq!(handle.window.get_sync_model().pending, 2);
        assert_eq!(
            handle.window.get_current_view(),
            View::Board,
            "the cycle starts on the board"
        );
    });
}

/// Two boards with deterministic ids (board one < board two, so
/// board one seeds): "board one" carries the classic two-stack
/// shape, "board two" one stack with one task; stored sync phases
/// differ per board so the badge read is attributable.
fn two_board_fixture_state() -> taskboard_domain::AppState {
    use taskboard_domain::{StackId, SyncPhase};
    let b1 = taskboard_domain::BoardId::from_uuid(uuid::Uuid::from_u128(0x1001));
    let b2 = taskboard_domain::BoardId::from_uuid(uuid::Uuid::from_u128(0x1002));
    let sa = StackId::from_uuid(uuid::Uuid::from_u128(0x2001));
    let sb = StackId::from_uuid(uuid::Uuid::from_u128(0x2002));
    let sc = StackId::from_uuid(uuid::Uuid::from_u128(0x2003));
    let mut state = taskboard_domain::AppState::default();
    for (id, title) in [(b1, "board one"), (b2, "board two")] {
        let mut board = board(id);
        board.title = title.to_owned();
        state.boards.insert(id, board);
    }
    state.stacks.insert(sa, stack(sa, b1, 0));
    state.stacks.insert(sb, stack(sb, b1, 1));
    state.stacks.insert(sc, stack(sc, b2, 0));
    for (order, st) in [(0, sa), (1, sa), (2, sb), (0, sc)] {
        let id = taskboard_domain::TaskId::from_uuid(uuid::Uuid::now_v7());
        state.tasks.insert(id, task(id, st, order));
    }
    state.sync.set_stored(b1, SyncPhase::Syncing, None);
    state.sync.set_stored(b2, SyncPhase::Offline, None);
    taskboard_domain::derive_sync_states(
        &state.boards,
        &state.stacks,
        &state.tasks,
        &state.labels,
        &[],
        &mut state.sync,
    );
    state
}

/// The chunk-7 board dimension (design §3.8), T10: the push reads
/// the *selected* board — the seeded first board's title/columns/
/// badge row, and after a `board.next` press board two's. The bar
/// model carries one segment per live board with the selected
/// index; switching dispatches nothing (the dumb-client pin).
#[test]
fn the_push_reads_the_selected_board() {
    on_slint_thread(|| {
        let (handle, mut commands) =
            handover_with(two_board_fixture_state(), UiSettings::default().keymap);
        assert_eq!(handle.window.get_toolbar_title(), "board one", "the seed");
        assert_eq!(handle.window.get_board_model().stacks.row_count(), 2);
        let bar = handle.window.get_board_bar_model();
        assert_eq!(bar.segments.row_count(), 2, "one segment per live board");
        assert_eq!(bar.selected, 0);
        assert_eq!(
            handle.window.get_sync_model().phase,
            SyncPhaseUi::Syncing,
            "board one's row"
        );

        press(&handle, "b"); // board.next (the standard Board binding)
        assert_eq!(handle.window.get_toolbar_title(), "board two");
        assert_eq!(
            handle.window.get_board_model().stacks.row_count(),
            1,
            "board two's columns re-rendered"
        );
        assert_eq!(handle.window.get_board_bar_model().selected, 1);
        assert_eq!(
            handle.window.get_sync_model().phase,
            SyncPhaseUi::Offline,
            "the badge follows the selected board"
        );
        assert!(commands.try_recv().is_err(), "switching dispatches nothing");
    });
}

/// T11 — the board-bar click seam: a segment click switches the
/// view state through `board.select` and the command channel stays
/// empty (the dumb-client boundary); a stale index against an
/// older tables pass is absorbed silently.
#[test]
fn the_board_bar_click_seam_switches_without_commands() {
    on_slint_thread(|| {
        let (handle, mut commands) =
            handover_with(two_board_fixture_state(), UiSettings::default().keymap);
        handle.window.invoke_board_bar_segment_activated(1);
        assert_eq!(handle.window.get_toolbar_title(), "board two");
        assert_eq!(handle.window.get_board_bar_model().selected, 1);
        assert_eq!(handle.window.get_board_model().stacks.row_count(), 1);
        assert!(commands.try_recv().is_err(), "the click dispatched nothing");

        handle.window.invoke_board_bar_segment_activated(9);
        assert_eq!(
            handle.window.get_toolbar_title(),
            "board two",
            "a stale index is absorbed"
        );
        assert!(commands.try_recv().is_err());

        handle.window.invoke_board_bar_segment_activated(0);
        assert_eq!(handle.window.get_toolbar_title(), "board one");
        assert_eq!(handle.window.get_board_bar_model().selected, 0);
    });
}

/// §6 test 2 — breakpoint demotion: the width push through the
/// generated callback flips the read-back `compact-active` fact;
/// the board model itself is breakpoint-independent (the degeneration
/// is a rendering concern, D8).
#[test]
fn width_push_flips_the_compact_rendering_fact() {
    on_slint_thread(|| {
        let (handle, _commands) = handover_with(fixture_state(), UiSettings::default().keymap);
        assert!(!handle.window.get_compact_active(), "default is regular");

        handle.window.invoke_window_width_changed(600.0);
        assert!(handle.window.get_compact_active(), "compact below 720");
        handle.window.invoke_window_width_changed(1500.0);
        assert!(!handle.window.get_compact_active(), "expansive above 1440");

        let stacks = handle.window.get_board_model().stacks;
        assert_eq!(stacks.row_count(), 2, "the model stays breakpoint-blind");
    });
}

/// T13 — the leaving rule for the board dimension (chunk-7 plan
/// D5): a bar click mid-edit-flow commits the buffer first, against
/// the board being left; then the view switches. Typed command +
/// title read; no text assertions.
#[test]
fn a_board_switch_mid_flow_commits_against_the_board_being_left() {
    on_slint_thread(|| {
        let (handle, mut commands) =
            handover_with(two_board_fixture_state(), UiSettings::default().keymap);
        press(&handle, "S"); // stack.create (the standard Board binding)
        assert!(matches!(
            handle.adapter.borrow().view_state.flow(),
            crate::view_state::Flow::CreateStack
        ));
        // The Rust buffer mirror (no rendered field seeds it here).
        handle
            .adapter
            .borrow_mut()
            .view_state
            .set_buffer("x".to_owned());
        handle.window.invoke_board_bar_segment_activated(1);

        let board_one = taskboard_domain::BoardId::from_uuid(uuid::Uuid::from_u128(0x1001));
        assert_eq!(
            commands
                .try_recv()
                .expect("the commit reached the boundary"),
            StateCommand::CreateStack {
                board: board_one,
                title: "x".into(),
                order: 2, // append after board one's two stacks
            },
            "the flow committed against the board being left"
        );
        assert_eq!(
            *handle.adapter.borrow().view_state.flow(),
            crate::view_state::Flow::None,
            "the flow closed"
        );
        assert_eq!(
            handle.window.get_toolbar_title(),
            "board two",
            "the view switched after the commit"
        );
        assert!(commands.try_recv().is_err(), "nothing else dispatched");
    });
}

/// §6 test 3 — editing safety (standard preset): `N` opens the
/// create row; typing dispatches nothing; Escape ends the flow;
/// Ctrl+Q stays live mid-edit (the quit counter seam); a refresh
/// mid-edit never closes the user's flow.
#[test]
fn editing_dispatches_nothing_and_exits_via_escape() {
    on_slint_thread(|| {
        let (handle, mut commands) = handover_with(fixture_state(), UiSettings::default().keymap);
        // The same geometry realism as the insert-intent pin: the
        // wrap's clip law evaluates focus visibility geometrically.
        handle
            .window()
            .window()
            .set_size(slint::WindowSize::from(slint::LogicalSize::new(
                1000.0_f32, 900.0_f32,
            )));
        press(&handle, "N"); // task.create (standard Board — the keymap spells the shifted key)
        assert!(
            handle
                .window
                .get_board_model()
                .stacks
                .row_data(0)
                .expect("col")
                .create_open,
            "the create row opened in the first stack"
        );
        assert!(commands.try_recv().is_err(), "opening dispatches nothing");

        press(&handle, "h"); // a Board printable — must reach the field
        assert!(commands.try_recv().is_err(), "typing dispatches nothing");

        // A signal arrives mid-edit: the refresh must not close the
        // flow (D9 rule 4).
        handle.refresh();
        assert!(
            handle
                .window
                .get_board_model()
                .stacks
                .row_data(0)
                .expect("col")
                .create_open,
            "mid-edit refresh keeps the flow open"
        );

        press(&handle, "\u{1b}"); // Escape → mode.normal → discard
        assert!(
            !handle
                .window
                .get_board_model()
                .stacks
                .row_data(0)
                .expect("col")
                .create_open,
            "Escape ended the flow"
        );
        assert!(commands.try_recv().is_err(), "cancel dispatches nothing");
    });
}

/// §6 test 3b — the action layer stays live mid-edit: the menu
/// opens over the flow and invoking `app.exit` fires the quit
/// effect (counter seam, not the platform's quit). Chords cannot
/// be injected modifier-carrying on this backend; the menu is the
/// §7.1 action-equivalent path for the same claim.
#[test]
fn menu_path_stays_live_mid_edit() {
    on_slint_thread(|| {
        let (handle, _commands) = handover_with(fixture_state(), UiSettings::default().keymap);
        press(&handle, "N"); // task.create: the create flow holds insert
        handle.window.invoke_toolbar_menu_clicked();
        assert!(
            handle.window.global::<KeyboardState>().get_menu_open(),
            "the menu opens over the edit flow"
        );
        // Invoke the first application row (app.exit) by index.
        let entries = handle.window.global::<KeyboardState>().get_menu_entries();
        let exit_index = (0..entries.row_count())
            .find(|i| entries.row_data(*i).expect("row").action == "app.exit")
            .expect("app.exit is a menu row");
        handle
            .window
            .invoke_menu_entry_invoked(i32::try_from(exit_index).unwrap_or(i32::MAX));
        assert!(
            handle.adapter.borrow().quit_requests > 0,
            "the exit effect fired over the edit flow"
        );
        // The D3 reconciliation (round 1): the mouse invoke closed
        // the menu (F2's fix) — the menu stays live mid-edit.
        //
        // Recorded decision (round-3 chunk 1, plan §3.2 + the
        // audit report §5): the matrix's OpenMenu cell settles a
        // foreign flow before the modal opens — the old pin
        // ("the edit flow survived open/invoke/close") held the
        // armed-flow-over-modal behaviour the round removes; an
        // armed flow under a dismissed menu kept masking the
        // view keys (the F9 family). The menu liveness claim is
        // unchanged; the flow's settle is the new contract.
        assert!(
            !handle.window.global::<KeyboardState>().get_menu_open(),
            "the mouse invoke closed the menu"
        );
        assert!(
            !handle
                .window
                .get_board_model()
                .stacks
                .row_data(0)
                .expect("col")
                .create_open,
            "the menu open settled the edit flow"
        );
    });
}

/// Round-7 D-7.1 (plan T5): the recurrence editor's seams
/// end-to-end. The fixture's overdue task carries a FIXED
/// scheduled date, so the assembly's anchor is wall-clock-free.
fn recur_fixture_state() -> taskboard_domain::AppState {
    use chrono::TimeZone as _;
    let mut state = fixture_state();
    let id = taskboard_domain::overdue_tasks(&state.tasks, chrono::Utc::now())
        .into_iter()
        .map(|t| t.id)
        .next()
        .expect("the fixture's overdue task");
    state
        .tasks
        .get_mut(&id)
        .expect("task")
        // 2026-11-23T00:00Z, a Monday — the scheduled leg of the
        // reference chain wins, wall-clock-free.
        .scheduled = Some(chrono::Utc.timestamp_opt(1_795_392_000, 0).unwrap());
    state
}

/// The fixture's recur subject (the mutated overdue task).
fn recur_subject(state: &taskboard_domain::AppState) -> taskboard_domain::TaskId {
    taskboard_domain::overdue_tasks(&state.tasks, chrono::Utc::now())
        .into_iter()
        .map(|t| t.id)
        .next()
        .expect("the overdue task")
}

/// Mount the task detail over `task` through the view-state
/// machine (the banner-open seam's route, fixture-free).
pub(super) fn open_task_detail(handle: &UiHandle, task: taskboard_domain::TaskId) {
    let state = handle.state.load_full();
    let mut adapter = handle.adapter.borrow_mut();
    adapter.view_state.set_focused(Some(task));
    let _ = adapter.view_state.activate_focused(&state);
    // The forced pass: the view state moved OUTSIDE the state Arc
    // (activate_focused), and the guarded `refresh` early-returns
    // on an unchanged state Arc — the models would stay stale at
    // the mount-time push (the refresh_forced contract's exact
    // "inputs moved outside the state Arc" clause).
    adapter.refresh_forced(&handle.window);
}

#[test]
fn recur_editor_commits_the_exact_assembled_rule() {
    on_slint_thread(|| {
        let state = recur_fixture_state();
        let task = recur_subject(&state);
        let (handle, mut commands) = handover_with(state, UiSettings::default().keymap);
        open_task_detail(&handle, task);
        handle.window.invoke_series_edit_asked();
        assert!(handle.window.get_recur_editor_open(), "the overlay mounts");
        handle.window.invoke_recur_every_days_edited("3".into());
        handle.window.invoke_recur_commit_clicked();
        match commands.try_recv().expect("the commit command arrived") {
            StateCommand::UpdateTask { id, changes } => {
                assert_eq!(id, task);
                let taskboard_domain::TaskChanges { recur, .. } = changes;
                let Some(Some(rule)) = recur else {
                    panic!("the set write, got {recur:?}");
                };
                assert_eq!(
                    rule.pattern,
                    taskboard_domain::RecurPattern::Daily {
                        every: taskboard_domain::EveryDays::new(3).unwrap(),
                    }
                );
                assert_eq!(rule.bound, taskboard_domain::RecurBound::None);
                assert_eq!(rule.continued_from, None);
                assert_eq!(rule.series.as_uuid().get_version_num(), 7);
                assert_eq!(
                    rule.anchor,
                    chrono::NaiveDate::from_ymd_opt(2026, 11, 23).unwrap(),
                    "the anchor is the scheduled reference date, wall-clock-free"
                );
            }
            other => panic!("typed outcome expected, got {other:?}"),
        }
        assert!(
            !handle.window.get_recur_editor_open(),
            "the commit closes the editor"
        );
        assert!(commands.try_recv().is_err(), "nothing else dispatched");
    });
}

/// The detach path (plan T5): the armed strip's confirm dispatches
/// `recur: Some(None)` — and nothing else in the changeset.
#[test]
fn recur_editor_detach_clears_the_rule_and_nothing_else() {
    on_slint_thread(|| {
        let state = recur_fixture_state();
        let task = recur_subject(&state);
        let (handle, mut commands) = handover_with(state, UiSettings::default().keymap);
        open_task_detail(&handle, task);
        handle.window.invoke_series_edit_asked();
        handle.window.invoke_recur_detach_arm_clicked();
        assert!(
            handle.window.get_recur_editor_model().detach_armed,
            "the strip armed"
        );
        handle.window.invoke_recur_detach_confirm_clicked();
        match commands.try_recv().expect("the detach command arrived") {
            StateCommand::UpdateTask { id, changes } => {
                assert_eq!(id, task);
                // The clear, and nothing else: every other mask is
                // the default (the review's must-check).
                assert_eq!(changes.recur, Some(None));
                assert_eq!(changes.title, None);
                assert_eq!(changes.duedate, None);
                assert_eq!(changes.scheduled, None);
                assert_eq!(changes.description, None);
            }
            other => panic!("typed outcome expected, got {other:?}"),
        }
        assert!(!handle.window.get_recur_editor_open());
        assert!(commands.try_recv().is_err(), "nothing else dispatched");
    });
}

/// The D-S4 pin (plan T5, the review's must-find): committing over
/// a ruled task carries the series and the habit seam, and the
/// re-set clears the pause (the shared CLI semantic, #759).
#[test]
fn recur_editor_edit_preserves_series_identity() {
    on_slint_thread(|| {
        let mut state = recur_fixture_state();
        let task = recur_subject(&state);
        let series = taskboard_domain::SeriesId::from_uuid(uuid::Uuid::from_u128(42));
        let continued = taskboard_domain::HabitId::from_uuid(uuid::Uuid::from_u128(7));
        state.tasks.get_mut(&task).expect("task").recur = Some(taskboard_domain::RecurRule {
            series,
            anchor: chrono::NaiveDate::from_ymd_opt(2026, 9, 1).unwrap(),
            pattern: taskboard_domain::RecurPattern::Monthly {
                on: taskboard_domain::MonthlyAnchor::OnDay(
                    taskboard_domain::DayOfMonth::new(1).unwrap(),
                ),
            },
            bound: taskboard_domain::RecurBound::None,
            continued_from: Some(continued),
            paused_until: Some(chrono::NaiveDate::from_ymd_opt(2026, 12, 24).unwrap()),
            pause_span: None,
        });
        let (handle, mut commands) = handover_with(state, UiSettings::default().keymap);
        open_task_detail(&handle, task);
        handle.window.invoke_series_edit_asked();
        // The seeding mirrors the rule: monthly, on day 1.
        assert_eq!(handle.window.get_recur_editor_model().pattern_kind, 2);
        handle.window.invoke_recur_commit_clicked();
        match commands.try_recv().expect("the commit command arrived") {
            StateCommand::UpdateTask { id, changes } => {
                assert_eq!(id, task);
                let Some(Some(rule)) = changes.recur else {
                    panic!("the set write");
                };
                assert_eq!(rule.series, series, "D-S4: the series carries");
                assert_eq!(rule.continued_from, Some(continued));
                assert_eq!(
                    rule.pattern,
                    taskboard_domain::RecurPattern::Monthly {
                        on: taskboard_domain::MonthlyAnchor::OnDay(
                            taskboard_domain::DayOfMonth::new(1).unwrap(),
                        ),
                    },
                    "the seeded draft mirrors the rule"
                );
                assert_eq!(
                    rule.paused_until,
                    Some(chrono::NaiveDate::from_ymd_opt(2026, 12, 24).unwrap()),
                    "the re-set preserves the pause (consciously updated with US-4, task-detail-editor UX plan D-9 — the accepted #759 resolution)"
                );
            }
            other => panic!("typed outcome expected, got {other:?}"),
        }
        assert!(commands.try_recv().is_err(), "nothing else dispatched");
    });
}

/// The stale arm (plan D-C2): a commit or detach without the
/// editor mounted dispatches nothing (the seam's own gates; the
/// router's `NoTarget` half is pinned in the router tests).
#[test]
fn recur_editor_commit_without_the_flow_dispatches_nothing() {
    on_slint_thread(|| {
        let (handle, mut commands) =
            handover_with(recur_fixture_state(), UiSettings::default().keymap);
        handle.window.invoke_recur_commit_clicked();
        assert!(commands.try_recv().is_err(), "nothing dispatched");
        handle.window.invoke_recur_detach_confirm_clicked();
        assert!(commands.try_recv().is_err(), "nothing dispatched");
    });
}

/// The kiosk gate (plan T4, D-T16): the affordance flag empties on
/// kiosk while the subject still renders (the model gate empties
/// the ACTION, never the row data).
#[test]
fn recur_editor_affordance_hides_on_kiosk() {
    on_slint_thread(|| {
        let state = recur_fixture_state();
        let task = recur_subject(&state);
        let (commands_tx, commands_rx) = mpsc::channel(16);
        let (requests_tx, _requests_rx) = mpsc::channel(16);
        let (system_tx, system_rx) = broadcast::channel(16);
        let (signals_tx, signals_rx) = broadcast::channel(16);
        drop(system_tx);
        drop(signals_tx);
        let (_health_tx, health) =
            tokio::sync::watch::channel(crate::presentation::DeliveryHealth::default());
        let handle = mount(
            Arc::new(ArcSwap::from_pointee(state)),
            signals_rx,
            system_rx,
            commands_tx,
            requests_tx,
            UiSettings {
                kiosk: true,
                ..UiSettings::default()
            },
            health,
            crate::detached_audio_posture(),
            None,
        )
        .expect("mount succeeds on the null platform");
        drop(commands_rx);
        open_task_detail(&handle, task);
        // The remediated posture (UX R-1 D-2, #790): the recur row
        // renders on kiosk with its actions DISABLED — the mount
        // gate is the done-subject precondition only.
        let model = handle.window.get_task_model();
        assert!(
            model.series_edit_visible,
            "the recur row renders on kiosk (the display half stays)"
        );
        assert!(!model.series_edit_enabled, "kiosk greys the actions");
        // The gate empties the ACTION, never the model: the
        // subject's done-state half stays present (the tracked
        // rows' law is the habit kiosk tests' pin, not this one).
        assert!(!model.done, "the subject's state stays present");
    });
}

/// §6 test 4 — banner end-to-end: activating a row then snooze/mute
/// sends the exact typed commands (rule-less task → the implicit
/// default with the duedate anchor).
#[test]
fn banner_actions_send_exact_commands() {
    on_slint_thread(|| {
        let (handle, mut commands) = handover_with(fixture_state(), UiSettings::default().keymap);
        let overdue_id = {
            let state = handle.state.load();
            taskboard_domain::overdue_tasks(&state.tasks, chrono::Utc::now())
                .into_iter()
                .map(|t| t.id)
                .next()
                .expect("fixture has one overdue task")
        };

        handle.window.invoke_banner_row_activated(0);
        handle.window.invoke_banner_snooze_clicked(0);
        let command = commands.try_recv().expect("the snooze command arrived");
        match command {
            StateCommand::SnoozeReminder {
                reminder,
                occurrence,
                postpone,
            } => {
                assert_eq!(reminder, taskboard_domain::ReminderRef::Default(overdue_id));
                // The anchor is the refresh pass's clock read; a
                // one-second window is the honest tolerance.
                let expected = chrono::Utc::now() - TimeDelta::hours(2);
                assert!((occurrence - expected).abs() < TimeDelta::seconds(1));
                assert_eq!(postpone, TimeDelta::hours(1));
            }
            other => panic!("typed outcome expected, got {other:?}"),
        }

        handle.window.invoke_banner_row_activated(0);
        handle.window.invoke_banner_mute_clicked(0);
        assert_eq!(
            commands.try_recv().expect("the mute command arrived"),
            StateCommand::SetTaskRemindersMuted {
                task: overdue_id,
                muted: true
            }
        );
        assert!(commands.try_recv().is_err(), "nothing else dispatched");
    });
}

/// R3 chunk C — the notification surface end-to-end: a fired,
/// undismissed occurrence renders one row, and each button
/// dispatches exactly its engine command (Dismiss →
/// `DismissReminder`, Done → `SetTaskDone`, Snooze/Mute the routed
/// verbs over the row's target).
#[test]
fn notification_surface_buttons_send_exact_commands() {
    on_slint_thread(|| {
        let defaults = taskboard_domain::ReminderDefaults::default();
        let mut state = fixture_state();
        let overdue_id = {
            let now = chrono::Utc::now();
            taskboard_domain::overdue_tasks(&state.tasks, now)
                .into_iter()
                .map(|t| t.id)
                .next()
                .expect("fixture has one overdue task")
        };
        // The fixture task is rule-less: the implicit default fires
        // at its effective occurrence; the delivery row IS the
        // fired fact (design D-6).
        let occurrence = taskboard_domain::effective_occurrence(
            &taskboard_domain::ReminderRef::Default(overdue_id),
            &state.reminders,
            &state.tasks,
            &defaults,
        )
        .expect("the default's occurrence derives");
        state
            .reminders
            .deliveries
            .insert(taskboard_domain::ReminderDelivery {
                reminder: taskboard_domain::ReminderRef::Default(overdue_id),
                occurrence,
                delivered_at: chrono::Utc::now(),
            });

        let (handle, mut commands) = handover_with(state, UiSettings::default().keymap);
        assert_eq!(
            handle.window.get_notification_model().row_count(),
            1,
            "one fired, undismissed occurrence renders one row"
        );

        handle.window.invoke_notification_dismiss_clicked(0);
        match commands.try_recv().expect("the dismiss command arrived") {
            StateCommand::DismissReminder {
                reminder,
                occurrence: dismissed,
            } => {
                assert_eq!(reminder, taskboard_domain::ReminderRef::Default(overdue_id));
                assert_eq!(dismissed, occurrence);
            }
            other => panic!("typed outcome expected, got {other:?}"),
        }

        handle.window.invoke_notification_done_clicked(0);
        assert_eq!(
            commands.try_recv().expect("the done command arrived"),
            StateCommand::SetTaskDone {
                id: overdue_id,
                done: true
            }
        );

        // The H4 D3 flyout: the pointer snooze routes the chosen
        // span (index 0 = the 1-hour hop — this row's pick, the
        // spans' first entry).
        handle.window.invoke_notification_snooze_span_picked(0, 0);
        match commands.try_recv().expect("the snooze command arrived") {
            StateCommand::SnoozeReminder {
                reminder,
                occurrence: snoozed,
                postpone,
            } => {
                assert_eq!(reminder, taskboard_domain::ReminderRef::Default(overdue_id));
                assert_eq!(snoozed, occurrence);
                assert_eq!(postpone, TimeDelta::hours(1));
            }
            other => panic!("typed outcome expected, got {other:?}"),
        }

        handle.window.invoke_notification_mute_clicked(0);
        assert_eq!(
            commands.try_recv().expect("the mute command arrived"),
            StateCommand::SetTaskRemindersMuted {
                task: overdue_id,
                muted: true
            }
        );
        assert!(commands.try_recv().is_err(), "nothing else dispatched");
    });
}

/// A fixture habit on the fixture board (round-7 D-7.2's kiosk
/// leg needs live rows): under-quota daily tracker, stored order.
fn fixture_habit(board: taskboard_domain::BoardId) -> taskboard_domain::habit::Habit {
    taskboard_domain::habit::Habit {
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
    }
}

/// Round-7 D-7.2 — the create form end-to-end: the header ask
/// arms, the confirm seam mints and dispatches the exact
/// `CreateHabit` against the section's board, and the form closes
/// on commit.
#[test]
fn habit_create_sends_the_exact_command() {
    on_slint_thread(|| {
        let (handle, mut commands) = handover_with(fixture_state(), UiSettings::default().keymap);
        let board = {
            let state = handle.state.load();
            *state.boards.keys().next().expect("fixture has one board")
        };
        assert!(
            handle.window.get_habits_create_mountable(),
            "desktop with an active board mounts the affordance"
        );
        handle.window.invoke_habits_create_asked();
        assert!(
            handle.window.get_habits_create_open(),
            "the ask arms the form"
        );
        assert!(commands.try_recv().is_err(), "arming dispatches nothing");

        assert!(
            handle
                .window
                .invoke_habits_create_confirmed("Water".into(), "3".into(), 0),
            "a valid draft commits"
        );
        match commands.try_recv().expect("the create command arrived") {
            StateCommand::CreateHabit {
                board: b,
                title,
                target,
            } => {
                assert_eq!(b, board, "the habit lands on the section's board");
                assert_eq!(title, "Water");
                assert_eq!(
                    target,
                    taskboard_domain::HabitTarget::PerDay(
                        taskboard_domain::NonZeroCount::new(3).unwrap()
                    )
                );
            }
            other => panic!("typed outcome expected, got {other:?}"),
        }
        assert!(
            !handle.window.get_habits_create_open(),
            "commit closes the form"
        );
        assert!(commands.try_recv().is_err(), "nothing else dispatched");
    });
}

/// Round-7 D-7.2 — the structural refusals: quota zero, junk,
/// overflow, an out-of-range target index, and an empty title all
/// absorb (the field text kept, the channel empty); the quota
/// validity flavour rides the per-keystroke pass.
#[test]
fn habit_create_refusals_absorb_without_dispatching() {
    on_slint_thread(|| {
        let (handle, mut commands) = handover_with(fixture_state(), UiSettings::default().keymap);
        handle.window.invoke_habits_create_asked();

        handle.window.invoke_habits_create_quota_edited("0".into());
        assert_eq!(
            handle.window.get_habits_quota_validity(),
            crate::FieldValidity::Invalid,
            "zero is refused structurally (the mint)"
        );
        assert!(
            !handle
                .window
                .invoke_habits_create_confirmed("Water".into(), "0".into(), 0)
        );
        assert!(
            !handle
                .window
                .invoke_habits_create_confirmed("Water".into(), "junk".into(), 0)
        );
        assert!(!handle.window.invoke_habits_create_confirmed(
            "Water".into(),
            "99999999999999".into(),
            0
        ));
        assert!(
            !handle
                .window
                .invoke_habits_create_confirmed("   ".into(), "3".into(), 0),
            "an empty title dispatches nothing"
        );
        assert!(
            !handle
                .window
                .invoke_habits_create_confirmed("Water".into(), "3".into(), 7),
            "an out-of-range target index refuses"
        );
        assert!(commands.try_recv().is_err(), "no refusal dispatched");
        assert!(
            handle.window.get_habits_create_open(),
            "an absorbed miss keeps the form armed"
        );

        // The default quota commits: empty text is the field's 1.
        assert!(
            handle
                .window
                .invoke_habits_create_confirmed("Water".into(), "".into(), 1)
        );
        match commands
            .try_recv()
            .expect("the default-quota commit arrived")
        {
            StateCommand::CreateHabit { target, .. } => assert_eq!(
                target,
                taskboard_domain::HabitTarget::PerWeek(
                    taskboard_domain::NonZeroCount::new(1).unwrap()
                )
            ),
            other => panic!("typed outcome expected, got {other:?}"),
        }
    });
}

/// Round-7 D-7.2 — the stale-arm law: a board that goes away
/// under the armed form unmounts the affordance and disarms the
/// form; the confirm dispatches nothing.
#[test]
fn habit_create_stale_arm_disarms_silently() {
    on_slint_thread(|| {
        let (handle, mut commands) = handover_with(fixture_state(), UiSettings::default().keymap);
        handle.window.invoke_habits_create_asked();
        assert!(handle.window.get_habits_create_open());

        replace_state(&handle, taskboard_domain::AppState::default());
        assert!(
            !handle.window.get_habits_create_mountable(),
            "no board, no affordance"
        );
        assert!(
            !handle
                .window
                .invoke_habits_create_confirmed("Water".into(), "3".into(), 0)
        );
        assert!(
            commands.try_recv().is_err(),
            "the stale arm dispatches nothing"
        );
        assert!(
            !handle.window.get_habits_create_open(),
            "the stale arm disarms"
        );
    });
}

/// Round-7 D-7.2 — the kiosk gate (D-T16): the affordance and the
/// form never mount and the toggle dispatch is inert, while the
/// rows render untouched.
#[test]
fn habit_create_kiosk_gates_the_affordance_not_the_rows() {
    on_slint_thread(|| {
        let mut state = fixture_state();
        let board = *state.boards.keys().next().expect("fixture board");
        let habit = fixture_habit(board);
        state.habits.habits.insert(habit.id, habit);
        // Kiosk needs the full settings surface — a local
        // handover twin of `handover_with` (the helper pins
        // desktop defaults).
        let (commands_tx, commands_rx) = mpsc::channel(16);
        let (requests_tx, _requests_rx) = mpsc::channel(16);
        let (_system_tx, system_rx) = broadcast::channel(16);
        let (_signals_tx, signals_rx) = broadcast::channel(16);
        let (_health_tx, health) =
            tokio::sync::watch::channel(crate::presentation::DeliveryHealth::default());
        let handle = mount(
            Arc::new(ArcSwap::from_pointee(state)),
            signals_rx,
            system_rx,
            commands_tx,
            requests_tx,
            UiSettings {
                kiosk: true,
                ..UiSettings::default()
            },
            health,
            crate::detached_audio_posture(),
            None,
        )
        .expect("mount succeeds on the null platform");
        route_action(&handle, crate::actions::ActionId::NavFocusBoard);
        let _ = commands_rx;
        assert!(!handle.window.get_habits_create_mountable());
        assert!(!handle.window.get_habits_editing_enabled());
        assert_eq!(
            handle.window.get_habits_model().row_count(),
            1,
            "the rows render on kiosk"
        );
        route_action(&handle, crate::actions::ActionId::HabitCreate);
        assert!(
            !handle.window.get_habits_create_open(),
            "the action gate empties the ACTION, never the model"
        );
    });
}

/// Round-7 D-7.2 — the toggle and the Escape funnel: the opener
/// toggles (open → discard-and-close), bare Escape while armed
/// disarms through the keyscope arm, and Escape while closed
/// falls through to the resolver (the non-shadowing pin).
#[test]
fn habit_create_toggles_and_escape_disarms_without_shadowing() {
    on_slint_thread(|| {
        let (handle, mut commands) = handover_with(fixture_state(), UiSettings::default().keymap);
        route_action(&handle, crate::actions::ActionId::HabitCreate);
        assert!(handle.window.get_habits_create_open(), "the opener arms");
        route_action(&handle, crate::actions::ActionId::HabitCreate);
        assert!(
            !handle.window.get_habits_create_open(),
            "the opener disarms (discard-and-close)"
        );

        route_action(&handle, crate::actions::ActionId::HabitCreate);
        press(&handle, "\u{1b}");
        assert!(
            !handle.window.get_habits_create_open(),
            "Escape while armed disarms"
        );
        press(&handle, "\u{1b}");
        assert!(
            !handle.window.get_habits_create_open(),
            "Escape while closed falls through (nothing re-arms)"
        );
        assert!(
            commands.try_recv().is_err(),
            "the whole journey dispatches nothing"
        );
    });
}

/// D-6.1 (round 6): the banner row's double-click seam opens the
/// task view — the same focus+route shape as today-row activation;
/// the open dispatches no command (`TaskEdit` is a pure view route).
#[test]
fn banner_double_click_opens_the_task_view() {
    on_slint_thread(|| {
        let (handle, mut commands) = handover_with(fixture_state(), UiSettings::default().keymap);
        let overdue_id = {
            let state = handle.state.load();
            taskboard_domain::overdue_tasks(&state.tasks, chrono::Utc::now())
                .into_iter()
                .map(|t| t.id)
                .next()
                .expect("fixture has one overdue task")
        };

        handle.window.invoke_banner_row_open_requested(0);
        assert_eq!(handle.window.get_current_view(), View::TaskDetail);
        assert_eq!(
            handle.adapter.borrow().view_state.focused_task(),
            Some(overdue_id),
            "the open focuses the row's task"
        );
        assert!(
            commands.try_recv().is_err(),
            "the open dispatches no engine command"
        );
    });
}

/// D-6.1 (round 6): the notification row's open seam — a
/// task-anchored row opens the task view (no command dispatched);
/// an alarm row neither advertises opening (`can-open` false) nor
/// opens (the view stays where it was).
#[test]
fn notification_row_open_gates_on_task_anchor() {
    on_slint_thread(|| {
        let defaults = taskboard_domain::ReminderDefaults::default();
        let mut state = fixture_state();
        let overdue_id = {
            let now = chrono::Utc::now();
            taskboard_domain::overdue_tasks(&state.tasks, now)
                .into_iter()
                .map(|t| t.id)
                .next()
                .expect("fixture has one overdue task")
        };
        let occurrence = taskboard_domain::effective_occurrence(
            &taskboard_domain::ReminderRef::Default(overdue_id),
            &state.reminders,
            &state.tasks,
            &defaults,
        )
        .expect("the default's occurrence derives");
        state
            .reminders
            .deliveries
            .insert(taskboard_domain::ReminderDelivery {
                reminder: taskboard_domain::ReminderRef::Default(overdue_id),
                occurrence,
                delivered_at: chrono::Utc::now(),
            });

        // The alarm twin, in the same state: one fired adhoc alarm
        // renders a second row whose open seam is inert (canonical
        // order puts the task row — the earlier occurrence — at 0,
        // the alarm row at 1; the shared task ids keep the focus
        // alive across the refreshes).
        let fire = chrono::Utc::now() - chrono::TimeDelta::minutes(1);
        let alarm_id = taskboard_domain::AdhocAlarmId::from_uuid(uuid::Uuid::now_v7());
        state.reminders.alarms.insert(
            alarm_id,
            taskboard_domain::AdhocAlarm {
                insistence: taskboard_domain::Insistence::Alarm,
                id: alarm_id,
                label: "tea".to_owned(),
                fire_at: fire,
                created_at: fire - chrono::TimeDelta::hours(1),
            },
        );
        state
            .reminders
            .deliveries
            .insert(taskboard_domain::ReminderDelivery {
                reminder: taskboard_domain::ReminderRef::Adhoc(alarm_id),
                occurrence: fire,
                delivered_at: fire,
            });

        let (handle, mut commands) = handover_with(state, UiSettings::default().keymap);
        let row = handle
            .window
            .get_notification_model()
            .row_data(0)
            .expect("the task row renders");
        assert!(row.can_open, "a task-anchored row advertises opening");

        handle.window.invoke_notification_row_open_requested(0);
        assert_eq!(handle.window.get_current_view(), View::TaskDetail);
        assert_eq!(
            handle.adapter.borrow().view_state.focused_task(),
            Some(overdue_id),
            "the open focuses the row's task"
        );
        assert!(
            commands.try_recv().is_err(),
            "the open dispatches no engine command"
        );

        let alarm_row = handle
            .window
            .get_notification_model()
            .row_data(1)
            .expect("the alarm row renders");
        assert!(
            !alarm_row.can_open,
            "an alarm row does not advertise opening"
        );
        handle.window.invoke_notification_row_open_requested(1);
        assert_eq!(
            handle.window.get_current_view(),
            View::TaskDetail,
            "the alarm row's open seam leaves the view unchanged"
        );
        assert!(commands.try_recv().is_err(), "nothing dispatched");
    });
}

/// R3-F1-half (D6) — the done checkbox's seam: (column, row)
/// resolves against the id tables and raw-sends the *toggled*
/// `SetTaskDone`, both directions; a stale index dispatches
/// nothing.
#[test]
fn the_done_checkbox_seam_sends_the_toggled_command() {
    on_slint_thread(|| {
        let mut state = fixture_state();
        // The fixture's second-stack task (the reverse direction's
        // subject), pre-marked done.
        let t2 = {
            let second = state
                .stacks
                .values()
                .find(|stack| stack.order == 1)
                .expect("fixture's second stack")
                .id;
            state
                .tasks
                .values()
                .find(|task| task.stack == second)
                .map(|task| task.id)
                .expect("the second stack's task")
        };
        let mut done = state.tasks.get(&t2).expect("task").clone();
        done.done = Some(chrono::Utc::now());
        state.tasks.insert(t2, done);

        let (handle, mut commands) = handover_with(state, UiSettings::default().keymap);

        // Column 0 row 0 is a not-done fixture task → done: true.
        handle.window.invoke_board_task_done_toggled(0, 0);
        match commands.try_recv().expect("the toggle-on command arrived") {
            StateCommand::SetTaskDone { id, done: value } => {
                assert!(value, "an undone card toggles on");
                assert_ne!(id, t2);
            }
            other => panic!("typed outcome expected, got {other:?}"),
        }

        // Column 1 row 0 is the done task → done: false.
        handle.window.invoke_board_task_done_toggled(1, 0);
        assert_eq!(
            commands.try_recv().expect("the toggle-off command arrived"),
            StateCommand::SetTaskDone {
                id: t2,
                done: false
            }
        );

        // A stale index against the tables dispatches nothing.
        handle.window.invoke_board_task_done_toggled(9, 9);
        assert!(commands.try_recv().is_err(), "stale index absorbed");
    });
}

/// R3.5.3 — the kiosk gate: the same fired occurrence renders zero
/// notification rows in appliance mode (the banner-only ruling).
#[test]
fn the_notification_surface_stays_empty_on_kiosk() {
    on_slint_thread(|| {
        let defaults = taskboard_domain::ReminderDefaults::default();
        let mut state = fixture_state();
        let overdue_id = {
            let now = chrono::Utc::now();
            taskboard_domain::overdue_tasks(&state.tasks, now)
                .into_iter()
                .map(|t| t.id)
                .next()
                .expect("fixture has one overdue task")
        };
        let occurrence = taskboard_domain::effective_occurrence(
            &taskboard_domain::ReminderRef::Default(overdue_id),
            &state.reminders,
            &state.tasks,
            &defaults,
        )
        .expect("the default's occurrence derives");
        state
            .reminders
            .deliveries
            .insert(taskboard_domain::ReminderDelivery {
                reminder: taskboard_domain::ReminderRef::Default(overdue_id),
                occurrence,
                delivered_at: chrono::Utc::now(),
            });

        let (commands_tx, _commands_rx) = mpsc::channel(16);
        let (requests_tx, _requests_rx) = mpsc::channel(16);
        let (system_tx, system_rx) = broadcast::channel(16);
        let (signals_tx, signals_rx) = broadcast::channel(16);
        drop(system_tx);
        drop(signals_tx);
        let (_health_tx, health) =
            tokio::sync::watch::channel(crate::presentation::DeliveryHealth::default());
        let handle = mount(
            Arc::new(ArcSwap::from_pointee(state)),
            signals_rx,
            system_rx,
            commands_tx,
            requests_tx,
            UiSettings {
                kiosk: true,
                ..UiSettings::default()
            },
            health,
            crate::detached_audio_posture(),
            None,
        )
        .expect("mount succeeds on the null platform");
        assert_eq!(
            handle.window.get_notification_model().row_count(),
            0,
            "kiosk is banner-only: the surface model stays empty"
        );
    });
}

/// §6 test 5 — the move flow (standard preset): begin with `M`,
/// arrows retarget (read-back via `move-target`), Return confirms
/// with the append `MoveTasksToGap` (ruling 39a's shape), and a
/// re-request cancels without dispatching.
#[test]
fn move_flow_retargets_confirms_and_cancels() {
    on_slint_thread(|| {
        let (handle, mut commands) = handover_with(fixture_state(), UiSettings::default().keymap);
        let task = {
            let state = handle.state.load();
            state
                .tasks_in_stack(state.stacks.keys().copied().next().expect("stack"))
                .first()
                .map(|t| t.id)
        };
        handle.set_focused_entities(task, None);

        press(&handle, "M"); // task.move
        assert!(
            handle.window.get_flow_hint_model().visible,
            "the flow hint shows while moving"
        );
        // UX-R8 D-1: the walk is slot-shaped — three Down strokes
        // walk from the armed own-gap slot to stack b's after-last
        // gap (the append).
        press(&handle, "\u{F701}"); // Down (nav.next-item) — slot walk
        press(&handle, "\u{F701}");
        press(&handle, "\u{F701}");
        assert_eq!(
            handle.window.get_board_model().move_target,
            1,
            "the second stack highlights as the target"
        );

        press(&handle, "\u{a}"); // Return — confirm
        let command = commands.try_recv().expect("the move command arrived");
        match command {
            StateCommand::MoveTasksToGap { tasks, stack, gap } => {
                assert_eq!(tasks, vec![task.expect("focused task")]);
                let state = handle.state.load();
                let board = state.boards.values().next().expect("board").id;
                let ordered: Vec<_> = taskboard_domain::order::stacks_in_board(&state, board);
                assert_eq!(
                    stack, ordered[1].id,
                    "append to the retargeted stack (display order)"
                );
                assert_eq!(gap, 1, "the append gap after the target stack's task");
            }
            other => panic!("typed outcome expected, got {other:?}"),
        }

        // Re-request is the cancel (toggle): the flow hint appears
        // with the new flow and disappears on the second press —
        // and nothing reaches the mpsc.
        press(&handle, "M");
        assert!(
            handle.window.get_flow_hint_model().visible,
            "a fresh move flow opens after the confirm"
        );
        press(&handle, "M");
        assert!(
            !handle.window.get_flow_hint_model().visible,
            "the re-request cancelled the flow"
        );
        press(&handle, "\u{e015}"); // Down now walks focus, not a target
        assert!(commands.try_recv().is_err(), "cancel dispatches nothing");
    });
}

/// §6 test 6 — the view cycle (vi preset: `g t` advances) and the
/// reconciliation pop: a deleted focused task pops `TaskDetail` →
/// Board on refresh.
#[test]
fn view_cycle_advances_and_reconcile_pops_deleted_subjects() {
    on_slint_thread(|| {
        let initial = fixture_state();
        // The board selection seeds at reconcile; the reading order
        // is the seeded view state's.
        let mut seeded = crate::view_state::ViewState::new();
        seeded.reconcile(&initial);
        let victim = seeded
            .reading_order(&initial)
            .first()
            .copied()
            .expect("fixture has tasks");
        let (handle, _commands) = handover_with(initial.clone(), vi_keymap());
        assert_eq!(handle.window.get_current_view(), View::Board);

        press(&handle, "g");
        press(&handle, "t");
        assert_eq!(handle.window.get_current_view(), View::StackDetail);
        press(&handle, "g");
        press(&handle, "t");
        assert_eq!(handle.window.get_current_view(), View::TaskDetail);
        press(&handle, "g");
        press(&handle, "t");
        assert_eq!(
            handle.window.get_current_view(),
            View::Review,
            "the cycle crosses the review surface (#214) before wrapping"
        );
        press(&handle, "g");
        press(&handle, "t");
        assert_eq!(
            handle.window.get_current_view(),
            View::Today,
            "the cycle wraps through Today"
        );
        press(&handle, "g");
        press(&handle, "t");
        assert_eq!(handle.window.get_current_view(), View::Board);

        // A deleted TaskDetail subject pops to Board on refresh.
        handle.set_focused_entities(Some(victim), None);
        press(&handle, "g");
        press(&handle, "t");
        press(&handle, "g");
        press(&handle, "t");
        assert_eq!(handle.window.get_current_view(), View::TaskDetail);
        let mut state = initial;
        state.tasks.get_mut(&victim).expect("task").deleted = true;
        replace_state(&handle, state);
        assert_eq!(
            handle.window.get_current_view(),
            View::Board,
            "a deleted subject pops the view"
        );
    });
}

/// §6 test 3c — the commit seams' post-flow state (the §7.3
/// journey caught both): committing the create row through the
/// field's seam (a) pushes normal mode onto the window global
/// (`apply_outcomes` re-syncs the shell), and (b) hands keyboard
/// focus back so the next stroke reaches the root scope.
#[test]
fn committing_the_create_row_restores_mode_and_keyboard_delivery() {
    on_slint_thread(|| {
        let (handle, mut commands) = handover_with(fixture_state(), UiSettings::default().keymap);
        press(&handle, "N"); // task.create: the row opens, insert mode
        assert!(
            handle.window.global::<KeyboardState>().get_vi_insert(),
            "the flow holds insert mode"
        );
        handle.window.invoke_board_create_committed(0, "x".into());
        assert!(
            !handle.window.global::<KeyboardState>().get_vi_insert(),
            "the commit seam pushes normal mode (apply_outcomes sync)"
        );
        let state = handle.state.load();
        let mut seeded = crate::view_state::ViewState::new();
        seeded.reconcile(&state);
        let expected_stack = seeded.stack_ids(&state)[0];
        assert_eq!(
            commands.try_recv().expect("the create command arrived"),
            StateCommand::CreateTask {
                title: "x".into(),
                stack: expected_stack,
                order: 2,
            }
        );

        // The field that held slint focus unmounted; the next
        // stroke must still reach the resolver (the refocus
        // hand-off): the walk seeds the first card's emphasis.
        press(&handle, "\u{F701}"); // Down (nav.next-item)
        let board = handle.window.get_board_model();
        let emphasized = (0..board.stacks.row_count()).find_map(|column| {
            let tasks = board.stacks.row_data(column).expect("column");
            (0..tasks.tasks.row_count())
                .find(|row| tasks.tasks.row_data(*row).expect("card").emphasis)
                .map(|row| (column, row))
        });
        assert_eq!(
            emphasized,
            Some((0, 0)),
            "the walk delivers after the flow's field unmounted"
        );
    });
}

/// §6 test 7 — the Board chain's generated menu offers the enabled
/// task verbs and the reminder actions (enabled bits over the
/// pages; the snapshot covers the dump).
#[test]
fn board_menu_offers_the_enabled_verbs() {
    use crate::actions::{ActionId, MenuGroup};
    use crate::menu;
    let keymap = UiSettings::default().keymap;
    let chain = [ContextId::Board, ContextId::ViNormal, ContextId::Global];
    let mut rows = menu::root_page(&keymap, &chain, &std::collections::BTreeMap::new());
    for group in MenuGroup::all() {
        rows.extend(menu::group_page(
            &keymap,
            &chain,
            &std::collections::BTreeMap::new(),
            *group,
        ));
    }
    let enabled = |id: ActionId| rows.iter().any(|r| r.action == Some(id) && r.enabled);
    assert!(enabled(ActionId::TaskComplete));
    assert!(enabled(ActionId::TaskCreate));
    assert!(enabled(ActionId::TaskMove));
    assert!(enabled(ActionId::ReminderSnooze));
    assert!(enabled(ActionId::ReminderMute));
    assert!(
        rows.iter().all(|r| r.action != Some(ActionId::MenuNext)),
        "menu cursor rows never appear in a view menu"
    );
}
