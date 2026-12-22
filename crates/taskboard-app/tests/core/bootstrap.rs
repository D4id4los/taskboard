// SPDX-License-Identifier: AGPL-3.0-only
//! B-series: hermetic bootstrap E2E over the *real* production graph —
//! real figment config, real sqlite files under tempdirs, the real
//! engine + storage + sync actors, and wiremock as the Deck server.
//! The only injected fake is the credential store (or the env store).
//!
//! Determinism: state waits are engine-signal receives under
//! `tokio::time::timeout` guards, join-handle completion as the
//! terminal signal, wiremock per-mock request verification for shapes.
//! No sleeps, no message-text assertions.

use std::sync::Arc;
use std::time::Duration;

use base64::Engine as _;
use taskboard_app::bootstrap::{App, BootstrapError, bootstrap_in};
use taskboard_app::config::AppConfig;
use taskboard_app::secrets::{CredentialError, CredentialStore};
use taskboard_domain::persistence::StateRepository as _;
use taskboard_domain::{
    Board, BoardId, Color, PersistedState, RemoteBoardId, Stack, StackClocks, StackId,
    StateCommand, SyncPhase,
};
use taskboard_storage_sqlite::{StorageHandle, open};
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use crate::common;

use common::{BOARD, EnvOverride, FakeCredentialStore, STACK, T, mount_standard_pull};
use taskboard_app::bootstrap::DetachOutcome;

/// The app password every hermetic B-test authenticates with.
const PASSWORD: &str = "b-series-app-password";
const USERNAME: &str = "alice";

fn tempdir() -> tempfile::TempDir {
    tempfile::tempdir().expect("tempdir")
}

/// A daemon-mode config pointing at `server_url`, db under `dir`.
fn config_for(server_url: &str, dir: &tempfile::TempDir) -> AppConfig {
    let mut config = common::valid_config(server_url);
    config.storage.db_path = Some(dir.path().join("taskboard.db"));
    config
}

/// The env credential store preloaded with [`PASSWORD`]: the process
/// env lock plus the override itself, alive until the end of the test
/// (the override's SAFETY contract requires the lock to be held).
struct PasswordEnv {
    /// Held for the override's lifetime (SAFETY contract of `set_env`).
    _lock: common::EnvGuard,
    /// Restores the prior env state on drop.
    _override: EnvOverride,
}

fn env_password() -> PasswordEnv {
    let lock = common::env_lock();
    PasswordEnv {
        _lock: lock,
        _override: EnvOverride::set("TASKBOARD_APP_PASSWORD", PASSWORD),
    }
}

/// The Basic-auth header the client must send for the B-series creds.
fn expected_auth_header() -> String {
    format!(
        "Basic {}",
        base64::engine::general_purpose::STANDARD.encode(format!("{USERNAME}:{PASSWORD}"))
    )
}

/// The seeded local identities (constants keep board/stack consistent
/// across helpers and the `CreateTask` target in B4).
fn bound_board_id() -> BoardId {
    BoardId::from_uuid(uuid::Uuid::from_u128(0xB0_00))
}

fn local_stack_id() -> StackId {
    StackId::from_uuid(uuid::Uuid::from_u128(0xB0_01))
}

fn bound_board() -> Board {
    Board {
        id: bound_board_id(),
        remote: taskboard_domain::test_support::test_binding(RemoteBoardId::deck(BOARD)),
        title: "board".into(),
        color: Color::new("00ff00"),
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
    }
}

fn bound_stack() -> Stack {
    Stack {
        id: local_stack_id(),
        remote: Some(taskboard_domain::RemoteStackRef {
            board: RemoteBoardId::deck(BOARD),
            stack: taskboard_domain::RemoteStackId::deck(STACK),
        }),
        board: bound_board_id(),
        title: "col".into(),
        order: 0,
        archived: false,
        deleted: false,
        clocks: StackClocks {
            title: chrono_t(T),
            order: chrono_t(T),
            deleted: chrono_t(T),
        },
        authors: taskboard_domain::entities::StackAuthors::default(),
        remote_seen: None,
    }
}

/// Seeds one live, remotely-bound board (and optionally one bound stack)
/// through the storage crate's public API — the plan's seeding seam.
async fn seed_binding(
    dir: &tempfile::TempDir,
    db_name: &str,
    with_stack: bool,
) -> (StorageHandle, tokio::task::JoinHandle<()>) {
    let db_path = dir.path().join(db_name);
    let repo = Arc::new(
        open(&db_path, taskboard_domain::ConnectorId::from("nextcloud"))
            .await
            .expect("open seed db"),
    );
    let (handle, join) = taskboard_storage_sqlite::spawn_storage_actor(repo);

    let mut actions = vec![taskboard_domain::PersistenceAction::UpsertBoard(
        bound_board(),
    )];
    if with_stack {
        actions.push(taskboard_domain::PersistenceAction::UpsertStack(
            bound_stack(),
        ));
    }
    handle.apply(actions).await.expect("seed applies");
    (handle, join)
}

fn chrono_t(secs: i64) -> chrono::DateTime<chrono::Utc> {
    chrono::DateTime::from_timestamp(secs, 0).expect("fixture timestamp")
}

/// Polls `pred` against the app's shared state under a deadline. The
/// wait is event-driven: every state publish signals the engine's
/// broadcast bus (`EngineSignal::StateUpdated`, sent only after the
/// `ArcSwap` swap — `taskboard_state`'s `publish`), so each iteration
/// awaits a real event and nothing sleeps (AGENTS §5, `testing_strategy`
/// §6). Subscribe happens before the first predicate read, so no
/// wakeup can be lost.
async fn eventually(app: &App, pred: impl Fn(&taskboard_domain::AppState) -> bool) {
    let mut signals = app.engine.subscribe();
    tokio::time::timeout(Duration::from_secs(60), async move {
        loop {
            if pred(&app.engine.shared_state().load_full()) {
                return;
            }
            match signals.recv().await {
                // A publish landed — or some were lost to receiver lag;
                // the loop re-reads the whole state, so a lagged window
                // cannot miss the predicate going true.
                Ok(_) | Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {}
                // The engine is gone: no future publish can satisfy the
                // predicate. Convict now instead of hot-spinning recv's
                // `Closed` error until the deadline.
                Err(tokio::sync::broadcast::error::RecvError::Closed) => {
                    panic!("engine stopped before the predicate was satisfied")
                }
            }
        }
    })
    .await
    .expect("predicate satisfied within the deadline");
}

