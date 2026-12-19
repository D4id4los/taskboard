// SPDX-License-Identifier: AGPL-3.0-only
//! `taskboard timers` (D-R9): the standalone alarm verb family over the
//! in-process core — add (`--in`/`--at`), list (a pure read of the rule
//! inventory), occurrences (the alarm window's awaiting rows,
//! display-only), cancel (uuid/prefix/label-prefix selector). The
//! two-lane shape of every verb family: one-shot wrappers boot the core
//! over [`crate::commands::tasks::with_core`], the `*_on` seams run on
//! a booted session core. Alarms are device-local: no sync lane
//! anywhere.

use std::sync::Arc;

use chrono::{DateTime, Utc};

use taskboard_domain::{AdhocAlarmId, AppState, CommandOutcome, StateCommand};
use taskboard_ui_slint::presentation::{AlarmRow, alarm_window_rows};

use crate::commands::CommandError;
use crate::commands::output::{
    TimerAddReceipt, TimerCancelReceipt, TimerOccurrenceRow, TimerOccurrences, TimerRow, TimersList,
};
use crate::config::AppConfig;
use crate::secrets::CredentialStore;

/// Boots the core and creates one alarm (the one-shot lane).
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub async fn add(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
    label: &str,
    when: taskboard_domain::AdhocWhen,
    insistence: taskboard_domain::Insistence,
) -> Result<TimerAddReceipt, CommandError> {
    let label = label.to_owned();
    crate::commands::tasks::with_core(config, store, async |app| {
        add_on(app, &label, when, insistence).await
    })
    .await
}

/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub async fn cancel(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
    selector: &str,
) -> Result<TimerCancelReceipt, CommandError> {
    let selector = selector.to_owned();
    crate::commands::tasks::with_core(config, store, async |app| cancel_on(app, &selector).await)
        .await
}

/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub async fn list(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
) -> Result<TimersList, CommandError> {
    crate::commands::tasks::with_core(config, store, async |app| Ok(list_on(app))).await
}

/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub async fn occurrences(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
) -> Result<TimerOccurrences, CommandError> {
    crate::commands::tasks::with_core(config, store, async |app| Ok(occurrences_on(app))).await
}

/// The `timers add` steps on a booted core (the session seam): execute
/// the create, project the receipt from the outcome + post-state — the
/// stamped `In` value is state truth (`fire_at` read back from the
/// alarms map, not an input echo; the `ReminderAddReceipt` projection
/// pattern).
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
///
/// # Panics
///
/// Only via `expect` on the post-execute row read: the create outcome
/// names the minted id, so the same-state projection cannot miss.
pub async fn add_on(
    app: &crate::App,
    label: &str,
    when: taskboard_domain::AdhocWhen,
    insistence: taskboard_domain::Insistence,
) -> Result<TimerAddReceipt, CommandError> {
    let outcome = app
        .engine
        .execute(StateCommand::CreateAdhocAlarm {
            label: label.to_owned(),
            when,
            insistence,
        })
        .await?;
    let CommandOutcome::AdhocAlarmCreated { alarm } = outcome else {
        return Err(CommandError::UnknownAdhocAlarm(label.to_owned()));
    };
    let state = app.engine.shared_state().load_full();
    let (fire_at, insistence) = state
        .reminders
        .alarms
        .get(&alarm)
        .map(|a| (a.fire_at, a.insistence))
        .expect("the create outcome names the minted alarm");
    Ok(TimerAddReceipt {
        alarm_id: alarm.as_uuid().to_string(),
        label: label.to_owned(),
        fire_at,
        insistence,
    })
}

/// The `timers cancel` steps on a booted core: resolve the selector,
/// project the **pre-execute** row (the row is gone post-execute — the
/// `TaskDeleteReceipt` pre-state precedent), execute the cancel.
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
///
/// # Panics
///
/// Only via `expect` on the pre-execute row read: resolution guarantees
/// the alarm exists in the same state snapshot the projection reads.
pub async fn cancel_on(
    app: &crate::App,
    selector: &str,
) -> Result<TimerCancelReceipt, CommandError> {
    let state = app.engine.shared_state().load_full();
    let alarm_id = resolve_alarm(&state, selector)?;
    let label = state
        .reminders
        .alarms
        .get(&alarm_id)
        .map(|a| a.label.clone())
        .expect("resolution guarantees the alarm exists");
    drop(state);
    app.engine
        .execute(StateCommand::CancelAdhocAlarm { alarm: alarm_id })
        .await?;
    Ok(TimerCancelReceipt {
        alarm_id: alarm_id.as_uuid().to_string(),
        label,
    })
}

