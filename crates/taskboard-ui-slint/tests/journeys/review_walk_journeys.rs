// SPDX-License-Identifier: AGPL-3.0-only

//! Review walk (#638), picker/vi editor command grammar, and account card keyboard session journeys.

use crate::journeys_support::{
    SCROLL_INTO_VIEW_TRIES, board_facts, click_field_centre, connector_row,
    insert_inbox_board_and_stack, keyboard, local_midnight, no_rows, open_walk, press_preset,
    raw_key, remote_row, scroll_until_labelled, settle_auto_lists, state_board, tab_to,
    walk_fixture_state, walk_new_task, walk_open, walk_stage,
};
use crate::support;
use chrono::TimeDelta;
use slint::ComponentHandle as _;
use slint::Model as _;
use support::driver::{DriverOptions, JourneyDriver, SlintDriver};
use support::fixture;
use support::harness::Harness;
use taskboard_domain::{
    AppState, ReflectionAttributes, ReflectionEntry, ReflectionId, ReviewCadence, StateCommand,
    TaskId,
};
use taskboard_ui_slint::actions::ActionId;
use taskboard_ui_slint::keymap::stroke::parse;
use taskboard_ui_slint::{UiSettings, View};

// ---- #638: the review walk's journeys (the plan §4 catalogue) ----------

fn walk_rows(harness: &Harness) -> usize {
    harness.handle.window().get_walk_model().rows.row_count()
}

/// The day-review journeys' shared preamble: mount `state` and open
/// the walk modal over the action route (dispatch + settle tick).
fn mount_open_walk(state: AppState) -> Harness {
    let mut harness = Harness::mount(SlintDriver::default(), state);
    harness.handle.dispatch_action(ActionId::ReviewOpen);
    harness.driver.advance_time(0);
    harness
}

/// One dispatched walk verb plus its settle tick — the journeys'
/// step rhythm (dispatch, then `advance_time(0)`).
fn walk_step(harness: &mut Harness, action: ActionId) {
    harness.handle.dispatch_action(action);
    harness.driver.advance_time(0);
}

/// #1053 — the walk host's declared extent counts the D-5 button row:
/// the armed `MaskWalkFacts.extent` equals the body's own stop (1) +
/// every row + every dialog button (the host mounts them as
/// `TextButton` tab stops, so an extent without them under-declares
/// and the adapter's cursor can walk past the last real stop).
#[test]
fn the_walk_extent_counts_the_dialog_button_row() {
    let (_fixture, state, _stack, _inbox_ids) = walk_fixture_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let harness = mount_open_walk(state);
            assert!(walk_open(&harness), "the walk opened");
            let model = harness.handle.window().get_walk_model();
            let expected = 1 + model.rows.row_count() + model.buttons.row_count();
            let extent = i32::try_from(expected).expect("the extent fits");
            assert_eq!(
                harness
                    .handle
                    .window()
                    .global::<taskboard_ui_slint::MaskWalkFacts>()
                    .get_extent(),
                extent,
                "the declared extent includes the button row"
            );
        },
    );
}

/// J1 — unreviewed closed day → the Today card; the click opens the
/// walk at the Inbox stage over the due window's reference.
#[test]
fn the_card_opens_the_walk_over_the_due_window() {
    let (_fixture, state, _stack, inbox_ids) = walk_fixture_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::ViewToday);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_review_card_visible(),
            "an unreviewed closed day surfaces the card"
        );
        open_walk(&mut *harness);
        assert!(walk_open(&*harness), "the card opened the walk");
        // J4 D-1: the walk always opens at the Entry guidance
        // stage; the row stages follow through the skip law.
        assert_eq!(walk_stage(&*harness), 4, "the walk opens at Entry");
        assert_eq!(
            walk_rows(&*harness),
            1,
            "the guidance stage shows the intro row"
        );
        harness.handle.dispatch_action(ActionId::ReviewWalkAdvance);
        harness.driver.advance_time(0);
        assert_eq!(walk_stage(&*harness), 0, "Entry's Next lands on Inbox");
        assert_eq!(
            walk_rows(&*harness),
            inbox_ids.len(),
            "the triage rows are the inbox reading"
        );
        assert_eq!(
            harness.engine.drain(),
            Vec::new(),
            "opening dispatches nothing"
        );
    });
}

/// J2 — a live Day entry for the closed day transitions the Today
/// review card to its durable completed state (#1434, ruling 22a).
#[test]
fn a_recorded_day_entry_clears_the_card() {
    let (fixture, mut state, _stack, _inbox_ids) = walk_fixture_state();
    let day_start = (
        taskboard_domain::SettingsSnapshot::default().day_start_time,
        UiSettings::default().boot_offset,
    );
    let calendar = taskboard_domain::DayCalendar {
        day_start_time: day_start.0,
        offset: day_start.1,
    };
    let now = chrono::Utc::now();
    let yesterday = calendar.today(now).pred_opt().expect("yesterday");
    let window = taskboard_domain::review_window(ReviewCadence::Day, yesterday, calendar);
    let entry = ReflectionEntry {
        id: ReflectionId::from_uuid(uuid::Uuid::now_v7()),
        cadence: ReviewCadence::Day,
        at: window.start(),
        text: "done".to_owned(),
        attributes: ReflectionAttributes::default(),
        created_at: now,
        updated_at: now,
        deleted: false,
    };
    state.reflection.entries.insert(entry.id, entry.clone());
    let _ = fixture;
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::ViewToday);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_review_card_visible(),
            "a live entry for the window keeps the durable done card visible (#1434)"
        );
        assert!(
            harness.handle.window().get_review_card_done(),
            "a live entry for the window marks the card done (#1434)"
        );
    });
}

/// J3 — the boundary crossing rides the render clock seam (the
/// `UiSettings::clock` freeze): with a live entry for yesterday the
/// frozen clock just before the next boundary shows the durable done
/// card; frozen past it, the interactive due card appears — with NO
/// command dispatched and no request sent (D-W11's no-machinery pin,
/// #1434 ruling 22a).
#[test]
fn the_card_appears_at_the_boundary_without_dispatching() {
    for (past_boundary, expect_done) in [(false, true), (true, false)] {
        let (_fixture, mut state, _stack, _inbox_ids) = walk_fixture_state();
        let t0 = chrono::Utc::now();
        let day_start = (
            taskboard_domain::SettingsSnapshot::default().day_start_time,
            UiSettings::default().boot_offset,
        );
        let calendar = taskboard_domain::DayCalendar {
            day_start_time: day_start.0,
            offset: day_start.1,
        };
        let yesterday = calendar.today(t0).pred_opt().expect("yesterday");
        let window = taskboard_domain::review_window(ReviewCadence::Day, yesterday, calendar);
        let entry = ReflectionEntry {
            id: ReflectionId::from_uuid(uuid::Uuid::now_v7()),
            cadence: ReviewCadence::Day,
            at: window.start(),
            text: "done".to_owned(),
            attributes: ReflectionAttributes::default(),
            created_at: t0,
            updated_at: t0,
            deleted: false,
        };
        state.reflection.entries.insert(entry.id, entry);
        // The boundary: a full day past the fixture's `now` — the
        // latest closed window becomes the day the fixture clock
        // called "today", which carries no entry.
        let settings = UiSettings {
            clock: past_boundary.then(|| t0 + TimeDelta::try_hours(24).expect("day")),
            ..UiSettings::default()
        };
        support::harness::run_journey_with_settings(state, settings, move |harness| {
            harness.press(ActionId::ViewToday);
            harness.driver.advance_time(0);
            assert!(
                harness.handle.window().get_review_card_visible(),
                "the review card stays visible in done or due state"
            );
            assert_eq!(
                harness.handle.window().get_review_card_done(),
                expect_done,
                "the card transitions from done to due across the frozen clock boundary"
            );
            assert!(
                harness.engine.drain().is_empty(),
                "the boundary crossing dispatched nothing"
            );
            assert!(harness.drain_requests().is_empty(), "no request rode it");
        });
    }
}

/// J4 — `review.open` with no closed gap: the walk opens over the
/// CURRENT day window (the evening review before the boundary).
#[test]
fn the_opener_falls_back_to_the_current_day() {
    let (fixture, mut state, _stack, _inbox_ids) = walk_fixture_state();
    let day_start = (
        taskboard_domain::SettingsSnapshot::default().day_start_time,
        UiSettings::default().boot_offset,
    );
    let calendar = taskboard_domain::DayCalendar {
        day_start_time: day_start.0,
        offset: day_start.1,
    };
    let now = chrono::Utc::now();
    let yesterday = calendar.today(now).pred_opt().expect("yesterday");
    let window = taskboard_domain::review_window(ReviewCadence::Day, yesterday, calendar);
    let entry = ReflectionEntry {
        id: ReflectionId::from_uuid(uuid::Uuid::now_v7()),
        cadence: ReviewCadence::Day,
        at: window.start(),
        text: String::new(),
        attributes: ReflectionAttributes::default(),
        created_at: now,
        updated_at: now,
        deleted: false,
    };
    state.reflection.entries.insert(entry.id, entry);
    let _ = fixture;
    support::harness::run_journey(state, move |harness| {
        harness.handle.dispatch_action(ActionId::ReviewOpen);
        harness.driver.advance_time(0);
        assert!(walk_open(&*harness));
        let header = harness.handle.window().get_walk_model().header.to_string();
        let today = calendar.today(now);
        assert!(
            header.contains(&today.to_string()),
            "the header names the current day window ({header})"
        );
    });
}

/// J5 — File to… → pick a stack → commit: exactly one `MoveTask` with
/// the end-of-stack order; the row leaves at the next refresh.
#[test]
fn filing_commits_one_move_task() {
    let (fixture, state, _stack, _inbox_ids) = walk_fixture_state();
    let stack_a = fixture.stack_a;
    let expected_order = state
        .tasks
        .values()
        .filter(|t| t.stack == stack_a && !t.deleted)
        .map(|t| t.order)
        .max()
        .unwrap_or(0)
        + 1;
    support::harness::run_journey(state, move |harness| {
        open_walk(&mut *harness);
        harness.handle.dispatch_action(ActionId::ReviewWalkAdvance);
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::ReviewInboxFile);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_walk_model().filing,
            "File to… armed the picker"
        );
        // The first candidate is stack "a" (the fixture board's
        // first): pick it via the pointer seam and commit.
        harness.handle.window().invoke_walk_candidate_activated(0);
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::ReviewFileCommit);
        harness.driver.advance_time(0);
        let drained = harness.engine.drain();
        match drained.as_slice() {
            [StateCommand::MoveTask { id, stack, order }] => {
                assert_eq!(*stack, stack_a, "the picked candidate");
                assert_eq!(*order, expected_order, "the end-of-stack append");
                assert_ne!(*id, TaskId::from_uuid(uuid::Uuid::nil()));
            }
            other => panic!("one MoveTask, got {other:?}"),
        }
        // The fake engine folds it in: the row leaves the inbox.
        harness.engine.settle(&harness.handle);
        assert_eq!(walk_rows(&*harness), 1, "the filed row left the reading");
    });
}