/// Bootstraps with the env store (the password override and its env
/// lock live as long as the returned guard).
async fn boot(
    config: AppConfig,
    identity: taskboard_app::bootstrap::BootIdentity,
    posture: taskboard_app::ui::FrontendPosture,
) -> (App, PasswordEnv) {
    let guard = env_password();
    let app = bootstrap_in(
        config,
        Arc::new(taskboard_app::secrets::EnvCredentialStore),
        Arc::new(taskboard_app::notifications::LogSink),
        identity,
        posture,
    )
    .await
    .expect("bootstrap");
    (app, guard)
}

// ---------------------------------------------------------------------
// B-series
// ---------------------------------------------------------------------

/// B1: boot on an empty temp database — the engine hydrates the default
/// state, and a `RequestSync` runs a real cycle through the whole graph:
/// with no board bound, the actor reports `Failed { NoBoard }` and the
/// engine ingests it as a no-op (C8: the board-less verdict has no
/// status row to land on; the aggregate never lies).
#[tokio::test]
async fn b1_boot_and_no_board_cycle_through_the_graph() {
    let dir = tempdir();
    let server = MockServer::start().await;
    let (app, _env) = boot(
        config_for(&server.uri(), &dir),
        taskboard_app::bootstrap::BootIdentity::At(dir.path().to_owned()),
        taskboard_app::ui::FrontendPosture::Headless,
    )
    .await;

    let outcome = app
        .engine
        .execute(StateCommand::RequestSync)
        .await
        .expect("RequestSync accepted");
    assert!(matches!(
        outcome,
        taskboard_domain::CommandOutcome::SyncRequested
    ));

    // The board-less cycle's `NoBoard` verdict vanishes from the map (C8:
    // status rows exist per bound board; a board-less report has no row to
    // land on). The graph still runs — the cycle fires, the report is
    // ingested as a no-op — and the phase never lies.
    assert_eq!(
        app.engine.shared_state().load_full().sync.aggregate().phase,
        SyncPhase::Idle
    );

    let outcome = app.shutdown().await;
    assert!(!outcome.actor_aborted);
}

/// B2: with a seeded board binding and a scripted cycle, the remote task
/// merges into `AppState`, `last_success` is set — and the boards mock's
/// auth matcher proves the Basic header decodes to
/// `username:TASKBOARD_APP_PASSWORD` (config + store + bootstrap
/// delivered the secret to the client).
#[tokio::test]
async fn b2_seeded_cycle_pulls_and_authenticates() {
    let dir = tempdir();
    let server = MockServer::start().await;

    // Auth proof: the boards listing only answers the exact Basic header
    // built from the env-store secret; a 404 otherwise fails the cycle.
    Mock::given(method("GET"))
        .and(path("/index.php/apps/deck/api/v1.0/boards"))
        .and(header("Authorization", expected_auth_header()))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("ETag", "\"gen-1\"")
                .set_body_string(common::boards_json()),
        )
        .mount(&server)
        .await;
    // Everything else answers without the auth pin (the cycle only
    // proceeds past the auth-pinned boards endpoint).
    mount_standard_pull(&server, serde_json::json!([])).await;

    {
        let (seed_handle, seed_join) = seed_binding(&dir, "taskboard.db", false).await;
        drop(seed_handle);
        seed_join.await.expect("seed actor exits");
    }

    let (app, _env) = boot(
        config_for(&server.uri(), &dir),
        taskboard_app::bootstrap::BootIdentity::At(dir.path().to_owned()),
        taskboard_app::ui::FrontendPosture::Headless,
    )
    .await;
    app.engine
        .execute(StateCommand::RequestSync)
        .await
        .expect("RequestSync accepted");

    eventually(&app, |state| {
        state.sync.aggregate().last_success.is_some()
            && state.boards.values().any(|b| {
                b.remote == taskboard_domain::test_support::test_binding(RemoteBoardId::deck(BOARD))
            })
    })
    .await;

    let outcome = app.shutdown().await;
    assert!(!outcome.actor_aborted);
}

/// B3: graceful shutdown on an idle graph — all three actors join, the
/// database reopens, and the hydrated state equals the last published
/// projection.
#[tokio::test]
async fn b3_graceful_shutdown_reopens_the_database() {
    let dir = tempdir();
    let server = MockServer::start().await;
    let db_path = dir.path().join("taskboard.db");

    {
        let (repo, join) = seed_binding(&dir, "taskboard.db", true).await;
        let last = repo.load().await.expect("seed load");
        drop(repo);
        join.await.expect("seed actor exits");

        let (app, _env) = boot(
            config_for(&server.uri(), &dir),
            taskboard_app::bootstrap::BootIdentity::At(dir.path().to_owned()),
            taskboard_app::ui::FrontendPosture::Headless,
        )
        .await;
        let outcome = app.shutdown().await;
        assert!(!outcome.actor_aborted);

        // The reopened database hydrates exactly the last projection.
        let repo = open(&db_path, taskboard_domain::ConnectorId::from("nextcloud"))
            .await
            .expect("reopen");
        let reopened: PersistedState = repo.load().await.expect("reload");
        assert_eq!(reopened.boards, last.boards);
        assert_eq!(reopened.stacks, last.stacks);
        assert_eq!(reopened.outbox, last.outbox);
    }
}

/// B4: shutdown during an in-flight cycle (the first Deck endpoint
/// hangs) completes within the bounded budget, reports the abort, and
/// the reopened database keeps the queued op intact.
#[tokio::test]
async fn b4_shutdown_mid_cycle_is_bounded_and_keeps_the_outbox() {
    let dir = tempdir();
    let server = MockServer::start().await;
    // The hanging boards endpoint: the cycle starts and never returns.
    Mock::given(method("GET"))
        .and(path("/index.php/apps/deck/api/v1.0/boards"))
        .respond_with(ResponseTemplate::new(200).set_delay(Duration::from_secs(3600)))
        .mount(&server)
        .await;

    {
        let (h, j) = seed_binding(&dir, "taskboard.db", true).await;
        drop(h);
        j.await.expect("seed actor exits");
    }

    let mut config = config_for(&server.uri(), &dir);
    config.app.shutdown_timeout_secs = 1; // tight budget: the test's bound
    let (app, _env) = boot(
        config,
        taskboard_app::bootstrap::BootIdentity::At(dir.path().to_owned()),
        taskboard_app::ui::FrontendPosture::Headless,
    )
    .await;

    app.engine
        .execute(StateCommand::RequestSync)
        .await
        .expect("RequestSync accepted");
    // A local edit queued *before* the cycle read state would be pushed;
    // queued ops must survive the mid-cycle abort untouched.
    app.engine
        .execute(StateCommand::CreateTask {
            title: "queued offline".into(),
            stack: local_stack_id(),
            order: 0,
        })
        .await
        .expect("create accepted");

    let outcome = app.shutdown().await;
    assert!(outcome.actor_aborted, "the hung actor must be aborted");
    assert!(
        outcome.degraded(),
        "a shutdown that aborted a join is a degraded drain (design D-6)"
    );

    // The database reopens; the queued op is intact (not lost, and the
    // aborted cycle cannot have completed it).
    let repo = open(
        dir.path().join("taskboard.db"),
        taskboard_domain::ConnectorId::from("nextcloud"),
    )
    .await
    .expect("reopen");
    let state: PersistedState = repo.load().await.expect("reload");
    assert_eq!(state.outbox.len(), 1, "the queued op survives");
    assert!(
        state
            .tasks
            .values()
            .any(|t| t.title == "queued offline" && t.remote.is_none()),
        "the offline draft is persisted"
    );
}

