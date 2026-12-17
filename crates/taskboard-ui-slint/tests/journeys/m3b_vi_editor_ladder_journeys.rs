// SPDX-License-Identifier: AGPL-3.0-only

//! The M3b vi editor ladder's journeys (#691; UX journey plan
//! `.artifacts/plans/2026-12-04-m3b-vi-editor-ladder-ux-plan.md`,
//! R-1(a)/R-2(a)/R-3 2026-12-04): inside the armed description editor
//! the vi preset's shipped ladder — `h l j k 0 $ x i` — actually
//! drives the buffer after Escape arms editor-Normal, the second
//! Escape discards through the existing funnel, and every other
//! preset and flow keeps its contract. Decade band 25 (#1250
//! convention) — sampled unused.
//!
//! Typed oracles throughout: the `EditingFacts` editor focus count,
//! the `EditorScope` buffer/cursor mirror, the `TaskModel`
//! `description_edit_open` mount bit, and the drained `StateCommand`s
//! — never rendered text.

use crate::journeys_support::press_preset;
use crate::support;
use slint::ComponentHandle as _;
use slint::Model as _;
use support::driver::JourneyDriver as _;
use support::fixture;
use support::harness::Harness;
use taskboard_domain::StateCommand;
use taskboard_ui_slint::actions::ActionId;
use taskboard_ui_slint::keymap::Preset;
use taskboard_ui_slint::keymap::stroke::parse;
use taskboard_ui_slint::{EditingFacts, EditorScope, UiSettings, View};

/// The `EditingFacts` editor focus count (the armed editor's own
/// arming fact — the ladder's mount oracle).
fn editor_focus(harness: &Harness) -> i32 {
    harness
        .handle
        .window()
        .global::<EditingFacts>()
        .get_editor_focus_count()
}

/// The `EditorScope` mirror read: `(buffer, cursor byte offset)` —
/// the ladder's buffer/caret oracle (the planner journeys' shape).
fn editor_mirror(harness: &Harness) -> (String, i32) {
    let scope = harness.handle.window().global::<EditorScope>();
    let buffer = scope.get_buffer_mirror().to_string();
    let cursor = scope.get_cursor_offset();
    (buffer, cursor)
}

/// Arms the multi-line description editor over the fixture's first
/// task (the pointer affordance — preset-independent; the walk to the
/// detail rides `preset`'s own binding table) and asserts the editor
/// holds focus. Not any journey's subject — the shared setup.
fn open_description_editor(harness: &mut Harness, preset: Preset) {
    press_preset(harness, preset, ActionId::NavFocusDown);
    press_preset(harness, preset, ActionId::NavFocusDown);
    press_preset(harness, preset, ActionId::NavNextView);
    press_preset(harness, preset, ActionId::NavNextView);
    assert_eq!(
        harness.handle.window().get_current_view(),
        View::TaskDetail,
        "the fixture task owns the detail"
    );
    harness.driver.click_by_label("Edit description");
    harness.driver.advance_time(0);
    assert_eq!(
        editor_focus(harness),
        1,
        "the description editor holds focus"
    );
}

/// Mounts `state` under `preset`'s keymap + preset seed (both set —
/// a real install applies them together; the editor-Normal arm reads
/// the seed) and hands the journey body in.
fn run_editor_journey(
    state: taskboard_domain::AppState,
    preset: Preset,
    body: impl FnOnce(&mut Harness) + Send + 'static,
) {
    let settings = UiSettings {
        keymap: taskboard_ui_slint::keymap::Keymap::from_preset(preset),
        keymap_preset: preset,
        ..UiSettings::default()
    };
    support::harness::run_journey_with_settings(state, settings, move |harness| {
        body(&mut *harness);
    });
}

// ---- US-1: the vi motions in editor-Normal ---------------------------

