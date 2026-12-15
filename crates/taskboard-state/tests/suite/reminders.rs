// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reminder-tick routing suite (R-series): the engine's fourth select!
//! arm — fire, at-most-once, snooze re-fire, drain silence, closed
//! notifier, storage-failure-fires-nothing, quiet tick, the auto-advance
//! guard, and mute routing.
//!
//! Routing + timing only; the firing *semantics* are pinned in the
//! domain's pure suite. Every test runs on a paused runtime. The
//! injected clock — which decides *what* fires — moves only through the
//! lockstep helper; the poll helpers advance tokio time (which decides
//! *when* the arm wakes) in 1 ms turns, just enough to let
//! already-triggered work land. The arm uses the timer wheel, so the
//! suite is Miri-gated (the existing suites' "Miri-clean, no timers"
//! claim is untouched: their helpers all spawn with reminders disabled).

use std::sync::Arc;
use std::time::Duration;

use taskboard_domain::NotifierMessage;
use taskboard_domain::ReminderKind;
use taskboard_domain::idgen::IdGenerator as _;
use taskboard_domain::persistence::{PersistedState, StateRepository};
use taskboard_domain::test_support::{CountingIds, InMemoryRepository};
use taskboard_domain::{
    AdhocWhen, AppState, CommandOutcome, EngineSignal, Insistence, Notification, ReminderAnchor,
    ReminderDefaults, ReminderDelivery, ReminderOffset, ReminderRef, ReminderRule, ReminderRuleId,
    ReminderSnoozeKey, SettingsSnapshot, StateCommand, SyncCommand, SyncReport, SystemEvent,
    TickSecs,
};
use taskboard_state::{EngineHandle, spawn_state_engine};

use crate::common;

use crate::common::{CountingRepository, FixedClock, FlakyRepository, T0, ts};

/// The enabled tick settings used by the R-series: a 1 s cadence (many
/// ticks per advance window) and an at-due implicit default.
fn tick_config() -> SettingsSnapshot {
    SettingsSnapshot {
        reminders_enabled: true,
        tick_secs: TickSecs::new(1).expect("nonzero"),
        reminder_before: ReminderOffset::at_due(),
        ..SettingsSnapshot::default()
    }
}

/// A live board + stack + one live open task with the given due date.
fn seeded_task_state(duedate_secs: i64) -> (PersistedState, taskboard_domain::TaskId) {
    let ids = CountingIds::new();
    let board = common::board("board");
    let stack = common::backlog_stack(ids.new_stack_id(), board.id);
    let mut task = common::due_task(ids.new_task_id(), stack.id, Some(duedate_secs));
    task.title = "due task".into();
    let task_id = task.id;
    let mut state = PersistedState::default();
    state.boards.insert(board.id, board);
    state.stacks.insert(stack.id, stack);
    state.tasks.insert(task.id, task);
    (state, task_id)
}

struct Spawner {
    repo: Arc<dyn StateRepository>,
    clock: Arc<FixedClock>,
    reminders: SettingsSnapshot,
}

impl Default for Spawner {
    fn default() -> Self {
        let (state, _) = seeded_task_state(T0 - 3_600); // past due by an hour
        Self {
            repo: Arc::new(InMemoryRepository::with_state(state)),
            clock: Arc::new(FixedClock::from_secs(T0)),
            reminders: tick_config(),
        }
    }
}

struct Harness {
    handle: EngineHandle,
    clock: Arc<FixedClock>,
    system_tx: tokio::sync::broadcast::Sender<SystemEvent>,
    notifications: tokio::sync::mpsc::Receiver<NotifierMessage>,
    /// Retained by every harness so the sync-report lane stays open:
    /// a drain-mode engine keeps running (it never exits the drain
    /// while this sender lives). Tests that need the drain to END drop
    /// their own clone, never this field. Read by no test directly —
    /// the retention IS the assertion's precondition.
    #[expect(dead_code)]
    report_tx: tokio::sync::mpsc::Sender<SyncReport>,
}

async fn spawn(spawner: Spawner) -> Harness {
    let (sync_out, _sync_in) = tokio::sync::mpsc::channel::<SyncCommand>(8);
    let (report_tx, report_rx) = tokio::sync::mpsc::channel::<SyncReport>(8);
    let (system_tx, system_rx) = tokio::sync::broadcast::channel::<SystemEvent>(8);
    let (notifier, notifications) = tokio::sync::mpsc::channel::<NotifierMessage>(64);
    let (handle, _join) = spawn_state_engine(
        spawner.repo.clone(),
        Arc::new(CountingIds::new()),
        spawner.clock.clone(),
        sync_out,
        report_rx,
        system_tx.clone(),
        system_rx,
        notifier,
        spawner.reminders,
        taskboard_state::DayRollConfig::disabled(),
        None,
    )
    .await
    .expect("engine boots");
    Harness {
        handle,
        clock: spawner.clock,
        system_tx,
        report_tx,
        notifications,
    }
}

async fn harness() -> Harness {
    spawn(Spawner::default()).await
}

/// One scheduler turn: the spawned engine's first poll runs the
/// immediate first tick against the un-advanced injected clock.
async fn settle_boot_tick() {
    tokio::task::yield_now().await;
}

/// The lockstep primitive: the injected clock (what the evaluator sees)
/// and tokio time (when the arm wakes) move together, so every firing is
/// observable at a tick that can see it.
async fn advance_both(clock: &FixedClock, secs: i64) {
    clock.advance_secs(secs);
    tokio::time::advance(Duration::from_secs(u64::try_from(secs).expect("positive"))).await;
}

/// Polls `predicate` against the shared state, advancing paused time in
/// 1 ms turns — the sanctioned primitive both yields to the engine and
/// keeps the virtual 60 s deadline a real bound (a failing test exits,
/// never spins).
async fn eventually(handle: &EngineHandle, pred: impl Fn(&AppState) -> bool) {
    tokio::time::timeout(Duration::from_secs(60), async {
        loop {
            if pred(&handle.shared_state().load_full()) {
                return;
            }
            tokio::time::advance(Duration::from_millis(1)).await;
        }
    })
    .await
    .expect("predicate satisfied within the deadline");
}

/// Waits until the engine is in drain mode (the `EngineGone` reply is the
/// transition's only observation).
async fn wait_draining(handle: &EngineHandle) {
    tokio::time::timeout(Duration::from_secs(60), async {
        loop {
            if handle
                .execute(StateCommand::RequestSync)
                .await
                .is_err_and(|err| matches!(err, taskboard_state::ExecuteError::EngineGone))
            {
                return;
            }
            tokio::time::advance(Duration::from_millis(1)).await;
        }
    })
    .await
    .expect("engine entered drain mode within the deadline");
}