/// J6 — Keep in inbox on the last row: no command, the stage passes
/// to Carry forward.
#[test]
fn keep_on_the_last_row_passes_the_stage() {
    let (_fixture, state, _stack, inbox_ids) = walk_fixture_state();
    assert_eq!(inbox_ids.len(), 2, "the fixture's two triage rows");
    support::harness::run_journey(state, move |harness| {
        open_walk(&mut *harness);
        // Entry → Inbox, then step to the last row and keep: the
        // stage passes.
        harness.handle.dispatch_action(ActionId::ReviewWalkAdvance);
        harness.driver.advance_time(0);
        harness.stroke(parse("Down").expect("Down"));
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::ReviewInboxKeep);
        harness.driver.advance_time(0);
        assert!(harness.engine.drain().is_empty(), "keep dispatches nothing");
        assert_eq!(
            walk_stage(&*harness),
            1,
            "the stage passed to Carry forward"
        );
    });
}

/// J7 — an empty inbox opens the walk at Carry forward, the strip
/// carrying the Inbox empty flag (the b-line is the pushed note).
#[test]
fn an_empty_inbox_opens_at_carry_forward() {
    let (_fixture, mut state, _stack, _inbox_ids) = walk_fixture_state();
    let inbox_board = state
        .boards
        .values()
        .find(|board| board.title == "Inbox")
        .expect("the inbox board")
        .id;
    let dead: Vec<_> = state
        .tasks
        .values()
        .filter(|task| {
            state
                .stacks
                .get(&task.stack)
                .is_some_and(|stack| stack.board == inbox_board)
        })
        .map(|task| task.id)
        .collect();
    for id in dead {
        state.tasks.get_mut(&id).expect("live").deleted = true;
    }
    support::harness::run_journey(state, move |harness| {
        harness.handle.dispatch_action(ActionId::ReviewOpen);
        harness.driver.advance_time(0);
        assert!(walk_open(&*harness));
        // J4 D-1: the walk opens at the guidance stage; the skip
        // law applies from Entry's Next.
        assert_eq!(walk_stage(&*harness), 4, "the walk opens at Entry");
        harness.handle.dispatch_action(ActionId::ReviewWalkAdvance);
        harness.driver.advance_time(0);
        assert_eq!(walk_stage(&*harness), 1, "the empty inbox is skipped");
        let strip = harness.handle.window().get_walk_model().strip;
        // The strip is the walk order; the row stages sit behind
        // the Entry row (D-1). Any non-empty note is a skipped
        // stage's b-line.
        let notes: Vec<String> = (0..strip.row_count())
            .filter_map(|i| strip.row_data(i))
            .map(|row| row.note.to_string())
            .filter(|note| !note.is_empty())
            .collect();
        assert!(
            !notes.is_empty(),
            "the skipped stage's b-line rides the strip"
        );
        assert!(
            harness.engine.drain().is_empty(),
            "the skip dispatched nothing"
        );
    });
}

/// J8 — Move to tomorrow: one `UpdateTask` to the next window's
/// opening instant; the due date is untouched.
#[test]
fn carry_tomorrow_moves_to_the_next_window_start() {
    let (fixture, state, _stack, _inbox_ids) = walk_fixture_state();
    let task0 = fixture.task0;
    let due_before = state.tasks.get(&task0).expect("task0").duedate;
    support::harness::run_journey(state, move |harness| {
        open_walk(&mut *harness);
        // Entry → Inbox, then pass the inbox (keep both rows),
        // land on Carry forward.
        harness.handle.dispatch_action(ActionId::ReviewWalkAdvance);
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::ReviewInboxKeep);
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::ReviewInboxKeep);
        harness.driver.advance_time(0);
        assert_eq!(walk_stage(&*harness), 1);
        harness
            .handle
            .dispatch_action(ActionId::ReviewCarryTomorrow);
        harness.driver.advance_time(0);
        let drained = harness.engine.drain();
        let day_start = (
            taskboard_domain::SettingsSnapshot::default().day_start_time,
            UiSettings::default().boot_offset,
        );
        let calendar = taskboard_domain::DayCalendar {
            day_start_time: day_start.0,
            offset: day_start.1,
        };
        let now = chrono::Utc::now();
        let today = calendar.today(now);
        let next = taskboard_domain::review_window(ReviewCadence::Day, today, calendar);
        match drained.as_slice() {
            [StateCommand::UpdateTask { id, changes }] => {
                assert_eq!(*id, task0, "the cursor row");
                assert_eq!(
                    changes.scheduled,
                    Some(Some(next.start())),
                    "the next window's opening instant"
                );
                assert_eq!(changes.duedate, None, "due dates are never touched");
            }
            other => panic!("one carry write, got {other:?}"),
        }
        // The row left the carry reading (its anchor moved out of
        // the window): the row verb passed the last carry row and
        // the skip law landed on Prompts (the planner is opt-in,
        // J4 D-3).
        harness.engine.settle(&harness.handle);
        assert_eq!(walk_stage(&*harness), 2, "the carried row left");
        assert!(walk_open(&*harness));
    });
    let _ = due_before;
}

/// J9 — Pick a date: a parseable date commits one scheduled edit; an
/// unparseable one dispatches nothing and keeps the text.
#[test]
fn the_date_pick_commits_parseable_input_only() {
    let (fixture, state, _stack, _inbox_ids) = walk_fixture_state();
    let task0 = fixture.task0;
    support::harness::run_journey(state, move |harness| {
        open_walk(&mut *harness);
        harness.handle.dispatch_action(ActionId::ReviewWalkAdvance);
        harness.driver.advance_time(0);
        for _ in 0..2 {
            harness.handle.dispatch_action(ActionId::ReviewInboxKeep);
            harness.driver.advance_time(0);
        }
        harness
            .handle
            .dispatch_action(ActionId::ReviewCarryPickDate);
        harness.driver.advance_time(0);
        // Unparseable: nothing dispatches, the buffer is kept.
        harness
            .handle
            .window()
            .invoke_walk_date_edited("not a date".into());
        harness
            .handle
            .dispatch_action(ActionId::ReviewCarryDateCommit);
        harness.driver.advance_time(0);
        assert!(
            harness.engine.drain().is_empty(),
            "an unparseable date dispatches nothing"
        );
        // Parseable: one scheduled write.
        harness
            .handle
            .window()
            .invoke_walk_date_edited("2030-03-01".into());
        harness
            .handle
            .dispatch_action(ActionId::ReviewCarryDateCommit);
        harness.driver.advance_time(0);
        let day_start = (
            taskboard_domain::SettingsSnapshot::default().day_start_time,
            UiSettings::default().boot_offset,
        );
        let calendar = taskboard_domain::DayCalendar {
            day_start_time: day_start.0,
            offset: day_start.1,
        };
        let expected = calendar.instant(
            chrono::NaiveDate::from_ymd_opt(2030, 3, 1).expect("date"),
            chrono::NaiveTime::MIN,
        );
        match harness.engine.drain().as_slice() {
            [StateCommand::UpdateTask { id, changes }] => {
                assert_eq!(*id, task0);
                assert_eq!(changes.scheduled, Some(Some(expected)));
            }
            other => panic!("one dated write, got {other:?}"),
        }
    });
}

/// (#2114, site 4 — the pin): the typed pick date paints in the pick
/// field's buffer. The pick field's model channel is a constant empty
/// (`models.rs` pushes `date_text: SharedString::new()` every pass),
/// so the typed path is the only path — this pin holds it while the
/// sibling sites flip channels.
#[test]
fn the_typed_pick_date_paints_in_the_pick_field() {
    let (_fixture, state, _stack, _inbox_ids) = walk_fixture_state();
    support::harness::run_journey(state, move |harness| {
        open_walk(&mut *harness);
        walk_step(harness, ActionId::ReviewWalkAdvance);
        for _ in 0..2 {
            walk_step(harness, ActionId::ReviewInboxKeep);
        }
        walk_step(harness, ActionId::ReviewCarryPickDate);
        let field = harness
            .driver
            .find_by_label("Pick a date…")
            .filter(support::driver::Element::is_text_input)
            .expect("the pick field is addressable (the TextButton shares the label; the filter disambiguates)");
        let (x, y) = support::driver::centre(&field);
        harness.driver.click_at(x, y);
        harness.driver.advance_time(0);
        harness.type_text("2030-03-01");
        harness.driver.advance_time(0);
        assert_eq!(
            field.value().as_deref(),
            Some("2030-03-01"),
            "the typed date paints in the pick field"
        );
    });
}

/// J14 — Record with two answers: exactly one `RecordReflection` with
/// the reference's cadence/day/window; after the entry lands in the
/// published state the card is gone.
#[test]
fn recording_routes_one_entry_and_clears_the_card() {
    let (fixture, state, _stack, _inbox_ids) = walk_fixture_state();
    let task0 = fixture.task0;
    let _ = task0;
    let day_start = (
        taskboard_domain::SettingsSnapshot::default().day_start_time,
        UiSettings::default().boot_offset,
    );
    let calendar = taskboard_domain::DayCalendar {
        day_start_time: day_start.0,
        offset: day_start.1,
    };
    let now = chrono::Utc::now();
    let yesterday = calendar.today(now).pred_opt().expect("yesterday");
    let expected_window = taskboard_domain::review_window(ReviewCadence::Day, yesterday, calendar);
    let published = {
        let mut state = state.clone();
        let entry = ReflectionEntry {
            id: ReflectionId::from_uuid(uuid::Uuid::now_v7()),
            cadence: ReviewCadence::Day,
            at: expected_window.start(),
            text: "shipped the walk".to_owned(),
            attributes: ReflectionAttributes::default(),
            created_at: now,
            updated_at: now,
            deleted: false,
        };
        state.reflection.entries.insert(entry.id, entry);
        state
    };
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::ViewToday);
        harness.driver.advance_time(0);
        open_walk(&mut *harness);
        // Straight to the prompts: Entry → the first open stage →
        // (skip law) → Prompts (J4 D-3; the planner leg is opt-in).
        for _ in 0..3 {
            harness.handle.dispatch_action(ActionId::ReviewWalkAdvance);
            harness.driver.advance_time(0);
        }
        harness.stroke(parse("Escape").expect("Escape"));
        harness.driver.advance_time(0);
        assert_eq!(walk_stage(&*harness), 2);
        // Two answers ride the mirror seam (the editors' path).
        harness
            .handle
            .window()
            .invoke_walk_answer_edited(0, "shipped the walk".into());
        harness
            .handle
            .window()
            .invoke_walk_answer_edited(3, "the planner leg".into());
        // A mood rating rides its draft seam (#1431): the recorded
        // entry carries it; the untouched energy stays unrated.
        harness
            .handle
            .window()
            .invoke_walk_rating_edited(0, "4".into());
        harness.handle.dispatch_action(ActionId::ReviewRecord);
        harness.driver.advance_time(0);
        let drained = harness.engine.drain();
        // The advance/handoff legs dispatch nothing; the record is
        // the journey's ONE command.
        match drained.as_slice() {
            [
                StateCommand::RecordReflection {
                    cadence,
                    text,
                    mood,
                    energy,
                    flags,
                },
            ] => {
                // The payload's day/window legs are gone (chunk 2,
                // D-e3): the mint stores the journaling instant; the
                // walk's window computation stays for its gating.
                assert_eq!(*cadence, ReviewCadence::Day);
                assert!(text.contains("shipped the walk"));
                assert!(text.contains("the planner leg"));
                // The drafted rating persists into the payload (#1431);
                // the unrated energy stays `None` (ratings are
                // independent).
                assert_eq!(*mood, Some(4));
                assert_eq!(*energy, None);
                assert!(flags.is_empty(), "flags stay the CLI's");
            }
            other => panic!("one record, got {other:?}"),
        }
        // The record lands on the completion summary (J4 D-8);
        // the summary's exit closes the walk.
        assert_eq!(walk_stage(&*harness), 5, "the summary presents");
        assert!(walk_open(&*harness));
        harness.handle.dispatch_action(ActionId::ReviewWalkComplete);
        harness.driver.advance_time(0);
        assert!(!walk_open(&*harness), "the exit closed the walk");
        harness.engine.replace_state(published, &harness.handle);
        assert!(
            harness.handle.window().get_review_card_visible(),
            "the recorded window stays visible as a durable done card (#1434)"
        );
        assert!(
            harness.handle.window().get_review_card_done(),
            "the recorded window marks the card done (#1434)"
        );
    });
}

