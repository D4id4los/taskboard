// SPDX-License-Identifier: AGPL-3.0-only
//! The `config facts` journeys (US-4): the secret-free facts inventory
//! as a file-authoritative diagnostic — the `config print` posture
//! (validity travels in the payload; only an undecodable config
//! refuses), the Local lane, and the env-locked flag as a typed bool.
//! Harness law (`cli_tasks_show.rs` shape): structural assertions only
//! — the JSON lane is the asserted surface; help and error prose never
//! is. The secret-free proof is exact key-set membership over the
//! producer's inventory, never string matching.

use clap::Parser;
use serde_json::Value;

use taskboard_app::cli::{Cli, Command, ConfigCmd};
use taskboard_app::commands::{CommandCtx, IpcRoute, dispatch, route_for_ipc};

use crate::common;

use common::{
    EnvOverride, disk_config, error_envelope, one_json_line, taskboard_env_lock, tempdir, vec_io,
};

/// The facts inventory's exact key set (the producer's own rows, in
/// the producer's order). The secret-free proof's oracle: every
/// payload row key must be a member, so a future producer row that
/// smuggled a new key fails these tests until the set is deliberately
/// extended (the diff is the review).
const INVENTORY_KEYS: [&str; 17] = [
    "app.mode",
    "app.shutdown_timeout_secs",
    "storage.db_path",
    "nextcloud.credential_store",
    "web.enabled",
    "web.bind",
    "web.refresh_secs",
    "web.token",
    "kiosk.fixed_board",
    "kiosk.rotation",
    "ipc.enabled",
    "ipc.client_read_timeout_secs",
    "sync.http_connect_timeout_secs",
    "sync.http_read_timeout_secs",
    "ui.keymap.overrides",
    "ui.stack_widths",
    "ui.window_geometry",
];

