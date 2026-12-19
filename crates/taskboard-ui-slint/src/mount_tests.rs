// SPDX-License-Identifier: AGPL-3.0-only

//! The cold-start harness's contract (chunk-5 plan §2/D5): `mount`
//! emits exactly one `taskboard_perf` event carrying the structured
//! field `moment = "first-frame"` — selected by the field, never by
//! message prose. Captured through a handwritten capturing `Layer`
//! over `Registry` (fakes over mocks); no message text is asserted.

use super::*;
use crate::test_platform::on_slint_thread;

/// One mount hand-over's channel-plus-state bundle (lib tests).
type Handover = (
    Arc<ArcSwap<AppState>>,
    broadcast::Receiver<EngineSignal>,
    broadcast::Receiver<SystemEvent>,
    mpsc::Sender<StateCommand>,
    mpsc::Sender<requests::UiRequest>,
    mpsc::Receiver<requests::UiRequest>,
    tokio::sync::watch::Receiver<crate::presentation::DeliveryHealth>,
);

/// The health-free hand-over (tests that exercise the health lane
/// bring their own watch channel; the sender half is the fixture).
type Handover6 = (
    Arc<ArcSwap<AppState>>,
    broadcast::Receiver<EngineSignal>,
    broadcast::Receiver<SystemEvent>,
    mpsc::Sender<StateCommand>,
    mpsc::Sender<requests::UiRequest>,
    mpsc::Receiver<requests::UiRequest>,
);

/// The health-free hand-over: tests that exercise the health lane
/// bring their own watch channel (the sender half is the fixture).
pub(super) fn handover6() -> Handover6 {
    let (commands_tx, _commands_rx) = mpsc::channel(64);
    let (requests_tx, requests_rx) = mpsc::channel(16);
    let (system_tx, system_rx) = broadcast::channel(16);
    let (signals_tx, signals_rx) = broadcast::channel(16);
    drop(system_tx);
    drop(signals_tx);
    (
        Arc::new(ArcSwap::from_pointee(AppState::default())),
        signals_rx,
        system_rx,
        commands_tx,
        requests_tx,
        requests_rx,
    )
}

/// One live task for the connector-episode seam's title resolution.
fn episode_task(id: taskboard_domain::TaskId) -> taskboard_domain::Task {
    taskboard_domain::Task {
        id,
        remote: None,
        label_memberships: std::collections::BTreeMap::new(),
        title: "the resurrected task".to_owned(),
        description: String::new(),
        duedate: None,
        scheduled: None,
        done: None,
        stack: taskboard_domain::StackId::from_uuid(uuid::Uuid::now_v7()),
        order: 0,
        effort: None,
        importance: None,
        urgency: None,
        recur: None,
        kind: taskboard_domain::entities::TaskKind::Standard,
        archived: false,
        deleted: false,
        clocks: taskboard_domain::entities::TaskClocks {
            title: taskboard_domain::entities::BoardClocks::epoch(),
            description: taskboard_domain::entities::BoardClocks::epoch(),
            duedate: taskboard_domain::entities::BoardClocks::epoch(),
            scheduled: taskboard_domain::entities::BoardClocks::epoch(),
            done: taskboard_domain::entities::BoardClocks::epoch(),
            position: taskboard_domain::entities::BoardClocks::epoch(),
            effort: taskboard_domain::entities::BoardClocks::epoch(),
            importance: taskboard_domain::entities::BoardClocks::epoch(),
            urgency: taskboard_domain::entities::BoardClocks::epoch(),
            recur: taskboard_domain::entities::BoardClocks::epoch(),
            kind: taskboard_domain::entities::BoardClocks::epoch(),
            archived: taskboard_domain::entities::BoardClocks::epoch(),
            deleted: taskboard_domain::entities::BoardClocks::epoch(),
        },
        authors: taskboard_domain::entities::TaskAuthors::default(),
        remote_seen: None,
        remote_baseline: None,
    }
}

pub(super) fn handover() -> Handover {
    let (commands_tx, _commands_rx) = mpsc::channel(64);
    let (requests_tx, requests_rx) = mpsc::channel(16);
    let (system_tx, system_rx) = broadcast::channel(16);
    let (signals_tx, signals_rx) = broadcast::channel(16);
    // The delivery-health lane: a detached receiver (its sender
    // dropped) — the health tests bring their own channel.
    let (_health_tx, health_rx) =
        tokio::sync::watch::channel(crate::presentation::DeliveryHealth::default());
    drop(system_tx);
    drop(signals_tx);
    (
        Arc::new(ArcSwap::from_pointee(AppState::default())),
        signals_rx,
        system_rx,
        commands_tx,
        requests_tx,
        requests_rx,
        health_rx,
    )
}

