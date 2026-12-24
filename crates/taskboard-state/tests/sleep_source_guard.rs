// SPDX-License-Identifier: MIT OR Apache-2.0

//! The workspace sleep-source guard (#2225 chunk 1): the one home of
//! the workspace's sleep-source inventory. It scans a registered file
//! set — seven test roots walked recursively (one of them,
//! `sync-files/tests`, registered ahead of its first file: an absent
//! root scans empty) plus three named `src`
//! files — counts, per file, occurrences of the two sleep-needle
//! families (the async runtime's timer sleep and the std thread's
//! blocking sleep) and of brace-grouped sleep imports (the grouped
//! family, a tokenising scan) over comment-stripped text, and asserts
//! the registered row table exactly.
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
//! The grouped family (#2261) closes the brace-grouped hole: no
//! contiguous substring can match a braced import (`use
//! tokio::time::{sleep};` and every sibling spelling — group attached
//! at `tokio::`, aliased, nested — evades every bounded needle set),
//! so the scan tokenises use-items (each standalone `use` keyword up
//! to its `;`) and counts standalone `sleep` words per item,
//! excluding items a substring needle already counted. Its documented
//! leniencies, all in the safe direction (a counted site lands as a
//! row, never a silent pass; measured zero of all today): a string
//! literal carrying a full use-item spelling phantom-extracts and
//! counts; a path segment named `sleep` counts (the scanner does not
//! resolve paths); a raw identifier `r#use` starts a span.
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

/// The standalone sleep identifier the grouped family counts —
/// `concat!`-split so this file's own source never carries the ident
/// (the guard scans a set containing itself).
const SLEEP_IDENT: &str = concat!("sl", "eep");

/// The grouped family's row key. Plain on purpose: it matches no
/// needle and starts no use-item span.
const GROUPED_FAMILY: &str = "grouped";

/// The grouped family's message label for the pinned messages — the
/// noun phrase the inventory's "… site(s) in …" format completes, so
/// it must not itself end in "site". `concat!`-split so the source
/// never carries a standalone `sleep` or a standalone `use` (which
/// would start a phantom span).
const GROUPED_LABEL: &str = concat!("braced-import sl", "eep");

/// The use-item keyword, `concat!`-split for the same discipline: a
/// spelled-out keyword literal would phantom-extract in this file's
/// own source.
const USE_KEYWORD: &str = concat!("u", "se");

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
///   `storage-sqlite/src/connect.rs` tokio 1 — pool-size probe (cfg(test), mutant-world); chunk 3 (`yield_now`) → zero
///   `sync-files-nextcloud/tests/common/mod.rs` tokio 1 — the backoff registered forever
///   `sync-nextcloud/tests/common/mod.rs` tokio 3 — two chunk-6 polls; the backoff registered forever
///   `sync-nextcloud/tests/common/sync_pair.rs` tokio 1 — the eventually helper; chunk 6 (I1) → zero
///   `sync-nextcloud/tests/it_docker.rs` tokio 6 — server read-back polls; chunk 6 (I4) → zero
///   `ui-slint/tests/inventory/ui_purity_inventory.rs` thread 1 — the purity inventory's banned-pattern table entry; counted by the strings-count posture, not a live wait; registered forever (leaves only if the pattern entry leaves the table)
///   `ui-slint/tests/support/golden_manifest.rs` thread 1 — the manifest-lock contention poll (`create_new` retry, real-FS pacing on the wall clock) registered forever; no virtual clock advances real filesystem state; a rewrite belongs to a dedicated regen-hardening chunk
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
    ("storage-sqlite/src/connect.rs", "tokio", 1),
    ("sync-files-nextcloud/tests/common/mod.rs", "tokio", 1),
    ("sync-nextcloud/tests/common/mod.rs", "tokio", 3),
    ("sync-nextcloud/tests/common/sync_pair.rs", "tokio", 1),
    ("sync-nextcloud/tests/it_docker.rs", "tokio", 6),
    (
        "ui-slint/tests/inventory/ui_purity_inventory.rs",
        "thread",
        1,
    ),
    ("ui-slint/tests/support/golden_manifest.rs", "thread", 1),
];