/// #1431's optionality half (split from J14 by behavior): an unrated
/// walk still records `mood: None, energy: None` — the ratings are
/// optional; the text-only record stays legal.
#[test]
fn recording_an_unrated_walk_keeps_the_ratings_none() {
    let (_fixture, state, _stack, _inbox_ids) = walk_fixture_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::ViewToday);
        harness.driver.advance_time(0);
        open_walk(&mut *harness);
        for _ in 0..3 {
            harness.handle.dispatch_action(ActionId::ReviewWalkAdvance);
            harness.driver.advance_time(0);
        }
        harness.stroke(parse("Escape").expect("Escape"));
        harness.driver.advance_time(0);
        assert_eq!(walk_stage(&*harness), 2);
        harness
            .handle
            .window()
            .invoke_walk_answer_edited(0, "text only".into());
        harness.handle.dispatch_action(ActionId::ReviewRecord);
        harness.driver.advance_time(0);
        match harness.engine.drain().as_slice() {
            [StateCommand::RecordReflection { mood, energy, .. }] => {
                // Desired semantics: the ratings are optional inputs —
                // left blank they record as unrated, never as invented
                // values.
                assert_eq!(*mood, None);
                assert_eq!(*energy, None);
            }
            other => panic!("one unrated record, got {other:?}"),
        }
    });
}

/// #1431's refusal half: an out-of-range rating draft refuses the
/// record — nothing dispatches, the walk stays on the Prompts stage,
/// the flavour renders `Invalid` (the T-15 law, typed).
#[test]
fn recording_with_an_invalid_rating_refuses_and_stays_on_prompts() {
    let (_fixture, state, _stack, _inbox_ids) = walk_fixture_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::ViewToday);
        harness.driver.advance_time(0);
        open_walk(&mut *harness);
        for _ in 0..3 {
            harness.handle.dispatch_action(ActionId::ReviewWalkAdvance);
            harness.driver.advance_time(0);
        }
        harness.stroke(parse("Escape").expect("Escape"));
        harness.driver.advance_time(0);
        assert_eq!(walk_stage(&*harness), 2);
        harness
            .handle
            .window()
            .invoke_walk_answer_edited(0, "shipped the walk".into());
        harness
            .handle
            .window()
            .invoke_walk_rating_edited(0, "9".into());
        harness.handle.dispatch_action(ActionId::ReviewRecord);
        harness.driver.advance_time(0);
        assert!(
            harness.engine.drain().is_empty(),
            "an invalid draft never dispatches"
        );
        assert_eq!(walk_stage(&*harness), 2, "the walk stays on Prompts");
        assert_eq!(
            harness.handle.window().get_walk_mood_validity(),
            taskboard_ui_slint::FieldValidity::Invalid
        );
        assert_eq!(
            harness.handle.window().get_walk_energy_validity(),
            taskboard_ui_slint::FieldValidity::Neutral
        );
    });
}

/// #1495: the validity flavour renders on the EDIT seam call itself —
/// the seam's forced refresh pushes the flavour synchronously, never
/// waiting for the next unrelated refresh (the "instant feedback
/// never waits for focus" law). Typed `FieldValidity` reads; nothing
/// dispatches (the refusal path is the test above's).
#[test]
fn an_invalid_rating_draft_flavours_on_the_edit_seam_call() {
    let (_fixture, state, _stack, _inbox_ids) = walk_fixture_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::ViewToday);
        harness.driver.advance_time(0);
        open_walk(&mut *harness);
        for _ in 0..3 {
            harness.handle.dispatch_action(ActionId::ReviewWalkAdvance);
            harness.driver.advance_time(0);
        }
        harness.stroke(parse("Escape").expect("Escape"));
        harness.driver.advance_time(0);
        assert_eq!(walk_stage(&*harness), 2);
        harness
            .handle
            .window()
            .invoke_walk_rating_edited(0, "9".into());
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_walk_mood_validity(),
            taskboard_ui_slint::FieldValidity::Invalid,
            "the mood flavour renders on the edit seam call"
        );
        assert_eq!(
            harness.handle.window().get_walk_energy_validity(),
            taskboard_ui_slint::FieldValidity::Neutral,
            "the untouched field keeps its flavour"
        );
        harness
            .handle
            .window()
            .invoke_walk_rating_edited(1, "9".into());
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_walk_energy_validity(),
            taskboard_ui_slint::FieldValidity::Invalid,
            "the energy flavour renders on its own seam call"
        );
        assert!(
            harness.engine.drain().is_empty(),
            "an edit never dispatches a record"
        );
    });
}

/// J15 re-based (J4 D-1/D-8) — an all-blank Record and `Finish without
/// recording` both land on the completion summary gently: no command,
/// `recorded: no`, the walk stays open for the honest summary.
#[test]
fn blank_records_and_finish_dispatch_nothing() {
    let (_fixture, state, _stack, _inbox_ids) = walk_fixture_state();
    support::harness::run_journey(state, move |harness| {
        for exit in [ActionId::ReviewRecord, ActionId::ReviewFinish] {
            harness.handle.dispatch_action(ActionId::ReviewOpen);
            harness.driver.advance_time(0);
            for _ in 0..3 {
                harness.handle.dispatch_action(ActionId::ReviewWalkAdvance);
                harness.driver.advance_time(0);
            }
            harness.stroke(parse("Escape").expect("Escape"));
            harness.driver.advance_time(0);
            assert_eq!(walk_stage(&*harness), 2);
            harness.handle.dispatch_action(exit);
            harness.driver.advance_time(0);
            assert!(
                harness.engine.drain().is_empty(),
                "{exit:?} dispatched nothing"
            );
            assert_eq!(
                walk_stage(&*harness),
                5,
                "{exit:?} lands on the completion summary"
            );
            assert!(walk_open(&*harness), "the summary is presented");
            // Leave through the summary's exit for the next leg.
            harness.handle.dispatch_action(ActionId::ReviewWalkComplete);
            harness.driver.advance_time(0);
            assert!(!walk_open(&*harness));
        }
    });
}

/// J16 re-based (J4 D-6) — the Escape ladder: an armed date field
/// disengages first (the focused field's Insert), then the sub-state
/// clears, then the abort confirm arms (never a silent step-back) and
/// the second Escape dismisses it — no command at any rung, the walk
/// never leaves the Carry stage.
#[test]
fn the_escape_ladder_never_dispatches() {
    let (_fixture, state, _stack, _inbox_ids) = walk_fixture_state();
    support::harness::run_journey(state.clone(), move |harness| {
        open_walk(&mut *harness);
        assert!(walk_open(&*harness));
        harness.handle.dispatch_action(ActionId::ReviewWalkAdvance);
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::ReviewInboxKeep);
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::ReviewInboxKeep);
        harness.driver.advance_time(0);
        assert_eq!(walk_stage(&*harness), 1);
        harness
            .handle
            .dispatch_action(ActionId::ReviewCarryPickDate);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_walk_model().picking);
        // Rung 1: the focused field disengages Insert; the armed
        // field stays (the TrackEntryDismiss ladder's shape).
        harness.stroke(parse("Escape").expect("Escape"));
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_walk_model().picking,
            "the armed field stays on the mode rung"
        );
        assert!(
            harness.engine.drain().is_empty(),
            "the ladder dispatched nothing"
        );
        // Rung 2: the sub-state clears.
        harness.stroke(parse("Escape").expect("Escape"));
        harness.driver.advance_time(0);
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_walk_model().picking,
            "the armed field disengaged"
        );
        assert_eq!(walk_stage(&*harness), 1, "the stage holds");
        // Rung 3: the abort confirm arms (R-2 — never a silent
        // step-back).
        harness.stroke(parse("Escape").expect("Escape"));
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_walk_model().abort_confirm,
            "the confirm armed"
        );
        assert_eq!(walk_stage(&*harness), 1, "the stage is untouched");
        // Rung 4: the second Escape dismisses ("Keep reviewing").
        harness.stroke(parse("Escape").expect("Escape"));
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_walk_model().abort_confirm,
            "the confirm dismissed"
        );
        assert!(walk_open(&*harness), "the walk stays open");
        assert!(
            harness.engine.drain().is_empty(),
            "no ladder rung dispatched"
        );
    });
}

/// J17 — Capture opened mid-walk: the walk is replaced without
/// committing (the XOR rule), nothing dispatched.
#[test]
fn capture_replaces_the_walk_without_committing() {
    let (_fixture, state, _stack, _inbox_ids) = walk_fixture_state();
    support::harness::run_journey(state, move |harness| {
        harness.handle.dispatch_action(ActionId::ReviewOpen);
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::CaptureQuick);
        harness.driver.advance_time(0);
        assert!(!walk_open(&*harness), "the walk was replaced");
        assert!(
            harness
                .handle
                .window()
                .global::<taskboard_ui_slint::KeyboardState>()
                .get_vi_insert(),
            "capture's insert mode engages"
        );
        assert!(
            harness.engine.drain().is_empty(),
            "the replacement dispatched nothing"
        );
    });
}

/// T-31 (#814): opening capture over a live flow announces the
/// replacement — the notice arms AND the overlay still opens (both
/// facts, one dispatch; nothing routes).
#[test]
fn capture_over_a_live_flow_announces_the_replacement() {
    let (_fixture, state, _stack, _inbox_ids) = walk_fixture_state();
    support::harness::run_journey(state, move |harness| {
        harness.handle.dispatch_action(ActionId::ReviewOpen);
        harness.driver.advance_time(0);
        assert!(walk_open(&*harness), "the walk is live");
        harness.handle.dispatch_action(ActionId::CaptureQuick);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_notice_visible(),
            "the replacement announcement arms"
        );
        assert!(
            harness.handle.window().get_capture_open(),
            "the overlay still opens"
        );
        assert!(
            harness.engine.drain().is_empty(),
            "the replacement dispatched nothing"
        );
    });
}

/// T-47 (#830): an all-blank record echoes its typed no-op — no
/// `RecordReflection` dispatches AND the status notice arms (the walk
/// stage is no longer the only signal).
#[test]
fn a_blank_reflection_record_echoes_its_typed_no_op() {
    let (_fixture, state, _stack, _inbox_ids) = walk_fixture_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::ViewToday);
        harness.driver.advance_time(0);
        open_walk(&mut *harness);
        // Straight to the prompts (the recorded journey's path):
        // Entry → first open stage → (skip law) → Prompts.
        harness.handle.dispatch_action(ActionId::ReviewWalkAdvance);
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::ReviewWalkAdvance);
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::ReviewWalkAdvance);
        harness.driver.advance_time(0);
        harness.stroke(parse("Escape").expect("Escape"));
        harness.driver.advance_time(0);
        assert_eq!(walk_stage(&*harness), 2);
        harness.handle.dispatch_action(ActionId::ReviewRecord);
        harness.driver.advance_time(0);
        assert!(
            harness.engine.drain().is_empty(),
            "an all-blank record dispatches nothing"
        );
        assert!(
            harness.handle.window().get_notice_visible(),
            "the typed no-op echoes on the status notice"
        );
        assert_eq!(
            walk_stage(&*harness),
            5,
            "the walk lands on the honest summary (recorded: no)"
        );
        harness.handle.dispatch_action(ActionId::ReviewWalkComplete);
        harness.driver.advance_time(0);
        assert!(!walk_open(&*harness), "the exit closes gently");
    });
}