/// The files-sync chip lane (DR-8 chunk 4, D-FH5): a running
/// substrate shows the seeded chip immediately and a pushed chip
/// after one drain pass; the `None` receiver (substrate off) never
/// shows the chip — the golden-stability pin. Typed edges only —
/// the caption is never asserted.
#[test]
fn the_files_sync_chip_drains_and_stays_hidden_without_the_lane() {
    on_slint_thread(|| {
        // The off arm: hidden, and the drain never reports change.
        {
            let (state, signals, system, commands, requests_tx, _requests_rx) = handover6();
            let handle = mount(
                state,
                signals,
                system,
                commands,
                requests_tx,
                UiSettings::default(),
                {
                    let (_tx, health) =
                        tokio::sync::watch::channel(crate::presentation::DeliveryHealth::default());
                    health
                },
                crate::detached_audio_posture(),
                None,
            )
            .expect("mount succeeds on the null platform");
            assert!(!handle.window.get_files_sync_visible());
            assert!(!handle.drain_files_sync());
            assert!(!handle.window.get_files_sync_visible());
        }
        // The on arm: seeded visible, then a pushed chip drains.
        let (state, signals, system, commands, requests_tx, _requests_rx, health_rx) = handover();
        let (chip_tx, chip_rx) =
            tokio::sync::watch::channel(crate::presentation::FilesSyncChip::default());
        let handle = mount(
            state,
            signals,
            system,
            commands,
            requests_tx,
            UiSettings::default(),
            health_rx,
            crate::detached_audio_posture(),
            Some(chip_rx),
        )
        .expect("mount succeeds on the null platform");
        assert!(handle.window.get_files_sync_visible(), "the seed paints");
        assert_eq!(
            handle.window.get_files_sync_state(),
            crate::FilesSyncChipState::Ok
        );
        chip_tx
            .send(crate::presentation::FilesSyncChip {
                state: crate::presentation::FilesSyncChipState::Forked,
                board_states: std::collections::BTreeMap::new(),
            })
            .expect("watch send");
        assert!(handle.drain_files_sync());
        assert!(
            !handle.drain_files_sync(),
            "a drained snapshot is seen: the next tick repaints nothing"
        );
        assert!(handle.window.get_files_sync_visible());
        assert_eq!(
            handle.window.get_files_sync_state(),
            crate::FilesSyncChipState::Forked
        );
    });
}

/// The connector-episode seam replays the tick-tail's *notice* half
/// (stage-1 plan D1, issue #860): `record_system_event` mints the
/// `Notice` but paints nothing; without the seam's own
/// `push_notice`, `refresh`'s unchanged early-return (the #463
/// guard) leaves the minted notice unpainted forever. Clock
/// classification: single-read capture (`testing_strategy.org`
/// §6.1) — the notice's `until` is minted inside the call from the
/// wall clock; the assert reads the painted flag in the same
/// instant, so no fixture anchoring or clock freeze applies.
#[test]
fn the_connector_episode_seam_surfaces_the_resurrect_notice() {
    on_slint_thread(|| {
        let (state, signals, system, commands, requests_tx, _requests_rx, health_rx) = handover();
        let handle = mount(
            state.clone(),
            signals,
            system,
            commands,
            requests_tx,
            UiSettings::default(),
            health_rx,
            crate::detached_audio_posture(),
            None,
        )
        .expect("mount succeeds on the null platform");
        let task_id = taskboard_domain::TaskId::from_uuid(uuid::Uuid::now_v7());
        let mut app = taskboard_domain::AppState::default();
        app.tasks.insert(task_id, episode_task(task_id));
        state.store(Arc::new(app));
        handle.observe_connector_episode(&taskboard_domain::SystemEvent::TaskResurrected(task_id));
        assert!(
            handle.window().get_notice_visible(),
            "the resurrect notice paints through the seam"
        );
    });
}

/// US-5/AC-3 (cross-surface friction plan D-6, #763): the stale
/// one-shot reconciliation — flow-owned one-shots die with their
/// level. The recur editor armed over a subject, foreign-settled,
/// retired: the adapter's `recur_edit_target` is `None` (the
/// structural fact), never a stale target the next funnel could
/// mis-route.
#[test]
fn us5_ac3_stale_one_shot_clears_at_flow_end() {
    on_slint_thread(|| {
        let (state, signals, system, commands, requests_tx, _requests_rx, health_rx) = handover();
        let handle = mount(
            state.clone(),
            signals,
            system,
            commands,
            requests_tx,
            UiSettings::default(),
            health_rx,
            crate::detached_audio_posture(),
            None,
        )
        .expect("mount succeeds on the null platform");
        let task_id = taskboard_domain::TaskId::from_uuid(uuid::Uuid::now_v7());
        let mut app = taskboard_domain::AppState::default();
        let mut task = episode_task(task_id);
        task.recur = Some(taskboard_domain::RecurRule {
            series: taskboard_domain::ids::SeriesId::from_uuid(uuid::Uuid::from_u128(11)),
            anchor: chrono::NaiveDate::from_ymd_opt(2026, 11, 2).expect("fixture date"),
            pattern: taskboard_domain::RecurPattern::Daily {
                every: taskboard_domain::EveryDays::new(2).expect("valid interval"),
            },
            bound: taskboard_domain::RecurBound::None,
            continued_from: None,
            paused_until: None,
            pause_span: None,
        });
        app.tasks.insert(task_id, task);
        state.store(Arc::new(app));
        handle.set_focused_entities(Some(task_id), None);
        // The real subject path: TaskEdit routes Activate, which
        // opens the detail over the focused task.
        handle
            .adapter
            .borrow_mut()
            .route(handle.window(), crate::actions::ActionId::TaskEdit);
        // The recur editor arms over the subject (the opener sets
        // the flow level and the flow-owned one-shot).
        handle
            .adapter
            .borrow_mut()
            .route(handle.window(), crate::actions::ActionId::SeriesEdit);
        assert!(
            handle.adapter.borrow().test_recur_edit_target().is_some(),
            "the editor armed with its one-shot target"
        );
        // The foreign settle: the leaving effect folds the flow
        // (the settle law) and the level retires.
        handle
            .adapter
            .borrow_mut()
            .route(handle.window(), crate::actions::ActionId::NavFocusBoard);
        assert!(
            handle.adapter.borrow().test_recur_edit_target().is_none(),
            "the flow-owned one-shot died with its level"
        );
    });
}