fn drain_signals(rx: &mut tokio::sync::broadcast::Receiver<EngineSignal>) -> usize {
    let mut count = 0;
    while rx.try_recv().is_ok() {
        count += 1;
    }
    count
}

fn drain_notifications(rx: &mut tokio::sync::mpsc::Receiver<NotifierMessage>) -> Vec<Notification> {
    // The tick path only ever fires; a `Withdraw` here would mean a
    // dismissal landed where none was commanded.
    let mut drained = Vec::new();
    loop {
        match rx.try_recv() {
            Ok(NotifierMessage::Fire(note)) => drained.push(note),
            Ok(NotifierMessage::Withdraw { .. }) => {
                panic!("unexpected withdraw in a tick-path test")
            }
            Err(_) => break,
        }
    }
    drained
}

#[expect(dead_code)]
fn drain_messages(rx: &mut tokio::sync::mpsc::Receiver<NotifierMessage>) -> Vec<NotifierMessage> {
    let mut out = Vec::new();
    while let Ok(note) = rx.try_recv() {
        out.push(note);
    }
    out
}

// ---------------------------------------------------------------------
// R-series
// ---------------------------------------------------------------------

/// R1: the immediate first tick fires the past-due implicit default —
/// exactly one delivery, one notification carrying the firing triple and
/// the title snapshot (occurrence from the injected clock's view), and
/// one repaint signal.
#[cfg_attr(miri, ignore)] // timer wheel (testing-strategy §10 scope)
#[tokio::test(start_paused = true)]
async fn r1_first_tick_fires_the_past_due_default() {
    let mut h = harness().await;
    let mut signals = h.handle.subscribe();
    settle_boot_tick().await;
    let task_id = h
        .handle
        .shared_state()
        .load_full()
        .tasks
        .keys()
        .next()
        .expect("seeded task")
        .to_owned();

    advance_both(&h.clock, 1).await;
    eventually(&h.handle, |app| !app.reminders.deliveries.is_empty()).await;

    let app = h.handle.shared_state().load_full();
    let delivery = app
        .reminders
        .deliveries
        .iter()
        .next()
        .expect("one delivery");
    assert_eq!(app.reminders.deliveries.len(), 1);
    assert_eq!(delivery.reminder, ReminderRef::Default(task_id));
    assert_eq!(delivery.occurrence, ts(T0 - 3_600));
    assert_eq!(delivery.delivered_at, ts(T0));
    drop(app);

    let notes = drain_notifications(&mut h.notifications);
    assert_eq!(
        notes,
        vec![Notification {
            insistence: taskboard_domain::Insistence::Normal,
            reminder: ReminderRef::Default(task_id),
            anchor: taskboard_domain::ReminderAnchor::Task(task_id),
            title: "due task".into(),
            occurrence: ts(T0 - 3_600),
        }],
        "exactly one notification with the title snapshot"
    );
    assert_eq!(drain_signals(&mut signals), 1, "the firing repainted");
}

/// R2: after the fire, further ticks are silent — the delivery marker is
/// the at-most-once guard, so advancing across many ticks yields no
/// second delivery and no second notification.
#[cfg_attr(miri, ignore)]
#[tokio::test(start_paused = true)]
async fn r2_settled_occurrence_never_refires() {
    let mut h = harness().await;
    settle_boot_tick().await;
    advance_both(&h.clock, 1).await;
    eventually(&h.handle, |app| !app.reminders.deliveries.is_empty()).await;
    assert_eq!(
        drain_notifications(&mut h.notifications).len(),
        1,
        "exactly the first-fire notification"
    );

    advance_both(&h.clock, 30).await;
    h.handle.flush().await;
    let app = h.handle.shared_state().load_full();
    assert_eq!(
        app.reminders.deliveries.len(),
        1,
        "at-most-once per occurrence across many ticks"
    );
    assert!(
        drain_notifications(&mut h.notifications).is_empty(),
        "no second notification"
    );
}

/// R3: snooze reschedules through the same evaluator — quiet until the
/// target, re-fire at the target with the rescheduled occurrence, settled
/// thereafter.
#[cfg_attr(miri, ignore)]
#[tokio::test(start_paused = true)]
async fn r3_snooze_refires_at_its_target_then_settles() {
    let mut h = harness().await;
    settle_boot_tick().await;
    advance_both(&h.clock, 1).await;
    eventually(&h.handle, |app| !app.reminders.deliveries.is_empty()).await;
    assert_eq!(
        drain_notifications(&mut h.notifications).len(),
        1,
        "exactly the first-fire notification"
    );
    let task_id = h
        .handle
        .shared_state()
        .load_full()
        .tasks
        .keys()
        .next()
        .expect("seeded task")
        .to_owned();

    // The snooze executes at the clock's current instant (T0 + 1 s after
    // the lockstep advance above): the engine stamps target = now + 10 m.
    let target = ts(T0 + 1 + 600);
    let outcome = h
        .handle
        .execute(StateCommand::SnoozeReminder {
            reminder: ReminderRef::Default(task_id),
            occurrence: ts(T0 - 3_600),
            postpone: chrono::TimeDelta::try_minutes(10).unwrap(),
        })
        .await
        .expect("accepted");
    assert_eq!(outcome, CommandOutcome::Applied);
    let app = h.handle.shared_state().load_full();
    assert!(app.reminders.snoozes.contains_key(&ReminderSnoozeKey {
        reminder: ReminderRef::Default(task_id),
        occurrence: ts(T0 - 3_600),
    }));
    drop(app);

    // Just before the target: quiet.
    advance_both(&h.clock, 590).await;
    h.handle.flush().await;
    let app = h.handle.shared_state().load_full();
    assert_eq!(
        app.reminders.deliveries.len(),
        1,
        "still only the base fire"
    );
    drop(app);

    // Past the target: the re-fire carries the rescheduled occurrence.
    advance_both(&h.clock, 20).await;
    eventually(&h.handle, |app| app.reminders.deliveries.len() == 2).await;
    let notes = drain_notifications(&mut h.notifications);
    assert_eq!(notes.len(), 1, "exactly the re-fire notification");
    assert_eq!(notes[0].occurrence, target);
    let app = h.handle.shared_state().load_full();
    assert!(
        app.reminders
            .is_delivered(&ReminderRef::Default(task_id), &target)
    );

    // Settled thereafter.
    advance_both(&h.clock, 60).await;
    h.handle.flush().await;
    let app = h.handle.shared_state().load_full();
    assert_eq!(app.reminders.deliveries.len(), 2, "no third fire");
}

