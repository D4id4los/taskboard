// SPDX-License-Identifier: AGPL-3.0-only

//! The M3b vi editor ladder journeys (M3b-3c, #691; UX journey plan
//! `2026-12-04-m3b-vi-editor-ladder-ux-plan.md`, rulings R-1(a) /
//! R-2(a) / R-3): inside the ARMED vi description editor a bare
//! Escape arms editor-Normal, the shipped ladder — `h l j k 0 $ x i`
//! — actually drives the buffer, a second Escape discards through the
//! existing `SetMode(Normal)` funnel, and every other preset and text
//! flow keeps its one-Escape contract.
//!
//! Typed oracles only: the `EditingFacts` editor focus count, the
//! `EditorScope` buffer/cursor mirror, the `KeyboardState` vi-insert
//! bit, `task-model.description-edit-open`, and the fake engine's
//! command drain — never label or message text.

use crate::journeys_support::{keyboard, press_preset};
use crate::support;
use support::driver::JourneyDriver as _;
use support::fixture;
use support::harness::Harness;

use slint::ComponentHandle as _;
use taskboard_domain::{AppState, StateCommand};
use taskboard_ui_slint::keymap::stroke;
use taskboard_ui_slint::keymap::{Keymap, Preset};
use taskboard_ui_slint::{EditingFacts, EditorScope, UiSettings};

fn parse(spelling: &str) -> taskboard_ui_slint::keymap::Stroke {
    stroke::parse(spelling).unwrap_or_else(|e| panic!("{spelling:?} parses as stroke: {e}"))
}

fn vi_settings() -> UiSettings {
    let vi = Preset::Vi;
    UiSettings {
        keymap: Keymap::from_preset(vi),
        keymap_preset: vi,
        ..UiSettings::default()
    }
}

fn preset_settings(preset: Preset) -> UiSettings {
    UiSettings {
        keymap: Keymap::from_preset(preset),
        keymap_preset: preset,
        ..UiSettings::default()
    }
}

/// The `EditingFacts` editor-scope focus count (the armed multi-line
/// editor's focus seam).
fn editor_focus(harness: &Harness) -> i32 {
    harness
        .handle
        .window()
        .global::<EditingFacts>()
        .get_editor_focus_count()
}

/// The `EditorScope` mirror read: `(buffer, cursor)` — the live
/// buffer and the caret byte offset the command arithmetic sees.
fn editor_mirror(harness: &Harness) -> (String, i32) {
    let scope = harness.handle.window().global::<EditorScope>();
    (
        scope.get_buffer_mirror().to_string(),
        scope.get_cursor_offset(),
    )
}

fn description_edit_open(harness: &Harness) -> bool {
    harness
        .handle
        .window()
        .get_task_model()
        .description_edit_open
}

fn state_with_description(description: &str) -> AppState {
    let (fx, mut state) = fixture::journey_state();
    description.clone_into(
        &mut state
            .tasks
            .get_mut(&fx.task0)
            .expect("fixture task")
            .description,
    );
    state
}

/// Arms the description editor on the fixture task (the enter-edit
/// walk is not any journey's subject): the walk lands on `TaskDetail`,
/// the description edit arms, and the editor holds focus.
fn open_description_editor(harness: &mut Harness, preset: Preset) {
    press_preset(
        harness,
        preset,
        taskboard_ui_slint::actions::ActionId::NavFocusDown,
    );
    press_preset(
        harness,
        preset,
        taskboard_ui_slint::actions::ActionId::TaskEdit,
    );
    press_preset(
        harness,
        preset,
        taskboard_ui_slint::actions::ActionId::TaskDescriptionEdit,
    );
    harness.driver.advance_time(0);
    assert_eq!(
        editor_focus(harness),
        1,
        "the description editor holds focus"
    );
}

/// Steps into editor-Normal (the ruled Insert→Normal rung) and
/// returns the mirror the motions start from.
fn enter_editor_normal(harness: &mut Harness) {
    harness.stroke(parse("Escape"));
    harness.driver.advance_time(0);
    assert!(
        description_edit_open(harness),
        "the first Escape arms editor-Normal — the editor stays mounted"
    );
    assert!(
        !keyboard(&*harness).get_vi_insert(),
        "the mode rests at Normal while the armed editor holds it"
    );
}

/// US-1/S1 — printables type in Insert: the ladder letters are
/// ordinary characters while the mode is Insert (the printable
/// monopoly keeps them with the field), and the insert echo reads.
#[test]
fn us1_s1_printables_type_in_insert() {
    let (_fx, state) = fixture::journey_state();
    support::harness::run_journey_with_settings(state, vi_settings(), move |harness| {
        open_description_editor(harness, Preset::Vi);
        harness.type_text("hjkl0$xi");
        harness.driver.advance_time(0);
        let (buffer, cursor) = editor_mirror(harness);
        assert_eq!(
            buffer, "hjkl0$xi",
            "every ladder letter typed while inserting"
        );
        assert_eq!(cursor, 8, "the caret tracks the typed text");
        assert!(
            keyboard(&*harness).get_vi_insert(),
            "the insert echo reads while typing"
        );
    });
}

