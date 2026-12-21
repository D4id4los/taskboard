// SPDX-License-Identifier: AGPL-3.0-only
//! `taskboard tasks` (ADR 0009): the task verbs over the in-process
//! core. Every verb boots the core (one pull+push cycle rides along by
//! design), resolves selectors against the published state, executes a
//! domain command, prints the projection, and shuts the core down. The
//! `execute` reply means *durable locally* (outbox semantics); the
//! guarantee is "pushed by the next `sync`/daemon run".

use std::fmt::Write as _;
use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use chrono::{TimeDelta, Utc};
use taskboard_domain::{
    AppState, CommandOutcome, LabelId, Stack, StackId, StateCommand, TaskChanges, TaskId,
    order::append_order,
};

use crate::commands::output::{
    DueContext, JournalReceipt, JournalVerb, MutationReceipt, StackGroup, SyncStatusView, TaskList,
    TaskShowView, mutation_receipt, task_row, task_show_view,
};
use crate::commands::{AmbiguousCandidate, CommandError};
use crate::config::AppConfig;
use crate::secrets::CredentialStore;

/// The `tasks list` due-soon horizon: a fixed named constant, not a
/// config knob (the desktop strip owns its own value; a CLI constant is
/// not worth a config surface).
pub(crate) const DUE_SOON_HORIZON: TimeDelta = match TimeDelta::try_seconds(86_400) {
    Some(d) => d,
    None => panic!("24h is representable"),
};

/// Boots the core, gives the boot cycle's first pull a bounded chance to
/// land, runs `body`, and always shuts the core down.
///
/// Honesty note: the wait only helps when the cycle is *in flight at
/// command time* (a `Syncing` phase). A bound db that has ever synced
/// hydrates a settled status, so the wait returns immediately and the
/// verb serves the hydration snapshot — remote data newer than the last
/// sync shows up only after `taskboard sync` or the daemon. The boot
/// cycle's push still drains the outbox during the patient shutdown
/// join; durability is local the moment `execute` replies.
pub(crate) async fn with_core<T>(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
    body: impl AsyncFnOnce(&crate::App) -> Result<T, CommandError>,
) -> Result<T, CommandError> {
    let timeout = Duration::from_secs(config.app.shutdown_timeout_secs.max(1));
    let standalone = crate::connectors::configured_connectors(&config)
        .map_err(CommandError::from)?
        .is_empty();
    let sink =
        crate::bootstrap::resolve_notifier_sink(&config, crate::ui::FrontendPosture::Headless);
    let app =
        crate::bootstrap::bootstrap(config, store, sink, crate::ui::FrontendPosture::Headless)
            .await?;
    // A connector-less core can never run a cycle: skip the boot-pull
    // wait entirely (it would only burn the shutdown budget).
    if !standalone {
        crate::bootstrap::wait_for_boot_pull(&app.engine, &app.connector_owners, timeout).await;
    }
    let result = body(&app).await;
    let _ = app.shutdown().await;
    result
}

/// Resolves a stack selector: exact uuid wins, then a unique ≥8-char
/// case-insensitive uuid prefix (the `resolve_task` tier, lifted
/// #180), then exact live title; `None` requires exactly one live
/// stack. Exact uuid stays first, so existing scripts keep working.
pub(crate) fn resolve_stack(
    state: &AppState,
    selector: Option<&str>,
) -> Result<StackId, CommandError> {
    let mut live: Vec<&Stack> = state.stacks.values().filter(|s| !s.deleted).collect();
    live.sort_by_key(|s| (s.order, s.id));
    let candidates = || {
        live.iter()
            .map(|s| AmbiguousCandidate::new(&s.title, s.id.as_uuid().to_string()))
            .collect::<Vec<_>>()
    };
    let Some(selector) = selector else {
        return match live.len() {
            0 => Err(CommandError::NoStacks),
            1 => Ok(live[0].id),
            _ => Err(CommandError::AmbiguousStack {
                candidates: candidates(),
            }),
        };
    };
    if let Ok(uuid) = uuid::Uuid::parse_str(selector) {
        let id = StackId::from_uuid(uuid);
        if live.iter().any(|s| s.id == id) {
            return Ok(id);
        }
    }
    let prefix_hits: Vec<&Stack> =
        crate::commands::uuid_prefix_hits(live.iter().copied(), selector, |s| s.id.as_uuid());
    match prefix_hits.len() {
        1 => return Ok(prefix_hits[0].id),
        n if n > 1 => {
            return Err(CommandError::AmbiguousStack {
                candidates: prefix_hits
                    .iter()
                    .map(|s| AmbiguousCandidate::new(&s.title, s.id.as_uuid().to_string()))
                    .collect(),
            });
        }
        _ => {}
    }
    let matches: Vec<StackId> = live
        .iter()
        .filter(|s| s.title == selector)
        .map(|s| s.id)
        .collect();
    match matches.len() {
        0 => Err(CommandError::UnknownStack(selector.to_owned())),
        1 => Ok(matches[0]),
        _ => Err(CommandError::AmbiguousStack {
            candidates: candidates(),
        }),
    }
}

/// Resolves the *target* stack of a mutation: a board-less db has no
/// stacks by construction, and the honest typed answer there is the
/// sanctioned zero-live-boards refusal, not `NoStacks`.
fn resolve_target(state: &AppState, selector: Option<&str>) -> Result<StackId, CommandError> {
    let no_board = !state.boards.values().any(|b| !b.deleted);
    resolve_stack(state, selector).map_err(|err| match (err, no_board) {
        (CommandError::NoStacks, true) => CommandError::AmbiguousBoard { candidates: vec![] },
        (err, _) => err,
    })
}

/// The stack groups of the task list, in board order; an optional
/// selector restricts the listing to one stack.
fn stack_groups(state: &AppState, selector: Option<&str>) -> Result<Vec<StackGroup>, CommandError> {
    let now = Utc::now();
    let due = DueContext::compute(state, now);
    let selected = match selector {
        None => None,
        Some(sel) => Some(resolve_stack(state, Some(sel))?),
    };
    let mut stacks: Vec<&Stack> = state
        .stacks
        .values()
        .filter(|s| !s.deleted && selected.is_none_or(|id| s.id == id))
        .collect();
    stacks.sort_by_key(|s| (s.order, s.id));
    Ok(stacks
        .into_iter()
        .map(|s| StackGroup {
            id: s.id.as_uuid().to_string(),
            title: s.title.clone(),
            order: s.order,
            // The anchor card is hidden from list surfaces (DDF-5, the
            // presentation-layer exact-title filter); every derived
            // count follows because the filter sits at the row source.
            tasks: state
                .tasks_in_stack(s.id)
                .iter()
                .filter(|t| t.title != taskboard_domain::ANCHOR_CARD_TITLE)
                .map(|t| task_row(state, t, &due))
                .collect(),
        })
        .collect())
}

/// Lists the bound board's stacks and tasks with the sync footer.
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub async fn list(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
    stack: Option<&str>,
) -> Result<TaskList, CommandError> {
    with_core(config, store, async |app| list_on(app, stack)).await
}

/// The `tasks list` steps on a booted core (the REPL/session seam; the
/// one-shot wrapper owns the boot and the shutdown).
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub fn list_on(app: &crate::App, stack: Option<&str>) -> Result<TaskList, CommandError> {
    let state = app.engine.shared_state().load_full();
    // US-2/S2 (chunk-1 D5): the no-live-board `tasks list` run is the
    // typed refusal — the zero-candidate `AmbiguousBoard` form `tasks
    // add` already speaks for exactly this state (tasks.rs's
    // board-directed default). The empty board is not a success shape;
    // the empty STACK is, and stays one.
    if state
        .boards
        .values()
        .filter(|b| !b.deleted && !b.archived)
        .count()
        == 0
    {
        return Err(CommandError::AmbiguousBoard { candidates: vec![] });
    }
    Ok(TaskList {
        stacks: stack_groups(&state, stack)?,
        sync: SyncStatusView::new(&state.sync.aggregate()),
    })
}

/// Prints one task's whole stored state (the `tasks show` one-shot;
/// boots the core over [`with_core`] like every verb).
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub async fn show(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
    task: &str,
) -> Result<TaskShowView, CommandError> {
    let selector = task.to_owned();
    with_core(config, store, async |app| show_on(app, &selector)).await
}

/// The `tasks show` steps on a booted core (the REPL/session seam; the
/// one-shot wrapper owns the boot and the shutdown). A pure read: the
/// published snapshot is the only input — no `StateCommand` is sent
/// (the `find`/`list_on` shape). One captured `now` feeds the due
/// markers, the rule's next member, and the tracked-total accrual.
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
///
/// # Panics
///
/// Never in practice: [`resolve_task`] only returns ids of live tasks
/// it read from the same published map, so the map lookup cannot miss
/// (the expect states the invariant).
pub fn show_on(app: &crate::App, task: &str) -> Result<TaskShowView, CommandError> {
    let state = app.engine.shared_state().load_full();
    let resolved = resolve_task(&state, task)?;
    let resolved_task = state
        .tasks
        .get(&resolved)
        .expect("resolve_task only returns ids of live tasks in the published map");
    let now = Utc::now();
    let due = DueContext::compute(&state, now);
    let day = app.config.resolved_day_calendar();
    Ok(task_show_view(&state, resolved_task, &due, day, now))
}

