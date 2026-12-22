// SPDX-License-Identifier: AGPL-3.0-only
//! V-series extension: the attach ceremonies over wiremock (plan §6
//! step 7) — `boards select --bind-local-board` (migration onto an
//! existing remote board, union semantics visible locally) and `boards
//! publish` (fresh remote board; color fallback; typed refusals).

use std::sync::Arc;
use std::time::Duration;

use serde_json::json;

use taskboard_app::commands::boards;
use taskboard_app::commands::tasks;
use taskboard_app::config::AppConfig;
use taskboard_app::secrets::CredentialStore;
use taskboard_domain::persistence::StateRepository as _;

use crate::common;

use common::{FakeCredentialStore, STACK, tempdir};

const SECRET: &str = "pw";

fn config_for(server: &str, dir: &std::path::Path, db: &str) -> AppConfig {
    let mut config = common::valid_config(server);
    config.sync.backoff_initial_secs = 1;
    config.sync.backoff_max_secs = 2;
    config.storage.db_path = Some(dir.join(db));
    config
}

fn store_for(server: &str) -> Arc<dyn CredentialStore> {
    Arc::new(FakeCredentialStore::with(server, "alice", SECRET))
}

const BOARDS_PATH: &str = "/index.php/apps/deck/api/v1.0/boards";
const BOARD_PATH: &str = "/index.php/apps/deck/api/v1.0/boards/3";
const STACKS_PATH: &str = "/index.php/apps/deck/api/v1.0/boards/3/stacks";
const STACKS_ARCHIVED_PATH: &str = "/index.php/apps/deck/api/v1.0/boards/3/stacks/archived";

async fn mount_pull_with_remote_stack(
    server: &wiremock::MockServer,
    stack_title: &str,
    created_stack: serde_json::Value,
) {
    let stacks = json!([{
        "id": STACK, "title": stack_title, "boardId": 3, "order": 0,
        "lastModified": common::T, "deletedAt": 0, "archived": false,
        "cards": [common::card_json(1, "remote card")]
    }, created_stack])
    .to_string();
    for (p, body) in [
        (BOARDS_PATH.to_owned(), common::boards_json()),
        (BOARD_PATH.to_owned(), common::board_json()),
        (STACKS_PATH.to_owned(), stacks),
        (STACKS_ARCHIVED_PATH.to_owned(), "[]".to_owned()),
    ] {
        wiremock::Mock::given(wiremock::matchers::method("GET"))
            .and(wiremock::matchers::path(p))
            .respond_with(
                wiremock::ResponseTemplate::new(200)
                    .insert_header("ETag", "\"gen-1\"")
                    .set_body_string(body),
            )
            .mount(server)
            .await;
    }
}

/// Mounts the create-POST echo for one stacks endpoint. The Deck
/// client parses the create response as a single `model::Stack`
/// (sync crate `create_stack` -> `CallResult<Stack>`), so the echo
/// body is ONE object: an array body decodes as `DeckError::Json`,
/// the write classifies `Applied { echo: None }` (mapping.rs), and
/// the local row never binds. Mount-order note: wiremock answers a
/// matching request with the FIRST-registered equal-priority mock,
/// so these unpinned POST mounts must not share a path with any
/// earlier-registered POST mock of the same test.
async fn mount_stack_create_echo(
    server: &wiremock::MockServer,
    stacks_path: &str,
    echo: serde_json::Value,
) {
    wiremock::Mock::given(wiremock::matchers::method("POST"))
        .and(wiremock::matchers::path(stacks_path))
        .respond_with(wiremock::ResponseTemplate::new(200).set_body_string(echo.to_string()))
        .mount(server)
        .await;
}

/// Applies the given rows through the storage actor over the tempdir db
/// — the staging path every attach fixture seeds through: open, spawn
/// the actor, apply the batch, shut the actor down.
async fn apply_seed_rows(
    db_path: &std::path::Path,
    actions: Vec<taskboard_domain::PersistenceAction>,
) {
    let repo = Arc::new(
        taskboard_storage_sqlite::open(db_path, taskboard_domain::ConnectorId::from("nextcloud"))
            .await
            .expect("seed db"),
    );
    let (handle, join) = taskboard_storage_sqlite::spawn_storage_actor(repo);
    handle.apply(actions).await.expect("seed applies");
    drop(handle);
    join.await.expect("seed actor exits");
}

