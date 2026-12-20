// SPDX-License-Identifier: AGPL-3.0-only

//! Due/scheduled editors, steppers, combobox, due picker, description editor, Today/Inbox triage, and kiosk mount journeys.

use crate::habit_surface_journeys::state_habit;
use crate::journeys_support::{
    current_view, keyboard, local_midnight, local_wall, window_end_utc, window_start_utc,
};
use crate::support;
use chrono::TimeDelta;
use slint::ComponentHandle as _;
use slint::Model as _;
use support::driver::{JourneyDriver, SlintDriver, find_all_by_id_on};
use support::fixture;
use support::harness::Harness;
use taskboard_domain::StateCommand;
use taskboard_ui_slint::View;
use taskboard_ui_slint::actions::ActionId;
use taskboard_ui_slint::keymap::stroke::parse;

/// R2 D25 — the due editor's typed path: ISO commits at 00:00 UTC,
/// `+N<unit>` commits relative to now (bracketed by the journey's own
/// clock reads), an empty accept clears, and a refusal dispatches
/// nothing while keeping the buffer.
#[test]
#[allow(clippy::too_many_lines)] // the walk is the contract's length
fn the_typed_due_entries_reach_the_boundary() {
    let (fixture, mut state) = fixture::journey_state();
    let due = local_midnight(2030, 1, 31);
    state
        .tasks
        .get_mut(&fixture.task1)
        .expect("fixture task")
        .duedate = Some(due);
    support::harness::run_journey(state, move |harness| {
        // One walk into task1's detail; the editor re-opens by
        // its cell after every commit (the view stays put).
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        let open_editor = |harness: &mut Harness| {
            assert_eq!(harness.handle.window().get_current_view(), View::TaskDetail);
            harness.driver.click_by_label("Edit due date");
            harness.driver.advance_time(0);
            assert!(
                keyboard(harness).get_vi_insert(),
                "the editor opened in insert mode"
            );
        };

        // ISO: commits at the date's midnight UTC.
        open_editor(&mut *harness);
        harness.clear_seeded();
        harness.type_text("2030-02-28");
        harness.stroke(parse("Return").expect("Return"));
        harness.assert_commands(&[StateCommand::UpdateTask {
            id: fixture.task1,
            changes: taskboard_domain::TaskChanges {
                duedate: Some(Some(window_end_utc(2030, 2, 28))),
                ..taskboard_domain::TaskChanges::default()
            },
        }]);

        // Round-3 D11: opening seeds the buffer with the set
        // value — Return untouched re-commits the SAME value (the
        // accidental clear is dead; the engine treats it as a
        // content no-op, blessed by the acceptance).
        open_editor(&mut *harness);
        harness.stroke(parse("Return").expect("Return"));
        harness.assert_commands(&[StateCommand::UpdateTask {
            id: fixture.task1,
            changes: taskboard_domain::TaskChanges {
                duedate: Some(Some(window_end_utc(2030, 1, 31))),
                ..taskboard_domain::TaskChanges::default()
            },
        }]);

        // The x-clear stages the clear; Return commits it
        // (`Some(None)`).
        open_editor(&mut *harness);
        harness
            .driver
            .find_by_label("Clear")
            .expect("the x affordance is mounted")
            .invoke_default_action();
        harness.driver.advance_time(0);
        harness.stroke(parse("Return").expect("Return"));
        harness.assert_commands(&[StateCommand::UpdateTask {
            id: fixture.task1,
            changes: taskboard_domain::TaskChanges {
                duedate: Some(None),
                ..taskboard_domain::TaskChanges::default()
            },
        }]);

        // Relative: now + 2d, bracketed by the journey's own reads.
        open_editor(&mut *harness);
        harness.clear_seeded();
        let before = chrono::Utc::now();
        harness.type_text("+2d");
        harness.stroke(parse("Return").expect("Return"));
        let after = chrono::Utc::now();
        let drained = harness.engine.drain();
        match drained.as_slice() {
            [StateCommand::UpdateTask { id, changes, .. }] => {
                assert_eq!(id, &fixture.task1);
                let offset = changes
                    .duedate
                    .expect("the due arm is Some(_)")
                    .expect("a set, not a clear")
                    - before;
                assert!(
                    offset >= TimeDelta::try_days(2).unwrap() - TimeDelta::try_seconds(1).unwrap()
                        && offset <= TimeDelta::try_days(2).unwrap() + (after - before),
                    "+2d lands inside the journey's clock bracket, got {offset}"
                );
            }
            other => panic!("the relative commit reached the boundary, got {other:?}"),
        }

        // A refusal dispatches nothing and keeps the buffer.
        open_editor(&mut *harness);
        harness.clear_seeded();
        harness.type_text("junk");
        harness.stroke(parse("Return").expect("Return"));
        harness.assert_commands(&[]);
        let field = harness
            .driver
            .find_by_label("Due date entry")
            .expect("the editor stays open on a refusal");
        assert_eq!(
            field.value().as_deref(),
            Some("junk"),
            "the refused buffer is kept"
        );
        harness.stroke(parse("Escape").expect("Escape"));
        harness.assert_commands(&[]);
    });
}

/// Round-3 D8 (acceptance b) — scheduled parity: the start-date cell
/// opens the *same* editor over the other field; a typed ISO reaches
/// the boundary as `scheduled: Some(Some(_))`, the x-clear + Return
/// as `Some(None)`, and `duedate` stays untouched throughout.
#[test]
fn the_scheduled_editor_reaches_the_boundary_with_parity() {
    let (fixture, mut state) = fixture::journey_state();
    state
        .tasks
        .get_mut(&fixture.task1)
        .expect("fixture task")
        .scheduled = Some(local_midnight(2030, 3, 15));
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        harness.driver.click_by_label("Edit start date");
        harness.driver.advance_time(0);
        assert!(
            keyboard(&*harness).get_vi_insert(),
            "the editor opened in insert mode"
        );

        // Typed ISO lands on `scheduled`, `duedate` untouched.
        harness.clear_seeded();
        harness.type_text("2030-04-01");
        harness.stroke(parse("Return").expect("Return"));
        harness.assert_commands(&[StateCommand::UpdateTask {
            id: fixture.task1,
            changes: taskboard_domain::TaskChanges {
                scheduled: Some(Some(window_start_utc(2030, 4, 1))),
                ..taskboard_domain::TaskChanges::default()
            },
        }]);

        // The x-clear stages the clear; Return commits `Some(None)`.
        harness.driver.click_by_label("Edit start date");
        harness.driver.advance_time(0);
        harness.clear_seeded();
        harness.stroke(parse("Return").expect("Return"));
        harness.assert_commands(&[StateCommand::UpdateTask {
            id: fixture.task1,
            changes: taskboard_domain::TaskChanges {
                scheduled: Some(None),
                ..taskboard_domain::TaskChanges::default()
            },
        }]);
    });
}