/// US-1/S2 — a bare Escape arms editor-Normal (R-1(a)): the editor
/// stays mounted and focused, the mode rests at Normal (the pull
/// carve), nothing dispatches, and the buffer is untouched.
#[test]
fn us1_s2_escape_arms_editor_normal_in_vi() {
    let (_fx, state) = fixture::journey_state();
    support::harness::run_journey_with_settings(state, vi_settings(), move |harness| {
        open_description_editor(harness, Preset::Vi);
        harness.type_text("draft");
        enter_editor_normal(harness);
        let (buffer, _) = editor_mirror(harness);
        assert_eq!(buffer, "draft", "arming never touches the buffer");
        harness.assert_commands(&[]);
    });
}

/// US-1/S3 — the caret motions move the caret and never the buffer:
/// `h`/`l` step one character in editor-Normal.
#[test]
fn us1_s3_ladder_motions_move_the_caret() {
    let (_fx, state) = fixture::journey_state();
    support::harness::run_journey_with_settings(state, vi_settings(), move |harness| {
        open_description_editor(harness, Preset::Vi);
        harness.type_text("abcd");
        enter_editor_normal(harness);
        harness.stroke(parse("h"));
        harness.driver.advance_time(0);
        let (buffer, cursor) = editor_mirror(harness);
        assert_eq!((buffer.as_str(), cursor), ("abcd", 3), "h steps back one");
        harness.stroke(parse("l"));
        harness.driver.advance_time(0);
        harness.stroke(parse("l"));
        harness.driver.advance_time(0);
        let (buffer, cursor) = editor_mirror(harness);
        assert_eq!(
            (buffer.as_str(), cursor),
            ("abcd", 4),
            "l steps forward one"
        );
    });
}

/// US-1/S4 — the line motions land per the logical-line law: `k`
/// steps up a logical line, `0`/`$` hit the line ends (the documented
/// `keyscope` leniencies: logical lines, no visual wrapping).
#[test]
fn us1_s4_line_motions_land_logical() {
    let state = state_with_description("ab\ncd");
    support::harness::run_journey_with_settings(state, vi_settings(), move |harness| {
        open_description_editor(harness, Preset::Vi);
        enter_editor_normal(harness);
        // Anchor deterministically: `k` is a no-op on line 0 and steps
        // to line 0 from line 1; `0` then reads byte 0 whatever the
        // mount's initial caret was.
        harness.stroke(parse("k"));
        harness.driver.advance_time(0);
        harness.stroke(parse("0"));
        harness.driver.advance_time(0);
        let (buffer, cursor) = editor_mirror(harness);
        assert_eq!(
            (buffer.as_str(), cursor),
            ("ab\ncd", 0),
            "0 hits the line start"
        );
        harness.stroke(parse("$"));
        harness.driver.advance_time(0);
        let (_, cursor) = editor_mirror(harness);
        assert_eq!(cursor, 2, "$ hits the logical line end");
        harness.stroke(parse("j"));
        harness.driver.advance_time(0);
        let (_, cursor) = editor_mirror(harness);
        assert_eq!(cursor, 5, "j steps to the next logical line, column kept");
        harness.stroke(parse("k"));
        harness.driver.advance_time(0);
        let (_, cursor) = editor_mirror(harness);
        assert_eq!(
            cursor, 2,
            "k steps back, the column clamped to the line end"
        );
        let (buffer, _) = editor_mirror(harness);
        assert_eq!(buffer, "ab\ncd", "motions never touch the buffer");
    });
}

/// US-2/S1 — `x` deletes the character under the caret (an `x` at the
/// buffer end is the arithmetic's documented no-op, so the journey
/// steps off the end first with `h`).
#[test]
fn us2_s1_x_deletes_forward_in_normal() {
    let (_fx, state) = fixture::journey_state();
    support::harness::run_journey_with_settings(state, vi_settings(), move |harness| {
        open_description_editor(harness, Preset::Vi);
        harness.type_text("ab");
        enter_editor_normal(harness);
        harness.stroke(parse("h"));
        harness.driver.advance_time(0);
        harness.stroke(parse("x"));
        harness.driver.advance_time(0);
        let (buffer, cursor) = editor_mirror(harness);
        assert_eq!(
            (buffer.as_str(), cursor),
            ("a", 1),
            "x deletes at the caret"
        );
        harness.assert_commands(&[]);
    });
}

/// US-2/S2 — `i` returns to Insert through the ruled rung and bare
/// printables type again.
#[test]
fn us2_s2_i_returns_to_insert_and_printables_type() {
    let (_fx, state) = fixture::journey_state();
    support::harness::run_journey_with_settings(state, vi_settings(), move |harness| {
        open_description_editor(harness, Preset::Vi);
        harness.type_text("ab");
        enter_editor_normal(harness);
        harness.stroke(parse("h"));
        harness.driver.advance_time(0);
        harness.stroke(parse("x"));
        harness.driver.advance_time(0);
        harness.stroke(parse("i"));
        harness.driver.advance_time(0);
        assert!(
            keyboard(&*harness).get_vi_insert(),
            "i flips the mode back to Insert"
        );
        assert!(description_edit_open(harness), "i keeps the editor mounted");
        harness.type_text("zz");
        harness.driver.advance_time(0);
        let (buffer, _) = editor_mirror(harness);
        assert_eq!(buffer, "azz", "printables type again after i");
    });
}