/// Creates a task (appended to the target stack).
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub async fn add(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
    title: &str,
    stack: Option<&str>,
) -> Result<MutationReceipt, CommandError> {
    let title = title.to_owned();
    let stack = stack.map(str::to_owned);
    with_core(config, store, async |app| {
        add_on(app, title, stack.as_deref()).await
    })
    .await
}

/// The `tasks add` steps on a booted core (the REPL/session seam).
pub(crate) async fn add_on(
    app: &crate::App,
    title: String,
    stack: Option<&str>,
) -> Result<MutationReceipt, CommandError> {
    let state = app.engine.shared_state().load_full();
    // The board-directed default (chunk 10 D10, the deliberate
    // landing change): with `--stack` omitted the verb resolves the
    // board, not the stack — exactly one live board ⇒ its Backlog
    // (created on demand via `CaptureTask`); zero live boards keeps
    // the typed refusal; multiple boards are the typed ambiguity
    // naming the candidates.
    if stack.is_none() {
        let live_boards: Vec<&taskboard_domain::Board> = state
            .boards
            .values()
            .filter(|b| !b.deleted && !b.archived)
            .collect();
        match live_boards.len() {
            1 => {
                let board = live_boards[0].id;
                let selector = board.as_uuid().to_string();
                drop(state);
                return crate::commands::capture::capture_on(app, title, Some(selector.as_str()))
                    .await;
            }
            0 => return Err(CommandError::AmbiguousBoard { candidates: vec![] }),
            _ => {
                return Err(CommandError::AmbiguousBoard {
                    candidates: live_boards
                        .iter()
                        .map(|b| b.id.as_uuid().to_string())
                        .collect(),
                });
            }
        }
    }
    let stack = resolve_target(&state, stack)?;
    let order = append_order(&state, stack);
    let outcome = app
        .engine
        .execute(StateCommand::CreateTask {
            title: title.clone(),
            stack,
            order,
        })
        .await?;
    // The engine's create reply carries the exact id — never
    // re-derive it by scanning titles (duplicate titles would
    // mis-attribute the receipt).
    let CommandOutcome::CreatedTask(task_id) = outcome else {
        return Err(CommandError::UnknownTask(title));
    };
    let state = app.engine.shared_state().load_full();
    let task = state
        .tasks
        .get(&task_id)
        .filter(|t| t.is_live())
        .ok_or_else(|| CommandError::UnknownTask(title))?;
    Ok(mutation_receipt(&state, task))
}

/// Completes (or with `undo`, reopens) a task. Repeats are idempotent
/// successes (`NoOp`): the receipt reflects the current state.
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub async fn done(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
    task: &str,
    undo: bool,
) -> Result<MutationReceipt, CommandError> {
    let task = task.to_owned();
    with_core(config, store, async |app| done_on(app, &task, undo).await).await
}

/// The `tasks done` steps on a booted core (the REPL/session seam); the
/// selector resolves against the booted state (ADR 0009 cascade).
pub(crate) async fn done_on(
    app: &crate::App,
    task: &str,
    undo: bool,
) -> Result<MutationReceipt, CommandError> {
    let state = app.engine.shared_state().load_full();
    let task_id = resolve_task(&state, task)?;
    drop(state);
    app.engine
        .execute(StateCommand::SetTaskDone {
            id: task_id,
            done: !undo,
        })
        .await?;
    let state = app.engine.shared_state().load_full();
    let task = state
        .tasks
        .get(&task_id)
        .filter(|t| t.is_live())
        .ok_or_else(|| CommandError::UnknownTask(task_id.as_uuid().to_string()))?;
    Ok(mutation_receipt(&state, task))
}

/// Moves a task to a stack and/or position (one composite intent);
/// default appends to the end of the target stack.
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
#[allow(clippy::too_many_arguments)] // the selector composition IS the verb's shape
pub async fn move_(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
    task: &str,
    stack: Option<&str>,
    board: Option<&str>,
    order: Option<i64>,
    before: Option<&str>,
    after: Option<&str>,
) -> Result<MutationReceipt, CommandError> {
    let task = task.to_owned();
    let stack = stack.map(str::to_owned);
    let board = board.map(str::to_owned);
    let before = before.map(str::to_owned);
    let after = after.map(str::to_owned);
    with_core(config, store, async |app| {
        move_on(
            app,
            &task,
            stack.as_deref(),
            board.as_deref(),
            order,
            before.as_deref(),
            after.as_deref(),
        )
        .await
    })
    .await
}

/// The `--before/--after <task>` neighbour's gap index over the
/// stack's canonical `(order, id)` sequence (the engine's
/// `task_reorder_plan` semantics): `--before` targets the neighbour's
/// gap (the mover lands directly ahead of it), `--after` the gap past
/// it (directly behind) — indices run over the WITH-mover sequence,
/// and landing on the mover's own edges is the engine's accepted
/// in-place no-op. The neighbour must be a live row of the target
/// stack — a miss or a foreign-stack row refuses typed (#1356).
fn neighbour_gap_target(
    state: &AppState,
    stack: StackId,
    neighbour_sel: &str,
    after_mode: bool,
) -> Result<usize, CommandError> {
    let neighbour = resolve_task(state, neighbour_sel)?;
    let neighbour = state
        .tasks
        .get(&neighbour)
        .filter(|t| t.is_live())
        .ok_or_else(|| CommandError::UnknownTask(neighbour_sel.to_owned()))?;
    if neighbour.stack != stack {
        return Err(CommandError::MoveNeighbourMismatch {
            selector: neighbour_sel.to_owned(),
        });
    }
    let mut rows: Vec<&taskboard_domain::Task> = state
        .tasks
        .values()
        .filter(|t| t.is_live() && t.stack == stack)
        .collect();
    rows.sort_by_key(|t| (t.order, t.id));
    let index = rows
        .iter()
        .position(|t| t.id == neighbour.id)
        .ok_or_else(|| CommandError::UnknownTask(neighbour_sel.to_owned()))?;
    Ok(index + usize::from(after_mode))
}

/// The `tasks move` steps on a booted core (the REPL/session seam).
pub(crate) async fn move_on(
    app: &crate::App,
    task: &str,
    stack: Option<&str>,
    board: Option<&str>,
    order: Option<i64>,
    before: Option<&str>,
    after: Option<&str>,
) -> Result<MutationReceipt, CommandError> {
    let state = app.engine.shared_state().load_full();
    let task_id = resolve_task(&state, task)?;
    // The optional board pre-filter (chunk 10 D10, D-V5's CLI-triage
    // detail): stack titles colliding across boards scope through the
    // named board; ambiguity without the filter errors as before.
    let stack = match (stack, board) {
        (Some(stack), Some(board)) => {
            let board = crate::commands::resolve_live_board(&state, board)?;
            let scoped: Vec<&Stack> = state
                .stacks
                .values()
                .filter(|s| !s.deleted && s.board == board)
                .collect();
            if let Ok(uuid) = uuid::Uuid::parse_str(stack) {
                let id = StackId::from_uuid(uuid);
                scoped
                    .iter()
                    .find(|s| s.id == id)
                    .map(|s| s.id)
                    .ok_or(CommandError::UnknownStack(stack.to_owned()))?
            } else {
                let matches: Vec<StackId> = scoped
                    .iter()
                    .filter(|s| s.title == stack)
                    .map(|s| s.id)
                    .collect();
                match matches.len() {
                    0 => Err(CommandError::UnknownStack(stack.to_owned()))?,
                    1 => matches[0],
                    // Even scoped, duplicate titles within one board
                    // stay ambiguous — the typed error names the
                    // colliding stacks' title-uuid pairs.
                    _ => {
                        let candidates: Vec<AmbiguousCandidate> = matches
                            .iter()
                            .filter_map(|id| {
                                state.stacks.get(id).map(|s| {
                                    AmbiguousCandidate::new(&s.title, s.id.as_uuid().to_string())
                                })
                            })
                            .collect();
                        return Err(CommandError::AmbiguousStack { candidates });
                    }
                }
            }
        }
        (stack, None) => resolve_target(&state, stack)?,
        // `--board` without `--stack` is a usage error at the clap
        // level by convention; typed here for the REPL's direct line.
        (None, Some(board)) => {
            let _ = crate::commands::resolve_live_board(&state, board)?;
            return Err(CommandError::AmbiguousStack { candidates: vec![] });
        }
    };
    // The relative-addressing leg (#1356): `--before/--after <task>`
    // resolve the neighbour through the selector grammar and mint the
    // gap index the landed `TaskReorder` grammar consumes — a dense
    // adjacent pair moves deterministically (the absolute `--order`
    // mint can only name an occupied order, which the canonical
    // `(order, id)` sort resolves by uuid luck). The neighbour must
    // live in the target stack: the reorder grammar is same-stack.
    if before.is_some() && after.is_some() {
        // clap refuses the pair at the CLI; the REPL's direct line
        // refuses typed here.
        return Err(CommandError::MoveNeighbourMismatch {
            selector: "--before and --after are one mode".to_owned(),
        });
    }
    let target_gap = match before.or(after) {
        Some(neighbour_sel) => {
            let after_mode = after.is_some();
            Some(neighbour_gap_target(
                &state,
                stack,
                neighbour_sel,
                after_mode,
            )?)
        }
        None => None,
    };
    let order = order.unwrap_or_else(|| append_order(&state, stack));
    drop(state);
    if let Some(target) = target_gap {
        app.engine
            .execute(StateCommand::TaskReorder {
                id: task_id,
                target,
            })
            .await?;
    } else {
        app.engine
            .execute(StateCommand::MoveTask {
                id: task_id,
                stack,
                order,
            })
            .await?;
    }
    let state = app.engine.shared_state().load_full();
    let task = state
        .tasks
        .get(&task_id)
        .filter(|t| t.is_live())
        .ok_or_else(|| CommandError::UnknownTask(task_id.as_uuid().to_string()))?;
    Ok(mutation_receipt(&state, task))
}