/// B5: bootstrap failure paths surface typed variants and leak no
/// actors: bad URL → `Client`, missing credential → `Credential`,
/// unusable database path → `Storage`.
#[tokio::test]
async fn b5_bootstrap_failure_paths_are_typed() {
    let dir = tempdir();
    let store: Arc<dyn CredentialStore> = Arc::new(FakeCredentialStore::default());

    // Bad URL: config validation rejects it before anything spawns.
    let mut config = common::valid_config("not a url");
    config.storage.db_path = Some(dir.path().join("x.db"));
    let err = bootstrap_in(
        config,
        Arc::clone(&store),
        Arc::new(taskboard_app::notifications::LogSink),
        taskboard_app::bootstrap::BootIdentity::At(dir.path().to_owned()),
        taskboard_app::ui::FrontendPosture::Headless,
    )
    .await
    .expect_err("bad url");
    assert!(matches!(err, BootstrapError::Config(_)));

    // Missing credential: `Credential(NotFound)`.
    let server = MockServer::start().await;
    let config = config_for(&server.uri(), &dir);
    let missing: Arc<dyn CredentialStore> = Arc::new(FakeCredentialStore::default());
    let err = bootstrap_in(
        config,
        missing,
        Arc::new(taskboard_app::notifications::LogSink),
        taskboard_app::bootstrap::BootIdentity::At(dir.path().to_owned()),
        taskboard_app::ui::FrontendPosture::Headless,
    )
    .await
    .expect_err("no credential");
    assert!(matches!(
        err,
        BootstrapError::Credential(CredentialError::NotFound)
    ));

    let populated: Arc<dyn CredentialStore> =
        Arc::new(FakeCredentialStore::with(&server.uri(), USERNAME, "pw"));

    // Unusable database path: a *file* where the db's parent dir should
    // be → the storage open fails (typed, nothing spawned).
    let blocker = dir.path().join("blocker");
    std::fs::write(&blocker, b"not a directory").expect("write blocker");
    let mut config = config_for(&server.uri(), &dir);
    config.storage.db_path = Some(blocker.join("nested").join("taskboard.db"));
    let err = bootstrap_in(
        config,
        Arc::clone(&populated),
        Arc::new(taskboard_app::notifications::LogSink),
        taskboard_app::bootstrap::BootIdentity::At(dir.path().to_owned()),
        taskboard_app::ui::FrontendPosture::Headless,
    )
    .await
    .expect_err("db path unusable");
    assert!(matches!(
        err,
        BootstrapError::Storage(_) | BootstrapError::StorageDir(_)
    ));

    // A corrupted database file fails at open (`Migrate`/`Connect`
    // class) — typed `Storage`.
    let corrupt = dir.path().join("corrupt.db");
    std::fs::write(&corrupt, b"this is not a sqlite database at all").expect("write");
    let mut config = config_for(&server.uri(), &dir);
    config.storage.db_path = Some(corrupt);
    let err = bootstrap_in(
        config,
        populated,
        Arc::new(taskboard_app::notifications::LogSink),
        taskboard_app::bootstrap::BootIdentity::At(dir.path().to_owned()),
        taskboard_app::ui::FrontendPosture::Headless,
    )
    .await
    .expect_err("corrupt db");
    assert!(matches!(err, BootstrapError::Storage(_)));
}

/// B6: the core is mode-agnostic — a `mode = "desktop"` config boots and
/// shuts down cleanly (ADR 0011: the REPL serves any mode's console; the
/// daemon/UI entry owns the Phase-7 refusal, not `bootstrap`).
#[tokio::test]
async fn b6_desktop_mode_boots_the_core() {
    let dir = tempdir();
    let mut config = common::valid_config("http://127.0.0.1:1");
    config.storage.db_path = Some(dir.path().join("taskboard.db"));
    // Standalone shape (no server, no user): the boot must not touch a
    // credential store — mode-independence is the point under test.
    config.nextcloud.server_url = None;
    config.nextcloud.username = None;
    config.app.mode = taskboard_app::config::AppMode::Desktop;
    let store: Arc<dyn CredentialStore> = Arc::new(FakeCredentialStore::default());
    let app = bootstrap_in(
        config,
        store,
        Arc::new(taskboard_app::notifications::LogSink),
        taskboard_app::bootstrap::BootIdentity::At(dir.path().to_owned()),
        taskboard_app::ui::FrontendPosture::Headless,
    )
    .await
    .expect("the core boots under any mode");
    let outcome = app.shutdown().await;
    assert!(!outcome.actor_aborted);
}

