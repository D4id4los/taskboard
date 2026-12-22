// SPDX-License-Identifier: AGPL-3.0-only
//! `taskboard boards` (ADR 0009): `list` is a direct remote read (no
//! core boot, no lock — the first-run discovery surface); `select` is
//! the one-time single-board binding ceremony: pre-validate against a
//! fresh listing, boot the core, refuse a rebind, bind (the engine mints
//! the tagged binding), and wait for the adoption cycle that settles the
//! board's own sync row.

use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

use taskboard_domain::{CommandOutcome, RemoteBoardId, StateCommand, SyncPhase, SyncStatus};

use crate::commands::output::{
    BoardDestructReceipt, BoardReceipt, BoardRosterRow, BoardsListEntry, BoardsRosterView,
    FilesPublishReceipt, PublishReceipt, ReconcileReceipt, SelectReceipt, SyncStatusView,
    UnbindReceipt,
};
use crate::commands::{CommandError, map_deck_error};
use crate::config::AppConfig;
use crate::secrets::CredentialStore;
use taskboard_sync_nextcloud::{DeckClient, DeckColor};

/// The crash-window sweep's rule tag (#150): typed tracing facts only,
/// never a user surface. Same tag text as the domain's `R-dup`.
const RULE_R_DUP: &str = "R-dup";

/// The publish/create color fallback when the stored (lenient) board
/// color is not valid hex (CLI-validated input makes this defensive).
/// The constant's home is the domain (the engine's Inbox creation uses
/// the same one default); this alias keeps the module's call sites
/// short.
use taskboard_domain::entities::DEFAULT_BOARD_COLOR;

/// Builds the Deck client from one resolved connector spec (D6-5): the
/// store is already keyed per identity, so the spec's `(server_url,
/// username)` pair selects the credential — the legacy scalar-accessor
/// constructor is gone with its last caller (all three migrated).
pub(crate) fn client_for_spec(
    spec: &crate::connectors::ConnectorSpec,
    store: &Arc<dyn CredentialStore>,
) -> Result<DeckClient, CommandError> {
    let password = store.load(&spec.server_url, &spec.username)?;
    Ok(DeckClient::new(
        &spec.server_url,
        &spec.username,
        password.expose(),
    )?)
}

/// Lists the server's boards (remote ids feed `boards select`).
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub async fn list(
    config: &AppConfig,
    store: &Arc<dyn CredentialStore>,
    connector: Option<&str>,
) -> Result<Vec<BoardsListEntry>, CommandError> {
    crate::commands::require_connector(config)?;
    // Resolution precedes IO (the routing pin): an unknown name refuses
    // before any client construction or network touch.
    let spec = crate::commands::resolve_connector(config, connector)?;
    let client = client_for_spec(&spec, store)?;
    let boards = client.boards().await.map_err(map_deck_error)?;
    let mut entries: Vec<BoardsListEntry> = boards
        .iter()
        .map(|b| BoardsListEntry {
            id: b.id,
            title: b.title.clone(),
            archived: b.archived,
            deleted: !b.is_live(),
        })
        .collect();
    entries.sort_by_key(|e| e.id);
    Ok(entries)
}

/// The `boards roster` one-shot: boots the core over [`with_core`] like
/// every core verb, then reads the published snapshot.
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub(crate) async fn roster(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
) -> Result<BoardsRosterView, CommandError> {
    crate::commands::tasks::with_core(config, store, async |app| Ok(roster_on(app))).await
}

/// `boards roster`: the local roster read. Pure — reads the published
/// snapshot and dispatches no `StateCommand` (the `tasks list_on`/
/// `show_on` seam shape).
///
/// The fold *shape* is re-housed from the GUI's per-account roster fold
/// (`taskboard-ui-slint/src/presentation.rs:6840` `files_board_roster`)
/// rather than called through it: that fold is card-relative by design —
/// it computes `ThisConnection`/`LocalOnly`/`OtherConnection` badges
/// against one account card plus GUI-only action fields, and its row
/// type drops the connector name entirely — while this verb's contract
/// is precisely the connector name, with no card to be relative to. The
/// shape's two load-bearing laws are kept: every *non-deleted* board
/// appears exactly once (the GUI fold's `!deleted` filter), and the
/// order is deterministic over the engine map's iteration order — here
/// bound boards grouped by connector name ascending, unbound boards
/// last, `(title, id)` inside a group. The channel tag is NOT
/// re-derived: it comes from the one shared structural detector,
/// `presentation::bound_channel_of` (the remote id's payload type IS
/// the channel; connector names are never consulted for it). One
/// channel derivation in the tree; one roster fold per frontend.
#[must_use]
pub(crate) fn roster_on(app: &crate::App) -> BoardsRosterView {
    let state = app.engine.shared_state().load_full();
    let mut rows: Vec<BoardRosterRow> = state
        .boards
        .values()
        .filter(|board| !board.deleted)
        .map(|board| {
            let channel = board.remote.as_ref().map(|binding| {
                match taskboard_ui_slint::presentation::bound_channel_of(&binding.board) {
                    taskboard_ui_slint::requests::BoardChannel::Deck => "deck",
                    taskboard_ui_slint::requests::BoardChannel::Files => "files",
                }
                .to_owned()
            });
            BoardRosterRow {
                id: board.id.as_uuid().to_string(),
                title: board.title.clone(),
                archived: board.archived,
                channel,
                connector: board
                    .remote
                    .as_ref()
                    .map(|binding| binding.connector.as_str().to_owned()),
            }
        })
        .collect();
    // Bound boards group by connector name (config-minted kebab,
    // ascending), unbound boards last, `(title, id)` inside a group. A
    // connector has exactly one channel structurally (the payload-type
    // law above), so the channel needs no key slot.
    rows.sort_by(|a, b| {
        a.connector
            .is_none()
            .cmp(&b.connector.is_none())
            .then_with(|| a.connector.cmp(&b.connector))
            .then_with(|| a.title.cmp(&b.title))
            .then_with(|| a.id.cmp(&b.id))
    });
    // The posture decision rides the App's config, which bootstrap
    // guarantees resolved *and validated* — an invalid connector name
    // is refused by `AppConfig::load`'s gate before any App exists, so
    // the inventory cannot fail here (the `standalone_note` precedent:
    // the posture is the caller's decision; the note is presentation).
    let standalone = crate::connectors::configured_connectors(&app.config)
        .map_or(true, |connectors| connectors.is_empty());
    let note = standalone.then(|| {
        "stand-alone: binding attribution appears once a sync connector is configured".to_owned()
    });
    BoardsRosterView { boards: rows, note }
}

/// The board color for `create`: lenient by domain design, with the
/// default constant when omitted (`publish` maps defensively via
/// `DeckColor::from_hex` with a fallback).
pub(crate) fn resolved_color(color: Option<&str>) -> taskboard_domain::Color {
    color.map_or_else(
        || taskboard_domain::Color::new(DEFAULT_BOARD_COLOR),
        taskboard_domain::Color::new,
    )
}

/// Creates a local board (the stand-alone first-run command; works
/// under both backends, always mints — titles are not uniqueness keys).
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub async fn create(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
    title: &str,
    color: Option<&str>,
) -> Result<BoardReceipt, CommandError> {
    let title = title.to_owned();
    let color = resolved_color(color);
    let color_str = color.as_str().to_owned();
    crate::commands::tasks::with_core(config, store, async |app| {
        create_on(app, title, color, color_str).await
    })
    .await
}

/// Renames a local board (both backends). The engine stamps the title
/// clock and enqueues the push op when the board is bound; a same-title
/// repeat is an accepted no-op (exit 0).
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub async fn rename(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
    board: Option<taskboard_domain::BoardId>,
    title: &str,
) -> Result<BoardReceipt, CommandError> {
    let title = title.to_owned();
    crate::commands::tasks::with_core(config, store, async |app| {
        rename_on(app, board, title).await
    })
    .await
}

/// The `boards create` steps on a booted core (the REPL/session seam;
/// public so the tier journeys drive the ceremony steps directly).
///
/// # Errors
///
/// [`CommandError`] — the engine's typed refusals (pass-through).
pub async fn create_on(
    app: &crate::App,
    title: String,
    color: taskboard_domain::Color,
    color_str: String,
) -> Result<BoardReceipt, CommandError> {
    let outcome = app
        .engine
        .execute(StateCommand::CreateBoard {
            title: title.clone(),
            color,
        })
        .await?;
    let CommandOutcome::CreatedBoard(board_id) = outcome else {
        // CreateBoard always mints (the planner's arm is total over its
        // inputs); any other accepted outcome is an engine contract
        // break, unreachable from user input.
        unreachable!("CreateBoard always returns CreatedBoard");
    };
    Ok(BoardReceipt {
        id: board_id.as_uuid().to_string(),
        title,
        color: color_str,
    })
}

/// The `boards rename` steps on a booted core (the REPL/session seam).
pub(crate) async fn rename_on(
    app: &crate::App,
    board: Option<taskboard_domain::BoardId>,
    title: String,
) -> Result<BoardReceipt, CommandError> {
    let board_id = crate::commands::resolve_board(&app.engine, board)?;
    app.engine
        .execute(StateCommand::RenameBoard {
            board: board_id,
            title: title.clone(),
        })
        .await?;
    board_receipt(app, board_id)
}

/// The live board's content and queued-op scope — the shared input of
/// the confirmation refusal and the landed receipt (one pre-count, one
/// truth).
struct BoardScope {
    stacks: usize,
    tasks: usize,
    labels: usize,
    pending_ops: usize,
    bound_remote: Option<u64>,
    /// Live descendant refs (the rows a future different-remote rebind
    /// wipes; a same-remote rebind re-adopts them).
    descendant_refs: usize,
}

