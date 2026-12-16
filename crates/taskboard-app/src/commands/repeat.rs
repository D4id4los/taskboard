// SPDX-License-Identifier: AGPL-3.0-only
//! `taskboard tasks repeat` (DR-6/4, origin §3.7's verbs): set a
//! recurring-series rule (`--daily`/`--weekly`/`--monthly`, with
//! optional `--until`/`--count` bounds) or stop repeating (`--off`) —
//! both riding [`StateCommand::UpdateTask`]'s `recur` field family; no
//! new `StateCommand` exists for this surface. The two-lane shape of
//! every verb family: one-shot wrappers boot the core over
//! [`crate::commands::tasks::with_core`], the `*_on` seams run on a
//! booted session core.

use std::sync::Arc;

use chrono::Utc;

use taskboard_domain::{
    DraftBound, DraftPattern, EveryWeeks, MonthlyAnchor, RecurBound, RecurRule, StateCommand,
    TaskChanges, WeekdaySet, next_live_after, next_occurrence,
};

use crate::cli::{MonthlyFlag, RepeatArgs, TasksCmd, WeekdaysFlag};
use crate::commands::CommandError;
use crate::commands::output::{
    RecurPausePostureView, RecurPauseSpanView, RecurPreviewView, RecurRuleReceipt, RepeatReceipt,
};
use crate::config::AppConfig;
use crate::secrets::CredentialStore;

/// One resolved `tasks repeat` invocation: the clap flags collapsed to
/// exactly one mode (clap enforces the coherence). The bare-flag
/// defaults (`--weekly`/`--monthly` without a value) stay `Option`
/// through the collapse — they need the resolved task and the
/// calendar, which exist only handler-side.
#[derive(Debug, Clone)]
pub enum RepeatInvocation {
    /// `--preview <task>`: the pure-read projection mode (US-3, the
    /// RC-4 CLI twin). The dispatchers route it to [`preview_on`]; it
    /// never reaches the mutation pipeline below.
    Preview {
        /// The task selector.
        task: String,
    },
    /// `--off <task>`: clear the rule; the head stays an ordinary task.
    Off {
        /// The task selector.
        task: String,
    },
    /// `--pause <task> <date> [--from <date>]` | `--resume <task>`:
    /// the series pause verb (issue #506 + the time-storage round's
    /// C4-7) — collapses to [`StateCommand::PauseSeries`], the one
    /// field the verb moves.
    Pause {
        /// The task selector.
        task: String,
        /// The inclusive pause-through date; `None` resumes.
        until: Option<chrono::NaiveDate>,
        /// The pause's start date (`None` = today, the ruled default).
        from: Option<chrono::NaiveDate>,
    },
    /// A pattern (exactly one, clap-enforced) plus an optional bound.
    Set {
        /// The task selector.
        task: String,
        /// The interval grammar.
        pattern: PatternSpec,
        /// Where the series stops.
        bound: BoundSpec,
    },
}

/// The collapsed pattern: the explicit flags; the bare-flag defaults
/// remain `None` for handler-side resolution against the reference
/// date.
#[derive(Debug, Clone)]
pub enum PatternSpec {
    /// Every N days.
    Daily(taskboard_domain::EveryDays),
    /// On the given weekdays of every `interval`-th week;
    /// `on: None` = the task's own weekday.
    Weekly {
        /// The week interval.
        interval: EveryWeeks,
        /// The explicit weekday set, if any.
        on: Option<WeekdaySet>,
    },
    /// Monthly; `on: None` = the task's own day-of-month.
    Monthly {
        /// The explicit anchor, if any.
        on: Option<MonthlyAnchor>,
    },
}

/// The collapsed bound.
#[derive(Debug, Clone)]
pub enum BoundSpec {
    /// No bound.
    None,
    /// No member after this inclusive local date.
    Until(chrono::NaiveDate),
    /// At most N completed occurrences (engine-evaluated).
    Count(taskboard_domain::OccurrenceCount),
}

