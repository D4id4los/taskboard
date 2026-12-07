// SPDX-License-Identifier: AGPL-3.0-only
use super::*;
use crate::keymap::{Preset, RawKeymap, build};
use crate::test_platform::on_slint_thread;
use crate::view_component_tests::route_action;
use slint::Model as _;
use slint::platform::WindowEvent;
use std::collections::BTreeMap;

fn vi_keymap() -> keymap::Keymap {
    build(&RawKeymap {
        preset: Preset::Vi,
        overrides: BTreeMap::new(),
    })
    .keymap
}

fn handover_vi() -> (UiHandle, mpsc::Receiver<StateCommand>) {
    let (commands_tx, commands_rx) = mpsc::channel(8);
    let (requests_tx, _requests_rx) = mpsc::channel(16);
    let (system_tx, system_rx) = broadcast::channel(4);
    let (signals_tx, signals_rx) = broadcast::channel(4);
    drop(system_tx);
    drop(signals_tx);
    let (_health_tx, health) =
        tokio::sync::watch::channel(crate::presentation::DeliveryHealth::default());
    let handle = mount(
        Arc::new(ArcSwap::from_pointee(AppState::default())),
        signals_rx,
        system_rx,
        commands_tx,
        requests_tx,
        UiSettings {
            keymap: vi_keymap(),
            // The seed matches the keymap (a real install applies
            // both together; the editor-Normal arm reads the preset
            // seed — M3b-3c, #691).
            keymap_preset: Preset::Vi,
            ..UiSettings::default()
        },
        health,
        crate::detached_audio_posture(),
        None,
    )
    .expect("mount succeeds on the null platform");
    // Escape the desktop default (chunk 10 D2) for the board-level
    // mechanics these tests exercise.
    route_action(&handle, crate::actions::ActionId::NavFocusBoard);
    (handle, commands_rx)
}

/// Injects one key through the same public dispatch path real
/// backends use (the root `FocusScope`'s capture handler; focused
/// by the window's `init`). The mock clock's tick precedes every
/// injected key: a real event loop runs due timers between
/// events, and the adapter's post-echo re-grab timer (#1490) is
/// one of them — a stroke injected without that turn tests a
/// window shape no real backend ever shows.
fn press(handle: &UiHandle, text: &str) {
    i_slint_backend_testing::mock_elapsed_time(std::time::Duration::ZERO);
    handle
        .window
        .window()
        .dispatch_event(WindowEvent::KeyPressed { text: text.into() });
}

/// T25 — the generated menu journey: `app.menu` (vi `:`) opens
/// the menu, `menu.next` (`j`) moves the cursor, and invoking an
/// entry closes the menu and re-dispatches the entry's action.
#[test]
fn injected_keys_open_navigate_and_invoke_the_menu() {
    on_slint_thread(|| {
        let (handle, _commands) = handover_vi();
        let keyboard = handle.window.global::<KeyboardState>();

        press(&handle, ":");
        assert!(
            keyboard.get_menu_open(),
            "app.menu opens the generated menu"
        );
        assert_eq!(keyboard.get_menu_selected_index(), 0);
        assert!(
            !keyboard
                .get_menu_entries()
                .row_data(0)
                .expect("rows")
                .label
                .is_empty()
        );

        press(&handle, "j");
        assert_eq!(
            keyboard.get_menu_selected_index(),
            1,
            "menu.next moves the cursor"
        );
        press(&handle, "k");
        assert_eq!(
            keyboard.get_menu_selected_index(),
            0,
            "menu.previous moves back"
        );

        // Invoke the selected entry (app.exit is the first
        // application row): the menu closes; the re-dispatched
        // action is the adapter's to route.
        press(&handle, "\u{a}");
        assert!(!keyboard.get_menu_open(), "invoke closes the menu");
    });
}

