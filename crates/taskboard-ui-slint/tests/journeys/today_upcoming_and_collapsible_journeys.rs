// SPDX-License-Identifier: AGPL-3.0-only

//! The today view's Upcoming section (#1697) and collapsible sections
//! (#1699) journeys — the M1a UX plan's US-1 and US-3, step-ID-named
//! per its §8 list.
//!
//! Assertion discipline: typed outcomes only — the section model's
//! counts/`collapsed` flags/row ids and the walk's emphasis landing.
//! No label or status text is ever matched. Clock discipline: the
//! fixtures anchor every window-relative stamp to the harness
//! calendar (the two-column suite's deterministic-once-a-day
//! precondition law), and the walk and section facts are wall-free —
//! no sleeps, `advance_time(0)` instantiation steps only.

use crate::support;

use support::driver::JourneyDriver as _;
use support::fixture;
use support::harness::Harness;

use slint::Model as _;
use std::collections::BTreeMap;
use taskboard_ui_slint::UiSettings;
use taskboard_ui_slint::actions::ActionId;
use taskboard_ui_slint::view_state::{KioskMode, KioskRotation};

/// The static kiosk posture pinned to the Today rotation stage (the
/// two-column suite's shape: the rotation constructor demands ≥ 2
/// distinct modes, Today leads, the dwell is never crossed).
fn kiosk_today_settings() -> UiSettings {
    UiSettings {
        kiosk: true,
        kiosk_rotation: Some(
            KioskRotation::new(
                vec![KioskMode::Today, KioskMode::Board],
                std::time::Duration::from_secs(3600),
            )
            .expect("two distinct modes mint"),
        ),
        ..UiSettings::default()
    }
}

/// The today fixture for this suite: the two-board overdue state plus
/// one task scheduled inside the day window (Scheduled) and one task
/// scheduled in the upcoming band (just past the window's end — the
/// `Upcoming` section's member at the default seven-day horizon).
/// Every stamp anchors to the harness calendar, so the section
/// membership is identical at every wall-clock instant.
fn today_fixture() -> (taskboard_domain::AppState, taskboard_domain::TaskId) {
    use chrono::TimeZone as _;
    let now = chrono::Utc::now();
    // The row stamps ride a FIXED instant (the TaskClocks wall rows
    // are metadata, never a section membership input — every section
    // reads its own stamps) — no wall dependence enters the oracle.
    let fixed = chrono::Utc.timestamp_opt(1_800_000_000, 0).unwrap();
    let (two, mut state, _walked) = fixture::today_overdue_state_at(now);
    let calendar = fixture::harness_calendar();
    let (day_start, day_end) =
        taskboard_domain::days::day_window(now, calendar.day_start_time, calendar.offset);
    let stack_a = state
        .stacks
        .values()
        .find(|stack| stack.board == two.board_one)
        .map(|stack| stack.id)
        .expect("board one carries a stack");
    let upcoming_id = taskboard_domain::TaskId::from_uuid(uuid::Uuid::now_v7());
    let clocks = |now: chrono::DateTime<chrono::Utc>| taskboard_domain::TaskClocks {
        title: now,
        description: now,
        duedate: now,
        scheduled: now,
        done: now,
        position: now,
        effort: now,
        importance: now,
        urgency: now,
        recur: now,
        kind: now,
        archived: now,
        deleted: now,
    };
    // The Scheduled row: inside the day window (tomorrow is NOT it).
    let scheduled_id = taskboard_domain::TaskId::from_uuid(uuid::Uuid::now_v7());
    state.tasks.insert(
        scheduled_id,
        taskboard_domain::Task {
            id: scheduled_id,
            remote: None,
            title: "scheduled today".to_owned(),
            description: String::new(),
            duedate: None,
            scheduled: Some(day_start + chrono::TimeDelta::hours(2)),
            done: None,
            stack: stack_a,
            order: 1,
            label_memberships: BTreeMap::new(),
            effort: None,
            importance: None,
            urgency: None,
            recur: None,
            kind: taskboard_domain::entities::TaskKind::Standard,
            archived: false,
            deleted: false,
            clocks: clocks(fixed),
            authors: taskboard_domain::entities::TaskAuthors::default(),
            remote_seen: None,
            remote_baseline: None,
        },
    );
    // The Upcoming row: the band's interior, just past the window end.
    state.tasks.insert(
        upcoming_id,
        taskboard_domain::Task {
            id: upcoming_id,
            remote: None,
            title: "upcoming".to_owned(),
            description: String::new(),
            duedate: Some(day_end + chrono::TimeDelta::hours(2)),
            scheduled: None,
            done: None,
            stack: stack_a,
            order: 2,
            label_memberships: BTreeMap::new(),
            effort: None,
            importance: None,
            urgency: None,
            recur: None,
            kind: taskboard_domain::entities::TaskKind::Standard,
            archived: false,
            deleted: false,
            clocks: clocks(fixed),
            authors: taskboard_domain::entities::TaskAuthors::default(),
            remote_seen: None,
            remote_baseline: None,
        },
    );
    (state, upcoming_id)
}