/// US-2/AC-3 (cross-surface friction plan D-3, #832): the
/// subjectless conversion arms surface the typed refusal — the
/// status notice arms (the structural fact, never text) and no
/// strip flag flips. The kiosk guard keeps the dispatch
/// structurally inert on the appliance (code guard; the origin's
/// R-2 records no kiosk leg).
#[test]
fn us2_ac3_subjectless_convert_surfaces_no_target() {
    on_slint_thread(|| {
        let (state, signals, system, commands, requests_tx, _requests_rx, health_rx) = handover();
        let handle = mount(
            state,
            signals,
            system,
            commands,
            requests_tx,
            UiSettings::default(),
            health_rx,
            crate::detached_audio_posture(),
            None,
        )
        .expect("mount succeeds on the null platform");
        handle
            .adapter
            .borrow_mut()
            .route(handle.window(), crate::actions::ActionId::HabitConvertArm);
        assert!(
            handle.adapter.borrow().test_notice_armed(),
            "the habit twin surfaces the typed refusal"
        );
        assert_eq!(
            handle.adapter.borrow().test_habit_convert_armed(),
            None,
            "no strip arms without a focus fact"
        );
        handle
            .adapter
            .borrow_mut()
            .route(handle.window(), crate::actions::ActionId::SeriesConvertArm);
        assert!(
            handle.adapter.borrow().test_notice_armed(),
            "the series twin surfaces the typed refusal"
        );
        assert!(
            !handle.adapter.borrow().test_series_confirm_armed(),
            "no confirm strip arms without a subject"
        );
    });
}

/// The delivery-health lane (round-3 chunk 7, D31): a degraded
/// snapshot pushed on the watch surfaces as the visible chip after
/// one drain pass; a later success clears it. Typed edges only —
/// the chip text is never asserted.
#[test]
fn the_repaint_driver_refreshes_on_health_change() {
    on_slint_thread(|| {
        let (state, signals, system, commands, requests_tx, _requests_rx) = handover6();
        let (health_tx, health_rx) =
            tokio::sync::watch::channel(crate::presentation::DeliveryHealth::default());
        let handle = mount(
            state,
            signals,
            system,
            commands,
            requests_tx,
            UiSettings::default(),
            health_rx,
            crate::detached_audio_posture(),
            None,
        )
        .expect("mount succeeds on the null platform");
        // The healthy default: the chip is absent after the mount
        // refresh.
        assert!(!handle.window.get_delivery_chip_visible());
        let now = chrono::Utc::now();
        let degraded = crate::presentation::DeliveryHealth {
            last_attempt: Some(now),
            last_failure: Some(now),
            ..crate::presentation::DeliveryHealth::default()
        };
        health_tx.send(degraded.clone()).expect("watch send");
        assert!(handle.drain_delivery_health());
        handle.refresh();
        assert!(handle.window.get_delivery_chip_visible());
        assert_ne!(handle.window.get_delivery_chip(), "");
        // Strictly better delivery clears the surface.
        let cleared = crate::presentation::DeliveryHealth {
            last_success: Some(now + chrono::TimeDelta::seconds(1)),
            ..degraded
        };
        health_tx.send(cleared).expect("watch send");
        assert!(handle.drain_delivery_health());
        handle.refresh();
        assert!(!handle.window.get_delivery_chip_visible());
    });
}

/// The dispatch acceptance line: a valid scale reaches
/// `Theme.base-scale` via the generated `Global` setter.
#[test]
fn mount_pushes_the_configured_scale_into_the_theme() {
    on_slint_thread(|| {
        let (state, signals, system, commands, requests_tx, _requests_rx, health) = handover();
        let handle = mount(
            state,
            signals,
            system,
            commands,
            requests_tx,
            UiSettings {
                scale: UiScale::new(2.0).expect("valid"),
                ..UiSettings::default()
            },
            health,
            crate::detached_audio_posture(),
            None,
        )
        .expect("mount succeeds on the null platform");
        let base_scale = handle.window.global::<Theme>().get_base_scale();
        assert_eq!(base_scale, 2.0);
    });
}

#[test]
fn mount_defaults_the_theme_scale_to_one() {
    on_slint_thread(|| {
        let (state, signals, system, commands, requests_tx, _requests_rx, health) = handover();
        let handle = mount(
            state,
            signals,
            system,
            commands,
            requests_tx,
            UiSettings::default(),
            health,
            crate::detached_audio_posture(),
            None,
        )
        .expect("mount succeeds on the null platform");
        assert_eq!(handle.window.global::<Theme>().get_base_scale(), 1.0);
    });
}

/// The D17 width push round-trip: a width reported through the
/// window callback lands as the mapped breakpoint on the
/// `Responsive` global; the null platform's 0×0 keeps the default.
#[test]
fn width_push_maps_the_breakpoint() {
    on_slint_thread(|| {
        let (state, signals, system, commands, requests_tx, _requests_rx, health) = handover();
        let handle = mount(
            state,
            signals,
            system,
            commands,
            requests_tx,
            UiSettings::default(),
            health,
            crate::detached_audio_posture(),
            None,
        )
        .expect("mount succeeds on the null platform");
        let responsive = handle.window.global::<Responsive>();
        assert_eq!(responsive.get_current_breakpoint(), Breakpoint::Regular);

        handle.window.invoke_window_width_changed(600.0);
        assert_eq!(responsive.get_current_breakpoint(), Breakpoint::Compact);
        handle.window.invoke_window_width_changed(1000.0);
        assert_eq!(responsive.get_current_breakpoint(), Breakpoint::Regular);
        handle.window.invoke_window_width_changed(2000.0);
        assert_eq!(responsive.get_current_breakpoint(), Breakpoint::Expansive);
        handle.window.invoke_window_width_changed(0.0);
        assert_eq!(
            responsive.get_current_breakpoint(),
            Breakpoint::Regular,
            "no-measurement widths fall back to the default breakpoint"
        );
    });
}