/// US-1/S1: while inserting in the armed vi editor, the ladder letters
/// are printables the monopoly keeps with the field — they type and
/// the buffer grows (the pinned law, unchanged by the ladder's
/// reachability).
#[test]
fn us1_s1_printables_type_in_insert() {
    let (_fixture, state) = fixture::journey_state();
    run_editor_journey(state, Preset::Vi, move |harness| {
        open_description_editor(&mut *harness, Preset::Vi);
        harness.type_text("hjkl0$xi");
        harness.driver.advance_time(0);
        let (buffer, cursor) = editor_mirror(&*harness);
        assert!(buffer.ends_with("hjkl0$xi"), "every ladder letter typed");
        assert_eq!(
            editor_focus(&*harness),
            1,
            "the field kept focus the whole time"
        );
        assert!(
            usize::try_from(cursor).unwrap_or(usize::MAX) >= "hjkl0$xi".len(),
            "the caret sits after the typed strip"
        );
    });
}

/// US-1/S2: Escape inside the armed vi editor arms editor-Normal —
/// the editor stays mounted and focused, nothing dispatches, and the
/// ladder answers (`h` steps the caret back over a typed glyph while
/// the buffer stays byte-identical).
#[test]
fn us1_s2_escape_arms_editor_normal_in_vi() {
    let (_fixture, state) = fixture::journey_state();
    run_editor_journey(state, Preset::Vi, move |harness| {
        open_description_editor(&mut *harness, Preset::Vi);
        harness.type_text("ab");
        harness.driver.advance_time(0);
        harness.stroke(parse("Escape").expect("Escape"));
        harness.driver.advance_time(0);
        assert!(
            harness
                .handle
                .window()
                .get_task_model()
                .description_edit_open,
            "the first Escape arms editor-Normal, never settles"
        );
        assert_eq!(editor_focus(&*harness), 1, "the editor keeps focus");
        harness.assert_commands(&[]);

        // The ladder answers: the caret steps back, the buffer is
        // byte-identical (a motion, never an edit).
        harness.stroke(parse("h").expect("h"));
        harness.driver.advance_time(0);
        let (buffer, cursor) = editor_mirror(&*harness);
        assert!(buffer.ends_with("ab"), "the motion altered no text");
        assert_eq!(
            cursor, 1,
            "the caret stepped back one char in editor-Normal"
        );
    });
}

/// US-1/S3 (AC-1): from a typed position, `h` and `l` each move the
/// caret exactly one character and the buffer is untouched.
#[test]
fn us1_s3_ladder_motions_move_the_caret() {
    let (_fixture, state) = fixture::journey_state();
    run_editor_journey(state, Preset::Vi, move |harness| {
        open_description_editor(&mut *harness, Preset::Vi);
        harness.type_text("abc");
        harness.driver.advance_time(0);
        harness.stroke(parse("Escape").expect("Escape"));
        harness.driver.advance_time(0);
        let (_, end) = editor_mirror(&*harness);
        assert_eq!(end, 3, "the caret sits after the typed strip");

        harness.stroke(parse("h").expect("h"));
        harness.driver.advance_time(0);
        assert_eq!(editor_mirror(&*harness).1, 2, "h moved one char back");
        harness.stroke(parse("h").expect("h"));
        harness.driver.advance_time(0);
        assert_eq!(editor_mirror(&*harness).1, 1, "h moved one char back");
        harness.stroke(parse("l").expect("l"));
        harness.driver.advance_time(0);
        assert_eq!(editor_mirror(&*harness).1, 2, "l moved one char forward");
        assert!(
            editor_mirror(&*harness).0.ends_with("abc"),
            "the motions altered no text"
        );
    });
}

/// US-1/S4 (AC-2): `j`/`k`/`0`/`$` land per the documented
/// logical-line law — `0`/`$` clamp to the current logical line's
/// edges, `j`/`k` move whole logical lines keeping the column.
#[test]
fn us1_s4_line_motions_land_logical() {
    let (_fixture, state) = fixture::journey_state();
    run_editor_journey(state, Preset::Vi, move |harness| {
        open_description_editor(&mut *harness, Preset::Vi);
        // Two logical lines: "ab" + a native newline (the field's own
        // Return while inserting) + "cd".
        harness.type_text("ab");
        harness.stroke(parse("Return").expect("Return"));
        harness.type_text("cd");
        harness.driver.advance_time(0);
        harness.stroke(parse("Escape").expect("Escape"));
        harness.driver.advance_time(0);
        let (buffer, end) = editor_mirror(&*harness);
        assert_eq!(buffer, "ab\ncd", "the newline landed natively");
        assert_eq!(end, 5, "the caret sits after cd (line 2, column 2)");

        harness.stroke(parse("k").expect("k"));
        harness.driver.advance_time(0);
        assert_eq!(
            editor_mirror(&*harness).1,
            2,
            "k moved up keeping the column"
        );
        harness.stroke(parse("j").expect("j"));
        harness.driver.advance_time(0);
        assert_eq!(
            editor_mirror(&*harness).1,
            5,
            "j moved down keeping the column (clamped to the line end)"
        );
        harness.stroke(parse("0").expect("0"));
        harness.driver.advance_time(0);
        assert_eq!(
            editor_mirror(&*harness).1,
            3,
            "0 clamps to the second line's start"
        );
        harness.stroke(parse("$").expect("$"));
        harness.driver.advance_time(0);
        assert_eq!(editor_mirror(&*harness).1, 5, "$ holds the line end");
        assert_eq!(
            editor_mirror(&*harness).0,
            "ab\ncd",
            "the line motions altered no text"
        );
    });
}

