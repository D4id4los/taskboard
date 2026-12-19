// SPDX-License-Identifier: AGPL-3.0-only

//! The alarm window's task-rule seams (Decision 26.5, #1893): the
//! Done / Mute pair's index-keyed appliers — the same command-target
//! convention the window's timer verbs use (the shared rows cell,
//! index-resolved, one command per press), installed from the
//! seam-install family beside the notification surface's done/mute
//! twins over the shared applier builder ([`crate::alarms::
//! alarm_row_applier`], one body for the timer verbs and this pair).
//! The pure kind-total constructors own every decision, so the
//! buttons and any keyboard route over the same callbacks degrade
//! identically (click ≡ key): a stray index, a kind-refusing row,
//! and a full inbox are the typed no-op / logged drop, never a
//! panic, never a wrong-surface command.

use std::cell::RefCell;
use std::rc::Rc;

use tokio::sync::mpsc;

use taskboard_domain::StateCommand;

use crate::AlarmWindow;
use crate::presentation;

/// Installs the task-anchored row's two verbs (Decision 26.5):
/// `alarm-row-done` and `alarm-row-mute`, index-keyed over the shared
/// rows cell — the alarm window's existing command-target convention.
/// Called from `install_alarm_callbacks_with_sink` (the one install
/// entry the window has); the constructors are
/// [`presentation::alarm_row_done_command`] /
/// [`presentation::alarm_row_mute_command`], so an alarm-anchored row
/// refuses both (R-1: no Done/Mute on the timer rows). The index-keyed
/// applier is the shared [`crate::alarms::alarm_row_applier`] — the
/// timer verbs' one body.
pub fn install_alarm_task_rule_seams(
    window: &AlarmWindow,
    commands: &mpsc::Sender<StateCommand>,
    rows: &Rc<RefCell<Vec<presentation::AlarmRow>>>,
) {
    window.on_alarm_row_done(crate::alarms::alarm_row_applier(
        rows,
        commands,
        "done",
        presentation::alarm_row_done_command,
    ));
    window.on_alarm_row_mute(crate::alarms::alarm_row_applier(
        rows,
        commands,
        "mute",
        presentation::alarm_row_mute_command,
    ));
}