/// Attaches a label to a task (selector composition: `resolve_task` +
/// `resolve_label` → `AssignLabel`). Assigning an already-assigned label
/// is an accepted no-op.
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub async fn label(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
    task: &str,
    label: &str,
) -> Result<MutationReceipt, CommandError> {
    let task = task.to_owned();
    let label = label.to_owned();
    with_core(config, store, async |app| {
        label_on(app, &task, &label, |t, l| StateCommand::AssignLabel {
            task: t,
            label: l,
        })
        .await
    })
    .await
}

/// Detaches a label from a task. Unassigning an absent assignment is an
/// accepted no-op.
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub async fn unlabel(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
    task: &str,
    label: &str,
) -> Result<MutationReceipt, CommandError> {
    let task = task.to_owned();
    let label = label.to_owned();
    with_core(config, store, async |app| {
        label_on(app, &task, &label, |t, l| StateCommand::UnassignLabel {
            task: t,
            label: l,
        })
        .await
    })
    .await
}

/// The label attach/detach steps on a booted core (the REPL/session
/// seam): both verbs compose the two selectors and project the
/// post-state receipt.
pub(crate) async fn label_on(
    app: &crate::App,
    task: &str,
    label: &str,
    command: impl Fn(TaskId, LabelId) -> StateCommand,
) -> Result<MutationReceipt, CommandError> {
    let state = app.engine.shared_state().load_full();
    let task_id = resolve_task(&state, task)?;
    let label_id = crate::commands::labels::resolve_label(&state, label)?;
    drop(state);
    app.engine.execute(command(task_id, label_id)).await?;
    let state = app.engine.shared_state().load_full();
    let task = state
        .tasks
        .get(&task_id)
        .filter(|t| t.is_live())
        .ok_or_else(|| CommandError::UnknownTask(task_id.as_uuid().to_string()))?;
    Ok(mutation_receipt(&state, task))
}

/// Edits a task's fields (sparse changeset). The CLI refuses the
/// zero-flag invocation at the parse boundary (the `task-edit-flags`
/// clap group); an empty changeset arriving programmatically is still
/// a typed no-op (`no_op`, exit 0), and a repeated identical edit is
/// likewise an accepted no-op (`NoOp`, exit 0).
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub async fn edit(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
    task: &str,
    changes: TaskChanges,
) -> Result<MutationReceipt, CommandError> {
    let task = task.to_owned();
    with_core(config, store, async |app| {
        edit_on(app, &task, changes).await
    })
    .await
}

/// The `tasks edit` steps on a booted core (the REPL/session seam).
pub(crate) async fn edit_on(
    app: &crate::App,
    task: &str,
    changes: TaskChanges,
) -> Result<MutationReceipt, CommandError> {
    let state = app.engine.shared_state().load_full();
    let task_id = resolve_task(&state, task)?;
    // The anchor-title guard (chunk 4's D16): a rename of the app-data
    // anchor is refused before the engine sees it. Re-asserting the
    // identical title stays a no-op edit (the engine's no-op path).
    if let Some(new_title) = &changes.title
        && state
            .tasks
            .get(&task_id)
            .is_some_and(|task| task.title == taskboard_domain::ANCHOR_CARD_TITLE)
        && new_title != taskboard_domain::ANCHOR_CARD_TITLE
    {
        return Err(CommandError::AnchorTaskReserved);
    }
    drop(state);
    app.engine
        .execute(StateCommand::UpdateTask {
            id: task_id,
            changes,
        })
        .await?;
    let state = app.engine.shared_state().load_full();
    let task = state
        .tasks
        .get(&task_id)
        .filter(|t| t.is_live())
        .ok_or_else(|| CommandError::UnknownTask(task_id.as_uuid().to_string()))?;
    Ok(mutation_receipt(&state, task))
}

/// Deletes (tombstones) a task. Repeats are idempotent successes: a
/// repeat reports the already-deleted entity's snapshot.
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
///
/// # Panics
///
/// Never in practice: resolution guarantees the snapshot lookup hits
/// (`expect` guards an engine contract break, not user input).
pub async fn delete(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
    task: &str,
) -> Result<crate::commands::output::TaskDeleteReceipt, CommandError> {
    let task = task.to_owned();
    with_core(config, store, async |app| delete_on(app, &task).await).await
}

/// The `tasks delete` steps on a booted core (the REPL/session seam).
pub(crate) async fn delete_on(
    app: &crate::App,
    task: &str,
) -> Result<crate::commands::output::TaskDeleteReceipt, CommandError> {
    let state = app.engine.shared_state().load_full();
    // Terminal intent: a repeat must still resolve its target, so a
    // tombstoned task stays reachable by exact uuid (the live cascade
    // deliberately hides tombstones from prefix/title selection).
    let task_id = resolve_task(&state, task).or_else(|err| match err {
        CommandError::UnknownTask(_) => resolve_task_exact_any(&state, task),
        other => Err(other),
    })?;
    // The anchor-title guard (D16): deleting the app-data anchor is
    // refused typedly — exact-uuid-any resolution included, which is
    // exactly the accident the guard exists for.
    if state
        .tasks
        .get(&task_id)
        .is_some_and(|task| task.title == taskboard_domain::ANCHOR_CARD_TITLE)
    {
        return Err(CommandError::AnchorTaskReserved);
    }
    // Resolution guarantees the row exists (the live cascade or the
    // exact-uuid-any fallback both hit `contains_key`).
    let snapshot = state
        .tasks
        .get(&task_id)
        .map(|t| crate::commands::output::TaskDeleteReceipt {
            id: t.id.as_uuid().to_string(),
            title: t.title.clone(),
        })
        .expect("resolved task exists");
    drop(state);
    app.engine
        .execute(StateCommand::DeleteTask { id: task_id })
        .await?;
    Ok(snapshot)
}

/// Resolves a task selector (the cascading selector, ADR 0009): exact
/// uuid → unique ≥8-char uuid prefix → exact live-title match. Ambiguity
/// and misses are typed errors carrying the candidate titles. Exact uuid
/// stays first, so existing scripts keep working; a uuid-shaped selector
/// that hits no live task falls through to prefix/title rather than
/// erroring (`UUIDv7` prefixes can collide within about a minute — the honest
/// answer is then the ambiguity error, not a silent mis-target).
pub(crate) fn resolve_task(state: &AppState, selector: &str) -> Result<TaskId, CommandError> {
    let mut live: Vec<&taskboard_domain::Task> =
        state.tasks.values().filter(|t| t.is_live()).collect();
    live.sort_by_key(|t| (t.stack, t.order, t.id));
    if let Ok(uuid) = uuid::Uuid::parse_str(selector) {
        let id = TaskId::from_uuid(uuid);
        if live.iter().any(|t| t.id == id) {
            return Ok(id);
        }
    }
    let candidates = |matched: &[&taskboard_domain::Task]| -> Vec<AmbiguousCandidate> {
        matched
            .iter()
            .map(|t| AmbiguousCandidate::new(&t.title, t.id.as_uuid().to_string()))
            .collect()
    };
    let prefix_hits: Vec<&taskboard_domain::Task> =
        crate::commands::uuid_prefix_hits(live.iter().copied(), selector, |t| t.id.as_uuid());
    match prefix_hits.len() {
        1 => return Ok(prefix_hits[0].id),
        n if n > 1 => {
            return Err(CommandError::AmbiguousTask {
                candidates: candidates(&prefix_hits),
            });
        }
        _ => {}
    }
    let title_hits: Vec<&taskboard_domain::Task> = live
        .iter()
        .filter(|t| t.title == selector)
        .copied()
        .collect();
    match title_hits.len() {
        0 => Err(CommandError::UnknownTask(selector.to_owned())),
        1 => Ok(title_hits[0].id),
        _ => Err(CommandError::AmbiguousTask {
            candidates: candidates(&title_hits),
        }),
    }
}

/// Exact-uuid match over *all* tasks (tombstones included) — the
/// delete-repeat affordance.
fn resolve_task_exact_any(state: &AppState, selector: &str) -> Result<TaskId, CommandError> {
    if let Ok(uuid) = uuid::Uuid::parse_str(selector) {
        let id = TaskId::from_uuid(uuid);
        if state.tasks.contains_key(&id) {
            return Ok(id);
        }
    }
    Err(CommandError::UnknownTask(selector.to_owned()))
}

