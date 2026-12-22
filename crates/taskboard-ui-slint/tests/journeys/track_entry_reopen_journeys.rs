// SPDX-License-Identifier: AGPL-3.0-only

//! The entries overlay's reopen journeys (the time-storage unification
//! round, UX plan US-1/US-4 + the kiosk gate R-3; wiring W-1/W-2/W-3/W-6).
//! Assertion discipline is the journeys suite's: terminal state + the
//! typed commands that reached the fake-engine boundary; the row model's
//! typed affordance bits are the display oracle, never label text.

use crate::journeys_support::{click_field_centre, keyboard};
use crate::support;

use std::sync::{Arc, Mutex};

use support::driver::JourneyDriver as _;
use support::fixture;
use support::harness::Harness;

use slint::Model as _;
use taskboard_domain::{AppState, StateCommand};
use taskboard_ui_slint::UiSettings;
use taskboard_ui_slint::actions::ActionId;
use taskboard_ui_slint::keymap::stroke::parse;

/// Seeds one CLOSED entry for `task` at a fixed offset before the pin
/// (the golden cell's mint shape): the end is stamped, so the row's
/// closed state — and with it the reopen affordance — is fixture truth.
fn add_closed_entry(
    state: &mut AppState,
    task: taskboard_domain::TaskId,
    title: &str,
    start: chrono::DateTime<chrono::Utc>,
    end: chrono::DateTime<chrono::Utc>,
) -> taskboard_domain::TimeEntryId {
    let id = taskboard_domain::TimeEntryId::from_uuid(uuid::Uuid::now_v7());
    state.tracking.entries.insert(
        id,
        taskboard_domain::TimeEntry {
            id,
            task,
            task_title: title.to_owned(),
            start,
            end: Some(end),
            created_at: start,
            updated_at: start,
            kind: taskboard_domain::tracking::TimeEntryKind::Work,
            by: None,
            start_stamp: None,
            end_stamp: None,
        },
    );
    id
}

/// The reopen journeys' mount (the entries-overlay golden cell's
/// capture idiom): escape Today, walk into the first task's detail,
/// route the overlay open. The fixture clock is frozen at the pin and
/// the seeds derive from it, so every row's display parts are
/// run-independent.
fn reopen_journey(
    seed: impl FnOnce(&mut AppState, taskboard_domain::TaskId) + Send + 'static,
    job: impl FnOnce(&mut Harness, taskboard_domain::TaskId) + Send + 'static,
) {
    let (fx, mut state) = fixture::golden_state_at(fixture::PINNED_NOW);
    // The fixture's own running timer (task1) stays: the close-all
    // precondition (a runner exists elsewhere) holds by construction.
    seed(&mut state, fx.task0);
    let settings = UiSettings {
        clock: Some(fixture::PINNED_NOW),
        ..UiSettings::default()
    };
    support::harness::run_journey_with_settings(state, settings, move |harness| {
        harness.handle.dispatch_action(ActionId::NavFocusBoard);
        harness.handle.dispatch_action(ActionId::NavFirstItem);
        harness.handle.dispatch_action(ActionId::TaskEdit);
        harness.handle.dispatch_action(ActionId::TaskTrackEntries);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_task_model().track_entries_open,
            "precondition: the entries overlay mounted over the subject"
        );
        job(harness, fx.task0);
    });
}

/// US-1/S1 (W-1/W-3): the overlay's closed rows carry the reopen
/// affordance bit and the open rows carry none — the flag's polarity is
/// the golden-zero cause (open rows render byte-identical chrome).
#[test]
fn us1_s1_overlay_rows_carry_reopen_on_closed_rows() {
    reopen_journey(
        |state, task| {
            // Newest-first: the open entry (minted later) lands above
            // the closed one, so both polarities sit in one overlay.
            let start = fixture::PINNED_NOW - chrono::TimeDelta::try_hours(3).expect("3 h");
            let _closed = add_closed_entry(
                state,
                task,
                "task-0",
                start,
                start + chrono::TimeDelta::try_hours(1).expect("1 h"),
            );
            let _open =
                support::fixture::add_open_entry(state, task, "task-0", fixture::PINNED_NOW);
        },
        |harness, _task| {
            let rows = harness.handle.window().get_task_model().track_entries;
            assert_eq!(rows.row_count(), 2, "both seeded entries render");
            assert!(
                !rows.row_data(0).expect("row").reopenable,
                "the running row carries no reopen affordance"
            );
            assert!(
                rows.row_data(1).expect("row").reopenable,
                "the closed row carries the reopen affordance"
            );
        },
    );
}

