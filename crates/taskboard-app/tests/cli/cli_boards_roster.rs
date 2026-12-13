// SPDX-License-Identifier: AGPL-3.0-only
//! The `boards roster` journeys (US-5, chunk 4): the local roster read
//! — every non-deleted board exactly once with its binding attribution
//! (channel and connector), archived boards included and flagged, the
//! typed empty state, and the standalone posture note. Harness law
//! (`cli_config_facts.rs` shape): structural assertions only — the JSON
//! lane is the asserted surface; help and error prose never is. The
//! rendered-text exception stays canonical data forms (ids, titles,
//! kebab channel words, the `[archived]` token, the `-` marker).
//! Bindings come from the shared `common` seed fixtures (deck- and
//! files-payload variants); unbound boards come from real `boards
//! create` dispatches.

use clap::Parser;
use serde_json::Value;

use taskboard_app::cli::{BoardsCmd, Cli, Command};
use taskboard_app::commands::{CommandCtx, dispatch};

use crate::common;

use common::{
    EnvOverride, disk_config, one_json_line, seed_files_board_binding, seed_tagged_board_binding,
    taskboard_env_lock, tempdir, vec_io,
};

/// Drives one `boards roster` line through the one-shot dispatch (the
/// `IpcOrLocal` lane's local leg; no daemon serves these tempdirs) over
/// the disk config; returns the exit code with the stdout/stderr
/// captures.
async fn run_roster(config_path: &std::path::Path) -> (u8, Vec<u8>, Vec<u8>) {
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = {
        let io = vec_io(&mut out, &mut err);
        dispatch(
            Command::Boards {
                cmd: BoardsCmd::Roster,
            },
            CommandCtx {
                config_path: Some(config_path.to_owned()),
                io,
            },
        )
        .await
    };
    (code, out, err)
}

/// Creates one unbound local board through the real `boards create`
/// dispatch (the stand-alone first-run verb) and returns the minted
/// uuid (the scripting id the roster rows carry).
async fn create_board(config_path: &std::path::Path, title: &str) -> String {
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = {
        let io = vec_io(&mut out, &mut err);
        dispatch(
            Command::Boards {
                cmd: BoardsCmd::Create {
                    title: title.to_owned(),
                    color: None,
                },
            },
            CommandCtx {
                config_path: Some(config_path.to_owned()),
                io,
            },
        )
        .await
    };
    assert_eq!(code, 0, "the create lands");
    one_json_line(&out)["id"]
        .as_str()
        .expect("the minted board uuid")
        .to_owned()
}

/// Archives one board through the real `boards archive` dispatch.
async fn archive_board(config_path: &std::path::Path, board: &str) {
    let mut out = Vec::new();
    let mut err = Vec::new();
    let board_id =
        taskboard_domain::BoardId::from_uuid(uuid::Uuid::parse_str(board).expect("board uuid"));
    let code = {
        let io = vec_io(&mut out, &mut err);
        dispatch(
            Command::Boards {
                cmd: BoardsCmd::Archive {
                    board: Some(board_id),
                },
            },
            CommandCtx {
                config_path: Some(config_path.to_owned()),
                io,
            },
        )
        .await
    };
    assert_eq!(code, 0, "the archive lands");
}

/// Deletes one board through the real confirm ceremony (the mutation
/// verb whose tombstone the roster must keep out).
async fn delete_board(config_path: &std::path::Path, board: &str) {
    let mut out = Vec::new();
    let mut err = Vec::new();
    let board_id =
        taskboard_domain::BoardId::from_uuid(uuid::Uuid::parse_str(board).expect("board uuid"));
    let code = {
        let io = vec_io(&mut out, &mut err);
        dispatch(
            Command::Boards {
                cmd: BoardsCmd::Delete {
                    board: Some(board_id),
                    confirm: true,
                },
            },
            CommandCtx {
                config_path: Some(config_path.to_owned()),
                io,
            },
        )
        .await
    };
    assert_eq!(code, 0, "the confirmed delete lands");
}

/// The seeded board's uuid in the hand-over form (the seed helper takes
/// a `u128` local id; the roster rows carry the uuid string).
fn seeded_id(local_id: u128) -> String {
    uuid::Uuid::from_u128(local_id).to_string()
}