/// A waiting-alarm state: one alarm-insistent adhoc alarm, fired
/// and delivered one wall-minute before `now`.
fn awaiting_alarm_state(state: &Arc<ArcSwap<AppState>>) -> taskboard_domain::AdhocAlarmId {
    use taskboard_domain::{AdhocAlarm, AdhocAlarmId, Insistence, ReminderDelivery, ReminderRef};
    let id = AdhocAlarmId::from_uuid(uuid::Uuid::now_v7());
    let fire = chrono::Utc::now() - chrono::TimeDelta::minutes(1);
    let mut next = Arc::unwrap_or_clone(state.load_full());
    next.reminders.alarms.insert(
        id,
        AdhocAlarm {
            insistence: Insistence::Alarm,
            id,
            label: "tea".to_owned(),
            fire_at: fire,
            created_at: fire - chrono::TimeDelta::hours(1),
        },
    );
    next.reminders.deliveries.insert(ReminderDelivery {
        reminder: ReminderRef::Adhoc(id),
        occurrence: fire,
        delivered_at: fire,
    });
    state.store(Arc::new(next));
    id
}

/// US-2/S4 (AC-3, #1698): the alarm window's Snooze routes the
/// PUBLISHED setting's hop — the pass mirrors
/// `settings.alarm_window_snooze_mins` into the lanes, the verb reads
/// the lane at click time, so a committed 15-minute setting lands in
/// the `SnoozeReminder` payload without rebuilding the window.
#[test]
fn us2_s4_the_alarm_window_snooze_honors_the_published_setting() {
    on_slint_thread(|| {
        let (state, signals, system, _commands, requests_tx, _requests_rx, health) = handover();
        let (tx, mut rx) = tokio::sync::mpsc::channel(64);
        let handle = mount(
            Arc::clone(&state),
            signals,
            system,
            tx,
            requests_tx,
            UiSettings::default(),
            health,
            crate::detached_audio_posture(),
            None,
        )
        .expect("mount succeeds on the null platform");
        let lanes = handle.alarm.as_ref().expect("desktop lanes").clone();
        awaiting_alarm_state(&state);
        // The published world carries the configured 15-minute hop.
        let configured = taskboard_domain::AlarmSnoozeMinutes::new(15).expect("in range");
        {
            let mut next = Arc::unwrap_or_clone(state.load_full());
            next.settings.alarm_window_snooze_mins = configured;
            state.store(Arc::new(next));
        }
        run_alarm_pass(&lanes, &state, false);
        let rows = lanes.rows.borrow().clone();
        let window = lanes.window.borrow();
        let window = window.as_ref().expect("the window built");
        window.invoke_snooze(window.get_selected_row());
        let expected = taskboard_domain::StateCommand::SnoozeReminder {
            reminder: rows[0].reminder,
            occurrence: rows[0].occurrence,
            postpone: chrono::TimeDelta::try_minutes(15).unwrap(),
        };
        assert_eq!(
            rx.try_recv().expect("the click command arrived"),
            expected,
            "the snooze button routes the published setting's hop"
        );
        // Click ≡ key: the standard preset's `s` chord routes the exact
        // same configured postpone.
        assert!(
            window.invoke_intercept_key("s".into(), slint::language::KeyboardModifiers::default()),
            "the snooze key is consumed on the alarm window"
        );
        assert_eq!(
            rx.try_recv().expect("the key command arrived"),
            expected,
            "the snooze key routes the published setting's hop"
        );
    });
}

