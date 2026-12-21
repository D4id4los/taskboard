// SPDX-License-Identifier: AGPL-3.0-only
//! The habit board-move CLI journeys (#1766 W-6, US-3/S3): `habits
//! update --board` over hermetic standalone tempdirs — the h-series
//! anatomy (one invocation is a full boot/work/shutdown "process";
//! receipts asserted as typed values; refusals via `matches!`/
//! `error_kind()`, never message text). The board move itself is the
//! engine's landed placement law; these tests pin the CLI routing.

use clap::Parser as _;

use taskboard_app::cli::{Cli, Command};
use taskboard_app::commands::CommandError;
use taskboard_app::commands::boards;
use taskboard_app::commands::habits::{self, HabitsInvocation};
use taskboard_app::commands::output::{HabitAddReceipt, HabitListView, HabitUpdateReceipt};
use taskboard_app::config::AppConfig;

#[path = "common/mod.rs"]
mod common;

use common::{disk_config, error_envelope, forbidden_store, standalone_config, tempdir, vec_io};

/// Parses one `taskboard habits …` argv through the real clap surface
/// and collapses it (the dispatch entry's own shape).
fn parse(argv: &[&str]) -> HabitsInvocation {
    let mut cmdline = vec!["taskboard"];
    cmdline.extend_from_slice(argv);
    let cli = Cli::try_parse_from(&cmdline).expect("the argv parses");
    let Some(Command::Habits { cmd }) = cli.command else {
        panic!("the argv selects the habits group");
    };
    habits::collapse(cmd)
}

/// Runs one invocation on the one-shot lane: a full boot/work/shutdown
/// "process" over the config's db (the h-series anatomy) — every call
/// is a fresh boot, which is what makes the durability legs plain.
async fn run_one(
    config: &AppConfig,
    invocation: HabitsInvocation,
) -> Result<habits::HabitOutcome, CommandError> {
    habits::run(config.clone(), forbidden_store(), invocation).await
}

/// Seeds the fresh db with one live board per title and returns the
/// config plus the boards' uuid strings (the `--board` flags' tokens).
async fn seeded_boards(
    dir: &std::path::Path,
    db: &str,
    titles: &[&str],
) -> (AppConfig, Vec<String>) {
    let config = standalone_config(dir, db);
    let mut ids = Vec::new();
    for title in titles {
        let receipt = boards::create(config.clone(), forbidden_store(), title, None)
            .await
            .expect("board create boots");
        ids.push(receipt.id);
    }
    (config, ids)
}

/// Mints the typed id behind a board's uuid token (the flag's value).
fn board_id(uuid: &str) -> taskboard_domain::BoardId {
    taskboard_domain::BoardId::from_uuid(uuid::Uuid::parse_str(uuid).expect("uuid"))
}

/// Adds one daily habit on the named board.
async fn add_habit(config: &AppConfig, title: &str, board: &str) {
    run_one(
        config,
        parse(&["habits", "add", title, "--daily", "--board", board]),
    )
    .await
    .expect("habit add");
}

/// The typed list observable for "the habit now lives on board B"
/// (the `habits list --board` projection, in stored manual order).
async fn list_titles(config: &AppConfig, board: &str) -> Vec<String> {
    let listed = run_one(config, parse(&["habits", "list", "--board", board]))
        .await
        .expect("list");
    let habits::HabitOutcome::Listed(HabitListView { habits }) = listed else {
        panic!("the list outcome: {listed:?}");
    };
    habits.into_iter().map(|row| row.title).collect()
}

/// The placement refusal's typed shape: the DOMAIN's
/// `HabitBoardNotLive` variant wrapped the app's standing way, naming
/// the flag's board (the `error_kind()` reading is
/// `habit-board-not-live` — the variant IS that kind's source).
fn assert_not_live_refusal(err: &CommandError, expected_board: taskboard_domain::BoardId) {
    assert!(
        matches!(
            err,
            CommandError::Engine(boxed)
            if matches!(
                &**boxed,
                taskboard_state::ExecuteError::Rejected(
                    taskboard_domain::CommandError::HabitBoardNotLive { board, .. },
                ) if *board == expected_board,
            )
        ),
        "{err:?}"
    );
}

