// SPDX-License-Identifier: AGPL-3.0-only

//! The panel-owned walk idiom's structural census (#2113): the row
//! table registers every full copy of the idiom, four per-row checks
//! force the legs, and the exhaustiveness scan reddens on any
//! unregistered copy of the idiom under `ui/` — under EITHER spelling
//! a copy takes: a `function grab-mask-control(` definition (judged
//! per enclosing component, every occurrence), or the inline-map pair
//! (a component declaring its own `out property <int> watch-extent`
//! while carrying a `changed watch-mask-nonce` edge). The idiom's law
//! lives in `docs/widget_interactions.org` ("The panel-owned walk
//! idiom") — that note states constraints, not narration, and this
//! member is its enforcement half.
//!
//! The idiom — the panel-owned extent push, the armed consumption
//! edge, the per-stop grab map, the per-stop cursor pushes — is
//! hand-replicated per panel BY DESIGN: Slint 1.18.1 has no seam to
//! host the consumption edge once (no `changed` edge over another
//! component's local property from a `global`, and the grab map needs
//! the panel's own scope-local ids). The census is the forcing
//! function: a FOURTH copy cannot land silently (the exhaustiveness
//! scan reddens until the panel registers), and registering forces
//! the legs (the row's checks).
//!
//! Deliberately OUTSIDE the table (each variant family carries its own
//! behavioural pins; the note names them): the generic host clamp
//! (`AnchoredOverlayHost` / `ModalDialogHost` — host-declared extent),
//! the board colour strip's inline map in `app-window.slint`
//! (host-declared `walk-stops: 5`, no `grab-mask-control` function, no
//! component-owned `watch-extent` — the recorded non-table variant),
//! the single-stop fixed-grab family (date-picker, recur-editor,
//! focus-overlay, capture overlay, search palette, due editor), and
//! the track-entries row edges. None of these families declares a
//! component-owned `watch-extent`, so neither exhaustiveness trigger
//! — the grab-map definition, nor the inline-map pair — trips on them.
//!
//! Two-sided proof protocol (the #2082 lesson: a scanner that cannot
//! fail pins nothing): each check was verified red through a throwaway
//! source edit before this member landed — the armed-gate edit (the
//! labels consumption edge's dispatch replaced), the push-list edit
//! (the setter's insist block deleted), the extent-law edit (the
//! quota's declared extent altered) and the two registration edits (a
//! verbatim grab map in a NEW component of an ALREADY-registered file;
//! a functionless component carrying the idiom's inline-map pair) —
//! then reverted by hand; the redds (test name + failing assertion per
//! proof) are recorded in the stage-2/stage-3 reports.
//!
//! The census does not own its walk: the exhaustiveness scan reads the
//! `ui/` tree through `source_scan`'s shared `all_ui_slint_files`
//! walker (pub(crate) there — one walker for the members that need it).

use crate::source_scan::{Blanked, ComponentDecl, all_ui_slint_files, declared_components};

/// One registered full copy of the panel-owned walk idiom. Every
/// string field is the row's law-bearing source shape, stated in
/// whitespace-normalized (single-space) form where it spans lines.
struct MaskWalkPanelRow {
    /// Path under the crate root.
    file: &'static str,
    /// The file's component declaration carrying the idiom (the
    /// adapter seam for the labels site is `LabelsOverlay`; the slint
    /// component is `LabelsPanel`).
    component: &'static str,
    /// Law 1: the declared extent, computed from the panel's own state.
    extent_decl: &'static str,
    /// Law 1: the init seed's extent/cursor halves.
    init_seed_extent: &'static str,
    init_seed_cursor: &'static str,
    /// Law 1: the re-publish on extent change.
    changed_reseed: &'static str,
    /// Law 2: the armed-gated, map-dispatching consumption edge.
    edge_block: &'static str,
    /// Law 2/4: the grab map the edge dispatches into.
    grab_map_fn: &'static str,
    /// Law 1: every host mount binding this panel's extent.
    host_bindings: &'static [&'static str],
    /// Law 3: every stop's cursor push (each must fire inside a
    /// `changed` handler — the init seed does not count).
    cursor_pushes: &'static [&'static str],
}

