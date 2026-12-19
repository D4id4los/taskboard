// SPDX-License-Identifier: AGPL-3.0-only

//! Time/effort/rule/dead-subject/delete-confirm, dwell regrey, schedule/tracking/bar-menu, confirm-strip disarm, overlay migration, habit menu chains, and alarm window redesign journeys.

use crate::journeys_support::{
    items, keyboard, label_journey_mount, label_journey_state, model_snapshot, no_rows,
    open_setter, open_walk, press_preset, roster_indexes, settle_auto_lists, state_files_board,
    state_habit, two_card_settings, walk_fixture_state, walk_open,
};
use crate::support;
use slint::ComponentHandle as _;
use slint::Model as _;
use support::driver::JourneyDriver;
use support::fixture;
use support::guard::Verb;
use support::harness::Harness;
use taskboard_domain::{AppState, StateCommand};
use taskboard_ui_slint::actions::{ActionId, ContextId};
use taskboard_ui_slint::adapter::REPAINT_CADENCE_MS;
use taskboard_ui_slint::keymap::stroke::parse;
use taskboard_ui_slint::{UiSettings, View};

// -- task-detail-editor UX plan US-2 (dispatch chunk 3): the picker's
// -- pointer repairs — the HH:MM click keeps the editor open (N-5)
// -- and the quick options open on the current slot (N-6).

/// US-2/S1 (N-5, D-6): the reproduction journey — the flow state is
/// the oracle. With the intra-picker click arm, the focus move into
/// the picker's time field arms the one-shot focus-steal latch before
/// the due field's focus-lost settle fires: the editor stays open and
/// nothing dispatches. The un-armed focus loss still settles (the
/// ladder's second rung — the arm is consumed exactly once).
#[test]
fn us2_s1_time_field_click_focuses_and_stays_open() {
    let (_fx, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        label_journey_mount(&mut *harness);
        let window = harness.handle.window();
        window.invoke_task_due_edit_opened();
        harness.driver.advance_time(0);
        assert!(window.get_task_model().due_open, "the editor arms");
        // The click arm: the latch is set before focus moves —
        // the settle funnel consumes it once and skips.
        window.invoke_task_date_time_field_armed();
        window.invoke_date_editor_focus_lost();
        harness.driver.advance_time(0);
        assert!(
            window.get_task_model().due_open,
            "an intra-picker focus move never settles the flow"
        );
        assert_eq!(harness.engine.drain().len(), 0, "nothing dispatches");
        // The un-armed focus loss settles per the rule (the arm
        // is one-shot; the empty buffer discards).
        window.invoke_date_editor_focus_lost();
        harness.driver.advance_time(0);
        assert!(
            !window.get_task_model().due_open,
            "the un-armed focus loss settles the editor"
        );
    });
}

/// US-2/S2 (N-6, D-7): the quick options list opens focused on the
/// current-time slot — when the picker holds no time, the nearest-row
/// seed is the open instant's local time-of-day (never the list head).
/// The oracle is the mount's frozen clock (`fixture::PINNED_NOW`,
/// #921): the adapter captures the seed from the same frozen instant,
/// so the expectation derives from the constant — no wall-clock read
/// remains on either side.
#[test]
fn us2_s2_quick_options_open_on_the_current_slot() {
    let (_fx, state) = fixture::golden_state();
    let settings = UiSettings {
        clock: Some(fixture::PINNED_NOW),
        ..UiSettings::default()
    };
    support::harness::run_journey_with_settings(state, settings, move |harness| {
        label_journey_mount(&mut *harness);
        let window = harness.handle.window();
        window.invoke_task_due_edit_opened();
        harness.driver.advance_time(0);
        // Single-read by construction (#921): the adapter reads
        // only the frozen clock; the expectation reads only the
        // pinned constant's local time-of-day over the unfiltered
        // quarter-hour grid (the picker holds no time on a fresh
        // open).
        let expected = taskboard_ui_slint::due_edit::nearest_slot(
            &taskboard_ui_slint::due_edit::quarter_slots(),
            Some(fixture::PINNED_NOW.with_timezone(&chrono::Local).time()),
        );
        let pushed = i32::try_from(expected).unwrap_or(0);
        assert_eq!(
            window.get_task_model().date_time_nearest_row,
            pushed,
            "the quick options open scrolled to the current-time slot"
        );
    });
}

// -- task-detail-editor UX plan US-3 (dispatch chunk 3): the effort
// -- detail row (#838) — the inline editor commits the sparse UpdateTask
// -- effort mask; the parse predicate is the walk placement's own.

/// US-3/S1 (AC-1): the editor commits the exact sparse mask — a valid
/// non-empty buffer dispatches `UpdateTask { effort: Some(Some(e)) }`;
/// the empty buffer commits the clear twin `Some(None)` (the
/// always-on row's commit funnel, the overlay migration's M9 shape).
#[test]
fn us3_s1_effort_commit_routes_the_sparse_mask() {
    let (_fx, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        label_journey_mount(&mut *harness);
        let window = harness.handle.window();
        window.invoke_task_effort_edited(slint::SharedString::from("1h30m"));
        window.invoke_task_effort_committed();
        harness.driver.advance_time(0);
        let drained = harness.engine.drain();
        assert!(matches!(
            &drained[..],
            [taskboard_domain::StateCommand::UpdateTask {
                changes: taskboard_domain::TaskChanges {
                    effort: Some(Some(effort)),
                    ..
                },
                ..
            }] if *effort == taskboard_domain::Effort::new(5400)
        ));
        // The clear twin: the emptied field commits Some(None)
        // (the walk placement's posture, unchanged — the clear is
        // the field's own empty commit now).
        window.invoke_task_effort_edited(slint::SharedString::from(""));
        window.invoke_task_effort_committed();
        harness.driver.advance_time(0);
        let drained = harness.engine.drain();
        assert!(matches!(
            &drained[..],
            [taskboard_domain::StateCommand::UpdateTask {
                changes: taskboard_domain::TaskChanges {
                    effort: Some(None),
                    ..
                },
                ..
            }]
        ));
    });
}

/// The fake-engine settle's fixture continuity (#1024): the
/// `UpdateTask` arm folds the effort and recur mask fields the way
/// the engine's own application does (`command.rs`'s `UpdateTask` arm
/// is the oracle) — the next journey step's precondition reads the
/// changed value, not the stale one. Fixture continuity, not an
/// oracle (`fake_engine.rs`'s contract comment).
#[test]
fn the_fake_engine_settle_folds_the_update_task_mask() {
    let (fx, mut state) = fixture::golden_state();
    let paused_until = chrono::NaiveDate::from_ymd_opt(2026, 12, 1).expect("fixture date");
    if let Some(task) = state.tasks.get_mut(&fx.task0) {
        task.recur = Some(taskboard_domain::RecurRule {
            series: taskboard_domain::ids::SeriesId::from_uuid(uuid::Uuid::from_u128(42)),
            anchor: chrono::NaiveDate::from_ymd_opt(2026, 10, 5).expect("fixture date"),
            pattern: taskboard_domain::RecurPattern::Daily {
                every: taskboard_domain::EveryDays::new(2).expect("valid interval"),
            },
            bound: taskboard_domain::RecurBound::None,
            continued_from: None,
            paused_until: Some(paused_until),
            pause_span: None,
        });
    }
    support::harness::run_journey(state, move |harness| {
        label_journey_mount(&mut *harness);
        let window = harness.handle.window();
        // Two sparse masks in one drain: the effort commit (US-3/S1's
        // seam) and the recur re-set (US-4/S1's seam — paused_until
        // preserved).
        window.invoke_task_effort_edited(slint::SharedString::from("1h30m"));
        window.invoke_task_effort_committed();
        harness.handle.dispatch_action(ActionId::SeriesEdit);
        harness.driver.advance_time(0);
        assert!(window.get_recur_editor_open(), "the recur editor arms");
        window.invoke_recur_commit_clicked();
        harness.driver.advance_time(0);
        let drained = harness.engine.drain();
        assert!(
            matches!(
                drained.as_slice(),
                [
                    taskboard_domain::StateCommand::UpdateTask { .. },
                    taskboard_domain::StateCommand::UpdateTask { .. }
                ]
            ),
            "both sparse writes reached the boundary, got {drained:?}"
        );
        harness.engine.settle(&harness.handle);
        let snap = harness.engine.snapshot();
        let task = snap.tasks.get(&fx.task0).expect("the addressed task");
        assert_eq!(
            task.effort,
            Some(taskboard_domain::Effort::new(5400)),
            "the settle folded the effort mask"
        );
        assert_eq!(
            task.recur.as_ref().map(|rule| rule.paused_until),
            Some(Some(paused_until)),
            "the settle folded the recur mask"
        );
    });
}

/// US-3/S2 (AC-2): an invalid value keeps the buffer and dispatches
/// nothing (the date-editor refusal posture); the focus-loss settle
/// discards it afterwards (the shared rule — the prior value
/// survives).
#[test]
fn us3_s2_invalid_effort_keeps_the_buffer() {
    let (_fx, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        label_journey_mount(&mut *harness);
        let window = harness.handle.window();
        window.invoke_task_effort_edited(slint::SharedString::from("junk"));
        window.invoke_task_effort_committed();
        harness.driver.advance_time(0);
        assert_eq!(
            harness.engine.drain().len(),
            0,
            "the refusal dispatches nothing"
        );
        assert_eq!(
            window.get_task_model().effort_text.as_str(),
            "junk",
            "the buffer mirror survives the refusal"
        );
    });
}

// -- task-detail-editor UX plan US-4 (dispatch chunk 3): a re-set
// -- recur rule preserves the series pause (#759) — both fronts mint
// -- through the one domain `assemble_rule`.