/// J18 — a refresh mid-walk re-derives the rows for the SAME window:
/// a concurrent engine write moves the rows, the walk stays open with
/// the reference pinned (no re-target at a state change).
#[test]
fn a_mid_walk_refresh_rederives_the_same_window() {
    let (fixture, state, _stack, _inbox_ids) = walk_fixture_state();
    let task1 = fixture.task1;
    let published = {
        let mut updated = state.clone();
        updated.tasks.get_mut(&task1).expect("live").done = Some(chrono::Utc::now());
        updated
    };
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::ViewToday);
        harness.driver.advance_time(0);
        open_walk(&mut *harness);
        let header_before = harness.handle.window().get_walk_model().header.to_string();
        // A concurrent engine write lands mid-walk: task1 is done.
        harness.engine.replace_state(published, &harness.handle);
        harness.driver.advance_time(0);
        assert!(walk_open(&*harness), "the walk survives the refresh");
        assert_eq!(
            harness.handle.window().get_walk_model().header.to_string(),
            header_before,
            "the reference is pinned — the header cannot drift"
        );
        assert!(
            harness.engine.drain().is_empty(),
            "the refresh dispatched nothing"
        );
    });
}

/// J19 — the kiosk pins (D-J14): the `review.open` dispatch is
/// structurally inert (layer 2) and neither the card nor the walk
/// model renders (layer 3) even with a due window on the wall.
#[test]
fn the_kiosk_mount_never_surfaces_the_walk() {
    let (_fixture, state, _stack, _inbox_ids) = walk_fixture_state();
    let settings = UiSettings {
        kiosk: true,
        ..UiSettings::default()
    };
    support::harness::run_journey_with_settings(state, settings, move |harness| {
        harness.press(ActionId::ViewToday);
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_review_card_visible(),
            "no card on the appliance (layer 3)"
        );
        harness.handle.dispatch_action(ActionId::ReviewOpen);
        harness.driver.advance_time(0);
        assert!(!walk_open(&*harness), "the dispatch is inert (layer 2)");
        assert!(
            harness.engine.drain().is_empty(),
            "the kiosk dispatch routed nothing"
        );
        assert!(
            !harness
                .handle
                .window()
                .global::<taskboard_ui_slint::KeyboardState>()
                .get_date_picker_grid(),
            "no overlay context leaked"
        );
    });
}

/// J4 US-3/S1 — the plan-next-day choice out of Carry mounts the
/// embedded planner child: the walk stays open beneath (stage 3),
/// and the Prev control ends the child Cancelled — back returns to
/// Carry, the walk never closed (D-2's exit contract).
#[test]
fn us3_s1_planner_embeds_and_back_returns_to_carry() {
    let (_fixture, state, _stack, _inbox_ids) = walk_fixture_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = mount_open_walk(state);
            assert!(walk_open(&harness));
            // Entry → Inbox → Carry.
            walk_step(&mut harness, ActionId::ReviewWalkAdvance);
            walk_step(&mut harness, ActionId::ReviewWalkAdvance);
            assert_eq!(walk_stage(&harness), 1, "the walk is at Carry");
            // The planner choice mounts the embedded step.
            walk_step(&mut harness, ActionId::ReviewWalkPlanner);
            assert_eq!(
                walk_stage(&harness),
                3,
                "the planner is the walk's own stage"
            );
            assert!(walk_open(&harness), "the walk stays open beneath");
            assert_eq!(
                harness.handle.window().get_current_view(),
                View::Board,
                "no view swap: the planner is embedded, never a navigation"
            );
            // Back ends the child Cancelled: back to Carry.
            walk_step(&mut harness, ActionId::ReviewWalkPrev);
            assert_eq!(walk_stage(&harness), 1, "back returns to Carry");
            assert!(walk_open(&harness), "the walk never closed");
        },
    );
}

/// J4 US-3/S2 — completing the embedded planner ends the child
/// `Completed`: the walk advances to Prompts and stays open (D-2's
/// exit contract; the whole walk is never skipped).
#[test]
fn us3_s2_planner_complete_advances_to_prompts() {
    let (_fixture, state, _stack, _inbox_ids) = walk_fixture_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = mount_open_walk(state);
            walk_step(&mut harness, ActionId::ReviewWalkAdvance);
            walk_step(&mut harness, ActionId::ReviewWalkAdvance);
            walk_step(&mut harness, ActionId::ReviewWalkPlanner);
            assert_eq!(walk_stage(&harness), 3);
            // Done planning: the Next control ends the child Completed.
            walk_step(&mut harness, ActionId::ReviewWalkAdvance);
            assert_eq!(
                walk_stage(&harness),
                2,
                "the child's completion advances to Prompts"
            );
            assert!(walk_open(&harness), "the walk carries on");
            harness.engine.drain();
        },
    );
}

/// J12 re-based (J4 US-3/S2) — the planner leg places a task, then
/// completes: the placement's `UpdateTask` lands and the walk
/// advances to Prompts over the placed state (placed tasks reach the
/// walk as plain snapshot state).
#[test]
fn us3_s2_the_planner_leg_places_then_advances_to_prompts() {
    let (fixture, state, _stack, _inbox_ids) = walk_fixture_state();
    let task0 = fixture.task0;
    let title = state.tasks.get(&task0).expect("task0").title.clone();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = mount_open_walk(state);
            walk_step(&mut harness, ActionId::ReviewWalkAdvance);
            walk_step(&mut harness, ActionId::ReviewWalkAdvance);
            walk_step(&mut harness, ActionId::ReviewWalkPlanner);
            assert_eq!(walk_stage(&harness), 3);
            // Place task0 from the pool: the placement form's funnel,
            // mounted inside the walk dialog.
            let row = harness
                .driver
                .find_by_label(&format!("Place {title}"))
                .unwrap_or_else(|| panic!("task0's pool row is mounted"));
            row.invoke_default_action();
            harness.driver.advance_time(0);
            click_field_centre(&mut harness, "Time");
            harness.type_text("09:30");
            harness.stroke(parse("Return").expect("Return"));
            harness.driver.advance_time(0);
            let drained = harness.engine.drain();
            assert!(
                drained
                    .iter()
                    .any(|c| matches!(c, StateCommand::UpdateTask { .. })),
                "the placement write landed"
            );
            // Done planning: the child's Completed exit advances to
            // Prompts; the walk stays open over the placed state.
            walk_step(&mut harness, ActionId::ReviewWalkAdvance);
            assert!(walk_open(&harness));
            assert_eq!(walk_stage(&harness), 2);
        },
    );
}

/// The empty-row-state fixture: the golden state plus an inbox board
/// with `n` triage rows and NO carry anchor — the skip-law journeys'
/// row source.
fn walk_empty_carry_state(inbox_n: usize) -> AppState {
    let (_fixture, mut state) = fixture::golden_state();
    state.reflection.entries.clear();
    let (_inbox, inbox_stack) = insert_inbox_board_and_stack(&mut state);
    for index in 0..inbox_n {
        let task = walk_new_task(inbox_stack, &format!("triage-{index}"), None);
        state.tasks.insert(task.id, task);
    }
    // The scheduled anchors (the golden fixture's carry sources) are
    // cleared: the carry reading is empty by construction.
    for task in state.tasks.values_mut() {
        task.scheduled = None;
    }
    state
}

/// J4 US-1/S1 — the guided entry: the modal opens at the Entry stage
/// (D-1), the Next control steps Entry → the first open row stage,
/// and the stage-position phrase rides the model (D-9).
#[test]
fn us1_s1_entry_opens_and_steps_forward() {
    let (_fixture, state, _stack, _inbox_ids) = walk_fixture_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = mount_open_walk(state);
            assert!(walk_open(&harness), "the modal is open");
            assert_eq!(walk_stage(&harness), 4, "the walk opens at Entry");
            assert!(
                !harness
                    .handle
                    .window()
                    .get_walk_model()
                    .stage_position
                    .is_empty(),
                "the stage position rides the model (D-9)"
            );
            walk_step(&mut harness, ActionId::ReviewWalkAdvance);
            assert_eq!(walk_stage(&harness), 0, "Entry's Next lands on Inbox");
            harness.engine.drain();
        },
    );
}

/// J4 US-1/S2 — next/prev roundtrip across the machine's stages; the
/// Prev control never skips past a visited stage into a closed walk.
#[test]
fn us1_s2_stage_next_prev_roundtrip() {
    let (_fixture, state, _stack, _inbox_ids) = walk_fixture_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = mount_open_walk(state);
            // Forward: Entry → Inbox → Carry → Prompts.
            for expected in [0, 1, 2] {
                walk_step(&mut harness, ActionId::ReviewWalkAdvance);
                assert_eq!(walk_stage(&harness), expected);
            }
            // Back: Prompts → Carry → Inbox → Entry; the walk stays
            // open at every rung (the close is the abort/exit law).
            for expected in [1, 0, 4] {
                walk_step(&mut harness, ActionId::ReviewWalkPrev);
                assert_eq!(walk_stage(&harness), expected);
                assert!(walk_open(&harness));
            }
            harness.engine.drain();
        },
    );
}

/// J4 US-1/S3 — the completion path: Finish lands on the summary
/// (D-8), whose exit closes the walk and restores the view focus.
#[test]
fn us1_s3_complete_closes_and_restores_focus() {
    let (_fixture, state, _stack, _inbox_ids) = walk_fixture_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = mount_open_walk(state);
            for _ in 0..3 {
                walk_step(&mut harness, ActionId::ReviewWalkAdvance);
            }
            assert_eq!(walk_stage(&harness), 2);
            // The guilt-free exit lands on the summary, recorded: no.
            walk_step(&mut harness, ActionId::ReviewFinish);
            assert_eq!(walk_stage(&harness), 5, "Finish lands on Complete");
            assert!(
                walk_open(&harness),
                "the summary is presented, never a silent close"
            );
            assert!(
                !harness.handle.window().get_walk_model().tally_recorded,
                "recorded: no is presented honestly (P12)"
            );
            // The summary's single exit closes and restores.
            walk_step(&mut harness, ActionId::ReviewWalkComplete);
            assert!(!walk_open(&harness), "the exit closes the walk");
            assert_eq!(
                harness.handle.window().get_current_view(),
                View::Board,
                "the view is restored (the D15 hand-off)"
            );
            harness.engine.drain();
        },
    );
}

/// J4 US-2/S1 (D-3) — the empty Carry stage auto-skips: passing the
/// last inbox row lands on Prompts, and the "Move to tomorrow" strip
/// is never mounted over zero rows (the count gate).
#[test]
fn us2_s1_empty_carry_stage_auto_skips() {
    let state = walk_empty_carry_state(1);
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = mount_open_walk(state);
            walk_step(&mut harness, ActionId::ReviewWalkAdvance);
            assert_eq!(walk_stage(&harness), 0);
            // The row verb passes the last row; the skip law lands on
            // Prompts — the carry stage never renders empty.
            walk_step(&mut harness, ActionId::ReviewInboxKeep);
            assert_eq!(
                walk_stage(&harness),
                2,
                "the empty carry stage is skipped to Prompts"
            );
            harness.engine.drain();
        },
    );
}