// ---- US-2: x and i ----------------------------------------------------

/// US-2/S1 (AC-1): `x` deletes the character at the caret through the
/// command seam's replacement text.
#[test]
fn us2_s1_x_deletes_forward_in_normal() {
    let (_fixture, state) = fixture::journey_state();
    run_editor_journey(state, Preset::Vi, move |harness| {
        open_description_editor(&mut *harness, Preset::Vi);
        harness.type_text("abc");
        harness.driver.advance_time(0);
        harness.stroke(parse("Escape").expect("Escape"));
        harness.driver.advance_time(0);
        harness.stroke(parse("h").expect("h"));
        harness.driver.advance_time(0);
        assert_eq!(editor_mirror(&*harness).1, 2, "the caret sits on c");

        harness.stroke(parse("x").expect("x"));
        harness.driver.advance_time(0);
        let (buffer, cursor) = editor_mirror(&*harness);
        assert_eq!(buffer, "ab", "x deleted the character at the caret");
        assert_eq!(cursor, 2, "the caret holds its offset");
    });
}

/// US-2/S2 (AC-2): `i` returns the mode to Insert and bare printables
/// type again (the monopoly re-engaged — the `EnterInsert` half's flip).
#[test]
fn us2_s2_i_returns_to_insert_and_printables_type() {
    let (_fixture, state) = fixture::journey_state();
    run_editor_journey(state, Preset::Vi, move |harness| {
        open_description_editor(&mut *harness, Preset::Vi);
        harness.type_text("ab");
        harness.stroke(parse("Escape").expect("Escape"));
        harness.driver.advance_time(0);

        harness.stroke(parse("i").expect("i"));
        harness.driver.advance_time(0);
        assert!(
            harness
                .handle
                .window()
                .get_task_model()
                .description_edit_open,
            "the editor stays mounted across the re-insert"
        );
        harness.type_text("c");
        harness.driver.advance_time(0);
        let (buffer, _) = editor_mirror(&*harness);
        assert_eq!(
            buffer, "abc",
            "the printable typed again after i (the monopoly re-engaged)"
        );
    });
}

// ---- US-3: discard from editor-Normal ---------------------------------

/// US-3/S1 (AC-1): a second Escape — the one from editor-Normal —
/// settles the flow through the existing `SetMode(Normal)` arm with
/// zero commands dispatched and the editor unmounted.
#[test]
fn us3_s1_second_escape_discards_with_zero_commands() {
    let (_fixture, state) = fixture::journey_state();
    run_editor_journey(state, Preset::Vi, move |harness| {
        open_description_editor(&mut *harness, Preset::Vi);
        harness.type_text("half-edited");
        harness.driver.advance_time(0);
        harness.stroke(parse("Escape").expect("Escape"));
        harness.driver.advance_time(0);
        assert!(
            harness
                .handle
                .window()
                .get_task_model()
                .description_edit_open,
            "the first Escape armed editor-Normal"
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
            "the second Escape discarded with zero commands"
        );
    });
}

// ---- US-4: commit from editor-Normal ----------------------------------

