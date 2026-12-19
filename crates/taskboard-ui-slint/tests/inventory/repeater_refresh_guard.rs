// SPDX-License-Identifier: AGPL-3.0-only

//! Structural guard for single-pass refresh coalescing (#1751):
//!
//! 1. Every `window.on_*` / `window.global::<…>().on_*` callback install
//!    under `src/adapter/` must either go through `install_seam!` (which
//!    wraps mutable window-bearing callbacks in `begin_refresh_batch` /
//!    `end_refresh_batch`) or appear in the explicit two-sided allowlist
//!    below.
//! 2. `install_seam!`, `Adapter::intercept`, `Adapter::route`,
//!    `Adapter::apply_effect`, `Adapter::interpret`, and
//!    `timers::start_repaint_driver` keep their refresh-batch brackets,
//!    and `end_refresh_batch` keeps the runtime `turn_derive_passes <= 1`
//!    assertion.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Raw `.on_*` callback installs under `src/adapter/` that intentionally
/// do not go through `install_seam!`, each paired with the exact count
/// expected in its module:
/// - `mod.rs`: `window.on_intercept_key(` delegates straight into
///   batched `Adapter::intercept`.
/// - `seams/timer.rs`: `window.on_timer_setter_commit_requested(` invokes
///   `window.invoke_timers_create_accepted` outside the borrow (which is
///   itself installed via `install_seam!`).
/// - `seams/tracking.rs`: the 4 loop-installed single-refresh time
///   field handlers (`start`/`end` × `stepped`/`picked`).
/// - `seams/today.rs`: `TodayClipFacts::on_section_height` — pure
///   witness function with no `Adapter` borrow.
/// - `seams/alarm_window.rs` (Decision 26.5, #1893): the alarm
///   window's Done/Mute appliers — the lazily mounted SECOND window's
///   callbacks over the shared rows cell; they dispatch exactly one
///   engine command and touch no UI state (the window-local seam
///   precedent: `lib.rs::install_alarm_callbacks`' own installs are
///   outside this tree entirely).
const UNBATCHED_CALLBACK_ALLOWLIST: &[(&str, &str)] = &[
    ("mod.rs", "window.on_intercept_key("),
    ("seams/alarm_window.rs", "window.on_alarm_row_done("),
    ("seams/alarm_window.rs", "window.on_alarm_row_mute("),
    ("seams/timer.rs", "window.on_timer_setter_commit_requested("),
    ("seams/tracking.rs", "window.on_track_form_start_stepped("),
    ("seams/tracking.rs", "window.on_track_form_start_picked("),
    ("seams/tracking.rs", "window.on_track_form_end_stepped("),
    ("seams/tracking.rs", "window.on_track_form_end_picked("),
    (
        "seams/today.rs",
        "window.global::<crate::TodayClipFacts>().on_section_height(",
    ),
];

fn adapter_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src/adapter")
}

fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<_> = fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("read_dir {}: {e}", dir.display()))
        .map(|entry| entry.expect("dir entry").path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            collect_rs_files(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            out.push(path);
        }
    }
}

/// Strips inline `//` comments and string literals from a single Rust
/// source line so doc comments and string constants never trigger false
/// positives when scanning for `.on_` callback installs.
fn code_prefix(line: &str) -> &str {
    let trimmed = line.trim_start();
    if trimmed.starts_with("//") {
        return "";
    }
    trimmed.split("//").next().unwrap_or("")
}