/// Resolves an alarm selector against the alarms map (the
/// `resolve_rule` shape): exact alarm uuid → unique ≥8-char lowercased
/// uuid prefix ([`CommandError::AmbiguousAdhocAlarm`] on multi-hit) →
/// unique case-folded label prefix (full-label equality is the
/// zero-length-suffix case; [`CommandError::AmbiguousAdhocAlarm`] on
/// multi-hit). A uuid-shaped miss falls through to the label pass.
/// Label matching is `starts_with` — a prefix, not a substring.
///
/// # Errors
///
/// [`CommandError::UnknownAdhocAlarm`] / [`CommandError::AmbiguousAdhocAlarm`]
/// — typed, never text-matched in the engine.
pub fn resolve_alarm(state: &AppState, selector: &str) -> Result<AdhocAlarmId, CommandError> {
    let alarms = &state.reminders.alarms;
    if let Ok(uuid) = uuid::Uuid::parse_str(selector) {
        let id = AdhocAlarmId::from_uuid(uuid);
        if alarms.contains_key(&id) {
            return Ok(id);
        }
    }
    if selector.len() >= 8 {
        let needle = selector.to_lowercase();
        let hits: Vec<AdhocAlarmId> = alarms
            .keys()
            .filter(|id| id.as_uuid().to_string().starts_with(&needle))
            .copied()
            .collect();
        match hits.as_slice() {
            [id] => return Ok(*id),
            [] => {}
            [_, ..] => {
                return Err(CommandError::AmbiguousAdhocAlarm {
                    candidates: hits.iter().map(|id| id.as_uuid().to_string()).collect(),
                });
            }
        }
    }
    let needle = selector.to_lowercase();
    let hits: Vec<AdhocAlarmId> = alarms
        .values()
        .filter(|alarm| alarm.label.to_lowercase().starts_with(&needle))
        .map(|alarm| alarm.id)
        .collect();
    match hits.as_slice() {
        [id] => Ok(*id),
        [] => Err(CommandError::UnknownAdhocAlarm(selector.to_owned())),
        [_, ..] => Err(CommandError::AmbiguousAdhocAlarm {
            candidates: hits.iter().map(|id| id.as_uuid().to_string()).collect(),
        }),
    }
}

/// The `timers list` steps: a pure read of the published state, no
/// command. Rows in canonical `(fire_at, id)` order; `effective_at` is
/// the chain-walked fire instant (`taskboard_domain::alarm_occurrence`).
/// `now` is read at the command layer — the app boundary may read
/// clocks; the domain stays pure.
#[must_use]
pub fn list_on(app: &crate::App) -> TimersList {
    let state = app.engine.shared_state().load_full();
    TimersList {
        timers: timer_rows(&state, chrono::Utc::now()),
    }
}

/// The `timers occurrences` steps: a display-only read of the alarm
/// window's awaiting rows over the same fold the window mounts
/// ([`alarm_window_rows`] — one projection, two frontends; this is the
/// CLI frontend). No command is dispatched and nothing is recorded —
/// the window's ack verbs are the mutation family's. One `now` capture
/// per invocation (the `list_on` law); the reminder defaults come off
/// the published settings (the window's own source,
/// `alarms.rs::run_alarm_pass`), and the day calendar is the CLI
/// family's `AppConfig::resolved_day_calendar()` seam (it feeds only
/// tracker nudges, which this fold's filter drops).
#[must_use]
pub fn occurrences_on(app: &crate::App) -> TimerOccurrences {
    let now = chrono::Utc::now();
    let state = app.engine.shared_state().load_full();
    let rows = alarm_window_rows(
        &state,
        &state.settings.reminder_defaults(),
        app.config.resolved_day_calendar(),
        now,
    );
    TimerOccurrences {
        occurrences: occurrence_rows(&rows),
    }
}