/// The unbound board + stack rows both attach fixtures seed with:
/// board = `local_id`, stack = `local_id + 1` (uuid-pinned), the title
/// carries the `run` tag, write clocks at `now` (the board's epoch —
/// nothing ever wrote it). The caller owns the ids and appends its own
/// actions (the stand-alone shape's enqueue, the restore shape's
/// label/task rows).
fn seed_board_stack_rows(
    local_id: u128,
    run: &str,
    color: &str,
    now: chrono::DateTime<chrono::Utc>,
) -> (
    taskboard_domain::BoardId,
    taskboard_domain::StackId,
    Vec<taskboard_domain::PersistenceAction>,
) {
    let board_id = taskboard_domain::BoardId::from_uuid(uuid::Uuid::from_u128(local_id));
    let stack_id = taskboard_domain::StackId::from_uuid(uuid::Uuid::from_u128(local_id + 1));
    (
        board_id,
        stack_id,
        vec![
            taskboard_domain::PersistenceAction::UpsertBoard(taskboard_domain::Board {
                id: board_id,
                remote: None,
                title: run.to_owned(),
                color: taskboard_domain::Color::new(color),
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
            }),
            taskboard_domain::PersistenceAction::UpsertStack(taskboard_domain::Stack {
                id: stack_id,
                remote: None,
                board: board_id,
                title: format!("{run}-local-col"),
                order: 0,
                archived: false,
                deleted: false,
                clocks: taskboard_domain::StackClocks {
                    title: now,
                    order: now,
                    deleted: now,
                },
                authors: taskboard_domain::entities::StackAuthors::default(),
                remote_seen: None,
            }),
        ],
    )
}

/// Seeds an *unbound* local board plus one live unbound stack with its
/// `CreateStack` op already queued (the stand-alone shape: content the
/// server never knew).
///
/// # Panics
///
/// Never in practice: the fixtures use valid tempdir paths, uuids, and
/// timestamps; `expect` failures are test bugs.
#[allow(clippy::missing_panics_doc)]
pub async fn seed_local_board(db_path: &std::path::Path, local_id: u128, run: &str, color: &str) {
    let now = chrono::DateTime::from_timestamp(common::T, 0).expect("fixture timestamp");
    let (_board_id, stack_id, mut actions) = seed_board_stack_rows(local_id, run, color, now);
    let op_id = taskboard_domain::OpId(uuid::Uuid::from_u128(local_id + 2));
    actions.push(taskboard_domain::PersistenceAction::EnqueueOp(
        taskboard_domain::PendingOp {
            op_id,
            op: taskboard_domain::LocalOp::CreateStack(stack_id),
            queued_at: now,
        },
    ));
    apply_seed_rows(db_path, actions).await;
}

/// V15: plain `boards select` refuses while a live local-only board
/// exists (`local-board-exists`); with `--bind-local-board` the
/// ceremony binds, the first cycle merges the remote stack alongside
/// the pushed local one, and the binding survives a fresh invocation.
#[tokio::test]
async fn v15_select_bind_local_board_migrates_and_refuses_without_the_flag() {
    let dir = tempdir();
    let server = wiremock::MockServer::start().await;
    let created_stack = json!({
        "id": 9, "title": "v15-local-col", "boardId": 3, "order": 0,
        "lastModified": common::T, "deletedAt": 0, "archived": false,
        "cards": []
    });
    mount_pull_with_remote_stack(&server, "remote col", created_stack.clone()).await;
    // The queued local create drains onto the remote board.
    mount_stack_create_echo(&server, STACKS_PATH, created_stack).await;
    let db = dir.path().join("v15.db");
    seed_local_board(&db, 0x00DA_000E, "v15", "00c2e0").await;
    let config = config_for(&server.uri(), dir.path(), "v15.db");

    // Refusal without the flag (after pre-validation).
    let err = boards::select(
        config.clone(),
        store_for(&server.uri()),
        common::BOARD,
        None,
        Duration::from_secs(10),
        false,
        None,
    )
    .await
    .expect_err("plain select refuses");
    assert_eq!(err.error_kind(), "local-board-exists");

    // The migration path binds and merges (union by identity).
    let receipt = boards::select(
        config.clone(),
        store_for(&server.uri()),
        common::BOARD,
        None,
        Duration::from_secs(60),
        true,
        None,
    )
    .await
    .expect("bind ceremony succeeds");
    assert_eq!(receipt.board.id, common::BOARD);

    // Union visible in a fresh invocation's local state: the remote
    // stack was adopted alongside the (now-bound) local one.
    let list = tasks::list(config, store_for(&server.uri()), None)
        .await
        .expect("list");
    let titles: Vec<&str> = list.stacks.iter().map(|s| s.title.as_str()).collect();
    assert!(
        titles.contains(&"remote col") && titles.contains(&"v15-local-col"),
        "both identities survive the attach: {titles:?}"
    );
    assert_eq!(list.stacks.len(), 2, "identity, not titles, is the key");
}