/// J4 US-2/S1 (D-3) — the empty-everything law: the whole walk is
/// NEVER skipped; with no rows anywhere it lands on Prompts and
/// finishing reaches the completion summary end-to-end.
#[test]
fn us2_s1_empty_everything_reaches_completion() {
    let state = walk_empty_carry_state(0);
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = mount_open_walk(state);
            assert_eq!(walk_stage(&harness), 4, "Entry is never skipped");
            walk_step(&mut harness, ActionId::ReviewWalkAdvance);
            assert_eq!(walk_stage(&harness), 2, "both stages empty land on Prompts");
            walk_step(&mut harness, ActionId::ReviewFinish);
            assert_eq!(walk_stage(&harness), 5);
            walk_step(&mut harness, ActionId::ReviewWalkComplete);
            assert!(!walk_open(&harness), "the whole walk completed");
            harness.engine.drain();
        },
    );
}

/// J4 US-4 (D-5/D-6) — modal containment: the walk stays open through
/// in-dialog interaction; Escape at a row stage arms the abort
/// confirm (never a silent step-back), whose dismiss keeps the walk
/// verbatim.
#[test]
fn us4_s1_modal_containment() {
    let (_fixture, state, _stack, _inbox_ids) = walk_fixture_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = mount_open_walk(state);
            walk_step(&mut harness, ActionId::ReviewWalkAdvance);
            assert_eq!(walk_stage(&harness), 0);
            // Tab strokes stay contained: the walk stays open.
            harness.stroke(parse("Tab").expect("Tab"));
            harness.driver.advance_time(0);
            harness.stroke(parse("Tab").expect("Tab"));
            harness.driver.advance_time(0);
            assert!(walk_open(&harness), "the Tab walk is clamped inside");
            // Escape arms the confirm (R-2), never a silent close.
            harness.stroke(parse("Escape").expect("Escape"));
            harness.driver.advance_time(0);
            assert!(
                harness.handle.window().get_walk_model().abort_confirm,
                "Escape arms the abort confirm"
            );
            assert!(walk_open(&harness));
            // Dismiss: the confirm closes, the walk stays verbatim.
            walk_step(&mut harness, ActionId::ReviewAbortDismiss);
            assert!(
                !harness.handle.window().get_walk_model().abort_confirm,
                "the confirm closed"
            );
            assert_eq!(walk_stage(&harness), 0, "the stage is untouched");
            assert!(walk_open(&harness));
            harness.engine.drain();
        },
    );
}

/// J4 US-4 (D-6) — the abort ladder's decision-safety law: decisions
/// already made are applied `StateCommand`s; accepting the confirm
/// ends the walk but never undoes them. The Entry stage closes
/// silently (the one silent exit).
#[test]
fn us4_s1_abort_confirm_keeps_decisions() {
    let (_fixture, state, stack, inbox_ids) = walk_fixture_state();
    let filed = inbox_ids[0];
    let filed_stack_before = state.tasks.get(&filed).expect("the row exists").stack;
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = mount_open_walk(state);
            // The Entry silent exit: nothing decided, nothing typed.
            walk_step(&mut harness, ActionId::ReviewAbortArm);
            assert!(
                !walk_open(&harness),
                "Entry closes without a confirm (the one silent exit)"
            );
            // Reopen: decide something (file the cursor row), then
            // abort.
            walk_step(&mut harness, ActionId::ReviewOpen);
            walk_step(&mut harness, ActionId::ReviewWalkAdvance);
            walk_step(&mut harness, ActionId::ReviewInboxFile);
            walk_step(&mut harness, ActionId::ReviewFileCommit);
            // The commit's drained boundary carries exactly the
            // filed row's MoveTask — the decision already made.
            let drained_decision = harness.engine.drain();
            let [
                StateCommand::MoveTask {
                    id, stack: target, ..
                },
            ] = drained_decision.as_slice()
            else {
                panic!("one MoveTask, got {drained_decision:?}");
            };
            assert_eq!(*id, filed, "the decision names the filed row");
            assert_ne!(
                *target, filed_stack_before,
                "the row left its original stack"
            );
            harness.stroke(parse("Escape").expect("Escape"));
            harness.driver.advance_time(0);
            assert!(
                harness.handle.window().get_walk_model().abort_confirm,
                "the abort confirm is armed"
            );
            walk_step(&mut harness, ActionId::ReviewAbortAccept);
            assert!(!walk_open(&harness), "the accept ends the walk");
            // The accept dispatches nothing new: the decision above
            // is the journal's truth — the abort undid nothing.
            let drained_after = harness.engine.drain();
            assert!(
                drained_after.is_empty(),
                "the accept dispatches nothing new"
            );
            let _ = stack;
        },
    );
}

/// J4 US-2 seam (D-3, T10) — `Move to tomorrow` with no carry cursor
/// dispatches nothing: the typed inert (the adapter's guard, kept
/// and pinned structurally over the command count).
#[test]
fn carry_tomorrow_never_dispatches_without_cursor() {
    let state = walk_empty_carry_state(1);
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = mount_open_walk(state);
            walk_step(&mut harness, ActionId::ReviewWalkAdvance);
            // At the Inbox (the carry verb is stage-typed inert here —
            // and the carry stage itself is unreachable with zero
            // rows): the dispatch must produce no command.
            walk_step(&mut harness, ActionId::ReviewCarryTomorrow);
            assert!(
                harness.engine.drain().is_empty(),
                "the None-cursor carry dispatches nothing"
            );
        },
    );
}

/// The view-mount inventory row for the overlay (the walk's structural
/// fact: the overlay is a flow-gated window-level mount, never a view).
#[test]
fn the_walk_overlay_mount_is_flow_gated_window_level() {
    let (_fixture, state, _stack, _inbox_ids) = walk_fixture_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let harness = mount_open_walk(state);
            let window = harness.handle.window();
            assert!(window.get_walk_model().open);
            // The overlay is NOT a view: the cycle selector stays on
            // its surface and the kiosk rotation cannot reach the walk.
            assert_ne!(window.get_current_view(), View::PlanNextDay);
        },
    );
}

// -- round-5 chunk 7 (F11, D4/W5a): the keybind context stack --

fn date_grid_cursor_index(harness: &Harness) -> Option<usize> {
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
}

/// The F11 acceptance session: with the picker open and the FIELD
/// holding focus, the calendar scope serves its navigation strokes
/// (emacs/standard chords, vi arrows) while the field keeps every
/// printable; after the Down hand-over the grid phase owns its verbs;
/// Escape closes clean. Both picker phases, all three presets.
#[test]
#[allow(clippy::too_many_lines)] // the two-phase × three-preset matrix is the contract
fn the_picker_shares_chords_while_the_field_keeps_printables() {
    let matrix = [
        taskboard_ui_slint::keymap::Preset::Standard,
        taskboard_ui_slint::keymap::Preset::Emacs,
        taskboard_ui_slint::keymap::Preset::Vi,
    ];
    for preset in matrix {
        let (fixture, mut state) = fixture::journey_state();
        let due = local_midnight(2030, 1, 30);
        state
            .tasks
            .get_mut(&fixture.task1)
            .expect("fixture task")
            .duedate = Some(due);
        support::harness::run_journey_with_settings(
            state,
            UiSettings {
                keymap: taskboard_ui_slint::keymap::Keymap::from_preset(preset),
                keymap_preset: preset,
                ..UiSettings::default()
            },
            move |harness| {
                let grid_armed = |harness: &Harness| keyboard(harness).get_date_picker_grid();

                press_preset(&mut *harness, preset, ActionId::NavFocusDown);
                press_preset(&mut *harness, preset, ActionId::NavFocusDown);
                press_preset(&mut *harness, preset, ActionId::NavNextView);
                press_preset(&mut *harness, preset, ActionId::NavNextView);
                harness.driver.click_by_label("Edit due date");
                harness.driver.advance_time(0);
                let task_model = harness.handle.window().get_task_model();
                assert!(
                    task_model.date_picker_open,
                    "the picker is default-open; the field holds focus"
                );
                assert!(!grid_armed(&*harness), "field phase: the grid is not armed");

                // -- the field phase: type first, the buffer follows --
                harness.clear_seeded();
                harness.type_text("2030-03-15");
                harness.driver.advance_time(0);
                assert_eq!(
                    harness.handle.window().get_task_model().due_text.as_str(),
                    "2030-03-15",
                    "printables reach the field; the buffer follows the typed text"
                );

                // -- the field phase's scope: the calendar's
                //    navigation strokes move the selection mid-typing
                //    (emacs' chords, standard's arrows); vi's picker
                //    verbs are the home-row printables, which the
                //    monopoly keeps with the field --
                let chord_move = |harness: &mut Harness, spelling: &str| {
                    let before = date_grid_cursor_index(harness);
                    harness.stroke(parse(spelling).expect(spelling));
                    harness.driver.advance_time(0);
                    assert_ne!(
                        date_grid_cursor_index(harness),
                        before,
                        "{spelling} moved the calendar mid-typing"
                    );
                };
                match preset {
                    taskboard_ui_slint::keymap::Preset::Emacs => {
                        for spelling in ["Ctrl+p", "Ctrl+n", "Ctrl+f", "Ctrl+b"] {
                            chord_move(&mut *harness, spelling);
                        }
                    }
                    taskboard_ui_slint::keymap::Preset::Standard => {
                        // Bare Down stays the pinned field→grid
                        // hand-over arm (special case B); the other
                        // arrows are the calendar's mid-typing.
                        for spelling in ["Up", "Left", "Right"] {
                            chord_move(&mut *harness, spelling);
                        }
                    }
                    taskboard_ui_slint::keymap::Preset::Vi => {
                        // The baseline is the typed date's cell (the
                        // calendar live-syncs to the typed text).
                        let typed = date_grid_cursor_index(&*harness);
                        for spelling in ["h", "j", "k", "l"] {
                            harness.type_text(spelling);
                            harness.driver.advance_time(0);
                            assert_eq!(
                                date_grid_cursor_index(&*harness),
                                typed,
                                "{spelling} types in the field phase; the calendar is untouched"
                            );
                        }
                    }
                }
                // The field survived the strokes: the editor stays armed.
                assert!(
                    harness.handle.window().get_task_model().date_picker_open,
                    "the field phase never settled the editor"
                );

                // -- the grid phase: Down hands over (vi: Escape steps
                //    back to the grid — "h/j/k/l arm after Esc"), and
                //    the picker owns its verbs --
                if preset == taskboard_ui_slint::keymap::Preset::Vi {
                    harness.stroke(parse("Escape").expect("Escape"));
                } else {
                    harness.stroke(parse("Down").expect("Down"));
                }
                harness.driver.advance_time(0);
                assert!(grid_armed(&*harness), "the grid took focus");
                let before = date_grid_cursor_index(&*harness);
                press_preset(&mut *harness, preset, ActionId::PickerRight);
                harness.driver.advance_time(0);
                assert_ne!(
                    date_grid_cursor_index(&*harness),
                    before,
                    "the grid phase walks"
                );

                // -- the clean close: the grid phase's Escape --
                harness.stroke(parse("Escape").expect("Escape"));
                harness.driver.advance_time(0);
                assert!(
                    !harness.handle.window().get_task_model().date_picker_open,
                    "the editor closed clean"
                );
                assert!(!grid_armed(&*harness), "the scope disarmed with the flow");
            },
        );
    }
}