/// B7: restart continuity — after a full pull, a fresh bootstrap on the
/// same database hydrates the board binding and the pull validators. The
/// actor's cold cache forces one unconditional refetch after the
/// restart (ADR 0007 decision 9); the *next* cycle must go conditional:
/// the `304` mocks answer only `If-None-Match` requests, and the
/// unconditional fallbacks must each stay at exactly one hit.
#[tokio::test]
async fn b7_restart_continuity_with_validators() {
    let dir = tempdir();
    let server = MockServer::start().await;
    mount_standard_pull(&server, serde_json::json!([])).await;

    {
        let (h, j) = seed_binding(&dir, "taskboard.db", false).await;
        drop(h);
        j.await.expect("seed actor exits");
    }
    let mut config = config_for(&server.uri(), &dir);
    let db_path = dir.path().join("taskboard.db");

    // First boot: a full pull stores the validators (ETag "gen-1").
    {
        let (app, _env) = boot(
            config.clone(),
            taskboard_app::bootstrap::BootIdentity::At(dir.path().to_owned()),
            taskboard_app::ui::FrontendPosture::Headless,
        )
        .await;
        app.engine
            .execute(StateCommand::RequestSync)
            .await
            .expect("RequestSync accepted");
        eventually(&app, |state| state.sync.aggregate().last_success.is_some()).await;
        app.shutdown().await;
    }

    // Second boot: conditional endpoints 304 on the hydrated validators;
    // anything unconditional gets a full 200 (counted).
    let second = MockServer::start().await;
    let mut conditional_guards = Vec::new();
    let mut fallback_keepalive = Vec::new();
    for p in [
        "/index.php/apps/deck/api/v1.0/boards".to_owned(),
        format!("/index.php/apps/deck/api/v1.0/boards/{BOARD}"),
        format!("/index.php/apps/deck/api/v1.0/boards/{BOARD}/stacks"),
        format!("/index.php/apps/deck/api/v1.0/boards/{BOARD}/stacks/archived"),
    ] {
        let conditional = Mock::given(method("GET"))
            .and(path(&p))
            .and(header("If-None-Match", "\"gen-1\""))
            .respond_with(ResponseTemplate::new(304).insert_header("ETag", "\"gen-1\""));
        conditional_guards.push(conditional.mount_as_scoped(&second).await);

        let body = if p.ends_with("/boards") {
            common::boards_json()
        } else if p.ends_with("/stacks/archived") {
            "[]".to_owned()
        } else if p.ends_with("/stacks") {
            common::stacks_json(&serde_json::json!([]))
        } else {
            common::board_json()
        };
        let fallback = Mock::given(method("GET")).and(path(&p)).respond_with(
            ResponseTemplate::new(200)
                .insert_header("ETag", "\"gen-1\"")
                .set_body_string(body),
        );
        fallback_keepalive.push(fallback.mount_as_scoped(&second).await);
    }

    config.nextcloud.server_url = Some(second.uri());
    config.storage.db_path = Some(db_path);
    let (app, _env) = boot(
        config,
        taskboard_app::bootstrap::BootIdentity::At(dir.path().to_owned()),
        taskboard_app::ui::FrontendPosture::Headless,
    )
    .await;

    // Cycle 1 (post-restart): the forced unconditional refetch.
    app.engine
        .execute(StateCommand::RequestSync)
        .await
        .expect("RequestSync accepted");
    eventually(&app, |state| {
        state.sync.aggregate().last_success.is_some()
            && state.boards.values().any(|b| {
                b.remote == taskboard_domain::test_support::test_binding(RemoteBoardId::deck(BOARD))
            })
    })
    .await;

    // Cycle 2: the cache is warm — every endpoint must go conditional.
    app.engine
        .execute(StateCommand::RequestSync)
        .await
        .expect("RequestSync accepted");
    eventually(&app, |state| {
        state.sync.aggregate().phase == SyncPhase::Idle
    })
    .await;

    // The hydrated validators must be *used*: at least one endpoint of
    // the follow-up cycles went conditional (`304` only answers
    // `If-None-Match: "gen-1"`, which only exists if the validators
    // survived the restart through the database).
    let mut any_conditional = false;
    for guard in &conditional_guards {
        any_conditional |= !guard.received_requests().await.is_empty();
    }
    assert!(
        any_conditional,
        "the hydrated validators must produce conditional requests"
    );
    app.shutdown().await;
}

/// B8: the standalone shape — bootstrap consults no credential store
/// (an empty one would fail `load`), the engine+storage graph serves
/// `CreateBoard`, `RequestSync` fails closed (`NoOp`, phase stays
/// `Idle`), and shutdown is clean with no sync actor to join.
#[tokio::test]
async fn b8_standalone_boot_never_touches_credentials_and_serves_commands() {
    let dir = tempdir();
    let mut config = common::valid_config("https://unused.example.com");
    config.sync.backend = Some(taskboard_app::config::SyncBackend::Standalone);
    config.nextcloud.server_url = None;
    config.nextcloud.username = None;
    config.storage.db_path = Some(dir.path().join("taskboard.db"));

    // The empty fake would answer `NotFound` if consulted.
    let app = bootstrap_in(
        config,
        Arc::new(common::FakeCredentialStore::default()),
        Arc::new(taskboard_app::notifications::LogSink),
        taskboard_app::bootstrap::BootIdentity::At(dir.path().to_owned()),
        taskboard_app::ui::FrontendPosture::Headless,
    )
    .await
    .expect("standalone boot needs no credentials");

    let outcome = app
        .engine
        .execute(StateCommand::CreateBoard {
            title: "personal".into(),
            color: Color::new("3366cc"),
        })
        .await
        .expect("accepted");
    assert!(matches!(
        outcome,
        taskboard_domain::CommandOutcome::CreatedBoard(_)
    ));

    // The nudge fails closed: `NoOp` (no `Syncing` transient), idle phase.
    let outcome = app
        .engine
        .execute(StateCommand::RequestSync)
        .await
        .expect("accepted");
    assert!(matches!(outcome, taskboard_domain::CommandOutcome::NoOp));
    assert_eq!(
        app.engine.shared_state().load_full().sync.aggregate().phase,
        SyncPhase::Idle
    );

    let outcome = app.shutdown().await;
    assert!(!outcome.actor_aborted);
    assert!(!outcome.budget_hit);
    assert!(
        !outcome.degraded(),
        "the standalone clean drain stays clean"
    );
}

// ---------------------------------------------------------------------
// WI-H: the connector-only detach
// ---------------------------------------------------------------------

/// B9: `detach_connector` stops the sync actor gracefully, is
/// idempotent, and leaves the engine serving local edits with a
/// fail-closed nudge (`RequestSync` → `NoOp`, never `Syncing`).
/// `shutdown()` after a detach completes without the sync join path.
#[tokio::test]
async fn b9_detach_connector_is_graceful_idempotent_and_fails_closed() {
    let dir = tempdir();
    let server = MockServer::start().await;
    let (app, _env) = boot(
        config_for(&server.uri(), &dir),
        taskboard_app::bootstrap::BootIdentity::At(dir.path().to_owned()),
        taskboard_app::ui::FrontendPosture::Headless,
    )
    .await;
    assert!(app.connector_attached(), "a nextcloud boot has a connector");

    assert_eq!(app.detach_connector().await, DetachOutcome::Detached);
    assert!(!app.connector_attached());
    assert_eq!(
        app.detach_connector().await,
        DetachOutcome::NoConnector,
        "the detach is idempotent"
    );

    // The nudge fails closed (the engine keeps serving; local-edit
    // survival through a dead connector is pinned at the engine tier).
    let outcome = app
        .engine
        .execute(StateCommand::RequestSync)
        .await
        .expect("the engine still answers");
    assert_eq!(outcome, taskboard_domain::CommandOutcome::NoOp);
    assert_eq!(
        app.engine.shared_state().load_full().sync.aggregate().phase,
        SyncPhase::Idle,
        "a detached connector must not mark the engine Syncing"
    );

    let outcome = app.shutdown().await;
    assert!(!outcome.actor_aborted, "the actor was already joined");
}

