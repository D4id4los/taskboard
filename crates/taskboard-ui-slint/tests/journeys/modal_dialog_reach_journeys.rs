// SPDX-License-Identifier: AGPL-3.0-only

//! The modal-dialog reach journeys (#1938, plan
//! `.artifacts/plans/2026-12-22-modal-dialog-driver-reach-plan.md`
//! §4 branch (a)): the three user channels — the pointer pick, the
//! a11y default action, and the raw Return on the walked stop — DO
//! reach `AppWindow` `ModalDialogHost` content. The surface is the
//! recur editor's weekly arm (the issue's probe), mounted through the
//! sanctioned `SeriesEdit` opener over a Tuesday-ruled subject so the
//! weekly arm seeds at open.
//!
//! Two measured laws the pins carry (the chunk's diagnosis evidence):
//! - *Fresh addresses*: every channel action re-finds its element
//!   immediately before firing (the #1023 stale-remount class; the
//!   pointer spelling is `find_by_label` → the rect centre click).
//! - *The mirror law*: `recur-editor-model` is re-pushed only by
//!   `sync()` callers (the install pass, `apply_outcomes`' mode
//!   change, the menu opens, `finish_mutation` after an engine
//!   reply) — a draft toggle emits no `StateCommand`, so no reply
//!   follows and a fresh `get_recur_editor_model()` read stays at its
//!   open-time snapshot for the whole session. A draft mutation is
//!   therefore observed through its GROUND TRUTH: the outside click
//!   (the host's edit-kind accept, the `us2_s1` spelling) runs the
//!   commit funnel over the DRAFT and mints the `UpdateTask`; the
//!   minted rule's pattern is the typed oracle. (The plan §6's
//!   "fresh model bits" oracle spelling predates the mirror law this
//!   chunk measured; the m2c `us93_s2` precedent already asserted
//!   draft movement through the mint, not the mirror.)

use crate::journeys_support::tab_to;
use crate::support;

use support::driver::JourneyDriver as _;
use support::fixture;
use support::harness::Harness;

use slint::Model as _;

use taskboard_domain::{RecurPattern, StateCommand};
use taskboard_ui_slint::actions::ActionId;
use taskboard_ui_slint::keymap::stroke;

/// The probe chip: slot 2 ("Repeats on Wednesdays"), seeded OFF (the
/// rule pre-checks Tuesday only), so a delivered pick flips it ON.
const CHIP_LABEL: &str = "Repeats on Wednesdays";
const CHIP_SLOT: usize = 2;

/// Seeds the fixture task with a Tuesday-only weekly rule (the
/// `seed_daily_recur` shape): the weekly arm mounts at open (the
/// `presentation.rs` re-seed path) with the probe chip unchecked.
fn seed_weekly_recur(state: &mut taskboard_domain::AppState, task: taskboard_domain::TaskId) {
    let recur = taskboard_domain::RecurRule {
        series: taskboard_domain::ids::SeriesId::from_uuid(uuid::Uuid::from_u128(43)),
        anchor: chrono::NaiveDate::from_ymd_opt(2026, 10, 5).expect("fixture date"),
        pattern: RecurPattern::Weekly {
            interval: taskboard_domain::EveryWeeks::new(1).expect("valid interval"),
            on: taskboard_domain::WeekdaySet::new([chrono::Weekday::Tue]).expect("non-empty"),
        },
        bound: taskboard_domain::RecurBound::None,
        continued_from: None,
        paused_until: None,
        pause_span: None,
    };
    state.tasks.get_mut(&task).expect("fixture task").recur = Some(recur);
}

/// The shared staging: `TaskDetail` over the fixture task, the
/// sanctioned `SeriesEdit` opener, the weekly arm mounted with the
/// probe chip unchecked (the mount-time mirror reads are valid — the
/// open pass pushed them).
fn stage_open_weekly_editor(harness: &mut Harness) {
    harness.driver.set_window_size(1000, 900);
    harness.press(ActionId::NavFocusDown);
    harness.press(ActionId::TaskEdit);
    harness.driver.advance_time(0);
    assert_eq!(
        harness.handle.window().get_current_view(),
        taskboard_ui_slint::View::TaskDetail,
        "the fixture task owns the detail"
    );
    harness.handle.dispatch_action(ActionId::SeriesEdit);
    harness.driver.advance_time(0);
    assert!(
        harness.handle.window().get_recur_editor_open(),
        "the recur editor opened through the sanctioned opener"
    );
    let model = harness.handle.window().get_recur_editor_model();
    assert_eq!(
        model.pattern_kind, 1,
        "the weekly arm mounts at open (the rule's re-seed)"
    );
    assert_eq!(
        model.weekdays_checked.row_data(CHIP_SLOT),
        Some(false),
        "the probe chip starts unchecked"
    );
}