/// Snapshots the scope from the booted core: the published state's live
/// content plus the engine's persisted outbox (the queue the delete
/// would cancel / the reset would clear).
async fn read_scope(
    engine: &taskboard_state::EngineHandle,
    board_id: taskboard_domain::BoardId,
) -> Result<BoardScope, CommandError> {
    let state = engine.shared_state().load_full();
    // The id resolved a moment ago; a miss means the board died between
    // resolve and scope-read (an engine contract break class, not user
    // input).
    let Some(board) = state.boards.get(&board_id) else {
        return Err(CommandError::Engine(Box::new(
            taskboard_state::ExecuteError::Rejected(taskboard_domain::CommandError::UnknownBoard(
                board_id,
            )),
        )));
    };
    let (board_id, bound_remote, stacks, tasks, board_labels, descendant_refs) = {
        let stacks: BTreeSet<taskboard_domain::StackId> = state
            .stacks
            .values()
            .filter(|s| s.board == board.id)
            .map(|s| s.id)
            .collect();
        let tasks: BTreeSet<taskboard_domain::TaskId> = state
            .tasks
            .values()
            .filter(|t| t.is_live() && stacks.contains(&t.stack))
            .map(|t| t.id)
            .collect();
        let labels: BTreeSet<taskboard_domain::LabelId> = state
            .labels
            .iter()
            .filter(|(_, l)| l.board == board.id && !l.deleted)
            .map(|(id, _)| *id)
            .collect();
        let descendant_refs = state
            .stacks
            .values()
            .filter(|s| s.board == board.id && !s.deleted && s.remote.is_some())
            .count()
            + state
                .tasks
                .values()
                .filter(|t| t.is_live() && stacks.contains(&t.stack) && t.remote.is_some())
                .count()
            + state
                .labels
                .iter()
                .filter(|(_, l)| l.board == board.id && !l.deleted && l.remote.is_some())
                .count();
        (
            board.id,
            board.remote.as_ref().and_then(|r| r.board.as_deck()),
            stacks,
            tasks,
            labels,
            descendant_refs,
        )
    };
    let labels = board_labels.len();
    drop(state);
    let persisted = taskboard_domain::SyncStateReader::read_state(engine)
        .await
        .map_err(|_| CommandError::Engine(Box::new(taskboard_state::ExecuteError::EngineGone)))?;
    let pending_ops = persisted
        .outbox
        .iter()
        .filter(|pending| match pending.op {
            taskboard_domain::LocalOp::UpdateBoard(id)
            | taskboard_domain::LocalOp::DeleteBoard(id) => id == board_id,
            taskboard_domain::LocalOp::CreateTask(id)
            | taskboard_domain::LocalOp::UpdateTask(id)
            | taskboard_domain::LocalOp::MoveTask(id)
            | taskboard_domain::LocalOp::DeleteTask(id)
            | taskboard_domain::LocalOp::AssignLabel(id, _)
            | taskboard_domain::LocalOp::UnassignLabel(id, _)
            | taskboard_domain::LocalOp::UpdateAppData(id) => tasks.contains(&id),
            taskboard_domain::LocalOp::CreateStack(id)
            | taskboard_domain::LocalOp::RenameStack(id)
            | taskboard_domain::LocalOp::MoveStack(id)
            | taskboard_domain::LocalOp::DeleteStack(id) => stacks.contains(&id),
            taskboard_domain::LocalOp::CreateLabel(id)
            | taskboard_domain::LocalOp::UpdateLabel(id)
            | taskboard_domain::LocalOp::DeleteLabel(id) => board_labels.contains(&id),
            // Ref-deletes carry their attribution board exactly — and
            // so does the task-less flush trigger.
            taskboard_domain::LocalOp::DeleteRemoteCard { board, .. }
            | taskboard_domain::LocalOp::DeleteRemoteStack { board, .. }
            | taskboard_domain::LocalOp::FlushBoardAppData(board) => board == board_id,
        })
        .count();
    Ok(BoardScope {
        stacks: stacks.len(),
        tasks: tasks.len(),
        labels,
        pending_ops,
        bound_remote,
        descendant_refs,
    })
}

/// The board's queued outbox ops (the move ceremony's quiescence
/// guard).
pub(crate) async fn pending_ops_of(
    engine: &taskboard_state::EngineHandle,
    board: taskboard_domain::BoardId,
) -> Result<usize, CommandError> {
    Ok(read_scope(engine, board).await?.pending_ops)
}

/// The shared ceremony body of `boards delete` / `boards reset`: refuse
/// without `--confirm` (typed, stating what would go), else dispatch and
/// report the landed counts.
async fn destruct_on(
    app: &crate::App,
    board_id: taskboard_domain::BoardId,
    verb: &'static str,
    confirm: bool,
    command: StateCommand,
) -> Result<BoardDestructReceipt, CommandError> {
    let scope = read_scope(&app.engine, board_id).await?;
    if !confirm {
        return Err(CommandError::ConfirmationRequired {
            verb: verb.to_owned(),
            stacks: scope.stacks,
            tasks: scope.tasks,
            labels: scope.labels,
            pending_ops: scope.pending_ops,
            bound: scope.bound_remote.is_some(),
        });
    }
    app.engine.execute(command).await?;
    Ok(BoardDestructReceipt {
        board: board_id.as_uuid().to_string(),
        verb: verb.to_owned(),
        stacks: scope.stacks,
        tasks: scope.tasks,
        labels: scope.labels,
        pending_ops: scope.pending_ops,
        bound_remote: scope.bound_remote,
    })
}

/// The `boards unbind` steps on a booted core: refuse without
/// `--confirm` (typed, stating the scope), else dispatch `UnbindBoard`
/// and report the landed receipt.
///
/// # Errors
///
/// [`CommandError`] — [`CommandError::UnbindConfirmationRequired`]
/// without `--confirm`, engine classes otherwise.
pub async fn unbind_on(
    app: &crate::App,
    board: Option<taskboard_domain::BoardId>,
    confirm: bool,
) -> Result<UnbindReceipt, CommandError> {
    let board_id = crate::commands::resolve_board(&app.engine, board)?;
    let scope = read_scope(&app.engine, board_id).await?;
    if !confirm {
        return Err(CommandError::UnbindConfirmationRequired {
            board: board_id.as_uuid().to_string(),
            bound_remote: scope.bound_remote,
            pending_ops: scope.pending_ops,
            descendant_refs: scope.descendant_refs,
        });
    }
    let outcome = app
        .engine
        .execute(StateCommand::UnbindBoard { board: board_id })
        .await?;
    let stranded_ops = match outcome {
        CommandOutcome::Unbound { stranded_ops } => stranded_ops,
        // Already unbound: the idempotent no-op receipt.
        CommandOutcome::NoOp => 0,
        other => unreachable!("UnbindBoard answers Unbound or NoOp, got {other:?}"),
    };
    Ok(UnbindReceipt {
        board: board_id.as_uuid().to_string(),
        bound_remote: scope.bound_remote,
        stranded_ops,
        kept_refs: scope.descendant_refs,
    })
}

/// The `boards reconcile` steps on a booted core: without `--confirm`,
/// the pure planner's counts ride the typed refusal (a count, not a
/// dry-run mode); with it, the pass lands and its counts are reported.
pub(crate) async fn reconcile_on(
    app: &crate::App,
    board: Option<taskboard_domain::BoardId>,
    confirm: bool,
) -> Result<ReconcileReceipt, CommandError> {
    let board_id = crate::commands::resolve_board(&app.engine, board)?;
    if !confirm {
        let state = app.engine.shared_state().load_full();
        let persisted = taskboard_domain::SyncStateReader::read_state(&app.engine)
            .await
            .map_err(|_| {
                CommandError::Engine(Box::new(taskboard_state::ExecuteError::EngineGone))
            })?;
        let (_, counts) = taskboard_domain::plan_reconcile(&state, &persisted.outbox, board_id);
        drop(state);
        return Err(CommandError::ReconcileConfirmationRequired {
            board: board_id.as_uuid().to_string(),
            stacks: counts.stacks,
            labels: counts.labels,
            tasks: counts.tasks,
            cancelled_ops: counts.cancelled_ops,
        });
    }
    let outcome = app
        .engine
        .execute(StateCommand::ReconcileByTitle { board: board_id })
        .await?;
    let (stacks, labels, tasks, cancelled_ops) = match outcome {
        CommandOutcome::Reconciled {
            stacks,
            labels,
            tasks,
            cancelled_ops,
        } => (stacks, labels, tasks, cancelled_ops),
        // Nothing to match: the idempotent zero-count receipt.
        CommandOutcome::NoOp => (0, 0, 0, 0),
        other => unreachable!("ReconcileByTitle answers Reconciled or NoOp, got {other:?}"),
    };
    Ok(ReconcileReceipt {
        board: board_id.as_uuid().to_string(),
        stacks,
        labels,
        tasks,
        cancelled_ops,
    })
}

/// The `boards color` steps on a booted core (the REPL/session seam).
pub(crate) async fn color_on(
    app: &crate::App,
    board: Option<taskboard_domain::BoardId>,
    color: taskboard_domain::Color,
) -> Result<BoardReceipt, CommandError> {
    let board_id = crate::commands::resolve_board(&app.engine, board)?;
    app.engine
        .execute(StateCommand::SetBoardColor {
            board: board_id,
            color,
        })
        .await?;
    board_receipt(app, board_id)
}

/// The `boards archive`/`boards unarchive` steps on a booted core.
pub(crate) async fn archive_on(
    app: &crate::App,
    board: Option<taskboard_domain::BoardId>,
    archived: bool,
) -> Result<BoardReceipt, CommandError> {
    let board_id = crate::commands::resolve_board(&app.engine, board)?;
    app.engine
        .execute(StateCommand::SetBoardArchived {
            board: board_id,
            archived,
        })
        .await?;
    board_receipt(app, board_id)
}

/// The `boards delete` steps on a booted core.
pub(crate) async fn delete_on(
    app: &crate::App,
    board: Option<taskboard_domain::BoardId>,
    confirm: bool,
) -> Result<BoardDestructReceipt, CommandError> {
    let board_id = crate::commands::resolve_board(&app.engine, board)?;
    destruct_on(
        app,
        board_id,
        "delete",
        confirm,
        StateCommand::DeleteBoard { board: board_id },
    )
    .await
}

/// The `boards reset` steps on a booted core.
pub(crate) async fn reset_on(
    app: &crate::App,
    board: Option<taskboard_domain::BoardId>,
    confirm: bool,
) -> Result<BoardDestructReceipt, CommandError> {
    let board_id = crate::commands::resolve_board(&app.engine, board)?;
    destruct_on(
        app,
        board_id,
        "reset",
        confirm,
        StateCommand::ResetBoard { board: board_id },
    )
    .await
}

/// The post-edit board projection shared by the edit-verb receipts,
/// rendered from the named board.
fn board_receipt(
    app: &crate::App,
    board_id: taskboard_domain::BoardId,
) -> Result<BoardReceipt, CommandError> {
    let state = app.engine.shared_state().load_full();
    let board = state.boards.get(&board_id).ok_or_else(|| {
        CommandError::Engine(Box::new(taskboard_state::ExecuteError::Rejected(
            taskboard_domain::CommandError::UnknownBoard(board_id),
        )))
    })?;
    Ok(BoardReceipt {
        id: board.id.as_uuid().to_string(),
        title: board.title.clone(),
        color: board.color.as_str().to_owned(),
    })
}

