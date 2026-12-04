// SPDX-License-Identifier: AGPL-3.0-only

//! Dev-only gallery example (#1642): the **real** `AppWindow` mounted
//! through the public [`mount()`] over an in-memory fake seed state —
//! no engine, no actors, no SQLite, no config reader (fake data only,
//! never the real taskboard data dirs). The interactive Tier-1 UI
//! iteration loop:
//!
//! ```sh
//! cargo run -p taskboard-ui-slint --example gallery
//! ```
//!
//! Interactive fidelity is the real adapter (keymap interception,
//! derive, tooltips, view state) over fake data; the edit → display
//! loop is a rebuild of this crate plus an example link. The inline
//! fake engine is tiny by contract (issue #1642's seam decision:
//! `examples/` cannot import `tests/support/`): receive commands,
//! never fail, mutate the shared `ArcSwap<AppState>`.

use std::collections::BTreeMap;
use std::sync::Arc;

use arc_swap::ArcSwap;
use taskboard_domain::entities::{Board, Label, MembershipState, Stack, Task};
use taskboard_domain::ids::{BoardId, LabelId, StackId, TaskId};
use taskboard_domain::{AppState, EngineSignal, StateCommand, SystemEvent};
use taskboard_ui_slint::presentation::DeliveryHealth;
use taskboard_ui_slint::{UiSettings, mount};

/// The wall-clock anchor for the fake entity stamps: the seed state is
/// a fixed demo fixture, not a live clock product.
fn stamp() -> chrono::DateTime<chrono::Utc> {
    chrono::DateTime::from_timestamp(1_792_000_000, 0).expect("valid demo instant")
}

/// One fake demo board ("Gallery") with three stacks and four tasks —
/// enough to populate the today/board/stack surfaces interactively.
fn seed_state() -> AppState {
    let mut state = AppState::default();
    let stack_ids = seed_board_and_stacks(&mut state);
    let board = state
        .stacks
        .values()
        .next()
        .map(|stack| stack.board)
        .expect("demo stacks seeded");
    let label = seed_label(&mut state, board);
    seed_tasks(&mut state, &stack_ids, label);
    state
}

/// The demo board ("Gallery") and its three stacks, seeded into
/// `state`; returns the stack ids in board order.
fn seed_board_and_stacks(state: &mut AppState) -> Vec<StackId> {
    let board = BoardId::from_uuid(uuid::Uuid::new_v4());
    let now = stamp();
    state.boards.insert(
        board,
        Board {
            id: board,
            remote: None,
            title: "Gallery".to_owned(),
            color: taskboard_domain::entities::Color::new("#35507a"),
            archived: false,
            deleted: false,
            clocks: taskboard_domain::entities::BoardClocks {
                title: now,
                color: now,
                archived: now,
                deleted: now,
            },
            authors: taskboard_domain::entities::BoardAuthors::default(),
            remote_seen: None,
        },
    );

    let mut stack_ids: Vec<StackId> = Vec::new();
    for (index, title) in ["Backlog", "In progress", "Done"].into_iter().enumerate() {
        let id = StackId::from_uuid(uuid::Uuid::new_v4());
        stack_ids.push(id);
        state.stacks.insert(
            id,
            Stack {
                id,
                remote: None,
                board,
                title: title.to_owned(),
                order: i64::try_from(index).expect("small index"),
                archived: false,
                deleted: false,
                clocks: taskboard_domain::entities::StackClocks {
                    title: now,
                    order: now,
                    deleted: now,
                },
                authors: taskboard_domain::entities::StackAuthors::default(),
                remote_seen: None,
            },
        );
    }

    stack_ids
}

/// The demo label ("ui"), seeded into `state`.
fn seed_label(state: &mut AppState, board: BoardId) -> LabelId {
    let label = LabelId::from_uuid(uuid::Uuid::new_v4());
    let now = stamp();
    state.labels.insert(
        label,
        Label {
            id: label,
            remote: None,
            board,
            title: "ui".to_owned(),
            color: taskboard_domain::entities::Color::new("#7a3550"),
            deleted: false,
            clocks: taskboard_domain::entities::LabelClocks {
                title: now,
                color: now,
                deleted: now,
            },
            authors: taskboard_domain::entities::LabelAuthors::default(),
            remote_seen: None,
        },
    );

    label
}