/// R-alarm series (chunk 7, D11): the tick's routing of standalone
/// alarms on the paused clock. Semantics live in the domain suite;
/// these pin the engine-side correlation: the delivery batch lands with
/// the alarm row kept alive until dismissal, notification payloads
/// carry the alarm anchor, and the snoozed ref re-fires at its target.
/// The alarm rows are seeded/minted through the engine's own command
/// path (`CreateAdhocAlarm`) — the staged create-then-advance shape.
/// Re-timed 2026-10-26 (#474): delivery-keyed settlement was the pre-R3
/// contract; DR-1 R3
/// (`.artifacts/plans/2026-10-25-reminder-rule-sync-design-round-plan.md`
/// §4-R3) makes dismissal the settle — a fired alarm row and its
/// delivery survive until the dismissal batch's post-pass prunes them.
/// R9: an alarm fires within one tick of its stamped instant — exactly
/// one delivery, one notification with the `Alarm` anchor and the label,
/// the row and delivery survive on the shared state, and the dismissal
/// batch's post-pass reclaims them.
#[cfg_attr(miri, ignore)] // timer wheel (testing-strategy §10 scope)
#[tokio::test(start_paused = true)]
async fn r9_alarm_fires_within_one_tick_and_survives_until_dismissal() {
    let mut h = spawn(Spawner {
        repo: Arc::new(InMemoryRepository::with_state(PersistedState::default())),
        ..Spawner::default()
    })
    .await;
    settle_boot_tick().await;
    let outcome = h
        .handle
        .execute(StateCommand::CreateAdhocAlarm {
            label: "steep the tea".into(),
            when: AdhocWhen::In(chrono::TimeDelta::try_seconds(30).unwrap()),
            insistence: taskboard_domain::Insistence::Normal,
        })
        .await
        .expect("accepted");
    let CommandOutcome::AdhocAlarmCreated { alarm: alarm_id } = outcome else {
        panic!("create yields the created receipt");
    };
    let reminder = ReminderRef::Adhoc(alarm_id);

    advance_both(&h.clock, 31).await;
    eventually(&h.handle, |app| app.reminders.deliveries.len() == 1).await;

    // The fired alarm is the live in-app surface: row and delivery both
    // survive (settled is delivered ∧ dismissed, not delivered alone).
    let app = h.handle.shared_state().load_full();
    assert!(
        app.reminders.alarms.contains_key(&alarm_id),
        "the fired alarm row survives until dismissal"
    );
    assert!(app.reminders.is_delivered(&reminder, &ts(T0 + 30)));
    let surface = taskboard_domain::active_notifications(
        &app.tasks,
        &app.tracking,
        &app.habits,
        taskboard_domain::days::DayCalendar {
            day_start_time: chrono::NaiveTime::MIN,
            offset: chrono::FixedOffset::east_opt(0).unwrap(),
        },
        &app.reminders,
        &ReminderDefaults::default(),
        ts(T0 + 30),
    );
    assert_eq!(surface.len(), 1, "the fired alarm is active");
    assert_eq!(surface[0].reminder, reminder);
    assert_eq!(surface[0].occurrence, ts(T0 + 30));
    drop(app);

    // The durable-then-notify leg of the tick's delivery batch is R1's
    // subject (the batch path is shared, construction unchanged by the
    // anchor widening). What the alarm arm adds: the notification whose
    // delivery marker is in the shared-semantics fake.
    let notes = drain_notifications(&mut h.notifications);
    assert_eq!(
        notes,
        vec![Notification {
            insistence: taskboard_domain::Insistence::Normal,
            reminder,
            anchor: ReminderAnchor::Alarm(alarm_id),
            title: "steep the tea".into(),
            occurrence: ts(T0 + 30),
        }],
        "one payload with the alarm anchor and the label"
    );

    // The dismissal settles it: the dismissal batch's post-pass prunes
    // the row with its dependents, and the withdraw lands on the
    // notifier.
    let outcome = h
        .handle
        .execute(StateCommand::DismissReminder {
            reminder,
            occurrence: ts(T0 + 30),
        })
        .await
        .expect("accepted");
    assert_eq!(outcome, CommandOutcome::Applied);
    let NotifierMessage::Withdraw {
        reminder: withdrawn,
        occurrence,
    } = next_withdraw(&mut h.notifications).await
    else {
        unreachable!("next_withdraw only returns Withdraw")
    };
    assert_eq!(withdrawn, reminder);
    assert_eq!(occurrence, ts(T0 + 30));
    eventually(&h.handle, |app| app.reminders.alarms.is_empty()).await;
    let app = h.handle.shared_state().load_full();
    assert!(
        app.reminders.deliveries.is_empty(),
        "the prune cascades the settled delivery out of memory too"
    );
    drop(app);
}

/// R10: a future alarm is quiet — advances below its target leave the
/// row untouched (no delivery, no notification).
#[cfg_attr(miri, ignore)]
#[tokio::test(start_paused = true)]
async fn r10_future_alarm_is_quiet_below_its_target() {
    let mut h = spawn(Spawner {
        repo: Arc::new(InMemoryRepository::with_state(PersistedState::default())),
        ..Spawner::default()
    })
    .await;
    settle_boot_tick().await;
    let CommandOutcome::AdhocAlarmCreated { alarm: alarm_id } = h
        .handle
        .execute(StateCommand::CreateAdhocAlarm {
            label: "wake up".into(),
            when: AdhocWhen::In(chrono::TimeDelta::try_hours(1).unwrap()),
            insistence: taskboard_domain::Insistence::Normal,
        })
        .await
        .expect("accepted")
    else {
        panic!("create yields the created receipt");
    };

    advance_both(&h.clock, 120).await;
    h.handle.flush().await;
    let app = h.handle.shared_state().load_full();
    assert_eq!(app.reminders.alarms.len(), 1, "the row survives");
    assert!(app.reminders.alarms.contains_key(&alarm_id));
    assert!(
        app.reminders.deliveries.is_empty(),
        "no delivery below the target"
    );
    drop(app);
    assert_eq!(
        drain_notifications(&mut h.notifications),
        [] as [Notification; 0]
    );
}