/// Sets the board color (both backends). Malformed input never reaches
/// here: clap's value parser makes it a usage error.
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub async fn color(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
    board: Option<taskboard_domain::BoardId>,
    color: taskboard_domain::Color,
) -> Result<BoardReceipt, CommandError> {
    crate::commands::tasks::with_core(config, store, async move |app| {
        color_on(app, board, color).await
    })
    .await
}

/// Archives (`true`) or unarchives (`false`) the board (both backends).
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub async fn archive(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
    board: Option<taskboard_domain::BoardId>,
    archived: bool,
) -> Result<BoardReceipt, CommandError> {
    crate::commands::tasks::with_core(config, store, async move |app| {
        archive_on(app, board, archived).await
    })
    .await
}

/// Deletes the board (both backends). The `--confirm` ceremony lives
/// here and in the session dispatcher; the domain command stays pure.
///
/// # Errors
///
/// [`CommandError`] — typed: [`CommandError::ConfirmationRequired`]
/// without `--confirm`, engine classes otherwise.
pub async fn delete(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
    board: Option<taskboard_domain::BoardId>,
    confirm: bool,
) -> Result<BoardDestructReceipt, CommandError> {
    crate::commands::tasks::with_core(config, store, async move |app| {
        delete_on(app, board, confirm).await
    })
    .await
}

/// Resets the board's local content (both backends); same ceremony as
/// [`delete`].
///
/// # Errors
///
/// [`CommandError`] — typed: [`CommandError::ConfirmationRequired`]
/// without `--confirm`, engine classes otherwise.
pub async fn reset(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
    board: Option<taskboard_domain::BoardId>,
    confirm: bool,
) -> Result<BoardDestructReceipt, CommandError> {
    crate::commands::tasks::with_core(config, store, async move |app| {
        reset_on(app, board, confirm).await
    })
    .await
}

/// Unbinds the board (both backends). The `--confirm` ceremony lives
/// here and in the session dispatcher; the domain command stays pure.
///
/// # Errors
///
/// [`CommandError`] — typed: [`CommandError::UnbindConfirmationRequired`]
/// without `--confirm`, engine classes otherwise.
pub async fn unbind(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
    board: Option<taskboard_domain::BoardId>,
    confirm: bool,
) -> Result<UnbindReceipt, CommandError> {
    crate::commands::tasks::with_core(config, store, async move |app| {
        unbind_on(app, board, confirm).await
    })
    .await
}

/// Reconciles the board's same-title duplicates (both backends); same
/// ceremony as [`unbind`].
///
/// # Errors
///
/// [`CommandError`] — typed: [`CommandError::ReconcileConfirmationRequired`]
/// without `--confirm`, engine classes otherwise.
pub async fn reconcile(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
    board: Option<taskboard_domain::BoardId>,
    confirm: bool,
) -> Result<ReconcileReceipt, CommandError> {
    crate::commands::tasks::with_core(config, store, async move |app| {
        reconcile_on(app, board, confirm).await
    })
    .await
}

/// The publish ceremony: create a fresh Deck board from the local one
/// and bind to it, letting the first cycle drain the outbox onto the
/// new board. A transport failure mid-ceremony is safe-but-messy: the
/// board may exist server-side unbound (retrying publishes a second
/// board; delete the orphan in the Nextcloud UI — the duplicate-create
/// crash-window backlog entry owns the general problem).
///
/// # Errors
///
/// [`CommandError`] — typed: the named-id board refusals /
/// `BoardAlreadyBound` (CLI-mapped), sync classes while the first cycle
/// settles.
pub async fn publish(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
    board: Option<taskboard_domain::BoardId>,
    timeout: Duration,
    connector: Option<&str>,
) -> Result<PublishReceipt, CommandError> {
    let (client, spec) = publish_prelude(&config, &store, connector)?;

    let sink =
        crate::bootstrap::resolve_notifier_sink(&config, crate::ui::FrontendPosture::Headless);
    let app =
        crate::bootstrap::bootstrap(config, store, sink, crate::ui::FrontendPosture::Headless)
            .await?;
    let result = publish_on(&app.engine, &client, board, timeout, &spec.name).await;
    let _ = app.shutdown().await;
    result
}

/// The pre-boot half of `boards publish` (the standalone gate + the
/// client construction): shared verbatim by the one-shot wrapper and
/// the session dispatcher.
///
/// # Errors
///
/// [`CommandError`] — typed: `SyncDisabled`, credential/transport
/// classes.
pub(crate) fn publish_prelude(
    config: &AppConfig,
    store: &Arc<dyn CredentialStore>,
    connector: Option<&str>,
) -> Result<(DeckClient, crate::connectors::ConnectorSpec), CommandError> {
    crate::commands::require_connector(config)?;
    // Resolution precedes IO; the client is built from the resolved
    // spec before the core boots (the same shape `select` uses).
    let spec = crate::commands::resolve_connector(config, connector)?;
    let client = client_for_spec(&spec, store)?;
    Ok((client, spec))
}

/// The publish steps on a booted core; the caller owns the shutdown
/// (the session dispatcher calls this directly against the session
/// core). The parameter is the engine handle, not the whole `App` —
/// the ceremony touches only the engine, so the settings UI arm runs
/// it against the workspace's engine without a bootable core.
pub(crate) async fn publish_on(
    engine: &taskboard_state::EngineHandle,
    client: &DeckClient,
    board: Option<taskboard_domain::BoardId>,
    timeout: Duration,
    connector: &taskboard_domain::ConnectorId,
) -> Result<PublishReceipt, CommandError> {
    let board_id = crate::commands::resolve_board(engine, board)?;
    let state = engine.shared_state().load_full();
    // The id resolved a moment ago; a miss means the board died between
    // resolve and read (an engine contract break class, not user input).
    let Some(local) = state.boards.get(&board_id) else {
        return Err(CommandError::Engine(Box::new(
            taskboard_state::ExecuteError::Rejected(taskboard_domain::CommandError::UnknownBoard(
                board_id,
            )),
        )));
    };
    // The bound-board guard folds into the engine's typed refusal
    // *shape* (one rule, one shape): the remote create must not run for
    // an already-bound board (that would publish a duplicate), and the
    // engine cannot see it until after the create. The bind below
    // remains the rule's only enforcer for the racy case.
    if let Some(current) = local.remote.as_ref() {
        return Err(CommandError::Engine(Box::new(
            taskboard_state::ExecuteError::Rejected(
                taskboard_domain::CommandError::BoardAlreadyBound {
                    board: board_id,
                    bound: current.board,
                },
            ),
        )));
    }
    let title = local.title.clone();
    // Defensive color mapping: the stored value is lenient, Deck's is
    // strict six-hex.
    let color = DeckColor::from_hex(local.color.as_str())
        .or_else(|_| DeckColor::from_hex(DEFAULT_BOARD_COLOR))
        .expect("the fallback constant is valid hex");
    drop(state);

    let created = client
        .create_board(&title, &color)
        .await
        .map_err(map_deck_error)?;

    // Bind locally, then nudge the engine: the next cycle's pull
    // matches by binding (merge, not duplicate) and the outbox drains
    // onto the fresh board. (A concurrent bind loses here as
    // `BoardAlreadyBound` / `RemoteBoardInUse` — the engine's rule.)
    let outcome = engine
        .execute(StateCommand::BindBoard {
            board: board_id,
            remote: RemoteBoardId::deck(created.id),
            connector: connector.clone(),
            // The publish posture (#1770): the ceremony's target is the
            // board this process just created — provably empty — so the
            // bind's fan-out must populate it with the local content.
            upload_local: true,
        })
        .await?;
    let wiped_refs = match outcome {
        CommandOutcome::Bound { wiped_refs } => (wiped_refs > 0).then_some(wiped_refs),
        CommandOutcome::NoOp => None,
        other => unreachable!("BindBoard answers Bound or NoOp, got {other:?}"),
    };
    // The W2 sweep (F-150b, #150): a crash between the create POST and
    // the BindBoard commit left an orphan board on the server; a re-run
    // published a second one. One listing, one compare: a live
    // same-title, same-color board stamped inside the ceremony window
    // is the orphan — keep the older board bound, ref-delete the rest.
    // A sweep failure never fails the publish (the ADR 0010 runbook
    // sentence stays the documented floor for anything it misses).
    let mut bound_remote = RemoteBoardId::deck(created.id);
    if let Err(sweep_err) = sweep_publish_orphans(
        engine,
        client,
        &title,
        &color,
        &created,
        connector,
        &mut bound_remote,
    )
    .await
    {
        tracing::warn!(
            rule = RULE_R_DUP,
            error = %sweep_err,
            "publish orphan sweep failed; the ADR 0010 runbook stays the floor"
        );
    }
    bind_nudge_wait_reconcile(engine, board_id, bound_remote, wiped_refs, timeout).await?;
    let state = engine.shared_state().load_full();
    let settled = state.boards[&board_id].clone();
    // The publish path mints its Deck number above; the payload is
    // Deck by construction.
    let bound_deck = bound_remote.as_deck().expect("publish mints Deck payloads");
    Ok(PublishReceipt {
        board: BoardsListEntry {
            id: bound_deck,
            title: created.title.clone(),
            archived: created.archived,
            deleted: !created.is_live(),
        },
        sync: SyncStatusView::new(state.sync.get(board_id).unwrap_or(&SyncStatus::default())),
        wiped_refs,
    })
    .map(|receipt| receipt_with_board(receipt, &settled))
}

