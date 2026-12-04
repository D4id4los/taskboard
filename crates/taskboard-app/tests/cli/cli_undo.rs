// SPDX-License-Identifier: AGPL-3.0-only
//! U-series: the `tasks undo`/`tasks redo` verbs over hermetic
//! standalone tempdirs (no wiremock — a standalone core performs no
//! network I/O). One invocation is a full boot/work/shutdown
//! "process"; receipts are asserted as typed values; refusals via
//! `matches!`/`error_kind()`, never message text.

use std::sync::Arc;

use clap::Parser;

use taskboard_app::cli::{Cli, Command, TasksCmd};
use taskboard_app::commands::boards;
use taskboard_app::commands::output::{JournalReceipt, JournalVerb};
use taskboard_app::commands::stacks;
use taskboard_app::commands::tasks;
use taskboard_app::commands::{BasicSession, CommandError, CommandIo, dispatch_line};
use taskboard_app::config::AppConfig;
use taskboard_domain::TaskChanges;

use crate::common;

use common::{forbidden_store, standalone_config, tempdir};

/// Parses one `taskboard tasks …` argv through the real clap surface.
fn parse_tasks(argv: &[&str]) -> TasksCmd {
    let mut cmdline = vec!["taskboard"];
    cmdline.extend_from_slice(argv);
    let cli = Cli::try_parse_from(&cmdline).expect("the argv parses");
    let Some(Command::Tasks { cmd }) = cli.command else {
        panic!("the argv selects the tasks group");
    };
    cmd
}

/// Seeds the fresh db with its board, one stack, and one task; returns
/// the config. Each seeding step is one full boot (durability rides
/// the db).
async fn seeded_config(dir: &std::path::Path, db: &str) -> AppConfig {
    let config = standalone_config(dir, db);
    boards::create(config.clone(), forbidden_store(), "seed board", None)
        .await
        .expect("board create boots");
    stacks::add(config.clone(), forbidden_store(), None, "seed stack", None)
        .await
        .expect("stack add boots");
    tasks::add(
        config.clone(),
        forbidden_store(),
        "seed task",
        Some("seed stack"),
    )
    .await
    .expect("task add boots");
    config
}

/// The live task titles, read off a fresh boot (terminal state, not
/// receipt text).
async fn live_titles(config: &AppConfig) -> Vec<String> {
    let list = tasks::list(config.clone(), forbidden_store(), None)
        .await
        .expect("list boots");
    list.stacks
        .iter()
        .flat_map(|group| group.tasks.iter().map(|row| row.title.clone()))
        .collect()
}

/// U-1: the two verbs parse as zero-arg unit variants through the real
/// clap surface.
#[test]
fn u01_the_undo_verbs_parse_as_bare_unit_variants() {
    assert!(matches!(
        parse_tasks(&["tasks", "undo"]),
        TasksCmd::Undo { mode: None }
    ));
    assert!(matches!(
        parse_tasks(&["tasks", "redo"]),
        TasksCmd::Redo {
            mode: None,
            confirm: false,
        }
    ));
}

/// U-2: undo on an empty journal refuses typed.
#[tokio::test]
async fn u02_undo_on_an_empty_journal_refuses_nothing_to_undo() {
    let dir = tempdir();
    let config = standalone_config(dir.path(), "u02.db");
    let err = tasks::undo(config, forbidden_store())
        .await
        .expect_err("empty line refuses");
    assert_eq!(err.error_kind(), "nothing-to-undo");
    let CommandError::Engine(rejected) = &err else {
        panic!("the refusal is the engine rejection: {err:?}");
    };
    assert!(
        matches!(
            &**rejected,
            taskboard_state::ExecuteError::Rejected(taskboard_domain::CommandError::NothingToUndo)
        ),
        "typed NothingToUndo: {rejected:?}"
    );
}

/// U-3: undo retracts the last change and the receipt names the entry;
/// the task is structurally gone from a fresh boot's terminal state.
#[tokio::test]
async fn u03_undo_retracts_the_last_change_and_names_the_entry() {
    let dir = tempdir();
    let config = seeded_config(dir.path(), "u03.db").await;

    let receipt = tasks::undo(config.clone(), forbidden_store())
        .await
        .expect("the add is undoable");
    let JournalReceipt {
        verb, entry, label, ..
    } = receipt;
    assert_eq!(verb, JournalVerb::Undo);
    assert!(uuid::Uuid::parse_str(&entry).is_ok(), "durable uuid");
    assert!(label.is_some(), "the just-touched entry is in-window");

    assert_eq!(
        live_titles(&config).await,
        Vec::<String>::new(),
        "the created task is gone"
    );
}

