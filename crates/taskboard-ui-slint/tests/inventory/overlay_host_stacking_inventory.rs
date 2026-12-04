// SPDX-License-Identifier: AGPL-3.0-only

//! The window-level overlay-host stacking inventory (#1254 stage A,
//! the M3b overlay-stacking-contract plan's sweep deliverable): the
//! exhaustive, typed inventory of every window-level overlay host
//! mount in `ui/app-window.slint`, their sanctioned source order (the
//! z-order law: later mount = hit-tested first), and the stacked-pair
//! truth table — which hosts can co-open, and for each co-open pair
//! whether the later host's underlay consumes the clicks aimed at the
//! earlier host's panel.
//!
//! Stage A pins the CURRENT behavior where it is the sanctioned
//! grammar; the table's `relation` column names today's mechanism,
//! never the ruled contract. (The operator has since ruled R-1 —
//! 2026-12-04, the hybrid — and stage B's chunks re-write the rows
//! to the ruled relations; until each flip lands, this table stays
//! the record of what actually runs.)
//! The behavior halves live in the sibling journeys
//! (`m3b_overlay_stacking_journeys`); the doc annex lives in
//! `docs/widget_interactions.org` ("Stacked window-level overlay
//! hosts", the stage-A record — the law text lands in chunk B4).
//!
//! Structural scanning only (no platform init) — `source_scan`'s
//! blanked-source matcher, so comments and string literals never
//! vote and the assertions are whitespace-tolerant.

use crate::source_scan::Blanked;
use std::path::PathBuf;

fn blanked_ui(filename: &str) -> Blanked {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("ui")
        .join(filename);
    let src = std::fs::read_to_string(path).expect("the ui source reads");
    Blanked::blank(&src)
}

fn blanked_rust(relative: &str) -> Blanked {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join(relative);
    let src = std::fs::read_to_string(path).expect("the source reads");
    Blanked::blank(&src)
}

/// The `key-root := FocusScope` body span in the blanked app-window
/// source — the whole window-level host family mounts inside it, so
/// every scan below is bounded by it (imports and the pre-chrome
/// declarations can never vote).
pub(crate) fn key_root_span(src: &Blanked) -> (usize, usize) {
    let marker = "key-root := FocusScope";
    let head = src
        .text
        .find(marker)
        .expect("key-root := FocusScope exists in app-window.slint");
    let open = src.text[head..]
        .find('{')
        .map(|off| head + off)
        .expect("the key-root body opens");
    let body = src.body(open).expect("the key-root body is balanced");
    (body.start, body.end)
}

/// The balanced block that opens at the first `{` at or after `at`
/// (a mount head's own body, an effect arm's body).
fn block_after(src: &Blanked, at: usize) -> (usize, usize) {
    let open = src.text[at..]
        .find('{')
        .map(|off| at + off)
        .expect("a block opens after the anchor");
    let body = src.body(open).expect("the block is balanced");
    (body.start, body.end)
}

/// A host-family instantiation head inside `span` (the byte offsets
/// of `Name {` occurrences). Only the four window-level host-family
/// names are scanned — plain elements inside panels are out of
/// boundary, and the import block lives outside key-root.
pub(crate) fn host_heads(src: &Blanked, span: (usize, usize), name: &str) -> Vec<usize> {
    let mut out = Vec::new();
    let mut from = span.0;
    while let Some(rel) = src.text[from..span.1].find(name) {
        let at = from + rel;
        from = at + name.len();
        // The head must be followed by `{` (whitespace-tolerant).
        let rest = &src.text[at + name.len()..span.1];
        let brace = rest.find('{').unwrap_or(rest.len());
        if !rest[..brace].chars().all(char::is_whitespace) {
            continue;
        }
        out.push(at);
    }
    out
}

fn count(src: &Blanked, needle: &str) -> usize {
    src.text.matches(needle).count()
}

