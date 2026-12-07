// SPDX-License-Identifier: AGPL-3.0-only

//! The one-to-one colour-assembly law (operator ruling 2026-12-04,
//! #1446 / #1620; the plan
//! `.artifacts/plans/2026-12-04-m3b-board-colour-entry-plan.md`, "The
//! no-duplication acceptance test"): the board colour strip and the
//! label picker mount THE SAME component — `ColourPickerAssembly`,
//! declared once in the widget library — and no colour-picking markup
//! (HSV surface, hue ramp, swatch grid, hex-entry row, preview echo,
//! contrast caption) exists outside it. The `alarm_window_structural`
//! precedent: a source assertion over the markup, whose failure mode
//! is a missing (or a duplicated) line of markup.
//!
//! Three folds, each two-sided (`view_mount_inventory`'s honesty rule):
//! 1. the assembly is declared exactly once, in
//!    `ui/widgets/colour-pickers.slint`, and its body owns the whole
//!    colour section (the picker pair, the grid, the entry row);
//! 2. its mount sites are exactly the sanctioned consumers, each
//!    forwarding every one of the assembly's callbacks — a new
//!    consumer adds an explicit row (and forwards, or the test fails);
//! 3. outside the widget file, every colour-picking pattern hit in the
//!    covered surface is covered by an explicit residue row — the
//!    empty residue list is the steady state, so a new hand-rolled
//!    picker fails until it mounts the assembly instead.

use crate::source_scan::{Blanked, ComponentDecl, declared_components, is_exported};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const ASSEMBLY: &str = "ColourPickerAssembly";
const WIDGET_FILE: &str = "widgets/colour-pickers.slint";

/// The assembly's callback protocol (the widget file's declarations):
/// every mount site forwards all of them — the totality law.
const ASSEMBLY_CALLBACKS: &[&str] = &[
    "swatch-clicked",
    "hue-picked",
    "sat-val-picked",
    "colour-typed",
    "colour-commit-requested",
];

/// The sanctioned consumers: ui/-relative file → mount-site count.
/// A new consumer adds its row here (the ruling's "any future element
/// … must reuse the same assembly" is enforced by this list).
const SANCTIONED_MOUNTS: &[(&str, usize)] = &[
    ("compositions/labels-overlay.slint", 1),
    // The board colour strip's panel body (`board-color-host`,
    // app-window.slint — the #1446/#1620 mount, M3b chunk 2).
    ("app-window.slint", 1),
];

/// Colour-picking pattern hits outside the widget file that are still
/// tolerated, each with its recorded cause: ui/-relative file, the
/// pattern, the live count, the cause. The empty list is the steady
/// state — a row is deleted in the commit that retires its site (the
/// hand-rolled board strip's residue row retired with the chunk-2
/// mount).
const SANCTIONED_RESIDUE: &[(&str, &str, usize)] = &[];

/// The colour-picking patterns, counted over the blanked source:
/// the HSV surface / hue ramp tokens, a per-swatch activation grid,
/// the entry row's swatch re-seed edge and field wordings, and the
/// low-contrast caption (its element name and its text). A hex field
/// or caption hand-rolled without its companion markers still trips
/// on its wording; a preview echo alone (a bare coloured `Rectangle`)
/// has no markable shape and is covered only by the mount-site fold.
const PATTERNS: &[&str] = &[
    "Theme.picker-",
    "for swatch[index] in",
    "watch-swatch-selected",
    "low-contrast-warning",
    "Six hex digits",
    "six hex digits",
    "Low contrast (< 3:1)",
];

fn all_ui_slint_files() -> Vec<PathBuf> {
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        for entry in std::fs::read_dir(dir).expect("ui dir readable") {
            let path = entry.expect("dir entry").path();
            if path.is_dir() {
                walk(&path, out);
            } else if path.extension().is_some_and(|ext| ext == "slint") {
                out.push(path);
            }
        }
    }
    let ui = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("ui");
    let mut files = Vec::new();
    walk(&ui, &mut files);
    files.sort();
    files
}

/// (ui/-relative path, blanked source) of every `.slint` under `ui/`.
fn load_ui() -> Vec<(String, Blanked)> {
    let ui = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("ui");
    all_ui_slint_files()
        .into_iter()
        .map(|p| {
            let rel = p
                .strip_prefix(&ui)
                .expect("under ui/")
                .to_string_lossy()
                .into_owned();
            let src = Blanked::blank(
                &std::fs::read_to_string(&p).expect("slint sources are readable UTF-8"),
            );
            (rel, src)
        })
        .collect()
}

/// Every instantiation site of the assembly across `ui/`:
/// (ui/-relative file, the site body's byte range). A site head is
/// `ColourPickerAssembly {` (optionally `ident := … {` /
/// `if (cond): … {`); the declaration (`component … {`) and the
/// import list are not sites.
fn assembly_mount_sites(ui: &[(String, Blanked)]) -> Vec<(String, std::ops::Range<usize>)> {
    let mut out = Vec::new();
    for (rel, src) in ui {
        let toks = src.tokens(0..src.text.len());
        for (i, (start, token)) in toks.iter().enumerate() {
            if *token != ASSEMBLY {
                continue;
            }
            if i > 0 && toks[i - 1].1 == "component" {
                continue;
            }
            // A site head ends in `Name {` with only whitespace between.
            let after = start + token.len();
            let rest = src.text[after..].trim_start();
            if !rest.starts_with('{') {
                continue;
            }
            let open = src.text.len() - rest.len();
            let body = src.body(open).expect("the site body closes");
            out.push((rel.clone(), body));
        }
    }
    out
}

