// SPDX-License-Identifier: AGPL-3.0-only
//! The `review` read verbs (the CLI read-only twins): pure projections
//! off the published snapshot — `review status` (the day-review state)
//! and `review stats` (the effort-calibration aggregates over the
//! configured trailing windows). Neither verb dispatches a
//! `StateCommand`: the lane's contract is a read, and the window math
//! is the GUI review pass's own — the aggregates come from
//! [`taskboard_domain::calibrate`] (the exact fold the GUI's pass
//! calls), the windows from [`taskboard_domain::trailing_days_window`]
//! over the *live settings snapshot's* `[ui] review_window_*_days`
//! lengths, and the calendar is the snapshot's live day-start with the
//! device's current fixed UTC offset — the same calendar the GUI pass
//! receives, never the boot-time config preference. One fold in the
//! tree: a second derivation of any of it would be the drift this read
//! twin exists to prevent.

use std::sync::Arc;

use crate::commands::CommandError;
use crate::commands::output::{
    ReviewLedgerRow, ReviewStatsView, ReviewStatusView, ReviewWindowStats,
};
use crate::config::AppConfig;
use crate::secrets::CredentialStore;

/// The `review status` one-shot: boots the core over
/// [`with_core`](crate::commands::tasks::with_core) like every core
/// verb, then reads the published snapshot.
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub(crate) async fn status(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
) -> Result<ReviewStatusView, CommandError> {
    crate::commands::tasks::with_core(config, store, async |app| Ok(status_on(app))).await
}

/// The `review stats` one-shot: boots the core over
/// [`with_core`](crate::commands::tasks::with_core) like every core
/// verb, then reads the published snapshot.
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub(crate) async fn stats(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
) -> Result<ReviewStatsView, CommandError> {
    crate::commands::tasks::with_core(config, store, async |app| Ok(stats_on(app))).await
}

/// `review status`: the latest closed day window's state. Pure — reads
/// the published snapshot and dispatches no `StateCommand` (the
/// `boards roster_on`/`tasks list_on` seam shape).
///
/// The done-check is the GUI's own surfacing producer
/// (`presentation::review_done_day`), called through, never copied;
/// the un-reviewed window's label comes from the domain's surfacing
/// verdict (`review_due`). `now` and the device offset are one clock
/// capture per read (the clock law's single-read capture).
#[must_use]
pub(crate) fn status_on(app: &crate::App) -> ReviewStatusView {
    let state = app.engine.shared_state().load_full();
    let local_now = chrono::Local::now();
    let now = local_now.with_timezone(&chrono::Utc);
    let calendar = state.settings.day_calendar(*local_now.offset());
    let reviewed =
        taskboard_ui_slint::presentation::review_done_day(&state.reflection, calendar, now);
    let (done, window_day, reviewed_day) = match reviewed {
        Some(day) => (true, Some(day), Some(day)),
        // Not reviewed (or at the date floor): the domain verdict
        // carries the un-reviewed window's label — `None` there is
        // chrono's date floor, the typed empty.
        None => match taskboard_domain::review_due(&state.reflection, calendar, now) {
            Some(due) => (false, Some(due.window().day()), None),
            None => (false, None, None),
        },
    };
    ReviewStatusView {
        done,
        cadence: "day".to_owned(),
        window_day: window_day.map(|day| day.to_string()),
        reviewed_day: reviewed_day.map(|day| day.to_string()),
    }
}

/// `review stats`: the two configured trailing windows' aggregates plus
/// the wider window's per-task ledger. Pure — reads the published
/// snapshot and dispatches no `StateCommand`.
///
/// The windows and the fold are the GUI review pass's own, verbatim:
/// `trailing_days_window` over the live `[ui] review_window_*_days`
/// lengths, then [`taskboard_domain::calibrate`]. The ledger is the
/// wider window's rows in the fold's own order (newest completion
/// first); the aggregates are the fold's own — the GUI's `empty`
/// collapse flag (`review_window`'s `compared == 0` law) rides beside
/// them.
#[must_use]
pub(crate) fn stats_on(app: &crate::App) -> ReviewStatsView {
    let state = app.engine.shared_state().load_full();
    let local_now = chrono::Local::now();
    let now = local_now.with_timezone(&chrono::Utc);
    let calendar = state.settings.day_calendar(*local_now.offset());
    let short_days = state.settings.review_window_short_days.get();
    let long_days = state.settings.review_window_long_days.get();
    let window = |days: u32| {
        taskboard_domain::trailing_days_window(
            now,
            calendar.day_start_time,
            calendar.offset,
            // The `ReviewWindowDays` mint floors at one day, so the
            // `NonZeroU32` mint cannot fail on a decoded snapshot.
            std::num::NonZeroU32::new(days).expect("window length is at least one day"),
        )
    };
    let short = taskboard_domain::calibrate(&state, window(short_days), now);
    let long = taskboard_domain::calibrate(&state, window(long_days), now);
    ReviewStatsView {
        short: window_stats(&short.aggregate),
        long: window_stats(&long.aggregate),
        short_days,
        long_days,
        ledger: long
            .rows
            .iter()
            .map(|row| ReviewLedgerRow {
                task: row.task.as_uuid().to_string(),
                title: row.title.clone(),
                // The completion date in the calendar-offset local
                // reading — the GUI ledger's date-column form.
                completed: row
                    .done
                    .with_timezone(&calendar.offset)
                    .date_naive()
                    .to_string(),
                estimate_seconds: row
                    .estimate
                    .map(|effort| i64::try_from(effort.seconds()).unwrap_or(i64::MAX)),
                actual_seconds: u64::try_from(row.actual.num_seconds()).unwrap_or(0),
                tracked: row.tracked,
                // The settled comparison only — `None` when either
                // side is unobserved (never zero-counted).
                gap_seconds: row.gap().map(|gap| gap.num_seconds()),
            })
            .collect(),
    }
}

/// The domain aggregate verbatim plus the GUI's `empty` collapse flag
/// (`review_window`'s `compared == 0` law) — no derived percentage
/// exists on the shape to fabricate (the `habits stats` empty posture).
fn window_stats(aggregate: &taskboard_domain::CalibrationAggregate) -> ReviewWindowStats {
    ReviewWindowStats {
        estimated_seconds: aggregate.estimated_seconds,
        actual_seconds: aggregate.actual_seconds,
        gap_seconds: aggregate.gap_seconds,
        compared: aggregate.compared,
        skipped_unestimated: aggregate.skipped_unestimated,
        skipped_untracked: aggregate.skipped_untracked,
        empty: aggregate.compared == 0,
    }
}