/// The swept mount order: the host-family head sequence inside
/// key-root, per mount site in source order. Every entry names the
/// site (the swept identity) and the head text the scan matches.
/// #1254 stage A's exhaustive sweep (the M3b plan's fact 4, extended
/// to the mounts the fact compressed: recur editor, export dialog,
/// habit history, review walk + its abort confirm, the tooltip
/// panel, and the drag ghost — the last two are non-hosts and are
/// pinned by the trailing-window law, not by a host head).
const SWEPT_ORDER: &[&str] = &[
    // M1: the due/scheduled editor (task-detail gate).
    "AnchoredOverlayHost",
    // M2: the date picker, re-anchored on the editor panel (#1206).
    "AnchoredOverlayHost",
    // The habit pause editor (the on-anchor placement).
    "AnchoredOverlayHost",
    // The habit quota popover.
    "AnchoredOverlayHost",
    // The timer setter popover.
    "AnchoredOverlayHost",
    // The track-entries panel (task-detail gate).
    "AnchoredOverlayHost",
    // The track-entries modal (the non-task-detail twin mount).
    "ModalDialogHost",
    // The track form's date grid (anchored INSIDE the panel).
    "AnchoredOverlayHost",
    // The labels overlay (detail mount).
    "ModalDialogHost",
    // The labels overlay (board mount).
    "ModalDialogHost",
    // The board color strip.
    "AnchoredOverlayHost",
    // The time-field quick-list flyout (one host, four sites).
    "AnchoredOverlayHost",
    // The action menu host.
    "AnchoredOverlayHost",
    // The menu-host's own ActionMenu child (the root panel page).
    "ActionMenu",
    // The fly-out ActionMenu (NOT a host — underlay-free, shares the
    // menu host's underlay).
    "ActionMenu",
    // The undo branch picker (scrim: false).
    "ModalDialogHost",
    // The capture overlay (edit kind).
    "ModalDialogHost",
    // The recurrence editor (edit kind).
    "ModalDialogHost",
    // The export dialog (confirm kind).
    "ModalDialogHost",
    // The search palette (confirm kind).
    "ModalDialogHost",
    // The habit history dialog (confirm kind).
    "ModalDialogHost",
    // The review walk (confirm kind).
    "ModalDialogHost",
    // The walk's abort confirm (the sanctioned nested stack).
    "ModalDialogHost",
    // The concentration overlay (confirm kind).
    "ModalDialogHost",
    // The ONE generic dropdown flyout mount — deliberately last host
    // (#813): dropdown flyouts hosted inside modal dialogs paint and
    // hit-test above the modal scrim.
    "AnchoredOverlayHost",
    // The tooltip panel (NOT a host — no TouchArea, clicks pass
    // through).
    "TooltipPanel",
];

/// The named host sites the mount-order law pins by identity (the
/// sites whose element names carry meaning beyond the host family),
/// in swept order.
const SWEPT_NAMED_SITES: &[&str] = &[
    "editor-overlay",
    "habits-pause-host",
    "track-entries-host",
    "track-entries-modal-host",
    "track-grid-host",
    "board-color-host",
    "flyout-host",
    "menu-host",
    "dropdown-host",
];