fn ui_rel(rel: &str) -> String {
    rel.replace('\\', "/")
}

#[test]
fn the_colour_assembly_is_declared_once_in_the_widget_library() {
    let ui = load_ui();
    let declarations: Vec<(String, ComponentDecl)> = ui
        .iter()
        .filter_map(|(rel, src)| {
            declared_components(src)
                .into_iter()
                .find(|c| c.name == ASSEMBLY)
                .map(|c| (rel.clone(), c))
        })
        .collect();
    assert_eq!(
        declarations.len(),
        1,
        "`ColourPickerAssembly` is declared exactly once (the one-to-one assembly law)"
    );
    let (rel, decl) = &declarations[0];
    assert_eq!(
        ui_rel(rel),
        WIDGET_FILE,
        "the assembly lives in the widget library"
    );
    assert!(
        is_exported(
            &ui.iter().find(|(r, _)| r == rel).expect("declared file").1,
            decl
        ),
        "the assembly is exported for its consumers"
    );
}

#[test]
fn the_assembly_body_owns_the_whole_colour_section() {
    let widget = Blanked::blank(include_str!("../../ui/widgets/colour-pickers.slint"));
    let decl = declared_components(&widget)
        .into_iter()
        .find(|c| c.name == ASSEMBLY)
        .expect("the assembly is declared in the widget file");
    let body = widget.body(decl.body_open).expect("the body closes");
    let body_text = &widget.text[body.clone()];
    // The free picker pair: the SV area and the hue bar.
    for marker in [
        "sv-touch := TouchArea",
        "bar-touch := TouchArea",
        "HueRamp {",
    ] {
        assert!(body_text.contains(marker), "the assembly owns `{marker}`");
    }
    // The swatch grid.
    assert!(body_text.contains("for swatch[index] in root.swatches: Rectangle"));
    // The hex-entry row: the field, its swatch re-seed edge, the
    // preview echo and the low-contrast caption.
    for marker in [
        "colour-field := TextField",
        "watch-swatch-selected",
        "low-contrast-warning := RoleText",
        "preview-colour",
    ] {
        assert!(body_text.contains(marker), "the assembly owns `{marker}`");
    }
}

#[test]
fn the_assembly_is_mounted_only_by_the_sanctioned_consumers() {
    let ui = load_ui();
    let mut live: BTreeMap<String, usize> = BTreeMap::new();
    let mut sites = Vec::new();
    for (rel, body) in assembly_mount_sites(&ui) {
        *live.entry(rel.clone()).or_default() += 1;
        sites.push((rel, body));
    }
    let sanctioned: BTreeMap<String, usize> = SANCTIONED_MOUNTS
        .iter()
        .map(|(rel, n)| (rel.to_string(), *n))
        .collect();
    assert_eq!(
        live, sanctioned,
        "the assembly's mount sites are exactly the sanctioned consumers (add a row for a new consumer)"
    );

    // Totality: every mount site forwards the full callback protocol.
    let widget_callbacks: Vec<String> = {
        let widget = &ui
            .iter()
            .find(|(r, _)| ui_rel(r) == WIDGET_FILE)
            .expect("widget file")
            .1;
        let decl = declared_components(widget)
            .into_iter()
            .find(|c| c.name == ASSEMBLY)
            .expect("declared");
        let body = decl.body_open + 1..decl.body_end;
        let inner = widget.depth[decl.body_open];
        let mut out = Vec::new();
        for (start, token) in widget.tokens(body.clone()) {
            if token != "callback" || widget.depth[start] != inner + 1 {
                continue;
            }
            let semi = (start..decl.body_end)
                .find(|&i| widget.text[i..].starts_with(';'))
                .expect("callback declarations end with `;`");
            let (_, name) = widget
                .tokens(start + token.len()..semi)
                .into_iter()
                .next()
                .expect("named");
            out.push(name.to_owned());
        }
        out
    };
    assert_eq!(
        widget_callbacks, ASSEMBLY_CALLBACKS,
        "the assembly's callback protocol"
    );
    for (rel, body) in &sites {
        let src = &ui.iter().find(|(r, _)| r == rel).expect("mount file").1;
        let tokens = src.tokens(body.clone());
        for cb in ASSEMBLY_CALLBACKS {
            let forwarded = tokens
                .windows(2)
                .any(|pair| pair[0].1 == *cb && (pair[1].1 == "=>" || pair[1].1 == "("));
            assert!(forwarded, "{rel}: the assembly mount forwards `{cb}`");
        }
    }
}

#[test]
fn no_colour_picking_markup_outside_the_widget_file() {
    let mut live: BTreeMap<(String, String), usize> = BTreeMap::new();
    for (rel, src) in load_ui() {
        if ui_rel(&rel) == WIDGET_FILE || ui_rel(&rel) == "theme.slint" {
            continue;
        }
        for pattern in PATTERNS {
            let n = src.text.matches(pattern).count();
            if n > 0 {
                *live.entry((ui_rel(&rel), pattern.to_string())).or_default() += n;
            }
        }
    }
    let mut sanctioned: BTreeMap<(String, String), usize> = BTreeMap::new();
    for (rel, pattern, n) in SANCTIONED_RESIDUE {
        *sanctioned
            .entry((rel.to_string(), pattern.to_string()))
            .or_default() += n;
    }
    assert_eq!(
        live, sanctioned,
        "no colour-picking markup outside the widget file (mount the assembly; a tolerated residue needs a row)"
    );
}