/// T26 — the chunk-2 end-to-end path: a `task.complete` keystroke
/// with focused entities set sends the exact `StateCommand` to
/// the mpsc receiver (the forwarder boundary).
#[test]
fn complete_keystroke_sends_the_exact_command() {
    on_slint_thread(|| {
        let (commands_tx, mut commands_rx) = mpsc::channel(8);
        let (requests_tx, _requests_rx) = mpsc::channel(16);
        let (system_tx, system_rx) = broadcast::channel(4);
        let (signals_tx, signals_rx) = broadcast::channel(4);
        drop(system_tx);
        drop(signals_tx);
        let (_health_tx, health) =
            tokio::sync::watch::channel(crate::presentation::DeliveryHealth::default());
        let handle = mount(
            Arc::new(ArcSwap::from_pointee(AppState::default())),
            signals_rx,
            system_rx,
            commands_tx,
            requests_tx,
            UiSettings::default(), // standard preset
            health,
            crate::detached_audio_posture(),
            None,
        )
        .expect("mount succeeds on the null platform");

        // The chunk-3 focus seam, driven from the test side: a
        // board view with a focused task.
        let task = taskboard_domain::TaskId::from_uuid(uuid::Uuid::now_v7());
        handle.set_view_context(Some(actions::ContextId::Board));
        handle.set_focused_entities(Some(task), None);

        press(&handle, " "); // task.complete = Space in Board
        let command = commands_rx
            .try_recv()
            .expect("the command reached the mpsc");
        assert_eq!(
            command,
            StateCommand::SetTaskDone {
                id: task,
                done: true
            }
        );

        press(&handle, "\u{7f}"); // task.delete = Delete in Board
        let command = commands_rx.try_recv().expect("the delete command arrived");
        assert_eq!(command, StateCommand::DeleteTask { id: task });

        assert!(commands_rx.try_recv().is_err(), "nothing else dispatched");
    });
}

/// T27 — the §5.7 status signal: a consumed prefix pushes
/// prefix-pending, a failed continuation pushes prefix-abort, and
/// an unbound key dispatches nothing (rejected event).
#[test]
fn prefix_feedback_and_unhandled_keys() {
    on_slint_thread(|| {
        let (handle, mut commands) = handover_vi();
        let keyboard = handle.window.global::<KeyboardState>();

        press(&handle, "d"); // prefix of `dd` (task.delete in ViNormal)
        assert_eq!(keyboard.get_last_feedback(), KeyFeedback::PrefixPending);

        press(&handle, "x"); // not the second `d`: prefix-abort
        assert_eq!(keyboard.get_last_feedback(), KeyFeedback::PrefixAbort);
        assert!(commands.try_recv().is_err(), "abort dispatches nothing");

        press(&handle, "q"); // unbound everywhere in the vi chain
        assert_eq!(keyboard.get_last_feedback(), KeyFeedback::None);
        assert!(commands.try_recv().is_err());

        // The abort left the resolver idle: `dd` completes after.
        let task = taskboard_domain::TaskId::from_uuid(uuid::Uuid::now_v7());
        handle.set_focused_entities(Some(task), None);
        press(&handle, "d");
        press(&handle, "d");
        let command = commands.try_recv().expect("the chord completed");
        assert_eq!(command, StateCommand::DeleteTask { id: task });
    });
}

/// D5: the vi insert intent opens the view's create row (no void
/// insert — without a create target `i` does nothing); Escape (the
/// only insert binding) ends the flow and returns to normal mode.
#[test]
fn insert_intent_opens_the_create_row_and_escape_returns() {
    on_slint_thread(|| {
        let (handle, mut commands) = handover_vi();
        // A real window has geometry: the Flickable wrap's clip
        // law (#1419) evaluates focus visibility geometrically, so
        // the null platform's zero-sized window — a shape no real
        // mount shows — would clip the focused create field out of
        // the key dispatch entirely.
        handle
            .window()
            .window()
            .set_size(slint::WindowSize::from(slint::LogicalSize::new(
                1000.0_f32, 900.0_f32,
            )));
        let keyboard = handle.window.global::<KeyboardState>();
        assert!(!keyboard.get_vi_insert());
        // No board yet: the insert intent is inert (no void mode).
        press(&handle, "i");
        assert!(!keyboard.get_vi_insert(), "no create target, no insert");

        // With a board and stack, `i` opens the create row in
        // insert mode; Escape (the only insert binding) ends it.
        let board = taskboard_domain::BoardId::from_uuid(uuid::Uuid::now_v7());
        let stack = taskboard_domain::StackId::from_uuid(uuid::Uuid::now_v7());
        let mut state = taskboard_domain::AppState::default();
        state.boards.insert(
            board,
            taskboard_domain::Board {
                id: board,
                remote: None,
                title: "b".to_owned(),
                color: taskboard_domain::Color::new(""),
                archived: false,
                deleted: false,
                clocks: taskboard_domain::BoardClocks {
                    title: taskboard_domain::BoardClocks::epoch(),
                    color: taskboard_domain::BoardClocks::epoch(),
                    archived: taskboard_domain::BoardClocks::epoch(),
                    deleted: taskboard_domain::BoardClocks::epoch(),
                },
                authors: taskboard_domain::entities::BoardAuthors::default(),
                remote_seen: None,
            },
        );
        state.stacks.insert(
            stack,
            taskboard_domain::Stack {
                id: stack,
                remote: None,
                board,
                title: "s".to_owned(),
                order: 0,
                archived: false,
                deleted: false,
                clocks: taskboard_domain::StackClocks {
                    title: taskboard_domain::BoardClocks::epoch(),
                    order: taskboard_domain::BoardClocks::epoch(),
                    deleted: taskboard_domain::BoardClocks::epoch(),
                },
                authors: taskboard_domain::entities::StackAuthors::default(),
                remote_seen: None,
            },
        );
        handle.state.store(state.into());
        handle.refresh(); // the board selection seeds at reconcile
        press(&handle, "i");
        assert!(
            keyboard.get_vi_insert(),
            "the create row opened in insert mode"
        );
        assert!(commands.try_recv().is_err(), "opening dispatches nothing");
        press(&handle, "\u{1b}");
        assert!(!keyboard.get_vi_insert(), "mode.normal returned");
    });
}

