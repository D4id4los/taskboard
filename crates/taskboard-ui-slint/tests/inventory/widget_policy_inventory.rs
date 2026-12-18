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

use crate::inventory_common::ExemptionRow;
use crate::source_scan::Blanked;
use std::collections::BTreeMap;
use std::path::PathBuf;

/// The scanned patterns (substring counts over the blanked source, so
/// comments and strings never vote).
const PATTERNS: &[&str] = &["key-pressed", "TouchArea {", "FocusScope {", "visible:"];

/// Every live site of the scanned patterns, one row per class.
/// The rows are single-line tuples on purpose (the Sonar
/// duplication gate normalizes string literals, so a verbose
/// struct table reads as one huge duplicated token run); the
/// per-row reasons are the prose below.
///
///   `app-window.slint` × `key-pressed` × 1 — the root key-root capture interception point — the whole-view key tunnel of the keyboard architecture (review §4 trace); structural
///   `app-window.slint` × `TouchArea {` × 0 — the last site (the board-color swatch's hand-rolled activation row) retired by the #1446 assembly mount: the strip's body is the shared `ColourPickerAssembly`, whose per-swatch touches live inside the widget library (the `widget_policy` ban covers the app-window/composition surface, not the exempt `ui/widgets/`); the count's history: 8→7 when #1693 retired `undo-picker-backdrop` onto `ModalDialogHost`, 7→6 when Batch 3b #1406 retired `focus-overlay-backdrop` onto `ModalDialogHost`, 6→5 when #1406 retired `menu-backdrop` onto `AnchoredOverlayHost`, 5→1 when #1406 retired the habit-pause four-strip band onto `AnchoredOverlayHost`'s `on-anchor` placement, 1→0 with the mount
///   `app-window.slint` × `FocusScope {` × 2 — the root key-root scope (the single structural keyboard entry, review §4) and the board colour strip's mask-walk focus host (the #1446 operator ruling 2026-12-12: the labels panel's `panel-scope` idiom at the strip mount — the arm-time focus lands on the scope, the entry field is walk stop 1; hosts own walk arming, `docs/widget_interactions.org`)
///   `app-window.slint` × `visible:` × 22 — host-chrome visibility echoes (hover/focus indicators, transient overlays) plus the audio chip's forward pair (`audio-chip-visible` binding + property, #1322) and the tracking pill's echo pair (M2b ruling 41b: the `tracking-pill-visible` property + the Toolbar mount's forward binding — the names carry the substrings; the pill's real gates are the adapter fold's kiosk bit and the derived `tracking-pill-shown` breakpoint binding, not `visible:` section gating); the mount-not-visible law (guidelines §5) applies to section gating — the residue class #1350 tracks for the views
///   `alarm-window.slint` × `key-pressed` × 1 — the structurally-forced duplicated ladder — a separate top-level `Window` is invisible to the `AppWindow` capture (review §4 smell 1; #1360)
///   `alarm-window.slint` × `TouchArea {` × 1 — the alarm window's drag/positioning surface (review §4 smell 1; #1360)
///   `alarm-window.slint` × `FocusScope {` × 1 — the second window's keyboard scope — structurally forced (see key-pressed; #1360)
///   `compositions/action-menu.slint` × `TouchArea {` × 1 — backdrop-dismiss surface of the menu host (pointer plumbing, not an activation widget)
///   `compositions/action-menu.slint` × `FocusScope {` × 1 — the menu shell's focus host — hosts own walk arming, never key handlers (review §4; `docs/widget_interactions.org`)
///   `compositions/action-menu.slint` × `visible:` × 1 — row-state echoes (divider/scroll hints); not section gating
///   `compositions/board-bar.slint` × `TouchArea {` × 1 — bar drag surface (window move plumbing, not an activation widget)
///   `compositions/board-bar.slint` × `visible:` × 1 — degraded-sync badge echo; state echo, not section gating
///   `compositions/board-ceremony-letter.slint` × `visible:` × 1 — the `ConfirmStrip`'s `confirm-visible:` knob name carries the substring (#1463, ruling 44b — the letter delegates its strip to the widget): the letter's own strip has no `visible:` binding; the mount-not-visible law holds
///   `compositions/board-layout.slint` × `TouchArea {` × 6 — card drag-and-drop surfaces (the Flickable/press plumbing of the move gesture) — pointer-drag plumbing, not click affordances
///   `compositions/date-picker.slint` × `TouchArea {` × 1 — the grid's cell-press surface rides the widget ladder; host-side scope is the focus host (see `FocusScope` entry)
///   `compositions/date-picker.slint` × `FocusScope {` × 1 — the grid-scope keyboard host (the calendar is fully keyboard-operable through the keymap — review §4); structural
///   `compositions/focus-overlay.slint` × `key-pressed` × 1 — hand-rolled activation-block residue (#1350; review §5 row 3) — recorded so the pattern cannot spread, migrated by #1350
///   `compositions/focus-overlay.slint` × `TouchArea {` × 2 — hand-rolled activation-block residue (#1350; review §5 rows 3/10)
///   `compositions/focus-overlay.slint` × `FocusScope {` × 1 — hand-rolled activation-block residue (#1350; review §5 row 3)
///   `compositions/focus-overlay.slint` × `visible:` × 2 — phase-caption/switcher echoes; state echoes, not section gating
///   `compositions/habits.slint` × `TouchArea {` × 1 — habit drag/reorder surface (pointer plumbing)
///   `compositions/labels-overlay.slint` × `TouchArea {` × 2 — overlay backdrop-dismiss surfaces (pointer plumbing)
///   `compositions/labels-overlay.slint` × `FocusScope {` × 1 — the overlay's mask-walk focus host (hosts own walk arming; `docs/widget_interactions.org`)
///   `compositions/notification-surface.slint` × `TouchArea {` × 1 — surface drag/dismiss plumbing, not an activation widget
///   `compositions/recur-editor.slint` × `FocusScope {` × 1 — the editor's focus host (walk arming; `docs/widget_interactions.org`)
///   `compositions/rule-list.slint` × `TouchArea {` × 1 — list hover/press plumbing of the row ladder (see #1350 for the pressable-row migration class)
///   `compositions/search-palette.slint` × `TouchArea {` × 1 — overlay backdrop-dismiss surface (pointer plumbing)
///   `compositions/status-bar.slint` × `TouchArea {` × 2 — bar hover/press plumbing (kiosk posture surfaces)
///   `compositions/status-bar.slint` × `FocusScope {` × 1 — the bar's focus host (walk arming)
///   `compositions/status-bar.slint` × `visible:` × 1 — status echo; state echo, not section gating
///   `compositions/status-panel.slint` × `visible:` × 6 — per-row status echoes plus the Audio row's failure-posture hide (#1322 — the row is diagnostics, hidden only when the query failed); state echoes, not section gating
///   `compositions/timer-setter.slint` × `FocusScope {` × 1 — the setter's focus host (walk arming)
///   `compositions/track-entries.slint` × `TouchArea {` × 1 — hand-rolled activation-block residue (#1350; review §5 rows 4/5)
///   `compositions/track-entries.slint` × `FocusScope {` × 2 — hand-rolled activation-block residue (#1350; review §5 rows 4/5)
///   `compositions/tracked-today.slint` × `TouchArea {` × 1 — hand-rolled activation-block residue (#1350; review §5 row 5)
///   `compositions/toolbar.slint` × `TouchArea {` × 1 — the tracking pill's stop square (M2b ruling 41b, D-2): the status bar's stop block verbatim — the D-T16 bare-TouchArea precedent (a focused chrome `IconButton` would swallow the single key path's keys; the a11y button role + pointer affordance ride the `TouchArea`)
///   `compositions/toolbar.slint` × `visible:` × 1 — the tracking pill's mount-condition echo (M2b ruling 41b, D-1: `root.tracking-pill-visible` — the name carries the substring; the pill's real gates are the adapter fold's kiosk bit and the compact mount condition, a mount gate not a `visible:`-gated section)
///   `views/board-view.slint` × `FocusScope {` × 1 — the view's focus-target scope (focus seam, no key handler — views never see keys)
///   `views/plan-next-day-view.slint` × `FocusScope {` × 1 — hand-rolled activation-block residue (#1350; review §5 rows 1/2)
///   `views/review-view.slint` × `FocusScope {` × 1 — the view's focus-target scope (no key handler)
///   `views/review-view.slint` × `visible:` × 1 — section echo; state echo, not section gating
///   `views/review-walk-overlay.slint` × `visible:` × 1 — walk-card echo; state echo, not section gating
///   `views/settings-view.slint` × `visible:` × 5 — the audio caption's property-name substrings only (`audio-gated-visible`, #1322) plus the roaming divergence lane's three property-name substrings (#701: the `RoamingRowFacts.adopt-visible` field declaration, the `roaming-banner-visible` model property, and the `RoamingFactsLine`'s `if … adopt-visible:` Adopt-pick mount — a mount condition, not a `visible:` binding): every row mounts via `if` conditionals, no `visible:` binding exists — the mount-not-visible law holds
///   `views/settings-view.slint` × `FocusScope {` × 1 — the view's focus-target scope (no key handler)
///   `views/stack-view.slint` × `FocusScope {` × 1 — the view's focus-target scope (no key handler)
///   `views/task-view.slint` × `FocusScope {` × 1 — the view's focus-target scope (no key handler)
///   `views/task-view.slint` × `visible:` × 7 — 6 model-struct field declarations (`*-visible:`/`visible:` names carrying the substring) + the deliberate `done-box` visibility slot (ruling 45b/#1464: the reserved header slot keeps the title column aligned between ordinary and tracker tasks; the habit variant's enclosing row unmounts wholesale) — the 8 deferred `visible:` gates converted to `if` mounts (#1464/#1576, M3a)
///   `views/today-view.slint` × `TouchArea {` × 1 — section hover/press plumbing (residue class #1350)
///   `views/today-view.slint` × `FocusScope {` × 1 — the view's focus-target scope (no key handler)
///   `views/today-view.slint` × `visible:` × 1 — section echoes; state echoes, not section gating
const EXEMPTIONS: &[ExemptionRow] = &[
    ("app-window.slint", "key-pressed", 1),
    ("app-window.slint", "FocusScope {", 2),
    ("app-window.slint", "visible:", 22),
    ("alarm-window.slint", "key-pressed", 1),
    ("alarm-window.slint", "TouchArea {", 1),
    ("alarm-window.slint", "FocusScope {", 1),
    ("compositions/action-menu.slint", "TouchArea {", 1),
    ("compositions/action-menu.slint", "FocusScope {", 1),
    ("compositions/action-menu.slint", "visible:", 1),
    ("compositions/board-bar.slint", "TouchArea {", 1),
    ("compositions/board-bar.slint", "visible:", 1),
    ("compositions/board-ceremony-letter.slint", "visible:", 1),
    ("compositions/board-layout.slint", "TouchArea {", 6),
    ("compositions/date-picker.slint", "TouchArea {", 1),
    ("compositions/date-picker.slint", "FocusScope {", 1),
    ("compositions/focus-overlay.slint", "key-pressed", 1),
    ("compositions/focus-overlay.slint", "TouchArea {", 2),
    ("compositions/focus-overlay.slint", "FocusScope {", 1),
    ("compositions/focus-overlay.slint", "visible:", 2),
    ("compositions/habits.slint", "TouchArea {", 1),
    ("compositions/labels-overlay.slint", "TouchArea {", 2),
    ("compositions/labels-overlay.slint", "FocusScope {", 1),
    ("compositions/notification-surface.slint", "TouchArea {", 1),
    ("compositions/recur-editor.slint", "FocusScope {", 1),
    ("compositions/rule-list.slint", "TouchArea {", 1),
    ("compositions/search-palette.slint", "TouchArea {", 1),
    ("compositions/status-bar.slint", "TouchArea {", 2),
    ("compositions/status-bar.slint", "FocusScope {", 1),
    ("compositions/status-bar.slint", "visible:", 1),
    ("compositions/status-panel.slint", "visible:", 6),
    ("compositions/timer-setter.slint", "FocusScope {", 1),
    ("compositions/track-entries.slint", "TouchArea {", 1),
    ("compositions/track-entries.slint", "FocusScope {", 2),
    ("compositions/tracked-today.slint", "TouchArea {", 1),
    ("compositions/toolbar.slint", "TouchArea {", 1),
    ("compositions/toolbar.slint", "visible:", 1),
    ("views/board-view.slint", "FocusScope {", 1),
    ("views/plan-next-day-view.slint", "FocusScope {", 1),
    ("views/review-view.slint", "FocusScope {", 1),
    ("views/review-view.slint", "visible:", 1),
    ("views/review-walk-overlay.slint", "visible:", 1),
    ("views/settings-view.slint", "visible:", 5),
    ("views/settings-view.slint", "FocusScope {", 1),
    ("views/stack-view.slint", "FocusScope {", 1),
    ("views/task-view.slint", "FocusScope {", 1),
    ("views/task-view.slint", "visible:", 7),
    ("views/today-view.slint", "TouchArea {", 1),
    ("views/today-view.slint", "FocusScope {", 1),
    ("views/today-view.slint", "visible:", 1),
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
    crate::inventory_common::assert_total_and_stale_free(
        &live,
        EXEMPTIONS,
        "the widget policy (docs/widget_interactions.org, design §5.1, guidelines §5): a covered file carries no hand-rolled key path, activation surface, bare scope, or visible:-gated section",
    );
    // The stale-half's extra leg: a widget-policy entry whose residue
    // migrated must leave in the same commit (a zero-count row is
    // stale even though the count comparison above is symmetric).
    for entry in EXEMPTIONS {
        let observed = live
            .get(&((entry.0).to_owned(), entry.1))
            .copied()
            .unwrap_or(0);
        assert!(
            observed > 0,
            "stale exemption: {} in {} no longer has live sites — \
             remove the entry in the same commit that migrated the residue \
             (its reason lives in the EXEMPTIONS doc comment)",
            entry.1,
            entry.0
        );
    }
}