/// R4 D23 (F19) — the steppers work from an empty time: a date-only
/// picker seeds midnight on the first backward step (23:45 the
/// previous day, the readout leaves `--:--`), and the first forward
/// step lands 00:15; the eventual commit carries the stepped instant.
#[test]
fn steppers_seed_and_step_from_empty() {
    let (fixture, mut state) = fixture::journey_state();
    state
        .tasks
        .get_mut(&fixture.task1)
        .expect("fixture task")
        .duedate = Some(local_midnight(2030, 1, 31));
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        harness.driver.click_by_label("Edit due date");
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_task_model().date_time_text,
            "--:--",
            "a midnight anchor stays date-only — no phantom time"
        );

        // The first backward step seeds midnight and wraps to the
        // previous day's 23:45; the readout follows.
        harness.handle.window().invoke_task_date_picker_key(9);
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_task_model().date_time_text,
            "23:45",
            "the seed made a time exist and the step wrapped"
        );

        // The commit carries the stepped instant — cursor date
        // followed the wrap backward. (Grid-Enter no longer
        // commits — r4 D25's hand-over; the combobox funnel does.)
        harness
            .handle
            .window()
            .invoke_task_date_time_accepted("23:45".into());
        harness.assert_commands(&[StateCommand::UpdateTask {
            id: fixture.task1,
            changes: taskboard_domain::TaskChanges {
                duedate: Some(Some(local_wall(2030, 1, 30, 23, 45))),
                ..taskboard_domain::TaskChanges::default()
            },
        }]);

        // A fresh editor: the first forward step from empty is
        // 00:15 the same day.
        harness.driver.click_by_label("Edit due date");
        harness.driver.advance_time(0);
        harness.handle.window().invoke_task_date_picker_key(10);
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_task_model().date_time_text,
            "00:15",
            "the seed stepped forward"
        );
    });
}

/// R4 D24 (F20) — the click-away rule on the date fields: a
/// parseable non-empty buffer commits (the same funnel as Return),
/// junk and empty discard (no command, the prior value survives, the
/// editor collapses). Both date fields ride the same rule.
#[test]
#[allow(clippy::too_many_lines)] // the rule's three legs, both fields
fn click_away_commits_parseable_and_discards_junk() {
    let (fixture, mut state) = fixture::journey_state();
    state
        .tasks
        .get_mut(&fixture.task1)
        .expect("fixture task")
        .duedate = Some(local_midnight(2030, 1, 31));
    support::harness::run_journey(state.clone(), move |harness| {
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        // The click-away under the C-4(a) child-first ladder (M3b
        // B2a, #1254): while the picker (the editor host's nested
        // child) is open, the FIRST outside click closes only the
        // child — the editor stays armed, buffer intact, nothing
        // dispatches — and the next one reaches the rule's settle.
        let click_away = |harness: &mut Harness| {
            // Outside every panel for both editors: the window's
            // top-left corner (the point (600, 450) this journey used
            // before lands INSIDE the scheduled editor's picker — a
            // click the nested child now delivers to its own rows).
            let picker_open = harness.handle.window().get_task_model().date_picker_open;
            let (x, y) = (2.0, 2.0);
            harness.driver.click_at(x, y);
            harness.driver.advance_time(0);
            if picker_open {
                {
                    let window = harness.handle.window();
                    assert!(
                        !window.get_task_model().date_picker_open,
                        "the first outside click closes the child"
                    );
                    assert!(
                        window.get_task_model().due_open || window.get_task_model().scheduled_open,
                        "the first outside click closes ONLY the child"
                    );
                }
                assert!(
                    harness.engine.drain().is_empty(),
                    "closing the child dispatches nothing"
                );
                harness.driver.click_at(600.0, 450.0);
                harness.driver.advance_time(0);
            }
        };
        // (a) Junk: the click-away discards — no command, the
        // editor collapses, the prior due survives a reopen.
        harness.driver.click_by_label("Edit due date");
        harness.driver.advance_time(0);
        harness.clear_seeded();
        harness.type_text("soon");
        click_away(&mut *harness);

        harness.assert_commands(&[]);
        assert!(
            !harness.handle.window().get_task_model().due_open,
            "junk cannot linger — the editor collapsed"
        );
        harness.driver.click_by_label("Edit due date");
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_task_model().due_text.as_str(),
            "2030-01-31",
            "the prior value re-seeded"
        );
        // The two-press ladder out: step-back to the grid, then
        // the clean close — leg (b) starts from a disarmed editor.
        harness.stroke(parse("Escape").expect("Escape"));
        harness.driver.advance_time(0);
        harness.stroke(parse("Escape").expect("Escape"));
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_task_model().due_open,
            "the ladder closed the editor"
        );

        // (b) Parseable: the click-away commits the same command
        // Return would.
        harness.driver.click_by_label("Edit due date");
        harness.driver.advance_time(0);
        harness.clear_seeded();
        harness.type_text("2030-02-14");
        click_away(&mut *harness);

        harness.assert_commands(&[StateCommand::UpdateTask {
            id: fixture.task1,
            changes: taskboard_domain::TaskChanges {
                duedate: Some(Some(window_end_utc(2030, 2, 14))),
                ..taskboard_domain::TaskChanges::default()
            },
        }]);
        assert!(
            !harness.handle.window().get_task_model().due_open,
            "the editor collapsed on the commit"
        );

        // (c) Empty: the click-away never means clear — no
        // command, the due survives.
        harness.driver.click_by_label("Edit due date");
        harness.driver.advance_time(0);
        harness.driver.click_by_label("Clear");
        harness.driver.advance_time(0);
        click_away(&mut *harness);

        harness.assert_commands(&[]);
        assert!(
            !harness.handle.window().get_task_model().due_open,
            "the editor collapsed on the empty discard"
        );
        // The absence of a command IS the survival: empty on
        // focus-loss never means clear (a structural fact, not a
        // state-timing read).

        // (d) The start-date field rides the same rule: junk
        // discards (its seeded buffer is empty — typing is the
        // whole entry).
        harness.driver.click_by_label("Edit start date");
        harness.driver.advance_time(0);
        harness.type_text("soon");
        click_away(&mut *harness);

        harness.assert_commands(&[]);
        assert!(
            !harness.handle.window().get_task_model().scheduled_open,
            "the scheduled editor collapsed"
        );
        harness.driver.click_by_label("Edit start date");
        harness.driver.advance_time(0);
        harness.type_text("2030-03-01");
        click_away(&mut *harness);

        harness.assert_commands(&[StateCommand::UpdateTask {
            id: fixture.task1,
            changes: taskboard_domain::TaskChanges {
                scheduled: Some(Some(window_start_utc(2030, 3, 1))),
                ..taskboard_domain::TaskChanges::default()
            },
        }]);
    });
}

/// R4 D27 (F27) — the date field's tri-state validity flips with the
/// authoritative parse: junk reads invalid, a parseable entry valid,
/// the untouched field neutral. The model property is the oracle —
/// never the label text.
#[test]
fn the_date_field_validity_flips_with_the_parse() {
    let (fixture, mut state) = fixture::journey_state();
    state
        .tasks
        .get_mut(&fixture.task1)
        .expect("fixture task")
        .duedate = Some(local_midnight(2030, 1, 31));
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        harness.driver.click_by_label("Edit due date");
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_task_model().date_validity,
            taskboard_ui_slint::FieldValidity::Valid,
            "the seeded buffer parses"
        );
        harness.clear_seeded();
        harness.type_text("soon");
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_task_model().date_validity,
            taskboard_ui_slint::FieldValidity::Invalid
        );
        harness.clear_seeded();
        harness.type_text("2030-02-14");
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_task_model().date_validity,
            taskboard_ui_slint::FieldValidity::Valid
        );
    });
}

