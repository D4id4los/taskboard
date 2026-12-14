// SPDX-License-Identifier: AGPL-3.0-only

//! The action-menu Left/Right + Space navigation journeys (#1789, UX
//! plan `2026-12-14-action-menu-arrow-nav-ux-plan.md` §4): Right (and
//! the preset-idiomatic twins) opens submenu PARENT rows only, Left
//! steps back from an open submenu with the root cursor restored and
//! is a strict no-op at the root page, Space toggles the focused
//! `Labels ▸` row in place and no-ops on every non-toggle row, kiosk
//! refuses typed, and the Palette/FocusMode chains never resolve a
//! menu arrow-nav action. Every gesture rides the real key path (raw
//! strokes through the root capture); assertions are typed
//! state/command facts at the fake-engine boundary, never text.

use crate::support;
use support::driver::JourneyDriver as _;
use support::fixture;
use support::harness::Harness;

use slint::ComponentHandle as _;
use slint::Model as _;
use taskboard_domain::{AppState, StateCommand};
use taskboard_ui_slint::KeyboardState;
use taskboard_ui_slint::UiSettings;
use taskboard_ui_slint::actions::ActionId;
use taskboard_ui_slint::keymap::Keymap;
use taskboard_ui_slint::keymap::Preset;
use taskboard_ui_slint::keymap::stroke;

/// The preset's Right-twin spellings (the Left/Space twins are
/// preset-uniform).
fn submenu_open_twins(preset: Preset) -> &'static [&'static str] {
    match preset {
        Preset::Standard => &["Right"],
        Preset::Emacs => &["Right", "Ctrl+f"],
        Preset::Vi => &["Right", "l"],
    }
}

/// The preset's Left-twin spellings.
fn level_back_twins(preset: Preset) -> &'static [&'static str] {
    match preset {
        Preset::Standard => &["Left"],
        Preset::Emacs => &["Left", "Ctrl+b"],
        Preset::Vi => &["Left", "h"],
    }
}

/// The preset's dismissal strokes (the US-2/S2 escape ladder's close
/// leg: the arrow presets close with Escape, Emacs also with Ctrl+g).
fn dismissal_strokes(preset: Preset) -> &'static [&'static str] {
    match preset {
        Preset::Emacs => &["Escape", "Ctrl+g"],
        _ => &["Escape"],
    }
}

/// The `run_journey` settings for one preset (the batch3b shape).
fn preset_settings(preset: Preset) -> UiSettings {
    UiSettings {
        keymap: Keymap::from_preset(preset),
        keymap_preset: preset,
        ..UiSettings::default()
    }
}

/// The preset's `MenuNext` spelling (the cursor walk's carrier: Emacs
/// binds C-n, Vi binds j — the arrows are the Standard vocabulary).
fn menu_next_spelling(preset: Preset) -> &'static str {
    match preset {
        Preset::Standard => "Down",
        Preset::Emacs => "Ctrl+n",
        Preset::Vi => "j",
    }
}

/// One stroke delivered through the root capture (the resolver's real
/// path), then the mock clock's handler pass.
fn stroke_key(harness: &mut Harness, spelling: &str) {
    harness.stroke(stroke::parse(spelling).expect("a preset spelling parses"));
    harness.driver.advance_time(0);
}

/// The keyboard-state global (the shell facts' window mirror).
fn ks(harness: &Harness) -> KeyboardState<'_> {
    harness.handle.window().global::<KeyboardState>()
}

fn menu_open(harness: &Harness) -> bool {
    ks(harness).get_menu_open()
}

fn selected_index(harness: &Harness) -> i32 {
    ks(harness).get_menu_selected_index()
}

/// The open submenu's parent-row index (−1 at the root page).
fn active_group(harness: &Harness) -> i32 {
    ks(harness).get_menu_active_group()
}

fn root_selected(harness: &Harness) -> i32 {
    ks(harness).get_menu_root_selected_index()
}

/// The ACTIVE page's row count (the root page mirrors into the same
/// model while no submenu holds).
fn page_len(harness: &Harness) -> usize {
    ks(harness).get_menu_submenu_entries().row_count()
}