/// Collapses the clap flag tuple into exactly one invocation (clap
/// enforces the coherence: exactly one mode, bounds require the
/// pattern). One definition site for both dispatch lanes.
///
/// # Panics
///
/// Only via `EveryWeeks::new(1)`'s `expect`: 1 is in the mint's domain
/// by construction (the `--weekly` default interval).
#[must_use]
pub fn collapse(cmd: TasksCmd) -> Option<RepeatInvocation> {
    let args = match cmd {
        TasksCmd::Repeat(args) => args,
        // Exhaustive without a wildcard so the let-else rewrite lint
        // stays quiet (a let-else cannot destructure here).
        TasksCmd::List { .. }
        | TasksCmd::Show { .. }
        | TasksCmd::Add { .. }
        | TasksCmd::Done { .. }
        | TasksCmd::Move { .. }
        | TasksCmd::Edit { .. }
        | TasksCmd::Delete { .. }
        | TasksCmd::Label { .. }
        | TasksCmd::Unlabel { .. }
        | TasksCmd::Undo { mode: _ }
        | TasksCmd::Redo {
            mode: _,
            confirm: _,
        }
        | TasksCmd::History { .. }
        | TasksCmd::Remind { .. }
        | TasksCmd::Rules { .. } => return None,
    };
    let RepeatArgs {
        task,
        mode,
        preview,
        every_weeks,
        until,
        count,
        from,
    } = args;
    // The preview guard comes first (chunk-2 D1): the flag's clap
    // conflicts make the mode exclusive, and a preview invocation never
    // folds into a mutation mode (total for direct calls, like every
    // arm here).
    if preview {
        return Some(RepeatInvocation::Preview { task });
    }
    if mode.off {
        return Some(RepeatInvocation::Off { task });
    }
    if let Some(date) = mode.pause {
        // A resume-collapse (`--resume` with `--from`) is clap-excluded
        // (the `--from` conflicts arm); `from` rides only the pause.
        return Some(RepeatInvocation::Pause {
            task,
            until: Some(date),
            from,
        });
    }
    if mode.resume {
        return Some(RepeatInvocation::Pause {
            task,
            until: None,
            from: None,
        });
    }
    let pattern = if let Some(daily) = mode.daily {
        PatternSpec::Daily(daily)
    } else if let Some(weekly) = mode.weekly {
        PatternSpec::Weekly {
            interval: every_weeks.unwrap_or_else(
                // `--weekly` without `--every-weeks` is every week; 1 is
                // in the mint's domain by construction.
                || EveryWeeks::new(1).expect("1 is a valid week interval"),
            ),
            on: match weekly {
                WeekdaysFlag::TaskWeekday => None,
                WeekdaysFlag::Days(days) => Some(days),
            },
        }
    } else {
        // The group guarantees one of the four arms; the last pattern
        // flag is the only survivor here.
        PatternSpec::Monthly {
            on: match mode.monthly? {
                MonthlyFlag::TaskDay => None,
                MonthlyFlag::Anchor(anchor) => Some(anchor),
            },
        }
    };
    let bound = match (until, count) {
        (Some(date), _) => BoundSpec::Until(date),
        (_, Some(n)) => BoundSpec::Count(n),
        (None, None) => BoundSpec::None,
    };
    Some(RepeatInvocation::Set {
        task,
        pattern,
        bound,
    })
}

/// Boots the core and runs one repeat mode (the one-shot lane).
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub async fn repeat(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
    invocation: RepeatInvocation,
) -> Result<RepeatReceipt, CommandError> {
    crate::commands::tasks::with_core(config, store, async |app| repeat_on(app, invocation).await)
        .await
}