/// R4 D27 (F27) — the custom-offset and timers-`when` fields ride
/// their authoritative grammars' validity: junk reads invalid, a
/// parseable entry valid, untouched neutral — model reads, never
/// label text.
#[test]
fn the_offset_and_timer_fields_flip_validity_with_their_grammars() {
    let (_fixture, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);

        // The custom-offset field on the task detail.
        harness
            .handle
            .window()
            .invoke_rule_offset_edited("soon".into());
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_task_model().offset_validity,
            taskboard_ui_slint::FieldValidity::Invalid
        );
        harness
            .handle
            .window()
            .invoke_rule_offset_edited("45m".into());
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_task_model().offset_validity,
            taskboard_ui_slint::FieldValidity::Valid
        );
        harness.handle.window().invoke_rule_offset_edited("".into());
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_task_model().offset_validity,
            taskboard_ui_slint::FieldValidity::Neutral
        );

        // The timers form's `when` field on the today view.
        harness.press(ActionId::ViewToday);
        harness.driver.advance_time(0);
        harness
            .handle
            .window()
            .invoke_timers_when_edited("soon".into());
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_timer_when_validity(),
            taskboard_ui_slint::FieldValidity::Invalid
        );
        harness
            .handle
            .window()
            .invoke_timers_when_edited("in 10m".into());
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_timer_when_validity(),
            taskboard_ui_slint::FieldValidity::Valid
        );
        harness.handle.window().invoke_timers_when_edited("".into());
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_timer_when_validity(),
            taskboard_ui_slint::FieldValidity::Neutral
        );
    });
}

/// Chunk-9 mount regression — the section's `when` field rides the
/// pushed validity *through the mount*: typing into the rendered
/// field (not the window callback) flips the `TodayView` root flavour.
/// The adapter seam is pinned by the journey above; this one pins the
/// wiring — the mount's forward was never wired and the seam journey
/// could not see it.
#[test]
fn typing_into_the_timers_section_drives_the_when_validity() {
    let (_fixture, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::ViewToday);
        harness.driver.advance_time(0);
        let click_field = |harness: &mut Harness, label: &str| {
            let element = harness
                .driver
                .find_by_label(label)
                .unwrap_or_else(|| panic!("the field {label:?} is present"));
            let (x, y) = support::driver::centre(&element);
            harness.driver.click_at(x, y);
        };
        click_field(&mut *harness, "Timer timing (in 10m or at 09:30)");
        harness.type_text("soon");
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_timer_when_validity(),
            taskboard_ui_slint::FieldValidity::Invalid,
            "typed junk flips the flavour through the mount"
        );
        // No Clear affordance on this field (it is opt-in): the
        // retype leg deletes through the same stroke path.
        let backspace = parse("Backspace").expect("Backspace");
        for _ in 0.."soon".chars().count() {
            harness.stroke(backspace);
        }
        harness.type_text("in 10m");
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_timer_when_validity(),
            taskboard_ui_slint::FieldValidity::Valid,
            "parseable text re-flips through the mount"
        );
    });
}

/// R4 D24 (chunk-6 acceptance e) — the foreign-flow guard: a focus
/// steal into the description field while the due editor is armed
/// settles the due per the rule and leaves the description's own
/// engage flow intact.
#[test]
fn a_foreign_field_steal_settles_the_due_per_the_rule() {
    let (fixture, mut state) = fixture::journey_state();
    state
        .tasks
        .get_mut(&fixture.task1)
        .expect("fixture task")
        .duedate = Some(local_midnight(2030, 1, 31));
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);

        // Junk in the due field: the steal discards — no command,
        // the due editor collapses, the description's engage flow
        // is untouched.
        harness.driver.click_by_label("Edit due date");
        harness.driver.advance_time(0);
        harness.clear_seeded();
        harness.type_text("soon");
        harness.driver.click_by_label("Edit description");
        harness.driver.advance_time(0);
        harness.assert_commands(&[]);
        assert!(
            !harness.handle.window().get_task_model().due_open,
            "the due editor collapsed on the steal"
        );
        assert!(
            harness
                .handle
                .window()
                .get_task_model()
                .description_edit_open,
            "the description's own engage flow is intact"
        );
        harness.stroke(parse("Escape").expect("Escape"));
        harness.driver.advance_time(0);
        assert!(
            !harness
                .handle
                .window()
                .get_task_model()
                .description_edit_open,
            "the description closed again"
        );

        // A parseable buffer: the steal commits the due.
        harness.driver.click_by_label("Edit due date");
        harness.driver.advance_time(0);
        harness.clear_seeded();
        harness.type_text("2030-03-01");
        harness.driver.click_by_label("Edit description");
        harness.driver.advance_time(0);
        // Consciously updated with US-1/D-3 (task-detail-editor UX
        // plan, 2026-11-17) and superseded by #893 (2026-11-18):
        // the settle funnel's commit mint is the N-4 stamping law —
        // a bare date stamps the named date's last covered instant
        // over the injected day facts (the harness's boot facts:
        // 00:00 start, UTC offset), never the old local midnight
        // and never the raw window end (excluded by its own
        // `[now, end)` membership).
        harness.assert_commands(&[StateCommand::UpdateTask {
            id: fixture.task1,
            changes: taskboard_domain::TaskChanges {
                duedate: Some(Some(taskboard_domain::days::last_covered_instant(
                    taskboard_domain::days::day_window_end(
                        chrono::NaiveDate::from_ymd_opt(2030, 3, 1).expect("fixture date"),
                        chrono::NaiveTime::MIN,
                        chrono::FixedOffset::east_opt(0).expect("zero"),
                    ),
                ))),
                ..taskboard_domain::TaskChanges::default()
            },
        }]);
        assert!(
            harness
                .handle
                .window()
                .get_task_model()
                .description_edit_open,
            "the description's engage flow still armed"
        );
    });
}

/// R4 D26 (F22, review focus d) — the combobox is the picker's only
/// time path: the typed filter seeds the picker live (and junk shows
/// invalid without touching it), a quick-pick renders the canonical
/// value AND re-renders the due buffer, and combobox-Enter commits
/// the editor through the one funnel.
#[test]
fn the_combobox_is_the_only_time_path() {
    let (fixture, mut state) = fixture::journey_state();
    state
        .tasks
        .get_mut(&fixture.task1)
        .expect("fixture task")
        .duedate = Some(local_midnight(2030, 1, 31));
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        harness.driver.click_by_label("Edit due date");
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_task_model().date_picker_open);
        assert_eq!(
            harness
                .handle
                .window()
                .get_task_model()
                .date_time_field_text,
            "--:--",
            "the unset echo is the value mirror"
        );
        assert_eq!(
            harness.handle.window().get_task_model().date_time_validity,
            taskboard_ui_slint::FieldValidity::Neutral
        );

        // Typed filter: a lenient-parse hit seeds the picker live
        // and reads valid.
        harness
            .handle
            .window()
            .invoke_task_date_time_edited("9".into());
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_task_model().date_time_validity,
            taskboard_ui_slint::FieldValidity::Valid
        );
        assert_eq!(
            harness.handle.window().get_task_model().date_time_text,
            "09:00",
            "the typed hour seeded the picker"
        );

        // Junk: the validity flips invalid and the picker's time
        // is untouched.
        harness
            .handle
            .window()
            .invoke_task_date_time_edited("9x".into());
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_task_model().date_time_validity,
            taskboard_ui_slint::FieldValidity::Invalid
        );
        assert_eq!(
            harness.handle.window().get_task_model().date_time_text,
            "09:00",
            "junk never rewrote the seeded time"
        );

        // A quick-pick: canonical value in the mirror, and the
        // due buffer re-renders from the selection (Picker-source
        // sync).
        harness
            .handle
            .window()
            .invoke_task_date_time_picked(9 * 60 + 30);
        harness.driver.advance_time(0);
        assert_eq!(
            harness
                .handle
                .window()
                .get_task_model()
                .date_time_field_text,
            "09:30",
            "the pick wrote the canonical rendering"
        );
        assert_eq!(
            harness.handle.window().get_task_model().due_text,
            "2030-01-31 09:30",
            "the buffer mirrors the picker's selection"
        );

        // Combobox-Enter commits the editor through the funnel.
        harness
            .handle
            .window()
            .invoke_task_date_time_accepted("09:45".into());
        harness.assert_commands(&[StateCommand::UpdateTask {
            id: fixture.task1,
            changes: taskboard_domain::TaskChanges {
                duedate: Some(Some(local_wall(2030, 1, 31, 9, 45))),
                ..taskboard_domain::TaskChanges::default()
            },
        }]);
        assert!(
            !harness.handle.window().get_task_model().due_open,
            "the editor collapsed on the combobox commit"
        );
    });
}