/// The human-readable task list; under the resolved `standalone` backend
/// an informational footer names the outbox depth (presentation-only —
/// the JSON payload is unchanged).
#[must_use]
pub fn render_text_list(list: &TaskList, standalone: bool) -> String {
    let mut lines = Vec::new();
    for group in &list.stacks {
        // The live count rides the header in canonical digit form
        // (US-2/S1, chunk-1 D6): the anchor-card filter already sits at
        // the row source, so the rendered rows ARE the count — JSON
        // derives it from the tasks array too; this segment is
        // text-lane only.
        lines.push(format!("== {} ({}) ==", group.title, group.tasks.len()));
        for task in &group.tasks {
            let mut line = if task.done {
                format!("  [x] {}", task.title)
            } else {
                format!("  [ ] {}", task.title)
            };
            if let Some(due) = task.duedate {
                let _ = write!(line, "  (due {due})");
                // Banner glyphs (documented in the verb help): `!`
                // overdue, `~` due within DUE_SOON_HORIZON.
                match task.due_marker {
                    Some(crate::commands::output::DueMarker::Overdue) => {
                        let _ = write!(line, " !");
                    }
                    Some(crate::commands::output::DueMarker::DueSoon) => {
                        let _ = write!(line, " ~");
                    }
                    None => {}
                }
            }
            // The field-family segments: each omitted when absent, the
            // canonical domain text forms (never re-spelled here).
            if let Some(scheduled) = task.scheduled {
                let _ = write!(line, "  (starts {scheduled})");
            }
            if let Some(effort) = task.effort {
                let _ = write!(
                    line,
                    "  {}",
                    taskboard_domain::Effort::new(effort).text_form()
                );
            }
            if let Some(importance) = &task.importance {
                let _ = write!(line, "  {importance}");
            }
            if let Some(urgency) = &task.urgency {
                let _ = write!(line, "  {urgency}");
            }
            lines.push(line);
        }
    }
    lines.push(format!(
        "sync: {} ({} pending)",
        list.sync.phase, list.sync.pending_ops
    ));
    if let Some(note) = crate::commands::output::standalone_note(standalone, list.sync.pending_ops)
    {
        lines.push(note);
    }
    lines.join("\n")
}

/// The human `tasks show` render (chunk-1 D7): one `field: value` line
/// per present field, in `TaskShowView` order — canonical domain text
/// forms only (the receipt's spellings, never re-spelled here), absent
/// optionals omitted (the `render_text_list` field-family law).
#[must_use]
pub fn render_text_show(view: &TaskShowView) -> String {
    let mut lines = Vec::new();
    lines.push(format!("task: {}", view.id));
    lines.push(format!("title: {}", view.title));
    lines.push(format!(
        "state: {}",
        if view.done { "done" } else { "open" }
    ));
    lines.push(format!("stack: {} ({})", view.stack_title, view.stack_id));
    lines.push(format!("order: {}", view.order));
    if !view.labels.is_empty() {
        lines.push(format!("labels: {}", view.labels.join(", ")));
    }
    if !view.description.is_empty() {
        // The Markdown rides verbatim on its own lines (the field is
        // never absent, only empty — the honest null).
        lines.push("description:".to_owned());
        lines.extend(view.description.lines().map(str::to_owned));
    }
    if let Some(due) = view.duedate {
        let mut line = format!("due: {due}");
        // Banner glyphs (the `render_text_list` spellings): `!`
        // overdue, `~` due within DUE_SOON_HORIZON.
        match view.due_marker {
            Some(crate::commands::output::DueMarker::Overdue) => {
                let _ = write!(line, " !");
            }
            Some(crate::commands::output::DueMarker::DueSoon) => {
                let _ = write!(line, " ~");
            }
            None => {}
        }
        lines.push(line);
    }
    if let Some(scheduled) = view.scheduled {
        lines.push(format!("starts: {scheduled}"));
    }
    if let Some(effort) = view.effort {
        lines.push(format!(
            "effort: {}",
            taskboard_domain::Effort::new(effort).text_form()
        ));
    }
    if let Some(importance) = &view.importance {
        lines.push(format!("importance: {importance}"));
    }
    if let Some(urgency) = &view.urgency {
        lines.push(format!("urgency: {urgency}"));
    }
    if let Some(rule) = &view.rule {
        // The repeat receipt's canonical forms (pattern/bound/next/
        // paused — `render_text_repeat`'s shapes) as field lines: one
        // projection, two frontends; a second spelling would drift.
        lines.push(format!("repeats: {}", rule.pattern));
        if !rule.bound.is_empty() {
            lines.push(format!("bound: {}", rule.bound));
        }
        if let Some(next) = rule.next {
            lines.push(format!("next: {next}"));
        }
        if let Some(paused) = rule.paused_until {
            lines.push(format!("paused: {paused}"));
        }
    }
    lines.push(format!(
        "reminders: {}",
        if view.reminders_muted { "muted" } else { "on" }
    ));
    lines.push(format!(
        "tracked: {}",
        tracked_total_phrase(view.tracked_total_seconds)
    ));
    lines.join("\n")
}

/// The tracked-total phrase glue, mirroring the presentation fold's
/// canonical `{h}h {m}m {s}s` shapes (taskboard-ui-slint
/// `presentation::tracked_total_phrase` — zero-leading segments drop,
/// hours then minutes, seconds always) — mirrored with cite because the
/// CLI text lane must not reach into the UI crate's presentation module
/// for a phrase (chunk-1 D7). The fold consolidated onto
/// `taskboard_domain::tracked_total_seconds` (#1866); the phrase glue
/// remains deliberately mirrored per chunk-1 D7 — a single phrase home
/// would put UX copy in the domain crate, below the presentation layer.
#[must_use]
fn tracked_total_phrase(seconds: u64) -> String {
    let hours = seconds / 3600;
    let minutes = (seconds % 3600) / 60;
    let mut segments = Vec::new();
    if hours > 0 {
        segments.push(format!("{hours}h"));
    }
    if hours > 0 || minutes > 0 {
        segments.push(format!("{minutes}m"));
    }
    segments.push(format!("{}s", seconds % 60));
    segments.join(" ")
}

/// The human-readable mutation receipt.
#[must_use]
pub fn render_text_receipt(receipt: &MutationReceipt) -> String {
    let state = if receipt.done { "done" } else { "open" };
    let mut line = format!(
        "{} \"{}\" in {} at position {} ({})",
        receipt.id, receipt.title, receipt.stack_title, receipt.order, state
    );
    if !receipt.labels.is_empty() {
        let _ = write!(line, " [{}]", receipt.labels.join(", "));
    }
    line
}

/// The human-readable undo/redo receipt: the label when the published
/// window still carries it, the bare entry uuid otherwise (text is UX,
/// never asserted).
#[must_use]
pub fn render_text_undo(receipt: &JournalReceipt) -> String {
    let verb = match receipt.verb {
        JournalVerb::Undo => "undone",
        JournalVerb::Redo => "redone",
    };
    match &receipt.label {
        Some(label) => format!("{verb} \"{label}\" ({})", receipt.entry),
        None => format!("{verb} {}", receipt.entry),
    }
}

/// Undoes the last change (the journal line head, ADR 0019); the
/// engine's typed refusals (`NothingToUndo`, `TargetNotUndoable`, …)
/// pass through untouched.
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub async fn undo(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
) -> Result<JournalReceipt, CommandError> {
    with_core(config, store, async |app| undo_on(app).await).await
}

/// Redoes the last undone change (the head's newest child, ADR 0019).
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub async fn redo(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
    confirm: bool,
) -> Result<JournalReceipt, CommandError> {
    with_core(config, store, async move |app| redo_on(app, confirm).await).await
}

/// Jumps the undo line back to a `tasks history` row (D1ii W-6): the
/// bounded resolution over the published windows, then the exact
/// `UndoTo` dispatch.
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub async fn undo_to(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
    selector: &str,
) -> Result<JournalReceipt, CommandError> {
    let selector = selector.to_owned();
    with_core(config, store, async |app| undo_to_on(app, &selector).await).await
}

/// Redoes down a chosen abandoned branch (D1ii W-6): the bounded
/// resolution, then the exact `RedoTo` dispatch.
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub async fn redo_to(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
    selector: &str,
    confirm: bool,
) -> Result<JournalReceipt, CommandError> {
    let selector = selector.to_owned();
    with_core(config, store, async move |app| {
        redo_to_on(app, &selector, confirm).await
    })
    .await
}

/// Browses the journal history at the recorded bounded resolution
/// (D1ii W-5, I-4): a read over the published snapshot.
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub async fn history(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
) -> Result<taskboard_domain::UndoView, CommandError> {
    with_core(config, store, async |app| history_on_ok(app).await).await
}

/// The receipt for a journal verb: the outcome's entry id plus the
/// best-effort label from the published `UndoView.recent` window (the
/// just-touched entry is the most recently appended one, so it is
/// in-window in every reachable v1 case — the `Option` keeps the type
/// total without coupling to window arithmetic). Pure over the
/// snapshot (plan D1, #1231): the caller owns the one load.
fn journal_receipt(
    state: &AppState,
    verb: JournalVerb,
    entry: taskboard_domain::JournalId,
) -> JournalReceipt {
    journal_receipt_with_restore(state, verb, entry, None)
}

/// The receipt builder with the OD-1 restore facts (wave-1 chunk 3):
/// a `DeleteBoard` undo's outcome carries the restored board and its
/// bound posture; every other outcome carries none (the `--json` shape
/// is unchanged when the fields are absent).
fn journal_receipt_with_restore(
    state: &AppState,
    verb: JournalVerb,
    entry: taskboard_domain::JournalId,
    restored: Option<(taskboard_domain::BoardId, bool)>,
) -> JournalReceipt {
    let label = state
        .undo
        .recent
        .iter()
        .find(|l| l.id == entry)
        .map(|l| l.label.clone());
    JournalReceipt {
        verb,
        entry: entry.as_uuid().to_string(),
        label,
        restored_board: restored.map(|(board, _)| board.as_uuid().to_string()),
        restored_bound: restored.map(|(_, bound)| bound),
    }
}