#[test]
fn every_window_level_host_mounts_in_the_swept_source_order() {
    let src = blanked_ui("app-window.slint");
    let span = key_root_span(&src);

    // The host-family head sequence inside key-root, in source order.
    let mut heads: Vec<(usize, &str)> = Vec::new();
    for name in [
        "AnchoredOverlayHost",
        "ModalDialogHost",
        "ActionMenu",
        "TooltipPanel",
    ] {
        for at in host_heads(&src, span, name) {
            heads.push((at, name));
        }
    }
    heads.sort_unstable_by_key(|(at, _)| *at);

    let got: Vec<&str> = heads.iter().map(|(_, name)| *name).collect();
    assert_eq!(
        got, SWEPT_ORDER,
        "the window-level host mount order drifted: every pair row's \
         stacking verdict below is keyed to this order (later mount = \
         hit-tested first); re-run the #1254 sweep before touching it"
    );

    // The named sites all exist inside key-root, in ascending source
    // order (identity pins on the swept sites).
    let mut named_anchors = Vec::new();
    for name in SWEPT_NAMED_SITES {
        let marker = format!("{name} :=");
        let at = src.text[span.0..span.1]
            .find(&marker)
            .unwrap_or_else(|| panic!("the named site {name} := exists in key-root"))
            + span.0;
        named_anchors.push(at);
    }
    let mut sorted = named_anchors.clone();
    sorted.sort_unstable();
    assert_eq!(
        named_anchors, sorted,
        "the named host sites drifted out of the swept order"
    );

    // The #813 order law's tested fact: the LAST host head (the
    // dropdown mount) belongs to dropdown-host — only the tooltip
    // panel and the drag ghost follow it.
    let last_host_head = heads
        .iter()
        .filter(|(_, name)| *name != "TooltipPanel")
        .map(|(at, _)| *at)
        .max()
        .expect("host heads exist");
    let tail = &src.text[span.0..last_host_head];
    let name_at = tail
        .rfind("dropdown-host :=")
        .expect("dropdown-host := precedes the last host head")
        + "dropdown-host :=".len();
    assert!(
        tail[name_at..].chars().all(char::is_whitespace),
        "the last host head is dropdown-host's mount (the #813 \
         modal-over-dropdown order)"
    );
}