/// The registry. A new masked panel with scope-local stops adds a row
/// here in the same commit that lands its copy (the census reddens
/// until it does).
const MASK_WALK_PANELS: &[MaskWalkPanelRow] = &[
    MaskWalkPanelRow {
        file: "ui/compositions/labels-overlay.slint",
        component: "LabelsPanel",
        extent_decl: "out property <int> watch-extent: root.form-open ? 9 : 3;",
        init_seed_extent: "MaskWalkFacts.extent = self.watch-extent;",
        init_seed_cursor: "MaskWalkFacts.cursor = 0;",
        changed_reseed: "changed watch-extent => { MaskWalkFacts.extent = self.watch-extent; }",
        edge_block: "changed watch-mask-nonce => { if (MaskWalkFacts.armed) { root.grab-mask-control(MaskWalkFacts.focus-index); } }",
        grab_map_fn: "function grab-mask-control(index: int) {",
        host_bindings: &[
            "walk-stops: labels-panel-detail.watch-extent;",
            "walk-stops: labels-panel-board.watch-extent;",
        ],
        cursor_pushes: &[
            "MaskWalkFacts.cursor = self.watch-extent - 1;",
            "MaskWalkFacts.cursor = 0;",
            "MaskWalkFacts.cursor = 1;",
        ],
    },
    MaskWalkPanelRow {
        file: "ui/compositions/timer-setter.slint",
        component: "TimerSetter",
        extent_decl: "out property <int> watch-extent: preset-count + 11;",
        init_seed_extent: "MaskWalkFacts.extent = self.watch-extent;",
        init_seed_cursor: "MaskWalkFacts.cursor = 0;",
        changed_reseed: "changed watch-extent => { MaskWalkFacts.extent = self.watch-extent; }",
        edge_block: "changed watch-mask-nonce => { if (MaskWalkFacts.armed) { root.grab-mask-control(MaskWalkFacts.focus-index); } }",
        grab_map_fn: "function grab-mask-control(index: int) {",
        host_bindings: &["walk-stops: timer-setter-panel.watch-extent;"],
        cursor_pushes: &[
            "MaskWalkFacts.cursor = 0;",
            "MaskWalkFacts.cursor = 1 + root.watch-presets-slot;",
            "MaskWalkFacts.cursor = preset-count + 1;",
            "MaskWalkFacts.cursor = preset-count + 2 + root.watch-time-stop;",
            "MaskWalkFacts.cursor = preset-count + 6 + root.watch-day-slot;",
            "MaskWalkFacts.cursor = preset-count + 8 + root.watch-insist-slot;",
            "MaskWalkFacts.cursor = preset-count + 10;",
        ],
    },
    MaskWalkPanelRow {
        file: "ui/compositions/habits.slint",
        component: "HabitQuotaEditor",
        extent_decl: "out property <int> watch-extent: 4;",
        init_seed_extent: "MaskWalkFacts.extent = self.watch-extent;",
        init_seed_cursor: "MaskWalkFacts.cursor = 0;",
        changed_reseed: "changed watch-extent => { MaskWalkFacts.extent = self.watch-extent; }",
        edge_block: "changed watch-mask-nonce => { if (MaskWalkFacts.armed) { root.grab-mask-control(MaskWalkFacts.focus-index); } }",
        grab_map_fn: "function grab-mask-control(index: int) {",
        host_bindings: &["walk-stops: quota-editor.watch-extent;"],
        cursor_pushes: &[
            "MaskWalkFacts.cursor = 0;",
            "MaskWalkFacts.cursor = 1;",
            "MaskWalkFacts.cursor = 2;",
            "MaskWalkFacts.cursor = 3;",
        ],
    },
];

/// The exhaustiveness scan's first trigger (law 4): a grab-map
/// definition (the second is the inline-map pair, checked in
/// `every_grab_map_lives_in_a_registered_panel`).
const GRAB_MAP_KEY: &str = "function grab-mask-control(";

fn ui_dir() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("ui")
}

/// A rowed file's (or the host's) source, read from under the crate
/// root.
fn ui_source(rel: &str) -> String {
    std::fs::read_to_string(std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(rel))
        .unwrap_or_else(|e| panic!("{rel} must be readable: {e}"))
}

/// Whitespace-collapsed view (the needles are stated one-line).
fn normalized(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'-'
}

/// The row's component declaration (renames must update the row — the
/// failure names both, so the fixer reads the drift off the panic).
fn row_component(src: &Blanked, row: &MaskWalkPanelRow) -> ComponentDecl {
    declared_components(src)
        .into_iter()
        .find(|comp| comp.name == row.component)
        .unwrap_or_else(|| {
            panic!(
                "{} must still declare {} (the census's registered walk panel)",
                row.file, row.component
            )
        })
}