/// U-4: redo re-applies the undone change; the task is back in the
/// terminal state.
#[tokio::test]
async fn u04_redo_reapplies_the_undone_change() {
    let dir = tempdir();
    let config = seeded_config(dir.path(), "u04.db").await;

    tasks::undo(config.clone(), forbidden_store())
        .await
        .expect("undo lands");
    let receipt = tasks::redo(config.clone(), forbidden_store(), false)
        .await
        .expect("a redo target exists");
    assert_eq!(receipt.verb, JournalVerb::Redo);
    assert!(uuid::Uuid::parse_str(&receipt.entry).is_ok());
    assert!(receipt.label.is_some());

    assert_eq!(live_titles(&config).await, vec!["seed task".to_owned()]);
}

/// U-5: redo on a fresh line (no undone head) refuses typed.
#[tokio::test]
async fn u05_redo_without_an_undone_head_refuses_nothing_to_redo() {
    let dir = tempdir();
    let config = standalone_config(dir.path(), "u05.db");
    let err = tasks::redo(config, forbidden_store(), false)
        .await
        .expect_err("empty line refuses");
    assert_eq!(err.error_kind(), "nothing-to-redo");
}

/// U-6: an interleaved write to the same field diverges the watermark
/// — the second undo refuses typed, never force-applies (R-U7).
#[tokio::test]
async fn u06_undo_refuses_typed_when_a_later_write_diverged() {
    let dir = tempdir();
    let config = seeded_config(dir.path(), "u06.db").await;
    let edit = |title: &str| TaskChanges {
        title: Some(title.to_owned()),
        ..TaskChanges::default()
    };

    // Two title writes: the second's stamp diverges the first's
    // watermark.
    tasks::edit(
        config.clone(),
        forbidden_store(),
        "seed task",
        edit("first edit"),
    )
    .await
    .expect("edit one lands");
    tasks::edit(
        config.clone(),
        forbidden_store(),
        "first edit",
        edit("second edit"),
    )
    .await
    .expect("edit two lands");

    tasks::undo(config.clone(), forbidden_store())
        .await
        .expect("the line head (edit two) undoes cleanly");
    let err = tasks::undo(config.clone(), forbidden_store())
        .await
        .expect_err("edit one's watermark diverged");
    assert_eq!(err.error_kind(), "target-not-invertible");
    let CommandError::Engine(rejected) = &err else {
        panic!("the refusal is the engine rejection: {err:?}");
    };
    assert!(
        matches!(
            &**rejected,
            taskboard_state::ExecuteError::Rejected(
                taskboard_domain::CommandError::TargetNoLongerInvertible { .. }
            )
        ),
        "typed TargetNoLongerInvertible: {rejected:?}"
    );
    // Refuse-and-name: the detail is structural — the entity uuid plus
    // the divergent field kind (D-3: ids and enum kinds, never prose).
    let detail = err.error_detail().expect("the refusal names its facts");
    let (entity, field) = detail.split_once(' ').expect("entity + field kind");
    assert!(
        uuid::Uuid::parse_str(entity).is_ok(),
        "the entity is a uuid: {entity}"
    );
    assert_eq!(field, "title");
}

/// U-7: both verbs pin the `Command::Tasks` wildcard's `IpcOrLocal`
/// lane — the daemon socket inheritance is guarded, not accidental
/// (ADR 0012).
#[test]
fn u07_the_undo_verbs_route_over_the_daemon_lane() {
    use taskboard_app::commands::{IpcRoute, route_for_ipc};
    assert_eq!(
        route_for_ipc(&Command::Tasks {
            cmd: TasksCmd::Undo { mode: None },
        }),
        IpcRoute::IpcOrLocal
    );
    assert_eq!(
        route_for_ipc(&Command::Tasks {
            cmd: TasksCmd::Redo {
                mode: None,
                confirm: false,
            },
        }),
        IpcRoute::IpcOrLocal
    );
}

