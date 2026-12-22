// SPDX-License-Identifier: MIT OR Apache-2.0

//! The workspace sleep-source guard (#2225 chunk 1): the one home of
//! the workspace's sleep-source inventory. It scans a registered file
//! set — four test roots walked recursively plus three named `src`
//! files — counts, per file, occurrences of the two sleep-needle
//! families (the async runtime's timer sleep and the std thread's
//! blocking sleep) over comment-stripped text, and asserts the
//! registered row table exactly.
//!
//! Two-sided honesty: an unregistered site fails (a file absent from
//! the rows defaults to required-count 0, so a brand-new test file
//! carrying a sleep REDs the guard), a stale row fails (the row and
//! its reason leave in the same commit that removed the sites), and a
//! raised count fails (a new sleep needs its own reason-backed row in
//! the same commit). All violations are collected into one panic so a
//! failing run lists every finding, not just the first.
//!
//! Counting posture: comments are stripped (line and block, nesting
//! and string aware) so a prose mention can never register a site;
//! string literals count (the scanned set carries zero string-literal
//! needle occurrences today — any future one lands as a row, never as
//! a silent pass). There is no `#[cfg(test)]` stripping anywhere: the
//! walked files are entirely test code, and the three named `src`
//! files are counted raw because their cfg(test) modules' sleeps must
//! be driven to zero too. Production sleeps outside those three files
//! are out of scope — the ban governs tests; the actors' timers and
//! backoff curves are production behaviour.
//!
//! The needles are `concat!`-built and the rows key the needle
//! families by name because this file sits inside its own walked set:
//! the guard's source must never carry a matchable literal. Its
//! comments never spell the needles either (belt and braces — comments
//! are stripped before counting anyway).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The async-runtime sleep needle. `concat!` keeps the literal out of
/// this file's own source — the guard scans a set containing itself.
const TOKIO_SLEEP: &str = concat!("tokio::time", "::sleep");

/// The std-thread sleep needle: matches the full-path `std::` spelling
/// once per site, and a bare imported spelling at no extra cost.
const THREAD_SLEEP: &str = concat!("thread", "::sleep");

/// The counted needle families: row key → needle text.
const NEEDLES: &[(&str, &str)] = &[("tokio", TOKIO_SLEEP), ("thread", THREAD_SLEEP)];

/// A row: `(scan-key, needle-family key, required count)`. Single-line
/// tuples on purpose — the Sonar duplication gate normalizes string
/// literals, so a verbose struct table reads as one huge duplicated
/// token run; the per-row reasons are the prose above `ROWS`.
type Row = (&'static str, &'static str, usize);

/// Every registered row; the tree must carry exactly each count. One
/// reason line per row, in row order — a row names the chunk that
/// migrates its sites (the row leaves in that chunk's commit) or the
/// registered-forever reason.
///
///   `app/src/bootstrap.rs` tokio 5 — connector module-test waits (cfg(test)); chunk 3 → zero
///   `app/src/commands/sync.rs` tokio 1 — publish-spam cadence loop (cfg(test)); chunk 2 (I2) → zero
///   `app/tests/cli/cli_ipc.rs` tokio 3 — daemon/successor exit waits; chunk 4 (I3)
///   `app/tests/cli/cli_lock.rs` tokio 1 — child-exit wait; chunk 4 rewrites (I3), row leaves there
///   `app/tests/cli/cli_reminders.rs` tokio 2 — sink poll + quiet window; chunk 4 (I3/I4)
///   `app/tests/cli/cli_tty.rs` thread 3 — the flock+socket polls chunk 4 (I4); the signal-pacing gap registered forever
///   `app/tests/common/mod.rs` tokio 2 — the Server(500) backoff registered forever (protects the live Deck; nothing observable signals recovery); the registered process-tier poll helper's yield (I4)
///   `app/tests/core/daemon_signals.rs` thread 4 — the exit+negative waits chunk 4 (I3); the pacing gap registered forever
///   `app/tests/it_cli.rs` thread 1 — the socket-existence poll helper; chunk 4 (I4)
///   `app/tests/it_cli.rs` tokio 1 — done-state read-back poll; chunk 4 (I4)
///   `app/tests/it_docker.rs` tokio 5 — live-tier polls; chunk 5 (I1/I4)
///   `app/tests/services/files_sync_convergence.rs` tokio 5 — paused-clock waits; chunk 2 (I2) → zero
///   `app/tests/services/ipc.rs` tokio 1 — boot-settle poll; chunk 5 (I4)
///   `app/tests/services/web_dashboard.rs` tokio 1 — port-close poll; chunk 5 (I4)
///   `state/tests/common/mod.rs` tokio 1 — the suite-wide eventually helper's yield; chunk 1 (this dispatch) migrates it to advance and drops this row in this chunk's next commit
///   `state/tests/snapshots.rs` tokio 7 — paused-clock waits; chunk 1 (this dispatch) migrates to advance and drops this row in this chunk's next commit
///   `state/tests/suite/engine.rs` tokio 7 — paused-clock waits; chunk 1 (this dispatch) migrates to advance and drops this row in this chunk's next commit
///   `storage-sqlite/src/connect.rs` tokio 1 — pool-size probe (cfg(test), mutant-world); chunk 3 (`yield_now`) → zero
///   `sync-files-nextcloud/tests/common/mod.rs` tokio 1 — the backoff registered forever
///   `sync-nextcloud/tests/common/mod.rs` tokio 3 — two chunk-6 polls; the backoff registered forever
///   `sync-nextcloud/tests/common/sync_pair.rs` tokio 1 — the eventually helper; chunk 6 (I1) → zero
///   `sync-nextcloud/tests/it_docker.rs` tokio 6 — server read-back polls; chunk 6 (I4) → zero
const ROWS: &[Row] = &[
    ("app/src/bootstrap.rs", "tokio", 5),
    ("app/src/commands/sync.rs", "tokio", 1),
    ("app/tests/cli/cli_ipc.rs", "tokio", 3),
    ("app/tests/cli/cli_lock.rs", "tokio", 1),
    ("app/tests/cli/cli_reminders.rs", "tokio", 2),
    ("app/tests/cli/cli_tty.rs", "thread", 3),
    ("app/tests/common/mod.rs", "tokio", 2),
    ("app/tests/core/daemon_signals.rs", "thread", 4),
    ("app/tests/it_cli.rs", "thread", 1),
    ("app/tests/it_cli.rs", "tokio", 1),
    ("app/tests/it_docker.rs", "tokio", 5),
    ("app/tests/services/files_sync_convergence.rs", "tokio", 5),
    ("app/tests/services/ipc.rs", "tokio", 1),
    ("app/tests/services/web_dashboard.rs", "tokio", 1),
    ("state/tests/common/mod.rs", "tokio", 1),
    ("state/tests/snapshots.rs", "tokio", 7),
    ("state/tests/suite/engine.rs", "tokio", 7),
    ("storage-sqlite/src/connect.rs", "tokio", 1),
    ("sync-files-nextcloud/tests/common/mod.rs", "tokio", 1),
    ("sync-nextcloud/tests/common/mod.rs", "tokio", 3),
    ("sync-nextcloud/tests/common/sync_pair.rs", "tokio", 1),
    ("sync-nextcloud/tests/it_docker.rs", "tokio", 6),
];

