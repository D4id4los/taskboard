// SPDX-License-Identifier: AGPL-3.0-only

//! The alarm window's task-rule journeys (Decision 26.5, #1893 — the
//! accepted UX journey plan's §8-nominated evidence file):
//! - US-1/S1 is the fold's contract, exercised here through the same
//!   derivation the window mounts (`alarm_window_rows` over the mixed
//!   fixture) and pinned unit-side in `presentation.rs`.
//! - US-1/S2 (W-1): Done on the task-anchored row lands exactly
//!   `SetTaskDone { id, done: true }` — the D-P11 toast-row Done seam
//!   — and the row leaves the awaiting set under the domain's own
//!   open gate.
//! - US-1/S3 (W-2): Mute lands exactly `SetTaskRemindersMuted
//!   { task, muted: true }` and the row drops under the muted gate.
//! - US-1/S4 (W-4, R-1's contrast twin): the alarm-anchored rows keep
//!   their landed Dismiss / Snooze / Cancel — Done/Mute refuse an
//!   alarm row (typed no-op), the timer verbs refuse a task row, and
//!   the keyboard ladder speaks exactly the buttons' constructors
//!   (click ≡ key, both directions).
//!
//! The detached `AlarmWindow` mount (the batch-2b precedent): the
//! window is a lazily mounted second window, driven through its real
//! callbacks and keyboard ladder; the engine is the journey rx. The
//! row-drop legs re-derive the fold over the fixture state after the
//! engine's own gates (the completion / muted sets) are applied —
//! the command's effect is the engine's law, the drop is the
//! domain's derivation.

use std::rc::Rc;

use slint::ComponentHandle as _;

use crate::support;
use support::driver::DriverOptions;
use support::fixture;
use taskboard_ui_slint::keymap::{Keymap, Preset};
use taskboard_ui_slint::presentation::AlarmRow;

/// The mixed roster's fixture state: the enriched base, the tea
/// alarm (Alarm rung, fired 30m before the pin) and one
/// Alarm-insistent explicit rule on a fresh open task, delivered 45
/// minutes before the pin. Returns the state and the fold's rows —
/// the same derivation the window mounts (US-1/S1's contract, read
/// through the one fold).
fn mixed_roster() -> (
    taskboard_domain::AppState,
    Vec<AlarmRow>,
    taskboard_domain::TaskId,
    taskboard_domain::AdhocAlarmId,
) {
    let (fx, mut state) = fixture::golden_state_enriched_at(fixture::PINNED_NOW);
    let watched = fixture::add_open_task(&mut state, fx.stack_a, "oil change", 2);
    let due = fixture::PINNED_NOW - chrono::TimeDelta::try_minutes(45).expect("45 minutes");
    fixture::deliver_alarm_insistent_task_notification(&mut state, watched, due);
    let fired = fixture::PINNED_NOW - chrono::TimeDelta::try_minutes(30).expect("30 minutes");
    let tea = fixture::add_alarm_with_rung(
        &mut state,
        "tea is ready",
        fired,
        taskboard_domain::Insistence::Alarm,
    );
    fixture::deliver_alarm(&mut state, tea, fired);
    let rows = taskboard_ui_slint::presentation::alarm_window_rows(
        &state,
        &state.settings.reminder_defaults(),
        fixture::harness_calendar(),
        fixture::PINNED_NOW,
    );
    (state, rows, watched, tea)
}

/// The detached alarm-window mount (the batch-2b shape): the fold's
/// rows projected into the widened model, the callbacks installed
/// over the shared rows cell, the engine faked as the journey rx.
fn mount_alarm_window(
    rows: Vec<AlarmRow>,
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
    let shared_rows = Rc::new(std::cell::RefCell::new(rows));
    let snooze_lane = Rc::new(std::cell::Cell::new(
        taskboard_ui_slint::presentation::ALARM_WINDOW_SNOOZE,
    ));
    taskboard_ui_slint::install_alarm_callbacks(
        &window,
        &tx,
        &shared_rows,
        &Keymap::from_preset(Preset::Standard),
        &snooze_lane,
    );
    window.set_rows(slint::ModelRc::new(slint::VecModel::from(model)));
    window.show().expect("show");
    support::driver::advance_probe_clock(0);
    (window, rx)
}

/// US-1/S2 (W-1, #1893): Done on the task-anchored row lands the
/// completion command — exactly `SetTaskDone { id, done: true }`, the
/// D-P11 toast-row Done seam — and nothing else; the row leaves the
/// awaiting set when the engine's completion is folded back in (the
/// domain's open gate, not a UI assumption).
#[test]
fn us1_s2_done_dispatches_set_task_done_and_drops_the_row() {
    let (state, rows, _watched, _tea) = mixed_roster();
    let task_index = rows
        .iter()
        .position(|row| row.task.is_some())
        .expect("the task-anchored row is listed (US-1/S1's contract)");
    let task_id = rows[task_index].task.expect("the Done target");
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let (window, mut rx) = mount_alarm_window(rows.clone());
            window.invoke_alarm_row_done(i32::try_from(task_index).expect("index fits"));
            assert_eq!(
                rx.try_recv(),
                Ok(taskboard_domain::StateCommand::SetTaskDone {
                    id: task_id,
                    done: true,
                }),
                "Done lands the completion command, never a toggle"
            );
            assert!(
                rx.try_recv().is_err(),
                "exactly one command leaves the window"
            );

            // The drop leg: the engine applied the completion; the
            // fold's own re-derivation loses the firing (the domain's
            // `is_remindable` open gate).
            let mut settled = state.clone();
            settled
                .tasks
                .get_mut(&task_id)
                .expect("the watched task")
                .done = Some(fixture::PINNED_NOW);
            let after = taskboard_ui_slint::presentation::alarm_window_rows(
                &settled,
                &settled.settings.reminder_defaults(),
                fixture::harness_calendar(),
                fixture::PINNED_NOW,
            );
            assert!(
                after.iter().all(|row| row.task != Some(task_id)),
                "the completed firing leaves the awaiting set"
            );
        },
    );
}