/// Bodies (byte ranges) of every handler whose header opens with
/// `keyword` (`init`, `changed`) inside `range`: the keyword's
/// word-bounded occurrences whose header reaches `=> {` before any
/// `;` or bare `{`.
fn handler_bodies(
    src: &Blanked,
    range: std::ops::Range<usize>,
    keyword: &str,
) -> Vec<std::ops::Range<usize>> {
    let bytes = src.text.as_bytes();
    let mut out = Vec::new();
    for (at, _) in src.text.match_indices(keyword) {
        if at < range.start || at + keyword.len() > range.end {
            continue;
        }
        if at > 0 && is_word_byte(bytes[at - 1]) {
            continue;
        }
        if at + keyword.len() < bytes.len() && is_word_byte(bytes[at + keyword.len()]) {
            continue;
        }
        let mut arrow = false;
        let mut open = None;
        for i in at + keyword.len()..range.end {
            if src.text[i..].starts_with("=>") {
                arrow = true;
            } else if bytes[i] == b'{' && arrow {
                open = Some(i);
                break;
            } else if bytes[i] == b';' || bytes[i] == b'{' {
                break;
            }
        }
        let Some(open) = open else { continue };
        if let Some(body) = src.body(open) {
            out.push(body);
        }
    }
    out
}

/// 1-based line of a byte offset (failure messages only).
fn line_of(text: &str, offset: usize) -> usize {
    text[..offset.min(text.len())]
        .bytes()
        .filter(|&b| b == b'\n')
        .count()
        + 1
}

/// Law 1 (#854): the extent law lives on the panel and nowhere else —
/// the declared extent inside the rowed component, the init seed's
/// both halves inside an `init` block, the re-publish on extent
/// change, and every host binding in `app-window.slint`.
#[test]
fn masked_panels_own_the_extent_law() {
    let host = Blanked::blank(&ui_source("ui/app-window.slint"));
    for row in MASK_WALK_PANELS {
        let src = Blanked::blank(&ui_source(row.file));
        let comp = row_component(&src, row);
        let body = &src.text[comp.body_open + 1..comp.body_end];
        assert!(
            body.contains(row.extent_decl),
            "{}::{} must declare its own walk extent ({}) — never a host-side \
             literal where the panel owns the stops (docs/widget_interactions.org, \
             \"The panel-owned walk idiom\", law 1)",
            row.file,
            row.component,
            row.extent_decl
        );
        let init_seeds = handler_bodies(&src, comp.body_open + 1..comp.body_end, "init")
            .into_iter()
            .map(|range| normalized(&src.text[range]))
            .collect::<Vec<_>>();
        assert!(
            init_seeds
                .iter()
                .any(|seed| seed.contains(row.init_seed_extent)
                    && seed.contains(row.init_seed_cursor)),
            "{}::{} must seed MaskWalkFacts.extent (+ cursor 0) in init \
             (docs/widget_interactions.org, \"The panel-owned walk idiom\", law 1)",
            row.file,
            row.component
        );
        assert!(
            normalized(body).contains(row.changed_reseed),
            "{}::{} must re-publish MaskWalkFacts.extent on changed watch-extent \
             (docs/widget_interactions.org, \"The panel-owned walk idiom\", law 1)",
            row.file,
            row.component
        );
        for binding in row.host_bindings {
            assert!(
                host.text.contains(binding),
                "app-window.slint must bind {binding} — the host mount carries \
                 the panel's own extent (docs/widget_interactions.org, \"The \
                 panel-owned walk idiom\", law 1)"
            );
        }
    }
}

/// Law 2: the armed-gated, map-dispatching consumption edge, verbatim
/// (modulo whitespace) in every rowed component — never a blanket
/// panel-scope re-grab, never ungated.
#[test]
fn masked_panels_carry_the_armed_consumption_edge() {
    for row in MASK_WALK_PANELS {
        let src = Blanked::blank(&ui_source(row.file));
        let comp = row_component(&src, row);
        let body = normalized(&src.text[comp.body_open + 1..comp.body_end]);
        assert!(
            body.contains(row.edge_block),
            "{}::{} must gate its consumption edge on MaskWalkFacts.armed and \
             dispatch root.grab-mask-control(MaskWalkFacts.focus-index) \
             (docs/widget_interactions.org, \"The panel-owned walk idiom\", law 2)",
            row.file,
            row.component
        );
    }
}

/// Law 2/4: the grab map exists (its branch semantics are the bespoke
/// journeys' job — the census pins existence and shape).
#[test]
fn masked_panels_map_stops_through_grab_mask_control() {
    for row in MASK_WALK_PANELS {
        let src = Blanked::blank(&ui_source(row.file));
        let comp = row_component(&src, row);
        assert!(
            src.text[comp.body_open + 1..comp.body_end].contains(row.grab_map_fn),
            "{}::{} must map the adapter's clamped stop through {} \
             (docs/widget_interactions.org, \"The panel-owned walk idiom\", law 2)",
            row.file,
            row.component,
            row.grab_map_fn
        );
    }
}