/// V16: `boards publish` creates a fresh remote board from the local
/// one (defensive color fallback verified in the request body), binds,
/// and reports the cycle outcome; a board-less db surfaces `no-board`
/// and a bound board `board-already-bound`.
#[tokio::test]
async fn v16_publish_creates_binds_and_reports() {
    let dir = tempdir();
    let server = wiremock::MockServer::start().await;
    let created_stack = json!({
        "id": 9, "title": "v16-local-col", "boardId": 3, "order": 0,
        "lastModified": common::T, "deletedAt": 0, "archived": false,
        "cards": []
    });
    mount_pull_with_remote_stack(&server, "remote col", created_stack.clone()).await;
    wiremock::Mock::given(wiremock::matchers::method("POST"))
        .and(wiremock::matchers::path(BOARDS_PATH))
        .and(wiremock::matchers::body_partial_json(json!({
            "title": "v16",
            // The seeded local color is not valid hex → the fallback
            // constant must be what reaches the server.
            "color": "0082c9"
        })))
        .respond_with(wiremock::ResponseTemplate::new(200).set_body_string(common::board_json()))
        .mount(&server)
        .await;
    // The queued local create drains onto the fresh board.
    mount_stack_create_echo(&server, STACKS_PATH, created_stack).await;
    let db = dir.path().join("v16.db");
    seed_local_board(&db, 0x00DA_000E, "v16", "not-hex").await;
    let config = config_for(&server.uri(), dir.path(), "v16.db");

    let receipt = boards::publish(
        config.clone(),
        store_for(&server.uri()),
        None,
        Duration::from_secs(60),
        None,
    )
    .await
    .expect("publish succeeds");
    assert_eq!(receipt.board.id, common::BOARD);

    // A fresh invocation sees the bound board with both identities:
    // the adopted remote stack and the pushed local one.
    let list = tasks::list(config, store_for(&server.uri()), None)
        .await
        .expect("list");
    let titles: Vec<&str> = list.stacks.iter().map(|s| s.title.as_str()).collect();
    assert_eq!(list.stacks.len(), 2);
    assert!(titles.contains(&"remote col") && titles.contains(&"v16-local-col"));

    // The create echo binds: the seeded stack row carries its adopted
    // remote id, read from the persisted state — the fresh-invocation
    // views expose only the local uuid.
    let repo =
        taskboard_storage_sqlite::open(&db, taskboard_domain::ConnectorId::from("nextcloud"))
            .await
            .expect("reopen");
    let persisted = repo.load().await.expect("reload");
    let seeded_stack = taskboard_domain::StackId::from_uuid(uuid::Uuid::from_u128(0x00DA_000E + 1));
    let pushed = persisted
        .stacks
        .get(&seeded_stack)
        .expect("the pushed stack row");
    assert_eq!(
        pushed.remote.map(|r| r.stack.as_deck()),
        Some(Some(9)),
        "the create echo's remote id binds the local row",
    );
}

/// V17: `boards publish` typed refusals — no live board is the
/// `ambiguous-board` refusal (empty candidates); a bound board is
/// `board-already-bound` with the local board in the detail. Neither
/// boots a cycle (no mounts needed beyond client construction).
#[tokio::test]
async fn v17_publish_refusals_are_typed() {
    let dir = tempdir();
    let server = wiremock::MockServer::start().await;

    // No board at all.
    let config = config_for(&server.uri(), dir.path(), "v17a.db");
    let err = boards::publish(
        config,
        store_for(&server.uri()),
        None,
        Duration::from_secs(5),
        None,
    )
    .await
    .expect_err("no board");
    assert_eq!(err.error_kind(), "ambiguous-board");
    assert_eq!(err.error_detail().as_deref(), Some(""));

    // Already bound.
    let db = dir.path().join("v17b.db");
    common::seed_board_binding(&db, 0x00DA_000E, common::BOARD, "v17b").await;
    let config = config_for(&server.uri(), dir.path(), "v17b.db");
    let err = boards::publish(
        config,
        store_for(&server.uri()),
        None,
        Duration::from_secs(5),
        None,
    )
    .await
    .expect_err("bound board");
    assert_eq!(err.error_kind(), "board-already-bound");
    let local = uuid::Uuid::from_u128(0x00DA_000E).to_string();
    assert_eq!(
        err.error_detail().as_deref(),
        Some(format!("{local} (bound remote 3)").as_str())
    );
}

// ---- V18–V21: the publish ceremony's W2 orphan sweep (#150) ---------