/// US-1/S3 (W-2, #1893): Mute on the task-anchored row lands the
/// domain's mute command — exactly `SetTaskRemindersMuted
/// { task, muted: true }` — and the row drops under the muted gate.
/// The window offers mute only (no unmute — the UX plan's R-1 scope).
#[test]
fn us1_s3_mute_dispatches_set_task_reminders_muted_and_drops_the_row() {
    let (state, rows, _watched, _tea) = mixed_roster();
    let task_index = rows
        .iter()
        .position(|row| row.task.is_some())
        .expect("the task-anchored row is listed");
    let task_id = rows[task_index].task.expect("the Mute target");
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let (window, mut rx) = mount_alarm_window(rows.clone());
            window.invoke_alarm_row_mute(i32::try_from(task_index).expect("index fits"));
            assert_eq!(
                rx.try_recv(),
                Ok(taskboard_domain::StateCommand::SetTaskRemindersMuted {
                    task: task_id,
                    muted: true,
                }),
                "Mute lands the domain's mute command"
            );
            assert!(
                rx.try_recv().is_err(),
                "exactly one command leaves the window"
            );

            // The drop leg: the engine applied the mute; the fold's
            // own re-derivation loses the task's firings (the muted
            // set is task-shaped, `task_side_candidates`).
            let mut settled = state.clone();
            settled.reminders.muted.insert(task_id);
            let after = taskboard_ui_slint::presentation::alarm_window_rows(
                &settled,
                &settled.settings.reminder_defaults(),
                fixture::harness_calendar(),
                fixture::PINNED_NOW,
            );
            assert!(
                after.iter().all(|row| row.task != Some(task_id)),
                "the muted firing leaves the awaiting set"
            );
            assert!(
                after.iter().any(|row| row.alarm.is_some()),
                "the alarm-anchored twin is unaffected (mute is task-shaped)"
            );
        },
    );
}

/// US-1/S4 (W-4, R-1's contrast twin, #1893): the alarm-anchored row
/// keeps exactly its landed Dismiss / Snooze / Cancel — Done and Mute
/// refuse it (typed no-op), the timer verbs refuse the task-anchored
/// row, and the keyboard ladder speaks exactly the buttons'
/// constructors in both directions (click ≡ key).
#[test]
fn us1_s4_alarm_anchored_rows_keep_dismiss_snooze_cancel() {
    use slint::platform::WindowEvent;

    let (_state, rows, _watched, tea) = mixed_roster();
    let task_index = rows
        .iter()
        .position(|row| row.task.is_some())
        .expect("the task-anchored row is listed");
    let alarm_index = rows
        .iter()
        .position(|row| row.alarm == Some(tea))
        .expect("the alarm-anchored row is listed");
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let (window, mut rx) = mount_alarm_window(rows.clone());

            // Done/Mute refuse the alarm-anchored row (R-1's typed
            // half): the constructors return None, no command lands.
            window.invoke_alarm_row_done(i32::try_from(alarm_index).expect("index fits"));
            window.invoke_alarm_row_mute(i32::try_from(alarm_index).expect("index fits"));
            assert!(
                rx.try_recv().is_err(),
                "no Done/Mute on an alarm-anchored row"
            );

            // The timer verbs refuse the task-anchored row: the same
            // typed refusal, by the same constructors.
            window.invoke_dismiss(i32::try_from(task_index).expect("index fits"));
            window.invoke_snooze(i32::try_from(task_index).expect("index fits"));
            window.invoke_cancel(i32::try_from(task_index).expect("index fits"));
            assert!(
                rx.try_recv().is_err(),
                "no Dismiss/Snooze/Cancel on a task-anchored row"
            );

            // The alarm-anchored row's trio is pinned unchanged.
            window.invoke_dismiss(i32::try_from(alarm_index).expect("index fits"));
            assert!(matches!(
                rx.try_recv(),
                Ok(taskboard_domain::StateCommand::DismissReminder {
                    reminder: taskboard_domain::ReminderRef::Adhoc(id),
                    ..
                }) if id == tea
            ));
            window.invoke_snooze(i32::try_from(alarm_index).expect("index fits"));
            assert!(matches!(
                rx.try_recv(),
                Ok(taskboard_domain::StateCommand::SnoozeReminder { .. })
            ));
            window.invoke_cancel(i32::try_from(alarm_index).expect("index fits"));
            assert!(matches!(
                rx.try_recv(),
                Ok(taskboard_domain::StateCommand::CancelAdhocAlarm { alarm }) if alarm == tea
            ));

            // The keyboard ladder speaks the buttons' constructors:
            // `d` over the selected TASK row degrades to the typed
            // no-op; `d` over the selected ALARM row dismisses.
            window.set_selected_row(i32::try_from(task_index).expect("index fits"));
            window
                .window()
                .dispatch_event(WindowEvent::KeyPressed { text: "d".into() });
            assert!(
                rx.try_recv().is_err(),
                "the keyboard verb never exceeds the row's buttons"
            );
            window.set_selected_row(i32::try_from(alarm_index).expect("index fits"));
            window
                .window()
                .dispatch_event(WindowEvent::KeyPressed { text: "d".into() });
            assert!(matches!(
                rx.try_recv(),
                Ok(taskboard_domain::StateCommand::DismissReminder { .. })
            ));
        },
    );
}