/// The `tasks undo` step on a booted core (the REPL/session seam).
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub(crate) async fn undo_on(app: &crate::App) -> Result<JournalReceipt, CommandError> {
    match app.engine.execute(StateCommand::Undo).await? {
        // The OD-1 typed receipt (#357/#980): a `DeleteBoard` head
        // undoes into `UndoneBoardRestored` — the CLI receipt is
        // entry-addressed, so the board/bound facts ride chunk 3's
        // caption work; both outcomes share the passthrough.
        taskboard_domain::CommandOutcome::Undone { entry } => {
            let state = app.engine.shared_state().load_full();
            Ok(journal_receipt(&state, JournalVerb::Undo, entry))
        }
        // The OD-1 typed receipt (#357/#980): the restore facts ride
        // the receipt (the board and its bound posture — a pushed
        // delete's undo restores unbound).
        taskboard_domain::CommandOutcome::UndoneBoardRestored {
            entry,
            board,
            bound,
        } => {
            let state = app.engine.shared_state().load_full();
            Ok(journal_receipt_with_restore(
                &state,
                JournalVerb::Undo,
                entry,
                Some((board, bound)),
            ))
        }
        _ => unreachable!("Undo plans into Undone/UndoneBoardRestored and typed refusals only"),
    }
}

/// The `tasks redo` step on a booted core (the REPL/session seam).
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub(crate) async fn redo_on(
    app: &crate::App,
    consent: bool,
) -> Result<JournalReceipt, CommandError> {
    let consent = if consent {
        taskboard_domain::RedoConsent::Confirmed
    } else {
        taskboard_domain::RedoConsent::None
    };
    match app.engine.execute(StateCommand::Redo { consent }).await? {
        taskboard_domain::CommandOutcome::Redone { entry } => {
            let state = app.engine.shared_state().load_full();
            Ok(journal_receipt(&state, JournalVerb::Redo, entry))
        }
        _ => unreachable!("Redo plans into Redone and typed refusals only"),
    }
}

/// The `tasks history` projection over the published snapshot (D1ii
/// W-5, I-4): the windows as the engine derived them — typed ids,
/// labels, payloads; no engine command crosses the boundary (a browse
/// is a read, not an intent). The returned [`taskboard_domain::UndoView`]
/// is the same typed shape the picker mounts from (D-2's one
/// projection) and the serde payload `--json` decodes.
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub(crate) fn history_on(app: &crate::App) -> taskboard_domain::UndoView {
    let state = app.engine.shared_state().load_full();
    state.undo.clone()
}

/// The `Result`-shaped session seam (the dispatch lane's emit shape).
///
/// # Errors
///
/// Never fails today — the shape keeps the lane uniform.
pub(crate) fn history_on_ok(
    app: &crate::App,
) -> impl Future<Output = Result<taskboard_domain::UndoView, CommandError>> {
    std::future::ready(Ok(history_on(app)))
}

/// The human-readable history render: the head fact plus the two
/// bounded windows, newest first (text is UX, never asserted).
#[must_use]
pub fn render_text_history(view: &taskboard_domain::UndoView) -> String {
    let row = |label: &taskboard_domain::UndoLabel| match &label.payload {
        Some(payload) => format!("{}  {} — {payload}", label.id.as_uuid(), label.label),
        None => format!("{}  {}", label.id.as_uuid(), label.label),
    };
    let mut text = String::new();
    match &view.head_label {
        Some(head) => {
            let _ = writeln!(text, "head: {head}");
        }
        None => {
            let _ = writeln!(text, "head: (empty line)");
        }
    }
    let _ = writeln!(text, "undo steps (newest first):");
    for label in &view.recent {
        let _ = writeln!(text, "  {}", row(label));
    }
    let _ = writeln!(text, "branches:");
    for label in &view.branch_children {
        let _ = writeln!(text, "  {}", row(label));
    }
    text
}

/// The bounded journal-target resolution (D1ii W-6, D-4/I-3): a full
/// uuid or a unique ≥8-char prefix matched against the *published
/// projection's* windows only — what `tasks history` printed. The raw
/// journal never widens the bound; an ambiguous prefix refuses typed
/// before any dispatch.
///
/// # Errors
///
/// [`CommandError::UnknownJournalTarget`] for a miss (including any
/// prefix shorter than 8 chars — the honest bound is the grammar),
/// [`CommandError::AmbiguousJournalTarget`] for a multi-match.
pub(crate) fn resolve_journal_target(
    state: &taskboard_domain::AppState,
    selector: &str,
) -> Result<taskboard_domain::JournalId, CommandError> {
    // The two windows overlap (a walked entry rides both); the id
    // universe is the DEDUPED union — one row, one resolution hit.
    let mut universe: Vec<taskboard_domain::JournalId> = state
        .undo
        .recent
        .iter()
        .chain(state.undo.branch_children.iter())
        .map(|row| row.id)
        .collect();
    universe.sort();
    universe.dedup();
    if let Ok(uuid) = uuid::Uuid::parse_str(selector) {
        let id = taskboard_domain::JournalId::from_uuid(uuid);
        return if universe.contains(&id) {
            Ok(id)
        } else {
            Err(CommandError::UnknownJournalTarget {
                selector: selector.to_owned(),
            })
        };
    }
    let matches: Vec<taskboard_domain::JournalId> = if selector.len() >= 8 {
        universe
            .iter()
            .filter(|id| id.as_uuid().to_string().starts_with(selector))
            .copied()
            .collect()
    } else {
        Vec::new()
    };
    match matches.as_slice() {
        [one] => Ok(*one),
        _ => Err(if matches.is_empty() {
            CommandError::UnknownJournalTarget {
                selector: selector.to_owned(),
            }
        } else {
            CommandError::AmbiguousJournalTarget {
                candidates: matches.iter().map(|id| id.as_uuid().to_string()).collect(),
            }
        }),
    }
}

/// The `tasks undo to <id/prefix>` step on a booted core (the
/// REPL/session seam): the bounded resolution, then the exact
/// `UndoTo` dispatch (the picker's ancestor verb — the GUI parity
/// law, D-5). The engine's `TargetNotInLine` (a stale row) surfaces
/// untouched via `domain_error_kind`.
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub(crate) async fn undo_to_on(
    app: &crate::App,
    selector: &str,
) -> Result<JournalReceipt, CommandError> {
    let state = app.engine.shared_state().load_full();
    let target = resolve_journal_target(&state, selector)?;
    match app.engine.execute(StateCommand::UndoTo { target }).await? {
        taskboard_domain::CommandOutcome::Undone { entry } => {
            let state = app.engine.shared_state().load_full();
            Ok(journal_receipt(&state, JournalVerb::Undo, entry))
        }
        // The OD-1 typed receipt mid-walk (#357/#980, see `undo_on`).
        taskboard_domain::CommandOutcome::UndoneBoardRestored {
            entry,
            board,
            bound,
        } => {
            let state = app.engine.shared_state().load_full();
            Ok(journal_receipt_with_restore(
                &state,
                JournalVerb::Undo,
                entry,
                Some((board, bound)),
            ))
        }
        _ => unreachable!("UndoTo plans into Undone/UndoneBoardRestored and typed refusals only"),
    }
}

/// The `tasks redo to <id/prefix>` step on a booted core: the bounded
/// resolution, then the exact `RedoTo` dispatch (the picker's sibling
/// verb — the walk lands on the branch tip; the GUI parity law).
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub(crate) async fn redo_to_on(
    app: &crate::App,
    selector: &str,
    consent: bool,
) -> Result<JournalReceipt, CommandError> {
    let state = app.engine.shared_state().load_full();
    let target = resolve_journal_target(&state, selector)?;
    let consent = if consent {
        taskboard_domain::RedoConsent::Confirmed
    } else {
        taskboard_domain::RedoConsent::None
    };
    match app
        .engine
        .execute(StateCommand::RedoTo { target, consent })
        .await?
    {
        taskboard_domain::CommandOutcome::Redone { entry } => {
            let state = app.engine.shared_state().load_full();
            Ok(journal_receipt(&state, JournalVerb::Redo, entry))
        }
        _ => unreachable!("RedoTo plans into Redone and typed refusals only"),
    }
}

#[cfg(test)]
mod predicate_tests {
    use super::*;
    use taskboard_domain::BoardId;
    use uuid::Uuid;

    fn stack(raw: u128, title: &str, order: i64, deleted: bool) -> Stack {
        let mut s =
            crate::test_support::seed_stack(raw, BoardId::from(Uuid::from_u128(0xB0)), order);
        s.title = title.to_owned();
        s.deleted = deleted;
        s
    }

    fn task(
        raw: u128,
        stack_raw: u128,
        title: &str,
        order: i64,
    ) -> taskboard_domain::entities::Task {
        let mut t = crate::test_support::seed_task(
            raw,
            StackId::from_uuid(Uuid::from_u128(stack_raw)),
            order,
        );
        t.title = title.to_owned();
        t
    }