/// The created-board payload for the sweep fixtures: `id`/`lastModified`
/// controlled, the color the sweep matches on.
fn created_board_json(id: u64, last_modified: i64) -> String {
    json!({
        "id": id, "title": "v18", "color": "00ff00",
        "lastModified": last_modified, "deletedAt": 0,
        "archived": false, "labels": []
    })
    .to_string()
}

fn orphan_board_json(id: u64, last_modified: i64) -> String {
    json!([{
        "id": 3, "title": "unrelated", "color": "ffffff",
        "lastModified": common::T, "deletedAt": 0, "archived": false,
        "labels": []
    }, {
        "id": id, "title": "  V18 ", "color": "00ff00",
        "lastModified": last_modified, "deletedAt": 0,
        "archived": false, "labels": []
    }])
    .to_string()
}

/// The pull endpoints for the board the ceremony ends bound to.
async fn mount_pull_for(
    server: &wiremock::MockServer,
    board: u64,
    last_modified: i64,
    created_stack: serde_json::Value,
) {
    let base = format!("/index.php/apps/deck/api/v1.0/boards/{board}");
    let detail = json!({
        "id": board, "title": "v18", "color": "00ff00",
        "lastModified": last_modified, "deletedAt": 0,
        "archived": false, "labels": []
    })
    .to_string();
    for (p, body) in [
        (base.clone(), detail),
        (format!("{base}/stacks"), json!([created_stack]).to_string()),
        (format!("{base}/stacks/archived"), "[]".to_owned()),
    ] {
        wiremock::Mock::given(wiremock::matchers::method("GET"))
            .and(wiremock::matchers::path(p))
            .respond_with(
                wiremock::ResponseTemplate::new(200)
                    .insert_header("ETag", "\"gen-1\"")
                    .set_body_string(body),
            )
            .mount(server)
            .await;
    }
}

async fn delete_expectation(server: &wiremock::MockServer, board: u64) {
    wiremock::Mock::given(wiremock::matchers::method("DELETE"))
        .and(wiremock::matchers::path(format!(
            "/index.php/apps/deck/api/v1.0/boards/{board}"
        )))
        .respond_with(
            wiremock::ResponseTemplate::new(200)
                .set_body_string(created_board_json(board, common::T)),
        )
        .expect(1)
        .mount(server)
        .await;
}

/// V18: an orphan from a crashed earlier publish attempt — same title
/// (normalized), same color, stamped inside the window but OLDER — is
/// adopted: the ceremony rebinds to it and deletes the just-created
/// board (keep-older, DEC-12).
#[tokio::test]
async fn v18_publish_adopts_an_older_orphan_and_deletes_the_newer() {
    let dir = tempdir();
    let server = wiremock::MockServer::start().await;
    // The just-created board (newer) and the crashed attempt's orphan
    // (older, inside the 10-minute window).
    let created_lm = common::T + 1_200;
    let orphan_lm = common::T + 900;
    wiremock::Mock::given(wiremock::matchers::method("POST"))
        .and(wiremock::matchers::path(BOARDS_PATH))
        .respond_with(
            wiremock::ResponseTemplate::new(200)
                .set_body_string(created_board_json(30, created_lm)),
        )
        .mount(&server)
        .await;
    // One listing serves both the sweep and the cycle's boards read.
    wiremock::Mock::given(wiremock::matchers::method("GET"))
        .and(wiremock::matchers::path(BOARDS_PATH))
        .respond_with(
            wiremock::ResponseTemplate::new(200).set_body_string(orphan_board_json(31, orphan_lm)),
        )
        .mount(&server)
        .await;
    let created_stack = json!({
        "id": 9, "title": "v18-local-col", "boardId": 31, "order": 0,
        "lastModified": common::T, "deletedAt": 0, "archived": false,
        "cards": []
    });
    mount_pull_for(&server, 31, orphan_lm, created_stack.clone()).await;
    delete_expectation(&server, 30).await;
    // The queued CreateStack drains onto the adopted board (31).
    mount_stack_create_echo(
        &server,
        "/index.php/apps/deck/api/v1.0/boards/31/stacks",
        created_stack,
    )
    .await;

    let db = dir.path().join("v18.db");
    seed_local_board(&db, 0x00DA_0012, "v18", "00ff00").await;
    let config = config_for(&server.uri(), dir.path(), "v18.db");
    let receipt = boards::publish(
        config,
        store_for(&server.uri()),
        None,
        Duration::from_secs(60),
        None,
    )
    .await
    .expect("publish succeeds");
    assert_eq!(receipt.board.id, 31, "the older orphan wins identity");
    server.verify().await;
}