/// R11: a snoozed alarm re-fires at its target — the engine-side
/// routing of a snoozed `Adhoc` ref (the chain semantics are the
/// domain suite's P7).
#[cfg_attr(miri, ignore)]
#[tokio::test(start_paused = true)]
async fn r11_snoozed_alarm_refires_at_its_target() {
    let mut h = spawn(Spawner {
        repo: Arc::new(InMemoryRepository::with_state(PersistedState::default())),
        ..Spawner::default()
    })
    .await;
    settle_boot_tick().await;
    let CommandOutcome::AdhocAlarmCreated { alarm: alarm_id } = h
        .handle
        .execute(StateCommand::CreateAdhocAlarm {
            label: "tea".into(),
            when: AdhocWhen::In(chrono::TimeDelta::try_seconds(30).unwrap()),
            insistence: taskboard_domain::Insistence::Normal,
        })
        .await
        .expect("accepted")
    else {
        panic!("create yields the created receipt");
    };
    let reminder = ReminderRef::Adhoc(alarm_id);
    // Snooze the pending occurrence (typed-legal before the fire): the
    // engine stamps target = now + 10 m (the clock is still at T0).
    let target = ts(T0 + 600);
    let outcome = h
        .handle
        .execute(StateCommand::SnoozeReminder {
            reminder,
            occurrence: ts(T0 + 30),
            postpone: chrono::TimeDelta::try_minutes(10).unwrap(),
        })
        .await
        .expect("accepted");
    assert_eq!(outcome, CommandOutcome::Applied);

    // Past the original stamp: quiet (the chain moved the fire).
    advance_both(&h.clock, 31).await;
    h.handle.flush().await;
    let app = h.handle.shared_state().load_full();
    assert!(
        app.reminders.deliveries.is_empty(),
        "quiet below the target"
    );
    assert_eq!(app.reminders.alarms.len(), 1, "still alive");
    drop(app);

    // At the target: fires with the rescheduled occurrence. The row
    // and delivery survive (re-timed 2026-10-26 (#474): DR-1 R3 makes
    // dismissal the settle; the persistence half of the old pin is
    // intact — the prune still lands in the same post-pass batch, now
    // keyed on delivered ∧ dismissed).
    advance_both(&h.clock, 600).await;
    eventually(&h.handle, |app| app.reminders.deliveries.len() == 1).await;
    let notes = drain_notifications(&mut h.notifications);
    assert_eq!(notes.len(), 1, "exactly the re-fire notification");
    assert_eq!(notes[0].occurrence, target);
    assert_eq!(notes[0].anchor, ReminderAnchor::Alarm(alarm_id));
    let app = h.handle.shared_state().load_full();
    assert!(
        app.reminders.alarms.contains_key(&alarm_id),
        "the fired alarm row survives until dismissal"
    );
    drop(app);

    // The dismissal batch's post-pass prunes the settled alarm.
    let outcome = h
        .handle
        .execute(StateCommand::DismissReminder {
            reminder,
            occurrence: target,
        })
        .await
        .expect("accepted");
    assert_eq!(outcome, CommandOutcome::Applied);
    eventually(&h.handle, |app| {
        app.reminders.alarms.is_empty() && app.reminders.deliveries.is_empty()
    })
    .await;
}

/// R12: snoozing a FIRED alarm resolves and moves the awaiting key —
/// re-timed 2026-10-26 (#474): between fire and dismissal the row (and
/// its snooze affordance) live, so `SnoozeReminder` on the fired
/// occurrence is accepted, the chain moves the next fire to the
/// rescheduled target, and the final dismissal batch's post-pass
/// reclaims the row.
#[cfg_attr(miri, ignore)]
#[tokio::test(start_paused = true)]
async fn r12_snooze_on_a_fired_alarm_moves_the_awaiting_key() {
    let mut h = spawn(Spawner {
        repo: Arc::new(InMemoryRepository::with_state(PersistedState::default())),
        ..Spawner::default()
    })
    .await;
    settle_boot_tick().await;
    let CommandOutcome::AdhocAlarmCreated { alarm: alarm_id } = h
        .handle
        .execute(StateCommand::CreateAdhocAlarm {
            label: "tea".into(),
            when: AdhocWhen::In(chrono::TimeDelta::try_seconds(30).unwrap()),
            insistence: taskboard_domain::Insistence::Normal,
        })
        .await
        .expect("accepted")
    else {
        panic!("create yields the created receipt");
    };
    let reminder = ReminderRef::Adhoc(alarm_id);

    // Fire at T0 + 30.
    advance_both(&h.clock, 31).await;
    eventually(&h.handle, |app| app.reminders.deliveries.len() == 1).await;
    assert_eq!(drain_notifications(&mut h.notifications).len(), 1);

    // Snooze the FIRED occurrence: the engine stamps target =
    // now + 10 m (the clock is at T0 + 31), accepted against the live row.
    let target = ts(T0 + 31 + 600);
    let outcome = h
        .handle
        .execute(StateCommand::SnoozeReminder {
            reminder,
            occurrence: ts(T0 + 30),
            postpone: chrono::TimeDelta::try_minutes(10).unwrap(),
        })
        .await
        .expect("accepted");
    assert_eq!(outcome, CommandOutcome::Applied);

    // Quiet below the target: still exactly the first delivery.
    advance_both(&h.clock, 560).await;
    h.handle.flush().await;
    let app = h.handle.shared_state().load_full();
    assert_eq!(app.reminders.deliveries.len(), 1, "quiet below the target");
    assert!(app.reminders.alarms.contains_key(&alarm_id));
    drop(app);

    // The re-fire carries the rescheduled occurrence; the row survives.
    advance_both(&h.clock, 60).await;
    eventually(&h.handle, |app| app.reminders.deliveries.len() == 2).await;
    let notes = drain_notifications(&mut h.notifications);
    assert_eq!(notes.len(), 1, "exactly the re-fire notification");
    assert_eq!(notes[0].occurrence, target);
    let app = h.handle.shared_state().load_full();
    assert!(app.reminders.alarms.contains_key(&alarm_id));
    drop(app);

    // The dismissal settles it: pruned by the same batch's post-pass.
    let outcome = h
        .handle
        .execute(StateCommand::DismissReminder {
            reminder,
            occurrence: target,
        })
        .await
        .expect("accepted");
    assert_eq!(outcome, CommandOutcome::Applied);
    eventually(&h.handle, |app| {
        app.reminders.alarms.is_empty() && app.reminders.deliveries.is_empty()
    })
    .await;
}

/// R4: drain disarms the timer — a due reminder that arrives during the
/// shutdown drain never fires (not merely ignored; the sleep future is
/// never constructed again).
#[cfg_attr(miri, ignore)]
#[tokio::test(start_paused = true)]
async fn r4_drain_silences_the_timer() {
    // Due in the future: the first (immediate) tick must NOT fire it, so
    // the test isolates the drain window.
    let (state, _) = seeded_task_state(T0 + 3_600);
    let mut h = spawn(Spawner {
        repo: Arc::new(InMemoryRepository::with_state(state)),
        ..Spawner::default()
    })
    .await;
    h.system_tx.send(SystemEvent::Shutdown).expect("broadcast");
    wait_draining(&h.handle).await;

    advance_both(&h.clock, 7_200).await;
    h.handle.flush().await;
    let app = h.handle.shared_state().load_full();
    assert!(
        app.reminders.deliveries.is_empty(),
        "the disarmed timer never fires the due reminder"
    );
    assert_eq!(
        drain_notifications(&mut h.notifications),
        [] as [Notification; 0]
    );
}