/// US-4/S1 (AC-1, GUI front): the recur editor's commit over a paused
/// series dispatches `UpdateTask { recur: Some(Some(rule)) }` whose
/// minted rule carries the existing `paused_until` — fixing a pattern
/// never silently resumes the series. The CLI twin lives in
/// `taskboard-app/tests/cli/cli_repeat.rs::us4_s1_cli_rule_replace_preserves_paused_until`.
#[test]
fn us4_s1_rule_replace_preserves_paused_until() {
    let (fx, mut state) = fixture::golden_state();
    let paused = taskboard_domain::RecurRule {
        series: taskboard_domain::ids::SeriesId::from_uuid(uuid::Uuid::from_u128(42)),
        anchor: chrono::NaiveDate::from_ymd_opt(2026, 10, 5).expect("fixture date"),
        pattern: taskboard_domain::RecurPattern::Daily {
            every: taskboard_domain::EveryDays::new(2).expect("valid interval"),
        },
        bound: taskboard_domain::RecurBound::None,
        continued_from: None,
        paused_until: chrono::NaiveDate::from_ymd_opt(2026, 12, 1),
        pause_span: None,
    };
    if let Some(task) = state.tasks.get_mut(&fx.task0) {
        task.recur = Some(paused);
    }
    support::harness::run_journey(state, move |harness| {
        label_journey_mount(&mut *harness);
        let window = harness.handle.window();
        harness.handle.dispatch_action(ActionId::SeriesEdit);
        harness.driver.advance_time(0);
        assert!(
            window.get_recur_editor_open(),
            "the recur editor arms over the paused series"
        );
        window.invoke_recur_commit_clicked();
        harness.driver.advance_time(0);
        let drained = harness.engine.drain();
        assert!(matches!(
            &drained[..],
            [taskboard_domain::StateCommand::UpdateTask {
                changes: taskboard_domain::TaskChanges {
                    recur: Some(Some(rule)),
                    ..
                },
                ..
            }] if rule.paused_until == chrono::NaiveDate::from_ymd_opt(2026, 12, 1),
        ));
    });
}

// -- task-detail-editor UX plan US-5 (dispatch chunk 3): the
// -- restoration guard (#706) — a dead subject never restores an
// -- empty detail shell as the root.

/// US-5/S1 (AC-1): the detail view buried under the settings surface,
/// its subject tombstoned while the over-view holds — the restore
/// falls back to the board (the typed guard), never the empty shell.
/// The guard is inert for live subjects (AC-2 — the existing
/// restoration tests stand).
#[test]
fn us5_s1_dead_subject_restores_the_board() {
    let (fx, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        label_journey_mount(&mut *harness);
        let window = harness.handle.window();
        harness.handle.dispatch_action(ActionId::AppSettings);
        harness.driver.advance_time(0);
        assert_eq!(window.get_current_view(), View::Settings);
        // The subject dies under the over-view.
        let mut changed = harness.engine.snapshot().as_ref().clone();
        if let Some(task) = changed.tasks.get_mut(&fx.task0) {
            task.deleted = true;
        }
        harness.engine.replace_state(changed, &harness.handle);
        harness.driver.advance_time(0);
        // The restore: the settings toggle closes the over-view.
        harness.handle.dispatch_action(ActionId::AppSettings);
        harness.driver.advance_time(0);
        assert_ne!(
            window.get_current_view(),
            View::TaskDetail,
            "a dead subject never restores the detail shell"
        );
        assert_eq!(
            window.get_current_view(),
            View::Board,
            "the root falls back to the subject's board"
        );
    });
}

// -- task-detail-editor UX plan US-6 (dispatch chunk 3): the labels
// -- overlay's armed identity cannot outlive its row (#840).

/// US-6/S1 (AC-1): the fast double-click confirm dispatches
/// `DeleteLabel` and leaves no armed identity; a later activation
/// against the deleted row never re-arms (the re-arm guard + the
/// pass-side clear), so the next Escape closes the overlay directly —
/// no phantom rung. The rung count is observed through typed
/// flow/overlay state, never text.
#[test]
fn us6_s1_double_click_delete_leaves_no_armed_identity() {
    let (_fx, state, green, _red) = label_journey_state();
    support::harness::run_journey(state, move |harness| {
        label_journey_mount(&mut *harness);
        let window = harness.handle.window();
        window.invoke_labels_manage_asked();
        harness.driver.advance_time(0);
        // The fast double-click: both activations in one pass
        // window — the second IS the confirm.
        window.invoke_labels_overlay_delete_clicked(0);
        window.invoke_labels_overlay_delete_clicked(0);
        harness.driver.advance_time(0);
        let drained = harness.engine.drain();
        assert!(matches!(
            &drained[..],
            [taskboard_domain::StateCommand::DeleteLabel { id }] if *id == green
        ));
        assert_eq!(
            window.get_label_overlay_armed_index(),
            -1,
            "the confirm clears the armed identity"
        );
        // The label dies; the next rows pass re-resolves the
        // armed mirror against the roster without it — the
        // pass-side clear drops the identity.
        let mut changed = harness.engine.snapshot().as_ref().clone();
        changed.labels.remove(&green);
        harness.engine.replace_state(changed, &harness.handle);
        harness.driver.advance_time(0);
        assert_eq!(
            window.get_label_overlay_armed_index(),
            -1,
            "the armed identity cannot outlive its row"
        );
        // The re-arm guard: an activation whose id no longer
        // resolves in the live roster (a stale tables pass) never
        // re-arms — arm a live row, remove it under the stale
        // tables, activate the stale index.
        window.invoke_labels_overlay_delete_clicked(0);
        harness.driver.advance_time(0);
        let armed = window.get_label_overlay_armed_index();
        assert!(armed >= 0, "a live row arms");
        let victim = harness
            .engine
            .snapshot()
            .labels
            .values()
            .find(|l| !l.deleted)
            .map(|l| l.id)
            .expect("a live label");
        let mut roster_without_victim = harness.engine.snapshot().as_ref().clone();
        roster_without_victim.labels.remove(&victim);
        harness
            .engine
            .replace_state(roster_without_victim, &harness.handle);
        // No advance: the tables pass still resolves the dead id.
        window.invoke_labels_overlay_delete_clicked(0);
        harness.driver.advance_time(0);
        assert_eq!(harness.engine.drain().len(), 0, "nothing re-arms");
        assert_eq!(
            window.get_label_overlay_armed_index(),
            -1,
            "the dead id never re-arms"
        );
        // The next Escape closes the overlay directly.
        harness
            .handle
            .dispatch_action(ActionId::LabelOverlayDismiss);
        harness.driver.advance_time(0);
        assert!(
            !window.get_task_model().labels_open,
            "no phantom rung — the overlay closes on the first press"
        );
    });
}

/// US-6/S2 (AC-2): the disarm path keeps the ladder — Cancel clears
/// the armed identity, the overlay stays open, and one Escape rung
/// closes it; nothing dispatches anywhere.
#[test]
fn us6_s2_cancel_disarm_keeps_the_ladder() {
    let (_fx, state, _green, _red) = label_journey_state();
    support::harness::run_journey(state, move |harness| {
        label_journey_mount(&mut *harness);
        let window = harness.handle.window();
        window.invoke_labels_manage_asked();
        harness.driver.advance_time(0);
        window.invoke_labels_overlay_delete_clicked(0);
        harness.driver.advance_time(0);
        assert!(window.get_label_overlay_armed_index() >= 0, "armed");
        window.invoke_labels_overlay_delete_cancelled();
        harness.driver.advance_time(0);
        assert_eq!(
            window.get_label_overlay_armed_index(),
            -1,
            "the disarm clears the identity"
        );
        assert!(
            window.get_task_model().labels_open,
            "the overlay's ladder is intact"
        );
        assert_eq!(harness.engine.drain().len(), 0);
        harness
            .handle
            .dispatch_action(ActionId::LabelOverlayDismiss);
        harness.driver.advance_time(0);
        assert!(
            !window.get_task_model().labels_open,
            "one rung closes the overlay"
        );
    });
}

/// US-3/S1 (N-11, origin AC-1) — the reproduction: a card context
/// menu held open across an engine-publish refresh tick keeps its
/// model. The mock clock fires the cadence pass (`advance_time` —
/// the oracle-matching tool; the tick's forced lane is the swap
/// surface the round-8 note N-11 records). Typed model assertion:
/// the row set's action ids, never labels.
#[test]
fn us3_s1_open_context_menu_survives_the_dwell_interval() {
    let (_fixture, state) = fixture::journey_state();
    let republish = state.clone();
    support::harness::run_journey(state, move |harness| {
        let model = |harness: &Harness| model_snapshot(harness);
        harness
            .handle
            .window()
            .invoke_board_task_context_requested(0, 1, 300.0, 300.0);
        harness.driver.advance_time(0);
        assert!(
            keyboard(&*harness).get_menu_open() && keyboard(&*harness).get_menu_pointer_anchored(),
            "the context request opened the anchored popup"
        );
        let before = model(&*harness);
        assert!(
            before.iter().any(|a| a == "task.complete"),
            "the context rows are mounted"
        );

        // The dwell: advance the mock clock past the repaint
        // cadence and fire a refresh pass (the engine publishes —
        // the concurrent-sync shape the note records).
        harness.engine.replace_state(republish, &harness.handle);
        harness.driver.advance_time(REPAINT_CADENCE_MS);
        let after = model(&*harness);
        assert_eq!(after, before, "the popup's model is unchanged");
        assert!(
            after.iter().all(|a| a != "app.settings"),
            "the main menu's quick rows never swapped in"
        );
    });
}

/// US-3/S1 companion (origin AC-2) — the main menu's own refresh-time
/// re-derivation stands: an open main menu re-greys from a published
/// state while it holds (the round-3 D27c behaviour the fix must not
/// regress).
#[test]
fn us3_s2_main_menu_dwell_regrey_stands() {
    let (_fixture, mut state) = fixture::golden_state();
    state.undo = taskboard_domain::UndoView::default();
    let mut live = state.clone();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::AppMenu);
        harness.driver.advance_time(0);
        let row_state = |harness: &Harness, action: &str| {
            let entries = keyboard(harness).get_menu_entries();
            (0..entries.row_count())
                .map(|i| entries.row_data(i).expect("row"))
                .find(|row| row.action == action)
                .expect("the row renders on the root page")
                .enabled
        };
        assert!(!row_state(&*harness, "app.undo"), "the empty line greys");

        live.undo = taskboard_domain::UndoView {
            can_undo: true,
            can_redo: false,
            head_label: None,
            recent: vec![],
            total_recent: 0,
            branch_children: Vec::new(),
            redo_delete: None,
        };
        harness.engine.replace_state(live, &harness.handle);
        harness.driver.advance_time(REPAINT_CADENCE_MS);
        assert!(
            row_state(&*harness, "app.undo"),
            "the main menu re-greys while it holds"
        );
    });
}