/// U-8: the session lane (REPL + daemon socket, `dispatch_line`)
/// serves both verbs end to end on one booted core.
#[tokio::test]
async fn u08_the_session_lane_serves_the_undo_verbs() {
    let dir = tempdir();
    let config = seeded_config(dir.path(), "u08.db").await;

    let store = forbidden_store();
    let app = taskboard_app::bootstrap::bootstrap_in(
        config.clone(),
        store.clone(),
        Arc::new(taskboard_app::notifications::LogSink),
        taskboard_app::bootstrap::BootIdentity::At(dir.path().to_owned()),
        taskboard_app::ui::FrontendPosture::Headless,
    )
    .await
    .expect("session boots");
    let session = BasicSession {
        config: config.clone(),
        store,
        config_path: None,
    };

    let undo_cmd = || Command::Tasks {
        cmd: TasksCmd::Undo { mode: None },
    };
    let redo_cmd = || Command::Tasks {
        cmd: TasksCmd::Redo {
            mode: None,
            confirm: false,
        },
    };

    let mut out = Vec::new();
    let mut err = Vec::new();
    {
        let mut io = CommandIo {
            out: &mut out,
            err: &mut err,
            json: true,
        };
        assert_eq!(
            dispatch_line(&session, &app, undo_cmd(), &mut io).await,
            0,
            "stderr: {}",
            String::from_utf8_lossy(&err)
        );
        assert_eq!(
            dispatch_line(&session, &app, redo_cmd(), &mut io).await,
            0,
            "stderr: {}",
            String::from_utf8_lossy(&err)
        );
    }
    app.shutdown().await;

    // Two JSON receipt lines: undo then redo, in order.
    let lines: Vec<&[u8]> = out
        .split(|b| *b == b'\n')
        .filter(|l| !l.is_empty())
        .collect();
    assert_eq!(lines.len(), 2);
    let first: JournalReceipt = serde_json::from_slice(lines[0]).expect("the undo receipt is JSON");
    let second: JournalReceipt =
        serde_json::from_slice(lines[1]).expect("the redo receipt is JSON");
    assert_eq!(first.verb, JournalVerb::Undo);
    assert_eq!(second.verb, JournalVerb::Redo);

    // Terminal state: undo removed the task, redo brought it back.
    assert_eq!(live_titles(&config).await, vec!["seed task".to_owned()]);
}

/// U-9: a `DeleteBoard` head undoes through the CLI lane into the OD-1
/// typed receipt (#357/#980). Routing only: the domain owns the
/// composite restore and the board/bound facts; the receipt is
/// entry-addressed like every undo receipt.
#[tokio::test]
async fn u09_undo_of_a_deleted_board_head_serves_the_restore_receipt() {
    let dir = tempdir();
    let config = seeded_config(dir.path(), "u09.db").await;

    boards::delete(config.clone(), forbidden_store(), None, true)
        .await
        .expect("the confirmed delete lands");

    let receipt = tasks::undo(config.clone(), forbidden_store())
        .await
        .expect("a delete-board head undoes through the CLI lane");
    assert_eq!(receipt.verb, JournalVerb::Undo);
    assert!(
        uuid::Uuid::parse_str(&receipt.entry).is_ok(),
        "durable uuid"
    );
    assert!(
        receipt.label.is_some(),
        "the just-undone entry is in-window"
    );
}

/// The live board titles, read off a fresh boot (terminal state, not
/// receipt text).
async fn live_board_titles(config: &AppConfig, dir: &std::path::Path) -> Vec<String> {
    let app = taskboard_app::bootstrap::bootstrap_in(
        config.clone(),
        forbidden_store(),
        Arc::new(taskboard_app::notifications::LogSink),
        taskboard_app::bootstrap::BootIdentity::At(dir.to_owned()),
        taskboard_app::ui::FrontendPosture::Headless,
    )
    .await
    .expect("boot");
    let state = app.engine.shared_state().load_full();
    let mut titles: Vec<String> = state
        .boards
        .values()
        .filter(|b| !b.deleted)
        .map(|b| b.title.clone())
        .collect();
    titles.sort();
    app.shutdown().await;
    titles
}

/// U-10: the wave-1 board edit verbs' receipts — a rename head undoes
/// through the CLI lane into the entry-addressed receipt, and the
/// terminal state shows the pre-verb title (the typed outcome, never
/// label text).
#[tokio::test]
async fn u10_rename_undo_receipt_names_the_entry() {
    let dir = tempdir();
    let config = seeded_config(dir.path(), "u10.db").await;

    boards::rename(config.clone(), forbidden_store(), None, "renamed board")
        .await
        .expect("the rename lands");

    let receipt = tasks::undo(config.clone(), forbidden_store())
        .await
        .expect("a rename head undoes through the CLI lane");
    assert_eq!(receipt.verb, JournalVerb::Undo);
    assert!(
        uuid::Uuid::parse_str(&receipt.entry).is_ok(),
        "durable uuid"
    );
    assert!(
        receipt.restored_board.is_none() && receipt.restored_bound.is_none(),
        "an edit verb's receipt carries no restore facts"
    );
    assert_eq!(
        live_board_titles(&config, dir.path()).await,
        vec!["seed board".to_owned()],
        "the undo restored the pre-verb title"
    );
}

