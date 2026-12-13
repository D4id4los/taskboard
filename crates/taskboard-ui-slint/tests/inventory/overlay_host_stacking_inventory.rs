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
/// of `Name {` occurrences). The window-level host-family names are
/// scanned — plain elements inside panels are out of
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
    // M2: the date picker, the editor host's nested child panel
    // (#1206 — the ruled R-1 mount, M3b B2a; no underlay of its own).
    "ChildOverlayPanel",
    // The habit pause editor (the on-anchor placement).
    "AnchoredOverlayHost",
    // The habit quota popover.
    "AnchoredOverlayHost",
    // The timer setter popover.
    "AnchoredOverlayHost",
    // The track-entries panel (task-detail gate).
    "AnchoredOverlayHost",
    // The track form's date grid, the panel host's nested child
    // panel (#1254 — the ruled R-1 mount, M3b B2b; no underlay of
    // its own).
    "ChildOverlayPanel",
    // The track-entries modal (the non-task-detail twin mount).
    "ModalDialogHost",
    // The grid child's second declaration (the modal twin's face,
    // the same widget mounted per parent).
    "ChildOverlayPanel",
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
        "ChildOverlayPanel",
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
/// - `NestedChild` (the ruled R-1 relation, M3b stage B): the newer
///   surface is the older host's `ChildOverlayPanel` — a sibling in
///   the parent's gated mount unit, declared after the parent host,
///   bound to the parent's realized panel rect directly. No underlay
///   of its own: clicks on the parent panel reach it in one click,
///   and the parent's underlay/dead space close only the child
///   (child-first, C-4(a)).
/// - `ReAnchored`: the newer host anchors on the older host's
///   realized panel rect (the #1206 keep-alive) — the newer panel is
///   disjoint from the older panel by construction (G-2), the newer
///   UNDERLAY still consumes a raw click aimed at the older panel
///   (two-click path), and the older panel's affordances act through
///   the click-equivalence seam.
/// - `AnchoredInsideOlder`: the newer host anchors at a rect INSIDE
///   the older host's panel (it must sit there — no re-anchor can
///   express the need); same two-click consumption shape. (Retired by
///   M3b B2b: both live instances re-mounted as `NestedChild`; the
///   vocabulary entry stands until chunk B4's law text retires it.)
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
///   `StackedAccepted`; the stage-A quota vs timer-setter instance is
///   retired by chunk B3's `ExclusiveByAdapter` arms).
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
        "NestedChild",
        "the picker is the editor host's nested ChildOverlayPanel in \
         the same gated mount unit, bound to editor-overlay.panel-* \
         directly (the #1206 re-anchor law, no facts round trip); it \
         mounts no underlay, so an editor-panel click reaches the \
         editor in ONE click, and the parent's underlay/dead space \
         close only the child (the C-4(a) ladder)",
    ),
    // The discriminating pair (US-2): track panel + grid — the ruled
    // nested mount (M3b B2b).
    (
        "track-entries-host",
        "track-form-grid child panel",
        "NestedChild",
        "the grid is the entries host's nested ChildOverlayPanel in \
         the same gated mount unit, bound to the composition's \
         field-rect mirrors (TrackPanelFacts.form-grid-anchor-* — \
         the anchor is the date row INSIDE the panel, so the C-5 \
         mirrors stay); it mounts no underlay, so a panel click \
         reaches the aimed control in ONE click, the panel's dead \
         space closes only the child (the routed knob), and the \
         underlay's dismissed resolves child-first IN THE ADAPTER \
         (the seam is the parent's alone, never shared with a \
         focus-lost)",
    ),
    // The sweep's second live instance, the modal twin: the same
    // nested mount on the modal face (M3b B2b + #1823's knob — the
    // dialog panel's dead space routes child-first; the confirm-kind
    // scrim keeps its dismissed resolution, child-first in the
    // adapter).
    (
        "track-entries-modal-host",
        "track-form-grid child panel",
        "NestedChild",
        "the same grid child declared after the modal host (the twin \
         mounts' gates are complementary per view, the grid's own \
         gate is view-blind); the modal panel's dead space closes \
         only the child (the #1823 knob), the scrim's dismissed \
         resolves child-first in the adapter",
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
        "ExclusiveByAdapter",
        "chunk B3 (the modality rule): AppMenu's Global chord resolves \
         over the mask-less setter, and the OpenMenu takeover's \
         settle_sibling_popovers disarms the setter BEFORE the menu \
         mounts — the stack the stage-A sweep recorded no longer \
         exists (the journey us4_s2 pins the close)",
    ),
    (
        "timer-setter",
        "undo-picker",
        "ExclusiveByAdapter",
        "chunk B3: AppUndoBranches' Global chord resolves over the \
         mask-less setter, and the UndoBranchesOpen takeover's \
         settle_sibling_popovers disarms the setter before the picker \
         mounts (the journey us4_s2 pins the close)",
    ),
    // The exclusivity row (the stage-3 revision's re-verdict): the
    // direct opener route is exclusive, but the menu-over-armed-
    // setter interposes a co-open route — riding the SETTER's
    // masklessness, never the quota's (its own mask blocks every
    // chord while IT is armed).
    (
        "habits-quota",
        "timer-setter",
        "ExclusiveByAdapter",
        "chunk B3 (the modality rule): each opener's \
         settle_sibling_popovers disarms the armed sibling (the \
         setter's open seam closes the quota; the quota's arming arm \
         closes the setter — the us4_s1 journey pins both arms). \
         The direct pointer route stays underlay-exclusive, and the \
         stage-A interposed route (the menu over the armed setter \
         listing the quota row) is retired with the timer-setter + \
         menu-host row above",
    ),
    // The modality rule's pairwise arms B3 adds (no stage-A row: the
    // direct openers are pointer-exclusive and neither popover arms a
    // key mask, so no chord route ran over them).
    (
        "timer-setter",
        "habits-pause",
        "ExclusiveByAdapter",
        "chunk B3: the setter's open seam disarms the pause editor; \
         the pause opener's seam arm disarms the setter (both legs \
         pinned by the us4_s1 journey; the HabitPauseOpen effect arm \
         over the setter rests on the source scan only)",
    ),
    (
        "habits-quota",
        "habits-pause",
        "ExclusiveByAdapter",
        "chunk B3: the quota's arming arm disarms the pause editor and \
         the pause opener's seam arm disarms the quota (the us4_s1 \
         journey pins the first and the HabitPauseOpen EFFECT arm over \
         the quota; the seam arm over the quota rests on the source \
         scan only)",
    ),
    (
        "habits-pause",
        "menu-host",
        "ExclusiveByAdapter",
        "chunk B3: the pause editor arms no key mask (the setter's \
         shape), so the chord resolves over it — the OpenMenu \
         takeover's settle disarms it before the menu mounts (the \
         us4_s2 journey pins both halves)",
    ),
    (
        "habits-pause",
        "undo-picker",
        "ExclusiveByAdapter",
        "chunk B3: the same mask-less chord route — the \
         UndoBranchesOpen takeover's settle disarms the pause editor \
         (the us4_s2 journey pins both halves)",
    ),
    // The B3b remainder (the operator's ruling Q28(a): NO exceptions —
    // every independent overlay opener closes any armed VM modal): the
    // armed timer-setter and pause editor carry no key mask, so every
    // other Global-bound opener rides the same route the two rows
    // above closed — and each of those openers now settles the armed
    // popover before it arms itself.
    (
        "timer-setter",
        "palette",
        "ExclusiveByAdapter",
        "chunk B3b: the palette chord resolves over the mask-less \
         setter — the OpenPalette arm's settle_sibling_popovers \
         closes the setter before the palette mounts (the us4_s2 \
         journey pins the leg)",
    ),
    (
        "timer-setter",
        "export-dialog",
        "ExclusiveByAdapter",
        "chunk B3b: the dialog's arming arm runs \
         settle_sibling_popovers (defensive — the dialog's own total \
         mask keeps it exclusive once armed, and its menu/settings \
         opener routes settle first); the armed setter never survives \
         the dialog's mount",
    ),
    (
        "timer-setter",
        "flow chords (capture, focus overlay, review walk)",
        "ExclusiveByAdapter",
        "chunk B3b: the three flow chords resolve over the mask-less \
         setter — the BeginCapture / ToggleFocusMode-open / \
         OpenReviewWalk arms each run settle_sibling_popovers before \
         their overlay mounts (the us4_s2 journey pins the legs)",
    ),
    (
        "habits-pause",
        "other Global-bound openers (palette, export, flow chords)",
        "ExclusiveByAdapter",
        "chunk B3b: the pause editor is mask-less like the setter — \
         the same five opener arms (palette, export dialog, capture, \
         focus overlay, review walk) settle it away before mounting \
         (the us4_s2 journey pins the legs)",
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

const RELATION_VOCABULARY: [&str; 11] = [
    "NestedChild",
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
#[allow(clippy::too_many_lines)] // one structural mount grammar, kept flat
fn the_nested_child_pairs_declare_after_their_parents_and_bind_their_anchors() {
    let src = blanked_ui("app-window.slint");

    // The #1206 pair is the ruled nested mount (M3b B2a): the editor
    // overlay's mount carries the C-4(a) knob and publishes NO
    // picker-anchor keep-alive.
    let editor_at = src
        .text
        .find("editor-overlay := AnchoredOverlayHost")
        .expect("the editor overlay mount exists");
    let editor_block = block_after(&src, editor_at);
    let editor_body = &src.text[editor_block.0..editor_block.1];
    assert!(
        editor_body.contains("child-open:") && editor_body.contains("child-dismissed =>"),
        "the editor host carries the C-4(a) knob and its route"
    );
    assert!(
        !editor_body.contains("AnchorMirror") && !src.text.contains("picker-anchor-x"),
        "the #1206 facts round trip is retired"
    );
    let facts = blanked_ui("menu-facts.slint");
    assert!(
        !facts.text.contains("picker-anchor-x"),
        "the DatePickerFacts global carries no picker-anchor half"
    );

    // The picker child: declared AFTER the editor host, inside the
    // same gated mount unit (siblings), bound to the parent's
    // realized panel rect directly.
    assert_eq!(
        count(&src, "ChildOverlayPanel {"),
        3,
        "three child panels are mounted window-level (the editor \
         picker + the track grid's two faces)"
    );
    let unit_at = src.text[..editor_at]
        .rfind("editor-unit := Rectangle")
        .expect("the editor + picker mount unit exists");
    let unit_block = block_after(&src, unit_at);
    let unit_body = &src.text[unit_block.0..unit_block.1];
    let child_rel = unit_body
        .find("ChildOverlayPanel {")
        .expect("the picker child panel is declared in the editor's mount unit");
    let host_rel = unit_body
        .find("editor-overlay := AnchoredOverlayHost")
        .expect("the editor host is declared in its mount unit");
    assert!(
        child_rel > host_rel,
        "the child is declared after its parent host (paints and hit-tests above)"
    );
    let child_block = block_after(&src, unit_block.0 + child_rel);
    let child_body = &src.text[child_block.0..child_block.1];
    for binding in [
        "anchor-x: editor-overlay.panel-x;",
        "anchor-y: editor-overlay.panel-y;",
        "anchor-width: editor-overlay.panel-width;",
        "anchor-height: editor-overlay.panel-height;",
        "open: root.task-model.date-picker-open;",
    ] {
        assert!(
            child_body.contains(binding),
            "the child panel binds `{binding}` directly"
        );
    }

    // The P2 track pair (M3b B2b): the grid child declared after
    // BOTH parent hosts, one widget per face, bound to the
    // composition's field-rect mirrors (C-5 — the anchor is the date
    // row INSIDE the panel) and gated on the grid's own open flag;
    // both parents carry the C-4(a) knob routed to the grid's dismiss
    // seam. The window-level `track-grid-host` mount is retired.
    assert!(
        !src.text.contains("track-grid-host"),
        "the window-level track grid host mount is retired (the grid \
         is the parents' nested child panel)"
    );
    for (host_marker, unit_marker) in [
        (
            "track-entries-host := AnchoredOverlayHost",
            "track-unit := Rectangle",
        ),
        (
            "track-entries-modal-host := ModalDialogHost",
            "track-modal-unit := Rectangle",
        ),
    ] {
        let host_at = src
            .text
            .find(host_marker)
            .unwrap_or_else(|| panic!("{host_marker} exists"));
        let host_block = block_after(&src, host_at);
        let host_body = &src.text[host_block.0..host_block.1];
        assert!(
            host_body.contains("child-open: root.track-form-grid-open")
                && host_body
                    .contains("child-dismissed => root.track-form-grid-dismiss-requested()"),
            "{host_marker} carries the C-4(a) knob and its route to \
             the grid's dismiss seam"
        );
        let unit_at = src.text[..host_at]
            .rfind(unit_marker)
            .unwrap_or_else(|| panic!("{unit_marker} exists"));
        let unit_block = block_after(&src, unit_at);
        let unit_body = &src.text[unit_block.0..unit_block.1];
        let child_rel = unit_body
            .find("ChildOverlayPanel {")
            .unwrap_or_else(|| panic!("the grid child is declared in {unit_marker}"));
        assert!(
            child_rel > unit_body.find(host_marker).expect("the host in the unit"),
            "the grid child is declared after its parent host (paints \
             and hit-tests above)"
        );
        let child_block = block_after(&src, unit_block.0 + child_rel);
        let child_body = &src.text[child_block.0..child_block.1];
        for binding in [
            "open: root.track-form-grid-open;",
            "anchor-x: TrackPanelFacts.form-grid-anchor-x;",
            "anchor-y: TrackPanelFacts.form-grid-anchor-y;",
            "anchor-width: TrackPanelFacts.form-grid-anchor-width;",
            "anchor-height: TrackPanelFacts.form-grid-anchor-height;",
            "grid-focus-on-click: false;",
        ] {
            assert!(
                child_body.contains(binding),
                "the {host_marker} face's grid child binds `{binding}`"
            );
        }
    }
}

/// The track pair's child-first ladder (M3b B2b): the parents'
/// dismissal seam is each host's OWN alone (never shared with a
/// focus-lost — the B1-grammar rule's adapter-side spelling), so the
/// mount routes `dismissed` to it plainly and the ADAPTER resolves it
/// child-first: the dismiss seam cancels the top flow level (the
/// grid's rung when it is open) before the parent's close rung, and
/// the grid's own dismiss seam closes only the picker.
#[test]
fn the_track_pair_dismissal_resolves_child_first_in_the_adapter() {
    let src = blanked_ui("app-window.slint");
    for host_marker in [
        "track-entries-host := AnchoredOverlayHost",
        "track-entries-modal-host := ModalDialogHost",
    ] {
        let host_at = src
            .text
            .find(host_marker)
            .unwrap_or_else(|| panic!("{host_marker} exists"));
        let host_block = block_after(&src, host_at);
        let host_body = &src.text[host_block.0..host_block.1];
        assert!(
            host_body.contains("dismissed => root.track-entries-dismiss-requested();"),
            "{host_marker} routes its dismissal seam plainly (the \
             adapter owns the child-first ladder)"
        );
    }

    let tracking = blanked_rust("adapter/seams/tracking.rs");
    // The parent rung's seam: the child-first resolution — the top
    // flow level (the grid's rung when the grid is open) cancels
    // before the parent's own close.
    let dismiss_at = tracking
        .text
        .find("window.on_track_entries_dismiss_requested")
        .expect("the entries dismiss seam is installed");
    let dismiss_block = block_after(&tracking, dismiss_at);
    let dismiss_body = &tracking.text[dismiss_block.0..dismiss_block.1];
    let child = dismiss_body
        .find("cancel_top_child(")
        .expect("the child rung cancels the top flow level");
    let parent = dismiss_body
        .find("close_track_entries()")
        .expect("the parent rung closes the overlay");
    assert!(
        child < parent,
        "child-first: the open-child rung resolves before the \
         parent's close rung"
    );
    // The child rung's seam: closes only the picker — never the
    // overlay.
    let grid_at = tracking
        .text
        .find("window.on_track_form_grid_dismiss_requested")
        .expect("the grid dismiss seam is installed");
    let grid_block = block_after(&tracking, grid_at);
    let grid_body = &tracking.text[grid_block.0..grid_block.1];
    assert!(
        grid_body.contains("close_entry_date_picker(")
            && !grid_body.contains("close_track_entries()"),
        "the child rung closes only the grid — it never closes the \
         overlay"
    );
}

/// The editor pair's child-first ladder (M3b B2a): the parent
/// host's underlay route (`dismissed`) resolves the open child first
/// onto the picker's existing dismiss seam, and only otherwise the
/// editor's settle seam; the adapter's picker-dismiss seam is the
/// child rung alone — it drops the picker and never settles.
#[test]
fn the_editor_pair_dismissal_resolves_child_first() {
    let src = blanked_ui("app-window.slint");
    let editor_at = src
        .text
        .find("editor-overlay := AnchoredOverlayHost")
        .expect("the editor overlay mount exists");
    let editor_block = block_after(&src, editor_at);
    let editor_body = &src.text[editor_block.0..editor_block.1];
    let route = editor_body
        .find("dismissed => {")
        .expect("the editor host's underlay route is a block");
    let gate = editor_body[route..]
        .find("root.task-model.date-picker-open")
        .expect("the route resolves the open child first");
    let child = editor_body[route..]
        .find("root.date-picker-dismiss-requested()")
        .expect("the child rung routes to the picker's dismiss seam");
    let parent = editor_body[route..]
        .find("root.date-editor-focus-lost()")
        .expect("the parent rung routes to the editor's settle seam");
    assert!(
        gate < child && child < parent,
        "child-first: the open-child gate, the child's dismiss seam, then the parent's settle"
    );

    let due = blanked_rust("adapter/seams/due.rs");
    let dismiss_at = due
        .text
        .find("window.on_date_picker_dismiss_requested")
        .expect("the picker-dismiss seam is installed");
    let dismiss_block = block_after(&due, dismiss_at);
    let dismiss_body = &due.text[dismiss_block.0..dismiss_block.1];
    assert!(
        dismiss_body.contains("drop_date_picker(") && !dismiss_body.contains("settle_date_editor("),
        "the child rung closes only the picker — it never settles the editor"
    );
    let focus_at = due
        .text
        .find("window.on_date_editor_focus_lost")
        .expect("the focus-lost seam is installed");
    let focus_block = block_after(&due, focus_at);
    let focus_body = &due.text[focus_block.0..focus_block.1];
    assert!(
        focus_body.contains("settle_date_editor(") && !focus_body.contains("drop_date_picker("),
        "the field's own focus loss keeps the settle funnel (never a child drop)"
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

/// The modality rule's structural record (#1254 stage B, chunk B3 —
/// the operator's 2026-12-04 ruling: one independent overlay at a
/// time, CLOSES-THE-OTHER everywhere, never refuse). Every opener of
/// the independent popover family settles its armed siblings through
/// the one funnel (`settle_sibling_popovers`, `sync.rs`), and the
/// funnel disarms each of the three popovers through its existing
/// dismissal funnel. This is the flipped stage-A absence scan: the
/// behaviour halves are the sibling journeys' pins (`us4_s1`,
/// `us4_s2`); this scan asserts the arms exist at each opener site
/// (the `HabitPauseOpen` effect arm over the armed setter is the one
/// arm with no journey leg of its own — the seam arm of the same
/// opener is pinned, and both arms run the one funnel).
#[test]
#[allow(clippy::too_many_lines)]
fn the_independent_popover_openers_cross_close_their_siblings() {
    let funnel = blanked_rust("adapter/sync.rs");
    let funnel_at = funnel
        .text
        .find("fn settle_sibling_popovers")
        .expect("the sibling-settle funnel exists");
    let funnel_block = block_after(&funnel, funnel_at);
    let funnel_body = &funnel.text[funnel_block.0..funnel_block.1];
    for disarm in [
        "disarm_timer_setter(",
        "disarm_habit_quota(",
        "disarm_habit_pause(",
    ] {
        assert!(
            funnel_body.contains(disarm),
            "the settle funnel closes every independent popover ({disarm})"
        );
    }

    // Each opener arm runs the funnel, keeping itself.
    let timer = blanked_rust("adapter/seams/timer.rs");
    let setter_at = timer
        .text
        .find("on_timers_setter_opened")
        .expect("the setter's open seam exists");
    let setter_block = block_after(&timer, setter_at);
    let setter_body = &timer.text[setter_block.0..setter_block.1];
    assert!(
        setter_body.contains("settle_sibling_popovers")
            && setter_body.contains("IndependentPopover::TimerSetter"),
        "the setter's open seam settles its siblings (quota, pause)"
    );
    assert!(
        setter_body.find("settle_sibling_popovers")
            < setter_body.find("set_timer_setter_open(true)"),
        "the settle runs before the setter arms itself"
    );

    let habit = blanked_rust("adapter/seams/habit.rs");
    let pause_at = habit
        .text
        .find("on_habits_pause_asked")
        .expect("the pause editor's open seam exists");
    let pause_block = block_after(&habit, pause_at);
    let pause_body = &habit.text[pause_block.0..pause_block.1];
    assert!(
        pause_body.contains("settle_sibling_popovers")
            && pause_body.contains("IndependentPopover::HabitPause"),
        "the pause seam settles its siblings (setter, quota)"
    );

    let interpret = blanked_rust("adapter/interpret.rs");
    for (opener, keep) in [
        (
            "(_, UiEffect::HabitPauseOpen) =>",
            "IndependentPopover::HabitPause",
        ),
        (
            "(Flow::None, UiEffect::HabitQuotaEdit) =>",
            "IndependentPopover::HabitQuota",
        ),
    ] {
        let at = interpret
            .text
            .find(opener)
            .unwrap_or_else(|| panic!("the opener arm {opener} exists"));
        let block = block_after(&interpret, at);
        assert!(
            interpret.text[block.0..block.1].contains(keep),
            "the {opener} arm settles its siblings through the funnel"
        );
    }

    // Chunk B3b (the operator's ruling Q28(a): NO exceptions): the
    // REMAINING independent openers — the command palette, the export
    // dialog, and the flow chords (quick capture, the focus overlay's
    // open toggle, the review walk) — run the same funnel before they
    // arm themselves (the arms' mask-less victims: the setter and the
    // pause editor; the settle's quota arm is defensive).
    for opener in [
        "(Flow::None, UiEffect::OpenPalette) =>",
        "(Flow::None, UiEffect::ExportDialogOpen) =>",
        "(_, UiEffect::BeginCapture) =>",
        "(_, UiEffect::ToggleFocusMode) =>",
        "(Flow::None, UiEffect::OpenReviewWalk) =>",
    ] {
        let at = interpret
            .text
            .find(opener)
            .unwrap_or_else(|| panic!("the opener arm {opener} exists"));
        let block = block_after(&interpret, at);
        assert!(
            interpret.text[block.0..block.1].contains("settle_sibling_popovers"),
            "the {opener} arm's takeover settles the armed popovers"
        );
    }

    // The two chord-opened hosts extend their takeover trio.
    let effects = blanked_rust("adapter/effects.rs");
    for opener in ["UiEffect::UndoBranchesOpen =>", "UiEffect::OpenMenu =>"] {
        let at = effects
            .text
            .find(opener)
            .unwrap_or_else(|| panic!("the effect arm {opener} exists"));
        let block = block_after(&effects, at);
        let body = &effects.text[block.0..block.1];
        assert!(
            body.contains("settle_sibling_popovers"),
            "the {opener} arm's takeover settles the armed popovers"
        );
    }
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
/// opener cross-close scan above, this is the routes' structural
/// record; chunk B3's closes-the-other settle converts the setter
/// rows to `ExclusiveByAdapter` (the scan above is its flipped form).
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