/// V19: an exact-stamp tie keeps the just-created board bound (the
/// DEC-5 tie rule, board vocabulary) and the orphan is deleted. (An
/// in-window orphan can never be strictly NEWER — the window's upper
/// bound is the created board's stamp — so the tie is the only
/// keep-the-binding case.)
#[tokio::test]
async fn v19_publish_keeps_the_binding_when_the_created_board_is_older() {
    let dir = tempdir();
    let server = wiremock::MockServer::start().await;
    let created_lm = common::T + 900;
    wiremock::Mock::given(wiremock::matchers::method("POST"))
        .and(wiremock::matchers::path(BOARDS_PATH))
        .respond_with(
            wiremock::ResponseTemplate::new(200)
                .set_body_string(created_board_json(30, created_lm)),
        )
        .mount(&server)
        .await;
    wiremock::Mock::given(wiremock::matchers::method("GET"))
        .and(wiremock::matchers::path(BOARDS_PATH))
        .respond_with(
            wiremock::ResponseTemplate::new(200).set_body_string(orphan_board_json(31, created_lm)),
        )
        .mount(&server)
        .await;
    let created_stack = json!({
        "id": 9, "title": "v18-local-col", "boardId": 30, "order": 0,
        "lastModified": common::T, "deletedAt": 0, "archived": false,
        "cards": []
    });
    mount_pull_for(&server, 30, created_lm, created_stack.clone()).await;
    delete_expectation(&server, 31).await;
    mount_stack_create_echo(
        &server,
        "/index.php/apps/deck/api/v1.0/boards/30/stacks",
        created_stack,
    )
    .await;

    let db = dir.path().join("v19.db");
    seed_local_board(&db, 0x00DA_0013, "v18", "00ff00").await;
    let config = config_for(&server.uri(), dir.path(), "v19.db");
    let receipt = boards::publish(
        config,
        store_for(&server.uri()),
        None,
        Duration::from_secs(60),
        None,
    )
    .await
    .expect("publish succeeds");
    assert_eq!(receipt.board.id, 30, "the binding keeps the created board");
    server.verify().await;
}

/// V20: a same-title same-color board OUTSIDE the window is a near-miss
/// negative — neither board is deleted, the publish is unaffected.
#[tokio::test]
async fn v20_an_outside_window_orphan_is_left_alone() {
    let dir = tempdir();
    let server = wiremock::MockServer::start().await;
    let created_lm = common::T + 1_200;
    wiremock::Mock::given(wiremock::matchers::method("POST"))
        .and(wiremock::matchers::path(BOARDS_PATH))
        .respond_with(
            wiremock::ResponseTemplate::new(200)
                .set_body_string(created_board_json(30, created_lm)),
        )
        .mount(&server)
        .await;
    // Same title/color, but stamped long before the window.
    wiremock::Mock::given(wiremock::matchers::method("GET"))
        .and(wiremock::matchers::path(BOARDS_PATH))
        .respond_with(
            wiremock::ResponseTemplate::new(200)
                .set_body_string(orphan_board_json(31, common::T - 100_000)),
        )
        .mount(&server)
        .await;
    let created_stack = json!({
        "id": 9, "title": "v18-local-col", "boardId": 30, "order": 0,
        "lastModified": common::T, "deletedAt": 0, "archived": false,
        "cards": []
    });
    mount_pull_for(&server, 30, created_lm, created_stack.clone()).await;
    wiremock::Mock::given(wiremock::matchers::method("DELETE"))
        .and(wiremock::matchers::path(BOARDS_PATH.to_owned() + "/31"))
        .respond_with(wiremock::ResponseTemplate::new(200))
        .expect(0)
        .mount(&server)
        .await;
    mount_stack_create_echo(
        &server,
        "/index.php/apps/deck/api/v1.0/boards/30/stacks",
        created_stack,
    )
    .await;

    let db = dir.path().join("v20.db");
    seed_local_board(&db, 0x00DA_0014, "v18", "00ff00").await;
    let config = config_for(&server.uri(), dir.path(), "v20.db");
    let receipt = boards::publish(
        config,
        store_for(&server.uri()),
        None,
        Duration::from_secs(60),
        None,
    )
    .await
    .expect("publish succeeds");
    assert_eq!(receipt.board.id, 30);
    server.verify().await;
}

