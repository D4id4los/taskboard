// SPDX-License-Identifier: AGPL-3.0-only

//! The widget-policy source inventory (#1412): the markup half of the
//! two hard rule sets the 2026-11-24 architecture review enforced only
//! by reviewers' greps.
//!
//! Rules scanned (`docs/widget_interactions.org`, design §5.1, coding
//! guidelines §5): a covered file may not introduce a hand-rolled
//! keyboard path (`key-pressed`), a hand-rolled activation/pointer
//! surface (`TouchArea {`), a bare keyboard scope (`FocusScope {`),
//! or a `visible:`-gated section (sections are gated by mount, never
//! by `visible:`).
//!
//! Covered boundary: `ui/*.slint` (the top-level windows/shell),
//! `ui/views/`, and `ui/compositions/`. `ui/widgets/` and the
//! sanctioned leaves (the review §4 list: button/checkbox/chip/
//! activation-stop/slider/multi-line-editor/dropdown ladders) are
//! exempt **by rule** — the widget directory is where the primitives
//! live — so the walk simply does not descend there.
//!
//! Two-sided honesty rule (`view_mount_inventory`'s shape):
//! 1. totality — every live site in a covered file is covered by an
//!    explicit exemption entry whose recorded site count matches the
//!    scan exactly;
//! 2. no stale exemptions — a count that dropped (the residue
//!    migrated) fails the gate so the entry is removed in the same
//!    commit; a count that rose fails it (a new violation has no
//!    entry).

use crate::source_scan::Blanked;
use std::collections::BTreeMap;
use std::path::PathBuf;

/// The scanned patterns (substring counts over the blanked source, so
/// comments and strings never vote).
const PATTERNS: &[&str] = &["key-pressed", "TouchArea {", "FocusScope {", "visible:"];

/// An exemption entry: every live site of `pattern` in `file` is
/// recorded, with the governing issue and the reason the rule does not
/// (yet) apply. `live_sites` is the honesty predicate — the scan must
/// count exactly this many.
struct Exemption {
    file: &'static str,
    pattern: &'static str,
    live_sites: usize,
    reason: &'static str,
}