fn page_row(harness: &Harness, index: usize) -> taskboard_ui_slint::MenuEntryModel {
    ks(harness)
        .get_menu_submenu_entries()
        .row_data(index)
        .expect("the active page's row renders")
}

/// The root page's submenu-parent row indexes (declared order).
fn parent_indexes(harness: &Harness) -> Vec<usize> {
    let entries = ks(harness).get_menu_entries();
    (0..entries.row_count())
        .filter(|i| entries.row_data(*i).is_some_and(|entry| entry.submenu))
        .collect()
}

/// Walks the root cursor onto `target` with the preset's `MenuNext`
/// strokes (wrapping forward, the `MenuNext` law).
fn cursor_onto(harness: &mut Harness, preset: Preset, target: usize) {
    let len = ks(harness).get_menu_entries().row_count();
    let start = usize::try_from(selected_index(harness)).expect("the cursor index");
    assert!(start < len && target < len, "the cursor stays on the page");
    let presses = (target + len - start) % len;
    let next = menu_next_spelling(preset);
    for _ in 0..presses {
        stroke_key(harness, next);
    }
    assert_eq!(
        selected_index(harness),
        i32::try_from(target).expect("a small index"),
        "precondition: the cursor walked onto the target row"
    );
}

/// Opens the board card context menu at `(column, row)` (the pointer
/// seam; the board walk first — the m2b helper's shape).
fn open_card_menu(harness: &mut Harness, column: i32, row: i32) {
    harness.handle.dispatch_action(ActionId::NavFocusBoard);
    harness.driver.advance_time(0);
    harness
        .handle
        .window()
        .invoke_board_task_context_requested(column, row, 300.0, 300.0);
    harness.driver.advance_time(0);
    assert!(menu_open(harness), "precondition: the context menu is open");
}

/// Walks the cursor onto `target` on the ACTIVE page (the Labels
/// page's strokes ride the same `MenuNext` machinery).
fn page_cursor_onto(harness: &mut Harness, preset: Preset, target: usize) {
    let len = page_len(harness);
    let start = usize::try_from(selected_index(harness)).expect("the cursor index");
    assert!(start < len && target < len, "the cursor stays on the page");
    let presses = (target + len - start) % len;
    let next = menu_next_spelling(preset);
    for _ in 0..presses {
        stroke_key(harness, next);
    }
    assert_eq!(
        selected_index(harness),
        i32::try_from(target).expect("a small index"),
        "precondition: the cursor walked onto the target row"
    );
}

/// Cursor-walks onto the Labels parent (the LAST parent row, the M2b
/// declaration order) and opens its page with `Right`; returns the
/// parent index.
fn open_labels_page(harness: &mut Harness, preset: Preset) -> usize {
    let parent = parent_indexes(harness)
        .last()
        .copied()
        .expect("the Labels parent renders");
    cursor_onto(harness, preset, parent);
    stroke_key(harness, "Right");
    assert_eq!(
        active_group(harness),
        i32::try_from(parent).expect("a small index"),
        "precondition: the Labels page opened"
    );
    parent
}

/// The labels fixtures' seed (the m2b roster's twin): two live labels
/// on the fixture board — `green` held by `holders`, `red` by none.
fn seed_arrow_labels(
    state: &mut AppState,
    board: taskboard_domain::BoardId,
    holders: &[taskboard_domain::TaskId],
) -> (taskboard_domain::LabelId, taskboard_domain::LabelId) {
    let (green, red) = (
        taskboard_domain::LabelId::from_uuid(uuid::Uuid::now_v7()),
        taskboard_domain::LabelId::from_uuid(uuid::Uuid::now_v7()),
    );
    let make = |id, title: &str| taskboard_domain::Label {
        id,
        remote: None,
        board,
        title: title.to_owned(),
        color: taskboard_domain::Color::new("31cc7c"),
        deleted: false,
        clocks: taskboard_domain::LabelClocks {
            title: fixture::PINNED_NOW,
            color: fixture::PINNED_NOW,
            deleted: fixture::PINNED_NOW,
        },
        authors: taskboard_domain::entities::LabelAuthors::default(),
        remote_seen: None,
    };
    state.labels.insert(green, make(green, "green"));
    state.labels.insert(red, make(red, "red"));
    for id in holders {
        if let Some(task) = state.tasks.get_mut(id) {
            task.label_memberships.insert(
                green,
                taskboard_domain::entities::MembershipState::Added {
                    at: fixture::PINNED_NOW,
                },
            );
        }
    }
    (green, red)
}