/// The `tasks repeat` steps on a booted core (the session seam):
/// resolve the task, derive the anchor through the booted config's day
/// calendar (scheduled → duedate → window-today; never a raw-UTC date
/// treated as local), assemble the rule, and ride `UpdateTask`.
///
/// Guards (app-layer by ruling — the engine never learns of them):
/// setting a pattern on a **done** task is refused typed (`--off` works
/// on any live task — clearing a dead rule is honest cleanup); archived
/// tasks are live and repeatable.
///
/// Re-repeat semantics (D-S4): a task already carrying a rule keeps
/// `series` and `continued_from` (the user is re-scheduling the
/// series, not founding a new one — a minted id would reset the
/// engine's `Count` history); a plain task mints a fresh `SeriesId`
/// in the domain assembly. The anchor is never touched.
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
///
/// # Panics
///
/// Only via the routing-invariant arm: [`RepeatInvocation::Preview`]
/// never reaches the mutation pipeline (the dispatchers'
/// `repeat_command`/`repeat_line` mode switch routes it to
/// [`preview_on`], the timers-family shape).
pub async fn repeat_on(
    app: &crate::App,
    invocation: RepeatInvocation,
) -> Result<RepeatReceipt, CommandError> {
    let now = Utc::now();
    let state = app.engine.shared_state().load_full();
    let (selector, task_id) = match &invocation {
        RepeatInvocation::Off { task }
        | RepeatInvocation::Pause { task, .. }
        | RepeatInvocation::Set { task, .. } => (
            task.clone(),
            crate::commands::tasks::resolve_task(&state, task)?,
        ),
        RepeatInvocation::Preview { .. } => {
            unreachable!("the dispatch mode switch routes Preview to the preview seams")
        }
    };
    let task = state
        .tasks
        .get(&task_id)
        .filter(|t| t.is_live())
        .ok_or_else(|| CommandError::UnknownTask(selector.clone()))?;
    if let RepeatInvocation::Pause { until, from, .. } = &invocation {
        // The pause verb rides the domain command; the commanded span
        // resolves on the CLI's calendar (`resolve_planned_pause`, the
        // ruled adapter-side instants; the `--from` start rides the
        // same resolution — the time-storage round's C4-7) and the
        // engine's typed rejections (rule-less head, backdated span or
        // start) surface as CommandError verbatim.
        let pause = until.map(|through| {
            crate::commands::resolve_planned_pause(
                app.config.resolved_day_calendar(),
                through,
                now,
                *from,
            )
        });
        app.engine
            .execute(StateCommand::PauseSeries {
                head: task_id,
                pause,
            })
            .await?;
        let state = app.engine.shared_state().load_full();
        let task = state
            .tasks
            .get(&task_id)
            .filter(|t| t.is_live())
            .ok_or_else(|| CommandError::UnknownTask(task_id.as_uuid().to_string()))?;
        return Ok(repeat_receipt(
            task,
            task_id,
            app.config.resolved_day_calendar(),
            now,
        ));
    }
    let recur = assemble_rule(
        &invocation,
        task,
        &selector,
        app.config.resolved_day_calendar(),
        now,
    )?;
    drop(state);
    app.engine
        .execute(StateCommand::UpdateTask {
            id: task_id,
            changes: TaskChanges {
                recur: Some(recur),
                ..TaskChanges::default()
            },
        })
        .await?;
    // Post-state truth is what the receipt reports (the mute-receipt
    // precedent): a repeated `--off` that found nothing to clear is an
    // accepted same-value write.
    let state = app.engine.shared_state().load_full();
    let task = state
        .tasks
        .get(&task_id)
        .filter(|t| t.is_live())
        .ok_or_else(|| CommandError::UnknownTask(task_id.as_uuid().to_string()))?;
    Ok(repeat_receipt(
        task,
        task_id,
        app.config.resolved_day_calendar(),
        now,
    ))
}