/// V21: a sweep failure (the listing read fails once) degrades to
/// today's behavior — the publish still succeeds.
#[tokio::test]
async fn v21_a_sweep_failure_never_fails_the_publish() {
    let dir = tempdir();
    let server = wiremock::MockServer::start().await;
    wiremock::Mock::given(wiremock::matchers::method("POST"))
        .and(wiremock::matchers::path(BOARDS_PATH))
        .respond_with(
            wiremock::ResponseTemplate::new(200).set_body_string(created_board_json(30, common::T)),
        )
        .mount(&server)
        .await;
    // The sweep's listing read fails once; the later reads (the cycle's
    // boards pull) answer fresh — wiremock answers a matching request
    // with the FIRST-registered equal-priority mock, so the 500-once
    // mock is registered before the healthy listing and burns itself on
    // the sweep's first read.
    wiremock::Mock::given(wiremock::matchers::method("GET"))
        .and(wiremock::matchers::path(BOARDS_PATH))
        .respond_with(wiremock::ResponseTemplate::new(500))
        .up_to_n_times(1)
        .expect(1)
        .mount(&server)
        .await;
    wiremock::Mock::given(wiremock::matchers::method("GET"))
        .and(wiremock::matchers::path(BOARDS_PATH))
        .respond_with(
            wiremock::ResponseTemplate::new(200).set_body_string(orphan_board_json(31, common::T)),
        )
        .mount(&server)
        .await;
    let created_stack = json!({
        "id": 9, "title": "v18-local-col", "boardId": 30, "order": 0,
        "lastModified": common::T, "deletedAt": 0, "archived": false,
        "cards": []
    });
    mount_pull_for(&server, 30, common::T, created_stack.clone()).await;
    mount_stack_create_echo(
        &server,
        "/index.php/apps/deck/api/v1.0/boards/30/stacks",
        created_stack,
    )
    .await;

    let db = dir.path().join("v21.db");
    seed_local_board(&db, 0x00DA_0015, "v18", "00ff00").await;
    let config = config_for(&server.uri(), dir.path(), "v21.db");
    let receipt = boards::publish(
        config,
        store_for(&server.uri()),
        None,
        Duration::from_secs(60),
        None,
    )
    .await
    .expect("the publish survives the sweep failure");
    assert_eq!(receipt.board.id, 30);
    server.verify().await;
}

/// The uniform all-fields-at-one-instant write stamp for a fixture task
/// row (one helper, so the fixture literal stays a shallow copy).
fn stamped(stamp_at: chrono::DateTime<chrono::Utc>) -> taskboard_domain::TaskClocks {
    taskboard_domain::TaskClocks {
        title: stamp_at,
        description: stamp_at,
        duedate: stamp_at,
        scheduled: stamp_at,
        done: stamp_at,
        position: stamp_at,
        effort: stamp_at,
        importance: stamp_at,
        urgency: stamp_at,
        recur: stamp_at,
        kind: stamp_at,
        archived: stamp_at,
        deleted: stamp_at,
    }
}

/// The v22 seeder's task row: open, unbound, order 1.
fn seed_populated_task(
    task_id: taskboard_domain::TaskId,
    stack_id: taskboard_domain::StackId,
    at: chrono::DateTime<chrono::Utc>,
) -> taskboard_domain::Task {
    use std::collections::BTreeMap;
    taskboard_domain::Task {
        id: task_id,
        remote: None,
        title: "v22-task".into(),
        description: String::new(),
        duedate: None,
        scheduled: None,
        done: None,
        stack: stack_id,
        order: 1,
        label_memberships: BTreeMap::new(),
        effort: None,
        importance: None,
        urgency: None,
        recur: None,
        kind: taskboard_domain::entities::TaskKind::Standard,
        archived: false,
        deleted: false,
        clocks: stamped(at),
        authors: taskboard_domain::entities::TaskAuthors::default(),
        remote_seen: None,
        remote_baseline: None,
    }
}

/// Seeds an *unbound* local board with its live unbound stack, label,
/// and task rows and **no** queued ops — the restore posture (#1770):
/// content the server never knew and the outbox never holds. Same
/// storage-actor apply path as [`seed_local_board`]: rows written via
/// `PersistenceAction` on a spawned storage actor against the tempdir
/// db, never a hand-rolled SQL insert.
///
/// # Panics
///
/// Never in practice: the fixtures use valid tempdir paths, uuids, and
/// timestamps; `expect` failures are test bugs.
#[allow(clippy::missing_panics_doc)]
pub async fn seed_populated_local_board(
    db_path: &std::path::Path,
    local_id: u128,
    run: &str,
    color: &str,
) {
    use taskboard_domain::entities::LabelClocks;
    let now = chrono::DateTime::from_timestamp(common::T, 0).expect("fixture timestamp");
    let (board_id, stack_id, mut actions) = seed_board_stack_rows(local_id, run, color, now);
    let label_id = taskboard_domain::LabelId::from_uuid(uuid::Uuid::from_u128(local_id + 2));
    let task_id = taskboard_domain::TaskId::from_uuid(uuid::Uuid::from_u128(local_id + 3));
    actions.push(taskboard_domain::PersistenceAction::UpsertLabel(
        taskboard_domain::Label {
            id: label_id,
            remote: None,
            board: board_id,
            title: format!("{run}-label"),
            color: taskboard_domain::Color::new("ff0000"),
            deleted: false,
            clocks: LabelClocks {
                title: now,
                color: now,
                deleted: now,
            },
            authors: taskboard_domain::entities::LabelAuthors::default(),
            remote_seen: None,
        },
    ));
    actions.push(taskboard_domain::PersistenceAction::UpsertTask(
        seed_populated_task(task_id, stack_id, now),
    ));
    apply_seed_rows(db_path, actions).await;
}