const EXEMPTIONS: &[Exemption] = &[
    // -- The shell (app-window.slint) --------------------------------
    Exemption {
        file: "app-window.slint",
        pattern: "key-pressed",
        live_sites: 1,
        reason: "the root key-root capture interception point — the whole-view key tunnel of the keyboard architecture (review §4 trace); structural",
    },
    Exemption {
        file: "app-window.slint",
        pattern: "TouchArea {",
        live_sites: 8,
        reason: "shell pointer plumbing: window drag/backdrop surfaces and toolbar chrome hosts, not click affordances; the widget policy bans hand-rolled activation widgets, not pointer-drag plumbing (review §5)",
    },
    Exemption {
        file: "app-window.slint",
        pattern: "FocusScope {",
        live_sites: 1,
        reason: "the root key-root scope itself — the single structural keyboard entry (review §4)",
    },
    Exemption {
        file: "app-window.slint",
        pattern: "visible:",
        live_sites: 18,
        reason: "host-chrome visibility echoes (hover/focus indicators, transient overlays); the mount-not-visible law (guidelines §5) applies to section gating — the residue class #1350 tracks for the views",
    },
    // -- The second top-level window (alarm-window.slint) ------------
    Exemption {
        file: "alarm-window.slint",
        pattern: "key-pressed",
        live_sites: 1,
        reason: "the structurally-forced duplicated ladder — a separate top-level Window is invisible to the AppWindow capture (review §4 smell 1; #1360)",
    },
    Exemption {
        file: "alarm-window.slint",
        pattern: "TouchArea {",
        live_sites: 1,
        reason: "the alarm window's drag/positioning surface (review §4 smell 1; #1360)",
    },
    Exemption {
        file: "alarm-window.slint",
        pattern: "FocusScope {",
        live_sites: 1,
        reason: "the second window's keyboard scope — structurally forced (see key-pressed; #1360)",
    },
    // -- Compositions --------------------------------------------------
    Exemption {
        file: "compositions/action-menu.slint",
        pattern: "TouchArea {",
        live_sites: 1,
        reason: "backdrop-dismiss surface of the menu host (pointer plumbing, not an activation widget)",
    },
    Exemption {
        file: "compositions/action-menu.slint",
        pattern: "FocusScope {",
        live_sites: 1,
        reason: "the menu shell's focus host — hosts own walk arming, never key handlers (review §4; `docs/widget_interactions.org`)",
    },
    Exemption {
        file: "compositions/action-menu.slint",
        pattern: "visible:",
        live_sites: 1,
        reason: "row-state echoes (divider/scroll hints); not section gating",
    },
    Exemption {
        file: "compositions/board-bar.slint",
        pattern: "TouchArea {",
        live_sites: 1,
        reason: "bar drag surface (window move plumbing, not an activation widget)",
    },
    Exemption {
        file: "compositions/board-bar.slint",
        pattern: "visible:",
        live_sites: 1,
        reason: "degraded-sync badge echo; state echo, not section gating",
    },
    Exemption {
        file: "compositions/board-layout.slint",
        pattern: "TouchArea {",
        live_sites: 6,
        reason: "card drag-and-drop surfaces (the Flickable/press plumbing of the move gesture) — pointer-drag plumbing, not click affordances",
    },
    Exemption {
        file: "compositions/date-picker.slint",
        pattern: "TouchArea {",
        live_sites: 1,
        reason: "the grid's cell-press surface rides the widget ladder; host-side scope is the focus host (see FocusScope entry)",
    },
    Exemption {
        file: "compositions/date-picker.slint",
        pattern: "FocusScope {",
        live_sites: 1,
        reason: "the grid-scope keyboard host (the calendar is fully keyboard-operable through the keymap — review §4); structural",
    },
    Exemption {
        file: "compositions/focus-overlay.slint",
        pattern: "key-pressed",
        live_sites: 1,
        reason: "hand-rolled activation-block residue (#1350; review §5 row 3) — recorded so the pattern cannot spread, migrated by #1350",
    },
    Exemption {
        file: "compositions/focus-overlay.slint",
        pattern: "TouchArea {",
        live_sites: 2,
        reason: "hand-rolled activation-block residue (#1350; review §5 rows 3/10)",
    },
    Exemption {
        file: "compositions/focus-overlay.slint",
        pattern: "FocusScope {",
        live_sites: 1,
        reason: "hand-rolled activation-block residue (#1350; review §5 row 3)",
    },
    Exemption {
        file: "compositions/focus-overlay.slint",
        pattern: "visible:",
        live_sites: 2,
        reason: "phase-caption/switcher echoes; state echoes, not section gating",
    },
    Exemption {
        file: "compositions/habits.slint",
        pattern: "TouchArea {",
        live_sites: 1,
        reason: "habit drag/reorder surface (pointer plumbing)",
    },
    Exemption {
        file: "compositions/labels-overlay.slint",
        pattern: "TouchArea {",
        live_sites: 2,
        reason: "overlay backdrop-dismiss surfaces (pointer plumbing)",
    },
    Exemption {
        file: "compositions/labels-overlay.slint",
        pattern: "FocusScope {",
        live_sites: 1,
        reason: "the overlay's mask-walk focus host (hosts own walk arming; `docs/widget_interactions.org`)",
    },
    Exemption {
        file: "compositions/notification-surface.slint",
        pattern: "TouchArea {",
        live_sites: 1,
        reason: "surface drag/dismiss plumbing, not an activation widget",
    },
    Exemption {
        file: "compositions/recur-editor.slint",
        pattern: "FocusScope {",
        live_sites: 1,
        reason: "the editor's focus host (walk arming; `docs/widget_interactions.org`)",
    },
    Exemption {
        file: "compositions/rule-list.slint",
        pattern: "TouchArea {",
        live_sites: 1,
        reason: "list hover/press plumbing of the row ladder (see #1350 for the pressable-row migration class)",
    },
    Exemption {
        file: "compositions/search-palette.slint",
        pattern: "TouchArea {",
        live_sites: 1,
        reason: "overlay backdrop-dismiss surface (pointer plumbing)",
    },
    Exemption {
        file: "compositions/status-bar.slint",
        pattern: "TouchArea {",
        live_sites: 2,
        reason: "bar hover/press plumbing (kiosk posture surfaces)",
    },
    Exemption {
        file: "compositions/status-bar.slint",
        pattern: "FocusScope {",
        live_sites: 1,
        reason: "the bar's focus host (walk arming)",
    },
    Exemption {
        file: "compositions/status-bar.slint",
        pattern: "visible:",
        live_sites: 1,
        reason: "status echo; state echo, not section gating",
    },
    Exemption {
        file: "compositions/status-panel.slint",
        pattern: "visible:",
        live_sites: 5,
        reason: "per-row status echoes; state echoes, not section gating",
    },
    Exemption {
        file: "compositions/timer-setter.slint",
        pattern: "FocusScope {",
        live_sites: 1,
        reason: "the setter's focus host (walk arming)",
    },
    Exemption {
        file: "compositions/track-entries.slint",
        pattern: "TouchArea {",
        live_sites: 1,
        reason: "hand-rolled activation-block residue (#1350; review §5 rows 4/5)",
    },
    Exemption {
        file: "compositions/track-entries.slint",
        pattern: "FocusScope {",
        live_sites: 2,
        reason: "hand-rolled activation-block residue (#1350; review §5 rows 4/5)",
    },
    Exemption {
        file: "compositions/tracked-today.slint",
        pattern: "TouchArea {",
        live_sites: 1,
        reason: "hand-rolled activation-block residue (#1350; review §5 row 5)",
    },
    // -- Views -------------------------------------------------------
    Exemption {
        file: "views/board-view.slint",
        pattern: "FocusScope {",
        live_sites: 1,
        reason: "the view's focus-target scope (focus seam, no key handler — views never see keys)",
    },
    Exemption {
        file: "views/plan-next-day-view.slint",
        pattern: "FocusScope {",
        live_sites: 1,
        reason: "hand-rolled activation-block residue (#1350; review §5 rows 1/2)",
    },
    Exemption {
        file: "views/review-view.slint",
        pattern: "FocusScope {",
        live_sites: 1,
        reason: "the view's focus-target scope (no key handler)",
    },
    Exemption {
        file: "views/review-view.slint",
        pattern: "visible:",
        live_sites: 1,
        reason: "section echo; state echo, not section gating",
    },
    Exemption {
        file: "views/review-walk-overlay.slint",
        pattern: "visible:",
        live_sites: 1,
        reason: "walk-card echo; state echo, not section gating",
    },
    Exemption {
        file: "views/settings-view.slint",
        pattern: "FocusScope {",
        live_sites: 1,
        reason: "the view's focus-target scope (no key handler)",
    },
    Exemption {
        file: "views/stack-view.slint",
        pattern: "FocusScope {",
        live_sites: 1,
        reason: "the view's focus-target scope (no key handler)",
    },
    Exemption {
        file: "views/task-view.slint",
        pattern: "FocusScope {",
        live_sites: 1,
        reason: "the view's focus-target scope (no key handler)",
    },
    Exemption {
        file: "views/task-view.slint",
        pattern: "visible:",
        live_sites: 15,
        reason: "region echoes (editor insets, banners, scrolled-region hints); the mount-not-visible residue class is #1350's migration list",
    },
    Exemption {
        file: "views/today-view.slint",
        pattern: "TouchArea {",
        live_sites: 1,
        reason: "section hover/press plumbing (residue class #1350)",
    },
    Exemption {
        file: "views/today-view.slint",
        pattern: "FocusScope {",
        live_sites: 1,
        reason: "the view's focus-target scope (no key handler)",
    },
    Exemption {
        file: "views/today-view.slint",
        pattern: "visible:",
        live_sites: 1,
        reason: "section echoes; state echoes, not section gating",
    },
];

