// SPDX-License-Identifier: MIT OR Apache-2.0
//! Strategies for the inter-actor message changesets.

use proptest::prelude::*;

use super::reminders::insistence_strategy;
use super::{string_strategy, timestamp_strategy};

/// The nine ruled kebab health-flag names, in the enum's declaration
/// order — the curated set's test-side enumeration (the reflection
/// strategies and table tests feed from it; the declaration-order pin
/// in `reflection.rs`'s tests keeps it synced).
#[must_use]
pub fn all_health_flag_names() -> Vec<&'static str> {
    vec![
        "migraine",
        "minor-headache",
        "medium-headache",
        "cold-or-flu",
        "allergies",
        "cramps",
        "poor-sleep",
        "overwhelmed",
        "good-day",
    ]
}

/// Sparse task changes.
pub fn task_changes_strategy() -> impl Strategy<Value = crate::messages::TaskChanges> {
    (
        prop::option::of(string_strategy()),
        prop::option::of(string_strategy()),
        prop::option::of(prop::option::of(timestamp_strategy())),
        prop::option::of(prop::option::of(timestamp_strategy())),
        prop::option::of(prop::option::of(super::entities::effort_strategy())),
        prop::option::of(prop::option::of(super::entities::importance_strategy())),
        prop::option::of(prop::option::of(super::entities::urgency_strategy())),
        prop::option::of(any::<bool>()),
    )
        .prop_map(
            |(title, description, duedate, scheduled, effort, importance, urgency, archived)| {
                crate::messages::TaskChanges {
                    title,
                    description,
                    duedate,
                    scheduled,
                    effort,
                    importance,
                    urgency,
                    recur: None,
                    kind: None,
                    archived,
                }
            },
        )
}

/// Sparse label changes.
pub fn label_changes_strategy() -> impl Strategy<Value = crate::messages::LabelChanges> {
    (
        prop::option::of(string_strategy()),
        prop::option::of(string_strategy().prop_map(crate::entities::Color::new)),
    )
        .prop_map(|(title, color)| crate::messages::LabelChanges { title, color })
}