/// The context-menu fixture: the golden state with the seeded label
/// roster (`green` held by task-0), the board id, and both label ids.
fn labels_fixture() -> (
    fixture::Fixture,
    taskboard_domain::BoardId,
    taskboard_domain::LabelId,
    taskboard_domain::LabelId,
    AppState,
) {
    let (fx, mut state) = fixture::golden_state();
    let board = {
        let stack = state.stacks.get(&fx.stack_a).expect("fixture stack");
        stack.board
    };
    let (green, red) = seed_arrow_labels(&mut state, board, &[fx.task0]);
    (fx, board, green, red, state)
}

/// The focus-mode fixture: the golden state with focus enabled (the
/// toggle's dispatch arm refuses while the feature is disabled — the
/// batch3b `focus_enabled_state_bound` shape).
fn focus_enabled_fixture() -> AppState {
    let (_fx, mut state) = fixture::golden_state();
    let timing = taskboard_domain::focus::FocusTiming::try_new(
        chrono::TimeDelta::minutes(25),
        chrono::TimeDelta::minutes(5),
        chrono::TimeDelta::minutes(15),
        4,
    )
    .expect("positive timings");
    state.settings = taskboard_domain::SettingsSnapshot {
        focus_enabled: true,
        focus: Some(timing),
        ..taskboard_domain::SettingsSnapshot::default()
    };
    state
}

/// US-1/S1 (W-1, AC-1): `Right` on a hamburger group parent row
/// mounts that group's page — the parent row parks in
/// `menu_root_selected_index`, the submenu cursor resets to 0, the
/// menu stays open, and zero `StateCommand`s dispatch.
#[test]
fn us1_s1_right_opens_hamburger_submenu() {
    let (_fx, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.advance_time(0);
        harness.press(ActionId::AppMenu);
        harness.driver.advance_time(0);
        assert!(menu_open(harness), "precondition: the menu is open");
        assert_eq!(active_group(harness), -1, "precondition: the root page");

        let parent = parent_indexes(harness)
            .first()
            .copied()
            .expect("a group parent row renders");
        cursor_onto(harness, Preset::Standard, parent);
        stroke_key(harness, "Right");

        assert!(menu_open(harness), "the menu stays open");
        assert!(
            active_group(harness) >= 0,
            "the group's submenu page mounts"
        );
        assert_eq!(
            active_group(harness),
            i32::try_from(parent).expect("a small index"),
            "the mount anchors the activated parent row"
        );
        assert_eq!(
            root_selected(harness),
            i32::try_from(parent).expect("a small index"),
            "the parent row parks in the root cursor"
        );
        assert_eq!(selected_index(harness), 0, "the submenu cursor resets");
        assert!(page_len(harness) > 0, "the group's rows mount");
        assert_eq!(
            harness.engine.drain(),
            vec![],
            "pure navigation: zero StateCommands"
        );
    });
}