/// US-4/S1 (AC-1): the commit funnel stays reachable from
/// editor-Normal — the mask binds no commit row, so the commit-shaped
/// stroke yields to the focused field and rides the description
/// funnel (`UpdateTask` with the buffer verbatim; the commit seam is
/// mode-blind, exactly as from Insert).
///
/// Recorded deviation (stage-2 report, question Q1): the UX plan's
/// US-4 names plain Return, but the field's D-MLE-6 key grammar
/// (multi-line-editor.slint:20-24) makes plain Return a native
/// newline in every mode — the field's `accepted` funnel is
/// Shift+Return (≡ the checkmark). The design's "NO Return row" holds
/// verbatim; this journey pins the funnel's reachability through the
/// seam the field actually exposes. (Renamed 2026-12-12 per the
/// #1858 ruling's dispatch: the old name hid the Shift+Return
/// spelling the plan's §6 nomination now carries verbatim.)
#[test]
fn us4_s1_shift_return_from_normal_commits_the_description() {
    let (_fixture, state) = fixture::journey_state();
    run_editor_journey(state, Preset::Vi, move |harness| {
        open_description_editor(&mut *harness, Preset::Vi);
        harness.type_text("from normal");
        harness.driver.advance_time(0);
        harness.stroke(parse("Escape").expect("Escape"));
        harness.driver.advance_time(0);
        assert!(
            harness
                .handle
                .window()
                .get_task_model()
                .description_edit_open,
            "editor-Normal armed"
        );

        harness.stroke(parse("Shift+Return").expect("Shift+Return"));
        harness.driver.advance_time(0);
        match harness.engine.drain().as_slice() {
            [StateCommand::UpdateTask { changes, .. }] => assert_eq!(
                changes.description.as_deref(),
                Some("from normal"),
                "the buffer committed verbatim through the funnel"
            ),
            other => panic!("the commit reached the boundary, got {other:?}"),
        }
        assert!(
            !harness
                .handle
                .window()
                .get_task_model()
                .description_edit_open,
            "the editor unmounted after the commit"
        );
    });
}

// ---- US-6: the non-ladder strokes are inert in editor-Normal ----------
// (the #1858 printable ruling and the #1862 deletion-keys ruling, both
// 2026-12-12 option (a) — post-date the UX journey plan; recorded here
// as the rulings' journey evidence. Step ids us6_s1/us6_s2 are dated
// post-plan additions, nominated in the UX plan §8.)

/// US-6/S1 (the #1858 ruling): in editor-Normal a printable that is
/// not one of the ladder commands is consumed and does nothing — it
/// never reaches the focused field, the buffer stays byte-identical,
/// nothing dispatches, and the editor stays mounted and focused.
/// The strip is the ruling's evidence set: `q z u d` (the issue's
/// leak report), `dd` (two inert strokes — no command sequence
/// exists), and `w`. Normal held throughout is proven behaviourally:
/// the ladder still answers afterwards (`h` moves the caret — in
/// Insert `h` would TYPE, growing the buffer instead). The harness
/// runs notification-free, so the strokes exercise the ruling's
/// consume — the notification fallback's claim (#1857) is upstream of
/// it and untouched.
#[test]
fn us6_s1_non_ladder_printables_stay_inert_in_normal() {
    let (_fixture, state) = fixture::journey_state();
    run_editor_journey(state, Preset::Vi, move |harness| {
        open_description_editor(&mut *harness, Preset::Vi);
        harness.type_text("ab");
        harness.driver.advance_time(0);
        harness.stroke(parse("Escape").expect("Escape"));
        harness.driver.advance_time(0);
        assert!(
            harness
                .handle
                .window()
                .get_task_model()
                .description_edit_open,
            "editor-Normal armed"
        );
        let (buffer, cursor) = editor_mirror(&*harness);
        assert_eq!((buffer.as_str(), cursor), ("ab", 2), "the resting facts");

        for spelling in ["q", "z", "u", "d", "d", "w"] {
            harness.stroke(parse(spelling).expect(spelling));
            harness.driver.advance_time(0);
            assert!(
                harness
                    .handle
                    .window()
                    .get_task_model()
                    .description_edit_open,
                "{spelling}: no discard — editor-Normal holds"
            );
            assert_eq!(
                editor_focus(&*harness),
                1,
                "{spelling}: the editor keeps focus"
            );
            let (buffer, cursor) = editor_mirror(&*harness);
            assert_eq!(
                (buffer.as_str(), cursor),
                ("ab", 2),
                "{spelling}: consumed inert — the buffer is byte-identical"
            );
            harness.assert_commands(&[]);
        }

        harness.stroke(parse("h").expect("h"));
        harness.driver.advance_time(0);
        let (buffer, cursor) = editor_mirror(&*harness);
        assert_eq!(cursor, 1, "the ladder still answers — Normal held");
        assert_eq!(buffer, "ab", "the motion altered no text");
    });
}