/// R4b (#1655): the drain DISARMS the timer, it does not mute it — with
/// the sync-report lane still open the engine stays live inside the
/// drain forever, and in that state the timer wake is never even
/// constructed: a reminder coming due mid-drain fires zero ticks and
/// zero notifications (it survives to the next boot's first tick).
#[cfg_attr(miri, ignore)]
#[tokio::test(start_paused = true)]
async fn r4b_the_timer_stays_disarmed_while_the_drain_is_live() {
    // Due in the future: the boot tick must not fire it, so the test
    // isolates the drain window.
    let (state, _) = seeded_task_state(T0 + 3_600);
    let mut h = spawn(Spawner {
        repo: Arc::new(InMemoryRepository::with_state(state)),
        ..Spawner::default()
    })
    .await;
    settle_boot_tick().await;
    let ticks_at_boot = h.handle.metrics().ticks;
    h.system_tx.send(SystemEvent::Shutdown).expect("broadcast");
    wait_draining(&h.handle).await;

    // The lane stays open (the harness retains `report_tx`), so the
    // engine remains in the drain across this advance — any timer wake
    // here is a disarming failure, not a shutdown.
    advance_both(&h.clock, 7_200).await;
    h.handle.flush().await;
    let app = h.handle.shared_state().load_full();
    assert!(
        app.reminders.deliveries.is_empty(),
        "the disarmed timer never fires the due reminder"
    );
    assert_eq!(
        drain_notifications(&mut h.notifications),
        [] as [Notification; 0]
    );
    assert_eq!(
        h.handle.metrics().ticks,
        ticks_at_boot,
        "the drain never constructs a timer wake"
    );
}

/// R5: a closed notifier channel does not block the delivery — the
/// marker lands, the engine keeps serving commands (headless configs are
/// legal).
#[cfg_attr(miri, ignore)]
#[tokio::test(start_paused = true)]
async fn r5_closed_notifier_channel_still_delivers() {
    let h = harness().await;
    drop(h.notifications); // the sink consumer is gone before any tick

    advance_both(&h.clock, 1).await;
    eventually(&h.handle, |app| !app.reminders.deliveries.is_empty()).await;

    // The engine is alive and answering.
    let outcome = h
        .handle
        .execute(StateCommand::RequestSync)
        .await
        .expect("engine still answers");
    assert!(matches!(
        outcome,
        CommandOutcome::NoOp | CommandOutcome::SyncRequested
    ));
}

/// R6: durable-then-notify, end to end — a failed delivery batch fires
/// nothing (no marker, no notification), surfaces the edge-triggered
/// `StorageFailed` broadcast, and the next tick fires normally once the
/// injector is exhausted.
#[cfg_attr(miri, ignore)]
#[tokio::test(start_paused = true)]
async fn r6_storage_failure_fires_nothing_and_recovers() {
    let (state, _) = seeded_task_state(T0 - 3_600);
    let repo = Arc::new(FlakyRepository::new(1, state));
    let mut h = spawn(Spawner {
        repo: repo.clone() as Arc<dyn StateRepository>,
        ..Spawner::default()
    })
    .await;
    let mut events = h.system_tx.subscribe();
    settle_boot_tick().await;
    h.handle.flush().await;
    let app = h.handle.shared_state().load_full();
    assert!(
        app.reminders.deliveries.is_empty(),
        "a failed batch must not record the delivery"
    );
    drop(app);
    assert_eq!(
        drain_notifications(&mut h.notifications),
        [] as [Notification; 0]
    );
    let mut fired = 0;
    while matches!(events.try_recv(), Ok(SystemEvent::StorageFailed)) {
        fired += 1;
    }
    assert_eq!(
        fired, 1,
        "one edge-triggered StorageFailed, not one per tick"
    );

    // The injector is exhausted: the next tick fires normally.
    advance_both(&h.clock, 2).await;
    h.handle.flush().await;
    eventually(&h.handle, |app| !app.reminders.deliveries.is_empty()).await;
    let notes = drain_notifications(&mut h.notifications);
    assert_eq!(notes.len(), 1, "the recovery tick notifies exactly once");
}

/// R7: a quiet tick is invisible — no due reminders means no publish and
/// no repaint signal (a tick is a no-op, not a repaint).
#[cfg_attr(miri, ignore)]
#[tokio::test(start_paused = true)]
async fn r7_quiet_ticks_are_invisible() {
    // Due in the future: every tick in the window is quiet.
    let (state, _) = seeded_task_state(T0 + 3_600);
    let h = spawn(Spawner {
        repo: Arc::new(InMemoryRepository::with_state(state)),
        ..Spawner::default()
    })
    .await;
    let mut signals = h.handle.subscribe();

    advance_both(&h.clock, 120).await;
    h.handle.flush().await;
    assert_eq!(
        drain_signals(&mut signals),
        0,
        "quiet ticks publish and signal nothing"
    );
}

/// R8 — the mandatory auto-advance guard: a *disabled* engine over a
/// past-due task performs zero timer work. On this paused runtime,
/// advancing far beyond many tick intervals must produce no delivery, no
/// notification, and no signal — if anyone flips a helper default to
/// enabled, this test fails loudly (the paused suites rely on the arm
/// not existing).
#[cfg_attr(miri, ignore)]
#[tokio::test(start_paused = true)]
async fn r8_disabled_engine_never_ticks_under_auto_advance() {
    let mut h = spawn(Spawner {
        reminders: taskboard_domain::SettingsSnapshot::default(),
        ..Spawner::default()
    })
    .await;
    let mut signals = h.handle.subscribe();

    // Far beyond many (hypothetical) 1 s ticks; the auto-advance also
    // fast-forwards every idle await — a live timer would fire here.
    advance_both(&h.clock, 3_600).await;
    h.handle.flush().await;

    let app = h.handle.shared_state().load_full();
    assert!(app.reminders.deliveries.is_empty());
    assert_eq!(
        drain_notifications(&mut h.notifications),
        [] as [Notification; 0]
    );
    assert_eq!(drain_signals(&mut signals), 0);
}