/// M3b-3c (#691, R-1(a)/R-2(a) 2026-12-04) — the armed vi editor's
/// Escape ladder, end to end through the key doorway: the first
/// Escape arms editor-Normal (the editor stays mounted and focused;
/// nothing dispatches), the D20 pull stays carved so the ladder
/// answers across the refresh passes (`x` deletes forward — the mode
/// RESTED at Normal, U-3), `i` returns to Insert and printables type
/// again, and the second Escape discards through the existing
/// `ModeNormal` funnel with zero commands (one step further away for
/// vi — the standard/emacs one-Escape contract is untouched).
#[test]
fn the_armed_vi_editor_arms_normal_and_escapes_twice_to_discard() {
    on_slint_thread(|| {
        let (handle, mut commands) = handover_vi();
        // The same geometry realism as the insert-intent pin: the
        // wrap's clip law evaluates focus visibility geometrically.
        handle
            .window()
            .window()
            .set_size(slint::WindowSize::from(slint::LogicalSize::new(
                1000.0_f32, 900.0_f32,
            )));
        let state = view_component_tests::fixture_state();
        let task = state
            .tasks
            .keys()
            .next()
            .copied()
            .expect("the fixture's first task");
        handle.state.store(state.into());
        handle.refresh();
        view_component_tests::open_task_detail(&handle, task);
        // The real key path: vi's `e` at the detail (TaskDetail
        // context) arms the editor — the same delivery a real
        // backend shows, whose mount-time focus grab survives.
        press(&handle, "e");
        let facts = handle.window.global::<crate::EditingFacts>();
        assert!(
            handle.window.get_task_model().description_edit_open,
            "the description editor armed"
        );
        assert_eq!(facts.get_editor_focus_count(), 1, "the editor holds focus");

        // The insert phase: the ladder letters are printables the
        // monopoly keeps with the field (the pinned law, kept).
        press(&handle, "h");
        press(&handle, "i");
        let scope = handle.window.global::<crate::EditorScope>();
        assert_eq!(scope.get_buffer_mirror(), "hi", "typing landed");

        // R-1(a): the first Escape arms editor-Normal — the flow and
        // the focus stay; nothing dispatches.
        press(&handle, "\u{1b}");
        assert!(
            handle.window.get_task_model().description_edit_open,
            "the first Escape arms editor-Normal, never settles"
        );
        assert_eq!(
            facts.get_editor_focus_count(),
            1,
            "the editor keeps focus across the arm"
        );
        assert!(commands.try_recv().is_err(), "the arm dispatches nothing");

        // U-3's law: the mode RESTED at Normal across the refresh
        // passes — the D20 pull did not re-fire, so the ladder
        // answers (`h` steps the caret back one; `x` then deletes
        // forward through the editor table).
        press(&handle, "h");
        assert_eq!(
            scope.get_cursor_offset(),
            1,
            "h moved the caret through the resting editor-Normal"
        );
        press(&handle, "x");
        assert_eq!(
            scope.get_buffer_mirror(),
            "h",
            "x deleted forward through the resting editor-Normal"
        );

        // `i` returns to Insert; bare printables type again.
        press(&handle, "i");
        press(&handle, "z");
        assert_eq!(
            scope.get_buffer_mirror(),
            "hz",
            "the monopoly re-engaged after i"
        );

        // R-2(a): Escape from the armed INSERT phase arms once more
        // (R-1(a) is state-conditional, not once-per-edit), and the
        // next Escape — from editor-Normal — discards through the
        // existing funnel: zero commands, the editor unmounts.
        press(&handle, "\u{1b}");
        assert!(
            handle.window.get_task_model().description_edit_open,
            "Escape from insert arms editor-Normal again"
        );
        press(&handle, "\u{1b}");
        assert!(
            !handle.window.get_task_model().description_edit_open,
            "the Escape from editor-Normal discarded"
        );
        assert!(
            commands.try_recv().is_err(),
            "the discard dispatches nothing"
        );
    });
}