/// US-1/S2 (W-1): activating the closed row's reopen control resolves
/// the row's id through the adapter's id mirror — the drained command
/// names exactly the seeded entry, never a viewport offset. The escape
/// rides the same mirror: a refresh that dropped the row makes the
/// pushed index stale and the activation dispatches nothing.
#[test]
fn us1_s2_reopen_control_resolves_the_row_id() {
    let closed = Arc::new(Mutex::new(taskboard_domain::TimeEntryId::from_uuid(
        uuid::Uuid::nil(),
    )));
    let seeded = Arc::clone(&closed);
    reopen_journey(
        move |state, task| {
            let start = fixture::PINNED_NOW - chrono::TimeDelta::try_hours(3).expect("3 h");
            let id = add_closed_entry(
                state,
                task,
                "task-0",
                start,
                start + chrono::TimeDelta::try_hours(1).expect("1 h"),
            );
            *seeded.lock().expect("seed lock") = id;
        },
        move |harness, _task| {
            let closed = &*closed.lock().expect("seed lock");
            // The live resolution: the newest-first single row is index
            // 0 and resolves to the seeded entry's id.
            harness.handle.window().invoke_track_entry_reopen_clicked(0);
            harness.driver.advance_time(0);
            match harness.engine.drain().as_slice() {
                [StateCommand::ReopenTimeEntry { id }] => {
                    assert_eq!(*id, *closed, "the mirror resolved the row's id");
                }
                other => panic!("the activation routed the reopen, got {other:?}"),
            }
            // The escape: the row vanishes under a refresh (a sync
            // fold), the pushed index goes stale, and the activation
            // dispatches nothing (the US-1/S2 NoTarget law).
            let mut changed = harness.engine.snapshot().as_ref().clone();
            changed.tracking.entries.remove(closed);
            harness.engine.replace_state(changed, &harness.handle);
            harness.handle.window().invoke_track_entry_reopen_clicked(0);
            harness.driver.advance_time(0);
            assert!(
                harness.engine.drain().is_empty(),
                "the stale index dispatches nothing"
            );
        },
    );
}

/// US-1/S3 (W-2; the `us4_s1_reopen_applied_in_undo_walk` alias
/// target): one activation dispatches the domain verb, and the applied
/// state leaves the entry open — the undo walk's precondition.
#[test]
fn us1_s3_reopen_dispatches_the_command() {
    reopen_journey(
        |state, task| {
            let start = fixture::PINNED_NOW - chrono::TimeDelta::try_hours(3).expect("3 h");
            let _closed = add_closed_entry(
                state,
                task,
                "task-0",
                start,
                start + chrono::TimeDelta::try_hours(1).expect("1 h"),
            );
        },
        |harness, task| {
            harness.handle.window().invoke_track_entry_reopen_clicked(0);
            harness.driver.advance_time(0);
            match harness.engine.drain().as_slice() {
                [StateCommand::ReopenTimeEntry { .. }] => {}
                other => panic!("the reopen dispatched the domain verb, got {other:?}"),
            }
            // The apply's continuity (the fake's settle): the entry is
            // open in the published snapshot afterwards.
            harness.engine.settle(&harness.handle);
            let state = harness.engine.snapshot();
            let open = state
                .tracking
                .entries
                .values()
                .filter(|entry| entry.task == task && entry.end.is_none())
                .count();
            assert_eq!(open, 1, "the applied reopen left the entry open");
        },
    );
}

/// US-1/S4 (W-2, R-5/Q4-A): the reopen dispatches while another timer
/// runs — the overlay adds no gate (the close-all apply is the
/// engine's landed law, the domain suite's own tests own it).
#[test]
fn us1_s4_running_timer_closes_first() {
    reopen_journey(
        |state, task| {
            let start = fixture::PINNED_NOW - chrono::TimeDelta::try_hours(3).expect("3 h");
            let _closed = add_closed_entry(
                state,
                task,
                "task-0",
                start,
                start + chrono::TimeDelta::try_hours(1).expect("1 h"),
            );
        },
        |harness, task| {
            // The fixture's running timer on task1 is the precondition.
            let state = harness.engine.snapshot();
            assert!(
                state
                    .tracking
                    .entries
                    .values()
                    .any(|entry| entry.end.is_none() && entry.task != task),
                "precondition: a runner lives outside the overlay's subject"
            );
            drop(state);
            harness.handle.window().invoke_track_entry_reopen_clicked(0);
            harness.driver.advance_time(0);
            match harness.engine.drain().as_slice() {
                [StateCommand::ReopenTimeEntry { .. }] => {}
                other => panic!("the reopen dispatched ungated, got {other:?}"),
            }
        },
    );
}