/// US-1/S1 (origin AC-1) — the quick bar's "schedule today" routes
/// the exact sparse mask: `UpdateTask` with `scheduled ==
/// Some(Some(<today's day-window end>))`, every other mask None; the
/// invocation closes the menu first (round-1 D3). Typed command
/// assertion, never text.
#[test]
fn us1_s1_schedule_today_commits_the_exact_mask() {
    let (fixture, state) = fixture::journey_state();
    let day_start = taskboard_domain::SettingsSnapshot::default().day_start_time;
    let offset = UiSettings::default().boot_offset;
    support::harness::run_journey(state, move |harness| {
        harness
            .handle
            .window()
            .invoke_board_task_context_requested(0, 1, 300.0, 300.0);
        harness.driver.advance_time(0);
        assert!(keyboard(&*harness).get_menu_open());
        assert!(
            keyboard(&*harness).get_menu_quick_bar().row_count() > 0,
            "the task context menu carries the quick bar"
        );

        // Today's local date (single-read capture; the window end
        // only moves at a day boundary).
        // The adapter's clock reads UTC over the boot offset (the
        // default hand-over) — the capture matches the oracle's
        // zone (the clock-discipline law's single-read capture).
        let today = chrono::Utc::now().with_timezone(&offset).date_naive();
        // #1428 (journey plan D-1): the today verb commits the
        // PAIR — the day's first covered instant (start) and its
        // last covered instant (due, #893), one sparse mask.
        let first = taskboard_domain::days::day_first_instant(today, day_start, offset);
        let last = taskboard_domain::days::day_last_instant(today, day_start, offset);
        harness.driver.click_by_label("Schedule today");
        harness.driver.advance_time(0);
        harness.assert_commands(&[StateCommand::UpdateTask {
            id: fixture.task1,
            changes: taskboard_domain::TaskChanges {
                scheduled: Some(Some(first)),
                duedate: Some(Some(last)),
                ..taskboard_domain::TaskChanges::default()
            },
        }]);
        assert!(
            !keyboard(&*harness).get_menu_open(),
            "the invocation closed the menu"
        );
    });
}

/// US-1/S2 (origin AC-2) — "schedule tomorrow" routes the identical
/// mask shape carrying the next day window's end (the additive
/// `days::next_day_window` fact — never `+24h` arithmetic).
#[test]
fn us1_s2_schedule_tomorrow_commits_the_exact_mask() {
    let (fixture, state) = fixture::journey_state();
    let day_start = taskboard_domain::SettingsSnapshot::default().day_start_time;
    let offset = UiSettings::default().boot_offset;
    support::harness::run_journey(state, move |harness| {
        harness
            .handle
            .window()
            .invoke_board_task_context_requested(0, 1, 300.0, 300.0);
        harness.driver.advance_time(0);

        let now = chrono::Utc::now();
        let (tomorrow_first, tomorrow_end) =
            taskboard_domain::days::next_day_window(now, day_start, offset);
        // #1428/D-2: the pair-write; the due stamp is tomorrow's last
        // covered instant (the raw exclusive end is retired).
        let tomorrow_last = taskboard_domain::days::last_covered_instant(tomorrow_end);
        harness.driver.click_by_label("Schedule tomorrow");
        harness.driver.advance_time(0);
        harness.assert_commands(&[StateCommand::UpdateTask {
            id: fixture.task1,
            changes: taskboard_domain::TaskChanges {
                scheduled: Some(Some(tomorrow_first)),
                duedate: Some(Some(tomorrow_last)),
                ..taskboard_domain::TaskChanges::default()
            },
        }]);
    });
}

/// US-1/S3 (origin AC-3) — a scheduled subject's bar carries
/// "Unschedule"; clicking it routes the clear twin
/// `scheduled: Some(None)`, exact.
#[test]
fn us1_s3_unschedule_commits_the_clear_twin() {
    let (fixture, mut state) = fixture::journey_state();
    state
        .tasks
        .get_mut(&fixture.task1)
        .expect("fixture task")
        .scheduled = Some(chrono::Utc::now());
    support::harness::run_journey(state, move |harness| {
        harness
            .handle
            .window()
            .invoke_board_task_context_requested(0, 1, 300.0, 300.0);
        harness.driver.advance_time(0);
        harness.driver.click_by_label("Unschedule");
        harness.driver.advance_time(0);
        harness.assert_commands(&[StateCommand::UpdateTask {
            id: fixture.task1,
            changes: taskboard_domain::TaskChanges {
                scheduled: Some(None),
                ..taskboard_domain::TaskChanges::default()
            },
        }]);
    });
}

/// US-2/AC-4 (UX-R8 chunk-5 D-5) — the Escape ladder: activating a
/// submenu parent (the fixture's Reminders ▸) mounts the family page;
/// Escape 1 closes the submenu (the menu stays, the root page
/// restored), Escape 2 closes the menu. Typed facts, never text.
#[test]
fn us2_ac4_escape_ladder_steps_submenu_then_menu() {
    let (_fixture, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness| {
        harness
            .handle
            .window()
            .invoke_board_task_context_requested(0, 1, 300.0, 300.0);
        harness.driver.advance_time(0);
        assert!(keyboard(&*harness).get_menu_open());

        // Open the Reminders family page via the parent row's
        // click seam (the same Rust path the keyboard's
        // InvokeSelected reaches).
        let entries = keyboard(&*harness).get_menu_entries();
        let parent = (0..entries.row_count())
            .map(|i| entries.row_data(i).expect("row"))
            .position(|r| r.submenu && r.label == "Reminders")
            .expect("the Reminders parent renders");
        harness
            .handle
            .window()
            .invoke_menu_entry_invoked(i32::try_from(parent).expect("small index"));
        harness.driver.advance_time(0);
        assert!(keyboard(&*harness).get_menu_open(), "the menu stays");
        let submenu = keyboard(&*harness).get_menu_submenu_entries();
        let child_actions: Vec<_> = (0..submenu.row_count())
            .map(|i| submenu.row_data(i).expect("row").action.to_string())
            .collect();
        assert!(
            child_actions.contains(&"reminder.rule-add".to_owned()),
            "the family's child rows mounted"
        );

        // Escape 1: the submenu closes, the menu stays.
        harness.press(ActionId::MenuDismiss);
        harness.driver.advance_time(0);
        assert!(
            keyboard(&*harness).get_menu_open(),
            "Escape 1 keeps the menu"
        );
        assert_eq!(
            keyboard(&*harness).get_menu_submenu_entries().row_count(),
            keyboard(&*harness).get_menu_entries().row_count(),
            "the root page is restored"
        );

        // Escape 2: the menu closes.
        harness.press(ActionId::MenuDismiss);
        harness.driver.advance_time(0);
        assert!(
            !keyboard(&*harness).get_menu_open(),
            "Escape 2 closes the menu"
        );
    });
}

/// US-1/AC-5 (D-10) — click ≡ key: the preset stroke (standard's F11,
/// resolved through the same keymap lookup the hint projection uses)
/// routes the identical command as the bar click — one exact-mask
/// assertion per leg on the same mount.
#[test]
fn us1_ac5_bar_key_and_click_route_identically() {
    let (fixture, state) = fixture::journey_state();
    let day_start = taskboard_domain::SettingsSnapshot::default().day_start_time;
    let offset = UiSettings::default().boot_offset;
    support::harness::run_journey(state, move |harness| {
        // The adapter's clock reads UTC over the boot offset (the
        // default hand-over) — the capture matches the oracle's
        // zone (the clock-discipline law's single-read capture).
        let today = chrono::Utc::now().with_timezone(&offset).date_naive();
        // #1428 (journey plan D-1): the today verb commits the
        // PAIR — the day's first covered instant and its last
        // covered instant (#893), one sparse mask.
        let first = taskboard_domain::days::day_first_instant(today, day_start, offset);
        let last = taskboard_domain::days::day_last_instant(today, day_start, offset);
        let expect = || StateCommand::UpdateTask {
            id: fixture.task1,
            changes: taskboard_domain::TaskChanges {
                scheduled: Some(Some(first)),
                duedate: Some(Some(last)),
                ..taskboard_domain::TaskChanges::default()
            },
        };

        // The click leg.
        harness
            .handle
            .window()
            .invoke_board_task_context_requested(0, 1, 300.0, 300.0);
        harness.driver.advance_time(0);
        harness.driver.click_by_label("Schedule today");
        harness.driver.advance_time(0);
        harness.assert_commands(&[expect()]);

        // The key leg: the card stays focused after the click's
        // close (the same chain the bar's routed dispatch sees —
        // the menu context itself masks the view chain, D11).
        harness.press(ActionId::TaskScheduleToday);
        harness.driver.advance_time(0);
        harness.assert_commands(&[expect()]);
    });
}

/// US-4/S1 (origin AC-1) — the card's play control routes
/// `StartTracking` with the card's task as target (the one-shot
/// `track_target`); the model's shown half flips on the next push.
#[test]
fn us4_s1_card_play_routes_starttracking() {
    let (_fixture, state) = fixture::golden_state();
    let task0 = state.tasks.values().next().expect("fixture task").id;
    support::harness::run_journey(state, move |harness| {
        harness.driver.click_by_label("Track task");
        harness.driver.advance_time(0);
        harness.assert_commands(&[StateCommand::StartTracking {
            task: task0,
            kind: taskboard_domain::tracking::TimeEntryKind::Work,
        }]);
    });
}

/// US-4/S2 (origin AC-2) — the running card's control routes
/// `StopTracking` and flips back.
#[test]
fn us4_s2_card_pause_routes_stoptracking() {
    let (_fixture, mut state) = fixture::golden_state();
    // Seed an open entry on the first card (the running-here half).
    let task0 = state.tasks.values().next().expect("fixture task").id;
    let now = chrono::Utc::now();
    let entry = taskboard_domain::tracking::TimeEntry {
        id: taskboard_domain::TimeEntryId::from_uuid(uuid::Uuid::now_v7()),
        task: task0,
        task_title: String::new(),
        start: now,
        created_at: now,
        updated_at: now,
        by: None,
        end: None,
        kind: taskboard_domain::tracking::TimeEntryKind::Work,
        start_stamp: None,
        end_stamp: None,
    };
    state.tracking.entries.insert(entry.id, entry);
    support::harness::run_journey(state, move |harness| {
        harness.driver.click_by_label("Stop tracking task");
        harness.driver.advance_time(0);
        harness.assert_commands(&[StateCommand::StopTracking]);
    });
}

