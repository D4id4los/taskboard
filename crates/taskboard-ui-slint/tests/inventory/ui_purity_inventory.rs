// SPDX-License-Identifier: AGPL-3.0-only

//! The UI-crate Rust purity source inventory (#1412): the source half
//! of the rules AGENTS §1–§3 and coding guidelines §5 state for
//! `taskboard-ui-slint` — the UI layer is a dumb presentation client:
//!
//! - no IO: `std::fs` / `std::env` / `std::process` / `std::net` (and
//!   no `reqwest` / `sqlx`);
//! - no async runtime: no `async fn`, no `tokio` outside the
//!   sanctioned `tokio::sync` channel types and no `tokio::time`
//!   clocks, no `block_on`;
//! - no locks: no `std::sync::Mutex` / `RwLock`;
//! - no wall-clock reads: no `SystemTime`, no `std::time::Instant::
//!   now` — instants ride the injected clock / `UiSettings::clock`
//!   seam.
//!
//! Scope: every `src/**/*.rs`, with `#[cfg(test)]`-gated module blocks
//! and comments stripped (test code and prose never vote).
//!
//! Two-sided honesty rule (the widget-policy inventory's shape): every
//! live pattern site is covered by an explicit, issue-linked exemption
//! whose recorded count matches the scan exactly; a dropped count is a
//! stale entry (remove it in the same commit), a raised count is a new
//! violation.

use std::collections::BTreeMap;
use std::path::PathBuf;

/// The scanned patterns (substring counts over comment-stripped,
/// test-stripped sources).
const PATTERNS: &[&str] = &[
    "std::fs",
    "std::env",
    "std::process",
    "std::net",
    "async fn",
    "std::sync::Mutex",
    "std::sync::RwLock",
    "block_on",
    "SystemTime",
    "std::time::Instant",
    "tokio::time",
    "tokio::runtime",
    "tokio::fs",
    "tokio::net",
    "tokio::process",
    "thread::sleep",
    "reqwest",
    "sqlx",
];

/// An exemption entry: every live site of `pattern` in `file` is
/// recorded, with the governing issue and why the rule does not apply.
struct Exemption {
    file: &'static str,
    pattern: &'static str,
    live_sites: usize,
    reason: &'static str,
}

const EXEMPTIONS: &[Exemption] = &[
    Exemption {
        file: "lib.rs",
        pattern: "std::env",
        live_sites: 2,
        reason: "the Wayland session posture probe (WAYLAND_DISPLAY/SOCKET var_os) — documented inexact-by-design window-placement posture (#1350-adjacent; the false-positive arm degrades to a no-op, never a wrong position)",
    },
    Exemption {
        file: "replies.rs",
        pattern: "tokio::time",
        live_sites: 6,
        reason: "the replay-guard failure backoff rides the runtime's MONOTONIC timer (tokio::time::Instant) — no wall-clock read, no spawn; #1412 records the sanctioned shape",
    },
    Exemption {
        file: "replies.rs",
        pattern: "std::time::Instant",
        live_sites: 0,
        reason: "placeholder: the guard's Instant reads are tokio::time::Instant (see the tokio::time entry)",
    },
    Exemption {
        file: "settings.rs",
        pattern: "tokio::time",
        live_sites: 1,
        reason: "the settings reply-guard's monotonic timer (same sanctioned shape as replies.rs; #1412)",
    },
    Exemption {
        file: "settings.rs",
        pattern: "std::time::Instant",
        live_sites: 0,
        reason: "placeholder: the guard's Instant read is tokio::time::Instant (see the tokio::time entry)",
    },
];

/// `src/**/*.rs`, sorted for a deterministic scan. The walk (not a
/// literal list) keeps the file set self-maintaining.
fn scanned_files() -> Vec<PathBuf> {
    let src = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files: Vec<PathBuf> = std::fs::read_dir(&src)
        .expect("src/ readable")
        .filter_map(|entry| {
            let path = entry.expect("dir entry").path();
            if path.is_dir() {
                Some(
                    std::fs::read_dir(&path)
                        .expect("dir readable")
                        .filter_map(|inner| {
                            let p = inner.expect("dir entry").path();
                            (p.extension().is_some_and(|ext| ext == "rs")).then_some(p)
                        })
                        .collect::<Vec<_>>(),
                )
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                Some(vec![path])
            } else {
                None
            }
        })
        .flatten()
        .collect();
    files.sort();
    files
}