/// Projects the alarms map onto list rows, canonical `(fire_at, id)`.
#[must_use]
pub fn timer_rows(state: &AppState, now: DateTime<Utc>) -> Vec<TimerRow> {
    let mut alarms: Vec<&taskboard_domain::AdhocAlarm> = state.reminders.alarms.values().collect();
    alarms.sort_by_key(|a| (a.fire_at, a.id));
    alarms
        .iter()
        .filter_map(|alarm| {
            let effective_at = taskboard_domain::alarm_occurrence(&state.reminders, alarm.id)?;
            let delta = effective_at.signed_duration_since(now);
            let remaining = (delta > chrono::TimeDelta::zero()).then_some(delta);
            Some(TimerRow {
                alarm_id: alarm.id.as_uuid().to_string(),
                label: alarm.label.clone(),
                fire_at: alarm.fire_at,
                effective_at,
                overdue: effective_at <= now,
                remaining,
                insistence: alarm.insistence,
            })
        })
        .collect()
}

/// Maps the window's rows onto the wire projection — a pure field fold
/// in the producer's own order. The insistence rung is the producer's
/// derivation, not a guess: [`alarm_window_rows`] filters to
/// `Insistence::Alarm` payloads only, so every row it returns is
/// alarm-insistent.
#[must_use]
pub fn occurrence_rows(rows: &[AlarmRow]) -> Vec<TimerOccurrenceRow> {
    rows.iter()
        .map(|row| TimerOccurrenceRow {
            // The fold's option-carrying ids ride verbatim (Decision
            // 26.5, #1893): exactly one is present per row.
            alarm_id: row.alarm.map(|alarm| alarm.as_uuid().to_string()),
            task_id: row.task.map(|task| task.as_uuid().to_string()),
            reminder: row.reminder,
            occurrence: row.occurrence,
            title: row.title.clone(),
            insistence: taskboard_domain::Insistence::Alarm,
        })
        .collect()
}

