// SPDX-License-Identifier: AGPL-3.0-only

//! The alarm window's task-rule seams (Decision 26.5, #1893): the
//! Done / Mute pair's index-keyed appliers — the same command-target
//! convention the window's timer verbs use (the shared rows cell,
//! index-resolved, one command per press), homed in the seam-install
//! family beside the notification surface's done/mute twins. The
//! pure kind-total constructors own every decision, so the buttons
//! and any keyboard route over the same callbacks degrade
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
/// refuses both (R-1: no Done/Mute on the timer rows).
pub fn install_alarm_task_rule_seams(
    window: &AlarmWindow,
    commands: &mpsc::Sender<StateCommand>,
    rows: &Rc<RefCell<Vec<presentation::AlarmRow>>>,
) {
    /// Resolves a button index to its row (a stray index degrades to
    /// a no-op), then dispatches one command; a kind-refusing
    /// constructor and a full inbox are the same logged-drop
    /// degradation family the timer verbs use.
    fn on_row(
        rows: &Rc<RefCell<Vec<presentation::AlarmRow>>>,
        sender: &mpsc::Sender<StateCommand>,
        action: &'static str,
        command: impl Fn(&presentation::AlarmRow) -> Option<StateCommand> + 'static,
    ) -> impl Fn(i32) + 'static {
        let sink = Rc::clone(rows);
        let sender = sender.clone();
        move |index| {
            let Ok(index) = usize::try_from(index) else {
                return;
            };
            let Some(row) = sink.borrow().get(index).cloned() else {
                return;
            };
            let Some(command) = command(&row) else {
                return;
            };
            if let Err(err) = sender.try_send(command) {
                tracing::warn!(%err, "alarm window: {action} command dropped");
            }
        }
    }
    window.on_alarm_row_done(on_row(rows, commands, "done", |row| {
        presentation::alarm_row_done_command(row)
    }));
    window.on_alarm_row_mute(on_row(rows, commands, "mute", |row| {
        presentation::alarm_row_mute_command(row)
    }));
}
