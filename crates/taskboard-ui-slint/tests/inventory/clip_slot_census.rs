// SPDX-License-Identifier: AGPL-3.0-only

//! The clip-slot census (#2132): every `TodayClipFacts` slot-write
//! line under `src/` names its section key. The three write sites —
//! the row-extent witness's `set_h*` arms, the row-extent push's
//! `set_e*` arms, and `push_today`'s wholesale `set_e*` write — must
//! all match on `TodaySectionKey::CLIP_SLOT_ORDER` (#2120, #2132): a
//! positional match on the loop index compiles today and silently
//! writes a neighbour's clip slot the day a sixth task section joins
//! the table, while the keyed match breaks at compile time.

use std::path::PathBuf;

/// A line carrying one of these needles is a slot-write arm; it must
/// also carry [`KEY_MARKER`]. The `(` ends every needle, so a longer
/// setter name (`set_e10(`, were one to exist) cannot match a
/// shorter needle as a substring.
const SLOT_WRITES: [&str; 10] = [
    ".set_e0(", ".set_e1(", ".set_e2(", ".set_e3(", ".set_e4(", ".set_h0(", ".set_h1(", ".set_h2(",
    ".set_h3(", ".set_h4(",
];

/// The keyed arm's spelling: the section-key match the #2120/#2132
/// law requires on every slot-write line.
const KEY_MARKER: &str = "TodaySectionKey::";

/// The completeness floor of the scan itself: the three keyed write
/// sites carry 15 arm lines on this head (5 witness `set_h*`, 5
/// row-extent `set_e*`, 5 wholesale `set_e*`). A floor only — a
/// future keyed site raises the count honestly; a scan that silently
/// sees nothing falls below it and fails here instead.
const FLOOR: usize = 15;

/// Every `.rs` file under the crate's `src/`, sorted, as
/// (crate-relative path, source text) for a deterministic scan. The
/// walk is extension-gated (`.rs` only) so `.slint` sources never
/// scan.
fn src_sources() -> Vec<(String, String)> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut found = Vec::new();
    let mut pending = vec![root.join("src")];
    while let Some(dir) = pending.pop() {
        for entry in std::fs::read_dir(&dir)
            .unwrap_or_else(|error| panic!("{} readable: {error}", dir.display()))
        {
            let path = entry.expect("dir entry").path();
            if path.is_dir() {
                pending.push(path);
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                found.push(path);
            }
        }
    }
    found.sort();
    found
        .into_iter()
        .map(|path| {
            let rel = path
                .strip_prefix(&root)
                .expect("path under the crate root")
                .to_string_lossy()
                .into_owned();
            let source = std::fs::read_to_string(&path).expect("source readable");
            (rel, source)
        })
        .collect()
}

/// The code part of one line: the trailing `//` comment removed, and
/// a full (doc-)comment line reduced to nothing — prose mentioning a
/// needle never votes. No `src/` slot-write line carries `//` inside
/// a string literal; the floor below fails loudly if a future edit
/// ever blinds the split.
fn code_part(line: &str) -> &str {
    match line.find("//") {
        Some(at) => &line[..at],
        None => line,
    }
}

/// #2132's guard: no positional `TodayClipFacts` slot write survives
/// in `src/` — every `set_h`/`set_e` arm line names its section key, so a
/// sixth task section breaks the write site at compile time instead
/// of silently landing in a neighbour's clip slot.
#[test]
fn every_today_clip_slot_write_names_its_section_key() {
    let mut violations = Vec::new();
    let mut hits = 0usize;
    for (rel, source) in src_sources() {
        for (number, line) in source.lines().enumerate() {
            let code = code_part(line);
            if !SLOT_WRITES.iter().any(|needle| code.contains(*needle)) {
                continue;
            }
            if code.contains(KEY_MARKER) {
                hits += 1;
            } else {
                violations.push(format!("{rel}:{}", number + 1));
            }
        }
    }
    assert!(
        violations.is_empty(),
        "every TodayClipFacts slot write must key off \
         TodaySectionKey::CLIP_SLOT_ORDER (#2120/#2132): a positional \
         match on the loop index silently writes a neighbour's clip \
         slot the day a sixth task section joins the table; \
         findings:\n{}",
        violations.join("\n")
    );
    assert!(
        hits >= FLOOR,
        "the census saw {hits} keyed slot-write lines, below the \
         {FLOOR}-line floor — the scan is blind or a keyed write site \
         left the tree; all three sites (witness, row-extent push, \
         wholesale write) must stay visible to it"
    );
}