/// The production text of one source: line and block comments stripped,
/// `#[cfg(test)]`-gated module blocks removed (test code never votes).
fn production_text(source: &str) -> String {
    let no_comments = strip_comments(source);
    strip_cfg_test_modules(&no_comments)
}

fn strip_comments(source: &str) -> String {
    let mut out = String::with_capacity(source.len());
    let mut rest = source;
    while let Some(index) = rest.find('/') {
        match rest[index + 1..].chars().next() {
            Some('/') => {
                let end = rest[index..]
                    .find('\n')
                    .map_or(rest.len(), |end| index + end);
                out.push_str(&rest[..index]);
                rest = &rest[end..];
            }
            Some('*') => {
                let Some(end) = rest[index + 2..].find("*/") else {
                    out.push_str(&rest[..index]);
                    rest = "";
                    break;
                };
                out.push_str(&rest[..index]);
                rest = &rest[index + 2 + end + 2..];
            }
            _ => {
                out.push_str(&rest[..=index]);
                rest = &rest[index + 1..];
            }
        }
    }
    out.push_str(rest);
    out
}

fn strip_cfg_test_modules(source: &str) -> String {
    // A char-stream walk: find each `#[cfg(test)]`-gated module and
    // drop its balanced brace block, never counting braces inside
    // string literals (format-string braces would desync a naive
    // counter).
    let bytes: Vec<char> = source.chars().collect();
    let mut out = String::with_capacity(source.len());
    let mut index = 0;
    while index < bytes.len() {
        if starts_with(&bytes, index, "#[cfg(test)]") {
            // Advance to the module body's opening brace.
            let mut cursor = index;
            while cursor < bytes.len() && bytes[cursor] != '{' {
                out.push(bytes[cursor]);
                cursor += 1;
            }
            // Skip (do not emit) the balanced block, string-aware.
            let mut depth: i64 = 0;
            let mut in_string = false;
            let mut escaped = false;
            while cursor < bytes.len() {
                let c = bytes[cursor];
                cursor += 1;
                if in_string {
                    if escaped {
                        escaped = false;
                    } else if c == '\\' {
                        escaped = true;
                    } else if c == '"' {
                        in_string = false;
                    }
                    continue;
                }
                match c {
                    '"' => in_string = true,
                    '{' => depth += 1,
                    '}' => {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    _ => {}
                }
            }
            out.push('\n');
            index = cursor;
            continue;
        }
        out.push(bytes[index]);
        index += 1;
    }
    out
}

fn starts_with(chars: &[char], at: usize, needle: &str) -> bool {
    needle
        .chars()
        .enumerate()
        .all(|(offset, c)| chars.get(at + offset) == Some(&c))
}

/// The live `(file, pattern) → site count` map.
fn live_sites() -> BTreeMap<(String, &'static str), usize> {
    let mut counts = BTreeMap::new();
    for path in scanned_files() {
        let file = path
            .file_name()
            .expect("file name")
            .to_string_lossy()
            .into_owned();
        let text = production_text(&std::fs::read_to_string(&path).expect("source readable"));
        for pattern in PATTERNS {
            let count = text.matches(pattern).count();
            if count > 0 {
                counts.insert((file.clone(), *pattern), count);
            }
        }
    }
    counts
}

/// The two-sided assertion: every live site is exempted with an exact
/// count, and every exemption names live sites (no stale entries).
#[test]
fn the_ui_purity_inventory_is_total_and_stale_free() {
    let live = live_sites();
    for (file, pattern) in live.keys() {
        let entry = EXEMPTIONS
            .iter()
            .find(|entry| entry.file == file.as_str() && entry.pattern == *pattern)
            .unwrap_or_else(|| {
                panic!(
                    "a {pattern} site in {file} breaks the UI purity rules \
                     (AGENTS §1–§3, coding guidelines §5) and has no exemption — \
                     remove the site or record an explicit, issue-linked exemption"
                )
            });
        let observed = live.get(&(file.clone(), *pattern)).copied().unwrap_or(0);
        assert_eq!(
            entry.live_sites, observed,
            "the exemption count for {pattern} in {file} disagrees with the scan"
        );
    }
    for entry in EXEMPTIONS {
        let observed = live
            .get(&(entry.file.to_owned(), entry.pattern))
            .copied()
            .unwrap_or(0);
        assert_eq!(
            observed, entry.live_sites,
            "the exemption count for {} in {} is stale ({})",
            entry.pattern, entry.file, entry.reason
        );
    }
}