/// US-6/S2 (the #1862 ruling, 2026-12-12, option (a)): in
/// editor-Normal Backspace and Delete are consumed and do nothing —
/// the buffer and the caret stay byte-identical, nothing dispatches,
/// and the editor stays mounted and focused. The caret sits
/// mid-buffer so both deletions would bite if delivered: Backspace
/// would erase left of the caret (`abcd` → `acd`), Delete at it
/// (`abcd` → `abd`). Normal held throughout is proven behaviourally:
/// the ladder still answers afterwards (`h` moves the caret — in
/// Insert `h` would TYPE, growing the buffer instead). Shift+Delete
/// is distinct from Delete here (named keys carry the raw shift bit)
/// and inert by the same predicate — its row lives in the truth
/// table, not a second journey (one behavior, one test).
#[test]
fn us6_s2_backspace_and_delete_stay_inert_in_normal() {
    let (_fixture, state) = fixture::journey_state();
    run_editor_journey(state, Preset::Vi, move |harness| {
        open_description_editor(&mut *harness, Preset::Vi);
        harness.type_text("abcd");
        harness.driver.advance_time(0);
        harness.stroke(parse("Escape").expect("Escape"));
        harness.driver.advance_time(0);
        harness.stroke(parse("h").expect("h"));
        harness.driver.advance_time(0);
        harness.stroke(parse("h").expect("h"));
        harness.driver.advance_time(0);
        assert!(
            harness
                .handle
                .window()
                .get_task_model()
                .description_edit_open,
            "editor-Normal armed"
        );
        let (buffer, cursor) = editor_mirror(&*harness);
        assert_eq!(
            (buffer.as_str(), cursor),
            ("abcd", 2),
            "the caret sits mid-buffer (between b and c)"
        );

        for spelling in ["Backspace", "Delete"] {
            harness.stroke(parse(spelling).expect(spelling));
            harness.driver.advance_time(0);
            assert!(
                harness
                    .handle
                    .window()
                    .get_task_model()
                    .description_edit_open,
                "{spelling}: no discard — editor-Normal holds"
            );
            assert_eq!(
                editor_focus(&*harness),
                1,
                "{spelling}: the editor keeps focus"
            );
            let (buffer, cursor) = editor_mirror(&*harness);
            assert_eq!(
                (buffer.as_str(), cursor),
                ("abcd", 2),
                "{spelling}: consumed inert — buffer and caret byte-identical"
            );
            harness.assert_commands(&[]);
        }

        harness.stroke(parse("h").expect("h"));
        harness.driver.advance_time(0);
        let (buffer, cursor) = editor_mirror(&*harness);
        assert_eq!(cursor, 1, "the ladder still answers — Normal held");
        assert_eq!(buffer, "abcd", "the motion altered no text");
    });
}

// ---- US-5: the other presets and flows keep their contracts -----------

/// US-5/S1 (AC-1): under Standard and Emacs the armed description
/// editor keeps today's one-Escape discard (the editor-Normal arm is
/// vi-only — the ruled carve).
#[test]
fn us5_s1_standard_and_emacs_escape_discard_today_style() {
    for preset in [Preset::Standard, Preset::Emacs] {
        let (_fixture, state) = fixture::journey_state();
        run_editor_journey(state, preset, move |harness| {
            open_description_editor(&mut *harness, preset);
            harness.type_text("half");
            harness.driver.advance_time(0);
            harness.stroke(parse("Escape").expect("Escape"));
            harness.driver.advance_time(0);
            harness.assert_commands(&[]);
            assert!(
                !harness
                    .handle
                    .window()
                    .get_task_model()
                    .description_edit_open,
                "{preset:?}: one Escape still discards today-style"
            );
        });
    }
}