/// Round-5 F8/F10 (the mouse-only quick-time session): with the picker
/// opened through the field's own affordances (no keyboard), the
/// quick-times chevron opens the quick list without settling the
/// armed editor — the picker stays open — and a set time still seeds
/// the FULL 96-slot list at open (the typed-digit narrowing is armed
/// by keystrokes, not by the value mirror).
#[test]
fn the_quick_time_button_opens_the_menu_without_closing_the_picker() {
    let (fixture, mut state) = fixture::journey_state();
    // The timed value is what makes both halves red: the settle ends
    // the whole flow on the chevron's focus steal (F8), and the value
    // mirror filters the list to the one matching slot (F10).
    state
        .tasks
        .get_mut(&fixture.task1)
        .expect("fixture task")
        .duedate = Some(local_wall(2030, 1, 31, 14, 30));
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        harness.driver.click_by_label("Edit due date");
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_task_model().date_picker_open);

        // Mouse only: the chevron click must not settle the armed
        // editor — the picker stays open under the quick list.
        harness.driver.click_by_label("Quick times");
        harness.driver.advance_time(0);
        // The second loop turn delivers the deferred anchor-geometry
        // mirror (the mount pass ran in the first — the nonce
        // bump's recorded delivery shape).
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_task_model().date_picker_open,
            "the quick-time click leaves the picker open"
        );
        {
            let facts = harness
                .handle
                .window()
                .global::<taskboard_ui_slint::TimeFieldFacts>();
            assert!(facts.get_open(), "the quick list flyout is open");
            // Below the anchor: the realized panel sits under the
            // field row (the clamp/flip grammar's default leg).
            assert!(
                facts.get_panel_y() >= facts.get_anchor_y() + facts.get_anchor_height(),
                "the flyout mounts below its anchor (panel-y={:?} anchor-y={:?} anchor-h={:?} anchor-x={:?})",
                facts.get_panel_y(),
                facts.get_anchor_y(),
                facts.get_anchor_height(),
                facts.get_anchor_x()
            );
        }
        // The full 96-slot list at open — a set time must not seed
        // the one-row mirror-filtered list.
        let slots = harness.handle.window().get_task_model().date_time_slots;
        assert_eq!(
            slots.row_count(),
            96,
            "the quick list opens unfiltered over the quarter-hour grid"
        );
    });
}

/// Round-5 F10's other half: typed-digit narrowing keeps working per
/// keystroke after an open that seeded the full list — the first
/// keystroke re-arms the digit filter over the value mirror.
#[test]
fn the_quick_list_narrows_per_keystroke_after_an_open_with_a_set_time() {
    let (fixture, mut state) = fixture::journey_state();
    state
        .tasks
        .get_mut(&fixture.task1)
        .expect("fixture task")
        .duedate = Some(local_wall(2030, 1, 31, 14, 30));
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        harness.driver.click_by_label("Edit due date");
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_task_model().date_picker_open);
        harness.driver.click_by_label("Quick times");
        harness.driver.advance_time(0);
        let slots = harness.handle.window().get_task_model().date_time_slots;
        assert_eq!(slots.row_count(), 96, "the open seeds the full list");

        // The first keystroke narrows again: the mirror's digits
        // ("1430" + the typed text) filter the grid per keystroke.
        harness
            .handle
            .window()
            .invoke_task_date_time_edited("143".into());
        harness.driver.advance_time(0);
        let slots = harness.handle.window().get_task_model().date_time_slots;
        let narrowed = slots.row_count();
        assert!(
            narrowed > 0 && narrowed < 96,
            "typed digits narrow the list (got {narrowed})"
        );
    });
}