/// The roster row addressed by its board id.
fn row_by_id<'a>(boards: &'a [Value], id: &str) -> &'a Value {
    boards
        .iter()
        .find(|row| row["id"].as_str() == Some(id))
        .unwrap_or_else(|| panic!("the {id} roster row is present"))
}

/// US-5/S1 (AC-1): two boards, one bound through the tagged-binding
/// seed — both appear exactly once; the bound row carries the
/// structural channel tag and the config-minted connector name; the
/// unbound row carries the honest nulls; exit 0.
#[tokio::test]
async fn us5_s1_roster_lists_each_live_board_once_attributed() {
    let _env = taskboard_env_lock();
    let dir = tempdir();
    let db = dir.path().join("us5s1.db");
    seed_tagged_board_binding(&db, 0x00DA_0051, 41, "nextcloud", "bound board").await;
    let (_config, config_path) = disk_config(dir.path(), "us5s1.db");
    let solo = create_board(&config_path, "solo board").await;

    let (code, out, err) = run_roster(&config_path).await;
    assert_eq!(code, 0, "the roster read is a success shape");
    let projection = one_json_line(&out);
    let boards = projection["boards"].as_array().expect("the boards array");
    assert_eq!(boards.len(), 2, "each live board appears exactly once");

    let bound = row_by_id(boards, &seeded_id(0x00DA_0051));
    assert_eq!(bound["title"], "bound board");
    assert_eq!(bound["archived"], false);
    assert_eq!(
        bound["channel"], "deck",
        "the structural channel tag (the remote id's payload type)"
    );
    assert_eq!(
        bound["connector"], "nextcloud",
        "the binding's config-minted connector name"
    );

    let unbound = row_by_id(boards, &solo);
    assert_eq!(unbound["title"], "solo board");
    assert!(unbound["channel"].is_null(), "unbound: the honest null");
    assert!(unbound["connector"].is_null(), "unbound: the honest null");
    assert!(
        err.is_empty(),
        "a successful read writes nothing to the error lane"
    );
}

/// US-5/S2: over the stand-alone tier the roster is still the full
/// local roster (exit 0, rows present) and the typed posture note is
/// present; every row's attribution is null (an unbound install).
#[tokio::test]
async fn us5_s2_standalone_roster_exits_zero_with_the_typed_note() {
    let _env = taskboard_env_lock();
    let dir = tempdir();
    let (_config, config_path) = disk_config(dir.path(), "us5s2.db");
    let solo = create_board(&config_path, "lone board").await;

    let (code, out, err) = run_roster(&config_path).await;
    assert_eq!(code, 0, "the stand-alone roster is not a refusal");
    let projection = one_json_line(&out);
    assert!(
        projection["note"].is_string(),
        "the typed posture note is present"
    );
    let boards = projection["boards"].as_array().expect("the boards array");
    assert_eq!(boards.len(), 1, "the local boards are the roster's subject");
    let row = row_by_id(boards, &solo);
    assert!(
        row["channel"].is_null() && row["connector"].is_null(),
        "an unbound install attributes nothing"
    );
    assert!(
        err.is_empty(),
        "a successful read writes nothing to the error lane"
    );
}

/// US-5/S3: the `--json` lane is exactly one typed line — the global
/// flag parses through the real clap surface (the verb itself carries
/// no flags) and every row carries the five typed fields.
#[tokio::test]
async fn us5_s3_roster_json_is_one_typed_line() {
    let _env = taskboard_env_lock();
    let dir = tempdir();
    let db = dir.path().join("us5s3.db");
    seed_tagged_board_binding(&db, 0x00DA_0053, 43, "nextcloud", "typed").await;
    let (_config, config_path) = disk_config(dir.path(), "us5s3.db");
    create_board(&config_path, "unbound").await;

    let cli =
        Cli::try_parse_from(["taskboard", "--json", "boards", "roster"]).expect("the argv parses");
    assert!(cli.json, "the global --json flag parses");
    assert!(
        matches!(
            cli.command,
            Some(Command::Boards {
                cmd: BoardsCmd::Roster
            })
        ),
        "the flag-less roster subcommand"
    );

    let (code, out, _err) = run_roster(&config_path).await;
    assert_eq!(code, 0);
    // `one_json_line` asserts the exactly-one-line contract itself.
    let projection = one_json_line(&out);
    assert!(
        projection["boards"].is_array(),
        "the boards array is present"
    );
    for row in projection["boards"].as_array().expect("the boards array") {
        assert!(row["id"].is_string(), "the local uuid is typed");
        assert!(row["title"].is_string(), "the title is typed");
        assert!(row["archived"].is_boolean(), "the archived flag is typed");
        assert!(
            row["channel"].is_string() || row["channel"].is_null(),
            "the channel is kebab-or-null, got {:?}",
            row["channel"]
        );
        assert!(
            row["connector"].is_string() || row["connector"].is_null(),
            "the connector is name-or-null, got {:?}",
            row["connector"]
        );
    }
}