/// The publish ceremony's W2 orphan sweep (#150, DEC-11/DEC-12): lists
/// the connector's boards once; every live board sharing the published
/// title's normalization and the minted color, stamped within the
/// 10-minute window ending at the just-created board's stamp, is a
/// crash-window orphan. Keep-older survivorship: the just-bound board
/// wins identity only when it is the oldest; otherwise the ceremony
/// rebinds to the oldest orphan (`UnbindBoard` + `BindBoard`, the
/// ceremony's typed refusals) and deletes every other candidate through
/// the client. `bound_remote` updates to the survivor so the single
/// nudge/wait targets the final binding.
///
/// # Errors
///
/// [`CommandError`] — pass-through: the caller degrades to today's
/// behavior (warn + continue), never failing the publish.
async fn sweep_publish_orphans(
    engine: &taskboard_state::EngineHandle,
    client: &DeckClient,
    title: &str,
    color: &DeckColor,
    created: &taskboard_sync_nextcloud::model::Board,
    connector: &taskboard_domain::ConnectorId,
    bound_remote: &mut RemoteBoardId,
) -> Result<(), CommandError> {
    let board_id = crate::commands::resolve_board(engine, None)?;
    let listed = client.boards().await?;
    let window_start = created.last_modified.saturating_sub(600);
    let orphans: Vec<&taskboard_sync_nextcloud::model::Board> = listed
        .iter()
        .filter(|board| {
            board.id != created.id
                && board.deleted_at == 0
                && taskboard_domain::reconcile::normalized_title(&board.title)
                    == taskboard_domain::reconcile::normalized_title(title)
                && board.color.as_str() == color.as_str()
                && board.last_modified >= window_start
                && board.last_modified <= created.last_modified
        })
        .collect();
    if orphans.is_empty() {
        return Ok(());
    }
    // Keep-older: the just-created board wins ties (DEC-5's bound-card
    // rule, board vocabulary — the binding is the identity here).
    let survivor = orphans
        .iter()
        .map(|board| board.last_modified)
        .fold(created.last_modified, std::cmp::Ord::min);
    if survivor < created.last_modified {
        // Rebind to the oldest orphan before the nudge: the ceremony's
        // single wait then targets the final binding (DEC-12).
        engine
            .execute(StateCommand::UnbindBoard { board: board_id })
            .await?;
        let oldest = orphans
            .iter()
            .min_by_key(|board| board.last_modified)
            .expect("non-empty above");
        engine
            .execute(StateCommand::BindBoard {
                board: board_id,
                remote: RemoteBoardId::deck(oldest.id),
                connector: connector.clone(),
                upload_local: false,
            })
            .await?;
        *bound_remote = RemoteBoardId::deck(oldest.id);
    }
    // Delete every non-survivor candidate: the orphans other than the
    // adopted one, plus the just-created board itself when the rebind
    // chose an older orphan (the created board loses identity).
    // The publish path mints Deck payloads only.
    let bound_deck = bound_remote.as_deck().expect("publish mints Deck payloads");
    let mut doomed: Vec<u64> = orphans
        .iter()
        .map(|board| board.id)
        .filter(|id| *id != bound_deck)
        .collect();
    if bound_deck != created.id {
        doomed.push(created.id);
    }
    for doomed_id in doomed {
        client.delete_board(doomed_id).await?;
        tracing::debug!(
            rule = RULE_R_DUP,
            orphan = doomed_id,
            "crash-window publish orphan deleted"
        );
    }
    Ok(())
}

/// Overlays the settled local board's title/flags onto the receipt (the
/// pull's field-wise merge may have adjusted the minted shell).
fn receipt_with_board(
    mut receipt: PublishReceipt,
    board: &taskboard_domain::Board,
) -> PublishReceipt {
    receipt.board.title.clone_from(&board.title);
    receipt.board.archived = board.archived;
    receipt.board.deleted = board.deleted;
    receipt
}

/// The direct local-to-Files publish (#764, journey US-1): bind a live
/// unbound local board straight onto the files-sync tier without ever
/// touching Deck — the exact ceremony the GUI roster's publish row
/// dispatches (round-7 D-7.3). Deck-first-then-move (`boards move
/// --to-files`) stays the CLI's only *remote* path; this verb never
/// creates a remote board. `--timeout-secs` budgets the bind await
/// only — the files actor picks the board up on its next cycle.
///
/// # Errors
///
/// [`CommandError`] — typed: [`CommandError::SyncDisabled`] when the
/// files lane is unconfigured (journey US-2/S1), the resolution /
/// gone / bind-refused classes (US-2/S2–S4) otherwise,
/// [`CommandError::SyncTimedOut`] when the bind await outlives its
/// budget.
pub async fn publish_to_files(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
    board: Option<taskboard_domain::BoardId>,
    timeout: Duration,
) -> Result<FilesPublishReceipt, CommandError> {
    // The lane guard rides the config, before any boot (the GUI
    // ceremony's guard order — the lane refuses before the state
    // snapshot; journey US-2/S1).
    files_bind_prelude(&config)?;
    let sink =
        crate::bootstrap::resolve_notifier_sink(&config, crate::ui::FrontendPosture::Headless);
    let app =
        crate::bootstrap::bootstrap(config, store, sink, crate::ui::FrontendPosture::Headless)
            .await?;
    let result = files_publish_steps(&app.engine, board, timeout).await;
    let _ = app.shutdown().await;
    result
}

/// The session twin's prelude (the REPL/daemon `boards_line` routing):
/// the same lane guard against the session's config, then the same
/// steps on the session core — one ceremony, two routings (D-5).
///
/// # Errors
///
/// [`CommandError`] — as [`publish_to_files`].
pub(crate) async fn publish_to_files_on(
    engine: &taskboard_state::EngineHandle,
    config: &AppConfig,
    board: Option<taskboard_domain::BoardId>,
    timeout: Duration,
) -> Result<FilesPublishReceipt, CommandError> {
    files_bind_prelude(config)?;
    files_publish_steps(engine, board, timeout).await
}

/// The lane guard, shared by both routings: `[files_sync]` enabled with
/// a resolvable anchor, else the typed lane-disabled refusal (journey
/// US-2/S1; no `BindBoard` is executed and the state tree is
/// untouched).
fn files_bind_prelude(config: &AppConfig) -> Result<(), CommandError> {
    if crate::bootstrap::files_sync_spawn_decision(config).is_none() {
        return Err(CommandError::SyncDisabled);
    }
    Ok(())
}

/// The files-publish steps on a booted core: the shared boards-family
/// resolution (US-2/S4, no new semantics), the extracted files bind
/// with its live-row refusal classes (US-2/S2–S3, in
/// [`files_bind_on`]), and the receipt read-back (US-1/S4).
async fn files_publish_steps(
    engine: &taskboard_state::EngineHandle,
    board: Option<taskboard_domain::BoardId>,
    timeout: Duration,
) -> Result<FilesPublishReceipt, CommandError> {
    // The gone/refused classes (unknown, soft-deleted, archived,
    // already-bound) all refuse inside `files_bind_on` — its live-row
    // check runs before the bind, so the timeout never masks a refusal
    // as `SyncTimedOut`.
    let board_id = crate::commands::resolve_board(engine, board)?;
    tokio::time::timeout(timeout, files_bind_on(engine, board_id))
        .await
        .map_err(|_| CommandError::SyncTimedOut)??;
    // The receipt read-back (US-1/S4): a fresh snapshot, structural
    // fields only — the files remote id minted from the board's own
    // uuid, the board's live flags.
    let state = engine.shared_state().load_full();
    // The journey's US-1/S4 escape: a read-back miss surfaces as the
    // typed error path, never a panic — the bind already committed, so
    // a rerun lands in the US-2/S2 already-bound refusal naming it.
    let Some(settled) = state.boards.get(&board_id) else {
        return Err(engine_rejected(
            taskboard_domain::CommandError::UnknownBoard(board_id),
        ));
    };
    let Some(binding) = settled.remote.as_ref() else {
        return Err(CommandError::Unreachable);
    };
    let files_remote_id = binding.board.as_files().ok_or(CommandError::Unreachable)?;
    Ok(FilesPublishReceipt {
        board_id: board_id.as_uuid().to_string(),
        files_remote_id: files_remote_id.to_string(),
        title: settled.title.clone(),
        archived: settled.archived,
        deleted: settled.deleted,
        sync: SyncStatusView::new(state.sync.get(board_id).unwrap_or(&SyncStatus::default())),
    })
}

/// The extracted files-bind ceremony (D-2): the GUI roster's
/// `publish_board_to_files` guard ② ③ plus the `BindBoard` assign step,
/// moved verbatim out of `ui_requests.rs` so the GUI arm and the CLI
/// verb cannot mint differently. The caller owns the lane guard (its
/// timing — before the state snapshot — is pinned by the GUI seam
/// test).
///
/// # Errors
///
/// [`CommandError`] — typed: the gone classes
/// (`UnknownBoard`/`BoardDeleted`/[`CommandError::BoardArchived`]),
/// `BoardAlreadyBound` (deck-bound and files-bound refuse alike), the
/// engine's pass-through classes otherwise. The `BindBoard` outcome is
/// contract-checked (`Bound`/`NoOp`) and discarded — both callers read
/// the committed fact back from the state snapshot.
pub(crate) async fn files_bind_on(
    engine: &taskboard_state::EngineHandle,
    board: taskboard_domain::BoardId,
) -> Result<(), CommandError> {
    let state = engine.shared_state().load();
    let row = match state.boards.get(&board) {
        None => {
            return Err(engine_rejected(
                taskboard_domain::CommandError::UnknownBoard(board),
            ));
        }
        Some(b) if b.deleted => {
            return Err(engine_rejected(
                taskboard_domain::CommandError::BoardDeleted(board),
            ));
        }
        Some(b) if b.archived => return Err(CommandError::BoardArchived { board }),
        Some(b) => b,
    };
    if let Some(current) = row.remote.as_ref() {
        return Err(engine_rejected(
            taskboard_domain::CommandError::BoardAlreadyBound {
                board,
                bound: current.board,
            },
        ));
    }
    drop(state);
    let outcome = engine
        .execute(StateCommand::BindBoard {
            board,
            remote: RemoteBoardId::files(board.as_uuid()),
            connector: taskboard_domain::ConnectorId::from_kebab(
                crate::bootstrap::FILES_SYNC_CONNECTOR_NAME,
            )
            .expect("FILES_SYNC_CONNECTOR_NAME is kebab"),
            upload_local: false,
        })
        .await?;
    match outcome {
        CommandOutcome::Bound { .. } | CommandOutcome::NoOp => Ok(()),
        other => unreachable!("BindBoard answers Bound or NoOp, got {other:?}"),
    }
}

/// The engine-rejection shape the boards family folds prelude refusals
/// into (one rule, one shape — `publish_on`'s precedent).
fn engine_rejected(err: taskboard_domain::CommandError) -> CommandError {
    CommandError::Engine(Box::new(taskboard_state::ExecuteError::Rejected(err)))
}

/// The binding ceremony: pre-validate (fresh listing, the validated
/// entry feeds the mint) → boot → resolve-or-mint the local board →
/// `BindBoard` → nudge → wait for that board's adoption → automatic
/// reconcile → receipt. With a live unbound local board and no
/// `--bind-local-board`, plain select refuses (`LocalBoardExists`); the
/// fresh-install path mints a shell board from the remote's title and
/// binds it (D3-1).
///
/// # Errors
///
/// [`CommandError`] — typed: [`CommandError::UnknownBoard`] before any
/// core boot, [`CommandError::LocalBoardExists`] for the ceremony gate,
/// the engine's typed refusals in pass-through
/// ([`CommandError::Engine`] wrapping `UnknownBoard` / `BoardDeleted` /
/// `BoardAlreadyBound` / `RemoteBoardInUse`),
/// [`CommandError::SyncFailed`]/[`CommandError::SyncTimedOut`] while
/// waiting for adoption.
pub async fn select(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
    board: u64,
    local_board: Option<taskboard_domain::BoardId>,
    timeout: Duration,
    bind_local_board: bool,
    connector: Option<&str>,
) -> Result<SelectReceipt, CommandError> {
    let (entry, spec) = select_prelude(&config, &store, board, connector).await?;

    let sink =
        crate::bootstrap::resolve_notifier_sink(&config, crate::ui::FrontendPosture::Headless);
    let app =
        crate::bootstrap::bootstrap(config, store, sink, crate::ui::FrontendPosture::Headless)
            .await?;
    let result = select_on(
        &app,
        entry,
        timeout,
        bind_local_board,
        local_board,
        &spec.name,
    )
    .await;
    let _ = app.shutdown().await;
    result
}