/// The workspace root, seen from this crate's manifest.
fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The scanned file set, sorted for a deterministic scan: the seven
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
        "crates/taskboard-domain/tests",
        "crates/taskboard-storage-sqlite/tests",
        "crates/taskboard-sync-files/tests",
        "crates/taskboard-ui-slint/tests",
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

/// Recursive depth-first walk collecting `.rs` file paths. A root
/// absent from disk (`ErrorKind::NotFound`) scans empty — the one
/// registered-ahead-of-existence root — while every other read error
/// stays loud through the same `expect` as before, so an unreadable
/// root can never silently skip the scan.
fn walk_dir(dir: &Path, out: &mut Vec<PathBuf>) {
    let read = match std::fs::read_dir(dir) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return,
        other => other,
    };
    for entry in read.expect("scan root readable") {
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

/// Whether `b` continues an identifier: the ASCII word characters.
/// UTF-8 continuation bytes are never ASCII, so a byte-level check
/// cannot split a multi-byte character; a sleep word adjacent to a
/// non-ASCII letter would count — a leniency in the safe direction
/// (measured zero today).
fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// The per-item grouped rule: an item whose text contains a substring
/// needle is excluded — its own family already counted the site, and
/// counting it again would double-book one import across two rows;
/// otherwise the item contributes its count of standalone sleep words
/// (word-boundary both sides: `sleep_until`, `sleepy`, `_sleep` are
/// not the ident). A path segment named sleep counts too — the scanner
/// does not resolve paths (a leniency in the safe direction).
fn grouped_sleep_words(item: &str) -> usize {
    if NEEDLES.iter().any(|(_, needle)| item.contains(needle)) {
        return 0;
    }
    let ident = SLEEP_IDENT.as_bytes();
    let bytes = item.as_bytes();
    let mut count = 0;
    let mut at = 0;
    while at + ident.len() <= bytes.len() {
        if &bytes[at..at + ident.len()] == ident
            && (at == 0 || !is_word_byte(bytes[at - 1]))
            && (at + ident.len() == bytes.len() || !is_word_byte(bytes[at + ident.len()]))
        {
            count += 1;
            at += ident.len();
        } else {
            at += 1;
        }
    }
    count
}

/// Extracts every use-item span from `source`: each standalone keyword
/// occurrence (word-boundary both sides — `reuse`, `per_use`,
/// `use_cases` never start a span) up to the next `;`. A use-item can
/// contain no string literal and no `;` (Rust's `UseTree` grammar), so
/// the span is exact for real items; brace-depth tracking is
/// unnecessary. Two designed leniencies, both in the safe direction (a
/// counted site lands as a row, never a silent pass): a string literal
/// carrying a full use-item spelling phantom-extracts and counts, and
/// a raw identifier `r#use` starts a span.
fn use_items(source: &str) -> Vec<&str> {
    let keyword = USE_KEYWORD.as_bytes();
    let bytes = source.as_bytes();
    let mut items = Vec::new();
    let mut at = 0;
    while at + keyword.len() <= bytes.len() {
        if &bytes[at..at + keyword.len()] == keyword
            && (at == 0 || !is_word_byte(bytes[at - 1]))
            && (at + keyword.len() == bytes.len() || !is_word_byte(bytes[at + keyword.len()]))
        {
            match bytes[at..].iter().position(|&b| b == b';') {
                Some(offset) => {
                    let end = at + offset + 1;
                    items.push(&source[at..end]);
                    at = end;
                }
                None => break,
            }
        } else {
            at += 1;
        }
    }
    items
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
        let grouped: usize = use_items(&text).into_iter().map(grouped_sleep_words).sum();
        if grouped > 0 {
            counts.insert((key.clone(), GROUPED_FAMILY), grouped);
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
/// The grouped family's key returns its label — a grouped site is
/// found by tokenising, not by matching a needle.
fn needle_text(key: &str) -> &'static str {
    if key == GROUPED_FAMILY {
        return GROUPED_LABEL;
    }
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

/// The spelling matrix (#2261): every brace-grouped sleep import
/// spelling — sole position, non-first position, group attached at
/// `tokio::`, aliased, nested — carries no contiguous needle text and
/// must count under the grouped family. The double alias pins
/// word-level counting: two standalone sleep words in one item count
/// 2. The per-item fixtures carry item text only — no keyword — so
/// they need no keyword splitting.
#[test]
fn grouped_sleep_words_counts_every_brace_grouped_sleep_import() {
    let cases: &[(&str, usize)] = &[
        ("tokio::time::{sleep}", 1),
        ("tokio::{time::sleep}", 1),
        ("tokio::time::{Duration, sleep}", 1),
        ("tokio::{x, time::sleep}", 1),
        ("tokio::time::{sleep as s}", 1),
        ("std::thread::{sleep}", 1),
        ("tokio::{time::{sleep}}", 1),
        ("tokio::time::{sleep as a, sleep as b}", 2),
    ];
    for (item, expected) in cases {
        assert_eq!(grouped_sleep_words(item), *expected, "item: {item}");
    }
}

/// A plain full-path import is excluded from the grouped family: its
/// substring needle already counted the site under its own family,
/// and counting it again would double-book one import across two
/// rows. The fixtures reuse the needle consts — their values are the
/// plain spellings, and plain literals would match the needles in
/// this file's own source.
#[test]
fn grouped_sleep_words_ignores_plain_imports_counted_by_the_substring_needles() {
    assert_eq!(grouped_sleep_words(TOKIO_SLEEP), 0);
    assert_eq!(grouped_sleep_words(THREAD_SLEEP), 0);
}

/// No false positives (premise P7): the scanned set's legitimate time
/// imports (`std::time::{Duration, Instant}` shapes) carry no
/// standalone sleep ident, and a sleep-prefixed ident is not the
/// ident.
#[test]
fn grouped_sleep_words_ignores_non_sleep_paths_and_non_sleep_idents() {
    let cases: &[&str] = &[
        "tokio::time::Instant",
        "std::time::{Duration, Instant}",
        "tokio::time::{sleep_until}",
        "tokio::time::{sleepy_module}",
        "tokio::time::interval",
    ];
    for item in cases {
        assert_eq!(grouped_sleep_words(item), 0, "item: {item}");
    }
}

/// Extraction over full-file fixtures: single and multi-line items,
/// `pub use`, an item inside a fn body (the three named `src` files'
/// cfg(test) modules must count — the raw-counting posture), the
/// keyword's word boundary, and the phantom-string leniency (a string
/// carrying a full grouped spelling extracts and counts 1 — designed
/// semantics). Every fixture and expected span carrying a full
/// use-item spelling is `concat!`-built with the keyword split across
/// pieces: the runtime value is the real shape, the source never
/// carries a standalone keyword, so this file can never
/// phantom-extract itself.
#[test]
fn use_items_extracts_each_use_keyword_to_its_terminator() {
    // A single-line item: the span runs keyword → terminator.
    let single = concat!("u", "se tokio::time::{sleep};");
    let single_expected = concat!("u", "se tokio::time::{sleep};");
    assert_eq!(use_items(single), vec![single_expected]);

    // A multi-line item: the span crosses the newlines to its `;`.
    let multi = concat!("u", "se tokio::{\n    time::sleep,\n};");
    let multi_expected = concat!("u", "se tokio::{\n    time::sleep,\n};");
    assert_eq!(use_items(multi), vec![multi_expected]);

    // `pub use` starts a span; an item inside a fn body too.
    let decorated = concat!(
        "pub u",
        "se tokio::time::{sleep};\n",
        "fn f() {\n    u",
        "se std::thread::{sleep};\n",
        "}\n",
    );
    assert_eq!(use_items(decorated).len(), 2);

    // The keyword's word boundary: `reuse`, `per_use` and `use_cases`
    // never start a span.
    let boundary = concat!(
        "fn reuse() {}\n",
        "let per_use = 1;\n",
        "let use_cases = 2;\n",
        "u",
        "se tokio::time::Instant;",
    );
    assert_eq!(use_items(boundary).len(), 1);

    // The phantom-string leniency: a string carrying a full grouped
    // spelling extracts and counts 1.
    let phantom = concat!("const S: &str = \"u", "se tokio::time::{sleep}\";");
    let phantom_items = use_items(phantom);
    assert_eq!(phantom_items.len(), 1);
    assert_eq!(
        phantom_items
            .iter()
            .map(|item| grouped_sleep_words(item))
            .sum::<usize>(),
        1,
    );
}