/// DR-3/4 (D-I9.2): the desktop mount carries the alarm lanes; the
/// kiosk profile gets none of it (the banner-only fence, R3.5.3).
#[test]
fn the_alarm_lanes_mount_iff_not_kiosk() {
    on_slint_thread(|| {
        let (state, signals, system, commands, requests_tx, _requests_rx, health) = handover();
        let handle = mount(
            state,
            signals,
            system,
            commands,
            requests_tx,
            UiSettings::default(),
            health,
            crate::detached_audio_posture(),
            None,
        )
        .expect("mount succeeds on the null platform");
        assert!(handle.alarm.is_some(), "the desktop mount has lanes");

        let (state, signals, system, commands, requests_tx, _requests_rx, health) = handover();
        let handle = mount(
            state,
            signals,
            system,
            commands,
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
        assert!(handle.alarm.is_none(), "the kiosk mount has no lanes");
    });
}

/// The pass over a non-empty awaiting set: the window opens with
/// the row model pushed; over an empty set it closes. Both on the
/// testing backend (the `ProbeWindow` precedent), structural only.
/// T-22 (#805) US-5/S2: the keyboard route fires the SAME
/// callbacks the buttons invoke — the routed command is
/// structurally the button's (the shared
/// `presentation::alarm_command` constructor), and the selection
/// walk targets the selected row.
#[test]
fn us5_s2_the_alarm_window_keyboard_walk_selects_and_dismisses() {
    on_slint_thread(|| {
        let (state, signals, system, _commands, requests_tx, _requests_rx, health) = handover();
        let (tx, mut rx) = tokio::sync::mpsc::channel(64);
        let handle = mount(
            Arc::clone(&state),
            signals,
            system,
            tx,
            requests_tx,
            UiSettings::default(),
            health,
            crate::detached_audio_posture(),
            None,
        )
        .expect("mount succeeds on the null platform");
        let lanes = handle.alarm.as_ref().expect("desktop lanes").clone();
        awaiting_alarm_state(&state);
        awaiting_alarm_state(&state);
        run_alarm_pass(&lanes, &state, false);
        let rows = lanes.rows.borrow().clone();
        assert_eq!(rows.len(), 2, "two awaiting rows");
        let window = lanes.window.borrow();
        let window = window.as_ref().expect("the window built");
        assert_eq!(window.get_selected_row(), 0, "the first row pre-selected");

        // The walk: dismiss over the pre-selected row routes the
        // row-0 dismiss command.
        window.invoke_dismiss(window.get_selected_row());
        let drained = vec![rx.try_recv().expect("the command arrived")];
        assert_eq!(
            drained.as_slice(),
            [taskboard_domain::StateCommand::DismissReminder {
                reminder: rows[0].reminder,
                occurrence: rows[0].occurrence,
            }],
            "click ≡ key: the routed command is the button's"
        );
        // Walk down, dismiss the second row.
        window.set_selected_row(1);
        window.invoke_dismiss(window.get_selected_row());
        let drained = vec![rx.try_recv().expect("the command arrived")];
        assert_eq!(
            drained.as_slice(),
            [taskboard_domain::StateCommand::DismissReminder {
                reminder: rows[1].reminder,
                occurrence: rows[1].occurrence,
            }],
            "the walk targets the selected row"
        );
    });
}

/// T-22 (#805) US-6/S3: the snooze and cancel keys route the
/// button commands over the selected row.
#[test]
fn us6_s3_the_alarm_window_keys_snooze_and_cancel() {
    on_slint_thread(|| {
        let (state, signals, system, _commands, requests_tx, _requests_rx, health) = handover();
        let (tx, mut rx) = tokio::sync::mpsc::channel(64);
        let handle = mount(
            Arc::clone(&state),
            signals,
            system,
            tx,
            requests_tx,
            UiSettings::default(),
            health,
            crate::detached_audio_posture(),
            None,
        )
        .expect("mount succeeds on the null platform");
        let lanes = handle.alarm.as_ref().expect("desktop lanes").clone();
        awaiting_alarm_state(&state);
        run_alarm_pass(&lanes, &state, false);
        let rows = lanes.rows.borrow().clone();
        let window = lanes.window.borrow();
        let window = window.as_ref().expect("the window built");
        window.invoke_snooze(window.get_selected_row());
        let drained = vec![rx.try_recv().expect("the command arrived")];
        assert_eq!(
            drained.as_slice(),
            [taskboard_domain::StateCommand::SnoozeReminder {
                reminder: rows[0].reminder,
                occurrence: rows[0].occurrence,
                postpone: crate::presentation::ALARM_WINDOW_SNOOZE,
            }],
        );
        window.invoke_cancel(window.get_selected_row());
        let drained = vec![rx.try_recv().expect("the command arrived")];
        assert_eq!(
            drained.as_slice(),
            [taskboard_domain::StateCommand::CancelAdhocAlarm {
                alarm: rows[0].alarm.expect("the alarm-anchored row's target"),
            }],
        );
    });
}

#[test]
fn the_alarm_pass_opens_and_pushes_rows_and_closes() {
    on_slint_thread(|| {
        let (state, signals, system, commands, requests_tx, _requests_rx, health) = handover();
        let handle = mount(
            Arc::clone(&state),
            signals,
            system,
            commands,
            requests_tx,
            UiSettings::default(),
            health,
            crate::detached_audio_posture(),
            None,
        )
        .expect("mount succeeds on the null platform");
        let lanes = handle.alarm.as_ref().expect("desktop lanes").clone();

        // Empty state: the pass runs and no window even exists yet
        // (the lazy build grows nothing while idle).
        run_alarm_pass(&lanes, &state, false);
        assert!(lanes.window.borrow().is_none());

        // An awaiting alarm: the window builds, opens, and the row
        // model carries the row.
        awaiting_alarm_state(&state);
        run_alarm_pass(&lanes, &state, false);
        let (visible, rows) = {
            let held = lanes.window.borrow();
            let window = held.as_ref().expect("the window built");
            (
                window.window().is_visible(),
                slint::Model::row_count(&window.get_rows()),
            )
        };
        assert!(visible, "open iff the set is non-empty");
        assert_eq!(rows, 1);

        // A second pass over the same set: still open (idempotent).
        run_alarm_pass(&lanes, &state, false);
        assert!(
            lanes
                .window
                .borrow()
                .as_ref()
                .is_some_and(|w| w.window().is_visible()),
            "the pass keeps the window"
        );

        // Drained: closed and torn down again.
        state.store(Arc::new(AppState::default()));
        run_alarm_pass(&lanes, &state, false);
        assert!(
            lanes.window.borrow().is_none(),
            "a drained set tears the window down"
        );
    });
}

/// Theme init is a window-construction step (§3.1): mount produces
/// a window instance that `run()` will show — still hidden here
/// (the event loop never ran).
#[test]
fn mount_produces_a_hidden_window_instance() {
    on_slint_thread(|| {
        let (state, signals, system, commands, requests_tx, _requests_rx, health) = handover();
        let handle = mount(
            state,
            signals,
            system,
            commands,
            requests_tx,
            UiSettings::default(),
            health,
            crate::detached_audio_posture(),
            None,
        )
        .expect("mount succeeds on the null platform");
        assert!(!handle.window.window().is_visible());
    });
}

/// K13: the default hand-over carries no rotation and the mount
/// shape is unchanged — the desktop is structurally inert (no
/// rotation state, no armed timer; the timer's firing itself is
/// exercised end-to-end by the journeys, whose mock clock is the
/// lowest layer that owns slint-timer behaviour).
#[test]
fn mount_without_rotation_arms_nothing() {
    assert!(
        UiSettings::default().kiosk_rotation.is_none(),
        "the default hand-over is no rotation"
    );
    on_slint_thread(|| {
        let (state, signals, system, commands, requests_tx, _requests_rx, health) = handover();
        let handle = mount(
            state,
            signals,
            system,
            commands,
            requests_tx,
            UiSettings::default(),
            health,
            crate::detached_audio_posture(),
            None,
        )
        .expect("mount succeeds on the null platform");
        assert!(!handle.window.window().is_fullscreen());
    });
}

/// The kiosk window profile (Q5): mount applies fullscreen to the
/// shared desktop window when the flag is handed over.
#[test]
fn mount_applies_the_kiosk_fullscreen_profile() {
    on_slint_thread(|| {
        let (state, signals, system, commands, requests_tx, _requests_rx, health) = handover();
        let handle = mount(
            state,
            signals,
            system,
            commands,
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
        assert!(handle.window.window().is_fullscreen());
    });
}

/// The load path (round-1 D16, review trap f): widths in
/// `UiSettings` land in the view state at mount, before the first
/// refresh — and seeding alone never emits a request (the lane
/// carries *changes* only).
#[test]
fn mount_applies_seeded_widths_before_first_refresh() {
    on_slint_thread(|| {
        let board = taskboard_domain::BoardId::from_uuid(uuid::Uuid::from_u128(0x1001));
        let stack = taskboard_domain::StackId::from_uuid(uuid::Uuid::from_u128(0x2001));
        let mut state = taskboard_domain::AppState::default();
        state.boards.insert(
            board,
            taskboard_domain::Board {
                id: board,
                remote: None,
                title: "b".to_owned(),
                color: taskboard_domain::Color::new(""),
                archived: false,
                deleted: false,
                clocks: taskboard_domain::BoardClocks {
                    title: taskboard_domain::BoardClocks::epoch(),
                    color: taskboard_domain::BoardClocks::epoch(),
                    archived: taskboard_domain::BoardClocks::epoch(),
                    deleted: taskboard_domain::BoardClocks::epoch(),
                },
                authors: taskboard_domain::entities::BoardAuthors::default(),
                remote_seen: None,
            },
        );
        state.stacks.insert(
            stack,
            taskboard_domain::Stack {
                id: stack,
                remote: None,
                board,
                title: "s".to_owned(),
                order: 0,
                archived: false,
                deleted: false,
                clocks: taskboard_domain::StackClocks {
                    title: taskboard_domain::BoardClocks::epoch(),
                    order: taskboard_domain::BoardClocks::epoch(),
                    deleted: taskboard_domain::BoardClocks::epoch(),
                },
                authors: taskboard_domain::entities::StackAuthors::default(),
                remote_seen: None,
            },
        );
        let (commands_tx, _commands_rx) = mpsc::channel(16);
        let (requests_tx, mut requests_rx) = mpsc::channel(16);
        let (_health_tx, health) =
            tokio::sync::watch::channel(crate::presentation::DeliveryHealth::default());
        let handle = mount(
            Arc::new(ArcSwap::from_pointee(state)),
            {
                let (_tx, rx) = broadcast::channel(4);
                rx
            },
            {
                let (_tx, rx) = broadcast::channel(4);
                rx
            },
            commands_tx,
            requests_tx,
            UiSettings {
                stack_widths: BTreeMap::from([(
                    uuid::Uuid::from_u128(0x1001),
                    BTreeMap::from([(uuid::Uuid::from_u128(0x2001), 240u32)]),
                )]),
                ..UiSettings::default()
            },
            health,
            crate::detached_audio_posture(),
            None,
        )
        .expect("mount succeeds on the null platform");
        let seeded = handle.adapter.borrow().view_state.stack_width(board, stack);
        assert_eq!(
            seeded,
            Some(240),
            "the seeded width is live before any interaction"
        );
        assert!(
            requests_rx.try_recv().is_err(),
            "seeding alone never emits a persistence request"
        );
    });
}

/// The flag defaults off and the guarded application is a no-op:
/// the desktop mount stays windowed (covers both the `Default`
/// arm and the guard's off-path in one observable behavior).
#[test]
fn mount_without_the_kiosk_flag_stays_windowed() {
    on_slint_thread(|| {
        let (state, signals, system, commands, requests_tx, _requests_rx, health) = handover();
        let handle = mount(
            state,
            signals,
            system,
            commands,
            requests_tx,
            UiSettings::default(),
            health,
            crate::detached_audio_posture(),
            None,
        )
        .expect("mount succeeds on the null platform");
        assert!(!handle.window.window().is_fullscreen());
    });
}

/// The minted geometry for the #412 mount tests.
fn geometry(x: i64, y: i64, w: u32, h: u32) -> crate::geometry::WindowGeometry {
    crate::geometry::WindowGeometry::new(x, y, i64::from(w), i64::from(h)).expect("sane test rect")
}

/// The adapter's recorded placement (the #412 restore read; the
/// WM role the adapter plays on the null platform).
fn recorded() -> (Option<slint::PhysicalPosition>, slint::PhysicalSize) {
    use slint::platform::WindowAdapter as _;
    let adapter = crate::test_platform::window_adapter().expect("the mounted adapter");
    (adapter.position(), adapter.size())
}

/// T3 — the capture: a sane live geometry becomes exactly one
/// `WindowGeometryChanged` with the minted values; an unchanged
/// re-sample requests nothing; the degenerate fresh-mount 0×0 is
/// silently skipped; every guard state (maximized/minimized/
/// fullscreen) suppresses; a position-only change requests again
/// (moves persist too).
#[test]
fn the_capture_emits_exactly_the_changed_snapshots() {
    on_slint_thread(|| {
        let (state, signals, system, commands, requests_tx, mut requests_rx, health) = handover();
        let handle = mount(
            state,
            signals,
            system,
            commands,
            requests_tx,
            UiSettings::default(),
            health,
            crate::detached_audio_posture(),
            None,
        )
        .expect("mount succeeds on the null platform");
        let drain = |requests_rx: &mut mpsc::Receiver<requests::UiRequest>| {
            let mut found = Vec::new();
            while let Ok(request) = requests_rx.try_recv() {
                found.push(request);
            }
            found
        };

        // The fresh mount's default 0×0: the mint refuses —
        // silently, no request.
        handle.capture_window_geometry();
        assert!(
            drain(&mut requests_rx).is_empty(),
            "a degenerate snapshot is never emitted"
        );

        // A sane live geometry (the test plays the WM through the
        // public paths): exactly one request with the minted
        // values.
        handle
            .window()
            .window()
            .set_position(slint::WindowPosition::Physical(
                slint::PhysicalPosition::new(-1920, 0),
            ));
        handle
            .window()
            .window()
            .set_size(slint::WindowSize::Physical(slint::PhysicalSize::new(
                1366, 768,
            )));
        handle.capture_window_geometry();
        let captured: Vec<_> = drain(&mut requests_rx)
            .into_iter()
            .map(|request| match request {
                requests::UiRequest::WindowGeometryChanged { geometry } => geometry,
                other => panic!("typed outcome expected, got {other:?}"),
            })
            .collect();
        assert_eq!(captured, vec![geometry(-1920, 0, 1366, 768)]);

        // An unchanged re-sample dedupes to nothing.
        handle.capture_window_geometry();
        assert!(drain(&mut requests_rx).is_empty(), "no request, no change");

        // Guard states suppress the sample.
        handle.window().window().set_maximized(true);
        handle.capture_window_geometry();
        assert!(
            drain(&mut requests_rx).is_empty(),
            "maximized is never sampled"
        );
        handle.window().window().set_maximized(false);
        handle.window().window().set_minimized(true);
        handle.capture_window_geometry();
        assert!(
            drain(&mut requests_rx).is_empty(),
            "minimized is never sampled"
        );
        handle.window().window().set_minimized(false);
        handle.window().window().set_fullscreen(true);
        handle.capture_window_geometry();
        assert!(
            drain(&mut requests_rx).is_empty(),
            "fullscreen is never sampled"
        );
        handle.window().window().set_fullscreen(false);

        // A position-only change requests again.
        handle
            .window()
            .window()
            .set_position(slint::WindowPosition::Physical(
                slint::PhysicalPosition::new(100, 200),
            ));
        handle.capture_window_geometry();
        let captured: Vec<_> = drain(&mut requests_rx)
            .into_iter()
            .map(|request| match request {
                requests::UiRequest::WindowGeometryChanged { geometry } => geometry,
                other => panic!("typed outcome expected, got {other:?}"),
            })
            .collect();
        assert_eq!(captured, vec![geometry(100, 200, 1366, 768)]);
    });
}

/// T3, capture side of D6 — a kiosk hand-over never samples, even
/// with a sane live geometry on the window.
#[test]
fn the_kiosk_capture_never_samples() {
    on_slint_thread(|| {
        let (state, signals, system, commands, requests_tx, mut requests_rx, health) = handover();
        let handle = mount(
            state,
            signals,
            system,
            commands,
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
        handle
            .window()
            .window()
            .set_position(slint::WindowPosition::Physical(
                slint::PhysicalPosition::new(10, 10),
            ));
        handle
            .window()
            .window()
            .set_size(slint::WindowSize::Physical(slint::PhysicalSize::new(
                1366, 768,
            )));
        handle.capture_window_geometry();
        assert!(
            requests_rx.try_recv().is_err(),
            "the appliance never sends a geometry request"
        );
    });
}

/// T4 — the restore: a desktop hand-over with a stored geometry
/// lands the recorded position/size verbatim (no winit window on
/// this platform ⇒ the clamp is the pinned identity fallback);
/// `None` records nothing.
#[test]
fn the_desktop_mount_restores_the_stored_geometry() {
    on_slint_thread(|| {
        let stored = geometry(-1920, 0, 1366, 768);
        let (state, signals, system, commands, requests_tx, _requests_rx, health) = handover();
        let handle = mount(
            state,
            signals,
            system,
            commands,
            requests_tx,
            UiSettings {
                window_geometry: Some(stored),
                ..UiSettings::default()
            },
            health,
            crate::detached_audio_posture(),
            None,
        )
        .expect("mount succeeds on the null platform");
        let (position, size) = recorded();
        assert_eq!(position, Some(slint::PhysicalPosition::new(-1920, 0)));
        assert_eq!(size, slint::PhysicalSize::new(1366, 768));
        drop(handle);

        // The `None` hand-over: nothing recorded, defaults stand.
        let (state, signals, system, commands, requests_tx, _requests_rx, health) = handover();
        let handle = mount(
            state,
            signals,
            system,
            commands,
            requests_tx,
            UiSettings::default(),
            health,
            crate::detached_audio_posture(),
            None,
        )
        .expect("mount succeeds on the null platform");
        let (position, size) = recorded();
        assert_eq!(position, None, "no stored geometry, no placement");
        assert_eq!(size, slint::PhysicalSize::new(0, 0));
        let _ = handle;
    });
}

/// T4, the structural kiosk bypass (D6): a kiosk hand-over with a
/// stored geometry opens fullscreen AND records no placement —
/// one window cannot take both paths.
#[test]
fn the_kiosk_mount_never_restores_geometry() {
    on_slint_thread(|| {
        let stored = geometry(-1920, 0, 1366, 768);
        let (state, signals, system, commands, requests_tx, _requests_rx, health) = handover();
        let handle = mount(
            state,
            signals,
            system,
            commands,
            requests_tx,
            UiSettings {
                kiosk: true,
                window_geometry: Some(stored),
                ..UiSettings::default()
            },
            health,
            crate::detached_audio_posture(),
            None,
        )
        .expect("mount succeeds on the null platform");
        assert!(handle.window().window().is_fullscreen());
        let (position, size) = recorded();
        assert_eq!(position, None, "fullscreen owns the placement");
        assert_eq!(
            size,
            slint::PhysicalSize::new(0, 0),
            "fullscreen owns the size"
        );
    });
}

/// T9 — the journey pin at the typed seam (#412): the stored
/// geometry reopens at mount (the restore half), a mid-session
/// move emits the exact request (the persist half); the restart
/// itself is out of a test's reach — the config file is the join
/// (pinned app-side by the round-trip and overlay tests).
#[test]
fn the_geometry_journey_restores_then_persists_a_move() {
    on_slint_thread(|| {
        let stored = geometry(-100, -50, 1280, 720);
        let (state, signals, system, commands, requests_tx, mut requests_rx, health) = handover();
        let handle = mount(
            state,
            signals,
            system,
            commands,
            requests_tx,
            UiSettings {
                window_geometry: Some(stored),
                ..UiSettings::default()
            },
            health,
            crate::detached_audio_posture(),
            None,
        )
        .expect("mount succeeds on the null platform");
        // The restart half: the window reopened where it was left.
        let (position, size) = recorded();
        assert_eq!(position, Some(slint::PhysicalPosition::new(-100, -50)));
        assert_eq!(size, slint::PhysicalSize::new(1280, 720));

        // The session half: the user moves the window, the tick
        // tail's capture emits the exact snapshot.
        handle
            .window()
            .window()
            .set_position(slint::WindowPosition::Physical(
                slint::PhysicalPosition::new(500, 300),
            ));
        handle.capture_window_geometry();
        let request = requests_rx.try_recv().expect("the move was captured");
        let requests::UiRequest::WindowGeometryChanged { geometry: moved } = request else {
            panic!("typed outcome expected, got {request:?}");
        };
        assert_eq!(moved, geometry(500, 300, 1280, 720));
        assert!(requests_rx.try_recv().is_err(), "nothing else emitted");
    });
}

/// The alarm placement restore's pass legs (#1321, US-56/S3): the
/// stored placement's apply-once latch consumes at the first mount
/// (a later pass never re-teleports a dragged window), and the
/// hide-leg capture stays inert on the null platform (no winit
/// placement channel — the typed skip, never a bogus persist). The
/// apply/capture mechanics ride the fake-driven probe suite
/// (`tests/probes/alarm_window_placement_tests.rs`).
#[test]
fn the_alarm_pass_consumes_the_placement_latch_once_and_the_null_platform_stays_inert() {
    on_slint_thread(|| {
        let (state, signals, system, commands, requests_tx, mut requests_rx, health) = handover();
        let handle = mount(
            Arc::clone(&state),
            signals,
            system,
            commands,
            requests_tx,
            UiSettings {
                alarm_window_placement: crate::alarms::AlarmPlacement::try_new(-300.0, 120.0),
                ..UiSettings::default()
            },
            health,
            crate::detached_audio_posture(),
            None,
        )
        .expect("mount succeeds on the null platform");
        let lanes = handle.alarm.as_ref().expect("desktop lanes").clone();
        assert!(!lanes.placement_sent.get(), "the latch arms unconsumed");

        // The first non-empty pass builds the window: the restore
        // arm consumed the latch (the apply itself is structurally
        // inert here — the null platform has no placement channel).
        awaiting_alarm_state(&state);
        run_alarm_pass(&lanes, &state, false);
        assert!(
            lanes.placement_sent.get(),
            "the first mount consumed the latch"
        );
        // A reuse pass: apply-once — no second consume, no panic.
        run_alarm_pass(&lanes, &state, false);
        assert!(lanes.placement_sent.get());

        // Drained: the hide leg runs its capture, which skips typed
        // (no placement channel — nothing persists).
        state.store(Arc::new(AppState::default()));
        run_alarm_pass(&lanes, &state, false);
        assert!(
            requests_rx.try_recv().is_err(),
            "no placement channel: the capture skips typed"
        );
    });
}