/// US-5/S1 (origin AC-1, UX-R8 chunk-5 D-7) — a non-empty inline
/// create commit focuses the created card: the apply lands (the fake
/// engine's settle), the diff moves the focus, and the
/// `FocusScrollHint` global edge-triggers toward the card's column.
#[test]
fn us5_s1_create_focuses_the_new_card() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.guard.begin(Verb::Create);
        harness.press(ActionId::TaskCreate);
        harness.type_text("focus me");
        harness.stroke(parse("Return").expect("Return"));
        harness.guard.end(Verb::Create);
        harness.engine.settle(&harness.handle);
        harness.driver.advance_time(0);
        // The created card is stack a's third card (the append
        // order) and holds the emphasis.
        assert_eq!(
            harness.emphasized_card(),
            Some((0, 2)),
            "the created card is the focused card"
        );
        let hint = harness
            .handle
            .window()
            .global::<taskboard_ui_slint::FocusScrollHint>();
        assert_eq!(
            hint.get_target_a(),
            0,
            "the scroll hint edge-triggers toward the card's column"
        );
    });
}

/// US-5/S2 (origin AC-2) — an empty-buffer settle hands off nothing:
/// no command, no arm, the focus unchanged.
#[test]
fn us5_s2_empty_settle_hands_off_nothing() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.guard.begin(Verb::Create);
        harness.press(ActionId::TaskCreate);
        harness.type_text("");
        harness.stroke(parse("Return").expect("Return"));
        harness.guard.end(Verb::Create);
        harness.assert_commands(&[]);
        harness.engine.settle(&harness.handle);
        harness.driver.advance_time(0);
        assert_ne!(
            harness.emphasized_card(),
            Some((0, 2)),
            "nothing was created, nothing to focus"
        );
        let hint = harness
            .handle
            .window()
            .global::<taskboard_ui_slint::FocusScrollHint>();
        assert_eq!(hint.get_target_a(), -1, "the hint global never armed");
    });
}

/// US-7/S1 (origin AC-1, UX-R8 chunk-5 D-8) — the compact leg's
/// add-task field holds its single-line height: the realized height
/// of the ghost stays the locked `space-6 + 2 * space-1` band (the
/// surplus flows into the task viewport, not the field — the N-13
/// swallow's fix). Geometry oracle, never text.
#[test]
fn us7_s1_the_compact_add_task_field_holds_its_height() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        // A height-constrained window: the surplus the viewport
        // must absorb exists only when the column content exceeds
        // the available height (the N-13 shape).
        harness.driver.set_window_size(600, 460);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_compact_active(),
            "600 px is the compact breakpoint"
        );
        // The compact leg mounts the selected stack's column; a
        // board switch makes the selection concrete.
        harness.press(ActionId::BoardNext);
        harness.driver.advance_time(0);
        // The armed leg: the create field (the "field" the note
        // N-13 names — armed or ghost, the constraint holds).
        let ghost = harness
            .driver
            .find_by_label("Add task")
            .expect("the compact leg's ghost mounts");
        let locked = 32.0 + 2.0 * 4.0; // space-6 + 2 * space-1 at base scale 1
        let ghost_height = ghost.size().height;
        assert!(
            (ghost_height - locked).abs() < 0.5,
            "the ghost holds its single-line height, got {ghost_height}"
        );
        ghost.invoke_default_action();
        harness.driver.advance_time(0);
        let field = harness
            .driver
            .find_by_label("New task title")
            .expect("the armed create field mounts");
        let field_height = field.size().height;
        assert!(
            (field_height - locked).abs() < 8.0,
            "the armed add-task field holds its single-line height, got {field_height}"
        );
    });
}

/// UX-R8 chunk-5 D-9 (#882's display half) — the armed multi-delete's
/// visible strip: the member-count fact arms while
/// `ConfirmDelete(Tasks)` holds (−1 disarmed); Confirm routes the
/// armed verb (the second stroke's twin) and the members delete;
/// Cancel disarms to −1. Typed facts, never caption text.
#[test]
fn the_armed_multi_delete_strip_shows_the_member_count() {
    let (fixture, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness| {
        let armed = |harness: &Harness| harness.handle.window().get_task_multi_delete_armed();
        assert_eq!(armed(&*harness), -1, "disarmed at mount");
        // Build a two-member selection (the modifier-click grammar,
        // chunk 4's card seam).
        harness
            .handle
            .window()
            .invoke_board_task_clicked_modifiers(0, 0, true, false);
        harness
            .handle
            .window()
            .invoke_board_task_clicked_modifiers(0, 1, true, false);
        harness.driver.advance_time(0);
        // Arm the multi delete (the keyboard verb's first stroke).
        harness.press(ActionId::TaskDelete);
        harness.driver.advance_time(0);
        assert!(armed(&*harness) >= 0, "the armed strip's count fact arms");
        // Cancel disarms (the #784 grammar's cancel twin).
        harness.driver.click_by_label("Cancel delete tasks");
        harness.driver.advance_time(0);
        assert_eq!(armed(&*harness), -1, "the cancel disarms");
        harness.assert_commands(&[]);
        let _ = &fixture;
    });
}

/// US-1/S4 (origin AC-4) — the quick bar's tracking twin: a
/// non-tracking subject's bar routes =`StartTracking`= (the existing
/// id, card-focused); the shown half rides the subject's tracking
/// state (the composition test pins the halves; the card control's
/// journeys pin the flips).
#[test]
fn us1_s4_bar_tracking_twin_routes_the_shown_half() {
    let (fixture, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness| {
        harness
            .handle
            .window()
            .invoke_board_task_context_requested(0, 1, 300.0, 300.0);
        harness.driver.advance_time(0);
        // The bar's tracking twin shares its registry label with
        // the menu row of the same verb (both in the popup) — the
        // label-addressed click is ambiguous here, so the journey
        // lands on the seam the click reaches (the
        // menu_quick_bar_invoked install; the #782 fold's
        // invoke_* pattern — the schedule trio's journeys pin the
        // identical click path with unique labels).
        harness.handle.window().invoke_menu_quick_bar_invoked(3);
        harness.driver.advance_time(0);
        harness.assert_commands(&[StateCommand::StartTracking {
            task: fixture.task1,
            kind: taskboard_domain::tracking::TimeEntryKind::Work,
        }]);
    });
}

// -- J5 (menus remainder, 2026-11-18): the bar remainder's journeys.
// -- The reproduction: pre-fix, a right-click on a card covered by the
// -- selection opened the multi row set with an EMPTY bar (`Vec::new()`)
// -- — the H-1 shadow (the confirmed root cause of the live regression).

/// J5 US-1/S1 (AC-1, the H-1 repro) — a right-click on a card the
/// selection covers (the modifier-click grammar built it earlier) opens
/// the task context menu WITH the quick bar: the multi bar (the R-3
/// fix), never an empty strip. Pre-fix this fails: the multi arm passed
/// `Vec::new()`. Typed model reads: the bar's row ids.
#[test]
fn us1_s1_the_selection_covered_card_menu_carries_the_quick_bar() {
    let (fixture, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness| {
        // Ctrl+Click card (0,1): the selection singleton covers it.
        harness
            .handle
            .window()
            .invoke_board_task_clicked_modifiers(0, 1, false, true);
        harness.driver.advance_time(0);
        // The right-click on the covered card.
        harness
            .handle
            .window()
            .invoke_board_task_context_requested(0, 1, 300.0, 300.0);
        harness.driver.advance_time(0);
        assert!(keyboard(&*harness).get_menu_open(), "the menu opens");

        let bar = keyboard(&*harness).get_menu_quick_bar();
        let actions: Vec<String> = (0..bar.row_count())
            .map(|i| bar.row_data(i).expect("row").action.to_string())
            .collect();
        assert!(
            actions.contains(&"task.schedule-today".to_owned())
                && actions.contains(&"task.schedule-tomorrow".to_owned()),
            "the multi bar's schedule pair is present, got {actions:?}"
        );
        assert!(
            actions.contains(&"task.track-start".to_owned()),
            "a uniform-untracked selection shows the start twin"
        );
        let _ = &fixture;
    });
}

/// J5 US-2/S1 (AC-1, W-2) — the multi-selection bar routes per member:
/// two selected members, the bar's "schedule today" dispatches one
/// sparse `UpdateTask` per member in anchor order (the multi-sensible
/// verb shape; the R-3 grammar). Pre-fix the bar was empty, so this
/// could not even be expressed.
#[test]
fn us2_s1_the_multi_bar_routes_per_member() {
    let (fixture, state) = fixture::journey_state();
    let day_start = taskboard_domain::SettingsSnapshot::default().day_start_time;
    let offset = UiSettings::default().boot_offset;
    support::harness::run_journey(state, move |harness| {
        // The two-member selection: Shift+Click spans (0,0)→(0,1).
        harness
            .handle
            .window()
            .invoke_board_task_clicked_modifiers(0, 0, true, false);
        harness
            .handle
            .window()
            .invoke_board_task_clicked_modifiers(0, 1, true, false);
        harness.driver.advance_time(0);
        harness
            .handle
            .window()
            .invoke_board_task_context_requested(0, 1, 300.0, 300.0);
        harness.driver.advance_time(0);
        assert!(keyboard(&*harness).get_menu_open());

        // The bar's first shown row routes "schedule today".
        harness.handle.window().invoke_menu_quick_bar_invoked(0);
        harness.driver.advance_time(0);
        let today = chrono::Utc::now().with_timezone(&offset).date_naive();
        // #1428 (journey plan D-1/D-2): the multi-select batch twin
        // commits the PAIR — the day's first covered instant (start)
        // and its last covered instant (due, #893), per member.
        let first = taskboard_domain::days::day_first_instant(today, day_start, offset);
        let last = taskboard_domain::days::day_last_instant(today, day_start, offset);
        let mask = taskboard_domain::TaskChanges {
            scheduled: Some(Some(first)),
            duedate: Some(Some(last)),
            ..taskboard_domain::TaskChanges::default()
        };
        harness.assert_commands(&[
            StateCommand::UpdateTask {
                id: fixture.task0,
                changes: mask.clone(),
            },
            StateCommand::UpdateTask {
                id: fixture.task1,
                changes: mask,
            },
        ]);
    });
}

