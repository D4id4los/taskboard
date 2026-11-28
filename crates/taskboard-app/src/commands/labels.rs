// SPDX-License-Identifier: AGPL-3.0-only
//! `taskboard labels` (ADR 0009): the label verbs over the in-process
//! core. `list` is the discoverability floor (labels are otherwise
//! invisible until assigned); `add/edit` validate the color strictly at
//! the CLI boundary — unlike board colors there is no publish-time
//! fallback, so a malformed value would strand the outbox op forever.

use std::sync::Arc;

use taskboard_domain::{AppState, CommandOutcome, LabelChanges, LabelId, StateCommand};

pub(crate) use crate::cli::DEFAULT_LABEL_COLOR;
use crate::commands::output::{LabelReceipt, LabelRow};
use crate::commands::{AmbiguousCandidate, CommandError, outcome_mismatch};
use crate::config::AppConfig;
use crate::secrets::CredentialStore;

/// Resolves a label selector: exact uuid, then a unique ≥8-char
/// case-insensitive uuid prefix (the `resolve_task` tier, lifted
/// #180), then exact live title (the `resolve_stack` shape). Exact
/// uuid stays first, so existing scripts keep working.
pub(crate) fn resolve_label(state: &AppState, selector: &str) -> Result<LabelId, CommandError> {
    let mut live: Vec<&taskboard_domain::Label> =
        state.labels.values().filter(|l| !l.deleted).collect();
    live.sort_by_key(|l| l.id);
    if let Ok(uuid) = uuid::Uuid::parse_str(selector) {
        let id = LabelId::from_uuid(uuid);
        if live.iter().any(|l| l.id == id) {
            return Ok(id);
        }
    }
    let prefix_hits: Vec<&taskboard_domain::Label> =
        crate::commands::uuid_prefix_hits(live.iter().copied(), selector, |l| l.id.as_uuid());
    match prefix_hits.len() {
        1 => return Ok(prefix_hits[0].id),
        n if n > 1 => {
            return Err(CommandError::AmbiguousLabel {
                candidates: prefix_hits
                    .iter()
                    .map(|l| AmbiguousCandidate::new(&l.title, l.id.as_uuid().to_string()))
                    .collect(),
            });
        }
        _ => {}
    }
    let hits: Vec<&taskboard_domain::Label> = live
        .iter()
        .filter(|l| l.title == selector)
        .copied()
        .collect();
    match hits.len() {
        0 => Err(CommandError::UnknownLabel(selector.to_owned())),
        1 => Ok(hits[0].id),
        _ => Err(CommandError::AmbiguousLabel {
            candidates: hits
                .iter()
                .map(|l| AmbiguousCandidate::new(&l.title, l.id.as_uuid().to_string()))
                .collect(),
        }),
    }
}

/// The live board's labels in board order with their assignment counts.
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub async fn list(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
    board: Option<taskboard_domain::BoardId>,
) -> Result<Vec<LabelRow>, CommandError> {
    crate::commands::tasks::with_core(config, store, async |app| list_on(app, board)).await
}

/// The `labels list` steps on a booted core (the REPL/session seam).
pub(crate) fn list_on(
    app: &crate::App,
    board: Option<taskboard_domain::BoardId>,
) -> Result<Vec<LabelRow>, CommandError> {
    {
        let state = app.engine.shared_state().load_full();
        let board_id = crate::commands::resolve_board(&app.engine, board)?;
        let mut rows: Vec<LabelRow> = state
            .labels
            .values()
            .filter(|l| !l.deleted && l.board == board_id)
            .map(|l| LabelRow {
                id: l.id.as_uuid().to_string(),
                title: l.title.clone(),
                color: l.color.as_str().to_owned(),
                assigned_tasks: state
                    .tasks
                    .values()
                    .filter(|t| t.is_live() && t.live_labels().contains(&l.id))
                    .count(),
            })
            .collect();
        rows.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(rows)
    }
}

/// Creates a label (default color when `--color` is omitted — the value
/// parser already normalized six hex digits to lowercase).
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub async fn add(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
    board: Option<taskboard_domain::BoardId>,
    title: &str,
    color: Option<&str>,
) -> Result<LabelReceipt, CommandError> {
    let title = title.to_owned();
    // The clap value parser normalizes to lowercase; the direct-call
    // path (this crate's tests) normalizes here too.
    let color = color.map_or_else(|| DEFAULT_LABEL_COLOR.to_owned(), str::to_lowercase);
    crate::commands::tasks::with_core(config, store, async |app| {
        add_on(app, board, title, color).await
    })
    .await
}