/// R9: mute routing — the command lands (membership visible) and the
/// muted task never fires, even far past its due date.
#[cfg_attr(miri, ignore)]
#[tokio::test(start_paused = true)]
async fn r9_muted_task_never_fires() {
    // Due in the future so the first tick cannot fire before the mute.
    let (state, task_id) = seeded_task_state(T0 + 60);
    let mut h = spawn(Spawner {
        repo: Arc::new(InMemoryRepository::with_state(state)),
        ..Spawner::default()
    })
    .await;

    let outcome = h
        .handle
        .execute(StateCommand::SetTaskRemindersMuted {
            task: task_id,
            muted: true,
        })
        .await
        .expect("accepted");
    assert_eq!(
        outcome,
        CommandOutcome::ReminderMuted {
            task: task_id,
            muted: true
        }
    );
    let app = h.handle.shared_state().load_full();
    assert!(app.reminders.muted.contains(&task_id));
    drop(app);

    advance_both(&h.clock, 120).await;
    h.handle.flush().await;
    let app = h.handle.shared_state().load_full();
    assert!(
        app.reminders.deliveries.is_empty(),
        "a muted task contributes no firings"
    );
    assert_eq!(
        drain_notifications(&mut h.notifications),
        [] as [Notification; 0]
    );
}

// ---- The withdraw direction (R3, design D-10) ---------------------------

/// Waits for the next `Withdraw` on the notifier, advancing paused time
/// in 1 ms turns — the suite's deadline discipline. A command's receipt
/// implies its withdrawals are already in the channel (sent before the
/// reply), so this only ever waits on the boot tick's racing fire.
async fn next_withdraw(rx: &mut tokio::sync::mpsc::Receiver<NotifierMessage>) -> NotifierMessage {
    tokio::time::timeout(Duration::from_secs(60), async {
        loop {
            match rx.try_recv() {
                Ok(message @ NotifierMessage::Withdraw { .. }) => return message,
                Ok(_) => {}
                Err(_) => tokio::time::advance(Duration::from_millis(1)).await,
            }
        }
    })
    .await
    .expect("withdraw within the deadline")
}

/// The local `DismissReminder` lands one best-effort `Withdraw` on the
/// notifier channel, and the accepted no-op repeat lands nothing.
#[tokio::test(start_paused = true)]
async fn local_dismiss_withdraws_the_toast_once() {
    let mut h = harness().await;
    let task_id = {
        let app = h.handle.shared_state().load_full();
        *app.tasks.keys().next().expect("seeded task")
    };
    let occurrence = {
        let app = h.handle.shared_state().load_full();
        app.tasks
            .get(&task_id)
            .and_then(|t| t.duedate)
            .expect("seeded duedate")
    };
    settle_boot_tick().await;

    h.handle
        .execute(StateCommand::DismissReminder {
            reminder: ReminderRef::Default(task_id),
            occurrence,
        })
        .await
        .expect("accepted");
    h.handle.flush().await;
    // The command's receipt implies the withdraw is already in the
    // channel (sent before the reply); a pending boot-tick `Fire` may
    // sit ahead of it in the FIFO.
    let NotifierMessage::Withdraw {
        reminder,
        occurrence: withdrawn,
    } = next_withdraw(&mut h.notifications).await
    else {
        unreachable!("next_withdraw only returns Withdraw")
    };
    assert_eq!(reminder, ReminderRef::Default(task_id));
    assert_eq!(withdrawn, occurrence);

    // The repeat is the accepted no-op: no second withdraw (any pending
    // boot-tick fire is a `Fire`, never a `Withdraw`).
    h.handle
        .execute(StateCommand::DismissReminder {
            reminder: ReminderRef::Default(task_id),
            occurrence,
        })
        .await
        .expect("accepted no-op");
    h.handle.flush().await;
    while let Ok(message) = h.notifications.try_recv() {
        assert!(
            !matches!(message, NotifierMessage::Withdraw { .. }),
            "the no-op repeat withdraws nothing"
        );
    }
}

/// Mark Done's planner-emitted dismissal rows (the reopen hazard, R3.5.5)
/// withdraw through the same derivation — one `Withdraw` per active
/// occurrence, emitted from the applied batch.
#[tokio::test(start_paused = true)]
async fn mark_done_dismissals_withdraw_too() {
    let mut h = harness().await;
    let task_id = {
        let app = h.handle.shared_state().load_full();
        *app.tasks.keys().next().expect("seeded task")
    };
    settle_boot_tick().await;
    // The occurrence must have FIRED on this device before it is active
    // (the surface is fired ∧ not dismissed): one tick past the due
    // instant, exactly one fire notification.
    advance_both(&h.clock, 60).await;
    let fired = tokio::time::timeout(Duration::from_secs(60), async {
        loop {
            let drained = drain_notifications(&mut h.notifications);
            if !drained.is_empty() {
                return drained;
            }
            tokio::time::advance(Duration::from_millis(1)).await;
        }
    })
    .await
    .expect("the boot fire within the deadline");
    assert_eq!(fired.len(), 1, "the tick fires the overdue occurrence");

    h.handle
        .execute(StateCommand::SetTaskDone {
            id: task_id,
            done: true,
        })
        .await
        .expect("accepted");
    h.handle.flush().await;
    let NotifierMessage::Withdraw { reminder, .. } = next_withdraw(&mut h.notifications).await
    else {
        unreachable!("next_withdraw only returns Withdraw")
    };
    assert_eq!(reminder, ReminderRef::Default(task_id));
    while let Ok(message) = h.notifications.try_recv() {
        assert!(
            !matches!(message, NotifierMessage::Withdraw { .. }),
            "exactly one withdraw for the single active occurrence"
        );
    }
}

// ---- The stale-delivery sweep (issue #201, P-L/P-M/P-N) -------------

const DAY: i64 = 86_400;

/// A live open task plus one at-due explicit rule; optional delivery
/// rows seeded on the rule ref.
fn seeded_rule_state(
    duedate_secs: i64,
    deliveries: &[ReminderDelivery],
) -> (PersistedState, taskboard_domain::TaskId, ReminderRuleId) {
    let (mut state, task_id) = seeded_task_state(duedate_secs);
    let rule_id = ReminderRuleId::from(uuid::Uuid::from_u128(20));
    state.reminders.rules.insert(
        rule_id,
        ReminderRule {
            insistence: Insistence::Normal,
            id: rule_id,
            task: task_id,
            kind: ReminderKind::DueOffset(ReminderOffset::at_due()),
            created_at: ts(T0),
            updated_at: ts(T0),
            by: None,
        },
    );
    for delivery in deliveries {
        state.reminders.deliveries.insert(*delivery);
    }
    (state, task_id, rule_id)
}