/// The workspace root, seen from this crate's manifest.
fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The scanned file set, sorted for a deterministic scan: the four
/// test roots walked recursively (`.rs` files only — snapshot, config
/// and fixture files carry no code) plus the three named `src` files.
/// The set must stay a walk, never a literal list: a file absent from
/// `ROWS` requires zero sites, so a brand-new test file carrying a
/// sleep REDs the guard on its own.
fn scan_targets() -> Vec<PathBuf> {
    let root = workspace_root();
    let test_roots = [
        "crates/taskboard-state/tests",
        "crates/taskboard-app/tests",
        "crates/taskboard-sync-nextcloud/tests",
        "crates/taskboard-sync-files-nextcloud/tests",
    ];
    let named_files = [
        "crates/taskboard-app/src/bootstrap.rs",
        "crates/taskboard-app/src/commands/sync.rs",
        "crates/taskboard-storage-sqlite/src/connect.rs",
    ];
    let mut files = Vec::new();
    for dir in test_roots {
        walk_dir(&root.join(dir), &mut files);
    }
    for file in named_files {
        let path = root.join(file);
        assert!(path.is_file(), "named scan target missing: {file}");
        files.push(path);
    }
    files.sort();
    files
}

/// Recursive depth-first walk collecting `.rs` file paths.
fn walk_dir(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("scan root readable") {
        let path = entry.expect("dir entry readable").path();
        if path.is_dir() {
            walk_dir(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

/// Strips line and block comments from `source`, lexing the rest so a
/// quote inside a comment and a comment-like run inside a string can
/// never flip the state: ordinary strings (escape-aware, raw newlines
/// included), raw strings (any hash count, byte-prefixed included) and
/// char literals pass through verbatim; each stripped comment
/// collapses to one space so removing it can never join two tokens
/// into a counted run. Block comments nest; a `'` that does not close
/// adjacently is a lifetime, not a literal, and passes through.
fn without_comments(source: &str) -> String {
    let chars: Vec<char> = source.chars().collect();
    let mut out = String::with_capacity(source.len());
    let mut at = 0;
    while at < chars.len() {
        let rest = &chars[at..];
        if has_prefix(rest, "//") {
            while at < chars.len() && chars[at] != '\n' {
                at += 1;
            }
            out.push(' ');
        } else if has_prefix(rest, "/*") {
            let mut depth = 1usize;
            at += 2;
            while at < chars.len() && depth > 0 {
                if has_prefix(&chars[at..], "/*") {
                    depth += 1;
                    at += 2;
                } else if has_prefix(&chars[at..], "*/") {
                    depth -= 1;
                    at += 2;
                } else {
                    at += 1;
                }
            }
            out.push(' ');
        } else if let Some(len) = literal_len(rest) {
            out.extend(rest[..len].iter());
            at += len;
        } else {
            out.push(chars[at]);
            at += 1;
        }
    }
    out
}

fn has_prefix(chars: &[char], prefix: &str) -> bool {
    prefix
        .chars()
        .enumerate()
        .all(|(offset, c)| chars.get(offset) == Some(&c))
}

/// The char length of the string-ish literal starting at `chars` — an
/// ordinary (possibly byte-prefixed) string, a raw string of any hash
/// count, or a char literal — or `None` when `chars` does not start
/// one (including the lifetime case for `'`, and a raw identifier
/// `r#name`, which is not a raw string).
fn literal_len(chars: &[char]) -> Option<usize> {
    let mut start = 0;
    if chars.first() == Some(&'b') {
        start += 1;
    }
    match chars.get(start) {
        Some('"') => {
            let mut at = start + 1;
            while at < chars.len() {
                match chars[at] {
                    '\\' => at += 2,
                    '"' => return Some(at + 1),
                    _ => at += 1,
                }
            }
            None
        }
        Some('r') => {
            let hashes = chars[start + 1..].iter().take_while(|c| **c == '#').count();
            if chars.get(start + 1 + hashes) != Some(&'"') {
                return None;
            }
            let mut at = start + 2 + hashes;
            while at < chars.len() {
                if chars[at] == '"'
                    && chars[at + 1..].len() >= hashes
                    && chars[at + 1..at + 1 + hashes].iter().all(|c| *c == '#')
                {
                    return Some(at + 1 + hashes);
                }
                at += 1;
            }
            None
        }
        Some('\'') => {
            let closing = if chars.get(start + 1) == Some(&'\\') {
                start + 3
            } else {
                start + 2
            };
            (chars.get(closing) == Some(&'\'')).then_some(closing + 1)
        }
        _ => None,
    }
}

/// The live `(scan-key, needle-family key) → site count` map; a file
/// with zero occurrences is absent.
fn live_counts() -> BTreeMap<(String, &'static str), usize> {
    let root = workspace_root();
    let mut counts = BTreeMap::new();
    for path in scan_targets() {
        let key = scan_key(&path, &root);
        let source = std::fs::read_to_string(&path).expect("scanned file readable");
        let text = without_comments(&source);
        for (family, needle) in NEEDLES {
            let count = text.matches(needle).count();
            if count > 0 {
                counts.insert((key.clone(), *family), count);
            }
        }
    }
    counts
}

/// The scan-key for a scanned path: its workspace path with the
/// `crates/taskboard-` prefix dropped (`app/tests/…`,
/// `storage-sqlite/src/…`) — the shape the `ROWS` table and the pinned
/// messages carry. Unique per scanned file: the crate-suffix syllables
/// (`app`, `state`, `sync-nextcloud`, …) never collide.
fn scan_key(path: &Path, root: &Path) -> String {
    let rel = path
        .strip_prefix(root)
        .expect("scanned path under the workspace root")
        .to_string_lossy()
        .into_owned();
    rel.strip_prefix("crates/taskboard-")
        .expect("scanned path under crates/taskboard-")
        .to_owned()
}

/// The full needle text behind a row key, for the pinned messages.
fn needle_text(key: &str) -> &'static str {
    NEEDLES
        .iter()
        .find(|(row_key, _)| *row_key == key)
        .map(|(_, needle)| needle)
        .expect("every live-count key is a NEEDLES family key")
}

/// The two-sided assertion: every live (file, needle) count matches
/// its row exactly, every file without a row is at zero, and every row
/// names live sites. Violations collect into one panic.
#[test]
fn the_sleep_source_inventory_is_total_and_stale_free() {
    let live = live_counts();
    let mut violations = Vec::new();
    // Leg 1 — every live count is covered exactly; no row means zero.
    for ((path, key), &count) in &live {
        let needle = needle_text(key);
        match ROWS
            .iter()
            .find(|row| row.0 == path.as_str() && row.1 == *key)
        {
            None => violations.push(format!(
                "unregistered: {count} {needle} site(s) in {path} — no registered row \
                 covers this; remove the sleep or land a reason-backed row in the same commit",
            )),
            Some(row) if row.2 < count => violations.push(format!(
                "raised: {path} [{needle}] registered {}, tree has {} — a new sleep needs \
                 its own reason-backed row (this is how new violations surface)",
                row.2, count,
            )),
            Some(row) if row.2 > count => violations.push(format!(
                "stale: {path} [{needle}] registered {}, tree has {} — the row (and its \
                 reason) must leave in the same commit that removed the sites",
                row.2, count,
            )),
            Some(_) => {}
        }
    }
    // Leg 2 — every row names live sites: a row whose sites are all
    // gone is stale even though no live entry points at it any more.
    for row in ROWS {
        let observed = live.get(&(row.0.to_owned(), row.1)).copied();
        if observed.is_none() {
            violations.push(format!(
                "stale: {} [{}] registered {}, tree has 0 — the row (and its reason) \
                 must leave in the same commit that removed the sites",
                row.0,
                needle_text(row.1),
                row.2,
            ));
        }
    }
    assert!(
        violations.is_empty(),
        "the sleep-source inventory disagrees with the tree — {} violation(s):\n{}",
        violations.len(),
        violations.join("\n"),
    );
}