/// Commits through the scrim corner (the `us2_s1` spelling: the
/// host's edit-kind resolution routes the accepted seam over the
/// draft) and returns the minted rule, if any.
fn commit_and_mint(harness: &mut Harness) -> Option<taskboard_domain::RecurRule> {
    harness.driver.click_at(6.0, 6.0);
    harness.driver.advance_time(0);
    assert!(
        !harness.handle.window().get_recur_editor_open(),
        "the outside click accepted and closed the editor"
    );
    harness.engine.drain().into_iter().find_map(|command| {
        if let StateCommand::UpdateTask { changes, .. } = command {
            changes.recur.expect("the commit minted a recur change")
        } else {
            panic!("only the commit's UpdateTask rides the pick session, got {command:?}");
        }
    })
}

/// The weekly-arm pick contract: the mint is the seeded rule plus the
/// probe chip flipped ON (`weekly on tue,wed`).
fn assert_mint_carries_flipped_chip(minted: Option<&taskboard_domain::RecurRule>) {
    let pattern = minted.map(|rule| rule.pattern.clone());
    assert!(
        matches!(
            &pattern,
            Some(RecurPattern::Weekly { on, .. })
                if on.contains(chrono::Weekday::Tue) && on.contains(chrono::Weekday::Wed)
        ),
        "the mint carries the seeded Tuesday rule with the probe chip flipped on, got {:?}",
        pattern.as_ref().map(RecurPattern::text_form)
    );
}

/// The staging-contract pin: the sanctioned opener mounts the weekly
/// arm over the Tuesday rule (the mount-time model bits are the
/// open pass's own push — valid at this instant).
#[test]
fn modal_reach_journeys_open_through_the_sanctioned_opener() {
    let (fx, mut state) = fixture::golden_state();
    seed_weekly_recur(&mut state, fx.task0);
    support::harness::run_journey(state, move |harness| {
        stage_open_weekly_editor(harness);
        // The seeded Tuesday bit rode the open pass (the model's
        // open-time snapshot carries the re-seeded draft).
        let model = harness.handle.window().get_recur_editor_model();
        assert_eq!(
            model.weekdays_checked.row_data(1),
            Some(true),
            "the rule's Tuesday seeded the draft's checked mask"
        );
    });
}

/// The pointer channel: a fresh `find_by_label` address, the rect
/// centre click (the journey spelling), the draft bit moves — read
/// through the commit mint. No `StateCommand` joins the pick (the
/// draft-verb grammar, the `us93_s2` shape).
#[test]
fn modal_weekday_chip_pointer_pick_moves_the_draft() {
    let (fx, mut state) = fixture::golden_state();
    seed_weekly_recur(&mut state, fx.task0);
    support::harness::run_journey(state, move |harness| {
        stage_open_weekly_editor(harness);
        let chip = harness
            .driver
            .find_by_label(CHIP_LABEL)
            .expect("the chip is findable on the live modal");
        let position = chip.absolute_position();
        let size = chip.size();
        harness.driver.click_at(
            position.x + size.width / 2.0,
            position.y + size.height / 2.0,
        );
        harness.driver.advance_time(0);
        // The pick stayed inside the modal and dispatched nothing.
        assert!(
            harness.handle.window().get_recur_editor_open(),
            "the chip pick must not close the editor"
        );
        harness.assert_commands(&[]);
        assert_mint_carries_flipped_chip(commit_and_mint(harness).as_ref());
    });
}

/// The a11y channel: the chip's accessible default action (the
/// click-equivalence seam, §7.1) moves the draft — read through the
/// commit mint.
#[test]
fn modal_weekday_chip_a11y_default_action_moves_the_draft() {
    let (fx, mut state) = fixture::golden_state();
    seed_weekly_recur(&mut state, fx.task0);
    support::harness::run_journey(state, move |harness| {
        stage_open_weekly_editor(harness);
        harness.driver.click_by_label(CHIP_LABEL);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_recur_editor_open(),
            "the a11y pick must not close the editor"
        );
        harness.assert_commands(&[]);
        assert_mint_carries_flipped_chip(commit_and_mint(harness).as_ref());
    });
}

/// The raw-key channel: the walk lands on the chip (raw Tab strokes,
/// the `tab_to` grammar) and Return fires IN THE SAME INSTANT (no
/// clock pass between the landing and the stroke — the walk-landing
/// liveness discipline). The activation moves the draft — read
/// through the commit mint.
#[test]
fn modal_weekday_chip_raw_return_activates_the_walked_stop() {
    let (fx, mut state) = fixture::golden_state();
    seed_weekly_recur(&mut state, fx.task0);
    support::harness::run_journey(state, move |harness| {
        stage_open_weekly_editor(harness);
        tab_to(harness, CHIP_LABEL);
        let ret = stroke::parse("Return").expect("Return parses");
        harness.stroke(ret);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_recur_editor_open(),
            "the Return activation must not close the editor"
        );
        harness.assert_commands(&[]);
        assert_mint_carries_flipped_chip(commit_and_mint(harness).as_ref());
    });
}