/// An arbitrary [`StateCommand`]: ids are drawn from the full space (they
/// may reference entities that do not exist in the state under test —
/// exercising the typed-rejection paths), payloads are bounded strings
/// and sane orders.
/// # Panics
///
/// Panics only if chrono cannot represent the bounded span offsets —
/// a programming error, not an input condition.
#[allow(clippy::too_many_lines)] // one strategy arm per verb family
pub fn state_command_strategy() -> impl Strategy<Value = crate::messages::StateCommand> {
    use crate::messages::StateCommand;

    prop_oneof![
        // 10: task commands
        (
            string_strategy(),
            super::stack_id_strategy(),
            -100_i64..=100
        )
            .prop_map(|(title, stack, order)| StateCommand::CreateTask {
                title,
                stack,
                order
            },),
        (super::task_id_strategy(), super::task_changes_strategy())
            .prop_map(|(id, changes)| { StateCommand::UpdateTask { id, changes } }),
        (super::task_id_strategy(), any::<bool>())
            .prop_map(|(id, done)| StateCommand::SetTaskDone { id, done }),
        (
            super::task_id_strategy(),
            super::stack_id_strategy(),
            -100_i64..=100
        )
            .prop_map(|(id, stack, order)| StateCommand::MoveTask { id, stack, order },),
        // The unified move mint (ruling 39a): up to 4 members, any
        // stack, an excluded-grammar gap — the engine-level fold
        // proptests exercise the verb's totality/idempotence surface
        // for free (the typed-refusal paths are unit tests).
        (
            prop::collection::vec(super::task_id_strategy(), 0..=4),
            super::stack_id_strategy(),
            0_usize..=6,
        )
            .prop_map(|(tasks, stack, gap)| StateCommand::MoveTasksToGap {
                tasks,
                stack,
                gap
            }),
        super::task_id_strategy().prop_map(|id| StateCommand::DeleteTask { id }),
        // 5: stack commands
        (
            super::board_id_strategy(),
            string_strategy(),
            -100_i64..=100,
        )
            .prop_map(|(board, title, order)| StateCommand::CreateStack {
                board,
                title,
                order
            },),
        (super::stack_id_strategy(), string_strategy())
            .prop_map(|(id, new_title)| StateCommand::RenameStack { id, new_title }),
        super::stack_id_strategy().prop_map(|id| StateCommand::DeleteStack { id }),
        (super::stack_id_strategy(), -100_i64..=100)
            .prop_map(|(id, order)| StateCommand::MoveStack { id, order }),
        // 3: label commands
        (
            super::board_id_strategy(),
            string_strategy(),
            string_strategy(),
        )
            .prop_map(|(board, title, color)| {
                StateCommand::CreateLabel {
                    board,
                    title,
                    color: crate::entities::Color::new(color),
                }
            }),
        (super::label_id_strategy(), super::label_changes_strategy())
            .prop_map(|(id, changes)| StateCommand::UpdateLabel { id, changes }),
        super::label_id_strategy().prop_map(|id| StateCommand::DeleteLabel { id }),
        (super::task_id_strategy(), super::label_id_strategy())
            .prop_map(|(task, label)| StateCommand::AssignLabel { task, label }),
        (super::task_id_strategy(), super::label_id_strategy())
            .prop_map(|(task, label)| StateCommand::UnassignLabel { task, label }),
        // 2: board commands
        string_strategy().prop_map(|title| StateCommand::CreateBoard {
            title,
            color: crate::entities::Color::new("3366cc"),
        }),
        (super::board_id_strategy(), string_strategy())
            .prop_map(|(board, title)| StateCommand::RenameBoard { board, title }),
        (
            super::board_id_strategy(),
            super::remote_board_id_strategy(),
            string_strategy(),
        )
            .prop_map(|(board, remote, connector)| StateCommand::BindBoard {
                board,
                remote,
                connector: crate::ids::ConnectorId::from(connector),
            }),
        // 2: reminder commands
        (
            super::reminders::reminder_ref_strategy(),
            super::timestamp_strategy(),
            snooze_postpone_strategy(),
        )
            .prop_map(
                |(reminder, occurrence, postpone)| StateCommand::SnoozeReminder {
                    reminder,
                    occurrence,
                    postpone,
                }
            ),
        (super::task_id_strategy(), any::<bool>())
            .prop_map(|(task, muted)| StateCommand::SetTaskRemindersMuted { task, muted }),
        (
            super::task_id_strategy(),
            reminder_offset_strategy(),
            insistence_strategy(),
        )
            .prop_map(|(task, offset, insistence)| StateCommand::AddReminderRule {
                task,
                offset,
                at: None,
                insistence,
            }),
        super::task_id_strategy().prop_map(|task| StateCommand::ClearReminderRules { task }),
        // 5: tracking commands (DR-5/1)
        super::task_id_strategy().prop_map(|task| StateCommand::StartTracking {
            task,
            kind: crate::tracking::TimeEntryKind::Work
        }),
        Just(StateCommand::StopTracking),
        (
            super::task_id_strategy(),
            super::timestamp_strategy(),
            1_i64..=86_400,
        )
            .prop_map(|(task, start, span)| {
                // Valid spans only: the rejection paths are unit tests
                // (the strategy feeds the accepted sign domain, like the
                // snooze postpone).
                StateCommand::LogTime {
                    task,
                    start,
                    end: start + chrono::TimeDelta::try_seconds(span).unwrap(),
                    kind: crate::tracking::TimeEntryKind::Work,
                }
            }),
        (
            super::time_entry_id_strategy(),
            prop::option::of(super::timestamp_strategy()),
            prop::option::of(super::timestamp_strategy()),
        )
            .prop_map(|(id, start, end)| StateCommand::AdjustTimeEntry {
                id,
                start,
                end,
                kind: None
            }),
        super::time_entry_id_strategy().prop_map(|id| StateCommand::DeleteTimeEntry { id }),
        // 2: reflection commands (DR-7). Record feeds accepted sign
        // domains (a valid Day window, ratings in 1..=5, curated flags);
        // the rejection paths are unit tests.
        (
            prop::option::of(1_u8..=5),
            prop::option::of(1_u8..=5),
            prop::collection::vec(prop::sample::select(all_health_flag_names()), 0..9,),
            string_strategy(),
        )
            .prop_map(
                |(mood, energy, flag_names, text)| StateCommand::RecordReflection {
                    cadence: crate::reflection::ReviewCadence::Day,
                    day: chrono::NaiveDate::from_ymd_opt(2026, 11, 5).unwrap(),
                    window: (
                        chrono::TimeZone::with_ymd_and_hms(&chrono::Utc, 2026, 11, 5, 0, 0, 0)
                            .unwrap(),
                        chrono::TimeZone::with_ymd_and_hms(&chrono::Utc, 2026, 11, 6, 0, 0, 0)
                            .unwrap(),
                    ),
                    text,
                    mood,
                    energy,
                    flags: flag_names
                        .iter()
                        .filter_map(|f| crate::reflection::HealthFlag::parse_text_form(f))
                        .collect(),
                }
            ),
        (
            super::reflection_id_strategy(),
            prop::option::of(string_strategy()),
            prop::option::of(prop::option::of(1_u8..=5)),
            prop::option::of(prop::option::of(1_u8..=5)),
        )
            .prop_map(|(id, text, mood, energy)| StateCommand::UpdateReflection {
                id,
                text,
                mood,
                energy,
                flags_add: std::collections::BTreeSet::new(),
                flags_remove: std::collections::BTreeSet::new(),
            }),
        // 1: sync request
        Just(StateCommand::RequestSync),
    ]
}

/// A bounded positive postpone (1 s … 24 h): the planner rejects
/// non-positive ones, so the strategy feeds only the accepted sign domain.
fn snooze_postpone_strategy() -> impl Strategy<Value = chrono::TimeDelta> {
    (1_i64..=86_400).prop_map(|secs| chrono::TimeDelta::try_seconds(secs).unwrap())
}

/// A due-anchored reminder offset (−24 h … 0): `ReminderOffset` admits
/// only non-positive durations, so the strategy feeds only its sign
/// domain.
fn reminder_offset_strategy() -> impl Strategy<Value = crate::reminders::ReminderOffset> {
    (-86_400_i64..=0).prop_map(|secs| {
        crate::reminders::ReminderOffset::before(chrono::TimeDelta::try_seconds(secs).unwrap())
            .unwrap()
    })
}