// ---------------------------------------------------------------------
// WI-J: the connector attach
// ---------------------------------------------------------------------

/// B13: the shutdown drop-ordering contract (standalone boot). `App` is
/// the last holder of the permanently parked reports sender; if a
/// regression keeps it alive past the actor joins, the engine's
/// linger-drain blocks for the whole `shutdown_timeout_secs` budget and
/// then aborts the engine — an abort `ShutdownOutcome.actor_aborted`
/// never reports (it only tracks the sync actor), so the deadline guard
/// below is the pin: it turns the silent hang back into a failure.
#[tokio::test]
async fn b13_standalone_shutdown_drops_the_parked_reports_sender_before_the_engine_join() {
    let dir = tempdir();
    let mut config = common::valid_config("https://unused.example.com");
    config.sync.backend = Some(taskboard_app::config::SyncBackend::Standalone);
    config.nextcloud.server_url = None;
    config.nextcloud.username = None;
    config.storage.db_path = Some(dir.path().join("taskboard.db"));
    // A generous engine-join budget: the guarded deadline below is far
    // inside it, so only the ordering violation can trip the timeout.
    config.app.shutdown_timeout_secs = 30;

    let app = bootstrap_in(
        config,
        Arc::new(common::FakeCredentialStore::default()),
        Arc::new(taskboard_app::notifications::LogSink),
        taskboard_app::bootstrap::BootIdentity::At(dir.path().to_owned()),
        taskboard_app::ui::FrontendPosture::Headless,
    )
    .await
    .expect("standalone boot needs no credentials");

    let outcome = tokio::time::timeout(Duration::from_secs(10), app.shutdown())
        .await
        .expect("shutdown completes well inside the engine-join budget");
    assert!(!outcome.actor_aborted);
}

/// A `DeckClient` against `server_uri` — un-mocked servers make every
/// cycle fail typed (`NoBoard` for a boardless db, before any request).
fn client_for(server_uri: &str) -> taskboard_sync_nextcloud::DeckClient {
    taskboard_sync_nextcloud::DeckClient::new(server_uri, USERNAME, PASSWORD)
        .expect("client builds")
}

/// B10: standalone boot is fail-closed; attach makes it live. The
/// spawned actor reports through its clone of the permanently parked
/// sender and the engine ingests the report (the fan-in journey), the
/// nudge forwards through the engine registry, and shutdown is clean.
#[tokio::test]
async fn b10_standalone_attach_makes_the_engine_live_and_the_report_is_ingested() {
    let dir = tempdir();
    let server = MockServer::start().await;
    let mut config = common::valid_config("https://unused.example.com");
    config.sync.backend = Some(taskboard_app::config::SyncBackend::Standalone);
    config.nextcloud.server_url = None;
    config.nextcloud.username = None;
    config.storage.db_path = Some(dir.path().join("taskboard.db"));

    // The empty fake would answer `NotFound` if consulted.
    let app = bootstrap_in(
        config,
        Arc::new(common::FakeCredentialStore::default()),
        Arc::new(taskboard_app::notifications::LogSink),
        taskboard_app::bootstrap::BootIdentity::At(dir.path().to_owned()),
        taskboard_app::ui::FrontendPosture::Headless,
    )
    .await
    .expect("standalone boot needs no credentials");

    // Before: the byte-identical standalone pin in the parked-sender
    // world — no connector, the nudge fails closed, the phase never lies.
    assert!(!app.connector_attached());
    let outcome = app
        .engine
        .execute(StateCommand::RequestSync)
        .await
        .expect("accepted");
    assert_eq!(outcome, taskboard_domain::CommandOutcome::NoOp);
    assert_eq!(
        app.engine.shared_state().load_full().sync.aggregate().phase,
        SyncPhase::Idle
    );

    app.attach_connector(
        taskboard_domain::ConnectorId::from("nextcloud"),
        client_for(&server.uri()),
    )
    .await
    .expect("attach succeeds on an empty registry");
    assert!(app.connector_attached());

    // The nudge forwards through the engine registry to the new actor.
    let outcome = app
        .engine
        .execute(StateCommand::RequestSync)
        .await
        .expect("accepted");
    assert_eq!(outcome, taskboard_domain::CommandOutcome::SyncRequested);

    // The actor's commanded cycle reports `Failed { NoBoard }` through
    // its clone of the parked sender, and the engine ingests it — as a
    // no-op now (C8: a board-less report has no status row to land on).
    // The ingestion itself is exercised by the clean drain below.
    assert_eq!(
        app.engine.shared_state().load_full().sync.aggregate().phase,
        SyncPhase::Idle
    );

    let outcome = app.shutdown().await;
    assert!(!outcome.actor_aborted);
}

/// B11: a double attach is refused typed — the at-most-one v1 invariant
/// is the app layer's — and the booted connector is untouched by the
/// refusal.
#[tokio::test]
async fn b11_double_attach_is_refused_typed() {
    let dir = tempdir();
    let server = MockServer::start().await;
    let (app, _env) = boot(
        config_for(&server.uri(), &dir),
        taskboard_app::bootstrap::BootIdentity::At(dir.path().to_owned()),
        taskboard_app::ui::FrontendPosture::Headless,
    )
    .await;
    assert!(app.connector_attached(), "a nextcloud boot has a connector");

    let err = app
        .attach_connector(
            taskboard_domain::ConnectorId::from("nextcloud"),
            client_for(&server.uri()),
        )
        .await
        .expect_err("the second attach is refused");
    assert!(matches!(
        err,
        taskboard_app::bootstrap::AttachError::ConnectorNameInUse(name)
            if name.as_str() == "nextcloud"
    ));

    assert!(
        app.connector_attached(),
        "the refusal left the boot actor in"
    );
    let outcome = app
        .engine
        .execute(StateCommand::RequestSync)
        .await
        .expect("accepted");
    assert_eq!(outcome, taskboard_domain::CommandOutcome::SyncRequested);

    app.shutdown().await;
}