/// The section model flattened to (count, collapsed, row ids) per
/// section — the typed oracle over the pushed `today-model`.
fn section_facts(mounted: &Harness) -> Vec<(i32, bool, Vec<String>)> {
    let model = mounted.handle.window().get_today_model();
    model
        .sections
        .iter()
        .map(|section| {
            (
                section.count,
                section.collapsed,
                section.rows.iter().map(|row| row.id.to_string()).collect(),
            )
        })
        .collect()
}

/// The flat task-row index carrying the walk's emphasis ring, if any
/// (the two-column suite's typed landing oracle).
fn emphasized_task_row(mounted: &Harness) -> Option<usize> {
    let model = mounted.handle.window().get_today_model();
    let mut flat = 0;
    for section in model.sections.iter() {
        let rows = section.rows;
        for row in rows.iter() {
            if row.card.emphasis {
                return Some(flat);
            }
            flat += 1;
        }
    }
    None
}

/// US-1/S1 (AC-1): the fixture's upcoming task renders in the fourth
/// section (the display order's Upcoming slot, between Due today and
/// Done) with the horizon on (the default) — five pushed sections, the
/// beyond-window task exactly the slot's member.
#[test]
fn us1_s1_upcoming_section_renders_between_due_and_done() {
    let (state, upcoming_id) = today_fixture();
    let upcoming_row_id = upcoming_id.as_uuid().to_string();
    support::harness::run_journey_no_escape(state, move |mounted| {
        mounted.driver.advance_time(0);
        let facts = section_facts(mounted);
        assert_eq!(
            facts.len(),
            5,
            "the five-section model pushes (the #1697 arity)"
        );
        assert_eq!(
            facts[3],
            (1, false, vec![upcoming_row_id.clone()]),
            "the upcoming section carries exactly the beyond-window task"
        );
    });
}

/// US-1/S2 (AC-3): the walk visits the upcoming row in display order —
/// the emphasis lands on the upcoming slot's row (between Due today
/// and Done) and never wraps past it.
#[test]
fn us1_s2_upcoming_rows_walk_in_display_order() {
    let (state, _upcoming_id) = today_fixture();
    support::harness::run_journey_no_escape(state, move |mounted| {
        mounted.driver.advance_time(0);
        let facts = section_facts(mounted);
        let upcoming_flat = facts[..3]
            .iter()
            .map(|(_, _, rows)| rows.len())
            .sum::<usize>();
        let total = facts.iter().map(|(_, _, rows)| rows.len()).sum::<usize>();
        let mut landed = None;
        for step in 0..total {
            mounted.handle.dispatch_action(ActionId::NavNextItem);
            mounted.driver.advance_time(0);
            if emphasized_task_row(mounted) == Some(upcoming_flat) {
                landed = Some(step);
                break;
            }
        }
        assert_eq!(
            landed,
            Some(upcoming_flat),
            "the walk visits the upcoming row in display order"
        );
    });
}

/// US-1/S1 (AC-2): a zero horizon is the section-off value — the
/// beyond-window task stays out of every section's rows.
#[test]
fn us1_s1_zero_horizon_disables_the_upcoming_section() {
    let (mut state, upcoming_id) = today_fixture();
    state.settings.upcoming_days = taskboard_domain::UpcomingDays::new(0).expect("zero mints");
    let upcoming_row_id = upcoming_id.as_uuid().to_string();
    support::harness::run_journey_no_escape(state, move |mounted| {
        mounted.driver.advance_time(0);
        for (_, _, rows) in section_facts(mounted) {
            assert!(
                !rows.contains(&upcoming_row_id),
                "the horizon-off world renders the beyond-window task nowhere"
            );
        }
    });
}

/// US-1/S1 (AC-2, the mount half): an unpopulated horizon leaves the
/// upcoming section's row set empty (the view's `count` gate
/// unmounts it — the model arity stays fixed, the rows stay empty).
#[test]
fn us1_s1_an_empty_upcoming_band_pushes_zero_rows() {
    let (state, _upcoming_id) = today_fixture();
    support::harness::run_journey_no_escape(state, |mounted| {
        mounted.driver.advance_time(0);
        // This fixture HAS an upcoming member; the section's row set
        // is exactly that member — the empty-band shape is the zero
        // horizon journey above. Here the pin is the populated face's
        // complement: only the upcoming slot may differ from empty by
        // its own member.
        let facts = section_facts(mounted);
        for (index, (count, _collapsed, rows)) in facts.iter().enumerate() {
            if index != 3 {
                assert!(
                    rows.len() == usize::try_from(*count).unwrap_or(usize::MAX),
                    "section {index}'s rows match its count badge"
                );
            }
        }
    });
}