/// R4 D25 — the calendar picker's two-phase ladder and live sync
/// (reworks the r2 boundary journey's Enter leg): grid-Enter hands
/// focus to the field and dispatches nothing, the typed path and
/// day-click keep their commands, the Escape ladder steps field →
/// grid → close without a command until the close, and the buffer
/// mirrors cursor moves while the grid holds focus.
#[allow(clippy::too_many_lines)] // the walk is the contract's length
#[test]
fn the_due_picker_journeys_reach_the_boundary() {
    let (fixture, mut state) = fixture::journey_state();
    let due = local_midnight(2030, 1, 31);
    state
        .tasks
        .get_mut(&fixture.task1)
        .expect("fixture task")
        .duedate = Some(due);
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        harness.driver.click_by_label("Edit due date");
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_task_model().date_picker_open,
            "the picker is default-open on edit entry (round-3 D10)"
        );

        // January 2030: one leading blank (Tuesday start), 31
        // days, padded to the six-row reserve — 42 cells in 6
        // rows (r4 D22); the cursor sits on the due (flattened
        // index 1 + 30).
        let cursor_index = |harness: &Harness| -> Option<usize> {
            let grid = harness.handle.window().get_task_model().date_grid;
            let mut flat = 0usize;
            for r in 0..grid.row_count() {
                let row = grid.row_data(r).expect("row");
                for c in 0..row.row_count() {
                    if row.row_data(c).expect("cell").cursor {
                        return Some(flat);
                    }
                    flat += 1;
                }
            }
            None
        };
        let grid_shape = |harness: &Harness| -> (usize, usize) {
            let grid = harness.handle.window().get_task_model().date_grid;
            let rows = grid.row_count();
            let cells: usize = (0..rows)
                .map(|r| grid.row_data(r).expect("row").row_count())
                .sum();
            (rows, cells)
        };
        assert_eq!(grid_shape(&*harness), (6, 42));
        assert_eq!(cursor_index(&*harness), Some(31));

        // Down-in-field hands focus to the grid (the one-shot
        // focus-on-mount; round-3 D10): the arrows drive from
        // here. Right follows the month (round-3 D12/F28): the
        // caption flips to February and the cursor stays on-grid
        // — Feb 1 2030 is a Friday (4 leading blanks, flattened
        // 4), 28 days padded to the six-row reserve (42 cells).
        // Left returns
        // to the due's January grid.
        harness.stroke(parse("Down").expect("Down"));
        harness.driver.advance_time(0);
        // The month steps ride the grid's own click ≡ key codes
        // (#1829, the operator's 2026-12-07 ruling: Tab from the grid
        // is the editor unit's exit, so the header's month buttons are
        // no longer a keyboard stop — the retired round-3 D12/F28
        // keyboard-activation pin dies with the ruled two-stop walk).
        // The month steps back: December 2029 starts on a Saturday
        // (5 leading blanks, 31 days padded to 42 cells in 6 rows),
        // the cursor on the 31st (flattened 35).
        harness.handle.window().invoke_task_date_picker_key(4);
        harness.driver.advance_time(0);
        assert_eq!(
            grid_shape(&*harness),
            (6, 42),
            "every month renders the same six-row reserve (r4 D22)"
        );
        assert_eq!(cursor_index(&*harness), Some(35));
        // Back to January for the legs below.
        harness.handle.window().invoke_task_date_picker_key(5);
        harness.driver.advance_time(0);
        harness.stroke(parse("Right").expect("Right"));
        harness.driver.advance_time(0);
        assert_eq!(grid_shape(&*harness), (6, 42));
        assert_eq!(
            cursor_index(&*harness),
            Some(4),
            "Feb 1 stays on-grid — the displayed month follows the cursor"
        );
        harness.stroke(parse("Left").expect("Left"));
        harness.driver.advance_time(0);
        assert_eq!(grid_shape(&*harness), (6, 42));
        assert_eq!(cursor_index(&*harness), Some(31));

        // PageDown: February 2030, the cursor clamped to the 28th
        // (leading 4 + 27 = flattened 31 again, 35 cells).
        harness.stroke(parse("PageDown").expect("PageDown"));
        harness.driver.advance_time(0);
        assert_eq!(grid_shape(&*harness), (6, 42));
        assert_eq!(cursor_index(&*harness), Some(31));

        // Grid-Enter is the phase hand-over, never a commit
        // (r4 D25, review focus b): the field takes focus (the
        // one-shot flag), nothing dispatches, and the buffer
        // mirrors the cursor's date (the Picker-source live sync).
        harness.stroke(parse("Return").expect("Return"));
        harness.driver.advance_time(0);
        harness.assert_commands(&[]);
        assert!(
            harness.handle.window().get_task_model().date_field_focus,
            "the hand-over flagged the field"
        );
        assert_eq!(
            harness.handle.window().get_task_model().due_text.as_str(),
            "2030-02-28",
            "the buffer mirrors the cursor"
        );
        // The field's Return now commits the same command the
        // typed path produces for the same date.
        harness.stroke(parse("Return").expect("Return"));
        let picked = vec![StateCommand::UpdateTask {
            id: fixture.task1,
            changes: taskboard_domain::TaskChanges {
                duedate: Some(Some(window_end_utc(2030, 2, 28))),
                ..taskboard_domain::TaskChanges::default()
            },
        }];
        harness.assert_commands(picked.as_slice());

        // The typed path for the same date: the identical command.
        harness.driver.click_by_label("Edit due date");
        harness.driver.advance_time(0);
        harness.clear_seeded();
        harness.type_text("2030-02-28");
        harness.stroke(parse("Return").expect("Return"));
        harness.assert_commands(picked.as_slice());

        // A day-cell click ≡ cursor+Enter: the 15th commits.
        harness.driver.click_by_label("Edit due date");
        harness.driver.advance_time(0);
        harness.handle.window().invoke_task_date_day_clicked(1 + 14);
        harness.assert_commands(&[StateCommand::UpdateTask {
            id: fixture.task1,
            changes: taskboard_domain::TaskChanges {
                duedate: Some(Some(window_end_utc(2030, 1, 15))),
                ..taskboard_domain::TaskChanges::default()
            },
        }]);

        // The Escape ladder (r4 D25): the field phase's Escape is
        // the phase step back — the grid takes focus, the buffer
        // survives, nothing dispatches; the second Escape (the
        // picker phase) is the clean close, no command, the editor
        // collapses (the default-open picker dies with it). A
        // reopen starts default-open again, and the cycle leaves
        // the view closable by its own back binding (R-c).
        harness.driver.click_by_label("Edit due date");
        harness.driver.advance_time(0);
        harness.stroke(parse("Escape").expect("Escape"));
        harness.driver.advance_time(0);
        harness.assert_commands(&[]);
        assert!(
            keyboard(&*harness).get_date_picker_grid(),
            "the first Escape stepped back to the grid"
        );
        assert!(
            harness.handle.window().get_task_model().due_open,
            "the field phase's Escape keeps the editor armed"
        );
        assert_eq!(
            harness.handle.window().get_task_model().due_text.as_str(),
            "2030-01-31",
            "the seeded buffer survived the step back"
        );
        harness.stroke(parse("Escape").expect("Escape"));
        harness.assert_commands(&[]);
        assert!(!keyboard(&*harness).get_vi_insert(), "back to normal");
        assert!(
            !harness.handle.window().get_task_model().due_open,
            "the editor collapsed"
        );
        harness.driver.click_by_label("Edit due date");
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_task_model().date_picker_open,
            "a reopen starts default-open — the picker is part of \
                 the editor's armed affordance"
        );
        harness.stroke(parse("Escape").expect("Escape"));
        harness.driver.advance_time(0);
        harness.stroke(parse("Escape").expect("Escape"));
        harness.driver.advance_time(0);
        harness.press(ActionId::NavFocusBoard);
        assert_eq!(
            harness.handle.window().get_current_view(),
            View::Board,
            "the view's back binding still works after the cycle"
        );
    });
}

/// #1816 — the due-edit click's own push lands the picker's anchor
/// facts on the real `AppWindow`: the click handler's realized rect
/// (the keep-alive geometry the editor host binds) arrives in the
/// global, readable over the generated module like every sibling
/// family's. The om probe replays this push by hand on a
/// reconstructed fixture; this is the only pin of the window's own
/// writer. Placement (below/never-covers) stays the probe's pin.
#[test]
fn the_due_edit_click_lands_the_picker_anchor_facts() {
    let (fixture, mut state) = fixture::journey_state();
    let due = local_midnight(2030, 1, 31);
    state
        .tasks
        .get_mut(&fixture.task1)
        .expect("fixture task")
        .duedate = Some(due);
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        harness.driver.click_by_label("Edit due date");
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_task_model().date_picker_open,
            "the picker is open after the edit click"
        );
        let facts = harness
            .handle
            .window()
            .global::<taskboard_ui_slint::DatePickerFacts>();
        assert!(
            facts.get_anchor_width() > 0.0,
            "the click landed a realized anchor width (got {:?})",
            facts.get_anchor_width()
        );
        assert!(
            facts.get_anchor_height() > 0.0,
            "the click landed a realized anchor height (got {:?})",
            facts.get_anchor_height()
        );
    });
}