/// US-1/S2 (W-1, AC-2): `Right` — and the preset twins (Vi `l`,
/// Emacs `Ctrl+f`) — open the card context menu's parent rows exactly
/// like `Return` does, with zero `StateCommand`s.
#[test]
fn us1_s2_right_and_preset_twins_open_card_context_submenus() {
    for preset in [Preset::Standard, Preset::Emacs, Preset::Vi] {
        let (fx, _board, _green, _red, state) = labels_fixture();
        support::harness::run_journey_with_settings(
            state,
            preset_settings(preset),
            move |harness| {
                harness.driver.advance_time(0);
                open_card_menu(harness, 0, 0);

                // Leg A: the Labels parent opens with `Right` (bound in
                // every preset); the engine-derived page mounts.
                let _labels = open_labels_page(harness, preset);
                assert!(menu_open(harness));
                assert_eq!(page_len(harness), 2, "green + red, one per label");
                assert_eq!(selected_index(harness), 0);
                assert_eq!(harness.engine.drain(), vec![], "zero StateCommands");

                // Leg B: step back, walk to the first family parent,
                // open it with the preset's twin.
                stroke_key(harness, "Left");
                assert_eq!(active_group(harness), -1, "back at the root page");
                let family = parent_indexes(harness)
                    .first()
                    .copied()
                    .expect("a family parent renders");
                cursor_onto(harness, preset, family);
                // The preset's idiomatic twin (Standard's only carrier
                // is `Right`, already exercised by leg A).
                let twin = submenu_open_twins(preset)
                    .last()
                    .copied()
                    .expect("the preset carries a Right twin");
                stroke_key(harness, twin);
                assert!(menu_open(harness), "the twin opens the family page");
                assert_eq!(
                    active_group(harness),
                    i32::try_from(family).expect("a small index"),
                    "the twin anchors the same parent row"
                );
                assert_eq!(
                    root_selected(harness),
                    i32::try_from(family).expect("a small index")
                );
                assert_eq!(selected_index(harness), 0);
                assert!(page_len(harness) > 0, "the family's rows mount");
                assert_eq!(harness.engine.drain(), vec![]);
                let _ = fx;
            },
        );
    }
}

/// US-2/S1 (W-2, AC-1): `Left` — and the preset twins (Vi `h`, Emacs
/// `Ctrl+b`) — steps back from an open submenu to the root page with
/// the cursor restored onto the parent row, the menu staying open,
/// zero `StateCommand`s.
#[test]
fn us2_s1_left_and_preset_twins_step_back_and_restore_cursor() {
    for preset in [Preset::Standard, Preset::Emacs, Preset::Vi] {
        let (fx, _board, _green, _red, state) = labels_fixture();
        support::harness::run_journey_with_settings(
            state,
            preset_settings(preset),
            move |harness| {
                harness.driver.advance_time(0);
                open_card_menu(harness, 0, 0);
                let labels = open_labels_page(harness, preset);
                // Move the submenu cursor so the restoration is
                // observable (0 → 1).
                page_cursor_onto(harness, preset, 1);

                for twin in level_back_twins(preset) {
                    stroke_key(harness, twin);
                    assert!(menu_open(harness), "{twin}: the menu stays open");
                    assert_eq!(active_group(harness), -1, "{twin}: the root page restores");
                    assert_eq!(
                        selected_index(harness),
                        i32::try_from(labels).expect("a small index"),
                        "{twin}: the cursor lands back on the parent row"
                    );
                    assert_eq!(
                        root_selected(harness),
                        i32::try_from(labels).expect("a small index")
                    );
                    assert_eq!(harness.engine.drain(), vec![], "{twin}: zero StateCommands");
                    // Re-open for the next twin (the Labels page again).
                    cursor_onto(harness, preset, labels);
                    stroke_key(harness, "Right");
                    page_cursor_onto(harness, preset, 1);
                }
                let _ = fx;
            },
        );
    }
}

/// US-2/S2 (W-2, AC-2): `Left` (and the preset twins) at the ROOT
/// page is a strict no-op — the menu stays open, the cursor is
/// unchanged, zero commands; the dismissal strokes still close.
#[test]
fn us2_s2_left_at_root_is_noop_and_escape_still_closes() {
    for preset in [Preset::Standard, Preset::Emacs, Preset::Vi] {
        let (_fx, _board, _green, _red, state) = labels_fixture();
        support::harness::run_journey_with_settings(
            state,
            preset_settings(preset),
            move |harness| {
                harness.driver.advance_time(0);
                open_card_menu(harness, 0, 0);

                // Every Left twin at the root page: a strict no-op.
                for twin in level_back_twins(preset) {
                    stroke_key(harness, twin);
                    assert!(
                        menu_open(harness),
                        "{twin} at the root never closes the menu"
                    );
                    assert_eq!(active_group(harness), -1);
                    assert_eq!(
                        selected_index(harness),
                        0,
                        "{twin} at the root moves no cursor"
                    );
                    assert_eq!(
                        harness.engine.drain(),
                        vec![],
                        "{twin} at the root dispatches nothing"
                    );
                }

                // The dismissal grammar closes from the root.
                for close in dismissal_strokes(preset) {
                    stroke_key(harness, close);
                    assert!(!menu_open(harness), "{close} closes the menu from the root");
                    // Re-open for the next dismissal leg.
                    open_card_menu(harness, 0, 0);
                }
            },
        );
    }
}