/// The `Set` arm's rule assembly: the flag collapse onto the domain's
/// [`taskboard_domain::assemble_rule`] (the anchor chain, the D-S4
/// series-identity carry, the bare-flag defaults against the
/// reference date, and the bound — one behaviour, one
/// implementation, shared with the GUI editor). `--off` carries no
/// rule (`None`).
///
/// # Errors
///
/// [`CommandError::TaskDone`] when a pattern targets a done head —
/// the guard lives app-layer by ruling, the engine never learns of it.
fn assemble_rule(
    invocation: &RepeatInvocation,
    task: &taskboard_domain::Task,
    selector: &str,
    day: taskboard_domain::DayCalendar,
    now: chrono::DateTime<Utc>,
) -> Result<Option<RecurRule>, CommandError> {
    let RepeatInvocation::Set { pattern, bound, .. } = invocation else {
        return Ok(None);
    };
    if !task.is_open() {
        return Err(CommandError::TaskDone {
            selector: selector.to_owned(),
        });
    }
    let pattern = match pattern {
        PatternSpec::Daily(every) => DraftPattern::Daily { every: *every },
        PatternSpec::Weekly { interval, on } => DraftPattern::Weekly {
            interval: *interval,
            on: on.clone(),
        },
        PatternSpec::Monthly { on } => DraftPattern::Monthly { on: *on },
    };
    let bound = match bound {
        BoundSpec::None => DraftBound::None,
        BoundSpec::Until(date) => DraftBound::Until(*date),
        BoundSpec::Count(n) => DraftBound::Count(*n),
    };
    Ok(Some(taskboard_domain::assemble_rule(
        task, pattern, bound, day, now,
    )))
}

/// One rule's projection (the `RecurRuleReceipt` fold): the canonical
/// text forms with `next` from the domain's next-occurrence law.
/// Shared by the repeat receipt and `tasks show` — one projection, two
/// frontends; a second spelling of the fold would drift.
pub(crate) fn recur_rule_receipt(
    rule: &taskboard_domain::RecurRule,
    task: &taskboard_domain::Task,
    day: taskboard_domain::DayCalendar,
    now: chrono::DateTime<Utc>,
) -> RecurRuleReceipt {
    let next = next_occurrence(rule, task, day, now);
    RecurRuleReceipt {
        series: rule.series.as_uuid().to_string(),
        anchor: rule.anchor,
        pattern: rule.pattern.text_form(),
        bound: rule.bound.text_form(),
        next: next.date,
        paused_until: rule.paused_until,
        // The typed span fields (the time-storage round's C4-7): the
        // posture at projection time — the containing span is active,
        // a future start is scheduled.
        pause_span: rule.pause_span.as_deref().map(|span| RecurPauseSpanView {
            from: span.from,
            until: span.until,
            posture: if now < span.from {
                RecurPausePostureView::Scheduled
            } else {
                RecurPausePostureView::Active
            },
        }),
    }
}

/// The post-state receipt projection: the rule's canonical text forms
/// with `next` from the domain's next-occurrence law.
fn repeat_receipt(
    task: &taskboard_domain::Task,
    task_id: taskboard_domain::TaskId,
    day: taskboard_domain::DayCalendar,
    now: chrono::DateTime<Utc>,
) -> RepeatReceipt {
    let rule = task
        .recur
        .as_ref()
        .map(|rule| recur_rule_receipt(rule, task, day, now));
    RepeatReceipt {
        task_id: task_id.as_uuid().to_string(),
        task_title: task.title.clone(),
        rule,
    }
}