/// #1807 (the anchor leg) — the picker anchor's sole reader is the
/// editor-unit overlay in the app window (`app-window.slint`'s
/// `editor-unit`, gated on `due-open || scheduled-open`), so the
/// overlay's mount gate staying closed on the habit variant keeps a
/// stale `DatePickerFacts` anchor unreachable: no habit-side opener
/// can silently read the stale values. The stale-survival assertion
/// below is the hazard's non-vacuity premise, not a behavior
/// contract: nothing resets the global when the editor closes (the
/// habit variant's metadata row — the only writer — is unmounted),
/// so the reader-empty claim excludes a real stale read; a future
/// fix that re-zeros the anchor on editor close removes the hazard
/// and rewrites this premise alongside it. A future habit-side
/// opener that arms the gate flips both the gate-closed and the
/// reader-empty assertions RED. The mid-flight rect re-zero half of
/// the issue is a measured production defect routed to its own fix
/// chunk; this leg pins the reader's unreachability only.
#[test]
fn the_habit_variant_mount_never_reads_the_stale_picker_anchor() {
    let (fixture, mut state) = fixture::journey_state();
    let board = *state.boards.keys().next().expect("fixture board");
    state_habit(&mut state, board);
    state
        .tasks
        .get_mut(&fixture.task1)
        .expect("fixture task")
        .duedate = Some(local_midnight(2030, 1, 31));
    support::harness::run_journey(state, move |harness| {
        // Arm the task editor: the click pushes the realized anchor
        // (the #1816 writer) and the sole reader mounts with it.
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        harness.driver.click_by_label("Edit due date");
        harness.driver.advance_time(0);
        {
            let facts = harness
                .handle
                .window()
                .global::<taskboard_ui_slint::DatePickerFacts>();
            assert!(
                facts.get_anchor_width() > 0.0 && facts.get_anchor_height() > 0.0,
                "the click pushed a realized anchor \
                 (width = {:?}, height = {:?})",
                facts.get_anchor_width(),
                facts.get_anchor_height()
            );
        }
        assert!(
            !find_all_by_id_on(harness.handle.window(), "AppWindow::editor-overlay").is_empty(),
            "the sole reader is mounted while the editor is armed"
        );

        // The r4 D25 clean-close ladder: two Escapes collapse the
        // editor; the mount gate closes with it.
        harness.stroke(parse("Escape").expect("Escape"));
        harness.driver.advance_time(0);
        harness.stroke(parse("Escape").expect("Escape"));
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_task_model().due_open,
            "the Escape ladder closed the editor"
        );

        // Swap to the habit variant (the adapter's own seam). The
        // survival read below is the stale-read hazard's premise, not
        // a behavior contract: nothing resets the global, so the
        // reader-empty pin at the end excludes a real stale read (a
        // fix that re-zeros the anchor on editor close rewrites this
        // premise alongside it).
        harness.press(ActionId::NavFocusBoard);
        harness.driver.advance_time(0);
        harness.handle.window().invoke_habits_edit_asked(0);
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_current_view(),
            View::TaskDetail,
            "the habit editor mounts the detail surface"
        );
        assert!(harness.handle.window().get_task_model().is_habit);
        assert!(
            !harness.handle.window().get_task_model().due_open
                && !harness.handle.window().get_task_model().scheduled_open,
            "the overlay's mount gate is closed on the habit subject"
        );
        {
            let facts = harness
                .handle
                .window()
                .global::<taskboard_ui_slint::DatePickerFacts>();
            assert!(
                facts.get_anchor_width() > 0.0 && facts.get_anchor_height() > 0.0,
                "the stale anchor survives the flip \
                 (width = {:?}, height = {:?})",
                facts.get_anchor_width(),
                facts.get_anchor_height()
            );
        }
        assert!(
            find_all_by_id_on(harness.handle.window(), "AppWindow::editor-overlay").is_empty(),
            "the sole reader never mounts while the habit variant is mounted"
        );
    });
}

/// Round-3 D10 (acceptance d, review focus c) — the overlay: the
/// picker mounts as the editor host's nested child panel and pushes
/// nothing (the metadata row's y is unchanged while it is open), and
/// an outside click drops the picker only (the ruled C-4(a) child-first
/// ladder, M3b B2a — #1254) — the editor stays armed with its seeded
/// buffer, nothing dispatches, and Escape still ends the whole editor.
/// (Until M3b B2a the r4 D24 settle rode this same click: the picker
/// and the editor collapsed together.)
#[test]
fn the_picker_overlay_dismisses_without_disturbing_the_editor() {
    let (fixture, mut state) = fixture::journey_state();
    state
        .tasks
        .get_mut(&fixture.task1)
        .expect("fixture task")
        .duedate = Some(local_midnight(2030, 1, 31));
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        harness.driver.click_by_label("Edit due date");
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_task_model().date_picker_open);
        let caption = |harness: &Harness| {
            harness
                .driver
                .find_by_label("Due date")
                .expect("the metadata caption is mounted")
                .absolute_position()
                .y
        };
        let y_open = caption(&*harness);

        // Outside click (the C-4(a) child-first ladder): with the
        // child open the parent's underlay closes ONLY the child —
        // the editor stays armed with its seeded buffer and nothing
        // dispatches.
        harness.driver.click_at(600.0, 450.0);
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_task_model().date_picker_open,
            "the outside click dismissed the picker"
        );
        assert_eq!(
            caption(&*harness),
            y_open,
            "the metadata row's y is unchanged — the picker pushes nothing"
        );
        assert!(
            harness.handle.window().get_task_model().due_open,
            "the outside click closes only the child: the editor stays armed"
        );
        harness.assert_commands(&[]);
    });
}

/// Round-3 D15/#228 (acceptance i) — the description edits in place:
/// the read-only body's click arms the multiline field (the seeded
/// buffer mirrors the current text), Return commits
/// `description: Some(_)` (the multiline Enter probe: no newline
/// inserts), Escape discards without dispatching.
#[test]
fn the_description_edits_in_place() {
    let (fixture, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        harness.driver.click_by_label("Edit description");
        harness.driver.advance_time(0);
        assert!(
            keyboard(&*harness).get_vi_insert(),
            "the editor opened in insert mode"
        );

        // Typed text + Shift+Return commits `Some(_)` through
        // the funnel; the plain Return in the middle inserted a
        // newline (the D-MLE-6 grammar) and dispatched nothing.
        // The fixture's description is empty, so the seeded
        // buffer starts empty: typing is the whole entry.
        harness.type_text("steep, then");
        harness.stroke(parse("Return").expect("Return"));
        harness.assert_commands(&[]);
        assert!(
            harness
                .handle
                .window()
                .get_task_model()
                .description_edit_open,
            "plain Return never closed the editor"
        );
        harness.type_text("serve");
        harness.stroke(parse("Shift+Return").expect("Shift+Return"));
        let drained = harness.engine.drain();
        match drained.as_slice() {
            [StateCommand::UpdateTask { id, changes, .. }] => {
                assert_eq!(id, &fixture.task1);
                let description = changes
                    .description
                    .as_deref()
                    .expect("the description arm is Some(_)");
                assert_eq!(description, "steep, then\nserve", "the newline persisted");
            }
            other => panic!("the description commit reached the boundary, got {other:?}"),
        }

        // Escape discards without dispatching.
        harness.driver.click_by_label("Edit description");
        harness.driver.advance_time(0);
        harness.type_text("half-typed");
        harness.stroke(parse("Escape").expect("Escape"));
        harness.assert_commands(&[]);
        assert!(
            !keyboard(&*harness).get_vi_insert(),
            "back to normal after the discard"
        );
    });
}