/// US-3/S1 (W-1, AC-1): `Right` on a root LEAF row — the frequent
/// core's first row and the destructive `task.delete` pin — is a
/// strict no-op: nothing activates, the menu stays open, the cursor
/// is unchanged, zero commands.
#[test]
fn us3_s1_right_on_root_leaf_is_strict_noop() {
    let (_fx, _board, _green, _red, state) = labels_fixture();
    support::harness::run_journey(state, move |harness| {
        harness.driver.advance_time(0);
        open_card_menu(harness, 0, 0);

        // A regular leaf: the root page's first row.
        stroke_key(harness, "Right");
        assert!(menu_open(harness), "the menu stays open");
        assert_eq!(active_group(harness), -1, "no submenu mounts");
        assert_eq!(selected_index(harness), 0, "the cursor is unchanged");
        assert_eq!(
            harness.engine.drain(),
            vec![],
            "the leaf never activates on Right"
        );

        // The destructive pin: the delete row.
        let entries = ks(harness).get_menu_entries();
        let delete = (0..entries.row_count())
            .position(|i| {
                entries
                    .row_data(i)
                    .is_some_and(|entry| entry.action == "task.delete")
            })
            .expect("the delete pin renders");
        cursor_onto(harness, Preset::Standard, delete);
        stroke_key(harness, "Right");
        assert!(menu_open(harness), "the destructive row never fires");
        assert_eq!(active_group(harness), -1);
        assert_eq!(
            selected_index(harness),
            i32::try_from(delete).expect("a small index")
        );
        assert_eq!(
            harness.engine.drain(),
            vec![],
            "delete never dispatches on Right"
        );
    });
}

/// US-3/S2 (W-1, AC-2): `Right` inside an open submenu — the `Labels
/// ▸` toggle page and a regular family page's leaf — is a strict
/// no-op: the page holds, check states are unchanged, zero commands.
#[test]
fn us3_s2_right_on_labels_toggle_and_submenu_leaf_is_strict_noop() {
    let (fx, _board, _green, _red, state) = labels_fixture();
    support::harness::run_journey(state, move |harness| {
        harness.driver.advance_time(0);
        open_card_menu(harness, 0, 0);

        // The Labels toggle page: Right on a toggle leaf toggles
        // nothing.
        let labels = open_labels_page(harness, Preset::Standard);
        page_cursor_onto(harness, Preset::Standard, 1);
        let before = page_row(harness, 1).check_state;
        stroke_key(harness, "Right");
        assert!(menu_open(harness), "the Labels page holds");
        assert_eq!(
            active_group(harness),
            i32::try_from(labels).expect("a small index")
        );
        assert_eq!(page_len(harness), 2, "the page holds");
        assert_eq!(
            page_row(harness, 1).check_state,
            before,
            "the check state is unchanged"
        );
        assert_eq!(selected_index(harness), 1);
        assert_eq!(harness.engine.drain(), vec![], "zero commands");

        // A regular family submenu's leaf: the same no-op.
        stroke_key(harness, "Left");
        let family = parent_indexes(harness)
            .first()
            .copied()
            .expect("a family parent renders");
        cursor_onto(harness, Preset::Standard, family);
        stroke_key(harness, "Right");
        assert!(page_len(harness) > 0, "precondition: the family page");
        page_cursor_onto(harness, Preset::Standard, 1);
        stroke_key(harness, "Right");
        assert!(menu_open(harness), "the family page holds");
        assert_eq!(
            active_group(harness),
            i32::try_from(family).expect("a small index")
        );
        assert_eq!(selected_index(harness), 1);
        assert_eq!(harness.engine.drain(), vec![], "zero commands");
        let _ = fx;
    });
}