/// U-11: a `DeleteBoard` undo's receipt carries the OD-1 typed restore
/// facts — the restored board's uuid and its bound posture. Terminal
/// state: the board is live again.
#[tokio::test]
async fn u11_delete_undo_receipt_carries_the_restore_facts() {
    let dir = tempdir();
    let config = seeded_config(dir.path(), "u11.db").await;

    let created = boards::create(config.clone(), forbidden_store(), "doomed board", None)
        .await
        .expect("the second board boots");
    let doomed = taskboard_domain::BoardId::from_uuid(
        uuid::Uuid::parse_str(&created.id).expect("the receipt's uuid"),
    );

    boards::delete(config.clone(), forbidden_store(), Some(doomed), true)
        .await
        .expect("the confirmed delete lands");

    // Undo twice: the newest head is the delete; the second would hit
    // the create — the first receipt is the one under test.
    let receipt = tasks::undo(config.clone(), forbidden_store())
        .await
        .expect("a delete head undoes through the CLI lane");
    assert_eq!(receipt.verb, JournalVerb::Undo);
    assert_eq!(
        receipt.restored_board.as_deref(),
        Some(doomed.as_uuid().to_string()).as_deref(),
        "the receipt names the restored board"
    );
    // The typed fact is served verbatim: `bound` names the APPLIED
    // binding posture (the pre-image's binding kept pre-push). A
    // standalone core's board is never bound, so the posture reads
    // `false` — the pushed-delete unbound restore is pinned engine-side
    // (the fold suite's undo_of_pushed_delete_board_restores_unbound).
    assert_eq!(receipt.restored_bound, Some(false));
    let titles = live_board_titles(&config, dir.path()).await;
    assert!(
        titles.contains(&"doomed board".to_owned()),
        "the restored board is live again: {titles:?}"
    );
}

/// U-12: a redo of an undone board delete refuses typed at the OD-3
/// consent gate — nothing dispatches (the board stays live) and the
/// redo entry stays on the stack; the refusal is the typed engine
/// rejection, the kebab kind is the ADR 0019 discriminator.
#[tokio::test]
async fn u12_redo_of_an_undone_delete_refuses_the_consent_gate() {
    let dir = tempdir();
    let config = seeded_config(dir.path(), "u12.db").await;

    boards::delete(config.clone(), forbidden_store(), None, true)
        .await
        .expect("the confirmed delete lands");
    tasks::undo(config.clone(), forbidden_store())
        .await
        .expect("the delete head undoes");

    let err = tasks::redo(config.clone(), forbidden_store(), false)
        .await
        .expect_err("the consent gate refuses the bare redo");
    assert_eq!(err.error_kind(), "redo-confirmation-required");
    let CommandError::Engine(rejected) = &err else {
        panic!("the refusal is the engine rejection: {err:?}");
    };
    assert!(
        matches!(
            &**rejected,
            taskboard_state::ExecuteError::Rejected(
                taskboard_domain::CommandError::RedoConfirmationRequired { .. }
            )
        ),
        "typed RedoConfirmationRequired: {rejected:?}"
    );
    // The cancel exit: nothing dispatched, the board is live.
    let titles = live_board_titles(&config, dir.path()).await;
    assert_eq!(
        titles,
        vec!["seed board".to_owned()],
        "the board stays live, nothing dispatched"
    );
}

/// U-13: `redo --confirm` is the strip's confirm exit — the stored
/// delete re-plans (the cascade re-runs) and the redo pointer advances
/// (the Redone receipt).
#[tokio::test]
async fn u13_redo_confirm_redeletes_and_advances() {
    let dir = tempdir();
    let config = seeded_config(dir.path(), "u13.db").await;

    boards::delete(config.clone(), forbidden_store(), None, true)
        .await
        .expect("the confirmed delete lands");
    tasks::undo(config.clone(), forbidden_store())
        .await
        .expect("the delete head undoes");

    let receipt = tasks::redo(config.clone(), forbidden_store(), true)
        .await
        .expect("the consented redo lands");
    assert_eq!(receipt.verb, JournalVerb::Redo);
    let titles = live_board_titles(&config, dir.path()).await;
    assert!(
        titles.is_empty(),
        "the cascade re-ran: no live boards remain: {titles:?}"
    );
}