/// Archived boards stay listed and flagged (ruling Q6): the archived
/// row rides the roster with `archived: true`; the live row is
/// unchanged.
#[tokio::test]
async fn archived_boards_stay_listed_and_flagged() {
    let _env = taskboard_env_lock();
    let dir = tempdir();
    let db = dir.path().join("archived.db");
    seed_tagged_board_binding(&db, 0x00DA_0054, 44, "nextcloud", "kept").await;
    let (_config, config_path) = disk_config(dir.path(), "archived.db");
    let shelved = create_board(&config_path, "shelved").await;
    archive_board(&config_path, &shelved).await;

    let (code, out, _err) = run_roster(&config_path).await;
    assert_eq!(code, 0);
    let projection = one_json_line(&out);
    let boards = projection["boards"].as_array().expect("the boards array");
    assert_eq!(boards.len(), 2, "the archived board stays listed (Q6)");
    let shelved_row = row_by_id(boards, &shelved);
    assert_eq!(shelved_row["archived"], true, "the archived flag is honest");
    assert!(
        shelved_row["channel"].is_null() && shelved_row["connector"].is_null(),
        "archiving changes the flags, never the attribution"
    );
    let kept_row = row_by_id(boards, &seeded_id(0x00DA_0054));
    assert_eq!(kept_row["archived"], false, "the live row is unchanged");
    assert_eq!(kept_row["channel"], "deck");
    assert_eq!(kept_row["connector"], "nextcloud");
}

/// Deleted (tombstoned) boards stay out of the roster: the delete
/// ceremony's settlement facts are not roster facts (D2).
#[tokio::test]
async fn deleted_boards_stay_out_of_the_roster() {
    let _env = taskboard_env_lock();
    let dir = tempdir();
    let db = dir.path().join("deleted.db");
    seed_tagged_board_binding(&db, 0x00DA_0055, 45, "nextcloud", "doomed").await;
    let (_config, config_path) = disk_config(dir.path(), "deleted.db");
    let survivor = create_board(&config_path, "survivor").await;
    delete_board(&config_path, &seeded_id(0x00DA_0055)).await;

    let (code, out, _err) = run_roster(&config_path).await;
    assert_eq!(code, 0);
    let projection = one_json_line(&out);
    let boards = projection["boards"].as_array().expect("the boards array");
    let ids: Vec<&str> = boards
        .iter()
        .map(|row| row["id"].as_str().expect("the row id is typed"))
        .collect();
    assert_eq!(ids, vec![survivor.as_str()], "only the live board remains");
}

/// The zero-boards roster is the typed empty success shape (D3): exit
/// 0, `boards: []`, the note per posture (stand-alone here).
#[tokio::test]
async fn empty_roster_is_the_typed_success_shape() {
    let _env = taskboard_env_lock();
    let dir = tempdir();
    let (_config, config_path) = disk_config(dir.path(), "empty.db");

    let (code, out, err) = run_roster(&config_path).await;
    assert_eq!(code, 0, "the honest empty roster is a success shape");
    let projection = one_json_line(&out);
    assert_eq!(
        projection["boards"]
            .as_array()
            .expect("the boards array")
            .len(),
        0,
        "the empty roster carries no rows"
    );
    assert!(
        projection["note"].is_string(),
        "the posture note rides the empty roster too"
    );
    assert!(
        err.is_empty(),
        "a successful read writes nothing to the error lane"
    );
}