/// Law 3: every stop's cursor push fires INSIDE a `changed` handler of
/// the rowed component. Presence alone cannot pin this — the init seed
/// is not a push — so each hit is located by byte offset and must fall
/// within a `changed` handler's body.
#[test]
fn masked_panels_push_their_stop_cursors() {
    for row in MASK_WALK_PANELS {
        let src = Blanked::blank(&ui_source(row.file));
        let comp = row_component(&src, row);
        let body = comp.body_open + 1..comp.body_end;
        let changed = handler_bodies(&src, body.clone(), "changed");
        for push in row.cursor_pushes {
            let in_changed = src
                .text
                .match_indices(push)
                .map(|(at, _)| at)
                .filter(|&at| at >= body.start && at + push.len() <= body.end)
                .any(|at| {
                    changed
                        .iter()
                        .any(|range| at >= range.start && at + push.len() <= range.end)
                });
            assert!(
                in_changed,
                "{}::{} must publish its stop cursor inside a changed handler — \
                 the push `{}` never fires in one; a stop without a push \
                 desyncs the walk's wrap point (docs/widget_interactions.org, \
                 \"The panel-owned walk idiom\", law 3)",
                row.file, row.component, push
            );
        }
    }
}

/// Law 4 (the drift guard): every copy of the idiom under `ui/` lives
/// in a registered panel, under EITHER spelling the copy takes:
///
/// 1. the map-dispatched spelling — a `function grab-mask-control`
///    definition. EVERY occurrence is judged, by its enclosing
///    declared component, not by file: a registered file can still
///    host an unregistered sibling popover, and a file-level exemption
///    would wave it through;
/// 2. the inline-map spelling — a component declaring its own
///    `out property <int> watch-extent` (law 1) while carrying a
///    `changed watch-mask-nonce` edge (law 2) with the stop map
///    spelled inline (no grab-map function). The bare edge alone is
///    not a trigger: the single-stop fixed-grab family and the generic
///    host clamps carry a nonce edge deliberately outside the idiom —
///    but none of them owns a `watch-extent`, so the pair only
///    matches a walk copy.
///
/// A fourth copy cannot land silently under either spelling — it must
/// add its `MASK_WALK_PANELS` row in the same change.
#[test]
fn every_grab_map_lives_in_a_registered_panel() {
    const EXTENT_DECL_KEY: &str = "out property <int> watch-extent:";
    const NONCE_EDGE_KEY: &str = "changed watch-mask-nonce =>";
    let mut offenders = Vec::new();
    for path in all_ui_slint_files() {
        let source = std::fs::read_to_string(&path).expect("slint source readable");
        let blanked = Blanked::blank(&source);
        let comps = declared_components(&blanked);
        let rel = path
            .strip_prefix(ui_dir())
            .expect("path under ui/")
            .to_string_lossy()
            .into_owned();
        let registered = |comp: Option<&ComponentDecl>| match comp {
            Some(comp) => MASK_WALK_PANELS
                .iter()
                .any(|row| row.file == format!("ui/{rel}") && row.component == comp.name),
            None => false,
        };
        for (at, _) in blanked.text.match_indices(GRAB_MAP_KEY) {
            let enclosing = comps
                .iter()
                .find(|comp| at > comp.body_open && at < comp.body_end);
            if !registered(enclosing) {
                offenders.push(format!(
                    "ui/{rel}:{} defines a grab-mask-control map in {} outside \
                     the registry",
                    line_of(&blanked.text, at),
                    enclosing.map_or("<no declared component>", |comp| { comp.name.as_str() }),
                ));
            }
        }
        for comp in &comps {
            if registered(Some(comp)) {
                continue;
            }
            let body = normalized(&blanked.text[comp.body_open + 1..comp.body_end]);
            if body.contains(EXTENT_DECL_KEY) && body.contains(NONCE_EDGE_KEY) {
                offenders.push(format!(
                    "ui/{rel}:{} component {} carries the walk idiom inline \
                     ({EXTENT_DECL_KEY} + {NONCE_EDGE_KEY}) outside the registry",
                    line_of(&blanked.text, comp.name_start),
                    comp.name,
                ));
            }
        }
    }
    assert!(
        offenders.is_empty(),
        "register the new masked panel in MASK_WALK_PANELS — the panel-owned \
         walk idiom, docs/widget_interactions.org (a copy outside the registry \
         cannot be forced to carry the idiom's legs):\n{}",
        offenders.join("\n")
    );
}