/// `ui/*.slint` (top-level) plus the views/ and compositions/ walks —
/// the same self-maintaining walk `view_mount_inventory` uses; the
/// `ui/widgets/` directory is exempt by rule and never scanned.
fn scanned_files() -> Vec<PathBuf> {
    let ui = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("ui");
    let mut files: Vec<PathBuf> = std::fs::read_dir(&ui)
        .expect("ui/ readable")
        .filter_map(|entry| {
            let path = entry.expect("dir entry").path();
            (path.extension().is_some_and(|ext| ext == "slint")).then_some(path)
        })
        .collect();
    for dir in ["views", "compositions"] {
        for entry in std::fs::read_dir(ui.join(dir)).expect("subdir readable") {
            files.push(entry.expect("dir entry").path());
        }
    }
    files.sort();
    files
}

/// The live `(file, pattern) → site count` map over the blanked
/// sources (comments and strings blanked by `source_scan::Blanked`,
/// so prose can never vote).
fn live_sites() -> BTreeMap<(String, &'static str), usize> {
    let mut counts = BTreeMap::new();
    let ui = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("ui");
    for path in scanned_files() {
        // The exemption keys are ui/-relative (`app-window.slint`,
        // `compositions/…`, `views/…`).
        let file = path
            .strip_prefix(&ui)
            .expect("scanned files live under ui/")
            .to_string_lossy()
            .into_owned();
        let blanked = Blanked::blank(&std::fs::read_to_string(&path).expect("source readable"));
        for pattern in PATTERNS {
            let count = blanked.text.matches(pattern).count();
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
fn the_widget_policy_inventory_is_total_and_stale_free() {
    let live = live_sites();
    for (file, pattern) in live.keys() {
        let entry = EXEMPTIONS
            .iter()
            .find(|entry| entry.file == file.as_str() && entry.pattern == *pattern)
            .unwrap_or_else(|| {
                panic!(
                    "a {pattern} site in {file} has no exemption entry — \
                     the widget policy forbids it there (`docs/widget_interactions.org`); \
                     either move the site to ui/widgets/ or record an explicit, \
                     issue-linked exemption"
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
        assert!(
            observed > 0,
            "stale exemption: {} in {} no longer has live sites — \
             remove the entry in the same commit that migrated the residue ({})",
            entry.pattern,
            entry.file,
            entry.reason
        );
        assert_eq!(
            observed, entry.live_sites,
            "the exemption count for {} in {} is stale",
            entry.pattern, entry.file
        );
    }
}