/// The pre-boot half of `boards select` (the standalone gate + the
/// fresh-listing pre-validation): shared verbatim by the one-shot
/// wrapper and the session dispatcher. Returns the validated listing
/// entry and the resolved connector spec — its real title feeds the
/// fresh path's mint (D3-1), its name the bind's tag (D6-1).
///
/// # Errors
///
/// [`CommandError`] — typed: `SyncDisabled`, credential/transport
/// classes, [`CommandError::UnknownBoard`].
pub async fn select_prelude(
    config: &AppConfig,
    store: &Arc<dyn CredentialStore>,
    board: u64,
    connector: Option<&str>,
) -> Result<(BoardsListEntry, crate::connectors::ConnectorSpec), CommandError> {
    crate::commands::require_connector(config)?;
    // Resolution precedes IO: which connector's listing pre-validates
    // the id is decided before any client construction.
    let spec = crate::commands::resolve_connector(config, connector)?;
    let client = client_for_spec(&spec, store)?;
    let listing = client.boards().await.map_err(map_deck_error)?;
    let entry = validated_listing_entry(&listing, board);
    entry
        .map(|entry| (entry, spec))
        .ok_or(CommandError::UnknownBoard(board))
}

/// The fresh-listing pre-validation predicate, extracted pure (plan D2,
/// #1231): the listing-find conjuncts (`b.id == board && !b.archived &&
/// b.is_live()`) decide which remote board the bind ceremony may mint
/// from. The IO shell around it (`select_prelude`) stays
/// integration-tier; this predicate is unit-reachable without a client.
fn validated_listing_entry(
    listing: &[taskboard_sync_nextcloud::model::Board],
    board: u64,
) -> Option<BoardsListEntry> {
    listing
        .iter()
        .find(|b| b.id == board && !b.archived && b.is_live())
        .map(|b| BoardsListEntry {
            id: b.id,
            title: b.title.clone(),
            archived: b.archived,
            deleted: !b.is_live(),
        })
}

/// The bind ceremony's shared tail (D3-7): nudge the engine
/// (`RequestSync` — no targeted send exists anymore), wait for *this*
/// board's adoption, then run the ungated automatic reconcile (D3-8).
/// `wiped_refs` rides the receipt only when the bind actually cleared
/// some.
async fn bind_nudge_wait_reconcile(
    engine: &taskboard_state::EngineHandle,
    board_id: taskboard_domain::BoardId,
    remote: RemoteBoardId,
    wiped_refs: Option<usize>,
    timeout: Duration,
) -> Result<SelectReceipt, CommandError> {
    // The board-row snapshot for the freshness decision, taken before
    // the nudge (the S0 guard: a stale persisted phase must not mask
    // the fresh cycle).
    let startup_row = engine
        .shared_state()
        .load_full()
        .sync
        .get(board_id)
        .cloned();
    // The nudge: the engine fans `SyncNow` to every registered connector
    // and marks the bound boards `Syncing`. A connector-less core
    // answers `NoOp` — the honest `sync-unavailable` class.
    let outcome = engine.execute(StateCommand::RequestSync).await?;
    if outcome == CommandOutcome::NoOp {
        return Err(CommandError::SyncUnavailable);
    }
    let view = wait_for_adoption(engine, board_id, remote, startup_row.as_ref(), timeout).await?;
    // The automatic post-adoption reconcile (ungated: the operator's
    // consent was the ceremony itself). A settled same-title sibling
    // merges here; a `NoOp` is the common shape.
    let _reconciled = engine
        .execute(StateCommand::ReconcileByTitle { board: board_id })
        .await?;
    Ok(SelectReceipt {
        board: view.board,
        sync: view.sync,
        wiped_refs,
    })
}

/// Runs the binding steps on a booted core; the caller owns the
/// shutdown (the session dispatcher calls this directly against the
/// session core). `entry` is the pre-validated listing entry; `flag`
/// (`--board`) names the local board when the operator pinned one.
///
/// # Errors
///
/// [`CommandError`] — typed, see [`select`].
pub async fn select_on(
    app: &crate::App,
    entry: BoardsListEntry,
    timeout: Duration,
    bind_local_board: bool,
    flag: Option<taskboard_domain::BoardId>,
    connector: &taskboard_domain::ConnectorId,
) -> Result<SelectReceipt, CommandError> {
    let remote = RemoteBoardId::deck(entry.id);
    // Resolution (D3-7): the `--board` flag wins; else the single live
    // board; else — and only for a board-less install — the fresh path
    // mints a shell from the remote's real title (D3-1).
    let resolved = match flag {
        Some(id) => Some(id),
        None => crate::commands::resolve_board_or_none_for_bind(app)?,
    };
    // The ceremony gate (`LocalBoardExists`): a live *unbound* local
    // board needs `--bind-local-board` before a bind merges remote
    // content alongside it. The engine cannot know the operator's
    // intent; the flag gate is UX policy, caller-owned (DF-2).
    if let Some(board_id) = resolved {
        let state = app.engine.shared_state().load_full();
        let unbound_live = state
            .boards
            .get(&board_id)
            .is_some_and(|b| !b.deleted && b.remote.is_none());
        drop(state);
        if unbound_live && !bind_local_board {
            return Err(CommandError::LocalBoardExists);
        }
    }
    let board_id = match resolved {
        Some(board_id) => board_id,
        None => mint_fresh_board(app, &entry).await?,
    };

    // Resolve-or-mint is done; the engine's typed refusals are the only
    // board-state rule from here (one rule, one home).
    let outcome = app
        .engine
        .execute(StateCommand::BindBoard {
            board: board_id,
            remote,
            connector: connector.clone(),
            upload_local: false,
        })
        .await?;
    match outcome {
        // Same-remote re-select: the row is already settled — immediate
        // receipt from current state, no wait.
        CommandOutcome::NoOp => {
            let state = app.engine.shared_state().load_full();
            let settled = &state.boards[&board_id];
            Ok(SelectReceipt {
                board: BoardsListEntry {
                    id: entry.id,
                    title: settled.title.clone(),
                    archived: settled.archived,
                    deleted: settled.deleted,
                },
                sync: SyncStatusView::new(
                    state.sync.get(board_id).unwrap_or(&SyncStatus::default()),
                ),
                wiped_refs: None,
            })
        }
        CommandOutcome::Bound { wiped_refs } => {
            let receipt = bind_nudge_wait_reconcile(
                &app.engine,
                board_id,
                remote,
                (wiped_refs > 0).then_some(wiped_refs),
                timeout,
            )
            .await?;
            Ok(receipt)
        }
        other => unreachable!("BindBoard answers Bound or NoOp, got {other:?}"),
    }
}

/// The fresh-install path (D3-1): mint a shell board from the
/// remote's real title and bind it — the pull then merges by binding
/// (`RULE_R6`) and the epoch-clock shell adopts the remote's
/// title/color/archived.
async fn mint_fresh_board(
    app: &crate::App,
    entry: &BoardsListEntry,
) -> Result<taskboard_domain::BoardId, CommandError> {
    let outcome = app
        .engine
        .execute(StateCommand::CreateBoard {
            title: entry.title.clone(),
            color: taskboard_domain::Color::new(DEFAULT_BOARD_COLOR),
        })
        .await?;
    let CommandOutcome::CreatedBoard(board_id) = outcome else {
        // CreateBoard always mints (the planner's arm is total over its
        // inputs); unreachable from user input.
        unreachable!("CreateBoard always returns CreatedBoard");
    };
    Ok(board_id)
}

/// Predicate-polls (event-driven with a polling fallback) until *this
/// board's* sync row settles fresh (D3-11), a fresh sync failure lands,
/// or the deadline expires. Freshness is decided against the pre-nudge
/// snapshot of that board's row (the status is persisted and hydrated
/// at boot, so a board can boot carrying an old phase that nothing
/// clears until a cycle settles). Binding-present stays a conjunct of
/// success (the receipt promises both).
async fn wait_for_adoption(
    engine: &taskboard_state::EngineHandle,
    board: taskboard_domain::BoardId,
    remote: RemoteBoardId,
    startup_row: Option<&SyncStatus>,
    timeout: Duration,
) -> Result<SelectReceipt, CommandError> {
    let mut signals = engine.subscribe();
    let mut seen_signal = false;
    let deadline = Instant::now() + timeout;
    loop {
        let state = engine.shared_state().load_full();
        let row = state.sync.get(board);
        let phase = row.map_or(SyncPhase::Idle, |r| r.phase);
        let fresh_settled = phase != SyncPhase::Syncing && (seen_signal || row != startup_row);
        let binding_present = state
            .boards
            .get(&board)
            .is_some_and(|b| !b.deleted && b.remote.as_ref().map(|r| r.board) == Some(remote));
        if fresh_settled && phase == SyncPhase::Idle && binding_present {
            let adopted = &state.boards[&board];
            // The select ceremony mints its Deck number (the publish
            // path's payload); Deck by construction.
            let remote_deck = remote
                .as_deck()
                .expect("select adopts the publish path's Deck payload");
            return Ok(SelectReceipt {
                board: BoardsListEntry {
                    id: remote_deck,
                    title: adopted.title.clone(),
                    archived: adopted.archived,
                    deleted: adopted.deleted,
                },
                sync: SyncStatusView::new(row.unwrap_or(&SyncStatus::default())),
                wiped_refs: None,
            });
        }
        // Fresh `Offline` is the outage verdict (k7), the adoption
        // loop's sibling of the `sync` verb's classifier: the engine
        // holds `Offline` on a lost connector's boards for the episode,
        // so a settled-but-not-idle row is the network failure — not
        // patience worth waiting out to `SyncTimedOut`.
        let fresh_failure =
            fresh_settled && matches!(phase, SyncPhase::Failed { .. } | SyncPhase::Offline);
        if fresh_failure {
            let error = match phase {
                SyncPhase::Failed { last_error } => last_error,
                _ => taskboard_domain::SyncErrorKind::Network,
            };
            return Err(CommandError::SyncFailed(error));
        }
        if Instant::now() >= deadline {
            tracing::warn!("board adoption timed out");
            return Err(CommandError::SyncTimedOut);
        }
        // Signals prompt an early re-check; the 200 ms poll is the
        // fallback if events lag.
        if tokio::time::timeout(Duration::from_millis(200), signals.recv())
            .await
            .is_ok()
        {
            seen_signal = true;
        }
    }
}