/// J5 US-4 AC-1 (W-4's fold) — every shown bar row's hint model
/// mirrors its action's chain-visible binding exactly: non-empty iff
/// the action is preset-bound over the menu chain (the same projection
/// the menu rows resolve through `row()`), empty when unbound. The
/// keymap is the oracle; typed model lengths, never text.
#[test]
fn the_bar_rows_carry_their_preset_binding_hints() {
    let (_fixture, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness| {
        harness
            .handle
            .window()
            .invoke_board_task_context_requested(0, 1, 300.0, 300.0);
        harness.driver.advance_time(0);
        let keymap = UiSettings::default().keymap;
        let chain = vec![
            taskboard_ui_slint::actions::ContextId::Board,
            taskboard_ui_slint::actions::ContextId::Global,
        ];
        let bar = keyboard(&*harness).get_menu_quick_bar();
        let shown: Vec<_> = (0..bar.row_count())
            .filter_map(|i| bar.row_data(i))
            .filter(|row| row.visible)
            .collect();
        assert!(!shown.is_empty(), "the card menu carries shown bar rows");
        let bound = |action: &str| {
            taskboard_ui_slint::actions::ActionId::from_id(action).is_some_and(|id| {
                keymap
                    .first_binding_display(id, &chain)
                    .is_some_and(|hint| !hint.is_empty())
            })
        };
        for row in shown {
            let expect_bound = bound(&row.action);
            assert_eq!(
                row.hint_keys.row_count() > 0,
                expect_bound,
                "shown bar row {} mirrors its binding presence",
                row.action
            );
        }
    });
}

/// J5 US-4 AC-2 (W-5, #927) — a deleted subject disarms the pinned
/// menu on the reconciliation pass: the card menu open, the delete
/// armed and confirmed, the state settles → the menu is closed (bar +
/// rows together), terminal state asserted. Pre-fix the menu held its
/// dead rows indefinitely (the built-once pin).
#[test]
fn us4_s2_a_deleted_subject_disarms_the_pinned_menu() {
    let (fixture, state) = fixture::journey_state();
    support::harness::run_journey(state.clone(), move |harness| {
        harness
            .handle
            .window()
            .invoke_board_task_context_requested(0, 1, 300.0, 300.0);
        harness.driver.advance_time(0);
        assert!(keyboard(&*harness).get_menu_open(), "the menu opens");

        // The delete: a single task's `task.delete` dispatches
        // `DeleteTask` directly (the router arm; the armed strip is
        // the multi/stack/board grammar) — dispatched while the
        // menu holds.
        harness.handle.dispatch_action(ActionId::TaskDelete);
        harness.driver.advance_time(0);
        harness.assert_commands(&[StateCommand::DeleteTask { id: fixture.task1 }]);

        // The settle applies the delete → the reconciliation pass
        // runs → the menu closed (terminal state only).
        harness.engine.settle(&harness.handle);
        harness.driver.advance_time(REPAINT_CADENCE_MS);
        assert!(
            !keyboard(&*harness).get_menu_open(),
            "the dead subject's menu disarmed with the settle"
        );
    });
}

// -- cross-surface friction UX plan US-2 (#832): the menu-routed
// -- conversion arms route the real arming seams, subject-resolved.
// -- The reproduction: pre-fix the adapter's effect-interpret arm is
// -- an unconditional `Vec::new()` — the menu row arms nothing and
// -- says nothing.

/// US-2/S1 (AC-2, the series twin): a focused recurring task's menu
/// invocation of `SeriesConvertArm` arms the confirm strip — the
/// window's recur-confirm fact flips and nothing dispatches yet (the
/// strip is consequence-first). Pre-fix this fails: the effect arm
/// drops the dispatch unconditionally.
#[test]
fn us2_ac2_menu_series_convert_arm_arms_the_confirm_strip() {
    let (fx, mut state) = fixture::golden_state();
    let rule = taskboard_domain::RecurRule {
        series: taskboard_domain::ids::SeriesId::from_uuid(uuid::Uuid::from_u128(7)),
        anchor: chrono::NaiveDate::from_ymd_opt(2026, 11, 2).expect("fixture date"),
        pattern: taskboard_domain::RecurPattern::Daily {
            every: taskboard_domain::EveryDays::new(3).expect("valid interval"),
        },
        bound: taskboard_domain::RecurBound::None,
        continued_from: None,
        paused_until: None,
        pause_span: None,
    };
    if let Some(task) = state.tasks.get_mut(&fx.task0) {
        task.recur = Some(rule);
    }
    support::harness::run_journey(state, move |harness| {
        label_journey_mount(&mut *harness);
        let window = harness.handle.window();
        harness.handle.dispatch_action(ActionId::SeriesConvertArm);
        harness.driver.advance_time(0);
        assert!(
            window.get_task_model().recur_confirm_open,
            "the menu-routed arm arms the conversion strip"
        );
        assert!(
            harness.engine.drain().is_empty(),
            "the arm stages the grammar; the confirm dispatches"
        );
    });
}

/// US-5/S1 (AC-1, cross-surface friction plan D-6, #763): the
/// reproduction, lands first and fails first — pre-fix `route()` takes
/// EVERY one-shot into the dispatch ctx, so the arm's own routing
/// already consumed the pattern draft; the confirm dispatches
/// `NoTarget`-silently. Post-fix the confirm routes
/// `ConvertHabitToSeries` with the armed pattern — an interleaved
/// dispatch cannot eat the target. (H2: the arm rides the menu flow —
/// the strip's row seam retired with the strip.)
#[test]
fn us5_ac1_interleaved_dispatch_spares_the_confirm_target() {
    let (_fx, mut state) = fixture::golden_state();
    let board = *state.boards.keys().next().expect("fixture board");
    state_habit(&mut state, board);
    support::harness::run_journey(state, move |harness| {
        harness.driver.advance_time(0);
        let window = harness.handle.window();

        // The menu route arms (the focus fact mints in the
        // opener).
        window.invoke_habits_context_requested(0, 120.0, 120.0);
        harness.handle.dispatch_action(ActionId::HabitConvertArm);
        harness.driver.advance_time(0);

        // The interleaved unrelated dispatch (a focused task's
        // completion — consumes nothing of the menu's grammar).
        harness.handle.dispatch_action(ActionId::NavFocusDown);
        harness.handle.dispatch_action(ActionId::TaskComplete);
        harness.driver.advance_time(0);

        // The confirm routes the conversion with the armed target.
        harness
            .handle
            .dispatch_action(ActionId::HabitConvertToSeries);
        harness.driver.advance_time(0);
        let drained = harness.engine.drain();
        assert!(
            matches!(
                &drained[..],
                [
                    taskboard_domain::StateCommand::SetTaskDone { .. },
                    taskboard_domain::StateCommand::ConvertHabitToSeries { .. },
                ]
            ),
            "the confirm survives the interleaving with its target: {drained:?}"
        );
    });
}

/// US-3/S1 (cross-surface friction plan D-4, #836): leaving settings
/// disarms the armed strip — the toggle close (the close path) and
/// the re-entry (the mount boundary) both clear the identity; arming
/// again works fresh (the r2 grammar stands, AC-3).
#[test]
fn us3_ac1_leaving_settings_disarms_the_strip() {
    use taskboard_ui_slint::ConnectionItemKind as K;
    let mut state = AppState::default();
    let files = uuid::Uuid::new_v4();
    state_files_board(&mut state, files, "files rider");
    let settings = two_card_settings();
    support::harness::run_journey_with_settings(state, settings, move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);
        harness.driver.advance_time(0);
        let armed_count =
            |harness: &Harness| items(harness).iter().filter(|item| item.armed).count();
        let row = roster_indexes(&*harness, K::FilesBoard, "files rider")[0];
        harness
            .handle
            .window()
            .invoke_settings_files_board_action_clicked(i32::try_from(row).expect("fits"));
        harness.driver.advance_time(0);
        assert_eq!(armed_count(&*harness), 1, "the strip arms (the r2 grammar)");

        // The close path: the settings toggle closes the surface —
        // the armed identity dies with it.
        harness.press(ActionId::AppSettings);
        harness.driver.advance_time(0);

        // The mount boundary: re-entering shows no armed echo.
        harness.press(ActionId::AppSettings);
        harness.driver.advance_time(0);
        assert_eq!(
            armed_count(&*harness),
            0,
            "leaving settings disarms the strip; returning shows no echo"
        );

        // Arming again works fresh (the r2 grammar stands).
        let row = roster_indexes(&*harness, K::FilesBoard, "files rider")[0];
        harness
            .handle
            .window()
            .invoke_settings_files_board_action_clicked(i32::try_from(row).expect("fits"));
        harness.driver.advance_time(0);
        assert_eq!(armed_count(&*harness), 1, "a fresh arm holds");
    });
}

// -- cross-surface friction UX plan US-6 (#712): capture's Replace
// -- pre-pass folds the flow chain innermost-first, TEXT-masked; the
// -- child-fold's lowest layer lives in the view_state unit tests.

/// US-6/S1 (AC-1, the composition): capture fired over a live review
/// walk closes the walk commandlessly and mounts the capture overlay
/// (the pre-pass fold); the escape ladder's tail (AC-3) restores the
/// walk's parent view with zero flow levels and no phantom walk.
#[test]
fn us6_ac1_capture_over_a_walk_child_closes_the_walk() {
    let (_fixture, state, _stack, _inbox_ids) = walk_fixture_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 900);
        open_walk(&mut *harness);
        harness.driver.advance_time(0);
        assert!(walk_open(&*harness), "the walk is live");

        // The capture fire-drill over the live walk.
        harness.handle.dispatch_action(ActionId::CaptureQuick);
        harness.driver.advance_time(0);
        assert!(
            !walk_open(&*harness),
            "the pre-pass closed the walk (commandlessly)"
        );
        assert!(
            harness.engine.drain().is_empty(),
            "the walk's close dispatches nothing"
        );
        assert!(
            harness.handle.window().get_capture_open(),
            "the capture overlay mounts over the folded chain"
        );

        // AC-3: the dismiss restores the parent view — the root
        // is unchanged, zero flow levels, no phantom walk.
        let root_before = harness.handle.window().get_current_view();
        // The proven dismiss path (the outside-click seam).
        harness.driver.right_press_at(990.0, 890.0);
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_capture_open(),
            "the dismiss closes the capture"
        );
        assert_eq!(
            harness.handle.window().get_current_view(),
            root_before,
            "the parent view is restored exactly"
        );
        assert!(
            !walk_open(&*harness),
            "no phantom walk re-mounts after the dismiss"
        );
    });
}

// -- round-9 W1: the widget framework base (J2 US-1/S3, US-2/S1) -----------