/// The editor-scope acceptance session (D4/W5a): the description
/// editor gains the preset command grammar — emacs mark/region
/// cut/copy through the adapter clipboard slot, the C-c prefix pair,
/// and paste; the vi preset's printables reach the field and Escape
/// keeps the existing discard funnel.
#[test]
#[allow(clippy::too_many_lines)] // the grammar walk is the contract's length
fn the_description_editor_gains_the_preset_command_grammar() {
    let (_fixture, state) = fixture::journey_state();
    support::harness::run_journey_with_settings(
        state,
        UiSettings {
            keymap: taskboard_ui_slint::keymap::Keymap::from_preset(
                taskboard_ui_slint::keymap::Preset::Emacs,
            ),
            keymap_preset: taskboard_ui_slint::keymap::Preset::Emacs,
            ..UiSettings::default()
        },
        move |harness| {
            let open_editor = |harness: &mut Harness| {
                harness.driver.click_by_label("Edit description");
                harness.driver.advance_time(0);
                assert!(
                    harness
                        .handle
                        .window()
                        .get_task_model()
                        .description_edit_open,
                    "the editor opened"
                );
            };
            // The commit drains the boundary and settles it into the
            // fixture (continuity: the next leg's editor seeds from
            // the committed description).
            let commit = |harness: &mut Harness| -> taskboard_domain::TaskChanges {
                harness.stroke(parse("Shift+Return").expect("Shift+Return"));
                harness.driver.advance_time(0);
                let drained = harness.engine.drain();
                let changes = match drained.as_slice() {
                    [StateCommand::UpdateTask { changes, .. }] => changes.clone(),
                    other => panic!("the commit reached the boundary, got {other:?}"),
                };
                harness.engine.settle(&harness.handle);
                harness.driver.advance_time(0);
                changes
            };

            let emacs = taskboard_ui_slint::keymap::Preset::Emacs;
            press_preset(&mut *harness, emacs, ActionId::NavFocusDown);
            press_preset(&mut *harness, emacs, ActionId::NavFocusDown);
            press_preset(&mut *harness, emacs, ActionId::NavNextView);
            press_preset(&mut *harness, emacs, ActionId::NavNextView);

            // -- mark + region kill: C-Space / C-a C-f / C-e / C-w --
            open_editor(&mut *harness);
            harness.type_text("alpha beta");
            harness.driver.advance_time(0);
            harness.stroke(parse("Ctrl+a").expect("C-a"));
            harness.stroke(parse("Ctrl+f").expect("C-f"));
            harness.stroke(parse("Ctrl+f").expect("C-f"));
            harness.stroke(parse("Ctrl+Space").expect("C-Space"));
            harness.stroke(parse("Ctrl+e").expect("C-e"));
            harness.stroke(parse("Ctrl+w").expect("C-w"));
            harness.driver.advance_time(0);
            let changes = commit(&mut *harness);
            assert_eq!(
                changes.description.as_deref(),
                Some("al"),
                "the region past the mark was killed, the head survived"
            );

            // -- paste replays the slot --
            open_editor(&mut *harness);
            harness.stroke(parse("Ctrl+e").expect("C-e"));
            harness.stroke(parse("Ctrl+y").expect("C-y"));
            harness.driver.advance_time(0);
            let changes = commit(&mut *harness);
            assert_eq!(
                changes.description.as_deref(),
                Some("alpha beta"),
                "the kill ring slot replayed at the cursor"
            );

            // -- the C-c prefix pair: C-c C-c commits, C-c C-k discards --
            open_editor(&mut *harness);
            // Clear the single-line seed through the grammar itself.
            harness.stroke(parse("Ctrl+a").expect("C-a"));
            harness.stroke(parse("Ctrl+k").expect("C-k"));
            harness.driver.advance_time(0);
            harness.type_text("prefixed");
            harness.stroke(parse("Ctrl+c").expect("C-c"));
            harness.stroke(parse("Ctrl+c").expect("C-c"));
            harness.driver.advance_time(0);
            let changes = harness.engine.drain();
            match changes.as_slice() {
                [StateCommand::UpdateTask { changes, .. }] => assert_eq!(
                    changes.description.as_deref(),
                    Some("prefixed"),
                    "C-c C-c is the commit"
                ),
                other => panic!("C-c C-c reached the boundary, got {other:?}"),
            }
            harness.engine.settle(&harness.handle);
            harness.driver.advance_time(0);
            open_editor(&mut *harness);
            harness.type_text("doomed");
            harness.stroke(parse("Ctrl+c").expect("C-c"));
            harness.stroke(parse("Ctrl+k").expect("C-k"));
            harness.driver.advance_time(0);
            harness.assert_commands(&[]);
            assert!(
                !harness
                    .handle
                    .window()
                    .get_task_model()
                    .description_edit_open,
                "C-c C-k is the discard"
            );

            // -- copy (M-w) then paste --
            open_editor(&mut *harness);
            harness.stroke(parse("Ctrl+a").expect("C-a"));
            harness.stroke(parse("Ctrl+Space").expect("C-Space"));
            harness.stroke(parse("Ctrl+f").expect("C-f"));
            harness.stroke(parse("Ctrl+f").expect("C-f"));
            harness.stroke(parse("Alt+w").expect("M-w"));
            harness.stroke(parse("Ctrl+e").expect("C-e"));
            harness.stroke(parse("Ctrl+y").expect("C-y"));
            harness.driver.advance_time(0);
            let changes = commit(&mut *harness);
            assert_eq!(
                changes.description.as_deref(),
                Some("prefixedpr"),
                "M-w copied the region without cutting; paste replayed it"
            );

            // -- C-d deletes forward, C-k kills to the line end --
            open_editor(&mut *harness);
            harness.stroke(parse("Ctrl+a").expect("C-a"));
            harness.stroke(parse("Ctrl+k").expect("C-k"));
            harness.driver.advance_time(0);
            harness.type_text("hold");
            harness.stroke(parse("Ctrl+a").expect("C-a"));
            harness.stroke(parse("Ctrl+d").expect("C-d"));
            harness.stroke(parse("Ctrl+k").expect("C-k"));
            harness.driver.advance_time(0);
            let changes = commit(&mut *harness);
            assert_eq!(
                changes.description.as_deref(),
                Some(""),
                "C-d took the head, C-k took the rest"
            );
        },
    );
}

/// The monopoly yields to a pending keymap prefix (D-KS2 × the C-x
/// family): while typing, the printable that follows `C-x` belongs to
/// the resolver — an unbound one aborts the prefix and is consumed,
/// never typed, and the field's next printable types normally.
#[test]
fn a_pending_prefix_owns_the_printable_that_follows_it() {
    let (_fixture, state) = fixture::journey_state();
    let emacs = taskboard_ui_slint::keymap::Preset::Emacs;
    support::harness::run_journey_with_settings(
        state,
        UiSettings {
            keymap: taskboard_ui_slint::keymap::Keymap::from_preset(emacs),
            keymap_preset: emacs,
            ..UiSettings::default()
        },
        move |harness| {
            press_preset(&mut *harness, emacs, ActionId::NavFocusDown);
            press_preset(&mut *harness, emacs, ActionId::NavFocusDown);
            press_preset(&mut *harness, emacs, ActionId::NavNextView);
            press_preset(&mut *harness, emacs, ActionId::NavNextView);

            harness.driver.click_by_label("Edit description");
            harness.driver.advance_time(0);
            harness.stroke(parse("Ctrl+a").expect("C-a"));
            harness.stroke(parse("Ctrl+k").expect("C-k"));
            harness.driver.advance_time(0);
            harness.type_text("ab");
            harness.stroke(parse("Ctrl+x").expect("C-x"));
            harness.type_text("z");
            harness.type_text("c");
            harness.stroke(parse("Shift+Return").expect("Shift+Return"));
            harness.driver.advance_time(0);
            match harness.engine.drain().as_slice() {
                [StateCommand::UpdateTask { changes, .. }] => assert_eq!(
                    changes.description.as_deref(),
                    Some("abc"),
                    "the aborting printable was consumed by the prefix"
                ),
                other => panic!("the commit reached the boundary, got {other:?}"),
            }
        },
    );
}

/// The vi preset's editor pin (D-KS2/D-KS3), REWRITTEN for the M3b
/// editor-Normal ladder (#691, R-1(a)/R-2(a) 2026-12-04 — the
/// recorded rewrite per the UX plan's R-1 consequence; the old
/// `the_vi_editor_keeps_its_printables_and_the_escape_funnel` name's
/// one-Escape claim would be false under the ruled law, so the pin
/// renames instead of weakening). Every old law survives in
/// strengthened form: the home-row ladder letters are still printables
/// the monopoly keeps with the field while inserting (they type,
/// never move); Escape now arms editor-Normal (the editor stays
/// mounted and focused, nothing dispatches); a SECOND Escape discards
/// through the existing funnel; and the commit funnel still commits
/// verbatim.
#[test]
fn the_vi_editor_types_in_insert_arms_normal_and_escape_escape_discards() {
    let (_fixture, state) = fixture::journey_state();
    let vi = taskboard_ui_slint::keymap::Preset::Vi;
    support::harness::run_journey_with_settings(
        state,
        UiSettings {
            keymap: taskboard_ui_slint::keymap::Keymap::from_preset(vi),
            keymap_preset: vi,
            ..UiSettings::default()
        },
        move |harness| {
            press_preset(&mut *harness, vi, ActionId::NavFocusDown);
            press_preset(&mut *harness, vi, ActionId::NavFocusDown);
            press_preset(&mut *harness, vi, ActionId::NavNextView);
            press_preset(&mut *harness, vi, ActionId::NavNextView);

            harness.driver.click_by_label("Edit description");
            harness.driver.advance_time(0);
            harness.type_text("hjkl0$xi");
            harness.stroke(parse("Shift+Return").expect("Shift+Return"));
            harness.driver.advance_time(0);
            match harness.engine.drain().as_slice() {
                [StateCommand::UpdateTask { changes, .. }] => assert_eq!(
                    changes.description.as_deref(),
                    Some("hjkl0$xi"),
                    "every ladder letter typed while inserting"
                ),
                other => panic!("the commit reached the boundary, got {other:?}"),
            }

            harness.driver.click_by_label("Edit description");
            harness.driver.advance_time(0);
            harness.type_text("half");
            harness.stroke(parse("Escape").expect("Escape"));
            harness.driver.advance_time(0);
            harness.assert_commands(&[]);
            assert!(
                harness
                    .handle
                    .window()
                    .get_task_model()
                    .description_edit_open,
                "the first Escape armed editor-Normal (the editor stays)"
            );
            harness.stroke(parse("Escape").expect("Escape"));
            harness.driver.advance_time(0);
            harness.assert_commands(&[]);
            assert!(
                !harness
                    .handle
                    .window()
                    .get_task_model()
                    .description_edit_open,
                "the second Escape kept the discard funnel"
            );
        },
    );
}

// ---- round 5 chunk 8: the account card's keyboard-only session ----------