/// The demo task cards, seeded into `state` (board threaded through
/// the stacks' owner).
fn seed_tasks(state: &mut AppState, stack_ids: &[StackId], label: LabelId) {
    let now = stamp();
    let demo_cards: [(&str, usize, Option<chrono::DateTime<chrono::Utc>>); 4] = [
        ("Draft the kiosk power budget", 0, None),
        ("Wire the demo probe gallery", 1, None),
        (
            "Pin the window-max regression",
            1,
            Some(now - chrono::Duration::days(2)),
        ),
        ("Read the dispatch discipline", 2, Some(now)),
    ];
    for (index, (title, stack_index, due)) in demo_cards.into_iter().enumerate() {
        let id = TaskId::from_uuid(uuid::Uuid::new_v4());
        let done = if title == "Read the dispatch discipline" {
            Some(now)
        } else {
            None
        };
        state.tasks.insert(
            id,
            Task {
                id,
                remote: None,
                title: title.to_owned(),
                description: String::new(),
                duedate: due,
                scheduled: None,
                done,
                stack: stack_ids[stack_index],
                order: i64::try_from(index).expect("small index"),
                label_memberships: if title == "Wire the demo probe gallery" {
                    BTreeMap::from([(label, MembershipState::Added { at: now })])
                } else {
                    BTreeMap::new()
                },
                effort: None,
                importance: None,
                urgency: None,
                recur: None,
                kind: taskboard_domain::entities::TaskKind::default(),
                archived: false,
                deleted: false,
                clocks: taskboard_domain::entities::TaskClocks {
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
                },
                authors: taskboard_domain::entities::TaskAuthors::default(),
                remote_seen: None,
                remote_baseline: None,
            },
        );
    }
}

/// The inline fake engine (issue #1642's seam contract): receive
/// commands, never fail, mutate the shared state. UI verbs land here
/// and the state mutation is visible on the next refresh pass.
async fn fake_engine(
    mut commands: tokio::sync::mpsc::Receiver<StateCommand>,
    state: Arc<ArcSwap<AppState>>,
) {
    while let Some(command) = commands.recv().await {
        // Never fail: every command is acknowledged by stamping the
        // mutation clock (a real engine would route the typed verb;
        // the gallery only proves the loop is live).
        state.rcu(|current| {
            let mut next = AppState::clone(current);
            next.last_updated = Some(stamp());
            next
        });
        let _ = command;
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let state = Arc::new(ArcSwap::from_pointee(seed_state()));

    // The mount hand-over's lanes (the test stack's channel-halves
    // pattern): the senders the UI dispatches through, broadcast
    // receivers for the engine/system lanes (idle — nothing publishes
    // in the gallery), and a static delivery-health watch.
    let (signal_tx, signal_rx) = tokio::sync::broadcast::channel::<EngineSignal>(64);
    let (system_tx, system_rx) = tokio::sync::broadcast::channel::<SystemEvent>(16);
    let (commands_tx, commands_rx) = tokio::sync::mpsc::channel(64);
    let (requests_tx, _requests_rx) = tokio::sync::mpsc::channel(16);
    let (_health_tx, health_rx) = tokio::sync::watch::channel(DeliveryHealth::default());
    drop(signal_tx);
    drop(system_tx);

    // The fake engine lives on a real tokio runtime (the workspace
    // fabric); the UI thread below never blocks on it.
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(1)
        .enable_all()
        .build()?;
    runtime.spawn(fake_engine(commands_rx, Arc::clone(&state)));

    let (_audio_tx, audio_rx) =
        tokio::sync::watch::channel(taskboard_ui_slint::presentation::AudioPosture::default());
    let handle = mount(
        state,
        signal_rx,
        system_rx,
        commands_tx,
        requests_tx,
        UiSettings::default(),
        health_rx,
        audio_rx,
        None,
    )?;

    // The repaint/refresh pump on the UI thread (UiHandle is !Send and
    // !Clone — the Rc adapter pins it): re-derive from the fake state
    // a few times a second, so engine-side mutations surface. The
    // timer owns the handle, so the loop below is
    // `slint::run_event_loop` directly (the gallery has no
    // pre-loop quit lane — the crate's `run()` tail is app-shell
    // machinery the example deliberately does not mount).
    let pump = slint::Timer::default();
    pump.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(250),
        move || handle.refresh(),
    );

    slint::run_event_loop()?;
    drop(pump);
    Ok(())
}