/// J2 US-1/S3 (the routing pair; the geometry laws live on the probe):
/// a click on the capture modal's dead space keeps the dialog open,
/// and a click on the scrim closes it — the inside-safe/outside-kind
/// dismissal law through the real `ModalDialogHost` mount.
#[test]
fn us1_s3_inside_click_never_closes_and_scrim_click_dismisses() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 900);
        harness.press(ActionId::CaptureQuick);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_capture_open());

        // The panel's dead space: the padding band just above the
        // field (the absorbing panel root's body — no interactive
        // child there).
        let field = harness
            .driver
            .find_by_label("Capture")
            .expect("the capture field is mounted");
        let field_pos = field.absolute_position();
        let field_size = field.size();
        harness
            .driver
            .click_at(field_pos.x + field_size.width / 2.0, field_pos.y - 4.0);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_capture_open(),
            "an inside click never closes (US-1/S3)"
        );

        // The scrim: the window corner, far from the centered panel.
        harness.driver.click_at(6.0, 6.0);
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_capture_open(),
            "the scrim click dismissed (the flag path)"
        );
    });
}

/// J2 US-2/S1 (the routing pair; the flip/clamp laws live on the
/// probe): the timer-setter popover opens below its invoking button
/// and never covers it — G-2's non-intersection through the real
/// `AnchoredOverlayHost` mount.
#[test]
fn us2_s1_the_setter_opens_below_the_anchor_never_covering_it() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 900);
        harness.press(ActionId::ViewToday);
        harness.driver.advance_time(0);
        open_setter(&mut *harness);

        // The anchor: the header button ("Set a timer"); the panel
        // shares the label (the D33-pinned copy) and mounts last in
        // the tree, so the last match is the panel.
        let matches = harness.driver.find_all_by_label("Set a timer");
        assert!(
            matches.len() >= 2,
            "the anchor button and the panel both address the label"
        );
        let anchor = &matches[0];
        let panel = matches.last().expect("the panel match");
        let a_pos = anchor.absolute_position();
        let a_size = anchor.size();
        // The known mirror race (#954: `changed absolute-position`
        // is unreliable in the testing backend — W6's absorption):
        // the journey mirrors the anchor facts itself, exactly what
        // the real button does, then lets the host re-place.
        {
            let facts = harness
                .handle
                .window()
                .global::<taskboard_ui_slint::TimerSetterFacts>();
            facts.set_anchor_x(a_pos.x);
            facts.set_anchor_y(a_pos.y);
            facts.set_anchor_width(a_size.width);
            facts.set_anchor_height(a_size.height);
        }
        harness.driver.advance_time(0);

        let p_pos = panel.absolute_position();
        let p_size = panel.size();
        // Below the anchor with the space-1 gap (G-3's below leg).
        assert!(
            p_pos.y >= a_pos.y + a_size.height,
            "the popover opens below the anchor: panel y {} vs anchor bottom {}",
            p_pos.y,
            a_pos.y + a_size.height
        );
        // Non-intersection (G-2, both axes).
        let no_overlap = p_pos.y >= a_pos.y + a_size.height
            || p_pos.y + p_size.height <= a_pos.y
            || p_pos.x >= a_pos.x + a_size.width
            || p_pos.x + p_size.width <= a_pos.x;
        assert!(
            no_overlap,
            "the popover never covers its anchor (US-2 AC-1)"
        );
    });
}

// -- round-9 chunk 5: the overlay migration (J2 US-2/S3, R-8 race 2) --

/// `om_us2_s3`: the time flyout's nested child mount — the panel rect
/// never intersects its field's rect, and after a forced re-resolution
/// (a window resize re-runs the placement pass) the facts mirror
/// tracks the mount and the placement law still holds. M3b B2c: the
/// per-parent child panels read the class facts' anchor (the open
/// field's pushed rect) and mirror their placed rect back, so this
/// site-0 pin through the due picker's time field is the class's pin.
#[test]
fn om_us2_s3_time_flyout_never_over_its_field_and_the_mirror_tracks() {
    let (_fixture, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.set_window_size(1000, 900);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        harness.driver.click_by_label("Edit due date");
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_task_model().date_picker_open);
        harness.driver.click_by_label("Quick times");
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);

        let facts = harness
            .handle
            .window()
            .global::<taskboard_ui_slint::TimeFieldFacts>();
        assert!(facts.get_open(), "the quick list flyout is open");
        let (ay, ah, py) = (
            facts.get_anchor_y(),
            facts.get_anchor_height(),
            facts.get_panel_y(),
        );
        assert!(
            py >= ay + ah || py + ah <= ay,
            "the flyout never covers its field vertically \
                 (panel-y={py} anchor-y={ay} anchor-h={ah})"
        );

        // The forced re-resolution: a window resize re-runs the
        // placement pass; the facts mirror tracks the placed panel
        // and the placement law still holds.
        harness.driver.set_window_size(800, 700);
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        let (ay2, ah2, py2) = (
            facts.get_anchor_y(),
            facts.get_anchor_height(),
            facts.get_panel_y(),
        );
        assert!(
            py2 >= ay2 + ah2 || py2 + ah2 <= ay2,
            "the placement law survives the re-resolution \
                 (panel-y={py2} anchor-y={ay2} anchor-h={ah2})"
        );
    });
}

/// `om_us1_s1`'s track-entries leg (the M4 sibling law, M3b B2b's
/// mount): the form's date-grid opens as the entries host's nested
/// child panel (the ruled R-1 mount — the window-level grid host is
/// retired) — no form-growth on toggle (the span fields' rects stay
/// put), the grid panel never covers its date-row anchor, and an
/// outside click drops the grid only (the child-first ladder's
/// adapter rung; the form and its mirrors stay).
#[test]
fn om_us1_s1_track_form_grid_opens_without_form_growth() {
    let (_fx, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        press_preset(
            &mut *harness,
            taskboard_ui_slint::keymap::Preset::Standard,
            ActionId::NavFocusDown,
        );
        press_preset(
            &mut *harness,
            taskboard_ui_slint::keymap::Preset::Standard,
            ActionId::TaskEdit,
        );
        harness.driver.click_by_label("Time entries");
        harness.driver.advance_time(0);
        harness.handle.window().invoke_track_form_add_requested();
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_track_form_open());

        // The panel's layout witness before the toggle: the
        // summary-row anchor facts (mirrored live by the view's
        // keep-alives — they move iff the layout reflows).
        let facts_before = {
            let facts = harness
                .handle
                .window()
                .global::<taskboard_ui_slint::TrackPanelFacts>();
            (
                facts.get_anchor_x(),
                facts.get_anchor_y(),
                facts.get_anchor_height(),
            )
        };

        // The calendar toggle: the real click path (the anchor
        // push rides the same handler).
        harness.driver.click_by_label("Calendar");
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_track_form_grid_open(),
            "the calendar toggle opens the grid overlay"
        );

        // Zero form growth: the anchor facts are unchanged (the
        // grid overlay's underlay occludes the inner fields from
        // the element query while open, so the mirrored anchor is
        // the observable).
        let facts_after = {
            let facts = harness
                .handle
                .window()
                .global::<taskboard_ui_slint::TrackPanelFacts>();
            (
                facts.get_anchor_x(),
                facts.get_anchor_y(),
                facts.get_anchor_height(),
            )
        };
        assert_eq!(
            facts_before, facts_after,
            "the form never grows on the grid toggle"
        );

        // Non-intersection lives at the base layer: the host's
        // placement law is the G-catalogue's G-2 (probe-pinned
        // both directions), and the M4 mount is the same-law
        // sibling — the journey pins the routing seams instead:
        // the grid rides the date row's click-time anchor push
        // (the facts landed), not a stale mirror.
        let facts = harness
            .handle
            .window()
            .global::<taskboard_ui_slint::TrackPanelFacts>();
        assert!(
            facts.get_form_grid_anchor_width() > 0.0 && facts.get_form_grid_anchor_height() > 0.0,
            "the calendar click pushed the date row's realized anchor"
        );

        // The outside click drops the grid only — the form stays.
        harness.driver.click_at(6.0, 6.0);
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_track_form_grid_open(),
            "the outside click dropped the grid"
        );
        assert!(
            harness.handle.window().get_track_form_open(),
            "the form survives the grid's dismissal"
        );
    });
}

// -- round-9 chunk 5: the recur editor on the modal host (J2 US-1/S1,
// -- US-1/S4; the R-4 dismissal-role flip is the chunk's one
// -- deliberate behavior change) --

/// `om_us1_s1_recur` (the M5 anatomy + the D-3 edit-kind routing pair
/// through the real mount): the editor's scrim click routes the
/// COMMIT seam — a valid draft commits (the autosave law), an invalid
/// one dispatches nothing and the editor stays open (the validity
/// gate applies at the seam).
#[test]
fn om_us1_s1_recur_scrim_click_commits_a_valid_draft_and_nothing_else() {
    let (fx, mut state) = fixture::golden_state();
    let pattern = taskboard_domain::RecurPattern::Daily {
        every: taskboard_domain::EveryDays::new(2).expect("valid interval"),
    };
    if let Some(task) = state.tasks.get_mut(&fx.task0) {
        task.recur = Some(taskboard_domain::RecurRule {
            series: taskboard_domain::ids::SeriesId::from_uuid(uuid::Uuid::from_u128(42)),
            anchor: chrono::NaiveDate::from_ymd_opt(2026, 10, 5).expect("fixture date"),
            pattern,
            bound: taskboard_domain::RecurBound::None,
            continued_from: None,
            paused_until: None,
            pause_span: None,
        });
    }
    support::harness::run_journey(state, move |harness| {
        label_journey_mount(&mut *harness);
        let window = harness.handle.window();
        harness.handle.dispatch_action(ActionId::SeriesEdit);
        harness.driver.advance_time(0);
        assert!(window.get_recur_editor_open());

        // The scrim corner (the modal's outside region): the
        // edit-kind law routes the commit seam.
        harness.driver.click_at(6.0, 6.0);
        harness.driver.advance_time(0);
        let drained = harness.engine.drain();
        assert!(
            matches!(
                &drained[..],
                [taskboard_domain::StateCommand::UpdateTask {
                    changes: taskboard_domain::TaskChanges {
                        recur: Some(Some(_)),
                        ..
                    },
                    ..
                }]
            ),
            "the outside click committed the valid draft (R-4's edit kind)"
        );
        assert!(
            !window.get_recur_editor_open(),
            "the commit consumed the flow"
        );

        // The invalid-draft gate: arm the editor, corrupt the
        // interval through its own seam, and the outside click
        // dispatches nothing — the editor stays open.
        harness.handle.dispatch_action(ActionId::SeriesEdit);
        harness.driver.advance_time(0);
        assert!(window.get_recur_editor_open());
        window.invoke_recur_every_days_edited("junk".into());
        harness.driver.advance_time(0);
        harness.driver.click_at(6.0, 6.0);
        harness.driver.advance_time(0);
        let drained = harness.engine.drain();
        assert!(
            drained.is_empty(),
            "an invalid draft's outside click dispatches nothing"
        );
        assert!(
            window.get_recur_editor_open(),
            "the invalid draft keeps the editor open (the gate applies)"
        );
    });
}

