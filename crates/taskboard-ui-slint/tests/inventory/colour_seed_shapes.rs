// SPDX-License-Identifier: AGPL-3.0-only

//! The colour-seed shape inventory (#2082): every colour body the dev
//! gallery and the test sources seed through `Color::new` must be a
//! bare six-hex body. The GUI's swatch echo (`models::swatch_hex`)
//! mints only a bare six-hex body and renders anything else
//! transparent (the designed D-5 lenient echo), so a `'#'`-prefixed
//! seed body — Nextcloud Deck's API-doc shape — renders its swatch
//! transparent. #1805 (the UI test fixtures) and #2082 (this gallery)
//! both entered the tree that way: a dev-facing seed copied from
//! Deck's API docs.
//!
//! Scope: every `.rs` file under this crate's `examples/` and `tests/`,
//! recursively, comments stripped (prose mentioning the pattern never
//! votes). `src/` is never scanned: the gate is self-pinned there by
//! the swatch-echo unit test, and every `'#'`-prefixed colour literal
//! in `src/` is a deliberate pin, not a seed — in this crate
//! `models.rs:4991` (the gate test's own `'#'`-prefixed lenient case),
//! `models.rs:5233` and `models.rs:5244` (the chip-echo and
//! `swatch_hex` lenient pins), `presentation.rs:13176`
//! (`chip_text_on`'s rejection pin) and `presentation.rs:13982`
//! (`label_surface_contrast_low`'s designed `'#'`-trim pin);
//! `token_tests.rs:687` additionally builds `'#'`-prefixed strings as
//! an output-shape check (CSS literals, not stored colours); outside
//! this crate, the `Color::new` call spelling with a `'#'`-prefixed
//! body survives only in the deliberate leniency pins
//! (`taskboard-domain/src/entities.rs:921`,
//! `taskboard-sync-files/src/board_payload.rs:943`). `.slint` files
//! are never scanned: their native `#rrggbb` literals are direct
//! paint colours that never route through the swatch echo.
//!
//! Exemption policy: a future fixture that models lenient delivery ON
//! PURPOSE extends this scan with an explicit, issue-linked exemption
//! row (the `inventory_common.rs` two-sided shape) — it never deletes
//! the scan.

use std::path::PathBuf;

/// The scanned needle: a seeded colour body prefixed with `'#'`. The
/// constant spells the prefix backslash-escaped, so the joined literal
/// never appears raw in this file and the scanner never matches
/// itself; doc comments are stripped and the prose never joins the
/// shape either.
const NEEDLE: &str = "Color::new(\"#";

/// Every `.rs` file under `examples/` and `tests/`, as
/// (crate-relative path, source text), sorted for a deterministic
/// scan. The walk is extension-gated (`.rs` only) so the `.slint`
/// probes never scan.
fn scanned_sources() -> Vec<(String, String)> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut out = Vec::new();
    let mut dirs = vec![root.join("examples"), root.join("tests")];
    while let Some(dir) = dirs.pop() {
        let mut entries: Vec<PathBuf> = std::fs::read_dir(&dir)
            .unwrap_or_else(|error| panic!("{} readable: {error}", dir.display()))
            .map(|entry| entry.expect("dir entry").path())
            .collect();
        entries.sort();
        for path in entries {
            if path.is_dir() {
                dirs.push(path);
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                let rel = path
                    .strip_prefix(&root)
                    .expect("path under the crate root")
                    .to_string_lossy()
                    .into_owned();
                let source = std::fs::read_to_string(&path).expect("source readable");
                out.push((rel, source));
            }
        }
    }
    out.sort_by(|left, right| left.0.cmp(&right.0));
    out
}