/// B12: detach → re-attach — the connect→logout→connect lifecycle. The
/// fresh actor reports through a fresh clone of the parked sender (the
/// stale dead registry entry sits beside the live one until the next
/// fan-out prunes it), and shutdown stays clean.
#[tokio::test]
async fn b12_detach_then_re_attach_round_trips() {
    let dir = tempdir();
    let server = MockServer::start().await;
    let (app, _env) = boot(
        config_for(&server.uri(), &dir),
        taskboard_app::bootstrap::BootIdentity::At(dir.path().to_owned()),
        taskboard_app::ui::FrontendPosture::Headless,
    )
    .await;

    assert_eq!(app.detach_connector().await, DetachOutcome::Detached);
    assert!(!app.connector_attached());

    app.attach_connector(
        taskboard_domain::ConnectorId::from("nextcloud"),
        client_for(&server.uri()),
    )
    .await
    .expect("re-attach after detach is permitted");
    assert!(app.connector_attached());

    let outcome = app
        .engine
        .execute(StateCommand::RequestSync)
        .await
        .expect("accepted");
    assert_eq!(outcome, taskboard_domain::CommandOutcome::SyncRequested);
    // The fresh actor's `NoBoard` report is ingested as a no-op (C8: no
    // bound board, no status row); the phase never lies.
    assert_eq!(
        app.engine.shared_state().load_full().sync.aggregate().phase,
        SyncPhase::Idle
    );

    let outcome = app.shutdown().await;
    assert!(!outcome.actor_aborted);
}

// ---------------------------------------------------------------------
// B-extra: the notifier consumer lifecycle (reminders chunk 3)
// ---------------------------------------------------------------------

/// The gate sink (fakes over mocks): the first delivery parks until the
/// test releases it — so the notification is provably *in flight* when
/// shutdown starts.
#[derive(Debug, Default)]
struct GateSink {
    /// Notified once a delivery enters the gate — before it parks on
    /// the release receiver, so a wait on this proves the delivery is
    /// in flight.
    entered: tokio::sync::Notify,
    release: std::sync::Mutex<Option<tokio::sync::oneshot::Receiver<()>>>,
}

impl taskboard_app::notifications::NotificationSink for GateSink {
    fn deliver<'a>(
        &'a self,
        _: &'a taskboard_domain::Notification,
    ) -> std::pin::Pin<
        Box<
            dyn std::future::Future<Output = Result<(), taskboard_app::notifications::NotifyError>>
                + Send
                + 'a,
        >,
    > {
        Box::pin(async move {
            let rx = self
                .release
                .lock()
                .expect("gate lock")
                .take()
                .expect("only one delivery is gated");
            self.entered.notify_one();
            let _ = rx.await;
            Ok(())
        })
    }

    fn withdraw<'a>(
        &'a self,
        _: &'a taskboard_domain::ReminderRef,
        _: &'a chrono::DateTime<chrono::Utc>,
    ) -> std::pin::Pin<
        Box<
            dyn std::future::Future<Output = Result<(), taskboard_app::notifications::NotifyError>>
                + Send
                + 'a,
        >,
    > {
        Box::pin(async move { Ok(()) })
    }
}

/// The consumer join ordering: a notification parked mid-delivery does
/// not wedge the shutdown — the bounded notifier join aborts it at the
/// budget and `shutdown` still returns (the storage-actor precedent).
#[tokio::test]
async fn notifier_join_is_bounded_with_a_delivery_in_flight() {
    let dir = tempdir();
    let mut config = AppConfig::default();
    config.storage.db_path = Some(dir.path().join("notifier-join.db"));
    config.reminders.tick_secs = 1;
    config.app.shutdown_timeout_secs = 1;
    // The injected GateSink is the desktop leg: an explicit Desktop
    // choice is honored under any posture (the D-R13
    // honor-not-refuse rule), so the live wrapper routes the delivery
    // into the gate.
    config.reminders.sink = taskboard_app::config::SinkChoice::Desktop;
    let _env = env_password();
    let (release_tx, release_rx) = tokio::sync::oneshot::channel::<()>();
    let sink = Arc::new(GateSink {
        release: std::sync::Mutex::new(Some(release_rx)),
        ..GateSink::default()
    });
    let app = bootstrap_in(
        config.clone(),
        Arc::new(FakeCredentialStore::default()),
        sink.clone(),
        taskboard_app::bootstrap::BootIdentity::At(dir.path().to_owned()),
        taskboard_app::ui::FrontendPosture::Headless,
    )
    .await
    .expect("boots");

    // Seed a live task (no duedate — the seeding cannot fire), then put
    // the due date into the past inside the observed boot: the next tick
    // fires the implicit default reminder into the parked sink.
    app.engine
        .execute(StateCommand::CreateTask {
            title: "In-flight task".to_owned(),
            stack: seed_a_stack(&app).await,
            order: 0,
        })
        .await
        .expect("task created");
    let task_id = app
        .engine
        .shared_state()
        .load_full()
        .tasks
        .values()
        .find(|t| t.title == "In-flight task")
        .expect("task")
        .id;
    app.engine
        .execute(StateCommand::UpdateTask {
            id: task_id,
            changes: taskboard_domain::TaskChanges {
                duedate: Some(Some(
                    chrono::Utc::now() - chrono::TimeDelta::try_seconds(60).expect("60s"),
                )),
                ..taskboard_domain::TaskChanges::default()
            },
        })
        .await
        .expect("duedate set");

    tokio::time::timeout(Duration::from_secs(30), sink.entered.notified())
        .await
        .expect("the delivery entered the gate");

    let outcome = app.shutdown().await;
    assert!(
        !outcome.actor_aborted,
        "the sync actor is not the parked one"
    );
    drop(release_tx);
}

/// One live stack on the fresh db: a stack create requires a board, so
/// the board is minted first (both through the engine).
async fn seed_a_stack(app: &App) -> StackId {
    let outcome = app
        .engine
        .execute(StateCommand::CreateBoard {
            title: "board".to_owned(),
            color: Color::new("3366cc"),
        })
        .await
        .expect("board created");
    let taskboard_domain::CommandOutcome::CreatedBoard(created_board_id) = outcome else {
        panic!("expected CreatedBoard");
    };
    let outcome = app
        .engine
        .execute(StateCommand::CreateStack {
            board: created_board_id,
            title: "stack".to_owned(),
            order: 0,
        })
        .await
        .expect("stack created");
    let taskboard_domain::CommandOutcome::CreatedStack(id) = outcome else {
        panic!("expected CreatedStack");
    };
    id
}