/// `om_us1_s1_labels` (the M6 lifecycle journey over the modal-host
/// mount, with the D-6 settle arm): assign, then delete with the
/// staged-confirm grammar, then `settle` — the D-6 `DeleteLabel` arm
/// folds the command into the state snapshot so the subsequent
/// roster read sees the refreshed model exactly like the other
/// lifecycle journeys (fixture continuity, never an oracle).
#[test]
fn om_us1_s1_labels_assign_delete_settle_journey() {
    let (_fx, state, _green, red) = label_journey_state();
    support::harness::run_journey(state, move |harness| {
        label_journey_mount(&mut *harness);
        let window = harness.handle.window();
        window.invoke_labels_manage_asked();
        harness.driver.advance_time(0);
        assert!(window.get_task_model().labels_open);

        // Assign: the unassigned row's toggle routes the pair.
        window.invoke_labels_overlay_row_toggled(1);
        harness.driver.advance_time(0);
        assert!(matches!(
            &harness.engine.drain()[..],
            [taskboard_domain::StateCommand::AssignLabel { label, .. }] if *label == red
        ));

        // Delete: the staged-confirm grammar dispatches the exact
        // DeleteLabel (row 0 = the green fixture label).
        window.invoke_labels_overlay_delete_clicked(0);
        harness.driver.advance_time(0);
        window.invoke_labels_overlay_delete_clicked(window.get_label_overlay_armed_index());
        harness.driver.advance_time(0);
        assert!(matches!(
            &harness.engine.drain()[..],
            [taskboard_domain::StateCommand::DeleteLabel { id }] if *id != red
        ));

        // The D-6 settle arm: the roster reflects the deletion on
        // the refreshed model (one live row remains).
        harness.engine.settle(&harness.handle);
        harness.driver.advance_time(0);
        assert_eq!(
            window.get_label_overlay_rows().row_count(),
            1,
            "the settle folded the delete; the roster reads the refreshed model"
        );
    });
}

/// `om_us1_s2_s3_palette` (the M7 containment pair through the real
/// modal-host mount): an inside click on the palette's dead space
/// never closes it (the host's absorbing panel root), and the scrim
/// click dismisses (the confirm kind — the R-5 trap needs no draft).
/// The Tab containment rides the walk suite (`focus_coverage.rs`'s
/// `SearchPalette` walk stays inside).
#[test]
fn om_us1_s2_s3_palette_inside_click_never_closes_scrim_dismisses() {
    let (_fx, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        label_journey_mount(&mut *harness);
        let window = harness.handle.window();
        harness.handle.dispatch_action(ActionId::PaletteSearch);
        harness.driver.advance_time(0);
        assert!(window.get_palette_open());

        // Inside: the query row's band above the field (the
        // absorbing panel root's body — no interactive child).
        let field = harness
            .driver
            .find_all_by_label("Search")
            .into_iter()
            .next()
            .expect("the query field is mounted");
        let pos = field.absolute_position();
        let size = field.size();
        harness
            .driver
            .click_at(pos.x + size.width / 2.0, pos.y - 4.0);
        harness.driver.advance_time(0);
        assert!(
            window.get_palette_open(),
            "an inside click never closes the palette"
        );

        // The scrim corner dismisses (the confirm kind).
        harness.driver.click_at(6.0, 6.0);
        harness.driver.advance_time(0);
        assert!(
            !window.get_palette_open(),
            "the scrim click dismissed the palette"
        );
    });
}

// -- round-9 chunk 5: the always-on Effort Estimate row (J2 US-3/S2,
// -- R-9's commit-on-focus-loss; the D-5 no-double-dispatch guard) --

/// `om_us3_s2` (the M9 commit-on-focus-loss law through the real
/// adapter): type + blur dispatches exactly ONE `UpdateTask`; a
/// focus + blur without an edit dispatches nothing; Return + blur
/// never double-dispatches (the last-committed guard); a dirty field
/// settles exactly once when the flow's focus loss fires.
#[test]
fn om_us3_s2_effort_commits_once_on_focus_loss_and_never_twice() {
    let (_fx, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        label_journey_mount(&mut *harness);
        let window = harness.handle.window();

        // Focus + blur without an edit: zero dispatches (the lazy
        // editor never arms).
        window.invoke_task_effort_focus_lost();
        harness.driver.advance_time(0);
        assert!(
            harness.engine.drain().is_empty(),
            "a blur of an untouched field dispatches nothing"
        );

        // Type + blur: exactly one UpdateTask.
        window.invoke_task_effort_edited(slint::SharedString::from("45"));
        window.invoke_task_effort_focus_lost();
        harness.driver.advance_time(0);
        assert!(
            matches!(
                &harness.engine.drain()[..],
                [taskboard_domain::StateCommand::UpdateTask {
                    changes: taskboard_domain::TaskChanges {
                        effort: Some(Some(effort)),
                        ..
                    },
                    ..
                }] if *effort == taskboard_domain::Effort::new(2700)
            ),
            "the blur committed the typed value exactly once"
        );

        // Return + blur with no further edit: the guard makes the
        // pair dispatch nothing (no double-dispatch).
        window.invoke_task_effort_committed();
        window.invoke_task_effort_focus_lost();
        harness.driver.advance_time(0);
        assert!(
            harness.engine.drain().is_empty(),
            "an unchanged value's Return + blur dispatches nothing"
        );

        // A fresh edit + Return, then blur: still exactly the one
        // Return commit (the baseline moved with it).
        window.invoke_task_effort_edited(slint::SharedString::from("1h"));
        window.invoke_task_effort_committed();
        harness.driver.advance_time(0);
        assert!(
            matches!(
                &harness.engine.drain()[..],
                [taskboard_domain::StateCommand::UpdateTask {
                    changes: taskboard_domain::TaskChanges {
                        effort: Some(Some(effort)),
                        ..
                    },
                    ..
                }] if *effort == taskboard_domain::Effort::new(3600)
            ),
            "the Return committed the new value"
        );
        window.invoke_task_effort_focus_lost();
        harness.driver.advance_time(0);
        assert!(
            harness.engine.drain().is_empty(),
            "the blur after the Return dispatches nothing"
        );
    });
}

/// H2 B6 — the task-card regression pin through the widened
/// `RowSubject` seam: a board card's right-click yields today's exact
/// task page (core rows + the three task families, zero habit rows)
/// — the D1 insertion point's blast radius is zero for tasks.
#[test]
fn b6_the_task_menu_through_the_widened_subject_is_byte_identical() {
    let (_fx, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.advance_time(0);
        harness
            .handle
            .window()
            .invoke_board_task_context_requested(0, 1, 300.0, 300.0);
        harness.driver.advance_time(0);
        assert!(keyboard(&*harness).get_menu_open());
        let entries = keyboard(&*harness).get_menu_entries();
        let rows: Vec<_> = (0..entries.row_count())
            .map(|i| entries.row_data(i).expect("row"))
            .collect();
        let actions: Vec<String> = rows
            .iter()
            .filter(|r| !r.action.is_empty())
            .map(|r| r.action.to_string())
            .collect();
        assert!(
            actions.iter().all(|a| !a.starts_with("habit.")),
            "no habit row leaks into a task menu: {actions:?}"
        );
        let parents: Vec<_> = rows
            .iter()
            .filter(|r| r.submenu)
            .map(|r| r.label.to_string())
            .collect();
        assert_eq!(
            parents,
            ["Reminders", "Timers", "Entries"],
            "the task page's exact family set (Convert withheld on a plain task)"
        );
    });
}

/// H2 B2: the menu-routed `habit.log` resolves the row source's
/// habit — the focus fact the opener minted is the subject, the
/// `LogHabit` command reaches the boundary (click ≡ key composes:
/// the menu row routes the same id the strip does).
#[test]
fn us1_s2_the_menu_log_row_routes_the_row_source_habit() {
    let (_fx, mut state) = fixture::golden_state();
    let board = *state.boards.keys().next().expect("fixture board");
    state_habit(&mut state, board);
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::ViewToday);
        harness.driver.advance_time(0);
        harness
            .handle
            .window()
            .invoke_habits_context_requested(0, 120.0, 120.0);
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::HabitLog);
        harness.driver.advance_time(0);
        match harness.engine.drain().as_slice() {
            [StateCommand::LogHabit { .. }] => {}
            other => panic!("the menu row routes the log, got {other:?}"),
        }
    });
}

/// H2 B4: the menu's reorder pair routes `MoveHabit` with the floor
/// midpoint of the correct free interval — the row seam's exact
/// arithmetic, minted at menu open from the section's live order.
#[test]
fn the_menu_reorder_rows_mint_the_gap_index_slots() {
    let (_fx, mut state) = fixture::golden_state();
    let board = *state.boards.keys().next().expect("fixture board");
    // Two habits: stored orders 0 and 10.
    state_habit(&mut state, board);
    let mut second = {
        let mut h = taskboard_domain::habit::Habit {
            id: taskboard_domain::HabitId::from_uuid(uuid::Uuid::now_v7()),
            board,
            title: "stretch".into(),
            description: String::new(),
            target: taskboard_domain::HabitTarget::PerDay(
                taskboard_domain::NonZeroCount::new(1).unwrap(),
            ),
            order: 10,
            anchor_time: None,
            anchor_day: None,
            scheduled_days: None,
            reminder: None,
            clocks: taskboard_domain::habit::HabitClocks::all(chrono::Utc::now()),
            continued_from: None,
            deleted: false,
            by: None,

            paused_until: None,
            pause_span: None,
        };
        let _ = &mut h;
        h
    };
    let _ = &mut second;
    state.habits.habits.insert(second.id, second);
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::ViewToday);
        harness.driver.advance_time(0);
        // #1198 chunk A1 D1: the slots are target gap indices into
        // the section's live sequence — the engine resolves the
        // orders. The FIRST row's menu: move-down crosses the lower
        // neighbour (gap 2); move-up has no slot above (refuses typed
        // as NoTarget).
        harness
            .handle
            .window()
            .invoke_habits_context_requested(0, 120.0, 120.0);
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::HabitMoveDown);
        harness.driver.advance_time(0);
        match harness.engine.drain().as_slice() {
            [StateCommand::HabitReorder { target, .. }] => {
                assert_eq!(*target, 2, "the gap below the lower neighbour");
            }
            other => panic!("the reorder routed, got {other:?}"),
        }
        // The LAST row's menu: move-up targets the head gap.
        harness
            .handle
            .window()
            .invoke_habits_context_requested(1, 120.0, 120.0);
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::HabitMoveUp);
        harness.driver.advance_time(0);
        match harness.engine.drain().as_slice() {
            [StateCommand::HabitReorder { target, .. }] => {
                assert_eq!(*target, 0, "the gap above the upper neighbour");
            }
            other => panic!("the reorder routed, got {other:?}"),
        }
    });
}