/// P-L: a tick over a state holding a stale off-chain delivery emits the
/// prune through the durable path — the aged row is gone from the
/// repository and only the just-recorded firing row remains.
#[cfg_attr(miri, ignore)]
#[tokio::test(start_paused = true)]
async fn the_tick_prunes_a_stale_off_chain_delivery() {
    let old_occurrence = T0 - 100 * DAY;
    let (mut state, _task_id, rule_id) = seeded_rule_state(T0 - 3_600, &[]);
    state.reminders.deliveries.insert(ReminderDelivery {
        reminder: ReminderRef::Rule(rule_id),
        occurrence: ts(old_occurrence),
        delivered_at: ts(old_occurrence + 60),
    });
    let repo = Arc::new(CountingRepository::new(state));
    let h = spawn(Spawner {
        repo: repo.clone(),
        ..Spawner::default()
    })
    .await;

    advance_both(&h.clock, 5).await;
    h.handle.flush().await;

    let loaded = repo.load().await.expect("load");
    assert!(
        !loaded
            .reminders
            .is_delivered(&ReminderRef::Rule(rule_id), &ts(old_occurrence)),
        "the aged off-chain row is pruned"
    );
    assert_eq!(
        loaded.reminders.deliveries.len(),
        1,
        "only the just-recorded firing row remains"
    );
    assert!(
        loaded
            .reminders
            .is_delivered(&ReminderRef::Rule(rule_id), &ts(T0 - 3_600)),
        "the effective occurrence's receipt is recorded"
    );
}

/// P-M (the loop-killer at the engine tier): a stale *on-chain*
/// delivery — consulted at the reminder's current effective occurrence —
/// survives the tick: no prune emitted, no new fire, the row persists.
#[cfg_attr(miri, ignore)]
#[tokio::test(start_paused = true)]
async fn a_consulted_stale_delivery_survives_the_tick() {
    let occurrence = T0 - 100 * DAY;
    let (mut state, _task_id, rule_id) = seeded_rule_state(occurrence, &[]);
    state.reminders.deliveries.insert(ReminderDelivery {
        reminder: ReminderRef::Rule(rule_id),
        occurrence: ts(occurrence),
        delivered_at: ts(occurrence + 60),
    });
    let repo = Arc::new(CountingRepository::new(state));
    let mut h = spawn(Spawner {
        repo: repo.clone(),
        ..Spawner::default()
    })
    .await;

    advance_both(&h.clock, 5).await;
    h.handle.flush().await;

    let loaded = repo.load().await.expect("load");
    assert_eq!(
        loaded.reminders.deliveries.len(),
        1,
        "the consulted receipt survives"
    );
    assert!(
        loaded
            .reminders
            .is_delivered(&ReminderRef::Rule(rule_id), &ts(occurrence)),
        "and it is the same row"
    );
    assert_eq!(
        drain_notifications(&mut h.notifications),
        [] as [Notification; 0],
        "a delivered occurrence re-fires nothing"
    );
}

/// P-N: a quiet tick — no firings, no stale rows — never touches the
/// repository: the apply counter does not move.
#[cfg_attr(miri, ignore)]
#[tokio::test(start_paused = true)]
async fn a_quiet_tick_never_touches_the_repository() {
    // Due in the future, no deliveries seeded: every tick is quiet.
    let (state, _, _) = seeded_rule_state(T0 + 3_600, &[]);
    let repo = Arc::new(CountingRepository::new(state));
    let h = spawn(Spawner {
        repo: repo.clone(),
        ..Spawner::default()
    })
    .await;

    advance_both(&h.clock, 120).await; // 120 tick intervals
    h.handle.flush().await;

    assert_eq!(repo.applies(), 0, "a quiet tick persists nothing");
}

/// T6 (r4 chunk 8) — F25's end-to-end regression harness: an `At` rule
/// minted on an **undated** task fires at its instant within one tick,
/// lands as an in-app notification, stays quiet on repeated ticks, and
/// settles on dismissal — the rule is pruned from the state and stays
/// gone across further advances. The engine lanes are kind-agnostic;
/// this journey proves the At pass rides them unchanged.
#[cfg_attr(miri, ignore)] // timer wheel (testing-strategy §10 scope)
#[tokio::test(start_paused = true)]
async fn at_rule_on_an_undated_task_fires_and_settles_on_dismissal() {
    // The default Spawner seed carries a due date; the F25 class needs
    // the undated shape, so the seed is overridden post-construction.
    let (mut state, task_id) = seeded_task_state(T0 + 3_600);
    let live = state.tasks.get_mut(&task_id).expect("seeded task");
    live.duedate = None;
    let mut h = spawn(Spawner {
        repo: Arc::new(InMemoryRepository::with_state(state)),
        ..Spawner::default()
    })
    .await;
    settle_boot_tick().await;
    let outcome = h
        .handle
        .execute(StateCommand::AddReminderRule {
            task: task_id,
            offset: ReminderOffset::at_due(),
            at: Some(AdhocWhen::In(chrono::TimeDelta::try_seconds(30).unwrap())),
            insistence: Insistence::Normal,
        })
        .await
        .expect("accepted");
    let CommandOutcome::ReminderRuleAdded { rule, added: true } = outcome else {
        panic!("add yields the created receipt");
    };
    let reminder = ReminderRef::Rule(rule);

    advance_both(&h.clock, 31).await;
    eventually(&h.handle, |app| app.reminders.deliveries.len() == 1).await;

    // One notification with the rule ref; quiet on the next tick (the
    // delivery receipt is the at-most-once guard).
    let notes = drain_notifications(&mut h.notifications);
    assert_eq!(notes.len(), 1, "one firing, once");
    assert_eq!(notes[0].reminder, reminder);
    assert_eq!(notes[0].occurrence, ts(T0 + 30));
    advance_both(&h.clock, 5).await;
    assert!(
        drain_notifications(&mut h.notifications).is_empty(),
        "a delivered occurrence never re-fires"
    );

    // The fired rule row survives until dismissal (the live in-app
    // surface), then the settle prunes it: the dismissal batch plans
    // the rule's removal (the planner-side settle) and the post-pass
    // backstop would catch a synced-in dismissal anyway.
    let outcome = h
        .handle
        .execute(StateCommand::DismissReminder {
            reminder,
            occurrence: ts(T0 + 30),
        })
        .await
        .expect("accepted");
    assert_eq!(outcome, CommandOutcome::Applied);
    eventually(&h.handle, |app| !app.reminders.rules.contains_key(&rule)).await;
    // Stays gone across further advances (no document lane in this
    // harness — nothing can re-adopt it).
    advance_both(&h.clock, 10).await;
    let app = h.handle.shared_state().load_full();
    assert!(
        !app.reminders.rules.contains_key(&rule),
        "the settled rule stays gone"
    );
    drop(app);
}