/// The comment-free text of one source: `//`-line comments (inline
/// included) and nesting `/*…*/`-block comments removed. String and
/// char literals pass through verbatim — plain `"…"` strings with
/// escapes, raw strings (`r"…"`, `r#"…"#`; byte strings and `br#"…"#`
/// ride the same two branches), and same-line char literals (`'x'`,
/// `'\n'`, `'"'`) — so `//`-in-string cannot open a phantom comment
/// that hides a later seed on the same line, and the `'"'` shape
/// cannot open a phantom string that suspends later comment
/// stripping. Newlines survive everywhere, so line numbers computed
/// on the stripped text match the original file. Limits: a
/// same-line-closed `'…'` span whose body is longer than one escape
/// is treated as a lifetime (apostrophe kept, body rescanned — the
/// `'\u{…}'` shape rides that path harmlessly); string content is
/// never stripped, so a needle inside any string literal still votes
/// (a runtime-built seed is the same defect).
fn strip_comments(source: &str) -> String {
    let chars: Vec<char> = source.chars().collect();
    let mut out = String::with_capacity(source.len());
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '/' && chars.get(i + 1) == Some(&'/') {
            // Line comment: dropped to end of line; the newline itself
            // falls through to the verbatim push below.
            i += 2;
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if c == '/' && chars.get(i + 1) == Some(&'*') {
            // Nesting block comment: dropped entirely, newlines kept.
            let mut depth = 1usize;
            i += 2;
            while i < chars.len() && depth > 0 {
                if chars[i] == '/' && chars.get(i + 1) == Some(&'*') {
                    depth += 1;
                    i += 2;
                } else if chars[i] == '*' && chars.get(i + 1) == Some(&'/') {
                    depth -= 1;
                    i += 2;
                } else {
                    if chars[i] == '\n' {
                        out.push('\n');
                    }
                    i += 1;
                }
            }
            continue;
        }
        if c == 'r' {
            // Raw string `r#…"…#"`: verbatim to its `"` + n*`#` closer.
            let mut hashes = 0usize;
            let mut j = i + 1;
            while chars.get(j) == Some(&'#') {
                hashes += 1;
                j += 1;
            }
            if chars.get(j) == Some(&'"') {
                out.push(c);
                i += 1;
                for _ in 0..=hashes {
                    out.push(chars[i]);
                    i += 1;
                }
                while i < chars.len() {
                    let s = chars[i];
                    out.push(s);
                    i += 1;
                    if s == '"' && (0..hashes).all(|k| chars.get(i + k) == Some(&'#')) {
                        for _ in 0..hashes {
                            out.push('#');
                            i += 1;
                        }
                        break;
                    }
                }
                continue;
            }
        }
        if c == '\'' {
            // Char literal or lifetime — the same apostrophe (see
            // `char_literal_close`): a char literal passes through
            // verbatim; a lifetime keeps its apostrophe and rescans
            // the body, so the `'"'` shape never opens a phantom
            // string.
            if let Some(close) = char_literal_close(&chars, i) {
                out.extend(&chars[i..=close]);
                i = close + 1;
                continue;
            }
            out.push(c);
            i += 1;
            continue;
        }
        if c == '"' {
            // String literal: verbatim through escapes to the closer.
            out.push(c);
            i += 1;
            while i < chars.len() {
                let s = chars[i];
                out.push(s);
                i += 1;
                if s == '\\' && i < chars.len() {
                    out.push(chars[i]);
                    i += 1;
                } else if s == '"' {
                    break;
                }
            }
            continue;
        }
        out.push(c);
        i += 1;
    }
    out
}

/// The closing index of a same-line char literal opened at `open`
/// (`'x'`, `'\n'`, `'"'`): a char literal's body is exactly one
/// character or one escape and never spans a line, so the scan is
/// same-line bounded and escape-aware. `None` when the apostrophe
/// reads as a lifetime (`'a`, `'static`) — no same-line closer, or a
/// first closer whose body is longer than one escape.
fn char_literal_close(chars: &[char], open: usize) -> Option<usize> {
    let mut j = open + 1;
    while j < chars.len() {
        match chars[j] {
            '\n' => break,
            '\\' => {
                if j + 1 < chars.len() && chars[j + 1] == '\n' {
                    break;
                }
                j += 2;
            }
            '\'' => {
                let body = j - open - 1;
                if body == 1 || (body == 2 && chars[open + 1] == '\\') {
                    return Some(j);
                }
                break;
            }
            _ => j += 1,
        }
    }
    None
}

/// The 1-based line numbers carrying the needle in a stripped source.
fn needle_lines(stripped: &str) -> Vec<usize> {
    stripped
        .split('\n')
        .enumerate()
        .filter(|(_, line)| line.contains(NEEDLE))
        .map(|(index, _)| index + 1)
        .collect()
}

/// #2082's guard: no dev-facing source seeds a `'#'`-prefixed colour
/// body through `Color::new` — the swatch echo mints bare six-hex
/// only (D-5), so a prefixed body renders its swatch transparent.
#[test]
fn the_seeded_colour_bodies_are_bare_six_hex() {
    let mut findings = Vec::new();
    for (rel, source) in scanned_sources() {
        for line in needle_lines(&strip_comments(&source)) {
            findings.push(format!("{rel}:{line}"));
        }
    }
    assert!(
        findings.is_empty(),
        "seeded colour bodies must be bare six-hex: a `Color::new` body \
         prefixed with '#' renders transparent through the swatch echo \
         (models::swatch_hex, the D-5 lenient gate) — seed the bare body \
         instead (e.g. \"35507a\"); findings:\n{}",
        findings.join("\n")
    );
}