/// US-5/S2 (AC-2): the emacs editor table's chords stay reachable in
/// Insert (today's behavior, kept) — `Ctrl+b` moves the caret while
/// the buffer stays byte-identical.
#[test]
fn us5_s2_emacs_chords_stay_reachable_in_insert() {
    let (_fixture, state) = fixture::journey_state();
    run_editor_journey(state, Preset::Emacs, move |harness| {
        open_description_editor(&mut *harness, Preset::Emacs);
        harness.type_text("abc");
        harness.driver.advance_time(0);
        let (_, end) = editor_mirror(&*harness);
        assert_eq!(end, 3, "the caret sits after the typed strip");

        harness.stroke(parse("Ctrl+b").expect("C-b"));
        harness.driver.advance_time(0);
        let (buffer, cursor) = editor_mirror(&*harness);
        assert_eq!(cursor, 2, "the emacs chord moved the caret in Insert");
        assert!(buffer.ends_with("abc"), "the chord altered no text");
    });
}

/// US-5/S3 (AC-1's flow half): outside `Flow::EditDescription` the
/// editor-Normal arm does not fire — the vi create row's Escape keeps
/// today's one-Escape settle with zero commands.
#[test]
fn us5_s3_other_flows_keep_their_escape_contract() {
    let (_fixture, state) = fixture::journey_state();
    run_editor_journey(state, Preset::Vi, move |harness| {
        // The Board's focused stack: `o` opens the create row (the
        // insert intent's create path).
        press_preset(&mut *harness, Preset::Vi, ActionId::NavFocusDown);
        press_preset(&mut *harness, Preset::Vi, ActionId::TaskCreate);
        harness.driver.advance_time(0);
        let create_open = |harness: &Harness| {
            harness
                .handle
                .window()
                .get_board_model()
                .stacks
                .row_data(0)
                .expect("column")
                .create_open
        };
        assert!(create_open(&*harness), "the create row opened");

        harness.type_text("draft");
        harness.driver.advance_time(0);
        harness.stroke(parse("Escape").expect("Escape"));
        harness.driver.advance_time(0);
        harness.assert_commands(&[]);
        assert!(
            !create_open(&*harness),
            "one Escape settled the create row today-style"
        );
    });
}

// ---- The notification fallback defers to the mask head ---------------
// (Decision 26.10, issue #1857, operator ruling 2026-12-16 — option A:
// the D-N1 grammar's fallback arming defers to mask-headed chains —
// a modal mask head on the visible chain silences it, so the vi
// editor-Normal mask's totality claim ("everything else: unhandled →
// starved") holds again. A key-routing behaviour correction, not a
// capability — no UX journey plan; the fixture is this file's
// editor-Normal shape over the notification harness's one delivered
// task notification.)

/// The editor-Normal + notifications journey: the ladder fixture with
/// one delivered task notification, so the ambient fallback has a row
/// to claim. The due stamp only feeds the delivery posture — every
/// assertion below is a typed fact (drained commands, the walk
/// selection, the editor mirror), never clock-derived text.
fn run_editor_journey_with_notifications(body: impl FnOnce(&mut Harness) + Send + 'static) {
    let (fixture, mut state) = fixture::journey_state();
    let due = chrono::Utc::now() - chrono::TimeDelta::minutes(5);
    fixture::deliver_task_notification(&mut state, fixture.task1, due);
    run_editor_journey(state, Preset::Vi, body);
}