/// Round-5 chunk 2 (F7, D-MLE-6): a multi-line buffer commits
/// verbatim through the existing funnel — the newlines survive the
/// round trip with zero Rust-side change (verified, not touched).
#[test]
fn the_multiline_buffer_commits_verbatim() {
    let (fixture, mut state) = fixture::journey_state();
    let task = state.tasks.get_mut(&fixture.task1).expect("fixture task");
    task.description = "first\nsecond".into();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        harness.driver.click_by_label("Edit description");
        harness.driver.advance_time(0);
        // No typing: the seeded buffer commits as-is.
        harness.stroke(parse("Shift+Return").expect("Shift+Return"));
        match harness.engine.drain().as_slice() {
            [StateCommand::UpdateTask { id, changes, .. }] => {
                assert_eq!(id, &fixture.task1);
                assert_eq!(
                    changes.description.as_deref(),
                    Some("first\nsecond"),
                    "the newlines survived the round trip"
                );
            }
            other => panic!("the verbatim commit reached the boundary, got {other:?}"),
        }
    });
}

/// Round-5 chunk 2 (adoption wiring, F12): the display mount is the
/// editor (a labelled text-input cell, not a bare text row) — the
/// viewport's scroll mechanics themselves are pinned at the widget
/// layer (the probe's P-arms); the journey asserts only the wiring,
/// the lowest layer that can see the adoption.
#[test]
fn the_description_display_mounts_the_editor() {
    let (_fixture, state) = fixture::journey_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavFocusDown);
        harness.press(ActionId::NavNextView);
        harness.press(ActionId::NavNextView);
        let display = harness
            .driver
            .find_by_label("Description")
            .expect("the description cell is mounted");
        assert!(
            !display.is_accessible_button(),
            "the display mount is a text-input cell"
        );
    });
}

/// Chunk 10 D12 — the today leg: the desktop mount stays on Today; the
/// section walk follows `today_tasks` in display order with the
/// emphasis tracking; the walk retargets the board selection
/// (selection-follows-focus); `task.complete` dispatches the exact
/// `SetTaskDone`; the re-commit verb writes a fresh
/// `duedate = Some(Some(_))` confirmation-free; `nav.focus-board`
/// escapes. Rollover is NOT here — it is the models suite's
/// stepped-`now` push proof.
#[test]
fn the_today_view_walks_completes_and_recommits() {
    let (_fixture, state, [board_one_task, _board_two_task]) = fixture::today_overdue_state();
    support::driver::run(
        support::driver::DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = Harness::mount_no_escape(SlintDriver::default(), state);
            // The desktop default: Today, no escape.
            assert_eq!(current_view(&harness), View::Today);
            assert_eq!(
                harness.handle.window().get_toolbar_title(),
                "Today",
                "the today view captions itself"
            );

            // The walk takes `today_tasks` display order: board one's
            // overdue row, then board two's (order, id) — with the
            // emphasis following.
            harness.press(taskboard_ui_slint::actions::ActionId::NavFocusDown);
            let today = harness.handle.window().get_today_model();
            let overdue = today.sections.row_data(0).expect("overdue section");
            assert_eq!(overdue.count, 2, "both overdue rows render");
            assert!(
                overdue.rows.row_data(0).expect("row").card.emphasis,
                "the walk enters at the first row"
            );
            assert_eq!(
                harness.handle.window().get_board_bar_model().selected,
                0,
                "selection-follows-focus stays on board one"
            );

            harness.press(taskboard_ui_slint::actions::ActionId::NavFocusDown);
            assert!(
                overdue.rows.row_data(1).expect("row").card.emphasis,
                "the emphasis follows the walk"
            );
            assert_eq!(
                harness.handle.window().get_board_bar_model().selected,
                1,
                "the walk retargets the board to board two"
            );

            // Back to the first row; complete it (the exact command).
            harness.press(taskboard_ui_slint::actions::ActionId::NavFocusUp);
            harness.press(taskboard_ui_slint::actions::ActionId::TaskComplete);
            harness.assert_commands(&[StateCommand::SetTaskDone {
                id: board_one_task,
                done: true,
            }]);
            // The fake engine applies the drained command on settle
            // (the ten-step's apply discipline).
            harness.engine.settle(&harness.handle);
            let today = harness.handle.window().get_today_model();
            // The Done section is display slot 4 (the #1697 five-section
            // arity: Upcoming occupies slot 3).
            let done_section = today.sections.row_data(4).expect("done section");
            assert_eq!(done_section.count, 1, "done-placement");

            // The re-commit verb (UX R-4 D-8, #796: the round-10
            // "no default stroke" posture is overturned — the verb
            // binds per preset now; this journey drives the action
            // path): a fresh double-option due write, free of
            // confirmations.
            let before = harness.engine.drain().len();
            harness
                .handle
                .dispatch_action(taskboard_ui_slint::actions::ActionId::TaskDueToday);
            let drained = harness.engine.drain();
            assert_eq!(drained.len(), before + 1);
            assert!(
                matches!(
                    &drained[before],
                    StateCommand::UpdateTask {
                        id,
                        changes: taskboard_domain::TaskChanges {
                            duedate: Some(Some(_)),
                            ..
                        },
                    } if *id == board_one_task
                ),
                "the re-commit stamps the day window's end"
            );

            // The escape: back to the kanban board.
            harness.press(taskboard_ui_slint::actions::ActionId::NavFocusBoard);
            assert_eq!(current_view(&harness), View::Board);
        },
    );
}

/// Chunk 10 D12 — the triage leg: `view.inbox` jumps to the Inbox's
/// canonical-first stack; the move ring cycles ACROSS the board edge
/// (the deliberate behavior change) with the hint naming the target;
/// confirming moves; the chip then reads zero (triage-done).
#[test]
fn the_inbox_triage_moves_across_the_board_edge() {
    let (fixture, state, caught) = fixture::triage_state();
    support::harness::run_journey(state, move |harness| {
        // The chip counts the inbox from any view (desktop-only).
        assert_eq!(
            harness.handle.window().get_toolbar_inbox_count(),
            1,
            "one open inbox row"
        );

        // view.inbox jumps (read-side; StackDetail on the
        // canonical-first stack). No default stroke (D11) — the
        // chip click and the menu route the same action.
        harness
            .handle
            .dispatch_action(taskboard_ui_slint::actions::ActionId::ViewInbox);
        assert_eq!(current_view(&*harness), View::StackDetail);

        harness.press(taskboard_ui_slint::actions::ActionId::NavFocusDown);
        // The move ring: cycle once — across the board edge onto
        // board two's stack "c" (the deliberate behavior change).
        // task.move has no StackDetail stroke (the preset table's
        // shape) — the menu path's action routes it. The Inbox
        // stack sits last in the flat ring, so one step BACKWARD
        // crosses the board edge onto board two.
        harness
            .handle
            .dispatch_action(taskboard_ui_slint::actions::ActionId::TaskMove);
        // UX-R8 D-1: the walk is slot-shaped — the armed slot is
        // the task's own gap+1 in the Inbox stack, so two backward
        // strokes walk past the stack's gap 0 onto board two
        // (the cross-board edge, the deliberate behavior change).
        harness.press(taskboard_ui_slint::actions::ActionId::NavFocusUp);
        harness.press(taskboard_ui_slint::actions::ActionId::NavFocusUp);
        let hint = harness.handle.window().get_flow_hint_model().text;
        assert!(
            hint.contains('\u{203a}') && hint.contains("board two"),
            "the hint names the cross-board target: {hint}"
        );
        // The confirm is the Activate intent; StackDetail has no
        // Return binding in the preset table, so the action routes
        // it (the move flow's Activate arm is the confirm).
        harness
            .handle
            .dispatch_action(taskboard_ui_slint::actions::ActionId::TaskEdit);
        harness.assert_commands(&[StateCommand::MoveTasksToGap {
            tasks: vec![caught],
            stack: fixture.stack_c,
            gap: 1,
        }]);

        // The fake engine applies the move on settle; the chip
        // then reads zero.
        harness.engine.settle(&harness.handle);
        assert_eq!(
            harness.handle.window().get_toolbar_inbox_count(),
            0,
            "triage-done: the chip counts to zero"
        );
    });
}