/// The stacked-pair truth table: every pair of window-level hosts
/// that can co-open (or the exclusivity law that keeps a pair from
/// co-opening), keyed to the mount order above. The `relation`
/// vocabulary is today's mechanism (stage A pins reality; the RULED
/// contract is R-1, pending — nothing here pre-empts it):
///
/// - `ReAnchored`: the newer host anchors on the older host's
///   realized panel rect (the #1206 keep-alive) — the newer panel is
///   disjoint from the older panel by construction (G-2), the newer
///   UNDERLAY still consumes a raw click aimed at the older panel
///   (two-click path), and the older panel's affordances act through
///   the click-equivalence seam.
/// - `AnchoredInsideOlder`: the newer host anchors at a rect INSIDE
///   the older host's panel (it must sit there — no re-anchor can
///   express the need); same two-click consumption shape.
/// - `OrderSanctioned`: the newer host is deliberately mounted after
///   the older host's family (#813) so its panel hit-tests above the
///   older host's scrim; clicks on the newer panel act, clicks
///   elsewhere resolve through the newer host's underlay/scrim.
/// - `SharedUnderlay`: the newer element is not a host (no underlay
///   of its own); it shares the older host's underlay.
/// - `ExclusiveByFlow`: the flow machine holds ONE flow at a time
///   (the Flow enum's XOR law, `view_state.rs`), so the flow-armed
///   hosts can never co-open.
/// - `ExclusiveByMountCondition`: the two mounts' `if` conditions are
///   complementary (a view gate), so they can never co-open.
/// - `ExclusiveByAdapter`: an adapter seam closes one host when the
///   other opens (the modal-takeover arms) — asserted against the
///   adapter source below.
/// - `ExclusiveByPointerGrammar`: no adapter cross-close exists (the
///   scans below prove its absence) and neither popover's OWN opener
///   can run while the other is armed: every opener is a pointer
///   click at a site OUTSIDE the other host's absorbing area, so the
///   first host's underlay consumes the second opener's click (the
///   light-dismiss law) before the second host can arm. Scoped to
///   the direct opener face: a co-open may still arrive INDIRECTLY,
///   through a chord-opened host interposed above both (see
///   `StackedAccepted` — the quota vs timer-setter row is the
///   instance).
/// - `ExclusiveByMask` (the stage-3 revision's relation): the older
///   host's arming key head is a TOTAL mask (`presets.rs`'s masks
///   list) — the resolver's visible chain truncates at it
///   (`Keymap::visible_chain`, D11/D12), so no Global-bound chord
///   resolves while it is armed, and the pointer route is
///   underlay-exclusive the same way: no co-open route exists at
///   all.
/// - `StackedAccepted`: a co-open route exists — a Global-bound
///   chord resolving over the older host's chain (the host arms NO
///   mask, so the chain keeps `Global`) — and the later host's
///   underlay/scrim consumes clicks aimed at the older host's panel
///   (two-click path) — today's grammar, the R-1 evidence. The route
///   may also run INTERPOSED through the chord-opened host: the menu
///   over the armed setter lists the quota row, whose arm re-arms
///   the row subject for the one dispatch, so the quota arms while
///   the setter stays.
///
/// Single-host complements recorded by the sweep (not pair rows):
/// the habit-pause host mounts `on-anchor` (its four light-dismiss
/// strips band the anchor complement; clicks INSIDE the anchor rect
/// pass through to the live fields — the one non-absorbing host);
/// the tooltip panel and the drag ghost carry no `TouchArea` (they
/// consume no clicks); the drag ghost's own doc states the flow-XOR
/// ("no other overlay can be open while a drag is").
const PAIR_TABLE: &[(&str, &str, &str, &str)] = &[
    // The #1206 pair: editor + picker, sanctioned via re-anchor.
    (
        "editor-overlay",
        "date-picker",
        "ReAnchored",
        "the picker mounts on DatePickerFacts.picker-anchor-* (the \
         editor panel's mirrored rect); the underlay consumes \
         editor-panel clicks (two-click), the affordances act through \
         the seam",
    ),
    // The discriminating pair (US-2): track panel + grid.
    (
        "track-entries-host",
        "track-grid-host",
        "AnchoredInsideOlder",
        "the grid anchors at TrackPanelFacts.form-grid-anchor-* (the \
         date row INSIDE the panel); the underlay consumes panel \
         clicks (two-click) — the R-1 discriminating pair",
    ),
    // The sweep's second live instance of the same mechanism: the
    // non-task-detail modal twin mounts with the same grid.
    (
        "track-entries-modal-host",
        "track-grid-host",
        "AnchoredInsideOlder",
        "the same grid mount over the modal twin (the twin mounts' \
         gates are complementary per view, the grid's own gate is \
         view-blind)",
    ),
    // The #813 pair: modal dialogs + the generic dropdown host.
    (
        "modal-dialog-hosts",
        "dropdown-host",
        "OrderSanctioned",
        "dropdown-host mounts after every ModalDialogHost (#813); the \
         only modal-embedded consumer is capture-target; flyout rows \
         act above the scrim",
    ),
    // The menu's fly-out: underlay-free, shares the menu host's.
    (
        "menu-host",
        "fly-out ActionMenu",
        "SharedUnderlay",
        "the fly-out is a plain element (no TouchArea of its own \
         outside its rows); its dead space falls to the menu host's \
         underlay (dismisses the whole menu)",
    ),
    // The sanctioned nested stack: walk abort confirm above the walk.
    (
        "review-walk",
        "walk-abort-confirm",
        "OrderSanctioned",
        "the abort confirm mounts only while the walk is open (its \
         gate is the walk's open bit AND abort-confirm)",
    ),
    // The quota's TOTAL mask (the stage-3 revision's re-verdict of
    // the original sweep's StackedAccepted claim — the journey
    // oracle refuted it): the resolver's visible chain truncates at
    // the HabitQuota head, so no Global chord resolves while the
    // quota is armed, and the pointer route is underlay-exclusive
    // the same way (the hamburger click dismisses the quota). No
    // co-open route exists.
    (
        "habits-quota",
        "menu-host",
        "ExclusiveByMask",
        "the quota's arming head HabitQuota is a total mask \
         (presets' masks list; visible_chain truncates to \
         [HabitQuota]) — AppMenu's Global chord never resolves; the \
         pointer route eats the hamburger click (the quota's \
         underlay)",
    ),
    (
        "habits-quota",
        "undo-picker",
        "ExclusiveByMask",
        "the same total-mask truncation blocks AppUndoBranches; the \
         picker's only opener is the chord, so no route exists",
    ),
    // The chord route over the SETTER (the stage-3 review's sweep
    // revision): the setter arms no masking key head at all, so the
    // same Global chords resolve over the plain view chain — and no
    // takeover arm closes the setter. The two rows below are the
    // pinned instances; EVERY Global-bound opener rides the same
    // route (export dialog, palette, the flow chords — each a newer
    // overlay over the armed setter), the full enumeration owned by
    // the implementation plan's B3 UNVERIFIED row.
    (
        "timer-setter",
        "menu-host",
        "StackedAccepted",
        "AppMenu's Global chord resolves over the setter (no mask \
         exists to retain or block it); the OpenMenu settle never \
         touches the setter — the menu's underlay consumes the \
         setter's clicks (two-click)",
    ),
    (
        "timer-setter",
        "undo-picker",
        "StackedAccepted",
        "AppUndoBranches' Global chord resolves over the setter; the \
         UndoBranchesOpen arm closes only the shell menu — the \
         picker's invisible scrim consumes the setter's clicks \
         (two-click)",
    ),
    // The exclusivity row (the stage-3 revision's re-verdict): the
    // direct opener route is exclusive, but the menu-over-armed-
    // setter interposes a co-open route — riding the SETTER's
    // masklessness, never the quota's (its own mask blocks every
    // chord while IT is armed).
    (
        "habits-quota",
        "timer-setter",
        "StackedAccepted",
        "the DIRECT pointer route is exclusive (each popover's own \
         opener is inert while the other is armed — the pinned \
         us4_s1 face; no adapter cross-close exists, the scans \
         below), and the quota's own mask blocks every chord while \
         the quota is armed — but the menu over the armed SETTER \
         lists the quota row whose arm re-arms the row subject for \
         its one dispatch: the quota arms while the setter stays \
         (the journey pins the chord stack; B3's closes-the-other \
         converts this row to ExclusiveByAdapter)",
    ),
    (
        "track-entries-host",
        "track-entries-modal-host",
        "ExclusiveByMountCondition",
        "complementary view gates (task-detail vs !task-detail)",
    ),
    (
        "labels-detail",
        "labels-board",
        "ExclusiveByMountCondition",
        "complementary view gates (task-detail vs board)",
    ),
    (
        "menu-host",
        "dropdown-host",
        "ExclusiveByAdapter",
        "the OpenMenu arm closes DropdownFacts (the modal-takeover \
         trio; asserted in effects.rs below)",
    ),
    (
        "menu-host",
        "undo-picker",
        "ExclusiveByAdapter",
        "the UndoBranchesOpen arm closes the shell menu (asserted in \
         shell.rs below)",
    ),
];