/// The twin's config-side precondition resolution (US-10, D-11): the
/// named connector configured (`UnknownConnector`), Deck-typed
/// (`RebindTargetNotDeck`), the name kebab-mintable. Pure over the
/// config — a refusal here precedes any IO (the engine verb's own
/// refusal set gates the binding half).
pub(crate) fn rebind_target(
    config: &AppConfig,
    target: &str,
) -> Result<taskboard_domain::ConnectorId, CommandError> {
    use crate::config::SyncBackend;
    let entry = config
        .sync
        .connectors
        .iter()
        .flatten()
        .find(|entry| entry.name == target)
        .ok_or_else(|| CommandError::UnknownConnector {
            name: target.to_owned(),
        })?;
    if entry.backend != SyncBackend::Nextcloud {
        return Err(CommandError::RebindTargetNotDeck {
            name: target.to_owned(),
        });
    }
    taskboard_domain::ConnectorId::from_kebab(target).map_err(|_| CommandError::UnknownConnector {
        name: target.to_owned(),
    })
}

/// The `boards move --to-connection` ceremony (the files-sync-status
/// plan US-10, D-11; the settings arm's twin): the config-side
/// preconditions resolve typed before any IO — ① the named connector
/// configured (`UnknownConnector`), ② Deck-typed
/// (`RebindTargetNotDeck`) — then the engine verb's own refusal set
/// gates the binding half (the board live, the binding Deck-typed, a
/// different connector: `NotDeckBound` / `UnknownBoard` /
/// `BoardDeleted`, the settings arm's ②–④ stated engine-side). The
/// verb is atomic: the connector re-targets, the remote Deck id is
/// preserved verbatim, no unowned window.
pub(crate) async fn rebind_deck_to_deck(
    app: &crate::App,
    config: &AppConfig,
    board: taskboard_domain::BoardId,
    target: &str,
) -> Result<crate::commands::output::RebindReceipt, CommandError> {
    use crate::commands::output::RebindReceipt;
    let target_id = rebind_target(config, target)?;
    // The unchanged remote id is the one datum the verb cannot derive
    // itself — read the binding, refuse typed when there is no Deck
    // half to preserve (the engine's refusal set covers the raced
    // shapes).
    let remote_deck = {
        let state = app.engine.shared_state().load();
        let row = state
            .boards
            .get(&board)
            .ok_or(CommandError::RebindRefused)?;
        let binding = row.remote.as_ref().ok_or(CommandError::RebindRefused)?;
        binding.board.as_deck().ok_or(CommandError::RebindRefused)?
    };
    app.engine
        .execute(StateCommand::RebindBoard {
            board,
            connector: target_id,
            remote: RemoteBoardId::deck(remote_deck),
        })
        .await
        .map_err(|err| CommandError::Engine(Box::new(err)))?;
    tracing::info!(
        board = %board.as_uuid(),
        target = %target,
        "cli deck-to-deck rebind committed"
    );
    Ok(RebindReceipt {
        board: board.as_uuid().to_string(),
        connection: target.to_owned(),
    })
}

/// The human-readable rebind receipt (US-10, D-11).
#[must_use]
pub fn render_text_rebind(receipt: &crate::commands::output::RebindReceipt) -> String {
    format!(
        "board {} is now synced via connection {}",
        receipt.board, receipt.connection
    )
}

/// The human-readable boards listing.
#[must_use]
pub fn render_text_list(entries: &[BoardsListEntry]) -> String {
    if entries.is_empty() {
        return "no boards on the server".to_owned();
    }
    let mut lines = Vec::new();
    for entry in entries {
        let mut line = format!("{}\t{}", entry.id, entry.title);
        if entry.archived {
            line.push_str("\t[archived]");
        }
        if entry.deleted {
            line.push_str("\t[deleted]");
        }
        lines.push(line);
    }
    lines.join("\n")
}

/// The human-readable roster (`render_text_list`'s idiom): one line per
/// board — id, title, then the attribution columns (the kebab channel
/// word and the connector name; `-` when unbound) — the canonical
/// `[archived]` token appended for archived rows, and the posture note
/// (when present) as the trailing footer line.
#[must_use]
pub fn render_text_roster(view: &BoardsRosterView) -> String {
    let mut lines: Vec<String> = view
        .boards
        .iter()
        .map(|row| {
            let mut line = format!(
                "{}\t{}\t{}\t{}",
                row.id,
                row.title,
                row.channel.as_deref().unwrap_or("-"),
                row.connector.as_deref().unwrap_or("-"),
            );
            if row.archived {
                line.push_str("\t[archived]");
            }
            line
        })
        .collect();
    if lines.is_empty() {
        lines.push("no boards".to_owned());
    }
    if let Some(note) = &view.note {
        lines.push(note.clone());
    }
    lines.join("\n")
}

/// The human-readable select/publish receipt (the wipe count surfaces
/// only when the bind actually cleared refs).
#[must_use]
pub fn render_text_select(receipt: &SelectReceipt) -> String {
    let base = format!(
        "bound to board {} ({}) — sync: {}",
        receipt.board.id, receipt.board.title, receipt.sync.phase
    );
    match receipt.wiped_refs {
        Some(count) => format!(
            "{base} — {count} stale remote ref(s) wiped; stranded updates dead-letter on the next cycle if they cannot re-match"
        ),
        None => base,
    }
}

/// The human-readable files-publish receipt (#764 journey US-1/S4):
/// the read-back's structural fields — the bound connector (#912:
/// the adapter-family constant, never a fresh literal) plus the files
/// remote id (a Deck number never appears on this path).
#[must_use]
pub fn render_text_files_publish(receipt: &FilesPublishReceipt) -> String {
    format!(
        "published board {} onto the files tier ({}) as {} — \"{}\"; sync: {}",
        receipt.board_id,
        crate::bootstrap::FILES_SYNC_CONNECTOR_NAME,
        receipt.files_remote_id,
        receipt.title,
        receipt.sync.phase
    )
}

/// The human-readable unbind receipt.
#[must_use]
pub fn render_text_unbind(receipt: &UnbindReceipt) -> String {
    let mut line = format!(
        "unbound board {} — {} pending op(s) now wait for a re-bind",
        receipt.board, receipt.stranded_ops
    );
    if let Some(remote) = receipt.bound_remote {
        line.push_str("; was bound to remote board ");
        line.push_str(&remote.to_string());
    }
    line.push_str("; ");
    line.push_str(&receipt.kept_refs.to_string());
    line.push_str(" remote ref(s) kept (a same-remote re-bind re-adopts them)");
    line
}

/// The human-readable reconcile receipt.
#[must_use]
pub fn render_text_reconcile(receipt: &ReconcileReceipt) -> String {
    format!(
        "reconciled board {} — {} stacks, {} labels, {} tasks merged, {} duplicate create-op(s) cancelled",
        receipt.board, receipt.stacks, receipt.labels, receipt.tasks, receipt.cancelled_ops
    )
}

/// The human-readable create receipt.
#[must_use]
pub fn render_text_create(receipt: &BoardReceipt) -> String {
    format!("created board \"{}\" ({})", receipt.title, receipt.id)
}

/// The human-readable rename receipt.
#[must_use]
pub fn render_text_rename(receipt: &BoardReceipt) -> String {
    format!("renamed board \"{}\" ({})", receipt.title, receipt.id)
}

/// The human-readable color/archive receipt.
#[must_use]
pub fn render_text_board_edit(receipt: &BoardReceipt) -> String {
    format!(
        "board \"{}\" is now {} ({})",
        receipt.title, receipt.color, receipt.id
    )
}

/// The human-readable delete/reset receipt.
#[must_use]
pub fn render_text_destruct(receipt: &BoardDestructReceipt) -> String {
    let mut line = format!(
        "{} board {} — {} stacks, {} tasks, {} labels, {} pending ops",
        receipt.verb,
        receipt.board,
        receipt.stacks,
        receipt.tasks,
        receipt.labels,
        receipt.pending_ops
    );
    if let Some(remote) = receipt.bound_remote {
        line.push_str("; bound remote board ");
        line.push_str(&remote.to_string());
        line.push_str(" is destroyed on the next cycle");
    }
    line
}

#[cfg(test)]
mod spec_tests {
    use super::{client_for_spec, list, rebind_target};
    use crate::config::{AppConfig, ConnectorCfg, CredentialStoreKind, SyncBackend};
    use crate::secrets::{AppPassword, CredentialError, CredentialStore};
    use std::sync::Arc;

    fn two_connector_config() -> AppConfig {
        let mut config = AppConfig::default();
        config.sync.connectors = Some(vec![
            ConnectorCfg {
                name: "alpha".into(),
                backend: SyncBackend::Nextcloud,
                server_url: "https://a.example".into(),
                username: "ua".into(),
            },
            ConnectorCfg {
                name: "beta".into(),
                backend: SyncBackend::Nextcloud,
                server_url: "https://b.example".into(),
                username: "ub".into(),
            },
        ]);
        config.nextcloud.credential_store = CredentialStoreKind::Env;
        config
    }

    #[derive(Debug)]
    struct ExplodingStore;

    impl CredentialStore for ExplodingStore {
        fn load(&self, _: &str, _: &str) -> Result<AppPassword, CredentialError> {
            panic!("no credential may load — resolution must precede IO")
        }
        fn store(&self, _: &str, _: &str, _: AppPassword) -> Result<(), CredentialError> {
            panic!("never")
        }
        fn delete(&self, _: &str, _: &str) -> Result<(), CredentialError> {
            panic!("never")
        }
    }

    /// The routing pin (D6-5): `boards list --connector gama` on a
    /// two-connector config refuses `unknown-connector` *before any
    /// client construction* — the store would panic on any load, so
    /// reaching the typed refusal proves no IO attempt happened.
    #[tokio::test]
    async fn an_unknown_connector_refuses_before_any_client_construction() {
        let config = two_connector_config();
        let store: Arc<dyn CredentialStore> = Arc::new(ExplodingStore);
        let err = list(&config, &store, Some("gama"))
            .await
            .expect_err("gama is not configured");
        assert_eq!(err.error_kind(), "unknown-connector");
        assert_eq!(err.error_detail().as_deref(), Some("gama"));
    }

