// SPDX-License-Identifier: AGPL-3.0-only

//! Batch 2b keymap and history polish journeys (`#1638`, `#1711`,
//! `#1712`, `#1724`, `#1360`): step-ID-nominated evidence for
//! `.artifacts/plans/2026-12-02-batch2b-keymap-history-polish-ux-plan.md`.

use crate::support;

use slint::Model as _;
use support::driver::JourneyDriver as _;
use support::fixture;
use support::harness::Harness;

use taskboard_domain::{AppState, TimeEntry, TimeEntryId, TimeEntryKind};
use taskboard_ui_slint::actions::ActionId;
use taskboard_ui_slint::keymap::stroke::{self, Stroke};
use taskboard_ui_slint::{UiSettings, View};

fn parse(spelling: &str) -> Stroke {
    stroke::parse(spelling).unwrap_or_else(|e| panic!("{spelling} parses: {e}"))
}

fn seed_closed_entry(state: &mut AppState, task: taskboard_domain::TaskId) {
    let start = fixture::PINNED_NOW - chrono::Duration::hours(2);
    let end = fixture::PINNED_NOW - chrono::Duration::hours(1);
    let entry_id = TimeEntryId::from_uuid(uuid::Uuid::from_u128(0xB2B0_0001));
    let task_title = state
        .tasks
        .get(&task)
        .map_or_else(String::new, |t| t.title.clone());
    state.tracking.entries.insert(
        entry_id,
        TimeEntry {
            id: entry_id,
            task,
            task_title,
            start,
            end: Some(end),
            created_at: start,
            updated_at: end,
            kind: TimeEntryKind::Work,
            by: None,
        },
    );
}

fn today_task_journey(kiosk: bool, verify: impl FnOnce(&mut Harness, usize) + Send + 'static) {
    let (fx, mut state) = fixture::journey_state_at(fixture::PINNED_NOW);
    seed_closed_entry(&mut state, fx.task1);
    let expected_entries = state
        .tracking
        .entries
        .values()
        .filter(|entry| entry.task == fx.task1)
        .count();
    assert!(
        expected_entries >= 1,
        "fixture must contain at least the seeded closed time entry"
    );
    let settings = UiSettings {
        clock: Some(fixture::PINNED_NOW),
        kiosk,
        ..UiSettings::default()
    };
    support::harness::run_journey_no_escape_with_settings(state, settings, move |harness| {
        harness.driver.advance_time(0);
        if harness.handle.window().get_current_view() != View::Today {
            harness.handle.dispatch_action(ActionId::NavNextView);
            harness.driver.advance_time(0);
        }
        // Move the Today walk cursor onto the first item (the overdue task row).
        harness.handle.dispatch_action(ActionId::NavFirstItem);
        harness.driver.advance_time(0);
        verify(harness, expected_entries);
    });
}

/// US-1/S1 (`#1711`, `#1638`): pressing `Ctrl+Shift+i` (`HabitHistory`)
/// over a focused task row on Today (desktop) opens the task's
/// `TrackEntries` overlay directly over Today with that task's entries
/// populated — without navigating to `TaskDetail`. On kiosk it refuses.
#[test]
fn us1_s1_today_task_history_opens() {
    today_task_journey(false, |harness, expected_entries| {
        assert_eq!(harness.handle.window().get_current_view(), View::Today);
        assert!(!harness.handle.window().get_task_model().track_entries_open);

        harness.stroke(parse("Ctrl+Shift+i"));
        harness.driver.advance_time(0);

        let window = harness.handle.window();
        assert_eq!(
            window.get_current_view(),
            View::Today,
            "TrackEntries must mount directly over Today without switching to TaskDetail"
        );
        let model = window.get_task_model();
        assert!(
            model.track_entries_open,
            "Ctrl+Shift+i over a Today task row opens TrackEntries"
        );
        assert_eq!(
            model.track_entries.row_count(),
            expected_entries,
            "TrackEntries mounted over Today must populate the focused task's entries"
        );
        assert!(
            !model.track_entries_total.is_empty(),
            "TrackEntries mounted over Today must populate the task's tracked total"
        );
    });

    // Kiosk gate (US-1 AC-3): inert on kiosk.
    today_task_journey(true, |harness, _expected_entries| {
        assert_eq!(harness.handle.window().get_current_view(), View::Today);
        harness.stroke(parse("Ctrl+Shift+i"));
        harness.driver.advance_time(0);

        let window = harness.handle.window();
        assert_eq!(window.get_current_view(), View::Today);
        assert!(
            !window.get_task_model().track_entries_open,
            "Ctrl+Shift+i on a Today task row must not mount TrackEntries on kiosk"
        );
    });
}

/// US-1/S2 (`#1711`, `#1638`): dismissing `TrackEntries` mounted over
/// Today via `Escape` closes the overlay cleanly back to Today with no
/// view switch.
#[test]
fn us1_s2_today_task_history_dismisses() {
    today_task_journey(false, |harness, _expected_entries| {
        harness.stroke(parse("Ctrl+Shift+i"));
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_task_model().track_entries_open);

        harness.stroke(parse("Escape"));
        harness.driver.advance_time(0);

        let window = harness.handle.window();
        assert_eq!(
            window.get_current_view(),
            View::Today,
            "dismissing TrackEntries returns cleanly to Today"
        );
        assert!(
            !window.get_task_model().track_entries_open,
            "Escape dismisses the TrackEntries modal over Today"
        );
    });
}