/// The `labels add` steps on a booted core (the REPL/session seam);
/// `color` arrives normalized (lowercase hex, default applied).
pub(crate) async fn add_on(
    app: &crate::App,
    board: Option<taskboard_domain::BoardId>,
    title: String,
    color: String,
) -> Result<LabelReceipt, CommandError> {
    {
        let board_id = crate::commands::resolve_board(&app.engine, board)?;
        let outcome = app
            .engine
            .execute(StateCommand::CreateLabel {
                board: board_id,
                title: title.clone(),
                color: taskboard_domain::Color::new(color.clone()),
            })
            .await?;
        let CommandOutcome::CreatedLabel(id) = outcome else {
            // The board resolved a moment ago; the only surviving
            // mismatch is the board dying between resolve and execute
            // (an engine contract break class, not user input).
            return Err(CommandError::Engine(Box::new(
                taskboard_state::ExecuteError::Rejected(
                    taskboard_domain::CommandError::UnknownBoard(board_id),
                ),
            )));
        };
        Ok(LabelReceipt {
            id: id.as_uuid().to_string(),
            title,
            color,
        })
    }
}

/// Edits a label's title and/or color. A changeset touching nothing that
/// differs is an accepted no-op.
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub async fn edit(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
    label: &str,
    title: Option<String>,
    color: Option<String>,
) -> Result<LabelReceipt, CommandError> {
    let label = label.to_owned();
    crate::commands::tasks::with_core(config, store, async |app| {
        edit_on(app, &label, title, color).await
    })
    .await
}

/// The `labels edit` steps on a booted core (the REPL/session seam).
pub(crate) async fn edit_on(
    app: &crate::App,
    label: &str,
    title: Option<String>,
    color: Option<String>,
) -> Result<LabelReceipt, CommandError> {
    {
        let state = app.engine.shared_state().load_full();
        let id = resolve_label(&state, label)?;
        drop(state);
        app.engine
            .execute(StateCommand::UpdateLabel {
                id,
                changes: LabelChanges {
                    title,
                    color: color.map(taskboard_domain::Color::new),
                },
            })
            .await?;
        let state = app.engine.shared_state().load_full();
        let row = state
            .labels
            .get(&id)
            .filter(|l| !l.deleted)
            .ok_or_else(|| CommandError::UnknownLabel(label.to_owned()))?;
        Ok(LabelReceipt {
            id: row.id.as_uuid().to_string(),
            title: row.title.clone(),
            color: row.color.as_str().to_owned(),
        })
    }
}

/// Deletes a label. Repeats are idempotent successes.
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
    label: &str,
) -> Result<LabelReceipt, CommandError> {
    let label = label.to_owned();
    crate::commands::tasks::with_core(config, store, async |app| delete_on(app, &label).await).await
}

/// The `labels delete` steps on a booted core (the REPL/session seam).
pub(crate) async fn delete_on(app: &crate::App, label: &str) -> Result<LabelReceipt, CommandError> {
    {
        let state = app.engine.shared_state().load_full();
        // Terminal intent: a repeat still resolves its target, so a
        // tombstoned label stays reachable by exact uuid.
        let id = resolve_label(&state, label).or_else(|err| match err {
            CommandError::UnknownLabel(_) => {
                if let Ok(uuid) = uuid::Uuid::parse_str(label) {
                    let id = LabelId::from_uuid(uuid);
                    if state.labels.contains_key(&id) {
                        return Ok(id);
                    }
                }
                Err(CommandError::UnknownLabel(label.to_owned()))
            }
            other => Err(other),
        })?;
        // Resolution guarantees the row exists (the live cascade or the
        // exact-uuid fallback both hit `contains_key`).
        let snapshot = state
            .labels
            .get(&id)
            .map(|row| LabelReceipt {
                id: row.id.as_uuid().to_string(),
                title: row.title.clone(),
                color: row.color.as_str().to_owned(),
            })
            .expect("resolved label exists");
        drop(state);
        app.engine.execute(StateCommand::DeleteLabel { id }).await?;
        Ok(snapshot)
    }
}