/// US-1/S5 (W-3): the reopened row re-renders as the running timer —
/// the affordance bit drops, the running mark mounts.
#[test]
fn us1_s5_reopened_row_renders_running() {
    reopen_journey(
        |state, task| {
            let start = fixture::PINNED_NOW - chrono::TimeDelta::try_hours(3).expect("3 h");
            let _closed = add_closed_entry(
                state,
                task,
                "task-0",
                start,
                start + chrono::TimeDelta::try_hours(1).expect("1 h"),
            );
        },
        |harness, _task| {
            harness.handle.window().invoke_track_entry_reopen_clicked(0);
            harness.driver.advance_time(0);
            harness.engine.settle(&harness.handle);
            let rows = harness.handle.window().get_task_model().track_entries;
            let row = rows.row_data(0).expect("row");
            assert!(row.running, "the reopened row renders the running mark");
            assert!(
                !row.reopenable,
                "the reopened row drops the reopen affordance"
            );
        },
    );
}

/// US-4/S2 (W-6): one undo after an overlay reopen restores the row
/// closed — the fake's ledger carries the reopen's face (fixture
/// continuity; the restore SEMANTICS are the domain undo suite's own
/// tests, `undo/tests.rs::undo_of_a_reopen_restores_the_closed_row_exactly`).
#[test]
fn us4_s2_undo_restores_closed_row_exactly() {
    reopen_journey(
        |state, task| {
            let start = fixture::PINNED_NOW - chrono::TimeDelta::try_hours(3).expect("3 h");
            let _closed = add_closed_entry(
                state,
                task,
                "task-0",
                start,
                start + chrono::TimeDelta::try_hours(1).expect("1 h"),
            );
        },
        |harness, _task| {
            harness.handle.window().invoke_track_entry_reopen_clicked(0);
            harness.driver.advance_time(0);
            harness.engine.settle(&harness.handle);
            let rows = harness.handle.window().get_task_model().track_entries;
            assert!(
                rows.row_data(0).expect("row").running,
                "precondition: the apply left the row running"
            );
            drop(rows);
            // The global undo verb routes the inverse (the pre-image
            // restore) and the row renders closed again.
            harness.handle.dispatch_action(ActionId::AppUndo);
            harness.driver.advance_time(0);
            harness.engine.settle(&harness.handle);
            let rows = harness.handle.window().get_task_model().track_entries;
            let row = rows.row_data(0).expect("row");
            assert!(!row.running, "the undo restored the closed row");
            assert!(
                row.reopenable,
                "the restored row re-arms the reopen affordance"
            );
        },
    );
}

/// R-3 (the kiosk gate): the entries overlay stays unmountable on
/// kiosk — zero new kiosk code rides the reopen chunk; the CLI is the
/// kiosk reopen path.
#[test]
fn the_kiosk_overlay_gate_still_refuses() {
    let (fx, mut state) = fixture::golden_state_at(fixture::PINNED_NOW);
    let start = fixture::PINNED_NOW - chrono::TimeDelta::try_hours(3).expect("3 h");
    let _closed = add_closed_entry(
        &mut state,
        fx.task0,
        "task-0",
        start,
        start + chrono::TimeDelta::try_hours(1).expect("1 h"),
    );
    let settings = UiSettings {
        clock: Some(fixture::PINNED_NOW),
        kiosk: true,
        ..UiSettings::default()
    };
    support::harness::run_journey_no_escape_with_settings(state, settings, move |harness| {
        harness.handle.dispatch_action(ActionId::NavFocusBoard);
        harness.handle.dispatch_action(ActionId::NavFirstItem);
        harness.handle.dispatch_action(ActionId::TaskEdit);
        harness.handle.dispatch_action(ActionId::TaskTrackEntries);
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_task_model().track_entries_open,
            "the kiosk gate still refuses the overlay"
        );
        assert!(
            harness.engine.drain().is_empty(),
            "the refused overlay dispatches nothing"
        );
    });
}

// -- #2065: the track form's two closes' census re-baseline legs ------
// The census counts are the oracle (the #1846 caveat: never
// `focused_label()` on text inputs). Both closes leave the overlay
// open on the list face, so the close path skips the flow-end funnel —
// the D20 reset is the close's own obligation, and the panel-scope's
// changed-height grab (not a settle's handback) is the restore.

