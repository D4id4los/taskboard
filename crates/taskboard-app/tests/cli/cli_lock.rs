// SPDX-License-Identifier: AGPL-3.0-only
//! K3: the cross-process, hermetic instance-lock test — the *real*
//! binary holds the lock (`daemon` against an unreachable server: it
//! boots fine offline), a second core boot fails with the typed
//! `instance-locked` error, and the lock is released when the holder
//! dies. (Since WI-5's daemon IPC, CLI core verbs route over the
//! daemon's socket instead of contending for the lock; the contending
//! second boot is therefore a second `daemon` — the run arm never
//! routes.)

use std::time::{Duration, Instant};

use crate::common;

use common::{binary_command, spawn_daemon, tempdir, wait_until, write_test_config};

fn read_to_string(bytes: Vec<u8>) -> String {
    String::from_utf8(bytes).expect("utf8")
}

#[tokio::test]
async fn k3_daemon_holds_the_lock_across_processes() {
    let dir = tempdir();
    let config = dir.path().join("taskboard.toml");
    // Unreachable server: the daemon boots fine offline (the boot cycle
    // fails, local data serves) and then waits for its signal.
    write_test_config(&config, Some("http://127.0.0.1:9"), Some("alice")).expect("write config");
    let db = dir.path().join("taskboard.db");

    // The offline read after the holder dies needs a live board to
    // answer (chunk-1 D5: the zero-board `tasks list` is the typed
    // no-board refusal); the seed boots one-shot before the daemon
    // ever takes the lock, on the same offline posture.
    let seeded = binary_command()
        .args([
            "--config",
            config.to_str().unwrap(),
            "--json",
            "boards",
            "create",
            "probe",
        ])
        .env("TASKBOARD_APP_PASSWORD", "pw")
        .output()
        .expect("seed boards create boots");
    assert_eq!(
        seeded.status.code(),
        Some(0),
        "{}",
        read_to_string(seeded.stderr)
    );

    let mut daemon = spawn_daemon(&config, Some("pw"));
    // The acquisition gate is the OS flock, never the sidecar file:
    // the seed's one-shot boot above left `<db>.lock` on disk (the
    // sidecar persists across holders — created without truncation,
    // never unlinked), so a file gate reads true before the daemon
    // even spawns. A file-true gate races the second daemon below
    // into the lock; the winner serves forever and the test wedges
    // (#1871). `lock_is_held` reads the flock — the #886 truth — and
    // stays false until a holder takes it.
    wait_until(
        || taskboard_app::lockfile::lock_is_held(&db),
        "daemon acquired the lock",
    )
    .await;

    // Second core boot on the same database (a second `daemon`: run
    // arms never route over IPC): exit 1, typed stderr JSON.
    let locked = binary_command()
        .args(["--config", config.to_str().unwrap(), "--json", "daemon"])
        .env("TASKBOARD_APP_PASSWORD", "pw")
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("spawn tasks list");
    let output = locked.wait_with_output().expect("wait");
    assert_eq!(output.status.code(), Some(1), "locked invocation exits 1");
    let stderr = read_to_string(output.stderr);
    // The error envelope is the last line on stderr (logs precede it).
    let last = stderr
        .lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("");
    let err: serde_json::Value =
        serde_json::from_str(last).expect("stderr ends with one JSON error object");
    assert_eq!(err["error"]["kind"], "instance-locked");

    // The holder dies (SIGTERM → graceful drain → OS releases the
    // lock), and the next invocation succeeds. The one-shot `kill` is
    // a blocking process call: park it on the blocking pool.
    let pid = daemon.0.id();
    tokio::task::spawn_blocking(move || {
        std::process::Command::new("kill")
            .arg(pid.to_string())
            .status()
            .expect("send SIGTERM")
    })
    .await
    .expect("kill task joins");
    let exit_deadline = Instant::now() + Duration::from_secs(10);
    loop {
        if daemon.0.try_wait().expect("poll daemon").is_some() {
            break;
        }
        assert!(
            Instant::now() < exit_deadline,
            "daemon did not exit after SIGTERM"
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    drop(daemon);

    let free = binary_command()
        .args([
            "--config",
            config.to_str().unwrap(),
            "--json",
            "tasks",
            "list",
        ])
        .env("TASKBOARD_APP_PASSWORD", "pw")
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("spawn tasks list after release");
    let output = free.wait_with_output().expect("wait");
    assert_eq!(
        output.status.code(),
        Some(0),
        "offline tasks list succeeds after the holder died"
    );
    // The offline task list is empty but structurally valid JSON.
    let stdout = read_to_string(output.stdout);
    let payload: serde_json::Value = serde_json::from_str(stdout.trim()).expect("json payload");
    assert_eq!(payload["stacks"], serde_json::Value::Array(vec![]));
}