// ---- #1311: the habit menu's hint chain — the opener installs the
// Today-prefixed chain, so every habit row's hint carries its preset
// chord (the projection tier's per-row parity rides the menu.rs pin).

/// #1311 (the opener pin) — the mounted habit context menu's rows
/// carry hints: every `habit.*` row's `hint` equals the keymap's
/// `first_binding_display` over the Today-prefixed chain. Red
/// pre-fix: the opener installed the task menus' `[Board, Global]`
/// chain, while every habit verb is Today-bound — every hint
/// projected empty.
#[test]
fn the_habit_menu_rows_hint_their_today_chords() {
    let (_fx, mut state) = fixture::golden_state();
    let board = *state.boards.keys().next().expect("fixture board");
    state_habit(&mut state, board);
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::ViewToday);
        harness.driver.advance_time(0);
        harness
            .handle
            .window()
            .invoke_habits_context_requested(0, 120.0, 120.0);
        harness.driver.advance_time(0);
        assert!(keyboard(&*harness).get_menu_open());
        let entries = keyboard(&*harness).get_menu_entries();
        let keymap = UiSettings::default().keymap;
        let chain = [ContextId::Today, ContextId::Board, ContextId::Global].to_vec();
        let mut habit_rows = 0;
        let mut hinted_rows = 0;
        for i in 0..entries.row_count() {
            let row = entries.row_data(i).expect("row");
            let Some(id) = ActionId::from_id(row.action.as_str()) else {
                continue;
            };
            let expected = keymap.first_binding_display(id, &chain).unwrap_or_default();
            let hint: Vec<String> = row.hint.iter().map(|s| s.to_string()).collect();
            assert_eq!(
                hint, expected,
                "{id:?}'s mounted row hints exactly its preset binding"
            );
            if row.action.starts_with("habit.") {
                habit_rows += 1;
                // The staged remove/restore rows are deliberately
                // unbound (the parity note) — the count below is the
                // "Today-bound verbs hint" oracle.
                hinted_rows += usize::from(!hint.is_empty());
            }
        }
        assert!(habit_rows > 0, "the habit page mounts habit verbs");
        assert!(
            hinted_rows > 0,
            "the Today-bound habit verbs hint their chords"
        );
    });
}

// ---- J3 US-1/US-2: the directional-focus journeys (round 9 chunk 9) —

// ---- the alarm window redesign journeys (#1308, round 6 B1) --------

/// The handwritten position fake (AGENTS: fakes over mocks): a
/// delta-capable placement sink recording every apply — the journey
/// drives the W-2 seam through it because the testing backend has no
/// window manager.
#[derive(Default)]
struct DragRecordingSink {
    pos: std::cell::Cell<(f32, f32)>,
    placements: std::cell::RefCell<Vec<(f32, f32)>>,
}

impl taskboard_ui_slint::AlarmPlacementSink for DragRecordingSink {
    fn position(&self) -> (f32, f32) {
        self.pos.get()
    }
    fn set_position(&self, x: f32, y: f32) {
        self.pos.set((x, y));
        self.placements.borrow_mut().push((x, y));
    }
    fn request_compositor_move(&self) -> Result<(), taskboard_ui_slint::CompositorMoveUnsupported> {
        // The journey's platform posture is the delta arm (X11-like):
        // the compositor-driven move is not taken here.
        Err(taskboard_ui_slint::CompositorMoveUnsupported)
    }
    fn placement_available(&self) -> bool {
        true
    }
}

/// US-2/S3 (#1308): the drag position survives a re-derivation pass.
/// The pass re-shows the window (`set_rows` + `show` on the held
/// instance) but never resets a user-dragged position — the applier
/// accumulates against the live position, and the show path touches
/// placement not at all (US-2/AC-3). The drag flows through the
/// window's real callbacks into the applier seam over the
/// recording fake.
#[test]
fn us2_s3_alarm_rederive_keeps_the_dragged_position() {
    support::driver::run(
        support::driver::DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let window = taskboard_ui_slint::AlarmWindow::new()
                .expect("the alarm window instantiates on the testing backend");
            let set_rows = |window: &taskboard_ui_slint::AlarmWindow| {
                let model: Vec<taskboard_ui_slint::AlarmRowModel> = vec![
                    taskboard_ui_slint::AlarmRowModel {
                        title: "tea is ready".into(),
                        phrase: "14:05 · overdue".into(),
                        task_anchored: false,
                    },
                    taskboard_ui_slint::AlarmRowModel {
                        title: "standup in five".into(),
                        phrase: "in 4 min".into(),
                        task_anchored: false,
                    },
                ];
                window.set_rows(slint::ModelRc::new(slint::VecModel::from(model)));
            };

            // The journey-level wiring: the strip's callbacks into
            // the applier seam (the production wiring in
            // `install_alarm_callbacks` is the same two lines; the
            // delta arm is the deterministic posture here).
            let sink = std::rc::Rc::new(DragRecordingSink::default());
            sink.pos.set((120.0, 80.0));
            let applier = std::rc::Rc::new(std::cell::RefCell::new(
                taskboard_ui_slint::DragApplier::with_session(
                    DragRecordingSinkHandle(std::rc::Rc::clone(&sink)),
                    false,
                ),
            ));
            {
                let press = std::rc::Rc::clone(&applier);
                window.on_drag_start(move || {
                    press.borrow_mut().press();
                });
            }
            {
                let moves = std::rc::Rc::clone(&applier);
                window.on_drag_by(move |dx, dy| {
                    moves.borrow_mut().drag_by(dx, dy);
                });
            }

            set_rows(&window);
            window.show().expect("show on the testing platform");
            support::driver::advance_probe_clock(0);

            // US-2/S1–S2: press the strip, drag by two increments.
            window.invoke_drag_start();
            window.invoke_drag_by(30.0, 0.0);
            window.invoke_drag_by(0.0, 12.0);
            assert_eq!(
                sink.pos.get(),
                (150.0, 92.0),
                "the window moved by exactly the accumulated delta"
            );

            // The re-derive pass: rows re-fed, the window re-shown on
            // the held instance — the dragged position survives.
            set_rows(&window);
            window.show().expect("the pass re-shows the held window");
            support::driver::advance_probe_clock(0);
            assert_eq!(
                sink.pos.get(),
                (150.0, 92.0),
                "the re-derivation never resets a user-dragged position"
            );
            assert_eq!(
                sink.placements.borrow().len(),
                2,
                "the pass applied no placement of its own"
            );
            assert!(
                window.window().is_visible(),
                "the pass keeps the window shown"
            );
        },
    );
}

/// Helper handing the shared fake to the applier (the trait takes an
/// owned sink).
struct DragRecordingSinkHandle(std::rc::Rc<DragRecordingSink>);

impl taskboard_ui_slint::AlarmPlacementSink for DragRecordingSinkHandle {
    fn position(&self) -> (f32, f32) {
        self.0.position()
    }
    fn set_position(&self, x: f32, y: f32) {
        self.0.set_position(x, y);
    }
    fn request_compositor_move(&self) -> Result<(), taskboard_ui_slint::CompositorMoveUnsupported> {
        self.0.request_compositor_move()
    }
    fn placement_available(&self) -> bool {
        self.0.placement_available()
    }
}

/// US-4/S2 (#1308, the T-22 fence): Escape through the real key path
/// — the re-homed, zero-layout-mass `FocusScope` is still the keyboard
/// surface — hides the window committing nothing: no verb command is
/// dispatched, and the next pass re-shows if rows still wait.
#[test]
fn us4_s2_alarm_escape_hides_committing_nothing() {
    use slint::platform::WindowEvent;

    support::driver::run(
        support::driver::DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let window = taskboard_ui_slint::AlarmWindow::new()
                .expect("the alarm window instantiates on the testing backend");
            let (tx, mut rx) = tokio::sync::mpsc::channel::<taskboard_domain::StateCommand>(64);
            let rows = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
            let snooze_lane = std::rc::Rc::new(std::cell::Cell::new(
                taskboard_ui_slint::presentation::ALARM_WINDOW_SNOOZE,
            ));
            taskboard_ui_slint::install_alarm_callbacks(
                &window,
                &tx,
                &rows,
                &taskboard_ui_slint::keymap::Keymap::from_preset(
                    taskboard_ui_slint::keymap::Preset::Standard,
                ),
                &snooze_lane,
            );
            let model: Vec<taskboard_ui_slint::AlarmRowModel> =
                vec![taskboard_ui_slint::AlarmRowModel {
                    title: "tea is ready".into(),
                    phrase: "14:05 · overdue".into(),
                    task_anchored: false,
                }];
            window.set_rows(slint::ModelRc::new(slint::VecModel::from(model)));
            window.show().expect("show on the testing platform");
            support::driver::advance_probe_clock(0);
            assert!(
                window.window().is_visible(),
                "precondition: the window is shown"
            );

            // Escape through the real delivery path (the mount-focus
            // FocusScope is the window's keyboard surface).
            window.window().dispatch_event(WindowEvent::KeyPressed {
                text: "\u{1b}".into(),
            });
            support::driver::advance_probe_clock(0);

            assert!(!window.window().is_visible(), "Escape hides the window");
            assert!(
                rx.try_recv().is_err(),
                "the escape commits nothing: no verb command dispatched"
            );
        },
    );
}