/// The human-readable `tasks repeat` receipt: the set arm names
/// pattern, bound and next member; the cleared arm names the stop.
/// UX text — never asserted (AGENTS §5).
#[must_use]
pub fn render_text_repeat(receipt: &RepeatReceipt) -> String {
    match &receipt.rule {
        Some(rule) => {
            let next = rule.next.map_or_else(
                || "the series' last occurrence".to_owned(),
                |d| d.to_string(),
            );
            let bound = if rule.bound.is_empty() {
                String::new()
            } else {
                format!(" ({})", rule.bound)
            };
            // The paused phrase rides the receipt's typed span (the
            // time-storage round's D22/D23): an active span names the
            // ruled since half, a scheduled one its commitment; a
            // legacy date-only rule keeps today's phrase. UX copy —
            // never asserted.
            let paused = match &rule.pause_span {
                Some(span) => {
                    let from_date = span.from.with_timezone(&chrono::Local).date_naive();
                    let through = rule
                        .paused_until
                        .map_or_else(String::new, |d| format!(" \u{b7} through {d}"));
                    match span.posture {
                        RecurPausePostureView::Scheduled => {
                            format!(" — pauses {from_date}{through}")
                        }
                        RecurPausePostureView::Active => {
                            format!(" — paused since {from_date}{through}")
                        }
                    }
                }
                None => rule
                    .paused_until
                    .map_or_else(String::new, |d| format!(" — paused through {d}")),
            };
            format!(
                "\"{}\" repeats {}{}{} — next {} (series {})",
                receipt.task_title, rule.pattern, bound, paused, next, rule.series
            )
        }
        None => format!("\"{}\" no longer repeats", receipt.task_title),
    }
}

// ---- the `--preview` pure read (US-3, chunk 2 of the read-only twins) ----

/// The `--preview` list's fixed bound (chunk-2 D2): deterministic by
/// construction — at most this many upcoming members, never
/// wall-clock-open, never user-overridden (the dispatch contract makes
/// `--preview` conflict with `--count` at the clap boundary).
pub(crate) const PREVIEW_OCCURRENCES: usize = 5;

/// The bounded upcoming members (chunk-2 D2): the domain's own
/// next-occurrence law names the first member — the same call the
/// receipt's `next` makes, so `occurrences[0]` and the advertised
/// `next` can never disagree (D-S5) — and [`next_live_after`] walks
/// the rest (the pause lift and the strict advance in one law; the
/// engine's own completion-spawn walk). An `Until` bound ends the
/// list before the series does — the same bound handling as the
/// domain's `schedule` fold. `Count` is never projected: the engine
/// evaluates it from completion history (schedule truth, not quota
/// state).
fn preview_occurrences(
    rule: &RecurRule,
    task: &taskboard_domain::Task,
    day: taskboard_domain::DayCalendar,
    now: chrono::DateTime<Utc>,
) -> Vec<chrono::NaiveDate> {
    let mut members = Vec::new();
    let mut cursor = next_occurrence(rule, task, day, now).date;
    while let Some(member) = cursor {
        members.push(member);
        if members.len() >= PREVIEW_OCCURRENCES {
            break;
        }
        let next = next_live_after(rule, member, day);
        cursor = match rule.bound {
            // The Until stop (the `schedule` fold's bound law): the
            // list ends honestly before the series does.
            RecurBound::Until(until) if next > until => None,
            _ => Some(next),
        };
    }
    members
}

/// The `tasks repeat --preview` steps on a booted core (the session
/// seam; chunk-2 D6): a pure read — the published snapshot is the only
/// input, no `StateCommand` is sent (the `show_on`/`list_on` shape).
/// One captured `now` feeds the receipt's next member and the
/// occurrence walk. The rule-less target refuses typed
/// ([`CommandError::TaskNotRecurring`]); a done head refuses with the
/// same class (its rule is schedule history, not upcoming truth — the
/// read-only analogue of the mutation path's `TaskDone` guard).
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
///
/// # Panics
///
/// Never in practice: [`crate::commands::tasks::resolve_task`] only
/// returns ids of live tasks it read from the same published map, so
/// the map lookup cannot miss (the `show_on` invariant).
pub fn preview_on(app: &crate::App, task: &str) -> Result<RecurPreviewView, CommandError> {
    let state = app.engine.shared_state().load_full();
    let task_id = crate::commands::tasks::resolve_task(&state, task)?;
    let resolved = state
        .tasks
        .get(&task_id)
        .filter(|t| t.is_live())
        .ok_or_else(|| CommandError::UnknownTask(task.to_owned()))?;
    if !resolved.is_open() {
        return Err(CommandError::TaskNotRecurring {
            selector: task.to_owned(),
        });
    }
    let Some(rule) = resolved.recur.as_ref() else {
        return Err(CommandError::TaskNotRecurring {
            selector: task.to_owned(),
        });
    };
    let now = Utc::now();
    let day = app.config.resolved_day_calendar();
    Ok(RecurPreviewView {
        task_id: task_id.as_uuid().to_string(),
        task_title: resolved.title.clone(),
        rule: recur_rule_receipt(rule, resolved, day, now),
        occurrences: preview_occurrences(rule, resolved, day, now),
    })
}