/// US-3/S1 — the second Escape discards (R-2(a)): the flow settles
/// through the existing `SetMode(Normal)` funnel with zero commands
/// dispatched and the editor unmounts.
#[test]
fn us3_s1_second_escape_discards_with_zero_commands() {
    let (_fx, state) = fixture::journey_state();
    support::harness::run_journey_with_settings(state, vi_settings(), move |harness| {
        open_description_editor(harness, Preset::Vi);
        harness.type_text("half");
        enter_editor_normal(harness);
        harness.stroke(parse("Escape"));
        harness.driver.advance_time(0);
        assert!(
            !description_edit_open(harness),
            "the second Escape discards — the editor unmounts"
        );
        harness.assert_commands(&[]);
    });
}

/// US-4/S1 — commit from editor-Normal rides the field's `accepted`
/// seam (the exact description mask, the buffer verbatim) and the
/// editor unmounts.
///
/// Recorded deviation from the UX plan's W-4/US-4 wording: the plan
/// says "Return fires → commit", but the multi-line editor's own
/// grammar (D-MLE-6) makes a BARE Return a native newline — `accepted`
/// (the commit seam in BOTH modes, unchanged by this slice) is
/// Shift+Return. The slice adds no Return row to the mask (the
/// design's explicit "NO Return row"), so the commit rung from
/// editor-Normal is the same Shift+Return chord it is from Insert.
#[test]
fn us4_s1_shift_return_from_normal_commits_the_description() {
    let (_fx, state) = fixture::journey_state();
    support::harness::run_journey_with_settings(state, vi_settings(), move |harness| {
        open_description_editor(harness, Preset::Vi);
        harness.type_text("typed");
        enter_editor_normal(harness);
        harness.stroke(parse("Shift+Return"));
        harness.driver.advance_time(0);
        match harness.engine.drain().as_slice() {
            [StateCommand::UpdateTask { changes, .. }] => assert_eq!(
                changes.description.as_deref(),
                Some("typed"),
                "the commit mask carries the buffer verbatim"
            ),
            other => panic!("the commit reached the boundary, got {other:?}"),
        }
        assert!(
            !description_edit_open(harness),
            "the commit unmounts the editor"
        );
    });
}

/// US-5/S1 — standard and emacs keep their one-Escape discard: no
/// arming rung exists outside vi (R-3/R-1's negative space).
#[test]
fn us5_s1_standard_and_emacs_escape_discard_today_style() {
    for preset in [Preset::Standard, Preset::Emacs] {
        let (_fx, state) = fixture::journey_state();
        let settings = preset_settings(preset);
        support::harness::run_journey_with_settings(state, settings, move |harness| {
            open_description_editor(harness, preset);
            harness.type_text("abc");
            harness.stroke(parse("Escape"));
            harness.driver.advance_time(0);
            assert!(
                !description_edit_open(harness),
                "{preset:?}: one Escape discards today-style"
            );
            harness.assert_commands(&[]);
        });
    }
}

/// US-5/S2 — the emacs editor table's chords stay reachable in Insert
/// (today's reachability, kept): `Ctrl+b` moves the caret mid-typing.
#[test]
fn us5_s2_emacs_chords_stay_reachable_in_insert() {
    let (_fx, state) = fixture::journey_state();
    let settings = preset_settings(Preset::Emacs);
    support::harness::run_journey_with_settings(state, settings, move |harness| {
        open_description_editor(harness, Preset::Emacs);
        harness.type_text("ab");
        harness.stroke(parse("Ctrl+b"));
        harness.driver.advance_time(0);
        let (buffer, cursor) = editor_mirror(harness);
        assert_eq!((buffer.as_str(), cursor), ("ab", 1), "C-b moves the caret");
        assert!(
            description_edit_open(harness),
            "the chord never settles the flow"
        );
    });
}

/// US-5/S3 — every OTHER text flow keeps its Escape contract under vi
/// (R-3): the capture overlay's one-Escape discard is untouched — the
/// arming rung never fires outside `Flow::EditDescription`.
#[test]
fn us5_s3_other_flows_keep_their_escape_contract() {
    let (_fx, state) = fixture::journey_state();
    support::harness::run_journey_with_settings(state, vi_settings(), move |harness| {
        harness
            .handle
            .dispatch_action(taskboard_ui_slint::actions::ActionId::CaptureQuick);
        harness.driver.advance_time(0);
        assert!(harness.handle.window().get_capture_open(), "capture opened");
        harness.type_text("note");
        harness.stroke(parse("Escape"));
        harness.driver.advance_time(0);
        assert!(
            !harness.handle.window().get_capture_open(),
            "one Escape discards the capture today-style"
        );
        harness.assert_commands(&[]);
    });
}
