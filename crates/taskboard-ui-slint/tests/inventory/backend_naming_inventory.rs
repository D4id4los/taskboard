// SPDX-License-Identifier: AGPL-3.0-only

//! The backend-naming inventory (#1869): the churn-isolation law's
//! structural half — the testing-backend API
//! (`i_slint_backend_testing`) is named in exactly two files of this
//! crate, `src/test_platform.rs` (the lib test clock's
//! `advance_test_clock` seam) and `tests/support/driver.rs` (the
//! journey driver, the tests-side seam). A Slint bump edits these two
//! files and nothing else in the harness; a third file naming the
//! backend fails here, and a sanctioned file dropping out fails here —
//! the two-sided honesty rule (the source inventories' house shape).
//!
//! Comments and string literals never vote (the shared
//! [`Blanked::blank`]); this file names the pattern only inside a
//! string literal, so the inventory never votes for itself.

use crate::source_scan::Blanked;
use std::path::{Path, PathBuf};

/// The identifier, underscore spelling (the code's spelling; the
/// manifest's dash spelling cannot substring-match it, and the
/// boundary rule below rejects hypothetical superstrings).
const PATTERN: &str = "i_slint_backend_testing";

/// The sanctioned naming set, crate-root-relative with forward
/// slashes.
const SANCTIONED_FILES: &[&str] = &["src/test_platform.rs", "tests/support/driver.rs"];

/// Every Rust source under the crate's four source dirs, recursively,
/// sorted for a deterministic scan. The walk (not a literal list)
/// keeps the file set self-maintaining. `benches/` and `examples/`
/// compile against the dev-dependencies too, so a naming site there
/// breaks on a Slint bump exactly like the harness — they are part of
/// the law. A dir the crate does not have is simply absent from the
/// scan (the set-equality assert below still fails if a sanctioned
/// file goes missing with it).
fn scanned_files() -> Vec<PathBuf> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    for dir in ["src", "tests", "benches", "examples"] {
        let path = root.join(dir);
        if path.is_dir() {
            walk_rs(&path, &mut files);
        }
    }
    files.sort();
    files
}

fn walk_rs(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("directory readable") {
        let path = entry.expect("directory entry").path();
        if path.is_dir() {
            walk_rs(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

/// Does the blanked source name the pattern live? The two-sided
/// word-boundary rule (the `colour_echo_fills` boundary rule): the
/// bytes before and after must not be alphanumeric, `_`, or `-` —
/// `foo_i_slint_backend_testing` never matches.
fn names_the_pattern(blanked: &Blanked) -> bool {
    let text = blanked.text.as_str();
    let bytes = text.as_bytes();
    let boundary = |b: u8| !(b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
    let mut from = 0;
    while let Some(found) = text[from..].find(PATTERN) {
        let at = from + found;
        let after = at + PATTERN.len();
        let prev = if at == 0 { b' ' } else { bytes[at - 1] };
        let next = bytes.get(after).copied().unwrap_or(b' ');
        if boundary(prev) && boundary(next) {
            return true;
        }
        from = after;
    }
    false
}

/// The law: the live naming set equals the sanctioned set exactly,
/// both directions.
#[test]
fn the_testing_backend_is_named_in_exactly_the_two_seam_files() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut live = Vec::new();
    for path in scanned_files() {
        let source = std::fs::read_to_string(&path).expect("source readable");
        if names_the_pattern(&Blanked::blank(&source)) {
            live.push(
                path.strip_prefix(&root)
                    .expect("under the crate root")
                    .to_string_lossy()
                    .replace('\\', "/"),
            );
        }
    }
    let sanctioned: Vec<String> = SANCTIONED_FILES.iter().map(|s| (*s).to_owned()).collect();
    live.sort();
    assert_eq!(
        live, sanctioned,
        "the backend naming set drifted: a live file must be sanctioned and a sanctioned file must be live (#1869)"
    );
}