/// US-4/S1 (W-3, AC-1): `Space` toggles the focused `Labels ▸` row in
/// place in every preset — the exact `AssignLabel`/`UnassignLabel`
/// dispatches immediately, the menu and page stay open, and the
/// engine round-trip flips the row's check state in place.
#[test]
fn us4_s1_space_toggles_label_in_place_across_presets() {
    for preset in [Preset::Standard, Preset::Emacs, Preset::Vi] {
        let (fx, _board, _green, red, state) = labels_fixture();
        support::harness::run_journey_with_settings(
            state,
            preset_settings(preset),
            move |harness| {
                harness.driver.advance_time(0);
                open_card_menu(harness, 0, 0);
                let labels = open_labels_page(harness, preset);

                // The unchecked red leaf (row 1): Space fills.
                page_cursor_onto(harness, preset, 1);
                stroke_key(harness, "Space");
                assert_eq!(
                    harness.engine.drain(),
                    vec![StateCommand::AssignLabel {
                        task: fx.task0,
                        label: red,
                    }],
                    "the unchecked row fills: exactly one command"
                );
                assert!(menu_open(harness), "the menu stays open");
                assert_eq!(
                    active_group(harness),
                    i32::try_from(labels).expect("a small index"),
                    "the Labels page stays"
                );
                // The engine round-trip flips the row in place, the
                // cursor riding the re-derived page.
                harness.engine.settle(&harness.handle);
                assert!(menu_open(harness));
                assert_eq!(page_row(harness, 1).check_state, 1);
                assert_eq!(
                    selected_index(harness),
                    1,
                    "the cursor stays on the toggled row"
                );

                // The second Space clears (the fill direction's twin).
                stroke_key(harness, "Space");
                assert_eq!(
                    harness.engine.drain(),
                    vec![StateCommand::UnassignLabel {
                        task: fx.task0,
                        label: red,
                    }],
                    "the checked row clears: exactly one command"
                );
                assert!(menu_open(harness));
                let _ = fx;
            },
        );
    }
}

/// US-4/S2 (W-4, AC-1): `Space` on non-toggle rows — a root parent
/// row, a root leaf row, and a regular family page's leaf — is a
/// strict no-op: nothing dispatches, the page and cursor are
/// unchanged, the menu stays open.
#[test]
fn us4_s2_space_on_non_toggle_menu_rows_is_noop() {
    let (_fx, _board, _green, _red, state) = labels_fixture();
    support::harness::run_journey(state, move |harness| {
        harness.driver.advance_time(0);
        open_card_menu(harness, 0, 0);

        // A root parent row.
        let family = parent_indexes(harness)
            .first()
            .copied()
            .expect("a family parent renders");
        cursor_onto(harness, Preset::Standard, family);
        stroke_key(harness, "Space");
        assert!(menu_open(harness));
        assert_eq!(active_group(harness), -1, "no page mounts");
        assert_eq!(
            selected_index(harness),
            i32::try_from(family).expect("a small index")
        );
        assert_eq!(harness.engine.drain(), vec![]);

        // A root leaf row (the delete pin).
        let entries = ks(harness).get_menu_entries();
        let delete = (0..entries.row_count())
            .position(|i| {
                entries
                    .row_data(i)
                    .is_some_and(|entry| entry.action == "task.delete")
            })
            .expect("the delete pin renders");
        cursor_onto(harness, Preset::Standard, delete);
        stroke_key(harness, "Space");
        assert!(menu_open(harness));
        assert_eq!(active_group(harness), -1);
        assert_eq!(
            selected_index(harness),
            i32::try_from(delete).expect("a small index")
        );
        assert_eq!(
            harness.engine.drain(),
            vec![],
            "delete never dispatches on Space"
        );

        // A regular family page's leaf.
        cursor_onto(harness, Preset::Standard, family);
        stroke_key(harness, "Right");
        assert!(page_len(harness) > 0, "precondition: the family page");
        page_cursor_onto(harness, Preset::Standard, 1);
        stroke_key(harness, "Space");
        assert!(menu_open(harness));
        assert_eq!(
            active_group(harness),
            i32::try_from(family).expect("a small index"),
            "the family page stays"
        );
        assert_eq!(selected_index(harness), 1);
        assert_eq!(harness.engine.drain(), vec![]);
    });
}