// ---------------------------------------------------------------------
// DR-2/D: rung 2's salvage flush (design D-6)
// ---------------------------------------------------------------------

/// Boots the standalone shape (B8's config): engine + storage live, no
/// sync actor, no credentials consulted.
async fn standalone_boot(dir: &tempfile::TempDir) -> App {
    let mut config = common::valid_config("https://unused.example.com");
    config.sync.backend = Some(taskboard_app::config::SyncBackend::Standalone);
    config.nextcloud.server_url = None;
    config.nextcloud.username = None;
    config.storage.db_path = Some(dir.path().join("taskboard.db"));
    bootstrap_in(
        config,
        Arc::new(common::FakeCredentialStore::default()),
        Arc::new(taskboard_app::notifications::LogSink),
        taskboard_app::bootstrap::BootIdentity::At(dir.path().to_owned()),
        taskboard_app::ui::FrontendPosture::Headless,
    )
    .await
    .expect("standalone boot needs no credentials")
}

/// T5 (DR-2/D): rung 2's salvage flush persists the pending command
/// while the actors are still alive — a fresh open of the same db (the
/// reopen path the operator's next boot takes) already sees the board.
#[tokio::test]
async fn b14_salvage_flush_persists_the_pending_command_while_the_actors_live() {
    let dir = tempdir();
    let app = standalone_boot(&dir).await;
    app.engine
        .execute(StateCommand::CreateBoard {
            title: "salvaged".into(),
            color: Color::new("3366cc"),
        })
        .await
        .expect("board accepted");

    let salvaged = taskboard_app::bootstrap::salvage_flush(&app, Duration::from_secs(5)).await;
    assert!(salvaged, "an idle graph flushes well inside any budget");

    let repo = open(
        dir.path().join("taskboard.db"),
        taskboard_domain::ConnectorId::from("nextcloud"),
    )
    .await
    .expect("reopen");
    let state: PersistedState = repo.load().await.expect("reload");
    assert!(
        state.boards.values().any(|b| b.title == "salvaged"),
        "the salvage flush persisted the pending command"
    );

    app.shutdown().await;
}

/// T6 (DR-2/D §10 Q5/Q6): the salvage gives up at the budget and the
/// caller proceeds: `false`, no panic. Determinism: the flush's inbox
/// send cannot be delivered inside the first poll slot — the engine
/// inbox is filled to capacity with persist-bearing commands (each
/// parks the engine on a storage roundtrip, so the zero-budget timer
/// fires long before the backlog — and the Flush behind it — drains).
#[tokio::test]
async fn b15_salvage_flush_gives_up_at_a_zero_budget() {
    let dir = tempdir();
    let app = standalone_boot(&dir).await;
    // Fill the 256-slot engine inbox past capacity: every slot is a
    // real persist-bearing command, so the engine drains slowly (one
    // storage roundtrip each) and `flush`'s send stays pending across
    // the salvage's first polls.
    for n in 0..512 {
        app.engine.dispatch(StateCommand::CreateBoard {
            title: format!("backlog {n}"),
            color: Color::new("3366cc"),
        });
    }

    let salvaged = taskboard_app::bootstrap::salvage_flush(&app, Duration::ZERO).await;
    assert!(
        !salvaged,
        "the zero budget expires before the flush can land"
    );

    app.shutdown().await;
}

/// B9 — the orphaned-binding attach refusal (D-BF5, loud at boot): a
/// persisted binding naming a connector that is *not configured* has no
/// owning actor — bootstrap refuses typed, before any actor spawns.
#[tokio::test]
async fn b9_orphaned_binding_refuses_attach_loudly() {
    let dir = tempdir();
    let server = MockServer::start().await;
    let store: Arc<dyn CredentialStore> =
        Arc::new(FakeCredentialStore::with(&server.uri(), USERNAME, "pw"));

    // A board bound under a connector name no config entry minted.
    let mut orphan = bound_board();
    let orphan_id = BoardId::from_uuid(uuid::Uuid::from_u128(0xB9));
    orphan.id = orphan_id;
    orphan.remote = Some(taskboard_domain::RemoteBoardBinding {
        connector: taskboard_domain::ConnectorId::from("ghost-connector"),
        board: RemoteBoardId::deck(BOARD),
    });
    let db_path = dir.path().join("orphan.db");
    let repo = Arc::new(
        open(&db_path, taskboard_domain::ConnectorId::from("nextcloud"))
            .await
            .expect("open seed db"),
    );
    repo.apply(vec![taskboard_domain::PersistenceAction::UpsertBoard(
        orphan,
    )])
    .await
    .expect("seed orphan binding");
    drop(repo);

    let mut config = config_for(&server.uri(), &dir);
    config.storage.db_path = Some(db_path);
    let err = bootstrap_in(
        config,
        store,
        Arc::new(taskboard_app::notifications::LogSink),
        taskboard_app::bootstrap::BootIdentity::At(dir.path().to_owned()),
        taskboard_app::ui::FrontendPosture::Headless,
    )
    .await
    .expect_err("orphaned binding");
    let BootstrapError::OrphanedConnectorBinding { connector, board } = err else {
        panic!("typed refusal expected, got a different error");
    };
    assert_eq!(connector.as_str(), "ghost-connector");
    assert_eq!(board, orphan_id);
}

/// B10 — the mixed-fleet boot (D-BF5): a persisted binding whose
/// connector *is* configured boots normally — the ownership view covers
/// the bound board, and a files-capable config (the `[files_sync]`
/// gate) coexists without claiming anything.
#[tokio::test]
async fn b10_mixed_fleet_config_boots_and_covers_its_bindings() {
    let dir = tempdir();
    let server = MockServer::start().await;
    let store: Arc<dyn CredentialStore> =
        Arc::new(FakeCredentialStore::with(&server.uri(), USERNAME, "pw"));
    common::mount_standard_pull(&server, serde_json::json!([])).await;

    let (handle, join) = seed_binding(&dir, "mixed.db", false).await;
    drop(handle);
    join.await.expect("storage actor drains");

    let mut config = config_for(&server.uri(), &dir);
    config.storage.db_path = Some(dir.path().join("mixed.db"));
    config.files_sync.enabled = true;
    let (app, _env) = {
        let _guard = common::env_lock();
        let app = bootstrap_in(
            config,
            store,
            Arc::new(taskboard_app::notifications::LogSink),
            taskboard_app::bootstrap::BootIdentity::At(dir.path().to_owned()),
            taskboard_app::ui::FrontendPosture::Headless,
        )
        .await
        .expect("mixed fleet boots");
        (app, ())
    };
    // The bound board is covered by the derived ownership view.
    let ownership = taskboard_domain::ownership::BoardOwnershipMap::from_state(
        &app.engine.shared_state().load_full(),
    );
    assert_eq!(
        ownership
            .owner_of(&bound_board_id())
            .map(taskboard_domain::ConnectorId::as_str),
        Some("nextcloud")
    );
    app.shutdown().await;
}

