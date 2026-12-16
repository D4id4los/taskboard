// SPDX-License-Identifier: AGPL-3.0-only
//! The habit board-move CLI journeys (#1766 W-6, US-3/S3): `habits
//! update --board` over hermetic standalone tempdirs — the h-series
//! anatomy (one invocation is a full boot/work/shutdown "process";
//! receipts asserted as typed values; refusals via `matches!`/
//! `error_kind()`, never message text). The board move itself is the
//! engine's landed placement law; these tests pin the CLI routing.

use clap::Parser as _;

use taskboard_app::cli::{Cli, Command};
use taskboard_app::commands::habits::{self, HabitsInvocation};

#[path = "common/mod.rs"]
mod common;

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