/// The clap surface: `--board <uuid>` parses into the update
/// invocation's board leg with every other edit leg untouched (the
/// sparse-parse law); a malformed board token is a clap usage error at
/// the parse boundary — the `parse_board_id` law, the id typed before
/// any dispatch.
#[test]
fn cli_update_board_parse_carries_the_uuid() {
    const BOARD: &str = "0193b400-0000-7c89-ab01-2345abcdef01";
    let board = taskboard_domain::BoardId::from_uuid(uuid::Uuid::parse_str(BOARD).expect("uuid"));
    let HabitsInvocation::Update {
        habit,
        title,
        target,
        at,
        description,
        day,
        days,
        reminder,
        order,
        before,
        after,
        continued_from,
        board: parsed,
    } = parse(&["habits", "update", "water", "--board", BOARD])
    else {
        panic!("the argv selects the update verb");
    };
    assert_eq!(habit, "water");
    assert_eq!(parsed, Some(board));
    assert_eq!(title, None, "sparse parse: no title leg");
    assert_eq!(target, None, "sparse parse: no target leg");
    assert_eq!(at, None, "sparse parse: no anchor-chip leg");
    assert_eq!(description, None, "sparse parse: no description leg");
    assert_eq!(day, None, "sparse parse: no anchor-day leg");
    assert_eq!(days, None, "sparse parse: no scheduled-days leg");
    assert_eq!(reminder, None, "sparse parse: no reminder leg");
    assert_eq!(order, None, "sparse parse: no order leg");
    assert_eq!(before, None, "sparse parse: no --before leg");
    assert_eq!(after, None, "sparse parse: no --after leg");
    assert_eq!(continued_from, None, "sparse parse: no seam leg");

    let malformed = Cli::try_parse_from([
        "taskboard",
        "habits",
        "update",
        "water",
        "--board",
        "not-a-uuid",
    ])
    .expect_err("a malformed board token is a usage error");
    assert!(
        matches!(
            malformed.kind(),
            clap::error::ErrorKind::InvalidValue | clap::error::ErrorKind::ValueValidation
        ),
        "{:?}",
        malformed.kind()
    );
}

/// US-3/S3 (the W-6 exact-name nomination): `habits update --board`
/// routes the board change — the receipt is the update verb's own
/// (`HabitOutcome::Updated`, `changed: true`; no second receipt kind
/// is produced, the move rides the ONE `UpdateHabit`), and the change
/// survives the boot boundary: the habit lists on the target board
/// and no longer on the source.
#[tokio::test]
async fn us3_s3_cli_update_board_routes_the_change() {
    let dir = tempdir();
    let (config, ids) = seeded_boards(dir.path(), "us3-s3.db", &["first", "second"]).await;
    let [first, second]: [String; 2] = ids.try_into().expect("two boards");
    add_habit(&config, "water", &first).await;

    let updated = run_one(
        &config,
        parse(&["habits", "update", "water", "--board", &second]),
    )
    .await
    .expect("the board move");
    let habits::HabitOutcome::Updated(HabitUpdateReceipt { changed: true, .. }) = &updated else {
        panic!("the move receipt: {updated:?}");
    };

    assert_eq!(list_titles(&config, &second).await, vec!["water"]);
    assert_eq!(list_titles(&config, &first).await, Vec::<String>::new());
}

/// A `--board` uuid naming no board refuses typed
/// (`HabitBoardNotLive` naming the flag's id), and the habit stays on
/// its board — nothing applied.
#[tokio::test]
async fn cli_update_board_refuses_absent_target_before_dispatch() {
    // A well-formed uuid that names no board in this fresh db.
    const ABSENT: &str = "0193b400-ffff-7c89-ab01-2345abcdef01";
    let dir = tempdir();
    let (config, ids) = seeded_boards(dir.path(), "absent-target.db", &["first", "second"]).await;
    let first = &ids[0];
    add_habit(&config, "water", first).await;

    let err = run_one(
        &config,
        parse(&["habits", "update", "water", "--board", ABSENT]),
    )
    .await
    .expect_err("an absent target refuses");
    assert_not_live_refusal(&err, board_id(ABSENT));

    assert_eq!(list_titles(&config, first).await, vec!["water"]);
}

/// The archived leg of the placement refusal (the case
/// `resolve_board` deliberately does not carry — archived boards stay
/// commandable, placement does not): same typed shape, state
/// untouched.
#[tokio::test]
async fn cli_update_board_refuses_archived_target_before_dispatch() {
    let dir = tempdir();
    let (config, ids) = seeded_boards(dir.path(), "archived-target.db", &["first", "second"]).await;
    let [first, second]: [String; 2] = ids.try_into().expect("two boards");
    add_habit(&config, "water", &first).await;
    boards::archive(
        config.clone(),
        forbidden_store(),
        Some(board_id(&second)),
        true,
    )
    .await
    .expect("the archive");

    let err = run_one(
        &config,
        parse(&["habits", "update", "water", "--board", &second]),
    )
    .await
    .expect_err("an archived target refuses");
    assert_not_live_refusal(&err, board_id(&second));

    assert_eq!(list_titles(&config, &first).await, vec!["water"]);
}

/// The tombstoned leg (the three-way law's third leg, asserted
/// separately so no leg can silently degrade into another): same
/// typed shape, state untouched.
#[tokio::test]
async fn cli_update_board_refuses_deleted_target_before_dispatch() {
    let dir = tempdir();
    let (config, ids) = seeded_boards(dir.path(), "deleted-target.db", &["first", "second"]).await;
    let [first, second]: [String; 2] = ids.try_into().expect("two boards");
    add_habit(&config, "water", &first).await;
    boards::delete(
        config.clone(),
        forbidden_store(),
        Some(board_id(&second)),
        true,
    )
    .await
    .expect("the delete");

    let err = run_one(
        &config,
        parse(&["habits", "update", "water", "--board", &second]),
    )
    .await
    .expect_err("a deleted target refuses");
    assert_not_live_refusal(&err, board_id(&second));

    assert_eq!(list_titles(&config, &first).await, vec!["water"]);
}