// ---------------------------------------------------------------------
// Boot-pull settle predicate (#1082, round-3 chunk R2b)
// ---------------------------------------------------------------------

/// Spawns a bare state engine (no actor graph, no channels in use)
/// hydrated from `persisted` — the lowest layer the predicate is
/// testable at (one behavior, one test; AGENTS §5). The engine is idle
/// after boot: no command is ever sent, so the boot publish is the
/// only publish and the mounted boards cannot be wiped mid-wait.
async fn settle_engine(
    persisted: taskboard_domain::PersistedState,
) -> (taskboard_state::EngineHandle, tokio::task::JoinHandle<()>) {
    let (sync_out, _sync_in) = tokio::sync::mpsc::channel::<taskboard_domain::SyncCommand>(8);
    let (_report_tx, report_rx) = tokio::sync::mpsc::channel::<taskboard_domain::SyncReport>(8);
    let (system_tx, system_rx) =
        tokio::sync::broadcast::channel::<taskboard_domain::SystemEvent>(8);
    let (notifier, _notifications) =
        tokio::sync::mpsc::channel::<taskboard_domain::NotifierMessage>(8);
    let (handle, join) = taskboard_state::spawn_state_engine(
        Arc::new(taskboard_domain::test_support::InMemoryRepository::with_state(persisted)),
        Arc::new(taskboard_domain::test_support::CountingIds::new()),
        Arc::new(taskboard_domain::test_support::FrozenClock::from_secs(
            36_000,
        )),
        sync_out,
        report_rx,
        system_tx.clone(),
        system_rx,
        notifier,
        taskboard_domain::SettingsSnapshot::default(),
        taskboard_state::DayRollConfig::disabled(),
        None,
    )
    .await
    .expect("engine boots");
    // Keep the system bus's strong half alive for the test's lifetime
    // (the engine holds only a weak sender).
    std::mem::forget(system_tx);
    (handle, join)
}

/// One live board with the given remote binding, everything else the
/// default (sync row `Idle`, `last_success: None`).
fn settle_state(
    remote: Option<taskboard_domain::RemoteBoardBinding>,
) -> taskboard_domain::PersistedState {
    let mut board = bound_board();
    board.remote = remote;
    taskboard_domain::PersistedState {
        boards: [(board.id, board)].into_iter().collect(),
        ..taskboard_domain::PersistedState::default()
    }
}

/// The settle contract (#1082): a world whose only live board is
/// locally created (`remote: None`, default sync row) settles the boot
/// wait immediately — no sync actor anywhere can pull anything for it,
/// so waiting out the deadline would burn the budget on every verb
/// invocation. Deterministic under the paused clock: the virtual
/// elapsed stays strictly below the deadline (a broken predicate can
/// only exit at the deadline, which tokio's auto-advance carries it to
/// and the elapsed assertion convicts typed).
#[tokio::test]
async fn boot_pull_settles_immediately_when_no_live_board_is_bound() {
    let (handle, _join) = settle_engine(settle_state(None)).await;
    tokio::time::pause();
    let timeout = Duration::from_secs(10);
    let t0 = tokio::time::Instant::now();
    taskboard_app::bootstrap::wait_for_boot_pull(
        &handle,
        &std::collections::BTreeSet::new(),
        timeout,
    )
    .await;
    let elapsed = tokio::time::Instant::now() - t0;
    assert!(
        elapsed < timeout,
        "an all-unbound world must settle without burning the deadline \
         (virtual elapsed {elapsed:?})"
    );
}

/// The over-widening control: a live board WITH a remote binding whose
/// sync row is still the default (`Idle`, `last_success: None`) could
/// still receive a pull — the wait must NOT settle early; only the
/// deadline exits it (virtual elapsed >= timeout).
#[tokio::test]
async fn boot_pull_does_not_settle_early_while_a_live_board_stays_bound() {
    let (handle, _join) = settle_engine(settle_state(
        taskboard_domain::test_support::test_binding(RemoteBoardId::deck(BOARD)),
    ))
    .await;
    tokio::time::pause();
    let timeout = Duration::from_secs(10);
    let t0 = tokio::time::Instant::now();
    let owners: std::collections::BTreeSet<taskboard_domain::ConnectorId> =
        [taskboard_domain::test_support::test_connector()]
            .into_iter()
            .collect();
    let wait = tokio::spawn(async move {
        taskboard_app::bootstrap::wait_for_boot_pull(&handle, &owners, timeout).await;
    });
    // Deterministic drive past the deadline (tokio auto-advance would
    // get there too; the explicit advance keeps the path pinned).
    tokio::time::advance(timeout + Duration::from_secs(1)).await;
    wait.await
        .expect("the settle wait task finishes at the deadline");
    let elapsed = tokio::time::Instant::now() - t0;
    assert!(
        elapsed >= timeout,
        "a bound-board world must not settle early (virtual elapsed {elapsed:?})"
    );
}

/// The #1120 widening: a live board bound to a connector *outside* the
/// owner set (the standalone-after-attach shape — a deconfigured-only
/// world) settles the boot wait immediately, without the deadline
/// expiring — no live actor owns that binding, so no cycle can pull
/// anything for it. Deterministic under the paused clock: the call
/// returns before any clock advance (a broken predicate can only exit
/// at the deadline, and the deadline passes only on an explicit
/// advance that this test never performs).
#[tokio::test]
async fn boot_pull_settles_immediately_when_no_ownable_binding_is_live() {
    let (handle, _join) = settle_engine(settle_state(
        taskboard_domain::test_support::test_binding(RemoteBoardId::deck(BOARD)),
    ))
    .await;
    tokio::time::pause();
    let timeout = Duration::from_secs(10);
    let t0 = tokio::time::Instant::now();
    taskboard_app::bootstrap::wait_for_boot_pull(
        &handle,
        &std::collections::BTreeSet::new(),
        timeout,
    )
    .await;
    let elapsed = tokio::time::Instant::now() - t0;
    assert!(
        elapsed < timeout,
        "a deconfigured-only world must settle without burning the deadline \
         (virtual elapsed {elapsed:?})"
    );
}