/// U-14 (#1660): `--confirm` is a redo-only consent flag — `tasks undo`
/// and `tasks undo to <id>` reject it at the clap parse boundary
/// (`UnknownArgument`, nonzero stderr exit), never silently ignoring it.
/// Both placements on `tasks redo to <id>` (`--confirm` before or after
/// `to <id>`) parse with `confirm: true`, and `--confirm` never leaks
/// upward onto `tasks`.
#[test]
fn u14_undo_rejects_confirm_and_redo_to_accepts_both_placements() {
    use clap::error::ErrorKind as ClapErrorKind;

    for argv in [
        &["taskboard", "tasks", "undo", "to", "12345678", "--confirm"][..],
        &["taskboard", "tasks", "undo", "--confirm"][..],
        &["taskboard", "tasks", "undo", "--confirm", "to", "12345678"][..],
        &["taskboard", "tasks", "--confirm", "redo"][..],
    ] {
        let Err(err) = Cli::try_parse_from(argv) else {
            panic!("must reject --confirm on {argv:?}");
        };
        assert_eq!(
            err.kind(),
            ClapErrorKind::UnknownArgument,
            "typed clap rejection for {argv:?}"
        );
        assert!(err.use_stderr(), "usage error exits nonzero for {argv:?}");
    }

    assert!(matches!(
        parse_tasks(&["tasks", "redo", "--confirm"]),
        TasksCmd::Redo {
            mode: None,
            confirm: true,
        }
    ));
    for argv in [
        &["tasks", "redo", "to", "12345678", "--confirm"][..],
        &["tasks", "redo", "--confirm", "to", "12345678"][..],
    ] {
        assert!(
            matches!(
                parse_tasks(argv),
                TasksCmd::Redo {
                    mode: Some(taskboard_app::cli::JournalJump::To { ref id }),
                    confirm: true,
                } if id == "12345678"
            ),
            "redo to with --confirm must carry confirm: true for {argv:?}"
        );
    }
}

/// U-15 (#1660 sibling silent-ignore): `tasks redo --confirm to <id>`
/// through the real clap parse + `dispatch_line` forwards `confirm: true`
/// to `redo_to_on` so the undone board delete re-runs instead of
/// silently ignoring `--confirm`.
#[tokio::test]
async fn u15_session_lane_redo_confirm_before_to_redeletes_board() {
    let dir = tempdir();
    let config = seeded_config(dir.path(), "u15.db").await;

    boards::delete(config.clone(), forbidden_store(), None, true)
        .await
        .expect("the confirmed delete lands");
    tasks::undo(config.clone(), forbidden_store())
        .await
        .expect("the delete head undoes");

    let store = forbidden_store();
    let app = taskboard_app::bootstrap::bootstrap_in(
        config.clone(),
        store.clone(),
        Arc::new(taskboard_app::notifications::LogSink),
        taskboard_app::bootstrap::BootIdentity::At(dir.path().to_owned()),
        taskboard_app::ui::FrontendPosture::Headless,
    )
    .await
    .expect("session boots");
    let session = BasicSession {
        config: config.clone(),
        store,
        config_path: None,
    };

    let target_id = app
        .engine
        .shared_state()
        .load()
        .undo
        .redo_delete
        .expect("undone delete sits at redo head")
        .entry
        .as_uuid()
        .to_string();

    let cli = Cli::try_parse_from(["taskboard", "tasks", "redo", "--confirm", "to", &target_id])
        .expect("redo --confirm to <id> parses");
    let cmd = cli.command.expect("parsed command");

    let mut out = Vec::new();
    let mut err = Vec::new();
    let exit = {
        let mut io = CommandIo {
            out: &mut out,
            err: &mut err,
            json: true,
        };
        dispatch_line(&session, &app, cmd, &mut io).await
    };
    app.shutdown().await;

    assert_eq!(exit, 0, "stderr: {}", String::from_utf8_lossy(&err));
    let receipt: JournalReceipt = serde_json::from_slice(&out).expect("the redo receipt is JSON");
    assert_eq!(receipt.verb, JournalVerb::Redo);
    assert_eq!(receipt.entry, target_id);
    let titles = live_board_titles(&config, dir.path()).await;
    assert!(
        titles.is_empty(),
        "the cascade re-ran: no live boards remain: {titles:?}"
    );
}