    /// `client_for_spec` builds from the spec's identity: the fixed
    /// store observes the (`server_url`, `username`) pair it is asked for.
    /// US-10/S2 — the CLI twin's config-side preconditions refuse
    /// typed before any IO (the files-sync-status plan US-10, D-11):
    /// an unconfigured target is `unknown-connector`; a configured
    /// non-Deck target is `rebind-target-not-deck`; a Deck target
    /// resolves to its connector id.
    #[test]
    fn us10_s2_cli_twin_refuses_the_config_side_preconditions_typed() {
        let mut config = two_connector_config();
        config
            .sync
            .connectors
            .as_mut()
            .expect("seeded")
            .push(ConnectorCfg {
                name: "hub".into(),
                backend: SyncBackend::Standalone,
                server_url: "https://h.example".into(),
                username: "uh".into(),
            });
        let unknown = rebind_target(&config, "gama").expect_err("gama is not configured");
        assert_eq!(unknown.error_kind(), "unknown-connector");
        assert_eq!(unknown.error_detail().as_deref(), Some("gama"));
        let not_deck = rebind_target(&config, "hub").expect_err("hub is not Deck-typed");
        assert_eq!(not_deck.error_kind(), "rebind-target-not-deck");
        assert_eq!(not_deck.error_detail().as_deref(), Some("hub"));
        let deck = rebind_target(&config, "beta").expect("beta resolves");
        assert_eq!(deck.as_str(), "beta");
    }

    #[test]
    fn client_for_spec_loads_by_the_spec_identity() {
        #[derive(Debug)]
        struct ObservedStore(std::sync::Mutex<(String, String)>);
        impl CredentialStore for ObservedStore {
            fn load(&self, server: &str, user: &str) -> Result<AppPassword, CredentialError> {
                *self.0.lock().expect("lock") = (server.to_owned(), user.to_owned());
                Ok(AppPassword::new("pw"))
            }
            fn store(&self, _: &str, _: &str, _: AppPassword) -> Result<(), CredentialError> {
                Err(CredentialError::Unsupported)
            }
            fn delete(&self, _: &str, _: &str) -> Result<(), CredentialError> {
                Err(CredentialError::Unsupported)
            }
        }
        let observed = Arc::new(ObservedStore(std::sync::Mutex::default()));
        let spec = crate::connectors::ConnectorSpec {
            name: "beta".into(),
            backend: SyncBackend::Nextcloud,
            server_url: "https://b.example".into(),
            username: "ub".into(),
        };
        let store: Arc<dyn CredentialStore> = observed.clone();
        let client = client_for_spec(&spec, &store).expect("client builds");
        let _ = client; // construction is the surface under test
        let (server, user) = observed.0.lock().expect("lock").clone();
        assert_eq!(server, "https://b.example");
        assert_eq!(user, "ub");
    }
}

#[cfg(test)]
mod select_listing_tests {
    use super::validated_listing_entry;
    use taskboard_sync_nextcloud::{DeckColor, model};

    /// The listing predicate's flip table (plan §3 #5, D2): a live
    /// matching entry passes; an archived one, a tombstoned one, and a
    /// wrong id are all refusals (`UnknownBoard`) — deleting a conjunct
    /// lets the refused shape through, and each refused row flips.
    fn listing_board(id: u64, archived: bool, deleted_at: i64) -> model::Board {
        model::Board {
            id,
            title: format!("board {id}"),
            color: DeckColor::from_hex("0082c9").expect("valid hex"),
            deleted_at,
            last_modified: 0,
            archived,
            shared: 0,
            owner: None,
            users: Vec::new(),
            labels: Vec::new(),
            acl: Vec::new(),
            permissions: None,
        }
    }

    #[test]
    fn validated_listing_entry_passes_only_the_live_unarchived_match() {
        let listing = [
            listing_board(1, false, 0),
            listing_board(2, true, 0),
            listing_board(3, false, 5),
        ];
        // The live match.
        let entry = validated_listing_entry(&listing, 1).expect("live match");
        assert_eq!(entry.id, 1);
        assert_eq!(entry.title, "board 1");
        assert!(!entry.deleted);
        assert!(!entry.archived);
        // Archived refused.
        assert!(validated_listing_entry(&listing, 2).is_none());
        // Tombstoned refused (`is_live() == false`).
        assert!(validated_listing_entry(&listing, 3).is_none());
        // Wrong id refused.
        assert!(validated_listing_entry(&listing, 9).is_none());
        // The tombstone's entry shape carries `deleted` when it ever
        // did pass — structural honesty of the projection.
        let dead = listing_board(4, false, 7);
        let listing2 = [listing_board(9, false, 0), dead];
        assert!(validated_listing_entry(&listing2, 4).is_none());
    }
}

#[cfg(test)]
mod engine_fixture_tests {
    use super::*;
    use crate::test_support::{predicate_engine, seed_board, seed_label, seed_stack, seed_task};
    use taskboard_domain::{
        BoardId, ConnectorId, PersistedState, RemoteBoardBinding, RemoteBoardId, RemoteCardId,
        RemoteCardRef, RemoteLabelId, RemoteLabelRef, RemoteStackId, RemoteStackRef, StackId,
        SyncCounters, SyncErrorKind, SyncPhase, SyncStates, SyncStatus,
    };
    use uuid::Uuid;

    const A: u128 = 0xB1;
    const B: u128 = 0xB2;

    fn board(raw: u128, remote: Option<RemoteBoardBinding>) -> taskboard_domain::Board {
        let mut b = seed_board(raw);
        b.remote = remote;
        b
    }

    fn stack(raw: u128, board_raw: u128, deleted: bool, remote: bool) -> taskboard_domain::Stack {
        let mut s = seed_stack(raw, BoardId::from_uuid(Uuid::from_u128(board_raw)), 0);
        s.deleted = deleted;
        if remote {
            s.remote = Some(RemoteStackRef {
                board: RemoteBoardId::deck(1),
                stack: RemoteStackId::deck(u64::try_from(raw).expect("small raw")),
            });
        }
        s
    }

    fn task(
        raw: u128,
        stack_raw: u128,
        deleted: bool,
        remote: bool,
    ) -> taskboard_domain::entities::Task {
        let mut t = seed_task(raw, StackId::from_uuid(Uuid::from_u128(stack_raw)), 0);
        t.deleted = deleted;
        if remote {
            t.remote = Some(RemoteCardRef {
                board: RemoteBoardId::deck(1),
                stack: RemoteStackId::deck(u64::try_from(stack_raw).expect("small raw")),
                card: RemoteCardId::deck(u64::try_from(raw).expect("small raw")),
            });
        }
        t
    }

    fn label(raw: u128, board_raw: u128, deleted: bool, remote: bool) -> taskboard_domain::Label {
        let mut l = seed_label(raw, BoardId::from_uuid(Uuid::from_u128(board_raw)));
        l.deleted = deleted;
        if remote {
            l.remote = Some(RemoteLabelRef {
                board: RemoteBoardId::deck(1),
                label: RemoteLabelId::deck(u64::try_from(raw).expect("small raw")),
            });
        }
        l
    }

    fn bound_deck(deck: u64) -> RemoteBoardBinding {
        RemoteBoardBinding {
            connector: ConnectorId::from("nc"),
            board: RemoteBoardId::deck(deck),
        }
    }

    /// The shared graph: board A (deck-bound) with a live+remote and a
    /// deleted stack, a live+remote and a deleted task on the live
    /// stack, a live+remote and a deleted label; board B (files-bound)
    /// with one plain stack/task/label.
    fn seeded_state() -> PersistedState {
        let mut p = PersistedState::default();
        p.boards.insert(
            BoardId::from_uuid(Uuid::from_u128(A)),
            board(A, Some(bound_deck(42))),
        );
        p.boards.insert(
            BoardId::from_uuid(Uuid::from_u128(B)),
            board(
                B,
                Some(RemoteBoardBinding {
                    connector: ConnectorId::from("nc"),
                    board: RemoteBoardId::files(Uuid::from_u128(B)),
                }),
            ),
        );
        for s in [
            stack(0x51, A, false, true),
            stack(0x52, A, true, false),
            stack(0x53, B, false, false),
        ] {
            p.stacks.insert(s.id, s);
        }
        for t in [
            task(0x61, 0x51, false, true),
            task(0x62, 0x51, true, false),
            task(0x63, 0x53, false, false),
        ] {
            p.tasks.insert(t.id, t);
        }
        for l in [
            label(0x71, A, false, true),
            label(0x72, A, true, false),
            label(0x73, B, false, false),
        ] {
            p.labels.insert(l.id, l);
        }
        p
    }

    // ---- read_scope (plan §3 #1) -------------------------------------------

    /// The scoping filters: the named board's *live* descendants only,
    /// tombstones excluded, the neighbour board's rows invisible, the
    /// remote refs counted in `descendant_refs`, and the deck payload
    /// extracted for `bound_remote` (a files binding is `None` here).
    /// The `s.board == board.id` / `t.is_live()` / `!l.deleted` /
    /// `as_deck()` flips each move exactly one count or the payload.
    #[tokio::test]
    async fn read_scope_scopes_the_live_descendants_and_extracts_the_deck_binding() {
        let fixture = predicate_engine(seeded_state()).await;
        let a = BoardId::from_uuid(Uuid::from_u128(A));
        let scope = read_scope(&fixture.engine, a)
            .await
            .expect("board A scopes");
        assert_eq!(
            scope.stacks, 2,
            "A's stacks, tombstone included in the raw set"
        );
        assert_eq!(scope.tasks, 1, "only the live task of A's stacks");
        assert_eq!(scope.labels, 1, "only A's live label");
        assert_eq!(
            scope.descendant_refs, 3,
            "the live+remote stack/task/label refs"
        );
        assert_eq!(scope.bound_remote, Some(42));
        assert_eq!(scope.pending_ops, 0, "the quiet outbox is empty");

        let b = BoardId::from_uuid(Uuid::from_u128(B));
        let scope = read_scope(&fixture.engine, b)
            .await
            .expect("board B scopes");
        assert_eq!(scope.stacks, 1);
        assert_eq!(scope.tasks, 1);
        assert_eq!(scope.labels, 1);
        assert_eq!(scope.descendant_refs, 0, "B carries no remote refs");
        assert_eq!(scope.bound_remote, None, "a files binding is not a deck id");
        fixture.shutdown().await;
    }

    /// The mid-race miss arm: an id absent from the published state is
    /// the engine-rejected `UnknownBoard` shape, not a user class.
    #[tokio::test]
    async fn read_scope_refuses_a_missing_board_as_the_engine_rejection() {
        let fixture = predicate_engine(PersistedState::default()).await;
        let ghost = BoardId::from_uuid(Uuid::from_u128(0x999));
        let Err(err) = read_scope(&fixture.engine, ghost).await else {
            panic!("the ghost board must miss");
        };
        let CommandError::Engine(boxed) = err else {
            panic!("the miss is the engine-rejected shape, got {err:?}");
        };
        assert!(matches!(*boxed, taskboard_state::ExecuteError::Rejected(
                taskboard_domain::CommandError::UnknownBoard(id)
            ) if id == ghost));
        fixture.shutdown().await;
    }

