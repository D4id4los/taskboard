// SPDX-License-Identifier: AGPL-3.0-only

//! The task-lifecycle CLI verb family, grouped into one binary (#1070,
//! plan §3.2): editing/undo/journal/track/timers/reminders/repeat/
//! habits verb ceremonies. Members are verbatim moves living under
//! `tests/cli/`. The shared `common` module resolves once at this root.

// The shared helpers module, declared exactly once per merged binary:
// a per-member `mod common` copy (each member's old standalone
// preamble) trips `clippy::duplicate_mod` under `--all-targets -D
// warnings` and multiplies any process-global helper state. Members
// consume it via `use crate::common;`.
#[path = "common/mod.rs"]
mod common;

#[path = "cli/cli_config_facts.rs"]
mod cli_config_facts;
#[path = "cli/cli_editing.rs"]
mod cli_editing;
#[path = "cli/cli_exit_codes.rs"]
mod cli_exit_codes;
#[path = "cli/cli_habits.rs"]
mod cli_habits;
#[path = "cli/cli_journal.rs"]
mod cli_journal;
#[path = "cli/cli_pause_span.rs"]
mod cli_pause_span;
#[path = "cli/cli_reminders.rs"]
mod cli_reminders;
#[path = "cli/cli_repeat.rs"]
mod cli_repeat;
#[path = "cli/cli_review_stats.rs"]
mod cli_review_stats;
#[path = "cli/cli_tasks_json.rs"]
mod cli_tasks_json;
#[path = "cli/cli_tasks_show.rs"]
mod cli_tasks_show;
#[path = "cli/cli_timers.rs"]
mod cli_timers;
#[path = "cli/cli_track.rs"]
mod cli_track;
#[path = "cli/cli_track_reopen.rs"]
mod cli_track_reopen;
#[path = "cli/cli_undo.rs"]
mod cli_undo;