// ---- The tracker nudge family (#504) --------------------------------

use taskboard_domain::habit::{Habit, HabitClocks, HabitState, HabitTarget, NonZeroCount};

/// A live board + stack + one future-due task (quiet) + one anchored
/// habit whose day-window anchor reading (09:00 with a midnight day
/// start) lies 1 h before T0.
fn seeded_tracker_state() -> PersistedState {
    let (mut state, task_id) = seeded_task_state(T0 + 3_600);
    let _ = task_id; // the task's default reminder stays future — quiet
    let habit = Habit {
        id: taskboard_domain::HabitId::from_uuid(uuid::Uuid::from_u128(42)),
        board: state.boards.keys().next().copied().expect("board"),
        title: "stretch".into(),
        description: String::new(),
        target: HabitTarget::PerDay(NonZeroCount::new(1).unwrap()),
        order: 0,
        anchor_time: Some(chrono::NaiveTime::from_hms_opt(9, 0, 0).unwrap()),
        anchor_day: None,
        scheduled_days: None,
        reminder: None,
        clocks: HabitClocks::all(ts(T0 - 60)),
        continued_from: None,
        deleted: false,
        by: None,

        paused_until: None,
        pause_span: None,
    };
    let mut habits = HabitState::default();
    habits.habits.insert(habit.id, habit);
    state.habits = habits;
    state
}

/// The tracker journey: one tick fires the nudge durably-then-notifiably
/// (the delivery persists before the payload drains), the same window's
/// second tick stays silent (the receipt is the at-most-once guard), and
/// the nudge rides the generic payload path (title snapshot, Normal
/// insistence) beside a task firing in the same batch.
#[cfg_attr(miri, ignore)]
#[tokio::test(start_paused = true)]
async fn tracker_nudge_fires_once_through_the_tick_and_stays_quiet_in_its_window() {
    let state = seeded_tracker_state();
    let mut h = spawn(Spawner {
        repo: Arc::new(InMemoryRepository::with_state(state)),
        clock: Arc::new(FixedClock::from_secs(T0)),
        reminders: tick_config(),
    })
    .await;
    settle_boot_tick().await;
    advance_both(&h.clock, 1).await;
    let tracker_ref = ReminderRef::Tracker(taskboard_domain::HabitId::from_uuid(
        uuid::Uuid::from_u128(42),
    ));
    eventually(&h.handle, |app| {
        app.reminders
            .deliveries
            .iter()
            .any(|d| d.reminder == tracker_ref)
    })
    .await;

    // The delivery persisted (durable first)…
    let app = h.handle.shared_state().load_full();
    let delivery = app
        .reminders
        .deliveries
        .iter()
        .find(|d| d.reminder == tracker_ref)
        .expect("the tracker receipt persisted");
    assert_eq!(
        delivery.occurrence,
        taskboard_domain::days::DayCalendar {
            day_start_time: chrono::NaiveTime::MIN,
            offset: chrono::FixedOffset::east_opt(0).unwrap(),
        }
        .instant(
            chrono::NaiveDate::from_ymd_opt(1970, 1, 1).unwrap(),
            chrono::NaiveTime::from_hms_opt(9, 0, 0).unwrap()
        ),
        "the key is the stable anchor reading, not the tick stamp"
    );
    drop(app);

    // …then the payload arrived: the habit title snapshot, Normal
    // insistence, Tracker anchor.
    let notes = drain_notifications(&mut h.notifications);
    let tracker_note = notes
        .iter()
        .find(|n| n.reminder == tracker_ref)
        .expect("the tracker payload");
    assert_eq!(tracker_note.title, "stretch");
    assert_eq!(tracker_note.insistence, Insistence::Normal);
    assert!(matches!(tracker_note.anchor, ReminderAnchor::Tracker(_)));
    // The same window's second tick fires nothing — the receipt guards.
    advance_both(&h.clock, 5).await;
    let app = h.handle.shared_state().load_full();
    assert_eq!(
        app.reminders
            .deliveries
            .iter()
            .filter(|d| d.reminder == tracker_ref)
            .count(),
        1,
        "at-most-once per (Tracker, occurrence)"
    );
    drop(app);
    assert!(
        !drain_notifications(&mut h.notifications)
            .iter()
            .any(|n| n.reminder == tracker_ref),
        "no second toast in the same window"
    );
}

/// US-2/AC-2 (HF1): a habit paused through today arms no tracker nudge
/// — the quota-gated pass skips paused rows; resuming re-arms honestly
/// (no stored arm/disarm state).
#[cfg_attr(miri, ignore)]
#[tokio::test(start_paused = true)]
async fn paused_habit_arms_no_nudge_and_resume_re_arms() {
    let mut state = seeded_tracker_state();
    // Pause the tracker's habit through today (T0's local date under
    // the UTC-midnight calendar is 1970-01-01).
    let habit = state.habits.habits.values().next().expect("one habit").id;
    state
        .habits
        .habits
        .get_mut(&habit)
        .expect("the seeded habit")
        .paused_until = Some(chrono::NaiveDate::from_ymd_opt(1970, 1, 1).expect("valid"));
    let mut h = spawn(Spawner {
        repo: Arc::new(InMemoryRepository::with_state(state)),
        clock: Arc::new(FixedClock::from_secs(T0)),
        reminders: tick_config(),
    })
    .await;
    settle_boot_tick().await;
    advance_both(&h.clock, 5).await;
    let tracker_ref = ReminderRef::Tracker(habit);
    let app = h.handle.shared_state().load_full();
    assert!(
        !app.reminders
            .deliveries
            .iter()
            .any(|d| d.reminder == tracker_ref),
        "the paused habit armed no nudge"
    );
    drop(app);
    assert!(
        !drain_notifications(&mut h.notifications)
            .iter()
            .any(|n| n.reminder == tracker_ref),
        "no payload either"
    );
    // Resume through the PauseHabit clear leg: the nudge re-arms on the
    // next tick (no stored arm state).
    let _ = h
        .handle
        .execute(taskboard_domain::StateCommand::PauseHabit { habit, until: None })
        .await
        .expect("accepted");
    advance_both(&h.clock, 5).await;
    eventually(&h.handle, |app| {
        app.reminders
            .deliveries
            .iter()
            .any(|d| d.reminder == tracker_ref)
    })
    .await;
    drop(h);
}