/// The v22 fixture's pull view: the boards listing (the sweep's read and
/// every cycle's boards read — the bound board 30 itself, title/color/
/// stamp matching the creation so the exact-stamp tie keeps the
/// binding, v19's rule, plus an outside-window stranger never adopted),
/// and the bound board's detail/stacks/archived already carrying the
/// rows the fan-out is about to create — this ceremony's cycle drains
/// BEFORE its first pull, and a synced row absent from a pull
/// tombstones locally (the s41/s44 absence law), so the detail must
/// list the created label and the stacks body the created stack with
/// its card. Registered BEFORE [`mount_v22_writes`].
async fn mount_v22_pull_view(server: &wiremock::MockServer) {
    // The listing serves the sweep AND every cycle's boards read: the
    // bound board 30 itself (title/color/stamp matching the creation —
    // the exact-stamp tie keeps the binding, v19's rule) plus an
    // outside-window stranger that is never adopted.
    wiremock::Mock::given(wiremock::matchers::method("GET"))
        .and(wiremock::matchers::path(BOARDS_PATH))
        .respond_with(
            wiremock::ResponseTemplate::new(200).set_body_string(
                json!([
                    {
                        "id": 30, "title": "v22", "color": "00ff00",
                        "lastModified": common::T, "deletedAt": 0,
                        "archived": false, "labels": []
                    },
                    {
                        "id": 31, "title": "unrelated", "color": "ffffff",
                        "lastModified": common::T - 100_000, "deletedAt": 0,
                        "archived": false, "labels": []
                    }
                ])
                .to_string(),
            ),
        )
        .mount(server)
        .await;
    wiremock::Mock::given(wiremock::matchers::method("GET"))
        .and(wiremock::matchers::path(
            "/index.php/apps/deck/api/v1.0/boards/30",
        ))
        .respond_with(
            wiremock::ResponseTemplate::new(200)
                .insert_header("ETag", "\"gen-1\"")
                .set_body_string(
                    json!({
                        "id": 30, "title": "v22", "color": "00ff00",
                        "lastModified": common::T, "deletedAt": 0,
                        "archived": false,
                        "labels": [{"id": 11, "title": "v22-label", "color": "ff0000"}]
                    })
                    .to_string(),
                ),
        )
        .mount(server)
        .await;
    wiremock::Mock::given(wiremock::matchers::method("GET"))
        .and(wiremock::matchers::path(
            "/index.php/apps/deck/api/v1.0/boards/30/stacks",
        ))
        .respond_with(
            wiremock::ResponseTemplate::new(200)
                .insert_header("ETag", "\"gen-2\"")
                .set_body_string(
                    json!([{
                        "id": 9, "title": "v22-local-col", "boardId": 30, "order": 0,
                        "lastModified": common::T, "deletedAt": 0, "archived": false,
                        "cards": [{
                            "id": 55, "title": "v22-task", "stackId": 9,
                            "type": "plain", "order": 0, "labels": [],
                            "archived": false, "duedate": null, "done": null
                        }]
                    }])
                    .to_string(),
                ),
        )
        .mount(server)
        .await;
    wiremock::Mock::given(wiremock::matchers::method("GET"))
        .and(wiremock::matchers::path(
            "/index.php/apps/deck/api/v1.0/boards/30/stacks/archived",
        ))
        .respond_with(
            wiremock::ResponseTemplate::new(200)
                .insert_header("ETag", "\"gen-2\"")
                .set_body_string("[]"),
        )
        .mount(server)
        .await;
}