/// D-8.8 — the account session is keyboard-only operable: the walk
/// reaches the card's stops in reading order (Remove, the Files
/// toggle, Refresh), Return on Refresh lists, the walk reaches the
/// remote row's picker, Return opens it and Return picks — the bind
/// routes as an explicit `AttachConnector`.
#[test]
fn the_account_session_is_keyboard_operable() {
    use taskboard_ui_slint::requests::UiRequest;
    let mut state = AppState::default();
    let home = uuid::Uuid::new_v4();
    state_board(&mut state, home, "home", None);
    let settings = UiSettings {
        connectors: vec![connector_row("work")],
        ..UiSettings::default()
    };
    support::harness::run_journey_with_settings(state, settings, move |harness| {
        harness.press(ActionId::AppSettings);
        settle_auto_lists(&*harness, no_rows);
        harness.driver.set_window_size(1000, 6000);
        harness.driver.advance_time(0);

        // The card-scoped reading order.
        let mut seen = Vec::new();
        for _ in 0..200 {
            harness.stroke(parse("Tab").expect("tab"));
            harness.driver.advance_time(0);
            let label = harness.driver.focused_label().unwrap_or_default();
            if label == "Refresh" {
                break;
            }
            seen.push(label);
        }
        let remove = seen
            .iter()
            .position(|l| l == "Remove")
            .expect("Remove is a stop");
        let files = seen
            .iter()
            .position(|l| l == "On")
            .expect("the Files toggle is a stop");
        assert!(
            remove < files,
            "the card header precedes its Files toggle: {seen:?}"
        );

        // Return on Refresh lists.
        harness.stroke(parse("Return").expect("Return"));
        let mut requests = harness.drain_requests();
        assert_eq!(requests.len(), 1, "Return on Refresh routed one listing");
        let UiRequest::ListRemoteBoards { reply, .. } = requests.remove(0) else {
            panic!("the listing routed");
        };
        let _ = reply.send(Ok(vec![remote_row(7, "team")]));
        harness.handle.drain_setting_replies();
        harness.driver.advance_time(0);

        // The picker: Return opens, Return picks.
        let picker_label = harness
            .handle
            .window()
            .global::<taskboard_ui_slint::SettingsBoardCopy>()
            .get_label()
            .to_string();
        tab_to(&mut *harness, &picker_label);
        raw_key(&*harness, slint::platform::Key::Return);
        harness.driver.advance_time(0);
        assert!(board_facts(&*harness).get_open(), "Return opens the picker");
        raw_key(&*harness, slint::platform::Key::Return);
        harness.driver.advance_time(0);
        assert!(
            !board_facts(&*harness).get_open(),
            "Return picks and closes"
        );
        let requests = harness.drain_requests();
        assert_eq!(requests.len(), 1, "the pick routed one bind");
        assert!(matches!(
            &requests[0],
            UiRequest::AttachConnector { board, connector, remote, .. }
                if board.as_uuid() == home && connector == "work" && *remote == taskboard_domain::RemoteBoardId::deck(7)
        ));
    });
}

// ---- Batch 3a-2: Day Review Polish (#1433, #1434, #1765) ----------------

/// Batch 3a-2 US-1/S1, US-1/S2 (#1433, ruling 21a): each Day Review
/// walk stage promotes a distinct activity-oriented display heading
/// into `model.stage_title` while `model.header` stays visible as
/// secondary date/cadence context; Prev restores the prior stage
/// heading and Escape on Entry closes silently.
#[test]
fn us1_s1_s2_walk_stage_title_changes_per_stage() {
    let (_fixture, state, _stack, _inbox_ids) = walk_fixture_state();
    support::driver::run(
        DriverOptions {
            headless_renderer: crate::HEADLESS_RENDERER,
        },
        move |_driver| {
            let mut harness = mount_open_walk(state);
            assert!(walk_open(&harness), "the walk opened");
            assert_eq!(walk_stage(&harness), 4, "starts on Entry");

            let entry_model = harness.handle.window().get_walk_model();
            let header = entry_model.header.to_string();
            let entry_title = entry_model.stage_title.to_string();
            assert!(
                !header.is_empty(),
                "secondary cadence/date header is present"
            );
            assert!(!entry_title.is_empty(), "Entry carries a stage title");
            assert_ne!(
                entry_title, header,
                "stage title is distinct from secondary date header"
            );

            // Escape on Entry closes silently.
            harness.stroke(parse("Escape").expect("Escape"));
            harness.driver.advance_time(0);
            assert!(!walk_open(&harness), "Escape on Entry closes silently");

            // Re-open and step across all six stages.
            walk_step(&mut harness, ActionId::ReviewOpen);
            assert!(walk_open(&harness));
            let mut titles = Vec::new();
            let mut record_stage = |h: &Harness, expected_kind: i32| -> String {
                let m = h.handle.window().get_walk_model();
                assert_eq!(m.stage_kind, expected_kind);
                assert_eq!(
                    m.header.as_str(),
                    header.as_str(),
                    "secondary header persists across stages"
                );
                assert!(!m.stage_title.is_empty());
                assert!(!m.stage_position.is_empty());
                let title = m.stage_title.to_string();
                titles.push(title.clone());
                title
            };

            record_stage(&harness, 4); // Entry
            walk_step(&mut harness, ActionId::ReviewWalkAdvance);
            record_stage(&harness, 0); // Inbox
            walk_step(&mut harness, ActionId::ReviewWalkAdvance);
            let carry_title = record_stage(&harness, 1); // CarryForward

            // Visit embedded Planner and step back via Prev.
            walk_step(&mut harness, ActionId::ReviewWalkPlanner);
            record_stage(&harness, 3); // Planner
            walk_step(&mut harness, ActionId::ReviewWalkPrev);
            assert_eq!(
                walk_stage(&harness),
                1,
                "Prev returns from Planner to Carry"
            );
            assert_eq!(
                harness
                    .handle
                    .window()
                    .get_walk_model()
                    .stage_title
                    .as_str(),
                carry_title.as_str(),
                "Prev restores prior stage heading"
            );

            // Advance to Prompts, then Complete.
            walk_step(&mut harness, ActionId::ReviewWalkAdvance);
            record_stage(&harness, 2); // Prompts
            walk_step(&mut harness, ActionId::ReviewFinish);
            record_stage(&harness, 5); // Complete

            let unique: std::collections::BTreeSet<&str> =
                titles.iter().map(String::as_str).collect();
            assert_eq!(
                unique.len(),
                6,
                "all six walk stages expose distinct display titles: {titles:?}"
            );
            harness.engine.drain();
        },
    );
}

/// Batch 3a-2 US-2/S1, US-2/S2 (#1434, ruling 22a): a live
/// `ReviewCadence::Day` entry for `latest_closed` keeps the Today
/// review card visible in its durable completed state on both desktop
/// and kiosk; without a live entry, desktop shows the interactive due
/// card and kiosk hides it while keeping `ReviewOpen` inert.
#[test]
#[allow(clippy::too_many_lines)] // covers desktop + kiosk arms in one US-2 journey
fn us2_s1_s2_today_review_card_shows_done_state_desktop_and_kiosk() {
    use chrono::TimeZone as _;
    let fixed_now = chrono::Utc
        .with_ymd_and_hms(2026, 12, 3, 12, 0, 0)
        .single()
        .expect("fixed instant");
    let day_start = (
        taskboard_domain::SettingsSnapshot::default().day_start_time,
        UiSettings::default().boot_offset,
    );
    let calendar = taskboard_domain::DayCalendar {
        day_start_time: day_start.0,
        offset: day_start.1,
    };
    let latest_closed = calendar.today(fixed_now).pred_opt().expect("yesterday");
    let review_win = taskboard_domain::review_window(ReviewCadence::Day, latest_closed, calendar);
    let live_entry = ReflectionEntry {
        id: ReflectionId::from_uuid(uuid::Uuid::from_u128(0x3a2_0001)),
        cadence: ReviewCadence::Day,
        at: review_win.start(),
        text: "reviewed".to_owned(),
        attributes: ReflectionAttributes::default(),
        created_at: fixed_now,
        updated_at: fixed_now,
        deleted: false,
    };

    // 1. Desktop: unreviewed -> due card; live entry -> done card; tombstoned -> due card.
    let (_f1, base_state, _s1, _i1) = walk_fixture_state();
    let desktop_settings = UiSettings {
        clock: Some(fixed_now),
        kiosk: false,
        ..UiSettings::default()
    };
    let entry_for_desktop = live_entry.clone();
    support::harness::run_journey_with_settings(
        base_state.clone(),
        desktop_settings,
        move |harness| {
            harness.press(ActionId::ViewToday);
            harness.driver.advance_time(0);
            assert!(harness.handle.window().get_review_card_visible());
            assert!(
                !harness.handle.window().get_review_card_done(),
                "unreviewed closed day shows interactive due card on desktop"
            );

            let mut reviewed_state = base_state.clone();
            reviewed_state
                .reflection
                .entries
                .insert(entry_for_desktop.id, entry_for_desktop.clone());
            harness
                .engine
                .replace_state(reviewed_state.clone(), &harness.handle);
            harness.driver.advance_time(0);
            assert!(harness.handle.window().get_review_card_visible());
            assert!(
                harness.handle.window().get_review_card_done(),
                "live Day entry transitions Today card to durable done state on desktop"
            );

            let mut tombstoned = reviewed_state;
            tombstoned
                .reflection
                .entries
                .get_mut(&entry_for_desktop.id)
                .expect("entry present")
                .deleted = true;
            harness.engine.replace_state(tombstoned, &harness.handle);
            harness.driver.advance_time(0);
            assert!(harness.handle.window().get_review_card_visible());
            assert!(
                !harness.handle.window().get_review_card_done(),
                "tombstoning the Day entry reverts Today card to due state"
            );
        },
    );

    // 2. Kiosk: unreviewed -> hidden; live entry -> read-only done card; ReviewOpen stays inert.
    let (_f2, kiosk_base, _s2, _i2) = walk_fixture_state();
    let kiosk_settings = UiSettings {
        clock: Some(fixed_now),
        kiosk: true,
        ..UiSettings::default()
    };
    support::harness::run_journey_with_settings(
        kiosk_base.clone(),
        kiosk_settings,
        move |harness| {
            harness.press(ActionId::ViewToday);
            harness.driver.advance_time(0);
            assert!(
                !harness.handle.window().get_review_card_visible(),
                "kiosk hides unreviewed due card"
            );
            assert!(!harness.handle.window().get_review_card_done());

            let mut reviewed_kiosk = kiosk_base;
            reviewed_kiosk
                .reflection
                .entries
                .insert(live_entry.id, live_entry);
            harness
                .engine
                .replace_state(reviewed_kiosk, &harness.handle);
            harness.driver.advance_time(0);
            assert!(
                harness.handle.window().get_review_card_visible(),
                "kiosk displays durable completed card when reviewed"
            );
            assert!(harness.handle.window().get_review_card_done());

            harness.handle.dispatch_action(ActionId::ReviewOpen);
            harness.driver.advance_time(0);
            assert!(
                !walk_open(&*harness),
                "kiosk never opens the interactive walk"
            );
            assert_eq!(harness.engine.drain(), Vec::new());
        },
    );
}

fn open_walk_at_prompts(harness: &mut Harness) {
    open_walk(harness);
    for _ in 0..3 {
        harness.handle.dispatch_action(ActionId::ReviewWalkAdvance);
        harness.driver.advance_time(0);
    }
    harness.stroke(parse("Escape").expect("Escape"));
    harness.driver.advance_time(0);
    assert_eq!(walk_stage(harness), 2, "at Prompts stage");
}