    fn state_with(
        stacks: &[Stack],
        boards: &[taskboard_domain::Board],
        tasks: &[taskboard_domain::entities::Task],
    ) -> AppState {
        let mut state = AppState::default();
        for s in stacks {
            state.stacks.insert(s.id, s.clone());
        }
        for b in boards {
            state.boards.insert(b.id, b.clone());
        }
        for t in tasks {
            state.tasks.insert(t.id, t.clone());
        }
        state
    }

    // ---- resolve_stack (the triage table, plan §3 #6) ----------------------

    /// Zero live stacks ⇒ the typed `NoStacks` refusal (the arm-0
    /// deletion survivor, M6 census).
    #[test]
    fn resolve_stack_with_no_live_stacks_refuses_no_stacks() {
        let state = state_with(&[stack(1, "gone", 0, true)], &[], &[]);
        assert!(matches!(
            resolve_stack(&state, None),
            Err(CommandError::NoStacks)
        ));
    }

    /// Exactly one live stack resolves without a selector.
    #[test]
    fn resolve_stack_with_one_live_stack_resolves_it() {
        let only = stack(1, "only", 0, false);
        let id = only.id;
        let state = state_with(&[stack(2, "gone", 1, true), only], &[], &[]);
        assert_eq!(resolve_stack(&state, None).expect("one live stack"), id);
    }

    /// Many live stacks without a selector are ambiguous, naming every
    /// candidate title in canonical `(order, id)` order.
    #[test]
    fn resolve_stack_with_many_live_stacks_is_ambiguous_naming_candidates() {
        let a = stack(1, "alpha", 0, false);
        let b = stack(2, "beta", 1, false);
        let state = state_with(&[b, a], &[], &[]);
        let err = resolve_stack(&state, None).expect_err("many live stacks");
        let CommandError::AmbiguousStack { candidates } = err else {
            panic!("many live stacks are the typed ambiguity, got {err:?}");
        };
        let titles: Vec<&str> = candidates.iter().map(|c| c.title.as_str()).collect();
        assert_eq!(titles, vec!["alpha", "beta"]);
    }

    /// An exact live-stack uuid wins; a uuid-shaped miss falls through
    /// to the title pass; an exact title matches.
    #[test]
    fn resolve_stack_uuid_wins_then_title_matches() {
        let a = stack(0x1234_5678_0000_0000_0000_0000_0000_0001, "alpha", 0, false);
        let id = a.id;
        let state = state_with(&[a, stack(2, "beta", 1, false)], &[], &[]);
        let full = id.as_uuid().to_string();
        assert_eq!(
            resolve_stack(&state, Some(&full)).expect("exact uuid"),
            id,
            "the live uuid hit resolves before the title pass"
        );
        // A uuid-shaped selector that hits nothing falls through to the
        // title pass (the resolve_task law), so an unparseable-but-live
        // title still resolves.
        let ghost = Uuid::from_u128(0xfeed).to_string();
        assert_eq!(
            resolve_stack(&state, Some("beta")).expect("exact title"),
            StackId::from_uuid(Uuid::from_u128(2))
        );
        assert!(matches!(
            resolve_stack(&state, Some(&ghost)),
            Err(CommandError::UnknownStack(_))
        ));
    }

    /// Duplicate titles across stacks are the typed ambiguity even with
    /// an exact selector; a tombstone never resolves (title pass
    /// included).
    #[test]
    fn resolve_stack_duplicate_titles_are_ambiguous_and_tombstones_invisible() {
        let a = stack(1, "twin", 0, false);
        let b = stack(2, "twin", 1, false);
        let dead = stack(3, "ghost", 2, true);
        let state = state_with(&[a, b, dead], &[], &[]);
        let err = resolve_stack(&state, Some("twin")).expect_err("two twins");
        assert!(matches!(err, CommandError::AmbiguousStack { .. }));
        assert!(matches!(
            resolve_stack(&state, Some("ghost")),
            Err(CommandError::UnknownStack(_))
        ));
    }

    /// The lifted prefix tier (#180): a unique ≥8-char case-insensitive
    /// uuid prefix resolves a stack after the exact-uuid leg; a shorter
    /// selector skips the tier; a tombstone's prefix never resolves.
    #[test]
    fn resolve_stack_accepts_unique_uuid_prefixes() {
        let a = stack(0x1234_5678_0000_0000_0000_0000_0000_0001, "alpha", 0, false);
        let id = a.id;
        let dead = {
            let mut s = stack(0x9999_0000_0000_0000_0000_0000_0000_0003, "buried", 2, true);
            s.deleted = true;
            s
        };
        let state = state_with(&[a, stack(2, "beta", 1, false), dead], &[], &[]);
        let full = id.as_uuid().to_string();
        assert_eq!(
            resolve_stack(&state, Some(&full)).expect("exact uuid stays first"),
            id
        );
        assert_eq!(
            resolve_stack(&state, Some(&full[..8])).expect("unique prefix"),
            id,
            "an 8-char prefix unique in the live set resolves"
        );
        // Case-insensitive: uuids render lowercase, the selector need not.
        assert_eq!(
            resolve_stack(&state, Some(&full[..8].to_uppercase())).expect("uppercase prefix"),
            id
        );
        // Below the 8-char floor the tier is skipped (a short selector
        // over a whole id universe is noise).
        assert!(matches!(
            resolve_stack(&state, Some(&full[..7])),
            Err(CommandError::UnknownStack(_))
        ));
        // The tombstone's prefix is invisible to the live filter.
        assert!(matches!(
            resolve_stack(&state, Some("99990000")),
            Err(CommandError::UnknownStack(_))
        ));
    }

    /// Several stacks sharing an 8-char prefix window are the typed
    /// ambiguity carrying the matched subset's title-uuid pairs (#180
    /// composed with #225 — the error alone disambiguates).
    #[test]
    fn resolve_stack_prefix_collision_is_typed_ambiguous_with_uuid_pairs() {
        let a = stack(
            0x1234_5670_0000_0000_0000_0000_0000_0001,
            "twin-a",
            0,
            false,
        );
        let b = stack(
            0x1234_5670_0000_0000_0000_0000_0000_0002,
            "twin-b",
            1,
            false,
        );
        let state = state_with(&[a, b], &[], &[]);
        let shared = StackId::from_uuid(Uuid::from_u128(0x1234_5670_0000_0000_0000_0000_0000_0001))
            .as_uuid()
            .to_string();
        let err = resolve_stack(&state, Some(&shared[..8])).expect_err("two prefix hits");
        let CommandError::AmbiguousStack { candidates } = &err else {
            panic!("a shared prefix is the typed ambiguity, got {err:?}");
        };
        assert_eq!(candidates.len(), 2);
        let titles: Vec<&str> = candidates.iter().map(|c| c.title.as_str()).collect();
        assert_eq!(titles, vec!["twin-a", "twin-b"]);
        assert_ne!(candidates[0].id, candidates[1].id, "uuids disambiguate");
    }

    // ---- resolve_target (the remap table, plan §3 #7) ----------------------

    /// Zero live *boards* remaps `NoStacks` onto the sanctioned
    /// zero-live-boards ambiguity (the empty-candidates shape).
    #[test]
    fn resolve_target_remaps_no_stacks_to_the_empty_board_ambiguity_when_boardless() {
        let state = state_with(&[], &[], &[]);
        assert!(matches!(
            resolve_target(&state, None),
            Err(CommandError::AmbiguousBoard { candidates }) if candidates.is_empty()
        ));
    }

    /// With a live board, the plain `NoStacks` answer stands (the
    /// `(err, _)` arm — the remap must not fire in the boardful world).
    #[test]
    fn resolve_target_keeps_no_stacks_when_a_board_is_live() {
        let state = state_with(&[], &[crate::test_support::seed_board(0xB1)], &[]);
        assert!(matches!(
            resolve_target(&state, None),
            Err(CommandError::NoStacks)
        ));
    }

    // ---- resolve_task / resolve_task_exact_any (plan §3 #10) ---------------

    fn tasks_state() -> AppState {
        let a = task(0x1234_5678_0000_0000_0000_0000_0000_0001, 0x51, "alpha", 0);
        let b = task(0x1234_5679_0000_0000_0000_0000_0000_0002, 0x51, "beta", 1);
        let tomb = {
            let mut t = task(0x9999_0000_0000_0000_0000_0000_0000_0003, 0x51, "buried", 2);
            t.deleted = true;
            t
        };
        state_with(&[], &[], &[a, b, tomb])
    }

    /// The uuid → unique ≥8-char prefix → title cascade, each leg's
    /// hit, ambiguity, and miss.
    #[test]
    fn resolve_task_cascade_hits_uuid_then_unique_prefix_then_title() {
        let state = tasks_state();
        let alpha_id =
            TaskId::from_uuid(Uuid::from_u128(0x1234_5678_0000_0000_0000_0000_0000_0001));
        let full = alpha_id.as_uuid().to_string();
        assert_eq!(resolve_task(&state, &full).expect("exact uuid"), alpha_id);
        assert_eq!(
            resolve_task(&state, &full[..8]).expect("unique prefix"),
            alpha_id,
            "an 8-char prefix unique in the live set resolves"
        );
        assert_eq!(
            resolve_task(&state, "beta").expect("exact title"),
            TaskId::from_uuid(Uuid::from_u128(0x1234_5679_0000_0000_0000_0000_0000_0002))
        );
    }