async fn mount_v22_writes(server: &wiremock::MockServer) {
    // The sidecar flush's anchor ladder: the fixture's pull carries a
    // live stack, so a later cycle's flush creates the anchor card and
    // uploads the document. These mounts are unpinned and just keep the
    // cycles healthy.
    wiremock::Mock::given(wiremock::matchers::method("POST"))
        .and(wiremock::matchers::path(
            "/index.php/apps/deck/api/v1.0/boards/30/stacks/9/cards",
        ))
        .and(wiremock::matchers::body_string_contains(
            taskboard_domain::appdata::ANCHOR_CARD_TITLE,
        ))
        .respond_with(
            wiremock::ResponseTemplate::new(200).set_body_string(
                json!({
                    "id": 99, "title": taskboard_domain::appdata::ANCHOR_CARD_TITLE,
                    "stackId": 9, "type": "plain", "order": 99, "labels": [],
                    "archived": false, "duedate": null, "done": null
                })
                .to_string(),
            ),
        )
        .mount(server)
        .await;
    wiremock::Mock::given(wiremock::matchers::method("POST"))
        .and(wiremock::matchers::path(
            "/index.php/apps/deck/api/v1.0/boards/30/stacks/9/cards/99/attachments",
        ))
        .respond_with(
            wiremock::ResponseTemplate::new(200)
                .set_body_string(json!({"id": 77, "type": "deck_file"}).to_string()),
        )
        .mount(server)
        .await;
    wiremock::Mock::given(wiremock::matchers::method("POST"))
        .and(wiremock::matchers::path(BOARDS_PATH))
        .respond_with(
            wiremock::ResponseTemplate::new(200).set_body_string(created_board_json(30, common::T)),
        )
        .expect(1)
        .mount(server)
        .await;
    // The fan-out's creates, one mount per op kind, each exactly once:
    // the stack create echoes a single stack object (the client parses
    // it as `model::Stack` — the create's remote id is what the task
    // create resolves its stack through).
    wiremock::Mock::given(wiremock::matchers::method("POST"))
        .and(wiremock::matchers::path(
            "/index.php/apps/deck/api/v1.0/boards/30/stacks",
        ))
        .respond_with(
            wiremock::ResponseTemplate::new(200).set_body_string(
                json!({
                    "id": 9, "title": "v22-local-col", "boardId": 30, "order": 0,
                    "lastModified": common::T, "deletedAt": 0, "archived": false,
                    "cards": []
                })
                .to_string(),
            ),
        )
        .expect(1)
        .mount(server)
        .await;
    wiremock::Mock::given(wiremock::matchers::method("POST"))
        .and(wiremock::matchers::path(
            "/index.php/apps/deck/api/v1.0/boards/30/labels",
        ))
        .respond_with(wiremock::ResponseTemplate::new(200).set_body_string(
            json!({"id": 11, "title": "v22-label", "color": "ff0000"}).to_string(),
        ))
        .expect(1)
        .mount(server)
        .await;
    wiremock::Mock::given(wiremock::matchers::method("POST"))
        .and(wiremock::matchers::path(
            "/index.php/apps/deck/api/v1.0/boards/30/stacks/9/cards",
        ))
        .respond_with(
            wiremock::ResponseTemplate::new(200).set_body_string(
                json!({
                    "id": 55, "title": "v22-task", "stackId": 9, "type": "plain",
                    "order": 0, "labels": [], "archived": false,
                    "duedate": null, "done": null
                })
                .to_string(),
            ),
        )
        .expect(1)
        .mount(server)
        .await;
}

/// V22: `boards publish` uploads a populated local board (#1770) — the
/// restore posture (rows, no ops): the bind's fan-out enqueues the
/// creates and the first cycle drains them onto the fresh remote
/// board. Each fan-out mount pins exactly one structural hit
/// (`server.verify()`); the sidecar flush's ladder traffic is the sync
/// lane's own contract, tolerated unpinned.
#[tokio::test]
async fn v22_publish_uploads_a_populated_local_board() {
    let dir = tempdir();
    let server = wiremock::MockServer::start().await;
    mount_v22_pull_view(&server).await;
    mount_v22_writes(&server).await;

    let db = dir.path().join("v22.db");
    seed_populated_local_board(&db, 0x00DA_0016, "v22", "00ff00").await;
    let config = config_for(&server.uri(), dir.path(), "v22.db");

    let receipt = boards::publish(
        config.clone(),
        store_for(&server.uri()),
        None,
        Duration::from_secs(60),
        None,
    )
    .await
    .expect("publish succeeds");
    assert_eq!(receipt.board.id, 30);
    server.verify().await;

    // A fresh invocation sees the local stack pushed onto the fresh
    // board (its remote binding adopted from the create echo).
    let list = tasks::list(config, store_for(&server.uri()), None)
        .await
        .expect("list");
    let titles: Vec<&str> = list.stacks.iter().map(|s| s.title.as_str()).collect();
    assert_eq!(list.stacks.len(), 1);
    assert!(titles.contains(&"v22-local-col"), "{titles:?}");
}