/// US-1/S1's commit face (#2065 row 7): `commit_track_form` pops the
/// form child to the list face with the date field focused — the field
/// unmounts firing no loss event and the flow never ends, so only the
/// funnel's D20 reset (the modal-takeover arms' direct-call spelling)
/// could re-baseline the census. The commit's own route is
/// `us1_s3_reopen_dispatches_the_command`'s neighbourhood's pins; this
/// leg's behavior is the close's reset.
#[test]
fn us1_s1_track_form_commit_close_rebaselines_the_census() {
    reopen_journey(
        |state, task| {
            let start = fixture::PINNED_NOW - chrono::TimeDelta::try_hours(3).expect("3 h");
            let _closed = add_closed_entry(
                state,
                task,
                "task-0",
                start,
                start + chrono::TimeDelta::try_hours(1).expect("1 h"),
            );
        },
        |harness, _task| {
            harness.handle.window().invoke_track_form_add_requested();
            harness.driver.advance_time(0);
            assert!(
                harness.handle.window().get_track_form_open(),
                "the add affordance opened the unseeded form"
            );
            click_field_centre(harness, "Date");
            assert_eq!(
                harness.text_focus_count(),
                1,
                "the clicked date field is the one counted stop"
            );
            // The legal span rides the typed mirrors (the series legs'
            // seam spelling): the add commit needs both boundaries —
            // an open end drafts nothing for an unseeded form.
            harness
                .handle
                .window()
                .invoke_track_form_start_edited("09:00".into());
            harness
                .handle
                .window()
                .invoke_track_form_end_edited("10:00".into());
            harness.driver.advance_time(0);
            assert!(
                harness.handle.window().invoke_track_form_commit_requested(),
                "the legal span committed"
            );
            harness.driver.advance_time(0);
            // The pop is the adapter's; the routed LogTime's apply is
            // the engine's — settle is the harness's deterministic
            // stand-in for that round-trip (the us6_s4 shape).
            harness.engine.settle(&harness.handle);
            harness.driver.advance_time(0);
            assert!(
                !harness.handle.window().get_track_form_open(),
                "the commit closed the form child"
            );
            assert!(
                harness.handle.window().get_task_model().track_entries_open,
                "the overlay stays open on the list face"
            );
            assert_eq!(
                harness.text_focus_count(),
                0,
                "the commit close's reset re-baselined the text count"
            );
            // The keyboard survived: the overlay's own Escape (the
            // covered flow-end funnel) closes it and the menu chord
            // resolves on the bare view (the #1821 face) — the chord is
            // masked while the overlay holds, so the excursion runs
            // first.
            harness.stroke(parse("Escape").expect("Escape parses"));
            harness.driver.advance_time(0);
            assert!(
                !harness.handle.window().get_task_model().track_entries_open,
                "the overlay's Escape closed it"
            );
            harness.stroke(parse("Ctrl+Shift+m").expect("chord parses"));
            harness.driver.advance_time(0);
            assert!(
                keyboard(harness).get_menu_open(),
                "the menu chord resolves right after the track commit close"
            );
        },
    );
}

/// US-1/S1's ladder face (#2065 row 8): the dismissal seam's ladder arm
/// (`cancel_top_child`) ends the form child alone with the date field
/// focused — the field unmounts firing no loss event, the overlay
/// stays, and the flow never ends, so only the arm's D20 reset could
/// re-baseline the census. The arm binds the match result first: the
/// reset is the `cancel_top_child` arm's, never the overlay-close
/// fallback's (that path ends the flow, and the flow-end funnel
/// already owns it).
#[test]
fn us1_s1_track_form_ladder_close_rebaselines_the_census() {
    reopen_journey(
        |state, task| {
            let start = fixture::PINNED_NOW - chrono::TimeDelta::try_hours(3).expect("3 h");
            let _closed = add_closed_entry(
                state,
                task,
                "task-0",
                start,
                start + chrono::TimeDelta::try_hours(1).expect("1 h"),
            );
        },
        |harness, _task| {
            harness.handle.window().invoke_track_form_add_requested();
            harness.driver.advance_time(0);
            assert!(
                harness.handle.window().get_track_form_open(),
                "the add affordance opened the unseeded form"
            );
            click_field_centre(harness, "Date");
            assert_eq!(
                harness.text_focus_count(),
                1,
                "the clicked date field is the one counted stop"
            );
            // The ladder arm: the form child ends alone, the overlay
            // stays on the list face.
            harness
                .handle
                .window()
                .invoke_track_entries_dismiss_requested();
            harness.driver.advance_time(0);
            assert!(
                !harness.handle.window().get_track_form_open(),
                "the ladder step ended the form child"
            );
            assert!(
                harness.handle.window().get_task_model().track_entries_open,
                "the overlay stays open on the list face"
            );
            assert_eq!(
                harness.text_focus_count(),
                0,
                "the ladder arm's reset re-baselined the text count"
            );
            // The keyboard survived the ladder step: the overlay's own
            // Escape (the covered flow-end funnel) closes it and the
            // menu chord resolves on the bare view (the #1821 face).
            harness.stroke(parse("Escape").expect("Escape parses"));
            harness.driver.advance_time(0);
            assert!(
                !harness.handle.window().get_task_model().track_entries_open,
                "the overlay's Escape closed it"
            );
            harness.stroke(parse("Ctrl+Shift+m").expect("chord parses"));
            harness.driver.advance_time(0);
            assert!(
                keyboard(harness).get_menu_open(),
                "the menu chord resolves right after the ladder step"
            );
        },
    );
}