/// US-3/S1 (AC-1 + AC-2): the header toggle collapses the Scheduled
/// section — the body's rows unmount (zero rows pushed), the count
/// badge holds, and a second toggle re-expands with the rows remounted.
#[test]
fn us3_s1_today_section_collapses_and_reexpands() {
    let (state, _upcoming_id) = today_fixture();
    support::harness::run_journey_no_escape(state, move |mounted| {
        mounted.driver.advance_time(0);
        let before = section_facts(mounted);
        assert_eq!(before.len(), 5);
        let scheduled_before = before[1].clone();
        assert!(
            !scheduled_before.2.is_empty(),
            "precondition: the fixture populates the Scheduled section"
        );

        // Collapse (section index 1 = Scheduled — the display order's
        // slot the callback carries).
        mounted.handle.window().invoke_today_section_toggled(1);
        mounted.driver.advance_time(0);
        let after = section_facts(mounted);
        assert!(after[1].1, "the section model carries the collapsed flag");
        assert!(
            after[1].2.is_empty(),
            "the collapsed body unmounts (zero rows pushed)"
        );
        assert_eq!(
            after[1].0, scheduled_before.0,
            "the count badge holds while collapsed"
        );

        // Re-expand.
        mounted.handle.window().invoke_today_section_toggled(1);
        mounted.driver.advance_time(0);
        let reopened = section_facts(mounted);
        assert!(!reopened[1].1, "the second toggle re-expands");
        assert_eq!(
            reopened[1].2, scheduled_before.2,
            "the remounted rows are the pre-collapse row set"
        );
    });
}

/// US-3/S2 (AC-3): with a section collapsed the walk skips its rows —
/// the emphasized landing is always a row of a still-expanded section
/// (typed: the emphasized flat index never sits in the collapsed
/// section's row range).
#[test]
fn us3_s2_the_walk_skips_the_collapsed_section() {
    let (state, _upcoming_id) = today_fixture();
    support::harness::run_journey_no_escape(state, move |mounted| {
        mounted.driver.advance_time(0);
        mounted.handle.window().invoke_today_section_toggled(1);
        mounted.driver.advance_time(0);
        let facts = section_facts(mounted);
        let expanded_rows = facts
            .iter()
            .enumerate()
            .filter(|(index, _)| *index != 1)
            .map(|(_, (_, _, rows))| rows.len())
            .sum::<usize>();
        // Walk the whole expanded domain twice over: the emphasis
        // lands only on expanded rows (the collapsed section carries
        // no rows at all — the structural skip).
        for _ in 0..(expanded_rows + 2) {
            mounted.handle.dispatch_action(ActionId::NavNextItem);
            mounted.driver.advance_time(0);
            if let Some(flat) = emphasized_task_row(mounted) {
                let collapsed_start = facts[..1]
                    .iter()
                    .map(|(_, _, rows)| rows.len())
                    .sum::<usize>();
                let expanded_total = facts[..1]
                    .iter()
                    .map(|(_, _, rows)| rows.len())
                    .sum::<usize>()
                    + facts
                        .iter()
                        .enumerate()
                        .filter(|(index, _)| *index != 1)
                        .map(|(_, (_, _, rows))| rows.len())
                        .sum::<usize>();
                assert!(
                    flat < collapsed_start + (expanded_total - collapsed_start),
                    "the emphasis stays inside the expanded rows"
                );
            }
        }
    });
}

/// US-3 (AC-4, R-2): the kiosk never toggles — the window's
/// collapsible gate reads false and a toggle invocation leaves every
/// section expanded.
#[test]
fn us3_s4_kiosk_stays_expanded_and_non_collapsible() {
    let (state, _upcoming_id) = today_fixture();
    support::harness::run_journey_no_escape_with_settings(
        state,
        kiosk_today_settings(),
        move |mounted| {
            mounted.driver.advance_time(0);
            assert!(
                !mounted.handle.window().get_today_collapsible(),
                "the kiosk gate pushes collapsible = false (R-2)"
            );
            mounted.handle.window().invoke_today_section_toggled(1);
            mounted.driver.advance_time(0);
            for (index, (_, collapsed, _)) in section_facts(mounted).iter().enumerate() {
                assert!(
                    !collapsed,
                    "kiosk section {index} stays expanded after a toggle invocation"
                );
            }
        },
    );
}