    /// A shared prefix is the typed ambiguity naming both titles; a
    /// short selector skips the prefix pass; a full miss is the typed
    /// unknown.
    #[test]
    fn resolve_task_ambiguous_prefix_and_short_selector_and_miss() {
        let state = tasks_state();
        // The two tasks share the "12345678"/"12345679" — craft a real
        // shared prefix instead: both uuids start "1234567" only (7
        // chars, below the gate). Use full-length prefix collision via
        // a dedicated twin pair.
        let twin_a = task(0x1234_5670_0000_0000_0000_0000_0000_0001, 0x51, "twin-a", 3);
        let twin_b = task(0x1234_5670_0000_0000_0000_0000_0000_0002, 0x51, "twin-b", 4);
        let mut state2 = state.clone();
        state2.tasks.insert(twin_a.id, twin_a);
        state2.tasks.insert(twin_b.id, twin_b);
        let shared = TaskId::from_uuid(Uuid::from_u128(0x1234_5670_0000_0000_0000_0000_0000_0001))
            .as_uuid()
            .to_string();
        let err = resolve_task(&state2, &shared[..8]).expect_err("two prefix hits");
        let CommandError::AmbiguousTask { candidates } = &err else {
            panic!("a shared prefix is the typed ambiguity, got {err:?}");
        };
        assert_eq!(candidates.len(), 2);
        // A sub-gate selector never enters the prefix pass: it goes
        // straight to titles.
        assert!(matches!(
            resolve_task(&state, "1234"),
            Err(CommandError::UnknownTask(_))
        ));
        assert!(matches!(
            resolve_task(&state, "nope"),
            Err(CommandError::UnknownTask(_))
        ));
    }

    /// Duplicate titles are the typed ambiguity with both candidates.
    #[test]
    fn resolve_task_duplicate_titles_are_ambiguous() {
        let mut state = AppState::default();
        let a = task(1, 0x51, "same", 0);
        let b = task(2, 0x51, "same", 1);
        state.tasks.insert(a.id, a);
        state.tasks.insert(b.id, b);
        let err = resolve_task(&state, "same").expect_err("two same titles");
        assert!(
            matches!(err, CommandError::AmbiguousTask { .. }),
            "duplicate titles name their candidates"
        );
    }

    /// The delete-repeat fallback: a tombstone resolves by exact uuid
    /// only, never by prefix or title.
    #[test]
    fn resolve_task_exact_any_hits_tombstones_by_exact_uuid_only() {
        let state = tasks_state();
        let tomb_id = TaskId::from_uuid(Uuid::from_u128(0x9999_0000_0000_0000_0000_0000_0000_0003));
        let full = tomb_id.as_uuid().to_string();
        assert_eq!(
            resolve_task_exact_any(&state, &full).expect("tombstone uuid"),
            tomb_id
        );
        // The live cascade refuses a tombstone's uuid-shaped selector
        // (the uuid-hit guard's `==` flip would return the *dead* id
        // instead of falling through — the observable flip).
        assert!(matches!(
            resolve_task(&state, &full),
            Err(CommandError::UnknownTask(_))
        ));
        // So does any well-formed uuid naming no live row.
        let ghost = Uuid::from_u128(0xdead_beef).to_string();
        assert!(matches!(
            resolve_task(&state, &ghost),
            Err(CommandError::UnknownTask(_))
        ));
        assert!(matches!(
            resolve_task_exact_any(&state, &full[..8]),
            Err(CommandError::UnknownTask(_))
        ));
        assert!(matches!(
            resolve_task_exact_any(&state, "buried"),
            Err(CommandError::UnknownTask(_))
        ));
    }

    /// US-3/S4 (D1ii D-4): two rows sharing an ≥8-char prefix refuse
    /// typed (`AmbiguousJournalTarget`) BEFORE any dispatch — the
    /// candidates carry their full uuids in deterministic order.
    #[test]
    fn us3_s4_ambiguous_prefix_refuses_before_dispatch() {
        let base = uuid::Uuid::parse_str("0f0e0d0c-0000-0000-0000-000000000000").unwrap();
        let mut state = AppState::default();
        state.undo.recent = vec![
            taskboard_domain::UndoLabel {
                id: taskboard_domain::JournalId::from_uuid(base),
                label: "created".to_owned(),
                payload: None,
                redo_delete: None,
                not_undoable: None,
            },
            taskboard_domain::UndoLabel {
                id: taskboard_domain::JournalId::from_uuid(
                    uuid::Uuid::parse_str("0f0e0d0c-1111-1111-1111-111111111111").unwrap(),
                ),
                label: "created".to_owned(),
                payload: None,
                redo_delete: None,
                not_undoable: None,
            },
        ];
        // The shared 8-char prefix: both rows match, refusal first.
        let err =
            resolve_journal_target(&state, "0f0e0d0c").expect_err("an ambiguous prefix refuses");
        let CommandError::AmbiguousJournalTarget { candidates } = &err else {
            panic!("the typed ambiguity refusal: {err:?}");
        };
        assert_eq!(candidates.len(), 2);
        assert!(
            candidates[0] <= candidates[1],
            "the candidates are in deterministic id order"
        );
        // A unique extension resolves.
        let unique = "0f0e0d0c-0";
        assert_eq!(
            resolve_journal_target(&state, unique)
                .expect("the extension disambiguates")
                .as_uuid(),
            base
        );
    }

    // ---- journal_receipt (plan §3 #11, the D1 `&AppState` seam) ------------

    /// An in-window recent entry yields its label; an absent entry is
    /// the total `None` (the `l.id == entry` flip makes the lookup
    /// never match — every positive case flips).
    #[test]
    fn journal_receipt_reads_the_label_from_the_recent_window() {
        use taskboard_domain::{JournalId, UndoLabel, UndoView};
        let mut state = AppState::default();
        let in_window = JournalId::from_uuid(Uuid::from_u128(1));
        let other = JournalId::from_uuid(Uuid::from_u128(2));
        state.undo = UndoView {
            redo_delete: None,
            recent: vec![
                UndoLabel {
                    id: in_window,
                    label: "renamed".to_owned(),
                    payload: None,
                    redo_delete: None,
                    not_undoable: None,
                },
                UndoLabel {
                    id: other,
                    label: "created".to_owned(),
                    payload: None,
                    redo_delete: None,
                    not_undoable: None,
                },
            ],
            ..UndoView::default()
        };
        let receipt = journal_receipt(&state, JournalVerb::Undo, in_window);
        assert_eq!(receipt.label.as_deref(), Some("renamed"));
        assert_eq!(receipt.verb, JournalVerb::Undo);
        assert_eq!(receipt.entry, in_window.as_uuid().to_string());
        let ghost = JournalId::from_uuid(Uuid::from_u128(3));
        assert!(
            journal_receipt(&state, JournalVerb::Redo, ghost)
                .label
                .is_none(),
            "an out-of-window entry carries no label"
        );
    }
}

#[cfg(test)]
mod engine_seam_tests {
    use super::*;
    use crate::test_support::standalone_boot_fixture;
    use taskboard_domain::BoardId;

    /// The board-directed triage (plan §3 #8): zero live boards keep
    /// the typed empty ambiguity; the arm deletions each move a row.
    #[tokio::test]
    async fn add_without_stack_on_a_boardless_core_refuses_the_empty_ambiguity() {
        let fixture = standalone_boot_fixture("pred-add0").await;
        let err = add_on(&fixture.app, "t".to_owned(), None)
            .await
            .expect_err("boardless");
        assert!(
            matches!(err, CommandError::AmbiguousBoard { ref candidates } if candidates.is_empty())
        );
        let _ = fixture.app.shutdown().await;
    }

    /// One live board captures into its Backlog: the receipt is the
    /// created task read back from the published state.
    #[tokio::test]
    async fn add_without_stack_captures_to_the_single_boards_backlog() {
        let fixture = standalone_boot_fixture("pred-add1").await;
        let outcome = fixture
            .app
            .engine
            .execute(StateCommand::CreateBoard {
                title: "solo".to_owned(),
                color: taskboard_domain::Color::new("0082c9"),
            })
            .await
            .expect("board mints");
        let CommandOutcome::CreatedBoard(_) = outcome else {
            panic!("CreateBoard always mints");
        };
        let receipt = add_on(&fixture.app, "t".to_owned(), None)
            .await
            .expect("captures");
        assert_eq!(receipt.title, "t");
        assert!(!receipt.done);
        let _ = fixture.app.shutdown().await;
    }

    /// The live-boards filter's own conjuncts (the `&&` flip): a
    /// tombstoned board and an archived board never count as capture
    /// targets — with one live board among them the capture still
    /// lands on it.
    #[tokio::test]
    async fn add_without_stack_counts_only_live_unarchived_boards() {
        let fixture = standalone_boot_fixture("pred-add-live").await;
        for (title, archived, deleted) in [
            ("live", false, false),
            ("archived", true, false),
            ("gone", false, true),
        ] {
            let CommandOutcome::CreatedBoard(id) = fixture
                .app
                .engine
                .execute(StateCommand::CreateBoard {
                    title: title.to_owned(),
                    color: taskboard_domain::Color::new("0082c9"),
                })
                .await
                .expect("board mints")
            else {
                panic!("CreateBoard always mints");
            };
            let edits = [
                StateCommand::SetBoardArchived {
                    board: id,
                    archived,
                },
                StateCommand::DeleteBoard { board: id },
            ];
            if archived {
                let _ = fixture.app.engine.execute(edits[0].clone()).await;
            }
            if deleted {
                let _ = fixture.app.engine.execute(edits[1].clone()).await;
            }
        }
        // One live capture target: the boardless add captures onto it
        // (the `&&` flip counts the archived/deleted rows, sees two,
        // and answers the ambiguity instead — the observable flip).
        let receipt = add_on(&fixture.app, "t".to_owned(), None)
            .await
            .expect("the live board is the only target");
        assert_eq!(receipt.title, "t");
        let _ = fixture.app.shutdown().await;
    }