/// The fallback defers to the editor-Normal mask (Decision 26.10,
/// #1857). The polarity twin comes first (the `us6_s1` posture — the
/// settings stage, no mask head on the chain, Down dead): the walk
/// stroke arms the surface and pre-selects row 0 exactly as the
/// ambient fallback always has, and the engaged context's own Escape
/// close disarms it again. Then the deferral legs, at editor-Normal
/// with rows present: the walk pair is DELIVERED to the resting
/// field (the caret walks the lines; the selection stays
/// disengaged), the seven verb letters starve into the #1858 inert
/// consume (nothing dispatches, the buffer is byte-identical), and
/// the ladder still answers (`h` steps the caret — Normal held
/// throughout). Typed outcomes throughout: the drained boundary, the
/// walk-selection fact, the editor mirror — never rendered text.
#[test]
fn the_notification_fallback_defers_to_the_editor_normal_mask() {
    run_editor_journey_with_notifications(move |harness| {
        // The polarity twin (the us6_s1 posture: the settings stage,
        // where no mask heads the chain and Down is dead): the
        // fallback claims the walk stroke — it arms and pre-selects
        // row 0. Under vi the verb letters are NOT this polarity's
        // strokes: on view chains `d` is the resolver's own pending
        // prefix (`dd` delete, `gd` board-delete — a prior claim the
        // Pending arm consumes before the fallback ever runs), so the
        // walk pair is the honest unmasked-chain evidence.
        press_preset(&mut *harness, Preset::Vi, ActionId::AppSettings);
        harness.driver.advance_time(0);
        harness.stroke(parse("Down").expect("Down"));
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_notification_selected(),
            0,
            "unmasked, the fallback arms and pre-selects"
        );
        // The surface's own engagement arm: Escape closes and
        // disarms (nothing dispatched — the us6_s3 posture), then
        // the settings close returns to the board for the editor
        // legs.
        harness.stroke(parse("Escape").expect("Escape"));
        harness.driver.advance_time(0);
        harness.assert_commands(&[]);
        assert_eq!(
            harness.handle.window().get_notification_selected(),
            -1,
            "the surface disengaged again"
        );
        press_preset(&mut *harness, Preset::Vi, ActionId::AppSettings);
        harness.driver.advance_time(0);

        // The window is sized UP from the 1024x640 default before the
        // walk: the mounted notification panel consumes viewport
        // height, and at the default fit the detail's page scrolls —
        // the description row falls below the Flickable's clip, where
        // the a11y traversal cannot reach it (clipped items are
        // skipped, so no labelled element survives to click). At the
        // taller fit the viewport absorbs the panel and every walked
        // row stays inside the clip.
        harness.driver.set_window_size(1024, 1000);
        harness.driver.advance_time(0);
        open_description_editor(&mut *harness, Preset::Vi);
        harness.type_text("ab");
        harness.stroke(parse("Return").expect("Return"));
        harness.type_text("cd");
        harness.driver.advance_time(0);
        harness.stroke(parse("Escape").expect("Escape"));
        harness.driver.advance_time(0);
        assert!(
            harness
                .handle
                .window()
                .get_task_model()
                .description_edit_open,
            "editor-Normal armed"
        );
        assert_eq!(editor_mirror(&*harness).1, 5, "the caret sits after cd");

        // The walk pair: delivered to the field (the caret walks the
        // logical lines — the us1_s4 geometry's twin), never the
        // notification walk.
        harness.stroke(parse("Up").expect("Up"));
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_notification_selected(),
            -1,
            "Up never arms the walk under the mask"
        );
        assert_eq!(
            editor_mirror(&*harness).1,
            2,
            "Up walked the caret up a line"
        );
        harness.stroke(parse("Down").expect("Down"));
        harness.driver.advance_time(0);
        assert_eq!(
            harness.handle.window().get_notification_selected(),
            -1,
            "Down never arms the walk under the mask"
        );
        assert_eq!(
            editor_mirror(&*harness).1,
            5,
            "Down walked the caret back down"
        );

        // The verb letters: the mask starves them and the #1858
        // consume answers — consumed inert, nothing dispatches, the
        // grammar never arms.
        for spelling in ["d", "e", "s", "m", "c", "t", "o"] {
            harness.stroke(parse(spelling).expect(spelling));
            harness.driver.advance_time(0);
            assert!(
                harness
                    .handle
                    .window()
                    .get_task_model()
                    .description_edit_open,
                "{spelling}: editor-Normal holds"
            );
            assert_eq!(
                editor_focus(&*harness),
                1,
                "{spelling}: the editor keeps focus"
            );
            assert_eq!(
                harness.handle.window().get_notification_selected(),
                -1,
                "{spelling}: the grammar never armed"
            );
            assert_eq!(
                editor_mirror(&*harness),
                ("ab\ncd".to_string(), 5),
                "{spelling}: consumed inert — buffer and caret byte-identical"
            );
            harness.assert_commands(&[]);
        }

        // The ladder still answers — Normal held throughout (in
        // Insert the `h` would TYPE, growing the buffer instead).
        harness.stroke(parse("h").expect("h"));
        harness.driver.advance_time(0);
        assert_eq!(
            editor_mirror(&*harness).1,
            4,
            "the editor table still claims the strip"
        );
    });
}