const RELATION_VOCABULARY: [&str; 10] = [
    "ReAnchored",
    "AnchoredInsideOlder",
    "OrderSanctioned",
    "SharedUnderlay",
    "ExclusiveByFlow",
    "ExclusiveByMountCondition",
    "ExclusiveByAdapter",
    "ExclusiveByMask",
    "ExclusiveByPointerGrammar",
    "StackedAccepted",
];

#[test]
fn the_stacked_pair_truth_table_carries_the_swept_relations() {
    // The deliverable: the table above is exhaustive over the mount
    // order's co-open candidates and exclusivity pairs. Every
    // relation names today's mechanism; none pre-states the R-1
    // ruling. The load-bearing bases are asserted below; the
    // behavior verdicts are the sibling journeys' pins.
    assert!(
        PAIR_TABLE.len() >= 10,
        "the sweep's pair table is present (the M3b plan's fact 6 \
         pairs plus the sweep's settled candidates)"
    );
    for (older, newer, relation, basis) in PAIR_TABLE {
        assert!(!older.is_empty() && !newer.is_empty());
        assert!(!basis.is_empty(), "row {older}/{newer} carries its basis");
        assert!(
            RELATION_VOCABULARY.contains(relation),
            "row {older}/{newer} uses the swept relation vocabulary"
        );
    }
}