/// The human-readable `list` rendering.
#[must_use]
pub fn render_text_list(list: &TimersList) -> String {
    use std::fmt::Write as _;
    if list.timers.is_empty() {
        return "no timers".to_owned();
    }
    list.timers
        .iter()
        .map(|row| {
            let mut line = format!(
                "{}  fires at {} (alarm {})",
                row.label,
                row.effective_at.to_rfc3339(),
                row.alarm_id
            );
            if row.insistence == taskboard_domain::Insistence::Alarm {
                let _ = write!(line, " [alarm]");
            }
            if row.overdue {
                let _ = write!(line, " [overdue]");
            }
            line
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The human-readable `occurrences` rendering. No elapsed phrase — the
/// window itself renders one at its own render time; this lane carries
/// state truth only, so two reads of an unchanged state render
/// identically.
#[must_use]
pub fn render_text_occurrences(list: &TimerOccurrences) -> String {
    use std::fmt::Write as _;
    if list.occurrences.is_empty() {
        return "no occurrences awaiting".to_owned();
    }
    list.occurrences
        .iter()
        .map(|row| {
            // The row's owning id (the fold's split): the alarm for a
            // timer row, the task for a rule firing — a script can
            // correlate either against `timers list` / the board.
            let target = row
                .alarm_id
                .as_deref()
                .map(|id| format!("(alarm {id})"))
                .or_else(|| row.task_id.as_deref().map(|id| format!("(task {id})")))
                .unwrap_or_default();
            let mut line = format!(
                "{}  fired at {} {}",
                row.title,
                row.occurrence.to_rfc3339(),
                target
            );
            if row.insistence == taskboard_domain::Insistence::Alarm {
                let _ = write!(line, " [alarm]");
            }
            line
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The human-readable `add` receipt (the stamped value, not an echo).
#[must_use]
pub fn render_text_add(receipt: &TimerAddReceipt) -> String {
    use std::fmt::Write as _;
    let mut line = format!(
        "timer \"{}\" set for {} (alarm {})",
        receipt.label,
        receipt.fire_at.to_rfc3339(),
        receipt.alarm_id
    );
    if receipt.insistence == taskboard_domain::Insistence::Alarm {
        let _ = write!(line, " [alarm]");
    }
    line
}

/// The human-readable `cancel` receipt.
#[must_use]
pub fn render_text_cancel(receipt: &TimerCancelReceipt) -> String {
    format!(
        "cancelled timer \"{}\" ({})",
        receipt.label, receipt.alarm_id
    )
}

/// One resolved `timers` invocation: the clap subcommand collapsed to
/// exactly one mode.
#[derive(Debug, Clone)]
pub enum TimersInvocation {
    /// `add <label> --in/--at`.
    Add {
        /// The notification label.
        label: String,
        /// The timing flag pair (clap enforces exactly one).
        when: taskboard_domain::AdhocWhen,
        /// The explicit `--insistence` value; `Normal` when `None`.
        insistence: taskboard_domain::Insistence,
    },
    /// `list` (pure read).
    List,
    /// `occurrences` (display-only read of the alarm window's awaiting
    /// rows).
    Occurrences,
    /// `cancel <selector>`.
    Cancel(String),
}

/// Collapses the clap subcommand into exactly one invocation. One
/// definition site for both dispatch lanes.
#[must_use]
pub fn collapse(cmd: crate::cli::TimersCmd) -> Option<TimersInvocation> {
    match cmd {
        crate::cli::TimersCmd::Add {
            timer_label: label,
            in_,
            at,
            insistence,
        } => {
            let when = match (in_, at) {
                (Some(dur), _) => taskboard_domain::AdhocWhen::In(dur),
                (None, Some(at)) => taskboard_domain::AdhocWhen::At(at),
                // Unreachable through clap (a required group); the
                // `None` keeps `collapse` total for direct calls.
                (None, None) => return None,
            };
            Some(TimersInvocation::Add {
                label,
                when,
                insistence: insistence.unwrap_or_default(),
            })
        }
        crate::cli::TimersCmd::List => Some(TimersInvocation::List),
        crate::cli::TimersCmd::Occurrences => Some(TimersInvocation::Occurrences),
        crate::cli::TimersCmd::Cancel { selector } => Some(TimersInvocation::Cancel(selector)),
    }
}

/// The one-shot `timers` dispatch: the mode switch over
/// [`super::run_core`], each mode with its own handler and renderer.
pub async fn timers_command(
    io: &mut crate::commands::CommandIo<'_>,
    config_path: Option<std::path::PathBuf>,
    invocation: TimersInvocation,
) -> u8 {
    match invocation {
        TimersInvocation::List => {
            super::run_core(
                io,
                config_path,
                render_text_list,
                |config, store| async move { list(config, store).await },
            )
            .await
        }
        TimersInvocation::Occurrences => {
            super::run_core(
                io,
                config_path,
                render_text_occurrences,
                |config, store| async move { occurrences(config, store).await },
            )
            .await
        }
        TimersInvocation::Cancel(selector) => {
            super::run_core(
                io,
                config_path,
                render_text_cancel,
                move |config, store| async move { cancel(config, store, &selector).await },
            )
            .await
        }
        TimersInvocation::Add {
            label,
            when,
            insistence,
        } => super::run_core(
            io,
            config_path,
            render_text_add,
            move |config, store| async move { add(config, store, &label, when, insistence).await },
        )
        .await,
    }
}

/// The session-lane mode switch (`dispatch_line`): pure core reads and
/// mutations, no boot.
pub async fn timers_line(
    app: &crate::App,
    io: &mut crate::commands::CommandIo<'_>,
    invocation: TimersInvocation,
) -> u8 {
    match invocation {
        TimersInvocation::List => {
            crate::commands::emit_result(io, Ok(list_on(app)), render_text_list)
        }
        TimersInvocation::Occurrences => {
            crate::commands::emit_result(io, Ok(occurrences_on(app)), render_text_occurrences)
        }
        TimersInvocation::Cancel(selector) => {
            crate::commands::emit_result(io, cancel_on(app, &selector).await, render_text_cancel)
        }
        TimersInvocation::Add {
            label,
            when,
            insistence,
        } => crate::commands::emit_result(
            io,
            add_on(app, &label, when, insistence).await,
            render_text_add,
        ),
    }
}

#[cfg(test)]
mod timer_rows_tests {
    use super::*;
    use chrono::TimeDelta;
    use taskboard_domain::Insistence;
    use uuid::Uuid;

    fn alarm(raw: u128, fire_at: DateTime<Utc>) -> taskboard_domain::AdhocAlarm {
        taskboard_domain::AdhocAlarm {
            id: AdhocAlarmId::from_uuid(Uuid::from_u128(raw)),
            label: format!("alarm {raw:x}"),
            fire_at,
            insistence: Insistence::Normal,
            created_at: crate::test_support::frozen_now(),
        }
    }

    fn state_with(alarms: &[taskboard_domain::AdhocAlarm]) -> AppState {
        let mut state = AppState::default();
        for a in alarms {
            state.reminders.alarms.insert(a.id, a.clone());
        }
        state
    }

    /// The boundary table (plan §3 #19): a future alarm carries
    /// `remaining` and is not overdue; the *exact* instant is the cut —
    /// `remaining` collapses to `None` while `overdue` flips `true`
    /// (both `delta > 0` and `effective_at <= now` flips die here); the
    /// past is overdue with no remaining.
    #[test]
    fn timer_rows_boundaries_future_exact_and_past() {
        let now = crate::test_support::frozen_now();
        let future = now + TimeDelta::try_seconds(60).unwrap();
        let state = state_with(&[alarm(1, future)]);
        let rows = timer_rows(&state, now);
        assert_eq!(rows.len(), 1);
        assert!(!rows[0].overdue);
        assert_eq!(rows[0].remaining, Some(TimeDelta::try_seconds(60).unwrap()));

        let state = state_with(&[alarm(1, now)]);
        let rows = timer_rows(&state, now);
        assert!(rows[0].overdue, "the exact instant is the overdue cut");
        assert_eq!(rows[0].remaining, None, "zero delta carries no remaining");

        let state = state_with(&[alarm(1, now - TimeDelta::try_seconds(60).unwrap())]);
        let rows = timer_rows(&state, now);
        assert!(rows[0].overdue);
        assert_eq!(rows[0].remaining, None);
    }

    /// Rows render in canonical `(fire_at, id)` order regardless of map
    /// insertion order.
    #[test]
    fn timer_rows_sort_by_fire_at_then_id() {
        let now = crate::test_support::frozen_now();
        let t = |s: i64| now + TimeDelta::try_seconds(s).unwrap();
        let early = alarm(2, t(10));
        let late = alarm(1, t(20));
        let late_twin = alarm(3, t(20));
        let state = state_with(&[late, late_twin, early]);
        let rows = timer_rows(&state, now);
        let ids: Vec<u128> = rows
            .iter()
            .map(|r| Uuid::parse_str(&r.alarm_id).unwrap().as_u128())
            .collect();
        assert_eq!(ids, vec![2, 1, 3], "(fire_at, id) ascending");
    }

    /// Adhoc alarms are always occurrence-bearing (`alarm_occurrence`
    /// of an existing alarm row is `Some`), so the `filter_map`'s
    /// `None` leg is defensive — no test row can mint it; noted per the
    /// plan's no-quality-ceilings law rather than force-fed.
    #[test]
    fn every_stored_alarm_yields_a_row() {
        let now = crate::test_support::frozen_now();
        let state = state_with(&[alarm(1, now), alarm(2, now)]);
        assert_eq!(timer_rows(&state, now).len(), 2);
    }
}

#[cfg(test)]
mod occurrence_row_tests {
    //! The twin's wire ids mirror the fold's option-carrying split
    //! (Decision 26.5, #1893): exactly one of `alarm_id`/`task_id` is
    //! present per row — the alarm-anchored row keeps its Cancel
    //! target, the task-anchored row names the Done/Mute target.
    use super::*;

    #[test]
    fn occurrence_rows_split_the_row_kind_into_the_wire_ids() {
        use taskboard_ui_slint::presentation::AlarmRow;
        let alarm_id =
            taskboard_domain::AdhocAlarmId::from_uuid(uuid::Uuid::from_u128(0x1893_000a));
        let task_id = taskboard_domain::TaskId::from_uuid(uuid::Uuid::from_u128(0x1893_000b));
        let alarm_row = AlarmRow {
            alarm: Some(alarm_id),
            task: None,
            reminder: taskboard_domain::ReminderRef::Adhoc(alarm_id),
            occurrence: chrono::Utc::now(),
            title: "tea".to_owned(),
        };
        let task_row = AlarmRow {
            alarm: None,
            task: Some(task_id),
            reminder: taskboard_domain::ReminderRef::Rule(
                taskboard_domain::ReminderRuleId::from_uuid(uuid::Uuid::from_u128(0x1893_000c)),
            ),
            occurrence: chrono::Utc::now(),
            title: "oil change".to_owned(),
        };
        let rows = occurrence_rows(&[alarm_row, task_row]);
        assert_eq!(rows.len(), 2);
        assert_eq!(
            rows[0].alarm_id,
            Some(alarm_id.as_uuid().to_string()),
            "the timer row keeps its Cancel target"
        );
        assert_eq!(rows[0].task_id, None, "an alarm row names no task");
        assert_eq!(
            rows[1].task_id,
            Some(task_id.as_uuid().to_string()),
            "the rule firing names the Done/Mute target"
        );
        assert_eq!(rows[1].alarm_id, None, "a rule firing has no alarm");
    }

    /// The wire-compat law (Decision 26.5, #1893): an alarm-anchored
    /// row serializes byte-identically to the pre-#1893 shape — the
    /// new `task_id` key exists only on the new task-anchored kind
    /// (absent, not null, on the old kind), so a pre-#1893 JSON
    /// consumer of `timers occurrences` sees its rows unchanged.
    /// Field order is the declaration order, pinned verbatim.
    #[test]
    fn alarm_rows_serialize_the_pre_1893_wire_shape() {
        use chrono::TimeZone as _;
        use taskboard_ui_slint::presentation::AlarmRow;
        let alarm_id =
            taskboard_domain::AdhocAlarmId::from_uuid(uuid::Uuid::from_u128(0x1893_000a));
        let alarm_row = AlarmRow {
            alarm: Some(alarm_id),
            task: None,
            reminder: taskboard_domain::ReminderRef::Adhoc(alarm_id),
            occurrence: chrono::Utc
                .with_ymd_and_hms(2030, 4, 1, 10, 0, 0)
                .single()
                .expect("the pinned instant"),
            title: "tea".to_owned(),
        };
        let rows = occurrence_rows(&[alarm_row]);
        let json = serde_json::to_string(&rows[0]).expect("the row serializes");
        assert_eq!(
            json,
            format!(
                "{{\"alarm_id\":\"{}\",\"reminder\":{{\"Adhoc\":\"{}\"}},\
                 \"occurrence\":\"2030-04-01T10:00:00Z\",\"title\":\"tea\",\
                 \"insistence\":\"alarm\"}}",
                alarm_id.as_uuid(),
                alarm_id.as_uuid(),
            ),
            "the alarm-anchored row's wire shape is the pre-#1893 five fields, in order"
        );
        // The task-anchored kind names both ids: the new key present,
        // the alarm id null (a shape no pre-#1893 consumer ever saw —
        // the kind did not exist).
        let task_row = AlarmRow {
            alarm: None,
            task: Some(taskboard_domain::TaskId::from_uuid(uuid::Uuid::from_u128(
                0x1893_000b,
            ))),
            reminder: taskboard_domain::ReminderRef::Rule(
                taskboard_domain::ReminderRuleId::from_uuid(uuid::Uuid::from_u128(0x1893_000c)),
            ),
            occurrence: chrono::Utc
                .with_ymd_and_hms(2030, 4, 1, 10, 0, 0)
                .single()
                .expect("the pinned instant"),
            title: "oil change".to_owned(),
        };
        let rows = occurrence_rows(&[task_row]);
        let json = serde_json::to_string(&rows[0]).expect("the row serializes");
        let value: serde_json::Value = serde_json::from_str(&json).expect("the json parses");
        assert_eq!(
            value["task_id"],
            taskboard_domain::TaskId::from_uuid(uuid::Uuid::from_u128(0x1893_000b))
                .as_uuid()
                .to_string(),
            "the task-anchored row names the Done/Mute target"
        );
        assert!(value["alarm_id"].is_null(), "a rule firing has no alarm id");
    }
}