/// The `tasks repeat --preview` one-shot (boots the core over
/// [`crate::commands::tasks::with_core`] like every verb).
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub async fn preview(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
    task: &str,
) -> Result<RecurPreviewView, CommandError> {
    let selector = task.to_owned();
    crate::commands::tasks::with_core(config, store, async |app| preview_on(app, &selector)).await
}

/// The human-readable `--preview` receipt: the resolved rule's
/// sentence (the repeat render's grammar, pause phrase included) plus
/// the bounded upcoming members as ISO dates. UX text — never asserted
/// (AGENTS §5).
#[must_use]
pub fn render_text_preview(view: &RecurPreviewView) -> String {
    let rule = &view.rule;
    let next = rule.next.map_or_else(
        || "the series' last occurrence".to_owned(),
        |d| d.to_string(),
    );
    let bound = if rule.bound.is_empty() {
        String::new()
    } else {
        format!(" ({})", rule.bound)
    };
    // The paused phrase rides the receipt's pause field (the
    // date-derived resume needs no phrase: an expired pause is inert,
    // the field is the truth) — the repeat render's law, one spelling.
    let paused = rule
        .paused_until
        .map_or_else(String::new, |d| format!(" — paused through {d}"));
    let members = if view.occurrences.is_empty() {
        "none (the bound excludes them)".to_owned()
    } else {
        view.occurrences
            .iter()
            .map(std::string::ToString::to_string)
            .collect::<Vec<_>>()
            .join(", ")
    };
    format!(
        "\"{}\" repeats {}{}{} — next {} (series {}); upcoming: {}",
        view.task_title, rule.pattern, bound, paused, next, rule.series, members
    )
}

/// The one-shot `tasks repeat` dispatch: the mode switch over
/// [`super::run_core`] (the timers-family shape) — the preview mode
/// routes to the pure read, the mutation modes to [`repeat`].
pub async fn repeat_command(
    io: &mut crate::commands::CommandIo<'_>,
    config_path: Option<std::path::PathBuf>,
    invocation: RepeatInvocation,
) -> u8 {
    match invocation {
        RepeatInvocation::Preview { task } => {
            super::run_core(
                io,
                config_path,
                render_text_preview,
                move |config, store| async move { preview(config, store, &task).await },
            )
            .await
        }
        invocation => {
            super::run_core(
                io,
                config_path,
                render_text_repeat,
                move |config, store| async move { repeat(config, store, invocation).await },
            )
            .await
        }
    }
}

/// The session-lane mode switch (`dispatch_line`): no boot, the
/// calendar comes from the booted session config. The preview mode
/// routes to the pure read, the mutation modes to [`repeat_on`].
pub async fn repeat_line(
    app: &crate::App,
    io: &mut crate::commands::CommandIo<'_>,
    invocation: RepeatInvocation,
) -> u8 {
    match invocation {
        RepeatInvocation::Preview { task } => {
            crate::commands::emit_result(io, preview_on(app, &task), render_text_preview)
        }
        invocation => {
            crate::commands::emit_result(io, repeat_on(app, invocation).await, render_text_repeat)
        }
    }
}