#[test]
fn the_reanchored_and_inside_older_pairs_read_their_anchor_mirrors() {
    let src = blanked_ui("app-window.slint");

    // The #1206 keep-alive: the editor overlay's mount publishes its
    // realized panel rect into the picker-anchor facts.
    let editor_at = src
        .text
        .find("editor-overlay := AnchoredOverlayHost")
        .expect("the editor overlay mount exists");
    let editor_block = block_after(&src, editor_at);
    let editor_body = &src.text[editor_block.0..editor_block.1];
    assert!(
        editor_body.contains("AnchorMirror") && editor_body.contains("picker-anchor-x"),
        "the editor mount publishes the picker-anchor keep-alive (#1206)"
    );

    // The M2 picker mount reads the published rect, inside its own
    // host mount.
    let picker_read = src
        .text
        .find("DatePickerFacts.picker-anchor-x")
        .expect("the picker mount reads the published rect");
    let mount_head = src.text[..picker_read]
        .rfind("AnchoredOverlayHost {")
        .expect("the picker mount head precedes the anchor read");
    assert!(
        mount_head > editor_at,
        "the picker mount sits AFTER the editor mount (the underlay \
         order the pair's verdict rides)"
    );

    // The track grid mount reads the date-row mirror (the anchor
    // INSIDE the panel — the discriminating pair's mechanism).
    let grid_at = src
        .text
        .find("track-grid-host := AnchoredOverlayHost")
        .expect("the track grid mount exists");
    let grid_block = block_after(&src, grid_at);
    let grid_body = &src.text[grid_block.0..grid_block.1];
    assert!(
        grid_body.contains("form-grid-anchor-x") && grid_body.contains("DatePicker"),
        "the grid mount anchors at the panel's date-row mirror"
    );
}

/// The modal-takeover assertions: the adapter arms the
/// `ExclusiveByAdapter` rows rest on.
#[test]
fn the_adapter_takeovers_close_the_named_hosts() {
    // The OpenMenu arm closes the dropdown flyout (the menu is the
    // modal context now; #813's z-order note).
    let effects = blanked_rust("adapter/effects.rs");
    let menu_at = effects
        .text
        .find("UiEffect::OpenMenu =>")
        .expect("the OpenMenu effect arm exists");
    let menu_block = block_after(&effects, menu_at);
    let menu_body = &effects.text[menu_block.0..menu_block.1];
    assert!(
        menu_body.contains("DropdownFacts") && menu_body.contains("set_open(false)"),
        "the OpenMenu arm closes DropdownFacts"
    );

    // The UndoBranchesOpen arm closes the shell menu (the chord
    // path's takeover — the plan's fact 7 note settled).
    let shell = blanked_rust("shell.rs");
    let undo_at = shell
        .text
        .find("UiEffect::UndoBranchesOpen =>")
        .expect("the UndoBranchesOpen shell arm exists");
    let undo_block = block_after(&shell, undo_at);
    assert!(
        shell.text[undo_block.0..undo_block.1].contains("open: false"),
        "the UndoBranchesOpen arm closes the shell menu"
    );
}