/// The D5 order: bound boards group by connector name ascending, the
/// `(title, id)` tiebreak inside a group, unbound boards last — the
/// drift guard for the re-housed fold shape (the GUI fold's rank is
/// card-relative and has no CLI meaning).
#[tokio::test]
async fn bound_boards_group_by_connector_then_title() {
    let _env = taskboard_env_lock();
    let dir = tempdir();
    let db = dir.path().join("order.db");
    // alpha group: one plain, two same-titled (the id tiebreak);
    // beta group: one; unbound: one that would sort first alphabetically.
    seed_tagged_board_binding(&db, 0x00DA_00B1, 51, "alpha", "twin").await;
    seed_tagged_board_binding(&db, 0x00DA_00B2, 52, "alpha", "twin").await;
    seed_tagged_board_binding(&db, 0x00DA_00B3, 53, "beta", "mid").await;
    seed_tagged_board_binding(&db, 0x00DA_00B4, 54, "alpha", "echo").await;
    let (_config, config_path) = disk_config(dir.path(), "order.db");
    let aaa = create_board(&config_path, "aaa").await;

    let (code, out, _err) = run_roster(&config_path).await;
    assert_eq!(code, 0);
    let projection = one_json_line(&out);
    let boards = projection["boards"].as_array().expect("the boards array");
    let ids: Vec<String> = boards
        .iter()
        .map(|row| row["id"].as_str().expect("the row id is typed").to_owned())
        .collect();
    let expected = vec![
        seeded_id(0x00DA_00B4), // alpha/echo — title order inside alpha
        seeded_id(0x00DA_00B1), // alpha/twin — the id tiebreak, first
        seeded_id(0x00DA_00B2), // alpha/twin — the id tiebreak, second
        seeded_id(0x00DA_00B3), // beta/mid — the second connector group
        aaa,                    // unbound — always last
    ];
    assert_eq!(
        ids, expected,
        "connector-ascending, (title, id) inside, unbound last"
    );
    let connectors: Vec<Option<&str>> =
        boards.iter().map(|row| row["connector"].as_str()).collect();
    assert_eq!(
        connectors,
        vec![
            Some("alpha"),
            Some("alpha"),
            Some("alpha"),
            Some("beta"),
            None
        ],
        "the groups ride the rows in order"
    );
}

/// The pure-read posture: two roster runs over the same install produce
/// byte-identical stdout (nothing is dispatched, nothing mutates).
#[tokio::test]
async fn second_read_is_identical() {
    let _env = taskboard_env_lock();
    let dir = tempdir();
    let db = dir.path().join("idem.db");
    seed_tagged_board_binding(&db, 0x00DA_0058, 58, "nextcloud", "stable").await;
    let (_config, config_path) = disk_config(dir.path(), "idem.db");
    create_board(&config_path, "steady").await;

    let (first_code, first_out, first_err) = run_roster(&config_path).await;
    let (second_code, second_out, second_err) = run_roster(&config_path).await;
    assert_eq!(first_code, 0);
    assert_eq!(second_code, 0);
    assert_eq!(first_out, second_out, "the second read is byte-identical");
    assert_eq!(first_err, second_err);
}

/// The channel detector's files arm: a files-payload binding (the
/// adoption path's production shape — the synthetic `files-sync`
/// connector identity, `board_move.rs`) reads the `files` channel and
/// carries the identity's name.
#[tokio::test]
async fn files_bound_boards_carry_the_files_channel() {
    let _env = taskboard_env_lock();
    let dir = tempdir();
    let db = dir.path().join("files.db");
    seed_files_board_binding(
        &db,
        0x00DA_00F1,
        uuid::Uuid::from_u128(0x5EED_00F1),
        "files-sync",
        "files board",
    )
    .await;
    let (_config, config_path) = disk_config(dir.path(), "files.db");

    let (code, out, _err) = run_roster(&config_path).await;
    assert_eq!(code, 0);
    let projection = one_json_line(&out);
    let boards = projection["boards"].as_array().expect("the boards array");
    let row = row_by_id(boards, &seeded_id(0x00DA_00F1));
    assert_eq!(
        row["channel"], "files",
        "the payload type decides the channel, never the connector name"
    );
    assert_eq!(
        row["connector"], "files-sync",
        "the synthetic files identity rides the row as its name"
    );
}