/// Regression journey for #1764 under a custom night-owl `day_start_time`
/// (`05:00`) and `+02:00` boot offset: every bare `DateField::Scheduled`
/// commit path (typed Return, date-only picker day click, focus-loss
/// settle) stamps `day_first_instant`, `DateField::Due` continues to
/// stamp `day_last_instant`, and an explicit time on `Scheduled` stamps
/// verbatim.
#[test]
#[allow(clippy::too_many_lines)] // five legs over one mounted window
fn bare_scheduled_dates_stamp_day_start_across_all_commit_paths() {
    let (fixture, mut state) = fixture::journey_state();
    let day_start = chrono::NaiveTime::from_hms_opt(5, 0, 0).expect("05:00");
    let offset = chrono::FixedOffset::east_opt(2 * 3600).expect("+02:00");
    state.settings.day_start_time = day_start;
    let day = taskboard_domain::DayCalendar {
        day_start_time: day_start,
        offset,
    };
    let date = chrono::NaiveDate::from_ymd_opt(2026, 12, 2).expect("fixture date");
    let expected_start = day.day_first_instant(date);
    let expected_end = day.day_last_instant(date);
    assert_ne!(expected_start, expected_end);
    let first_of_month = chrono::NaiveDate::from_ymd_opt(2026, 12, 1).expect("first of month");
    let dec2_cell =
        i32::try_from(chrono::Datelike::weekday(&first_of_month).num_days_from_monday() + 1)
            .expect("grid cell");

    support::harness::run_journey_with_settings(
        state,
        taskboard_ui_slint::UiSettings {
            boot_offset: offset,
            clock: Some(fixture::PINNED_NOW),
            ..taskboard_ui_slint::UiSettings::default()
        },
        move |harness| {
            // Focus task1 and open TaskDetail.
            harness.press(ActionId::NavFocusDown);
            harness.press(ActionId::NavFocusDown);
            harness.press(ActionId::NavNextView);
            harness.press(ActionId::NavNextView);

            // 1. Scheduled typed Return → day_first_instant.
            harness.handle.window().invoke_task_scheduled_edit_opened();
            harness.driver.advance_time(0);
            harness
                .handle
                .window()
                .invoke_task_date_accepted(slint::SharedString::from("2026-12-02"));
            harness.driver.advance_time(0);
            harness.assert_commands(&[StateCommand::UpdateTask {
                id: fixture.task1,
                changes: taskboard_domain::TaskChanges {
                    scheduled: Some(Some(expected_start)),
                    ..taskboard_domain::TaskChanges::default()
                },
            }]);

            // 2. Scheduled date-only picker day click → day_first_instant.
            harness.handle.window().invoke_task_scheduled_edit_opened();
            harness.driver.advance_time(0);
            harness
                .handle
                .window()
                .invoke_task_date_edited(slint::SharedString::from("2026-12-02"));
            harness.driver.advance_time(0);
            harness
                .handle
                .window()
                .invoke_task_date_day_clicked(dec2_cell);
            harness.driver.advance_time(0);
            harness.assert_commands(&[StateCommand::UpdateTask {
                id: fixture.task1,
                changes: taskboard_domain::TaskChanges {
                    scheduled: Some(Some(expected_start)),
                    ..taskboard_domain::TaskChanges::default()
                },
            }]);

            // 3. Scheduled click-away / focus-loss settle → day_first_instant.
            harness.handle.window().invoke_task_scheduled_edit_opened();
            harness.driver.advance_time(0);
            harness
                .handle
                .window()
                .invoke_task_date_edited(slint::SharedString::from("2026-12-02"));
            harness.driver.advance_time(0);
            harness.handle.window().invoke_date_editor_focus_lost();
            harness.driver.advance_time(0);
            harness.assert_commands(&[StateCommand::UpdateTask {
                id: fixture.task1,
                changes: taskboard_domain::TaskChanges {
                    scheduled: Some(Some(expected_start)),
                    ..taskboard_domain::TaskChanges::default()
                },
            }]);

            // 4. Due typed Return & date-only picker day click → day_last_instant.
            harness.handle.window().invoke_task_due_edit_opened();
            harness.driver.advance_time(0);
            harness
                .handle
                .window()
                .invoke_task_date_accepted(slint::SharedString::from("2026-12-02"));
            harness.driver.advance_time(0);
            harness.assert_commands(&[StateCommand::UpdateTask {
                id: fixture.task1,
                changes: taskboard_domain::TaskChanges {
                    duedate: Some(Some(expected_end)),
                    ..taskboard_domain::TaskChanges::default()
                },
            }]);

            harness.handle.window().invoke_task_due_edit_opened();
            harness.driver.advance_time(0);
            harness
                .handle
                .window()
                .invoke_task_date_edited(slint::SharedString::from("2026-12-02"));
            harness.driver.advance_time(0);
            harness
                .handle
                .window()
                .invoke_task_date_day_clicked(dec2_cell);
            harness.driver.advance_time(0);
            harness.assert_commands(&[StateCommand::UpdateTask {
                id: fixture.task1,
                changes: taskboard_domain::TaskChanges {
                    duedate: Some(Some(expected_end)),
                    ..taskboard_domain::TaskChanges::default()
                },
            }]);

            // 5. Scheduled explicit time → day.instant verbatim.
            let expected_explicit = day.instant(
                date,
                chrono::NaiveTime::from_hms_opt(9, 30, 0).expect("09:30"),
            );
            harness.handle.window().invoke_task_scheduled_edit_opened();
            harness.driver.advance_time(0);
            harness
                .handle
                .window()
                .invoke_task_date_accepted(slint::SharedString::from("2026-12-02 09:30"));
            harness.driver.advance_time(0);
            harness.assert_commands(&[StateCommand::UpdateTask {
                id: fixture.task1,
                changes: taskboard_domain::TaskChanges {
                    scheduled: Some(Some(expected_explicit)),
                    ..taskboard_domain::TaskChanges::default()
                },
            }]);
        },
    );
}

/// Chunk 10 D2 — the kiosk mount pin: the kiosk profile still launches
/// on the board view (the desktop-only default's scope).
#[test]
fn the_kiosk_mount_still_lands_on_the_board() {
    let (_fixture, state) = fixture::journey_state();
    support::harness::run_journey_with_settings(
        state,
        taskboard_ui_slint::UiSettings {
            kiosk: true,
            ..taskboard_ui_slint::UiSettings::default()
        },
        move |harness| {
            assert_eq!(current_view(&*harness), View::Board);
        },
    );
}