/// Side 1 & Side 2: every non-`install_seam!` callback registration
/// (`window.on_*` or `window.global::<…>().on_*`) in `src/adapter/` must
/// be accounted for in `UNBATCHED_CALLBACK_ALLOWLIST`, and every
/// allowlist entry must still exist in source.
#[test]
fn every_adapter_window_callback_is_batched_or_allowlisted() {
    let root = adapter_root();
    let mut files = Vec::new();
    collect_rs_files(&root, &mut files);
    assert!(
        !files.is_empty(),
        "adapter directory must contain source files"
    );

    let mut allowlist_hits: BTreeMap<(&str, &str), usize> = UNBATCHED_CALLBACK_ALLOWLIST
        .iter()
        .map(|&entry| (entry, 0))
        .collect();
    let mut unlisted: Vec<String> = Vec::new();

    for path in files {
        let rel = path
            .strip_prefix(&root)
            .expect("under adapter root")
            .to_string_lossy()
            .replace('\\', "/");
        if rel == "tests.rs" {
            continue;
        }
        let source =
            fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
        for (line_no, raw_line) in source.lines().enumerate() {
            let line = code_prefix(raw_line);
            if line.is_empty() || line.contains("install_seam!") {
                continue;
            }
            let is_window_callback = line.contains("window.on_")
                || (line.contains("window.global") && line.contains(").on_"));
            if !is_window_callback {
                continue;
            }
            if let Some(&entry) = UNBATCHED_CALLBACK_ALLOWLIST
                .iter()
                .find(|(file, needle)| *file == rel && line.contains(needle))
            {
                *allowlist_hits.entry(entry).or_insert(0) += 1;
            } else {
                unlisted.push(format!("{rel}:{}: {}", line_no + 1, line.trim()));
            }
        }
    }

    assert!(
        unlisted.is_empty(),
        "unbatched window callback install(s) outside install_seam! found — \
         wire through install_seam! (or justify in UNBATCHED_CALLBACK_ALLOWLIST):\n{}",
        unlisted.join("\n")
    );

    let missing: Vec<_> = allowlist_hits
        .into_iter()
        .filter(|(_, count)| *count != 1)
        .collect();
    assert!(
        missing.is_empty(),
        "stale or duplicated UNBATCHED_CALLBACK_ALLOWLIST entries: {missing:?}"
    );
}

/// Structural contract pin (#1751): `install_seam!` brackets all three
/// mutable window-bearing arms in `begin_refresh_batch` /
/// `end_refresh_batch`, the turn entry points (`intercept`, `route`,
/// `apply_effect`, `interpret`, `start_repaint_driver`) hold batch
/// brackets, and `end_refresh_batch` retains the runtime
/// `turn_derive_passes <= 1` assertion.
#[test]
fn refresh_batch_brackets_and_runtime_guard_are_present() {
    let mod_rs = include_str!("../../src/adapter/mod.rs");
    let macro_start = mod_rs
        .find("macro_rules! install_seam")
        .expect("install_seam! macro exists in src/adapter/mod.rs");
    let macro_end = mod_rs[macro_start..]
        .find("pub(crate) use install_seam;")
        .expect("install_seam! macro export exists");
    let macro_body = &mod_rs[macro_start..macro_start + macro_end];
    assert_eq!(
        macro_body.matches("begin_refresh_batch()").count(),
        3,
        "all three mutable window-bearing install_seam! arms must call begin_refresh_batch()"
    );
    assert_eq!(
        macro_body.matches("end_refresh_batch(").count(),
        3,
        "all three mutable window-bearing install_seam! arms must call end_refresh_batch()"
    );

    let refresh_rs = include_str!("../../src/adapter/refresh.rs");
    assert!(
        refresh_rs.contains("self.turn_derive_passes <= 1"),
        "end_refresh_batch must keep the runtime turn_derive_passes <= 1 guard"
    );

    for (name, src) in [
        (
            "src/adapter/sync.rs",
            include_str!("../../src/adapter/sync.rs"),
        ),
        (
            "src/adapter/effects.rs",
            include_str!("../../src/adapter/effects.rs"),
        ),
        (
            "src/adapter/interpret.rs",
            include_str!("../../src/adapter/interpret.rs"),
        ),
        ("src/timers.rs", include_str!("../../src/timers.rs")),
    ] {
        assert!(
            src.contains("begin_refresh_batch()"),
            "{name} must open a refresh batch"
        );
        assert!(
            src.contains("end_refresh_batch("),
            "{name} must close its refresh batch"
        );
    }
}