/// US-5/S1 (W-4, AC-1): on kiosk `Space` on a `Labels ▸` toggle row
/// refuses typed — zero `StateCommand`s, the menu stays open, the
/// check states are unchanged.
#[test]
fn us5_s1_kiosk_space_on_label_toggle_dispatches_nothing() {
    let (fx, _board, _green, _red, state) = labels_fixture();
    support::harness::run_journey_with_settings(
        state,
        UiSettings {
            kiosk: true,
            ..UiSettings::default()
        },
        move |harness| {
            harness.driver.advance_time(0);
            open_card_menu(harness, 0, 0);
            let labels = open_labels_page(harness, Preset::Standard);
            page_cursor_onto(harness, Preset::Standard, 1);
            let before = page_row(harness, 1).check_state;
            stroke_key(harness, "Space");
            assert_eq!(
                harness.engine.drain(),
                vec![],
                "kiosk refuses the toggle: zero commands"
            );
            assert!(menu_open(harness), "the menu stays open");
            assert_eq!(
                active_group(harness),
                i32::try_from(labels).expect("a small index")
            );
            assert_eq!(page_row(harness, 1).check_state, before);
            let _ = fx;
        },
    );
}

/// US-5/S2 (W-4, AC-2): the Palette and Focus-Mode chains never
/// resolve a menu arrow-nav action — the seven strokes (Left, Right,
/// Space, and the Vi/Emacs twins) leave both overlays open with zero
/// commands and no menu mounting.
#[test]
fn us5_s2_palette_and_focus_mode_do_not_intercept_menu_arrows_or_space() {
    // The raw strokes every preset must not turn into a menu action
    // (the superset of the three presets' twins).
    const ISOLATION_STROKES: [&str; 7] = ["Left", "Right", "Space", "h", "l", "Ctrl+b", "Ctrl+f"];

    // Leg A: the Search Palette (Standard's own chain; the keymap
    // unit layer pins every preset's chain).
    let (_fx, state) = fixture::golden_state();
    support::harness::run_journey(state, move |harness| {
        harness.driver.advance_time(0);
        harness.press(ActionId::PaletteSearch);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_palette_open(),
            "precondition: the palette is open"
        );
        for spelling in ISOLATION_STROKES {
            stroke_key(harness, spelling);
            assert!(
                harness.handle.window().get_palette_open(),
                "{spelling}: the palette stays open"
            );
            assert!(
                !menu_open(harness),
                "{spelling}: the menu never mounts over the palette"
            );
            assert_eq!(
                harness.engine.drain(),
                vec![],
                "{spelling}: zero commands in the palette"
            );
        }
        // Closing cleanly (the palette's own grammar still works).
        stroke_key(harness, "Escape");
        assert!(!harness.handle.window().get_palette_open());
    });

    // Leg B: the Focus-Mode overlay (focus enabled — the toggle's
    // dispatch arm refuses while the feature is disabled).
    let state = focus_enabled_fixture();
    support::harness::run_journey(state, move |harness| {
        harness.driver.advance_time(0);
        harness.handle.dispatch_action(ActionId::FocusModeToggle);
        harness.driver.advance_time(0);
        assert!(
            harness.handle.window().get_focus_overlay_open(),
            "precondition: the overlay is open"
        );
        for spelling in ISOLATION_STROKES {
            stroke_key(harness, spelling);
            assert!(
                harness.handle.window().get_focus_overlay_open(),
                "{spelling}: the overlay stays open"
            );
            assert!(
                !menu_open(harness),
                "{spelling}: the menu never mounts over the overlay"
            );
            assert_eq!(
                harness.engine.drain(),
                vec![],
                "{spelling}: zero commands in focus mode"
            );
        }
    });
}