    /// Two live boards without a stack are the typed ambiguity naming
    /// every candidate uuid (the `candidates()` map arm).
    #[tokio::test]
    async fn add_without_stack_on_two_boards_names_the_candidates() {
        let fixture = standalone_boot_fixture("pred-add2").await;
        for title in ["one", "two"] {
            let _ = fixture
                .app
                .engine
                .execute(StateCommand::CreateBoard {
                    title: title.to_owned(),
                    color: taskboard_domain::Color::new("0082c9"),
                })
                .await
                .expect("board mints");
        }
        let err = add_on(&fixture.app, "t".to_owned(), None)
            .await
            .expect_err("two boards");
        let CommandError::AmbiguousBoard { candidates } = err else {
            panic!("two boards are the typed ambiguity, got {err:?}");
        };
        assert_eq!(candidates.len(), 2);
        let _ = fixture.app.shutdown().await;
    }

    /// The #1356 pin: on a densely ordered stack, `--after <adjacent>`
    /// places the row immediately after the neighbour deterministically
    /// — the adjacency asserted from the canonical `(order, id)`
    /// sequence (not uuid luck), the orders renumbered dense. The
    /// cross-stack neighbour is the typed `MoveNeighbourMismatch`.
    #[tokio::test]
    async fn move_after_adjacent_is_deterministic_on_a_dense_stack() {
        let fixture = standalone_boot_fixture("pred-move-after").await;
        let CommandOutcome::CreatedBoard(board) = fixture
            .app
            .engine
            .execute(StateCommand::CreateBoard {
                title: "b".to_owned(),
                color: taskboard_domain::Color::new("0082c9"),
            })
            .await
            .expect("board mints")
        else {
            panic!("CreateBoard always mints");
        };
        let CommandOutcome::CreatedStack(stack) = fixture
            .app
            .engine
            .execute(StateCommand::CreateStack {
                board,
                title: "Inbox".to_owned(),
                order: 0,
            })
            .await
            .expect("stack mints")
        else {
            panic!("CreateStack always mints");
        };
        let stack_sel = stack.as_uuid().to_string();
        // The creation mint is `last + 1` — the dense regime the
        // absolute-order mint wedges on.
        for title in ["a", "b", "c"] {
            let _ = add_on(&fixture.app, title.to_owned(), Some(&stack_sel))
                .await
                .expect("dense add");
        }
        // Move `a` after its adjacent neighbour `b` — an occupied
        // absolute order, deterministically resolved through the gap
        // grammar.
        let _ = move_on(
            &fixture.app,
            "a",
            Some(&stack_sel),
            None,
            None,
            None,
            Some("b"),
        )
        .await
        .expect("the dense adjacent move");
        let state = fixture.app.engine.shared_state().load_full();
        let mut rows: Vec<&taskboard_domain::Task> = state
            .tasks
            .values()
            .filter(|t| t.is_live() && t.stack == stack)
            .collect();
        rows.sort_by_key(|t| (t.order, t.id));
        let titles: Vec<&str> = rows.iter().map(|t| t.title.as_str()).collect();
        assert_eq!(titles, ["b", "a", "c"], "a lands directly after b");
        let orders: Vec<i64> = rows.iter().map(|t| t.order).collect();
        assert_eq!(orders, [0, 1, 2], "the stack renumbers dense");
        drop(state);

        // A neighbour on another stack refuses typed — the reorder
        // grammar is same-stack, never a cross-stack guess.
        let CommandOutcome::CreatedStack(other) = fixture
            .app
            .engine
            .execute(StateCommand::CreateStack {
                board,
                title: "Second".to_owned(),
                order: 1,
            })
            .await
            .expect("second stack mints")
        else {
            panic!("CreateStack always mints");
        };
        let other_sel = other.as_uuid().to_string();
        let _ = add_on(&fixture.app, "x".to_owned(), Some(&other_sel))
            .await
            .expect("the second stack's row");
        let err = move_on(
            &fixture.app,
            "a",
            Some(&stack_sel),
            None,
            None,
            None,
            Some("x"),
        )
        .await
        .expect_err("the cross-stack neighbour refuses");
        assert!(matches!(err, CommandError::MoveNeighbourMismatch { .. }));
        let _ = fixture.app.shutdown().await;
    }

    /// The scoped move triage (plan §3 #9): colliding stack titles
    /// resolve through `--board`; a uuid outside the named board is the
    /// typed unknown; intra-board duplicate titles stay ambiguous; and
    /// `--board` without `--stack` is the usage-shape refusal.
    #[tokio::test]
    async fn move_scopes_through_the_board_and_refuses_out_of_scope() {
        let fixture = standalone_boot_fixture("pred-move").await;
        let mint_board = |title: &str| {
            let engine = &fixture.app.engine;
            let title = title.to_owned();
            async move {
                let CommandOutcome::CreatedBoard(id) = engine
                    .execute(StateCommand::CreateBoard {
                        title,
                        color: taskboard_domain::Color::new("0082c9"),
                    })
                    .await
                    .expect("board mints")
                else {
                    panic!("CreateBoard always mints");
                };
                id
            }
        };
        let a = mint_board("a").await;
        let b = mint_board("b").await;
        let mint_stack = |board: BoardId, title: &str| {
            let engine = &fixture.app.engine;
            let title = title.to_owned();
            async move {
                let CommandOutcome::CreatedStack(id) = engine
                    .execute(StateCommand::CreateStack {
                        board,
                        title,
                        order: 0,
                    })
                    .await
                    .expect("stack mints")
                else {
                    panic!("CreateStack always mints");
                };
                id
            }
        };
        let a_inbox = mint_stack(a, "Inbox").await;
        let b_inbox = mint_stack(b, "Inbox").await;
        // The task lands on a's Inbox by explicit uuid first.
        let _ = add_on(
            &fixture.app,
            "mover".to_owned(),
            Some(&a_inbox.as_uuid().to_string()),
        )
        .await
        .expect("explicit-stack add");

        // Scoped by board: "Inbox" resolves to b's stack (the collision
        // is the whole point of the filter — an unscoped title would
        // have been ambiguous across the two boards).
        let moved = move_on(
            &fixture.app,
            "mover",
            Some("Inbox"),
            Some(&b.as_uuid().to_string()),
            None,
            None,
            None,
        )
        .await
        .expect("scoped resolve");
        let state = fixture.app.engine.shared_state().load_full();
        let task = state
            .tasks
            .values()
            .find(|t| t.title == "mover")
            .expect("the moved task exists");
        assert_eq!(task.stack, b_inbox, "the scoped title resolved b's stack");
        let _ = moved;

        // A stack uuid outside the named board is the typed unknown.
        let err = move_on(
            &fixture.app,
            "mover",
            Some(&a_inbox.as_uuid().to_string()),
            Some(&b.as_uuid().to_string()),
            None,
            None,
            None,
        )
        .await
        .expect_err("out of scope");
        assert!(matches!(err, CommandError::UnknownStack(_)));

        // `--board` without `--stack` is the usage-shape refusal.
        let err = move_on(
            &fixture.app,
            "mover",
            None,
            Some(&b.as_uuid().to_string()),
            None,
            None,
            None,
        )
        .await
        .expect_err("board without stack");
        assert!(
            matches!(err, CommandError::AmbiguousStack { ref candidates } if candidates.is_empty())
        );
        let _ = fixture.app.shutdown().await;
    }

    /// A scoped *title* miss is the typed unknown (the zero-hit arm of
    /// the scoped triage — its deletion routes the miss onto the
    /// ambiguity arm's empty-candidates shape instead; the mutant
    /// evidence window's arm-0 deletion survivor).
    #[tokio::test]
    async fn move_scoped_title_miss_is_the_typed_unknown() {
        let fixture = standalone_boot_fixture("pred-move-miss").await;
        let CommandOutcome::CreatedBoard(c) = fixture
            .app
            .engine
            .execute(StateCommand::CreateBoard {
                title: "c".to_owned(),
                color: taskboard_domain::Color::new("0082c9"),
            })
            .await
            .expect("board mints")
        else {
            panic!("CreateBoard always mints");
        };
        let CommandOutcome::CreatedStack(solo) = fixture
            .app
            .engine
            .execute(StateCommand::CreateStack {
                board: c,
                title: "Solo".to_owned(),
                order: 0,
            })
            .await
            .expect("stack mints")
        else {
            panic!("CreateStack always mints");
        };
        let _ = add_on(
            &fixture.app,
            "mover".to_owned(),
            Some(&solo.as_uuid().to_string()),
        )
        .await
        .expect("the task lands on Solo");
        let err = move_on(
            &fixture.app,
            "mover",
            Some("Inbox"),
            Some(&c.as_uuid().to_string()),
            None,
            None,
            None,
        )
        .await
        .expect_err("no Inbox on c");
        assert!(
            matches!(err, CommandError::UnknownStack(_)),
            "a scoped title miss is the typed unknown, not the ambiguity shape"
        );
        let _ = fixture.app.shutdown().await;
    }
}