/// The human-readable labels listing.
#[must_use]
pub fn render_text_list(rows: &[LabelRow]) -> String {
    if rows.is_empty() {
        return "no labels".to_owned();
    }
    rows.iter()
        .map(|r| format!("{}\t{}\t[{}]", r.title, r.color, r.assigned_tasks))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The human-readable label receipt.
#[must_use]
pub fn render_text_receipt(receipt: &LabelReceipt) -> String {
    format!(
        "label \"{}\" ({}) [{}]",
        receipt.title, receipt.id, receipt.color
    )
}

/// Resolves a *restore* target: exact uuid → unique ≥8-char uuid
/// prefix, tombstones included, and deliberately **no title leg** —
/// tombstoned rows may share titles, so ids are the restore family's
/// only address (journey D-2). A full uuid that names nothing is the
/// typed rejection (never a live-only miss).
///
/// # Errors
///
/// [`CommandError::UnknownLabel`] / [`CommandError::AmbiguousLabel`] —
/// typed, never text-matched.
pub(crate) fn resolve_restorable_label(
    state: &AppState,
    selector: &str,
) -> Result<LabelId, CommandError> {
    if let Ok(uuid) = uuid::Uuid::parse_str(selector) {
        let id = LabelId::from_uuid(uuid);
        return if state.labels.contains_key(&id) {
            Ok(id)
        } else {
            Err(CommandError::UnknownLabel(selector.to_owned()))
        };
    }
    if selector.len() >= 8 {
        let needle = selector.to_lowercase();
        let hits: Vec<LabelId> = state
            .labels
            .values()
            .filter(|l| l.id.as_uuid().to_string().starts_with(&needle))
            .map(|l| l.id)
            .collect();
        if let [id] = hits.as_slice() {
            return Ok(*id);
        }
        if !hits.is_empty() {
            return Err(CommandError::AmbiguousLabel {
                candidates: hits
                    .iter()
                    .filter_map(|id| state.labels.get(id))
                    .map(|l| AmbiguousCandidate::new(&l.title, l.id.as_uuid().to_string()))
                    .collect(),
            });
        }
    }
    Err(CommandError::UnknownLabel(selector.to_owned()))
}

/// Restores a label by id (the one-shot lane): dispatches
/// [`StateCommand::RestoreLabel`] and returns the engine's pinned
/// receipt (`LabelRestored`, or `NoOp` for the accepted live-target
/// no-op) — the `--json` payload is the serde-pinned `CommandOutcome`
/// itself (journey D-3/W-5).
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub async fn restore(
    config: AppConfig,
    store: Arc<dyn CredentialStore>,
    selector: &str,
) -> Result<CommandOutcome, CommandError> {
    let selector = selector.to_owned();
    crate::commands::tasks::with_core(config, store, async |app| restore_on(app, &selector).await)
        .await
}

/// The `labels restore` steps on a booted core (the REPL/session seam).
///
/// # Errors
///
/// [`CommandError`] — typed, see the variant docs.
pub(crate) async fn restore_on(
    app: &crate::App,
    selector: &str,
) -> Result<CommandOutcome, CommandError> {
    let state = app.engine.shared_state().load_full();
    let id = resolve_restorable_label(&state, selector)?;
    drop(state);
    match app
        .engine
        .execute(StateCommand::RestoreLabel { id })
        .await?
    {
        // The pinned receipt family: the restore fact, or the accepted
        // live-target no-op. Anything else is an engine contract break.
        outcome @ (CommandOutcome::LabelRestored { .. } | CommandOutcome::NoOp) => Ok(outcome),
        _ => Err(outcome_mismatch()),
    }
}

/// The human render of the restore receipt (D-3: the typed fact).
#[must_use]
pub fn render_text_restore(outcome: &CommandOutcome) -> String {
    match outcome {
        CommandOutcome::LabelRestored { label } => format!("restored label {}", label.as_uuid()),
        CommandOutcome::NoOp => "label is already live (nothing to restore)".to_owned(),
        _ => "unexpected restore receipt".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use taskboard_domain::BoardId;
    use uuid::Uuid;

    fn label(raw: u128, title: &str) -> taskboard_domain::Label {
        taskboard_domain::Label {
            id: LabelId::from(Uuid::from_u128(raw)),
            remote: None,
            board: BoardId::from(Uuid::from_u128(2)),
            title: title.to_owned(),
            color: taskboard_domain::Color::new("31cc7c"),
            deleted: false,
            clocks: taskboard_domain::LabelClocks {
                title: taskboard_domain::BoardClocks::epoch(),
                color: taskboard_domain::BoardClocks::epoch(),
                deleted: taskboard_domain::BoardClocks::epoch(),
            },
            authors: taskboard_domain::entities::LabelAuthors::default(),
            remote_seen: None,
        }
    }

    fn state_with(labels: Vec<taskboard_domain::Label>) -> AppState {
        let mut state = AppState::default();
        for l in labels {
            state.labels.insert(l.id, l);
        }
        state
    }

    #[test]
    fn label_selector_cascade_uuid_then_title() {
        let a = label(0x100, "urgent");
        let id = a.id;
        let state = state_with(vec![a]);
        assert!(matches!(resolve_label(&state, &id.as_uuid().to_string()), Ok(got) if got == id));
        assert!(matches!(resolve_label(&state, "urgent"), Ok(got) if got == id));
        assert!(matches!(
            resolve_label(&state, "nope"),
            Err(CommandError::UnknownLabel(sel)) if sel == "nope"
        ));
        let err = resolve_label(
            &state_with(vec![label(0x100, "dupe"), label(0x200, "dupe")]),
            "dupe",
        )
        .expect_err("ambiguous");
        assert!(
            matches!(err, CommandError::AmbiguousLabel { ref candidates } if candidates.len() == 2)
        );
    }

    /// The lifted prefix tier (#180): a unique ≥8-char case-insensitive
    /// uuid prefix resolves a live label after the exact-uuid leg; a
    /// shorter selector skips the tier; a tombstone's prefix never
    /// resolves.
    #[test]
    fn resolve_label_accepts_unique_uuid_prefixes() {
        let a = label(0x1234_5678_0000_0000_0000_0000_0000_0001, "alpha");
        let id = a.id;
        let mut dead = label(0x9999_0000_0000_0000_0000_0000_0000_0003, "buried");
        dead.deleted = true;
        let state = state_with(vec![a, label(0x2, "beta"), dead]);
        let full = id.as_uuid().to_string();
        assert!(matches!(
            resolve_label(&state, &full),
            Ok(got) if got == id
        ));
        assert!(
            matches!(resolve_label(&state, &full[..8]), Ok(got) if got == id),
            "an 8-char prefix unique in the live set resolves"
        );
        // Case-insensitive: uuids render lowercase, the selector need not.
        assert!(matches!(resolve_label(&state, &full[..8].to_uppercase()), Ok(got) if got == id));
        // Below the 8-char floor the tier is skipped.
        assert!(matches!(
            resolve_label(&state, &full[..7]),
            Err(CommandError::UnknownLabel(_))
        ));
        // The tombstone's prefix is invisible to the live filter.
        assert!(matches!(
            resolve_label(&state, "99990000"),
            Err(CommandError::UnknownLabel(_))
        ));
    }

    /// Several labels sharing an 8-char prefix window are the typed
    /// ambiguity carrying the matched subset's title-uuid pairs (#180
    /// composed with #225 — the error alone disambiguates).
    #[test]
    fn resolve_label_prefix_collision_is_typed_ambiguous_with_uuid_pairs() {
        let a = label(0x1234_5670_0000_0000_0000_0000_0000_0001, "twin-a");
        let b = label(0x1234_5670_0000_0000_0000_0000_0000_0002, "twin-b");
        let state = state_with(vec![a, b]);
        let shared = LabelId::from_uuid(Uuid::from_u128(0x1234_5670_0000_0000_0000_0000_0000_0001))
            .as_uuid()
            .to_string();
        let err = resolve_label(&state, &shared[..8]).expect_err("two prefix hits");
        let CommandError::AmbiguousLabel { candidates } = &err else {
            panic!("a shared prefix is the typed ambiguity, got {err:?}");
        };
        assert_eq!(candidates.len(), 2);
        let titles: Vec<&str> = candidates.iter().map(|c| c.title.as_str()).collect();
        assert_eq!(titles, vec!["twin-a", "twin-b"]);
        assert_ne!(candidates[0].id, candidates[1].id, "uuids disambiguate");
    }

    #[test]
    fn tombstoned_labels_are_invisible() {
        let mut dead = label(0x100, "gone");
        dead.deleted = true;
        assert!(matches!(
            resolve_label(&state_with(vec![dead]), "gone"),
            Err(CommandError::UnknownLabel(_))
        ));
    }

    #[test]
    fn restore_selector_hits_tombstones_by_uuid_then_unique_prefix() {
        let mut dead = label(0x100, "gone");
        dead.deleted = true;
        let id = dead.id;
        let state = state_with(vec![dead]);
        // The tombstone is the restore surface's addressable row.
        assert!(matches!(
            resolve_restorable_label(&state, &id.as_uuid().to_string()),
            Ok(got) if got == id
        ));
        assert!(matches!(
            resolve_restorable_label(&state, &id.as_uuid().to_string()[..8]),
            Ok(got) if got == id
        ));
        // No title leg: tombstoned rows may share titles (journey D-2).
        assert!(matches!(
            resolve_restorable_label(&state, "gone"),
            Err(CommandError::UnknownLabel(sel)) if sel == "gone"
        ));
        // An unknown full uuid is the typed rejection, never a miss.
        assert!(matches!(
            resolve_restorable_label(&state, &Uuid::from_u128(0x999).to_string()),
            Err(CommandError::UnknownLabel(_))
        ));
    }

    #[test]
    fn restore_prefix_collision_is_typed_ambiguous() {
        let mut a = label(0x100, "one");
        a.deleted = true;
        let mut b = label(0x100_0000_0000_0000_0000, "two");
        b.deleted = true;
        // Two tombstones sharing the 8-char prefix window.
        let shared = a.id.as_uuid().to_string()[..8].to_owned();
        assert_eq!(b.id.as_uuid().to_string()[..8], shared, "fixture prefix");
        let err =
            resolve_restorable_label(&state_with(vec![a, b]), &shared).expect_err("ambiguous");
        assert!(
            matches!(err, CommandError::AmbiguousLabel { ref candidates } if candidates.len() == 2)
        );
    }
}