/// The posture note's other leg (present exactly when no sync connector
/// is configured): over a `[[sync.connectors]]` config the payload
/// carries no note key at all (the `skip_serializing_if` seam), exit 0.
#[tokio::test]
async fn connected_config_suppresses_the_posture_note() {
    let _env = taskboard_env_lock();
    // A configured world resolves its connector's credential loudly at
    // boot, so the env store carries a fixture secret (the env lock
    // keeps the process off the machine's real TASKBOARD_* state; the
    // refused server URL means no pull ever succeeds — and the unbound
    // world settles the boot-pull wait instantly regardless).
    let _password = EnvOverride::set("TASKBOARD_APP_PASSWORD", "fixture-app-password");
    let dir = tempdir();
    let config_path = dir.path().join("taskboard.toml");
    std::fs::write(
        &config_path,
        format!(
            "[storage]\ndb_path = '{}'\n\
             [nextcloud]\ncredential_store = 'env'\n\
             [[sync.connectors]]\nname = \"alpha\"\nbackend = \"nextcloud\"\n\
             server_url = \"http://127.0.0.1:9\"\nusername = \"alice\"\n\
             [sync]\npoll_interval_secs = 1\nbackoff_initial_secs = 1\nbackoff_max_secs = 5\n\
             [app]\nshutdown_timeout_secs = 1\n",
            dir.path().join("connected.db").display()
        ),
    )
    .expect("config written");
    create_board(&config_path, "unbound").await;

    let (code, out, err) = run_roster(&config_path).await;
    assert_eq!(code, 0, "the connected roster is a success shape");
    let projection = one_json_line(&out);
    assert!(
        projection.get("note").is_none(),
        "a configured connector suppresses the note entirely, got {:?}",
        projection.get("note")
    );
    let boards = projection["boards"].as_array().expect("the boards array");
    assert_eq!(boards.len(), 1, "the local board is still the subject");
    assert!(
        err.is_empty(),
        "a successful read writes nothing to the error lane"
    );
}

/// The text lane's canonical row grammar (`cli_output.rs:123`
/// exception — ids, titles, kebab channel words, the `[archived]`
/// token, the `-` marker): one line per board, `[archived]` only on
/// archived lines, the note as the trailing footer line. Pure render
/// fn over a constructed view; the note is a fixture string, so no
/// production prose is pinned.
#[test]
fn render_text_roster_carries_the_canonical_row_forms() {
    use taskboard_app::commands::boards::render_text_roster;
    use taskboard_app::commands::output::{BoardRosterRow, BoardsRosterView};

    let fixture_note = "fixture posture note".to_owned();
    let view = BoardsRosterView {
        boards: vec![
            BoardRosterRow {
                id: "0000da00-0000-0000-0000-0000000000a1".to_owned(),
                title: "bound".to_owned(),
                archived: false,
                channel: Some("deck".to_owned()),
                connector: Some("nextcloud".to_owned()),
            },
            BoardRosterRow {
                id: "0000da00-0000-0000-0000-0000000000a2".to_owned(),
                title: "shelved".to_owned(),
                archived: true,
                channel: None,
                connector: None,
            },
            BoardRosterRow {
                id: "0000da00-0000-0000-0000-0000000000a3".to_owned(),
                title: "solo".to_owned(),
                archived: false,
                channel: None,
                connector: None,
            },
        ],
        note: Some(fixture_note.clone()),
    };
    let text = render_text_roster(&view);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(
        lines.first(),
        Some(&"0000da00-0000-0000-0000-0000000000a1\tbound\tdeck\tnextcloud"),
        "the bound row: id, title, kebab channel, connector name"
    );
    assert_eq!(
        lines.iter().find(|l| l.contains("shelved")),
        Some(&"0000da00-0000-0000-0000-0000000000a2\tshelved\t-\t-\t[archived]"),
        "the archived row: the canonical token appended, unbound columns dash"
    );
    assert_eq!(
        lines.iter().find(|l| l.contains("solo")),
        Some(&"0000da00-0000-0000-0000-0000000000a3\tsolo\t-\t-"),
        "the unbound row: dashes in both attribution columns, no token"
    );
    assert_eq!(
        lines.last(),
        Some(&fixture_note.as_str()),
        "the view's note is the trailing footer line"
    );
}