fn click_rating_scale_circle1(harness: &mut Harness, label: &str) {
    let el = support::driver::find_all_by_label_on(harness.handle.window(), label)
        .into_iter()
        .find(support::driver::Element::is_slider)
        .unwrap_or_else(|| panic!("{label} RatingScale slider mounted"));
    let pos = el.absolute_position();
    let size = el.size();
    support::driver::pointer_click_at(
        harness.handle.window().window(),
        pos.x + 18.0,
        pos.y + size.height / 2.0,
    );
    harness.driver.advance_time(0);
}

/// Batch 3a-2 US-3/S1 (#1765, ruling Q40a): Mood and Energy `RatingScale`
/// widgets handle mouse click-to-select/click-active-to-clear AND full
/// keyboard parity (Left/Right/1..5/Backspace/Delete), mirroring into
/// `walk_mood_value` / `walk_energy_value` (`0..=5`), and Record
/// dispatches the exact `Option<u8>` ratings.
#[test]
fn us3_s1_walk_rating_scale_select_toggle_and_record() {
    let (_fixture, state, _stack, _inbox_ids) = walk_fixture_state();
    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::ViewToday);
        harness.driver.advance_time(0);
        open_walk_at_prompts(&mut *harness);

        assert_eq!(
            harness.handle.window().get_walk_mood_value(),
            0,
            "starts unrated"
        );
        assert_eq!(
            harness.handle.window().get_walk_energy_value(),
            0,
            "starts unrated"
        );

        // Locate the live Mood RatingScale widget and click circle 1 to focus + rate.
        click_rating_scale_circle1(&mut *harness, "Mood");
        assert_eq!(
            harness.handle.window().get_walk_mood_value(),
            1,
            "clicking circle 1 rates 1"
        );

        // Clicking active circle 1 again clears back to unrated (0).
        click_rating_scale_circle1(&mut *harness, "Mood");
        assert_eq!(
            harness.handle.window().get_walk_mood_value(),
            0,
            "clicking active circle clears back to unrated"
        );

        // Keyboard parity on focused RatingScale: Right from 0 -> 1 -> 2, Left -> 1,
        // digit '4' -> 4, digit '4' again -> 0, Left from 0 -> 5, Backspace -> 0,
        // digit '3' -> 3, Delete -> 0, digit '5' -> 5.
        raw_key(&*harness, slint::platform::Key::RightArrow);
        harness.driver.advance_time(0);
        assert_eq!(harness.handle.window().get_walk_mood_value(), 1);
        raw_key(&*harness, slint::platform::Key::RightArrow);
        harness.driver.advance_time(0);
        assert_eq!(harness.handle.window().get_walk_mood_value(), 2);
        raw_key(&*harness, slint::platform::Key::LeftArrow);
        harness.driver.advance_time(0);
        assert_eq!(harness.handle.window().get_walk_mood_value(), 1);
        harness.stroke(parse("4").expect("4"));
        harness.driver.advance_time(0);
        assert_eq!(harness.handle.window().get_walk_mood_value(), 4);
        harness.stroke(parse("4").expect("4"));
        harness.driver.advance_time(0);
        assert_eq!(harness.handle.window().get_walk_mood_value(), 0);
        raw_key(&*harness, slint::platform::Key::LeftArrow);
        harness.driver.advance_time(0);
        assert_eq!(harness.handle.window().get_walk_mood_value(), 5);
        raw_key(&*harness, slint::platform::Key::Backspace);
        harness.driver.advance_time(0);
        assert_eq!(harness.handle.window().get_walk_mood_value(), 0);
        harness.stroke(parse("3").expect("3"));
        harness.driver.advance_time(0);
        assert_eq!(harness.handle.window().get_walk_mood_value(), 3);
        raw_key(&*harness, slint::platform::Key::Delete);
        harness.driver.advance_time(0);
        assert_eq!(harness.handle.window().get_walk_mood_value(), 0);
        harness.stroke(parse("5").expect("5"));
        harness.driver.advance_time(0);
        assert_eq!(harness.handle.window().get_walk_mood_value(), 5);

        // Set Energy = 2 via its seam and record.
        harness
            .handle
            .window()
            .invoke_walk_rating_edited(1, "2".into());
        harness.driver.advance_time(0);
        assert_eq!(harness.handle.window().get_walk_energy_value(), 2);

        harness
            .handle
            .window()
            .invoke_walk_answer_edited(0, "wrapped the sprint".into());
        harness.handle.dispatch_action(ActionId::ReviewRecord);
        harness.driver.advance_time(0);
        match harness.engine.drain().as_slice() {
            [StateCommand::RecordReflection { mood, energy, .. }] => {
                assert_eq!(*mood, Some(5));
                assert_eq!(*energy, Some(2));
            }
            other => panic!("expected RecordReflection with mood=5 energy=2, got {other:?}"),
        }
    });
}

/// Batch 3a-2 US-3/S2 (#1765, ruling Q40a): optional free-form Notes
/// editor folds into `RecordReflection.text` both standalone and
/// alongside curated prompt answers; whitespace-only notes with blank
/// prompts keep the gentle end (no command dispatched).
#[test]
fn us3_s2_walk_notes_editor_folds_into_reflection_text() {
    let (_fixture, state, _stack, _inbox_ids) = walk_fixture_state();
    support::harness::run_journey(state, move |harness| {
        // 1. Blank prompts + whitespace-only notes -> gentle end, zero commands.
        harness.press(ActionId::ViewToday);
        harness.driver.advance_time(0);
        open_walk_at_prompts(&mut *harness);
        harness
            .handle
            .window()
            .invoke_walk_notes_edited("   \n  ".into());
        harness.handle.dispatch_action(ActionId::ReviewRecord);
        harness.driver.advance_time(0);
        assert!(
            harness.engine.drain().is_empty(),
            "all-blank prompts + blank notes dispatches nothing"
        );
        assert_eq!(walk_stage(&*harness), 5, "gentle end reaches Complete");
        assert!(!harness.handle.window().get_walk_model().tally_recorded);
        harness.handle.dispatch_action(ActionId::ReviewWalkComplete);
        harness.driver.advance_time(0);

        // 2. Notes only (no prompt answers) -> records folded Notes section.
        open_walk_at_prompts(&mut *harness);
        harness
            .handle
            .window()
            .invoke_walk_notes_edited("calm evening wrap-up".into());
        harness.handle.dispatch_action(ActionId::ReviewRecord);
        harness.driver.advance_time(0);
        match harness.engine.drain().as_slice() {
            [StateCommand::RecordReflection { text, .. }] => {
                assert_eq!(text.as_str(), "Notes\ncalm evening wrap-up");
            }
            other => panic!("expected RecordReflection with notes only, got {other:?}"),
        }
        assert!(harness.handle.window().get_walk_model().tally_recorded);
        harness.handle.dispatch_action(ActionId::ReviewWalkComplete);
        harness.driver.advance_time(0);

        // 3. Curated prompt answer + free-form notes -> folds both sections.
        open_walk_at_prompts(&mut *harness);
        harness
            .handle
            .window()
            .invoke_walk_answer_edited(0, "finished batch 3a2".into());
        harness
            .handle
            .window()
            .invoke_walk_notes_edited("good focus all afternoon".into());
        harness.handle.dispatch_action(ActionId::ReviewRecord);
        harness.driver.advance_time(0);
        match harness.engine.drain().as_slice() {
            [StateCommand::RecordReflection { text, .. }] => {
                assert!(text.contains("finished batch 3a2"));
                assert!(text.contains("\n\nNotes\ngood focus all afternoon"));
            }
            other => panic!("expected RecordReflection with prompt + notes, got {other:?}"),
        }
    });
}

/// Batch 3a-2 US-3/S3 (#1765, ruling Q40a): Review view's T-15 inline
/// reflection editor mounts `RatingScale` values (`0..=5`) for Mood and
/// Energy, supports mouse click + keyboard parity while preserving focus
/// across edits, dispatches the exact `Option<u8>` change mask on Commit,
/// and closes cleanly on Cancel without dispatching.
#[test]
#[allow(clippy::too_many_lines)] // one journey leg, kept flat — the scripted sequence is the behaviour
fn us3_s3_review_inline_editor_rating_scale_updates_entry() {
    let mut state = AppState::default();
    let now = chrono::Utc::now();
    let attributes = ReflectionAttributes {
        mood: Some(taskboard_domain::reflection::Rating::try_new(3).expect("valid")),
        energy: None,
        ..ReflectionAttributes::default()
    };
    let entry_id = fixture::add_reflection(&mut state, "steady day", attributes, now);

    support::harness::run_journey(state, move |harness| {
        harness.press(ActionId::NavPrevView);
        harness.driver.advance_time(0);
        harness.press(ActionId::NavPrevView);
        harness.driver.advance_time(0);
        assert_eq!(harness.handle.window().get_current_view(), View::Review);

        harness.handle.window().invoke_reflection_row_activated(0);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_reflection_editor_open());
        assert_eq!(
            harness.handle.window().get_reflection_editor_mood_value(),
            3
        );
        assert_eq!(
            harness.handle.window().get_reflection_editor_energy_value(),
            0
        );

        // The below-fold read law's helper (#2309): the Energy row is
        // the deeper of the two rating rows — once it is materialised,
        // Mood's is too (it sat above Energy, below the fold, and the
        // scroll cannot push it out the band's top).
        scroll_until_labelled(
            &mut *harness,
            "Energy",
            support::driver::Element::is_slider,
            SCROLL_INTO_VIEW_TRIES,
        );

        // Click Mood RatingScale circle 1 to focus + set 1, then exercise keyboard
        // parity (Right -> 2, Left -> 1, Backspace -> 0) verifying focus stays on
        // RatingScale across live edits.
        click_rating_scale_circle1(&mut *harness, "Mood");
        assert_eq!(
            harness.handle.window().get_reflection_editor_mood_value(),
            1
        );
        raw_key(&*harness, slint::platform::Key::RightArrow);
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_reflection_editor_mood_value(),
            2,
            "focus stays on Review inline RatingScale after edit"
        );
        raw_key(&*harness, slint::platform::Key::LeftArrow);
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_reflection_editor_mood_value(),
            1
        );
        raw_key(&*harness, slint::platform::Key::Backspace);
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_reflection_editor_mood_value(),
            0
        );

        // Focus Energy RatingScale via click and press '5' to rate 5.
        click_rating_scale_circle1(&mut *harness, "Energy");
        assert_eq!(
            harness.handle.window().get_reflection_editor_energy_value(),
            1
        );
        harness.stroke(parse("5").expect("5"));
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_reflection_editor_energy_value(),
            5
        );

        harness.handle.window().invoke_reflection_editor_committed();
        harness.driver.advance_time(0);
        match harness.engine.drain().as_slice() {
            [
                StateCommand::UpdateReflection {
                    id,
                    text: None,
                    mood: Some(None),
                    energy: Some(Some(5)),
                    flags_add,
                    flags_remove,
                },
            ] => {
                assert_eq!(*id, entry_id);
                assert!(flags_add.is_empty() && flags_remove.is_empty());
            }
            other => {
                panic!("expected UpdateReflection with cleared mood and energy=5, got {other:?}")
            }
        }

        // Cancel escape closes editor without dispatching.
        harness.handle.window().invoke_reflection_row_activated(0);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_reflection_editor_open());
        harness
            .handle
            .window()
            .invoke_reflection_editor_mood_edited("1".into());
        harness.driver.advance_time(0);
        harness.handle.window().invoke_reflection_editor_cancelled();
        harness.driver.advance_time(0);
        assert!(!harness.handle.window().get_reflection_editor_open());
        assert!(
            harness.engine.drain().is_empty(),
            "cancel closes editor without dispatching"
        );
    });
}