/// The `ExclusiveByPointerGrammar` row's settled verdict: no adapter
/// seam closes one popover family when the other arms (the M3b
/// plan's fact-7 TO VERIFY row — the sweep's answer is the ABSENCE).
#[test]
fn the_quota_and_setter_families_carry_no_adapter_cross_close() {
    let timer = blanked_rust("adapter/seams/timer.rs");
    assert_eq!(
        count(&timer, "set_habits_quota_open"),
        0,
        "the timer setter's seams never close the quota popover"
    );
    let habit = blanked_rust("adapter/seams/habit.rs");
    assert_eq!(
        count(&habit, "set_timer_setter_open"),
        0,
        "the habit quota's seams never close the timer setter"
    );
    let interpret = blanked_rust("adapter/interpret.rs");
    assert_eq!(
        count(&interpret, "set_timer_setter_open"),
        0,
        "the quota popover's arming pass never closes the timer setter"
    );
}

/// The chord-route rows' settled basis (the stage-3 review's sweep
/// revision). The SETTER arms no masking key head — the
/// `TimerSetter` context token exists nowhere in the scope stack's
/// inputs (`actions.rs`'s `ContextId` enum, `shell.rs`'s arming
/// facts, `keyscope.rs`'s mask arms) — so the Global-bound menu and
/// undo-picker chords resolve over the armed setter. The QUOTA arms
/// a TOTAL mask — `ContextId::HabitQuota` sits in every preset's
/// masks list, so `Keymap::visible_chain` (the resolution walk,
/// D11/D12, pinned at the keymap layer) truncates the chain at it
/// and the same chords never resolve over the quota. Both presets
/// bind the chords in the `Global` context. Together with the
/// cross-close absence scan above, this is the routes' structural
/// record; B3's closes-the-other settle converts the setter rows to
/// `ExclusiveByAdapter` and flips the absence scan.
#[test]
fn the_setter_arms_no_key_mask_so_the_global_chords_resolve() {
    // No TimerSetter context variant, no shell arming fact, no
    // keyscope mask arm: the scope stack over the armed setter is
    // the plain view chain, whose tail keeps Global.
    for file in ["actions.rs", "shell.rs", "keyscope.rs"] {
        let src = blanked_rust(file);
        assert_eq!(
            count(&src, "TimerSetter"),
            0,
            "{file} carries no TimerSetter context token (the setter \
             arms no masking key head)"
        );
    }
    // The presets bind both chords in the Global context (the route
    // the resolution walks).
    let presets = blanked_rust("keymap/presets.rs");
    for action in ["ActionId::AppMenu", "ActionId::AppUndoBranches"] {
        let at = presets
            .text
            .find(action)
            .unwrap_or_else(|| panic!("{action} is bound in the presets"));
        let end = (at + 200).min(presets.text.len());
        let after = &presets.text[at..end];
        assert!(
            after.contains("ContextId::Global"),
            "{action}'s binding row names ContextId::Global (the \
             chord resolves over any chain that retains Global)"
        );
    }
    // The quota's arming head is a total mask (the truncation's
    // input: the visible chain stops at it, so the Global tail never
    // resolves while the quota is armed).
    let masks_at = presets
        .text
        .find("fn masks")
        .expect("the presets' masks list exists");
    let masks_body = block_after(&presets, masks_at);
    assert!(
        presets.text[masks_body.0..masks_body.1].contains("ContextId::HabitQuota"),
        "the presets' masks list carries ContextId::HabitQuota (the \
         quota popover's arming head is a total mask)"
    );
}

/// The single-flow XOR law's basis (the `ExclusiveByFlow` rows): the
/// flow machine's own module pins the single-flow holder; this
/// inventory only asserts the enum carries the flow-armed hosts'
/// variants (the rows' subjects).
#[test]
fn the_exclusive_by_flow_rows_subjects_are_flow_variants() {
    let src = blanked_rust("view_state.rs");
    for variant in [
        "EditDate {",
        "EditRecur {",
        "TrackEntries {",
        "Palette {",
        "Capture,",
        "FocusMode {",
        "ReviewWalk",
        "DragMove {",
    ] {
        assert!(
            src.text.contains(variant),
            "Flow carries the {variant} host's variant (the flow-XOR \
             exclusivity basis)"
        );
    }
}