    // ---- files_bind_on (plan §3 #3) -----------------------------------------

    /// A live unbound board binds onto the files tier: the committed
    /// binding is the files remote minted from the board's own uuid.
    #[tokio::test]
    async fn files_bind_on_binds_a_live_unbound_board() {
        let mut p = PersistedState::default();
        let b = seed_board(0xB3);
        let id = b.id;
        p.boards.insert(id, b);
        let fixture = predicate_engine(p).await;
        files_bind_on(&fixture.engine, id).await.expect("binds");
        let bound = fixture.state().boards[&id].clone();
        assert_eq!(
            bound.remote.expect("bound").board.as_files(),
            Some(id.as_uuid()),
            "the files remote id mints from the board uuid"
        );
        fixture.shutdown().await;
    }

    /// The live-row refusal table: unknown, tombstoned, archived, and
    /// already-bound (deck-bound and files-bound refuse alike) — each
    /// typed before the bind command runs (US-2/S2–S3).
    #[tokio::test]
    async fn files_bind_on_refuses_the_gone_and_bound_rows_typedly() {
        let mut p = PersistedState::default();
        let mut deleted = seed_board(0xB4);
        deleted.deleted = true;
        let mut archived = seed_board(0xB5);
        archived.archived = true;
        let mut bound = seed_board(0xB6);
        bound.remote = Some(bound_deck(7));
        let (del_id, arc_id, bound_id) = (deleted.id, archived.id, bound.id);
        p.boards.insert(deleted.id, deleted);
        p.boards.insert(archived.id, archived);
        p.boards.insert(bound.id, bound);
        let fixture = predicate_engine(p).await;
        let ghost = BoardId::from_uuid(Uuid::from_u128(0x999));

        let engine_rejected = |err: CommandError| -> taskboard_domain::CommandError {
            let CommandError::Engine(boxed) = err else {
                panic!("expected the engine-rejected shape, got {err:?}");
            };
            match *boxed {
                taskboard_state::ExecuteError::Rejected(rejected) => rejected,
                other => panic!("expected a rejection, got {other:?}"),
            }
        };
        let err = engine_rejected(
            files_bind_on(&fixture.engine, ghost)
                .await
                .expect_err("ghost"),
        );
        assert!(matches!(err, taskboard_domain::CommandError::UnknownBoard(id) if id == ghost));
        let err = engine_rejected(
            files_bind_on(&fixture.engine, del_id)
                .await
                .expect_err("deleted"),
        );
        assert!(matches!(err, taskboard_domain::CommandError::BoardDeleted(id) if id == del_id));
        assert!(matches!(
            files_bind_on(&fixture.engine, arc_id).await,
            Err(CommandError::BoardArchived { board }) if board == arc_id
        ));
        let err = engine_rejected(
            files_bind_on(&fixture.engine, bound_id)
                .await
                .expect_err("bound"),
        );
        assert!(
            matches!(err,
                taskboard_domain::CommandError::BoardAlreadyBound { board, bound }
                    if board == bound_id && bound == RemoteBoardId::deck(7)),
            "the bound guard is the duplicate-publish risk's enforcer"
        );
        fixture.shutdown().await;
    }

    // ---- publish_on's pre-IO guards (plan §3 #2) -----------------------------

    fn dead_client() -> DeckClient {
        DeckClient::new("http://127.0.0.1:9", "alice", "pw").expect("client builds")
    }

    /// The bound-board guard: a deck-bound board refuses with
    /// `BoardAlreadyBound` *before* any remote create runs (the
    /// duplicate-publish risk the mutation would unlock). The dead
    /// client proves no IO attempt happened on the refusal path.
    #[tokio::test]
    async fn publish_on_refuses_an_already_bound_board_before_io() {
        let mut p = PersistedState::default();
        let b = board(0xB7, Some(bound_deck(42)));
        let id = b.id;
        p.boards.insert(id, b);
        let fixture = predicate_engine(p).await;
        let client = dead_client();
        let Err(err) = publish_on(
            &fixture.engine,
            &client,
            None,
            Duration::from_millis(50),
            &ConnectorId::from("nc"),
        )
        .await
        else {
            panic!("bound boards refuse");
        };
        let CommandError::Engine(boxed) = err else {
            panic!("the bound guard folds into the engine rejection shape, got {err:?}");
        };
        assert!(matches!(*boxed,
            taskboard_state::ExecuteError::Rejected(
                taskboard_domain::CommandError::BoardAlreadyBound { board, bound }
            ) if board == id && bound == RemoteBoardId::deck(42)));
        fixture.shutdown().await;
    }

    /// A `--board` id that names nothing refuses the engine-rejected
    /// unknown shape (resolution precedes IO).
    #[tokio::test]
    async fn publish_on_refuses_an_unknown_board_before_io() {
        let fixture = predicate_engine(PersistedState::default()).await;
        let ghost = BoardId::from_uuid(Uuid::from_u128(0x999));
        let client = dead_client();
        let Err(err) = publish_on(
            &fixture.engine,
            &client,
            Some(ghost),
            Duration::from_millis(50),
            &ConnectorId::from("nc"),
        )
        .await
        else {
            panic!("the ghost board refuses");
        };
        let CommandError::Engine(boxed) = err else {
            panic!("the unknown shape is the engine rejection, got {err:?}");
        };
        assert!(matches!(*boxed,
            taskboard_state::ExecuteError::Rejected(taskboard_domain::CommandError::UnknownBoard(id)) if id == ghost));
        fixture.shutdown().await;
    }

    // ---- wait_for_adoption (plan §3 #4) ---------------------------------------

    fn row(phase: SyncPhase, cycles: u64) -> SyncStatus {
        SyncStatus {
            counters: SyncCounters {
                cycles,
                ..SyncCounters::default()
            },
            phase,
            last_success: None,
            ..SyncStatus::default()
        }
    }

    fn adopted_state(sync_row: SyncStatus) -> PersistedState {
        let mut p = PersistedState::default();
        let b = board(0xB8, Some(bound_deck(7)));
        let id = b.id;
        p.boards.insert(id, b);
        p.sync = SyncStates::with_row(id, sync_row);
        p
    }

    /// Fresh settled + Idle + the binding present ⇒ the receipt (the
    /// `fresh_settled` deletion never returns success — this positive
    /// case flips).
    #[tokio::test]
    async fn wait_for_adoption_returns_the_receipt_when_fresh_settled_and_bound() {
        let p = adopted_state(row(SyncPhase::Idle, 1));
        let id = BoardId::from_uuid(Uuid::from_u128(0xB8));
        let fixture = predicate_engine(p).await;
        let receipt = wait_for_adoption(
            &fixture.engine,
            id,
            RemoteBoardId::deck(7),
            None,
            Duration::from_millis(200),
        )
        .await
        .expect("fresh settled adoption");
        assert_eq!(receipt.board.id, 7);
        fixture.shutdown().await;
    }

    /// A fresh `Failed` phase is the typed `SyncFailed` carrying the
    /// classification.
    #[tokio::test]
    async fn wait_for_adoption_carries_a_fresh_failure() {
        let p = adopted_state(row(
            SyncPhase::Failed {
                last_error: SyncErrorKind::Network,
            },
            1,
        ));
        let id = BoardId::from_uuid(Uuid::from_u128(0xB8));
        let fixture = predicate_engine(p).await;
        let err = wait_for_adoption(
            &fixture.engine,
            id,
            RemoteBoardId::deck(7),
            None,
            Duration::from_millis(200),
        )
        .await
        .expect_err("fresh failure");
        assert!(matches!(
            err,
            CommandError::SyncFailed(SyncErrorKind::Network)
        ));
        fixture.shutdown().await;
    }

    /// A fresh `Offline` phase is the outage verdict (k7): the engine
    /// holds `Offline` on a lost connector's boards for the episode, so
    /// adoption surfaces the typed network failure instead of waiting
    /// out the deadline to `SyncTimedOut`.
    #[tokio::test]
    async fn wait_for_adoption_carries_a_fresh_offline_as_a_network_failure() {
        let p = adopted_state(row(SyncPhase::Offline, 1));
        let id = BoardId::from_uuid(Uuid::from_u128(0xB8));
        let fixture = predicate_engine(p).await;
        let err = wait_for_adoption(
            &fixture.engine,
            id,
            RemoteBoardId::deck(7),
            None,
            Duration::from_millis(200),
        )
        .await
        .expect_err("fresh outage row");
        assert!(matches!(
            err,
            CommandError::SyncFailed(SyncErrorKind::Network)
        ));
        fixture.shutdown().await;
    }

    /// A stale `Syncing` row identical to the startup snapshot is never
    /// fresh — the wait runs to the deadline and answers `SyncTimedOut`
    /// (the `fresh_settled` staleness conjunct; virtual clock).
    #[tokio::test(start_paused = true)]
    async fn wait_for_adoption_times_out_on_a_stale_syncing_row() {
        let stale = row(SyncPhase::Syncing, 0);
        let p = adopted_state(stale.clone());
        let id = BoardId::from_uuid(Uuid::from_u128(0xB8));
        let fixture = predicate_engine(p).await;
        let err = wait_for_adoption(
            &fixture.engine,
            id,
            RemoteBoardId::deck(7),
            Some(&stale),
            Duration::from_millis(50),
        )
        .await
        .expect_err("never settles");
        assert!(matches!(err, CommandError::SyncTimedOut));
        fixture.shutdown().await;
    }

    /// The `binding_present` conjunct's own test: a fresh settled row
    /// with the board bound to a *different* remote keeps waiting to
    /// the deadline — the receipt promises the binding too.
    #[tokio::test(start_paused = true)]
    async fn wait_for_adoption_keeps_waiting_while_the_binding_mismatches() {
        let mut p = adopted_state(row(SyncPhase::Idle, 1));
        let id = BoardId::from_uuid(Uuid::from_u128(0xB8));
        p.boards.get_mut(&id).expect("seeded").remote = Some(bound_deck(99));
        let fixture = predicate_engine(p).await;
        let err = wait_for_adoption(
            &fixture.engine,
            id,
            RemoteBoardId::deck(7),
            None,
            Duration::from_millis(50),
        )
        .await
        .expect_err("the mismatched binding is not adoption");
        assert!(matches!(err, CommandError::SyncTimedOut));
        fixture.shutdown().await;
    }
}