/// Drives one `config facts` line through the one-shot dispatch (the
/// Local lane's real seam) over the disk config; returns the exit code
/// with the stdout/stderr captures.
async fn run_facts(config_path: &std::path::Path) -> (u8, Vec<u8>, Vec<u8>) {
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = {
        let io = vec_io(&mut out, &mut err);
        dispatch(
            Command::Config {
                cmd: ConfigCmd::Facts,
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

/// Parses the facts projection off a successful run's stdout.
fn facts_of(out: &[u8]) -> Value {
    let projection = one_json_line(out);
    assert!(projection["facts"].is_array(), "the facts array is present");
    projection
}

/// The fact row addressed by its dotted key.
fn row_of<'a>(projection: &'a Value, key: &str) -> &'a Value {
    projection["facts"]
        .as_array()
        .expect("facts is an array")
        .iter()
        .find(|row| row["key"].as_str() == Some(key))
        .unwrap_or_else(|| panic!("the {key} fact row is present"))
}

/// Appends a toml layer to the fixture config on disk.
fn append_toml(config_path: &std::path::Path, layer: &str) {
    let mut toml = std::fs::read_to_string(config_path).expect("the fixture config reads");
    toml.push_str(layer);
    std::fs::write(config_path, toml).expect("the config layer written");
}

/// The payload's row keys are exactly the inventory's set — the
/// secret-free proof's oracle: a producer row smuggling a key outside
/// the const fails here until the set is deliberately extended.
fn assert_exact_inventory(projection: &Value) {
    let rows = projection["facts"].as_array().expect("facts is an array");
    assert_eq!(rows.len(), INVENTORY_KEYS.len(), "one row per key");
    let expected: std::collections::BTreeSet<_> = INVENTORY_KEYS.into_iter().collect();
    let keys: std::collections::BTreeSet<_> = rows
        .iter()
        .map(|row| row["key"].as_str().expect("the key is a string"))
        .collect();
    assert_eq!(keys, expected, "the inventory's exact key set");
}

/// US-4/S1 (AC-1's no-env baseline): the verb exits 0 over a hermetic
/// standalone config and the payload carries the print posture's
/// diagnosis header plus one typed row per read-only key — every key a
/// member of the inventory's exact set, every apply badge one of the
/// two verdicts, and no row env-locked without env.
#[tokio::test]
async fn us4_s1_facts_rows_carry_key_value_apply() {
    let _env = taskboard_env_lock();
    let dir = tempdir();
    let (_config, config_path) = disk_config(dir.path(), "us4s1.db");

    let (code, out, err) = run_facts(&config_path).await;
    assert_eq!(code, 0, "the facts read is a success shape");
    let projection = facts_of(&out);
    assert_eq!(
        projection["config_path"],
        config_path.display().to_string(),
        "the resolved config path rides the header"
    );
    assert_eq!(projection["valid"], true, "the fixture config is valid");
    assert_eq!(projection["invalid_kind"], Value::Null, "nothing invalid");

    assert_exact_inventory(&projection);
    let rows = projection["facts"].as_array().expect("facts is an array");
    for row in rows {
        assert!(row["value"].is_string(), "the display value is typed");
        let apply = row["apply"].as_str().expect("the apply badge is typed");
        assert!(
            matches!(apply, "live" | "on-restart"),
            "the apply badge is one of the two verdicts, got {apply:?}"
        );
        assert_eq!(row["env_locked"], false, "no row is env-locked without env");
    }
    assert!(
        err.is_empty(),
        "a successful read writes nothing to the error lane"
    );
}

/// US-4/S2 (AC-1): `TASKBOARD_*` overrides pin their rows — the
/// `app.mode` and `sync.http_connect_timeout_secs` rows (two different
/// sections) carry `env_locked` true and the effective values — while
/// an unpinned sibling stays unlocked; clearing the overrides clears
/// the flag (the escape column), on a second read over the same file.
///
/// The second pin rides the `[sync]` table (its timeout fields always
/// serialize), adding a second section to the pin set. The producer
/// reports the keys the environment provides (#2147) — every pinned
/// row registers per key, including whole-table-skipped sections',
/// pinned on a table-less section by US-4/S8 below.
#[tokio::test]
async fn us4_s2_env_overridden_row_carries_the_env_flag() {
    let _env = taskboard_env_lock();
    let dir = tempdir();
    // The toml omits both pinned keys (defaults only): the env alone
    // moves the effective value, so the override register is
    // unambiguous.
    let (_config, config_path) = disk_config(dir.path(), "us4s2.db");

    let pinned;
    {
        let _mode = EnvOverride::set("TASKBOARD_APP__MODE", "kiosk");
        let _connect = EnvOverride::set("TASKBOARD_SYNC__HTTP_CONNECT_TIMEOUT_SECS", "45");
        let (code, out, _err) = run_facts(&config_path).await;
        assert_eq!(code, 0);
        pinned = facts_of(&out);
    }
    // Both overrides dropped: they are gone from the process env.
    let (code, out, _err) = run_facts(&config_path).await;
    assert_eq!(code, 0);
    let cleared = facts_of(&out);

    let pinned_mode = row_of(&pinned, "app.mode");
    assert_eq!(pinned_mode["env_locked"], true, "the override pins the row");
    assert_eq!(pinned_mode["value"], "kiosk", "the effective value");
    let pinned_connect = row_of(&pinned, "sync.http_connect_timeout_secs");
    assert_eq!(
        pinned_connect["env_locked"], true,
        "the second section's pin registers too"
    );
    assert_eq!(
        pinned_connect["value"], "45",
        "the second pin's effective value"
    );
    assert_eq!(
        row_of(&pinned, "sync.http_read_timeout_secs")["env_locked"],
        false,
        "an unpinned sibling of a pinned section stays unlocked"
    );

    let cleared_mode = row_of(&cleared, "app.mode");
    assert_eq!(
        cleared_mode["env_locked"], false,
        "clearing the env clears the flag"
    );
    assert_eq!(
        cleared_mode["value"], "daemon",
        "the effective value follows the file layer back to its default"
    );
}

/// US-4/S8 (#1887, producer semantics #2147): a pin on a
/// whole-table-skipped section's key registers PER KEY — the
/// `web.refresh_secs` row carries the flag. The env does not provide
/// `web.enabled`, so that row stays unlocked (presence, not the value
/// diff's table-presence artifact); its VALUE cell still shows the
/// in-table default the pin inherits.
#[tokio::test]
async fn us4_s8_a_web_pin_registers_per_key_on_a_tableless_section() {
    let _env = taskboard_env_lock();
    let dir = tempdir();
    let (_config, config_path) = disk_config(dir.path(), "us4s8.db");
    let pinned;
    {
        let _web = EnvOverride::set("TASKBOARD_WEB__REFRESH_SECS", "15");
        let (code, out, _err) = run_facts(&config_path).await;
        assert_eq!(code, 0);
        pinned = facts_of(&out);
    }
    let refresh = row_of(&pinned, "web.refresh_secs");
    assert_eq!(refresh["env_locked"], true, "the pin registers per key");
    assert_eq!(refresh["value"], "15", "the effective value");
    let enabled = row_of(&pinned, "web.enabled");
    assert_eq!(
        enabled["env_locked"], false,
        "the env provides no `web.enabled` — presence, not the value \
         diff's table-presence artifact (#2147)"
    );
    assert_eq!(enabled["value"], "true", "the in-table default applied");
    // The pin dropped: the flags clear (the escape column).
    let (code, out, _err) = run_facts(&config_path).await;
    assert_eq!(code, 0);
    let cleared = facts_of(&out);
    assert_eq!(row_of(&cleared, "web.refresh_secs")["env_locked"], false);
    assert_eq!(row_of(&cleared, "web.enabled")["env_locked"], false);
}

/// US-4/S9 (#2147): the value-equal corner — an env pin whose value
/// EQUALS the file's still locks the key (presence, regardless of
/// value). `TASKBOARD_SYNC__POLL_INTERVAL_SECS = 30` over the
/// `[storage]`-only fixture (no `[sync]` table, so the file's own
/// `poll_interval_secs` is the default 30) must refuse `config set` on
/// both lanes — the typed seam and the dispatch's `config-env-locked`
/// kind — and leave the file byte-identical: the app never silently
/// ignores a write.
#[tokio::test]
async fn us4_s9_a_value_equal_pin_still_refuses_config_set() {
    let _env = taskboard_env_lock();
    let dir = tempdir();
    let (_config, config_path) = disk_config(dir.path(), "us4s9.db");
    let before = std::fs::read(&config_path).expect("the fixture config reads");
    {
        let _pin = EnvOverride::set(
            "TASKBOARD_SYNC__POLL_INTERVAL_SECS",
            &taskboard_app::config::DEFAULT_POLL_INTERVAL_SECS.to_string(),
        );

        // The typed seam: the refusal is typed and the file is
        // byte-identical after it.
        let outcome = taskboard_app::commands::config::set(
            Some(config_path.clone()),
            "sync.poll_interval_secs",
            "45",
        )
        .await;
        assert!(
            matches!(
                &outcome,
                Err(taskboard_app::commands::config::ConfigSetError::EnvLocked { key })
                    if key == "sync.poll_interval_secs"
            ),
            "the value-equal pin refuses `config set` typed: {outcome:?}"
        );
        assert_eq!(
            std::fs::read(&config_path).expect("the config rereads"),
            before,
            "the refusal touches nothing"
        );

        // The dispatch lane: exit 1 and the stable kebab kind.
        let mut out = Vec::new();
        let mut err = Vec::new();
        let code = {
            let io = vec_io(&mut out, &mut err);
            dispatch(
                Command::Config {
                    cmd: ConfigCmd::Set {
                        pairs: vec!["sync.poll_interval_secs".into(), "45".into()],
                    },
                },
                CommandCtx {
                    config_path: Some(config_path.clone()),
                    io,
                },
            )
            .await
        };
        assert_eq!(code, 1, "the value-equal refusal is the exit-1 leg");
        let envelope = error_envelope(&err);
        assert_eq!(
            envelope["error"]["kind"], "config-env-locked",
            "the typed env-lock discriminator"
        );
        assert!(
            out.is_empty(),
            "the refusal carries no payload on the stdout lane"
        );
    }
    assert_eq!(
        std::fs::read(&config_path).expect("the config rereads"),
        before,
        "the file is byte-identical after the whole journey"
    );
}

/// US-4/S3: the `--json` lane is exactly one typed line — the global
/// flag parses through the real clap surface (the verb itself carries
/// no flags), and every row carries the four typed fields.
#[tokio::test]
async fn us4_s3_facts_json_is_one_typed_line() {
    let _env = taskboard_env_lock();
    let dir = tempdir();
    let (_config, config_path) = disk_config(dir.path(), "us4s3.db");

    let cli =
        Cli::try_parse_from(["taskboard", "--json", "config", "facts"]).expect("the argv parses");
    assert!(cli.json, "the global --json flag parses");
    assert!(
        matches!(
            cli.command,
            Some(Command::Config {
                cmd: ConfigCmd::Facts
            })
        ),
        "the verb is the flag-less facts subcommand"
    );

    // The machine lane (main folds `io.json = cli.json` on before the
    // dispatch the helper drives); the one-line contract is asserted
    // by `one_json_line` itself.
    let (code, out, err) = run_facts(&config_path).await;
    assert_eq!(code, 0, "the facts read is a success shape");

    let projection = one_json_line(&out);
    for row in projection["facts"].as_array().expect("facts is an array") {
        assert!(row["key"].is_string(), "the dotted key is typed");
        assert!(row["value"].is_string(), "the display value is typed");
        assert!(row["apply"].is_string(), "the apply badge is typed");
        assert!(row["env_locked"].is_boolean(), "the env flag is typed");
    }
    assert!(
        err.is_empty(),
        "a successful read writes nothing to the error lane"
    );
}

/// The secret-free proof (by construction): over a config whose
/// `[web] token` is set — a value a naive print would echo — the
/// payload stays the producer's own secret-free rows: the exact
/// inventory key set and the `web.token` row the presence word.
#[tokio::test]
async fn us4_s4_facts_are_secret_free_by_construction() {
    let _env = taskboard_env_lock();
    let dir = tempdir();
    let (_config, config_path) = disk_config(dir.path(), "us4s4.db");
    append_toml(
        &config_path,
        "[web]\ntoken = 'probe-token-material-0123456789abcdef'\n",
    );

    let (code, out, _err) = run_facts(&config_path).await;
    assert_eq!(code, 0, "the facts read is a success shape");
    let projection = facts_of(&out);

    assert_exact_inventory(&projection);
    assert_eq!(
        row_of(&projection, "web.token")["value"],
        "true",
        "the one secret-adjacent key renders presence only"
    );
}

/// The print posture: a config that decodes but fails validation still
/// exits 0 — `valid: false` plus the typed `invalid_kind` discriminant
/// ride the payload and the rows are still present.
#[tokio::test]
async fn us4_s5_decodes_but_invalid_config_still_exits_zero() {
    let _env = taskboard_env_lock();
    let dir = tempdir();
    let (_config, config_path) = disk_config(dir.path(), "us4s5.db");
    // The toml parses; the zero timeout is below the `[sync]` duration
    // predicate, so `validate` refuses the decoded config.
    append_toml(&config_path, "[sync]\nhttp_connect_timeout_secs = 0\n");

    let (code, out, err) = run_facts(&config_path).await;
    assert_eq!(code, 0, "the decodes-but-invalid leg is not a refusal");
    let projection = facts_of(&out);
    assert_eq!(projection["valid"], false, "the validity verdict is false");
    assert!(
        projection["invalid_kind"].is_string(),
        "the typed invalid-kind discriminant rides the payload"
    );
    assert_eq!(
        projection["facts"]
            .as_array()
            .expect("facts is an array")
            .len(),
        INVENTORY_KEYS.len(),
        "the rows are still present"
    );
    assert!(err.is_empty(), "no error envelope on the exit-0 leg");
}

/// The one typed refusal: an undecodable config file exits 1 with the
/// config-decode error class and carries no stdout payload.
#[tokio::test]
async fn us4_s6_undecodable_config_refuses_typed() {
    let _env = taskboard_env_lock();
    let dir = tempdir();
    let (_config, config_path) = disk_config(dir.path(), "us4s6.db");
    std::fs::write(&config_path, "not [valid toml").expect("the garbage config written");

    let (code, out, err) = run_facts(&config_path).await;
    assert_eq!(code, 1, "the undecodable config refuses");
    let envelope = error_envelope(&err);
    assert_eq!(
        envelope["error"]["kind"], "decode",
        "the typed config-decode class"
    );
    assert!(
        out.is_empty(),
        "the refusal carries no payload on the stdout lane"
    );
}

/// The Local-lane pin (the integration-side twin of the route unit
/// row): `config facts` rides Local with print/path — the
/// file-authoritative diagnostics never relay to a daemon.
#[test]
fn us4_s7_facts_pins_the_local_lane() {
    assert_eq!(
        route_for_ipc(&Command::Config {
            cmd: ConfigCmd::Facts,
        }),
        IpcRoute::Local,
        "the file-authoritative diagnostic stays local"
    );
}