/// The refusal envelope's machine lane (#1978): the
/// `habit-board-not-live` error body names the refused ids — `detail`
/// is exactly `"<habit uuid> (board <board uuid>)"` (the
/// `BoardAlreadyBound` arm's grammar, ADR 0009's structural detail),
/// with the kind and the exit code unchanged.
#[tokio::test]
async fn cli_update_board_refusal_envelope_names_the_ids() {
    // A well-formed uuid that names no board in this fresh db.
    const ABSENT: &str = "0193b400-ffff-7c89-ab01-2345abcdef01";
    let dir = tempdir();
    let (config, config_path) = disk_config(dir.path(), "not-live-envelope.db");
    let board = boards::create(config.clone(), forbidden_store(), "first", None)
        .await
        .expect("board create boots");
    let added = run_one(
        &config,
        parse(&["habits", "add", "water", "--daily", "--board", &board.id]),
    )
    .await
    .expect("habit add");
    let habits::HabitOutcome::Added(HabitAddReceipt { habit: Some(row) }) = added else {
        panic!("the add receipt: {added:?}");
    };
    let habit_uuid = row.habit_id;

    let mut out = Vec::new();
    let mut err = Vec::new();
    let mut io = vec_io(&mut out, &mut err);
    let code = habits::habits_command(
        &mut io,
        Some(config_path),
        parse(&["habits", "update", "water", "--board", ABSENT]),
    )
    .await;
    assert_eq!(code, 1, "the placement refusal's typed exit code");
    let envelope = error_envelope(&err);
    assert_eq!(
        envelope["error"]["kind"], "habit-board-not-live",
        "the refusal's kind, unchanged"
    );
    assert_eq!(
        envelope["error"]["detail"],
        format!("{habit_uuid} (board {ABSENT})"),
        "the envelope names the refused ids"
    );
}

/// `--board <the habit's current board>` is the engine's unchanged
/// mask: the typed no-op receipt (`changed: false`), exit-0 outcome,
/// the habit still on its board (D3's pin — never an error).
#[tokio::test]
async fn cli_update_board_unchanged_target_is_the_no_op() {
    let dir = tempdir();
    let (config, ids) =
        seeded_boards(dir.path(), "unchanged-target.db", &["first", "second"]).await;
    let [first, _second]: [String; 2] = ids.try_into().expect("two boards");
    add_habit(&config, "water", &first).await;

    let updated = run_one(
        &config,
        parse(&["habits", "update", "water", "--board", &first]),
    )
    .await
    .expect("the unchanged target is accepted");
    let habits::HabitOutcome::Updated(HabitUpdateReceipt { changed: false, .. }) = updated else {
        panic!("the no-op receipt: {updated:?}");
    };

    assert_eq!(list_titles(&config, &first).await, vec!["water"]);
}

/// The D6 pin (emergent sequencing, kept per plan §8 Q-2's
/// recommendation): the `--before` neighbour resolves against the
/// habit's NEW board after the same invocation's board move — a
/// neighbour on the target board moves AND places in one invocation;
/// a neighbour still on the old board reads `MoveNeighbourMismatch`
/// typed (the #1356 per-section law).
#[tokio::test]
async fn cli_update_board_and_before_place_within_the_target_board() {
    let dir = tempdir();
    let (config, ids) = seeded_boards(
        dir.path(),
        "board-and-before.db",
        &["first", "second", "third"],
    )
    .await;
    let [first, second, third]: [String; 3] = ids.try_into().expect("three boards");
    add_habit(&config, "moved", &first).await;
    add_habit(&config, "stay", &first).await;
    add_habit(&config, "legacy", &first).await;
    add_habit(&config, "peer", &second).await;

    let placed = run_one(
        &config,
        parse(&[
            "habits", "update", "moved", "--board", &second, "--before", "peer",
        ]),
    )
    .await
    .expect("the move-and-place invocation");
    let habits::HabitOutcome::Updated(HabitUpdateReceipt { changed: true, .. }) = &placed else {
        panic!("the move-and-place receipt: {placed:?}");
    };
    assert_eq!(list_titles(&config, &second).await, vec!["moved", "peer"]);
    assert_eq!(list_titles(&config, &first).await, vec!["stay", "legacy"]);

    // The old-board neighbour: the neighbour must live on the habit's
    // (new) board — the per-section reorder grammar refuses typed.
    let err = run_one(
        &config,
        parse(&[
            "habits", "update", "stay", "--board", &third, "--before", "legacy",
        ]),
    )
    .await
    .expect_err("an old-board neighbour refuses");
    assert!(
        matches!(err, CommandError::MoveNeighbourMismatch { .. }),
        "{err:?}"
    );
}
