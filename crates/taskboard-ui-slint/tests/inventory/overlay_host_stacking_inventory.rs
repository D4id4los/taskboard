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
//! never the ruled contract. The operator ruled R-1 (2026-12-04,
//! the hybrid) and stage B has landed: the table's rows name the
//! ruled relations. The law text lives in
//! `docs/widget_interactions.org` ("The overlay stacking law" —
//! the ruled contract; the stage-A record it supersedes is that
//! section's provenance). The behavior halves live in the sibling
//! journeys (`m3b_overlay_stacking_journeys`).
//!
//! Structural scanning only (no platform init) — `source_scan`'s
//! blanked-source matcher, so comments and string literals never
//! vote and the assertions are whitespace-tolerant.

use crate::source_scan::{Blanked, all_ui_slint_files};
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
    // The editor pair's quick-list grandchild: the picker's own
    // ChildOverlayPanel (#1254 — the ruled R-1 mount, M3b B2c; the
    // #1822 grandchild knob rides the picker panel).
    "ChildOverlayPanel",
    // The habit pause editor (the on-anchor placement).
    "AnchoredOverlayHost",
    // The habit quota popover.
    "AnchoredOverlayHost",
    // The timer setter popover.
    "AnchoredOverlayHost",
    // The timer setter's quick-list child panel (M3b B2c; the
    // site-keyed window-level flyout-host retired).
    "ChildOverlayPanel",
    // The track-entries panel (task-detail gate).
    "AnchoredOverlayHost",
    // The track form's date grid, the panel host's nested child
    // panel (#1254 — the ruled R-1 mount, M3b B2b; no underlay of
    // its own).
    "ChildOverlayPanel",
    // The track panel's quick-list child panel (M3b B2c — the
    // form's two TimeFields mount under one per-parent child whose
    // content selects the open field).
    "ChildOverlayPanel",
    // The track-entries modal (the non-task-detail twin mount).
    "ModalDialogHost",
    // The grid child's second declaration (the modal twin's face,
    // the same widget mounted per parent).
    "ChildOverlayPanel",
    // The track modal's quick-list child panel (M3b B2c).
    "ChildOverlayPanel",
    // The labels overlay (detail mount).
    "ModalDialogHost",
    // The labels overlay (board mount).
    "ModalDialogHost",
    // The board color strip.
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
    // The capture overlay's target-board dropdown child panel (M3b B2d;
    // excluded from window-level dropdown-host, no underlay of its own).
    "ChildOverlayPanel",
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
    // The cascade confirm overlay (#700 chunk 2, confirm kind): the
    // armed bound-account posture — its own total keymap mask; the
    // scrim absorbs every under-scrim click.
    "ModalDialogHost",
    // The ONE generic dropdown flyout mount for view-level consumers
    // whose parents scroll or clip — keeps its last-host position
    // (#813); modal-embedded capture-target nested in B2d.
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
    "menu-host",
    "capture-host",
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
         view-level dropdown order; modal-embedded capture-target nested in B2d)"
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
/// - `ExclusiveByMask` (the stage-3 revision's relation): the older
///   host's arming key head is a TOTAL mask (`presets.rs`'s masks
///   list) — the resolver's visible chain truncates at it
///   (`Keymap::visible_chain`, D11/D12), so no Global-bound chord
///   resolves while it is armed, and the pointer route is
///   underlay-exclusive the same way: no co-open route exists at
///   all.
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
    // M3b B2c: the P3 time-field quick lists — four NestedChild
    // mounts, one per parent that hosts a TimeField (the window-level
    // site-keyed flyout-host retired). The editor pair's mount is a
    // GRANDCHILD (host → picker child → quick child), routed through
    // the #1822 knob on the picker panel.
    (
        "editor-overlay",
        "time-quick-list grandchild panel",
        "NestedChild",
        "the picker's quick list is the picker panel's own \
         ChildOverlayPanel (the #1822 grandchild knob routes the \
         picker's dead space onto the quick list's facts dismissal); \
         the grandparent host's dead space resolves topmost-first \
         (the quick list, then the picker), and its underlay's \
         dismissed routes quick-first at the mount (the seam is \
         shared with the editor field's focus-lost)",
    ),
    (
        "timer-setter",
        "time-quick-list child panel",
        "NestedChild",
        "the setter's quick list is the setter host's ChildOverlayPanel \
         (M3b B2c); the host's dead space closes only the list (the \
         routed knob), and the underlay's dismissed routes quick-first \
         AT THE MOUNT — the seam is shared with the commit's \
         close-requested, whose caller must never resolve child-first",
    ),
    (
        "track-entries-host",
        "time-quick-list child panel",
        "NestedChild",
        "the form's two TimeFields mount under ONE per-parent quick \
         child declared after the grid child (M3b B2c; the \
         composition's per-field quick-open bits select the content \
         and XOR the two); the host's dead space resolves \
         topmost-first (the quick list, then the grid), and the \
         underlay's dismissed resolves child-first IN THE ADAPTER \
         (the seam is the host's alone)",
    ),
    (
        "track-entries-modal-host",
        "time-quick-list child panel",
        "NestedChild",
        "the modal face's same per-parent quick child (M3b B2c); the \
         #1823 knob's dead space resolves topmost-first, the scrim's \
         dismissed resolves child-first in the adapter",
    ),
    // M3b B2d: the P4 capture + target-board dropdown pair — nested
    // inside `capture-unit`, excluded from window-level `dropdown-host`.
    (
        "capture-host",
        "capture-target dropdown child panel",
        "NestedChild",
        "the capture target dropdown is the capture modal's nested \
         ChildOverlayPanel in capture-unit (M3b B2d), bound to \
         DropdownFacts.anchor-* (C-5 mirrors) with no underlay of its \
         own so clicking the capture text field focuses it in one \
         click; capture-host's #1823 deadspace knob closes only the \
         dropdown, and its edit-kind accepted/dismissed routes resolve \
         child-first AT THE MOUNT (capture_accepted is shared with \
         CaptureOverlay's Return commit)",
    ),
    // The #813 pair: view-level dropdown consumers keep dropdown-host
    // at its last-host position; modal-embedded consumers nest as child
    // panels and are excluded from dropdown-host's gate (M3b B2d).
    (
        "modal-dialog-hosts",
        "dropdown-host",
        "OrderSanctioned",
        "dropdown-host keeps #813's last-host position for the 7 \
         view-level dropdown consumers whose parents scroll or clip \
         (settings Flickable, board bar, task view, habits); \
         modal-embedded consumers (capture-target) nest as child \
         panels and are excluded from dropdown-host's mount gate",
    ),
    // The menu's fly-out (M3b B2e, pair P5, C-4(a) law): underlay-free,
    // shares the menu host's outside-click underlay (`menu-dismiss-requested()`),
    // while `menu-host` carries `child-open: KeyboardState.menu-active-group >= 0
    // && Responsive.current-breakpoint != Breakpoint.compact` and
    // `child-dismissed => root.menu-level-back()` so root-panel dead space
    // closes only the non-compact fly-out and absorbs silently at root level
    // or in compact replace mode.
    (
        "menu-host",
        "fly-out ActionMenu",
        "SharedUnderlay",
        "the fly-out is a plain element (no TouchArea of its own \
         outside its rows); outside clicks fall to menu-host's \
         underlay (dismisses the whole menu), while menu-host's \
         C-4(a) knob routes root-panel dead space to menu-level-back() \
         only when a non-compact fly-out is open",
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
        "the same total-mask truncation blocks AppUndoBranches (and \
         AppMenu, so the menu row that lists the picker never arms \
         over the armed quota); no route exists",
    ),
    // The cascade confirm overlay's rows (#700 chunk 2): the same
    // total-mask shape as the quota — the overlay's arming head
    // truncates every Global chord, and its ModalDialogHost scrim
    // absorbs the pointer route.
    (
        "cascade-confirm",
        "menu-host",
        "ExclusiveByMask",
        "the overlay's arming head CascadeConfirm is a total mask \
         (presets' masks list; visible_chain truncates to \
         [CascadeConfirm]) — AppMenu's Global chord never resolves; \
         the pointer route eats the hamburger click (the overlay's \
         scrim)",
    ),
    (
        "cascade-confirm",
        "undo-picker",
        "ExclusiveByMask",
        "the same total-mask truncation blocks AppUndoBranches (and \
         AppMenu, so the menu row that lists the picker never arms \
         over the cascade overlay); no route exists",
    ),
    // The export and habit-history dialogs (Decision 27, #1825): the
    // two modal outsiders STAY OUTSIDE the independent-overlay
    // family — each arming head is a total mask (the presets' masks
    // list; keyscope's walk returns the mask head + ViInsert + Global
    // over the armed dialog), so a settle over them would be
    // unreachable-by-construction code. The rows mirror the
    // cascade-confirm shape.
    (
        "export-dialog",
        "menu-host",
        "ExclusiveByMask",
        "the dialog's arming head ExportDialog is a total mask \
         (presets' masks list; visible_chain truncates to \
         [ExportDialog]) — AppMenu's Global chord never resolves, and \
         the pointer route eats the hamburger click (the dialog's \
         scrim)",
    ),
    (
        "export-dialog",
        "undo-picker",
        "ExclusiveByMask",
        "the same total-mask truncation blocks AppUndoBranches (and \
         AppMenu, so the menu row that lists the picker never arms \
         over the dialog); no route exists",
    ),
    (
        "habit-history",
        "menu-host",
        "ExclusiveByMask",
        "the dialog's arming head HabitHistory is a total mask \
         (presets' masks list; visible_chain truncates to \
         [HabitHistory]) — AppMenu's Global chord never resolves, and \
         the pointer route eats the hamburger click (the dialog's \
         scrim)",
    ),
    (
        "habit-history",
        "undo-picker",
        "ExclusiveByMask",
        "the same total-mask truncation blocks AppUndoBranches (and \
         AppMenu, so the menu row that lists the picker never arms \
         over the dialog); no route exists",
    ),
    // The capture dialog's rows (#2157, the fielded-popover type
    // rule's fourth member): the dialog's arming head CaptureDialog
    // is a total mask (the presets' masks list; keyscope's walk
    // returns the mask head + ViInsert + Global over the armed
    // dialog), so the menu-over-capture and undo-picker-over-capture
    // chord routes the #2157 plan measured are retired — the rows
    // mirror the export-dialog twin's wording.
    (
        "capture-host",
        "menu-host",
        "ExclusiveByMask",
        "the dialog's arming head CaptureDialog is a total mask (#2157; \
         presets' masks list; visible_chain truncates to \
         [CaptureDialog]) — AppMenu's Global chord never resolves, and \
         the pointer route eats the hamburger click (the dialog's \
         scrim)",
    ),
    (
        "capture-host",
        "undo-picker",
        "ExclusiveByMask",
        "the same total-mask truncation (#2157) blocks AppUndoBranches \
         (and AppMenu, so the menu row that lists the picker never \
         arms over the armed dialog); no route exists",
    ),
    // The chord route over the SETTER (re-verdicted by the 2026-12-21
    // #2111 option-B ruling): the setter arms the `TimerSetter` total
    // mask, so the same Global chords CANNOT resolve over it — the
    // quota's own truncation shape, one popover later. The B3-era
    // ExclusiveByAdapter settle rows (written while the setter armed
    // no mask) are retired with the masklessness they described; the
    // rows below pin the mask face.
    (
        "timer-setter",
        "menu-host",
        "ExclusiveByMask",
        "the setter's arming head TimerSetter is a total mask (#2111 \
         option B; presets' masks list; visible_chain truncates to \
         [TimerSetter]) — AppMenu's Global chord never resolves; the \
         pointer route eats the anchor click (the setter's underlay)",
    ),
    (
        "timer-setter",
        "undo-picker",
        "ExclusiveByMask",
        "the same total-mask truncation (#2111 option B) blocks \
         AppUndoBranches; the picker's only opener is the chord, so no \
         route exists",
    ),
    // The chord routes over the DATE EDITOR (#2158, operator ruling
    // 2026-12-21 — the fielded-popover type rule, Decision 55): the
    // editor arms the `DateEditor` total mask (the declared
    // `Flow::EditDate` head), so the same Global chords CANNOT
    // resolve over it — the setter's truncation shape, one
    // flow-backed member later.
    (
        "editor-overlay",
        "menu-host",
        "ExclusiveByMask",
        "the editor's arming head DateEditor is a total mask (#2158; \
         presets' masks list; visible_chain truncates to \
         [DateEditor]) — AppMenu's Global chord never resolves; the \
         pointer route eats the affordance click (the editor's \
         underlay)",
    ),
    (
        "editor-overlay",
        "undo-picker",
        "ExclusiveByMask",
        "the same total-mask truncation (#2158) blocks \
         AppUndoBranches; the picker's only opener is the chord, so no \
         route exists",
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
         listing the quota row) is retired by the SETTER's own mask \
         now (the timer-setter + menu-host row above re-verdicted \
         ExclusiveByMask by the #2111 option-B ruling)",
    ),
    // The modality rule's pairwise arms B3 adds (no stage-A row: the
    // direct openers are pointer-exclusive; the #2150 option-1
    // ruling later armed the pause editor's own total mask, so its
    // chord-route rows below re-verdict ExclusiveByMask — these two
    // direct-opener rows stay ExclusiveByAdapter).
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
        "ExclusiveByMask",
        "the #2150 option-1 ruling (2026-12-21): the editor's arming \
         head HabitPause is a total mask (presets' masks list; \
         visible_chain truncates to [HabitPause]) — AppMenu's Global \
         chord never resolves; the pointer route is underlay-exclusive \
         the same way (the us4_s2 journey pins the inertness)",
    ),
    (
        "habits-pause",
        "undo-picker",
        "ExclusiveByMask",
        "the same total-mask truncation (the #2150 option-1 ruling) \
         blocks AppUndoBranches (and AppMenu, so the menu row that \
         lists the picker never arms over the editor); no route exists",
    ),
    // The B3b remainder (the operator's ruling Q28(a): NO exceptions —
    // every independent overlay opener closes any armed VM modal): the
    // #2150 option-1 ruling armed the pause editor's own total mask
    // (its chord-route rows re-verdict ExclusiveByMask below), so on
    // this tier only the SETTER's rows keep the settle face — every
    // other Global-bound opener rides the same route the rows above
    // closed — and each of those openers now settles the armed
    // popover before it arms itself.
    (
        "timer-setter",
        "palette",
        "ExclusiveByAdapter",
        "chunk B3b (the direct-opener face — the #2111 option-B \
         ruling masked the chord face, see the menu-host row above): \
         the palette's direct dispatch_action opener runs \
         settle_sibling_popovers, closing the setter before the \
         palette mounts (the us4_s2 remaining-openers journey pins \
         the leg)",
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
        "chunk B3b (the direct-opener face — the chord face is the \
         #2111 total mask): the BeginCapture / ToggleFocusMode-open / \
         OpenReviewWalk arms each run settle_sibling_popovers before \
         their overlay mounts (the us4_s2 remaining-openers journey \
         pins the legs)",
    ),
    (
        "habits-pause",
        "other Global-bound openers (palette, export, flow chords)",
        "ExclusiveByMask",
        "the #2150 option-1 ruling: the editor's HabitPause total \
         mask truncates the chain to the head — the same five Global \
         openers (palette, export dialog, capture, focus overlay, \
         review walk) never resolve over the armed editor (the \
         us4_s2 journey pins the inertness)",
    ),
    // The popover × dialog pairs: Decision 27 (#1825) tabulated the
    // export dialog's settled pair (the B3b family above) and, per
    // option A's honest inventory, recorded the history dialog's
    // settle-less opener as `StackedAccepted`; Decision 28 (#1990)
    // joined the history opener to the settle family and flipped
    // those two rows below.
    (
        "habits-pause",
        "export-dialog",
        "ExclusiveByMask",
        "the #2150 option-1 ruling: the HabitPause total mask keeps \
         the editor exclusive with the dialog (its Global chord never \
         resolves; the dialog's own arming mask is the newer face — \
         the pointer route is underlay-exclusive the same way)",
    ),
    (
        "timer-setter",
        "habit-history",
        "ExclusiveByAdapter",
        "Decision 28 (#1990), re-worded by the #2111 option-B \
         ruling: the history chord's face is the setter's total mask \
         (the Today-bound Ctrl+Shift+i chord never resolves over the \
         armed setter — the us4_s3 journey pins the inertness); the \
         direct opener (open_habit_history_from_subject) runs \
         settle_sibling_popovers before the dialog mounts — the \
         settle is the row's remaining face",
    ),
    (
        "timer-setter",
        "track-entries-modal-host",
        "ExclusiveByAdapter",
        "Decision 1 (#1905): the TrackEntriesOpen landing arm runs \
         settle_sibling_popovers before open_track_entries — the \
         Today task-row Ctrl+Shift+i redirect's direct face carries \
         the settle (dispatch_action routes past the setter's total \
         mask, the #2111 option-B ruling — the us4_s6 journey pins \
         the settle)",
    ),
    (
        "timer-setter",
        "editor-overlay",
        "ExclusiveByAdapter",
        "decisions 16/17 (#1905, #2234): the view-binding belt in \
         refresh_forced disarms the Today-born setter on any root \
         swap — the editor overlay mounts only on task-detail, and \
         opening a task IS the root swap, so the belt closes the \
         setter on the same pass (the us4_s7 journey pins the leg)",
    ),
    (
        "habits-quota",
        "editor-overlay",
        "ExclusiveByAdapter",
        "decision 17 (#2234): the same view-binding belt disarms the \
         Today-born quota popover on any root swap (its chord face is \
         its own HabitQuota total mask, #1744 — the belt covers the \
         direct routes; the us4_s8 journey pins the leg)",
    ),
    (
        "habits-pause",
        "editor-overlay",
        "ExclusiveByAdapter",
        "decision 17 (#2234): the same view-binding belt disarms the \
         Today-born pause editor on any root swap — the stale-anchor \
         face (the panel would render over the wrong view pinned to a \
         Today section) retires with the belt; its chord face is its \
         own HabitPause total mask (#2150); the us4_s9 journey pins \
         the leg",
    ),
    (
        "habits-pause",
        "habit-history",
        "ExclusiveByMask",
        "the #2150 option-1 ruling: the HabitPause total mask \
         truncates the chain to the head — the Today-bound \
         Ctrl+Shift+i chord (Decision 28's route) never resolves over \
         the armed editor, mask or no walk phase (the us4_s3 journey \
         pins the inertness; the opener's settle stays for the \
         direct-route faces)",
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
        "the modal-takeover settle (`keep: None`) closes DropdownFacts \
         and the switcher facts — the shared funnel (#1911; asserted \
         in sync.rs below)",
    ),
    (
        "menu-host",
        "undo-picker",
        "ExclusiveByAdapter",
        "the UndoBranchesOpen arm closes the shell menu (asserted in \
         shell.rs below)",
    ),
];

const RELATION_VOCABULARY: [&str; 7] = [
    "NestedChild",
    "OrderSanctioned",
    "SharedUnderlay",
    "ExclusiveByFlow",
    "ExclusiveByMountCondition",
    "ExclusiveByAdapter",
    "ExclusiveByMask",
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
        8,
        "eight child panels are mounted window-level: the editor \
         picker + the track grid's two faces (B2a/B2b) + the four \
         quick-list children of M3b B2c + the capture target dropdown \
         child of M3b B2d"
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
            host_body.contains("root.track-form-grid-open")
                && host_body.contains(".start-quick-open")
                && host_body.contains(".end-quick-open")
                && host_body.contains("child-dismissed => {"),
            "{host_marker} carries the C-4(a) knob over BOTH nested \
             children (the grid and the quick list) and routes its \
             dead-space click topmost-first"
        );
        {
            let route_at = host_body
                .find("child-dismissed => {")
                .expect("the knob route is a block");
            let route_block = block_after(&src, host_block.0 + route_at);
            let route_body = &src.text[route_block.0..route_block.1];
            let quick = route_body
                .find("TimeFieldFacts.open = false")
                .unwrap_or_else(|| panic!("{host_marker} closes the quick list first"));
            let grid = route_body
                .find("root.track-form-grid-dismiss-requested()")
                .unwrap_or_else(|| panic!("{host_marker} falls to the grid's rung"));
            assert!(
                quick < grid,
                "{host_marker}'s dead-space route resolves topmost-first \
                 (the quick list is declared after the grid)"
            );
        }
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
    // The parent rung's seam: the child-first resolution — the QUICK
    // list's rung first (M3b B2c: the quick panels are the unit's
    // topmost children), then the top flow level (the grid's rung
    // when the grid is open), then the parent's own close.
    let dismiss_at = tracking
        .text
        .find("window.on_track_entries_dismiss_requested")
        .expect("the entries dismiss seam is installed");
    let dismiss_block = block_after(&tracking, dismiss_at);
    let dismiss_body = &tracking.text[dismiss_block.0..dismiss_block.1];
    let quick = dismiss_body
        .find("TimeFieldFacts")
        .expect("the quick-list rung reads the class's open bit");
    let child = dismiss_body
        .find("cancel_top_child(")
        .expect("the child rung cancels the top flow level");
    let parent = dismiss_body
        .find("close_track_entries()")
        .expect("the parent rung closes the overlay");
    assert!(
        quick < child && child < parent,
        "child-first: the quick-list rung, then the top flow level, \
         then the parent's close rung"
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

/// The P3 quick-list mounts' structural record (M3b B2c): the
/// site-keyed window-level `flyout-host` is retired — each parent that
/// hosts a `TimeField` declares its own `ChildOverlayPanel` directly
/// after the parent (the B1 mount grammar), and every quick list nests
/// under an overlay-host parent. The ladders route per the B1-grammar
/// rule: the editor host routes at the mount (its seam is shared with
/// the editor field's focus-lost), the timer host routes at the mount
/// (its seam is shared with the commit's close-requested, whose caller
/// must never resolve child-first), the track hosts route in the
/// adapter (their seam is each host's own alone).
#[test]
#[allow(clippy::too_many_lines)] // one mount grammar, kept flat
fn the_quick_list_children_declare_after_their_parents_and_route_the_ladder() {
    let src = blanked_ui("app-window.slint");

    // The window-level site-keyed host is retired, and with it the
    // facts-global site discrimination (the widget's mirror writes
    // one class open bit; the per-field identity rides the
    // compositions' quick-open bindings).
    assert!(
        !src.text.contains("flyout-host"),
        "the site-keyed single flyout-host mount is retired (the \
         quick lists are the parents' nested child panels)"
    );
    let widget = blanked_ui("widgets/time-field.slint");
    assert!(
        !widget.text.contains("flyout-site") && !widget.text.contains("site"),
        "the TimeFieldFacts.site discrimination is retired (the \
         four-site mirror simplified to the per-parent bindings)"
    );

    // The editor unit (the grandchild shape): the picker child
    // carries the #1822 knob routed to the quick list's facts
    // dismissal; the quick grandchild is declared after the picker,
    // gated on the picker's open bit AND its own open bit, anchored
    // on the class facts (the open field's pushed rect).
    let unit_at = src
        .text
        .find("editor-unit := Rectangle")
        .expect("the editor unit exists");
    let unit_block = block_after(&src, unit_at);
    let unit_body = &src.text[unit_block.0..unit_block.1];
    assert!(
        unit_body.contains("child-open: root.task-model.date-picker-open || date-pick.quick-open"),
        "the grandparent host's knob mirrors BOTH nested levels (the \
         picker and its quick list)"
    );
    {
        let knob_at = unit_body
            .find("child-dismissed => {")
            .expect("the grandparent's knob route is a block");
        let knob_block = block_after(&src, unit_block.0 + knob_at);
        let knob_body = &src.text[knob_block.0..knob_block.1];
        let quick = knob_body
            .find("TimeFieldFacts.open = false")
            .expect("the grandparent's dead-space route closes the quick list first");
        let picker = knob_body
            .find("root.date-picker-dismiss-requested()")
            .expect("the grandparent's dead-space route falls to the picker's rung");
        assert!(
            quick < picker,
            "the grandparent's dead-space route resolves topmost-first"
        );
    }
    let picker_at = unit_body
        .find("ChildOverlayPanel {")
        .expect("the picker child panel is declared in the editor unit");
    let picker_block = block_after(&src, unit_block.0 + picker_at);
    let picker_body = &src.text[picker_block.0..picker_block.1];
    assert!(
        picker_body.contains("child-open: date-pick.quick-open")
            && picker_body.contains("child-dismissed => {"),
        "the picker child carries the #1822 grandchild knob"
    );
    {
        let route_at = picker_body
            .find("child-dismissed => {")
            .expect("the picker's knob route is a block");
        let route_block = block_after(&src, picker_block.0 + route_at);
        assert!(
            src.text[route_block.0..route_block.1].contains("TimeFieldFacts.open = false"),
            "the picker's knob routes to the quick list's facts dismissal"
        );
    }
    // The grandchild search starts AFTER the picker's own block (a
    // find from `picker_at` would match the picker itself at offset
    // zero — the search-adjacent trap).
    let grand_at = unit_body[picker_block.1 - unit_block.0..]
        .find("ChildOverlayPanel {")
        .expect("the quick-list grandchild is declared after the picker")
        + (picker_block.1 - unit_block.0);
    assert!(
        grand_at > picker_at,
        "the quick-list grandchild is declared after its parent (the \
         picker child panel)"
    );
    let grand_block = block_after(&src, unit_block.0 + grand_at);
    let grand_body = &src.text[grand_block.0..grand_block.1];
    for binding in [
        "open: root.task-model.date-picker-open && date-pick.quick-open;",
        "anchor-x: TimeFieldFacts.anchor-x;",
        "viewport-floor: status.y;",
    ] {
        assert!(
            grand_body.contains(binding),
            "the editor unit's quick-list grandchild binds `{binding}`"
        );
    }

    // The timer unit: the host and its quick child in ONE gated
    // mount unit (the grammar — the child is a sibling of the host);
    // the host's underlay route resolves quick-first AT THE MOUNT
    // (the seam is shared with the commit's close-requested).
    let timer_at = src
        .text
        .find("timer-unit := Rectangle")
        .expect("the timer unit exists");
    let timer_block = block_after(&src, timer_at);
    let timer_body = &src.text[timer_block.0..timer_block.1];
    let host_rel = timer_body
        .find("AnchoredOverlayHost {")
        .expect("the timer host is declared in its unit");
    let quick_rel = timer_body[host_rel..]
        .find("ChildOverlayPanel {")
        .expect("the timer's quick child is declared after its host")
        + host_rel;
    let timer_host_block = block_after(&src, timer_block.0 + host_rel);
    let timer_host_body = &src.text[timer_host_block.0..timer_host_block.1];
    assert!(
        timer_host_body.contains("child-open: timer-setter-panel.quick-open"),
        "the timer host's knob mirrors its composition's quick-open bit"
    );
    {
        let route_at = timer_host_body
            .find("dismissed => {")
            .expect("the timer host's underlay route is a block");
        let route_block = block_after(&src, timer_host_block.0 + route_at);
        let route_body = &src.text[route_block.0..route_block.1];
        let quick = route_body
            .find("TimeFieldFacts.open = false")
            .expect("the timer host's underlay route closes the quick list first");
        let parent = route_body
            .find("root.timer-setter-dismiss-requested()")
            .expect("the timer host's underlay route falls to the setter's seam");
        assert!(
            quick < parent,
            "the timer host's underlay route resolves quick-first at \
             the mount (the B1-grammar rule: the seam is shared with \
             the commit's close-requested)"
        );
    }
    let timer_quick_block = block_after(&src, timer_block.0 + quick_rel);
    let timer_quick_body = &src.text[timer_quick_block.0..timer_quick_block.1];
    for binding in [
        "open: timer-setter-panel.quick-open;",
        "anchor-x: TimeFieldFacts.anchor-x;",
        "focus-nonce: root.timer-setter-quick-nonce;",
    ] {
        assert!(
            timer_quick_body.contains(binding),
            "the timer face's quick child binds `{binding}`"
        );
    }

    // The two track units: the quick child declared after the grid
    // child, gated on the composition's per-field open bits (the
    // composition XORs them — one list at a time over the form), the
    // content selecting the open field per face.
    for (unit_marker, panel_marker) in [
        ("track-unit := Rectangle", "track-panel"),
        ("track-modal-unit := Rectangle", "track-modal-panel"),
    ] {
        let unit_at = src
            .text
            .find(unit_marker)
            .unwrap_or_else(|| panic!("{unit_marker} exists"));
        let unit_block = block_after(&src, unit_at);
        let unit_body = &src.text[unit_block.0..unit_block.1];
        let grid_rel = unit_body
            .find("ChildOverlayPanel {")
            .expect("the grid child is declared in the track unit");
        // The quick child search starts AFTER the grid child's own
        // block (a find from `grid_rel` would match the grid itself
        // at offset zero — the search-adjacent trap).
        let grid_block = block_after(&src, unit_block.0 + grid_rel);
        let quick_rel = unit_body[grid_block.1 - unit_block.0..]
            .find("ChildOverlayPanel {")
            .unwrap_or_else(|| panic!("{unit_marker}'s quick child is declared after the grid"))
            + (grid_block.1 - unit_block.0);
        let quick_block = block_after(&src, unit_block.0 + quick_rel);
        let quick_body = &src.text[quick_block.0..quick_block.1];
        for binding in [
            &format!("open: {panel_marker}.start-quick-open || {panel_marker}.end-quick-open;"),
            "anchor-x: TimeFieldFacts.anchor-x;",
            "viewport-floor: status.y;",
        ] {
            assert!(
                quick_body.contains(binding),
                "the {unit_marker} face's quick child binds `{binding}`"
            );
        }
        assert!(
            quick_body.contains(&format!(
                "if ({panel_marker}.start-quick-open): QuickListFlyout"
            )) && quick_body.contains(&format!(
                "if ({panel_marker}.end-quick-open): QuickListFlyout"
            )),
            "the {unit_marker} face's quick child selects the open \
             field's content through the composition's per-field bits"
        );
    }

    // The lifecycle rungs (the class's open bit dies with the
    // surface that hosted it — the quick list never outlives its
    // panel): the picker's drop funnel, the picker toggle's close
    // arm, the setter's clear funnel, and the level drain.
    let due = blanked_rust("adapter/seams/due.rs");
    let drop_at = due
        .text
        .find("pub(in crate::adapter) fn drop_date_picker")
        .expect("the picker drop funnel exists");
    let drop_block = block_after(&due, drop_at);
    assert!(
        due.text[drop_block.0..drop_block.1].contains("TimeFieldFacts"),
        "the picker drop funnel closes the quick list (the \
         grandchild never outlives the picker)"
    );
    let toggle_at = due
        .text
        .find("window.on_task_date_picker_toggled")
        .expect("the picker toggle seam exists");
    let toggle_block = block_after(&due, toggle_at);
    assert!(
        due.text[toggle_block.0..toggle_block.1].contains("TimeFieldFacts"),
        "the picker toggle's close arm closes the quick list"
    );
    let refresh = blanked_rust("adapter/refresh.rs");
    let clear_at = refresh
        .text
        .find("fn clear_timer_setter")
        .expect("the setter clear funnel exists");
    let clear_block = block_after(&refresh, clear_at);
    assert!(
        refresh.text[clear_block.0..clear_block.1].contains("TimeFieldFacts"),
        "the setter's clear funnel closes the quick list (the list \
         never outlives the setter)"
    );
    let retire_at = refresh
        .text
        .find("fn retire_levels")
        .expect("the level drain exists");
    let retire_block = block_after(&refresh, retire_at);
    let retire_body = &refresh.text[retire_block.0..retire_block.1];
    let quick = retire_body
        .find("TimeFieldFacts")
        .expect("the level drain closes the quick list with the level");
    let date = retire_body
        .find("LevelState::DateEditor(")
        .expect("the drain's editor-level guard");
    let form = retire_body
        .find("LevelState::TrackForm(")
        .expect("the drain's track-form guard");
    assert!(
        date < quick && form < quick,
        "the drain's quick-list close is guarded by the two \
         field-hosting level families (the picker levels host no \
         TimeField)"
    );
}

/// The P5 menu fly-out C-4(a) contract (M3b B2e, #1254): `menu-host`
/// carries the `AnchoredOverlayHost` dead-space knob gated on the exact
/// same non-compact submenu condition as the fly-out `ActionMenu`
/// sibling, routed to `root.menu-level-back()`, while keeping
/// `dismissed => root.menu-dismiss-requested()` for outside clicks.
/// Both hamburger (`active_group`) and card/multi/habit context
/// (`task_group`) submenus fold into `KeyboardState.menu-active-group`
/// and clear through `UiEffect::MenuBack`.
#[test]
fn the_menu_host_carries_the_c4_deadspace_knob_gated_off_in_compact_mode() {
    let src = blanked_ui("app-window.slint");
    let span = key_root_span(&src);
    let key_root = &src.text[span.0..span.1];

    let menu_rel = key_root
        .find("menu-host := AnchoredOverlayHost")
        .expect("menu-host is declared inside key-root");
    let menu_block = block_after(&src, span.0 + menu_rel);
    let menu_body = &src.text[menu_block.0..menu_block.1];

    let child_open_at = menu_body
        .find("child-open:")
        .expect("menu-host binds child-open for C-4(a) dead space");
    let child_open_end = menu_body[child_open_at..]
        .find(';')
        .expect("child-open binding terminates with `;`");
    let child_open_expr = &menu_body[child_open_at..child_open_at + child_open_end];
    assert!(
        menu_body.contains("child-dismissed => root.menu-level-back();"),
        "menu-host routes child-dismissed to root.menu-level-back()"
    );
    assert!(
        menu_body.contains("dismissed => root.menu-dismiss-requested();"),
        "menu-host keeps outside-click dismissal routed to menu-dismiss-requested()"
    );

    // The fly-out sibling directly after menu-host shares the identical
    // non-compact submenu conjunction so the knob and mount cannot drift.
    let after_menu = &src.text[menu_block.1..span.1];
    let flyout_at = after_menu
        .find(": ActionMenu {")
        .expect("the fly-out ActionMenu declares after menu-host");
    let flyout_gate = &after_menu[..flyout_at];
    for (site, expr) in [
        ("menu-host child-open", child_open_expr),
        ("fly-out mount gate", flyout_gate),
    ] {
        for term in [
            "KeyboardState.menu-active-group >= 0",
            "&&",
            "Responsive.current-breakpoint != Breakpoint.compact",
        ] {
            assert!(expr.contains(term), "{site} carries `{term}`");
        }
    }

    // Dual-group Rust fold: both active_group (hamburger) and task_group
    // (card/multi/habit context) project into menu-active-group and
    // step back through MenuBack.
    let sync_rs = blanked_rust("adapter/sync.rs");
    let active_at = sync_rs
        .text
        .find("fn active_submenu")
        .expect("Adapter::active_submenu exists");
    let active_block = block_after(&sync_rs, active_at);
    let active_body = &sync_rs.text[active_block.0..active_block.1];
    assert!(
        active_body.contains("self.shell.menu.active_group")
            && active_body.contains("self.shell.menu.task_group"),
        "active_submenu folds both hamburger active_group and context task_group"
    );
    assert!(
        sync_rs.text.contains("set_menu_active_group("),
        "sync projects active_submenu into KeyboardState.menu-active-group"
    );

    let shell_rs = blanked_rust("shell.rs");
    let back_at = shell_rs
        .text
        .find("UiEffect::MenuBack =>")
        .expect("UiEffect::MenuBack arm exists in shell.rs");
    let back_block = block_after(&shell_rs, back_at);
    let back_body = &shell_rs.text[back_block.0..back_block.1];
    assert!(
        back_body.contains("self.step_menu_back_if_submenu(menu_len)"),
        "UiEffect::MenuBack steps down through the shared rung"
    );
    // #1789: the step-down rung moved into the shared helper (the
    // arrow-nav `MenuLevelBack` rides the SAME rung, root no-op
    // aside) — the invariant lives there now: the rung clears both
    // group kinds, whatever arm calls it.
    let rung_at = shell_rs
        .text
        .find("fn step_menu_back_if_submenu")
        .expect("the shared step-down rung exists in shell.rs");
    let rung_block = block_after(&shell_rs, rung_at);
    let rung_body = &shell_rs.text[rung_block.0..rung_block.1];
    assert!(
        rung_body.contains("self.menu.task_group = None;")
            && rung_body.contains("self.menu.active_group = None;"),
        "the step-down rung clears both task_group and active_group"
    );
}

/// The quick-list children's parent totality (M3b B2c, the plan's
/// pinned structural fact): every `TimeField` consumer nests under an
/// overlay-host parent — the widget instantiates only inside the
/// three hosting compositions, and those compositions instantiate
/// only inside the gated overlay-host mount units (the editor unit's
/// picker face, the timer unit, the two track faces). No view-level
/// `TimeField` consumer exists, so no quick list ever needs the
/// window-level host treatment the view-level dropdown consumers
/// keep (#813).
#[test]
fn every_time_field_consumer_nests_under_an_overlay_host_parent() {
    // Walk EVERY `.slint` file under `ui/`: only the three hosting
    // compositions instantiate `TimeField {` (the track form mounts
    // two simultaneously — start and end); no other view, composition,
    // or widget file may instantiate it without joining the per-parent
    // child-panel grammar.
    let ui_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("ui");
    let slint_files = all_ui_slint_files();
    let expected_consumers = [
        ("compositions/date-picker.slint", 1),
        ("compositions/timer-setter.slint", 1),
        ("compositions/track-entries.slint", 2),
    ];
    let mut seen_consumers = 0usize;
    for path in &slint_files {
        let rel = path
            .strip_prefix(&ui_root)
            .expect("under ui_root")
            .to_string_lossy()
            .replace('\\', "/");
        if rel == "widgets/time-field.slint" {
            continue;
        }
        let src = blanked_ui(&rel);
        if let Some((_, expected)) = expected_consumers.iter().find(|(f, _)| *f == rel) {
            seen_consumers += 1;
            assert_eq!(
                count(&src, "TimeField {"),
                *expected,
                "{rel} instantiates the TimeField widget class"
            );
            assert!(
                !src.text.contains("flyout-site"),
                "{rel} binds no site key (the per-parent quick-open \
                 bindings replaced the four-site mirror)"
            );
        } else {
            assert_eq!(
                count(&src, "TimeField {"),
                0,
                "{rel} never instantiates the TimeField widget class \
                 (no view-level or un-hosted quick-list consumer exists)"
            );
        }
    }
    assert_eq!(
        seen_consumers,
        expected_consumers.len(),
        "every expected TimeField hosting composition was scanned"
    );

    // The three hosting compositions instantiate only INSIDE the
    // balanced `{ ... }` bodies of the four gated overlay-host mount
    // units (the editor unit's picker face, the timer unit, the two
    // track faces).
    let src = blanked_ui("app-window.slint");
    let span = key_root_span(&src);
    let legal_units: Vec<(&str, (usize, usize))> = [
        "editor-unit := Rectangle",
        "timer-unit := Rectangle",
        "track-unit := Rectangle",
        "track-modal-unit := Rectangle",
    ]
    .iter()
    .map(|head| {
        let rel = src.text[span.0..span.1]
            .find(head)
            .unwrap_or_else(|| panic!("{head} exists inside key-root"));
        (*head, block_after(&src, span.0 + rel))
    })
    .collect();
    for marker in ["DatePicker {", "TimerSetter {", "TrackEntriesPanel {"] {
        let mut from = span.0;
        let mut found = 0usize;
        while let Some(rel) = src.text[from..span.1].find(marker) {
            let at = from + rel;
            from = at + marker.len();
            found += 1;
            let inside_legal_unit = legal_units
                .iter()
                .any(|(_, (start, end))| at > *start && at < *end);
            assert!(
                inside_legal_unit,
                "{marker} at byte {at} instantiates outside every legal \
                 overlay-host mount unit's balanced body"
            );
        }
        assert!(
            found > 0,
            "{marker} instantiates at least once in app-window.slint"
        );
    }
}

/// The P4 capture + target-board dropdown structural contract (M3b
/// B2d, #1254): the modal-embedded `capture-target` dropdown nests as
/// `capture-host`'s `ChildOverlayPanel` inside `capture-unit` (no
/// underlay, `#1823` deadspace knob, mount-site child-first
/// `accepted`/`dismissed` ladder), `dropdown-host` excludes
/// `capture-target` and keeps only the 7 view-level consumers,
/// closed background dropdowns guard `changed anchor-abs-x/y` on
/// `if (root.open)`, and no other `ModalDialogHost` mounts a
/// `Dropdown` consumer.
#[test]
#[allow(clippy::too_many_lines)] // one mount grammar + totality walk, kept flat
fn the_capture_target_dropdown_nests_as_child_and_leaves_dropdown_host_for_views() {
    let src = blanked_ui("app-window.slint");
    let span = key_root_span(&src);
    let key_root = &src.text[span.0..span.1];

    let unit_rel = key_root
        .find("capture-unit := Rectangle")
        .expect("capture-unit := Rectangle exists inside key-root");
    let unit_block = block_after(&src, span.0 + unit_rel);
    let unit_body = &src.text[unit_block.0..unit_block.1];

    let host_rel = unit_body
        .find("capture-host := ModalDialogHost")
        .expect("capture-host := ModalDialogHost is declared in capture-unit");
    let host_block = block_after(&src, unit_block.0 + host_rel);
    let host_body = &src.text[host_block.0..host_block.1];
    assert!(
        host_body.contains("child-open:") && host_body.contains("child-dismissed =>"),
        "capture-host carries the #1823 C-4(a) deadspace knob"
    );
    let dead_route = block_after(
        &src,
        host_block.0
            + host_body
                .find("child-dismissed =>")
                .expect("capture-host routes child-dismissed"),
    );
    assert!(
        src.text[dead_route.0..dead_route.1].contains("DropdownFacts.open = false"),
        "capture-host's deadspace knob closes only the target dropdown"
    );
    for (route_head, parent_seam) in [
        ("accepted => {", "root.capture_accepted()"),
        ("dismissed => {", "root.capture_dismiss_requested()"),
    ] {
        let route_rel = host_body
            .find(route_head)
            .unwrap_or_else(|| panic!("capture-host declares `{route_head}`"));
        let route_block = block_after(&src, host_block.0 + route_rel);
        let route_body = &src.text[route_block.0..route_block.1];
        let child = route_body
            .find("DropdownFacts.open = false")
            .unwrap_or_else(|| panic!("capture-host's `{route_head}` closes the child first"));
        let parent = route_body
            .find(parent_seam)
            .unwrap_or_else(|| panic!("capture-host's `{route_head}` falls back to {parent_seam}"));
        assert!(
            child < parent,
            "capture-host's `{route_head}` resolves child-first AT THE MOUNT"
        );
    }

    let child_rel = unit_body[host_block.1 - unit_block.0..]
        .find("ChildOverlayPanel {")
        .expect("capture-unit declares ChildOverlayPanel after capture-host")
        + (host_block.1 - unit_block.0);
    assert!(
        child_rel > host_rel,
        "capture-target's ChildOverlayPanel declares after capture-host"
    );
    let child_block = block_after(&src, unit_block.0 + child_rel);
    let child_body = &src.text[child_block.0..child_block.1];
    for binding in [
        "anchor-x: DropdownFacts.anchor-x;",
        "anchor-y: DropdownFacts.anchor-y;",
        "anchor-width: DropdownFacts.anchor-width;",
        "anchor-height: DropdownFacts.anchor-height;",
        "viewport-width: root.width;",
        "viewport-floor: status.y;",
        "panel-preferred-width: OverlayMenuWidth.menu-width(DropdownFacts.anchor-width, root.width);",
        "if (capture-unit.target-open): DropdownFlyout",
        "root.capture-target-picked(index)",
    ] {
        assert!(
            child_body.contains(binding),
            "capture-unit's ChildOverlayPanel binds `{binding}`"
        );
    }
    assert!(
        !child_body.contains("scrim: true"),
        "capture-unit's ChildOverlayPanel stays underlay-free (light-dismiss family)"
    );
    for hook in [
        "changed open => {",
        "changed panel-x => {",
        "changed panel-y => {",
    ] {
        let rel = child_body
            .find(hook)
            .unwrap_or_else(|| panic!("capture-unit's ChildOverlayPanel declares `{hook}`"));
        let block = block_after(&src, child_block.0 + rel);
        let body = &src.text[block.0..block.1];
        assert!(
            body.contains("if (self.open)") && body.contains("DropdownFacts.panel-"),
            "`{hook}` mirrors DropdownFacts.panel-* only while self.open"
        );
    }

    // Window-level `dropdown-host` excludes `capture-target` from both
    // its mount gate and its `row-activated` dispatch arm.
    let dd_rel = key_root
        .find("dropdown-host := AnchoredOverlayHost")
        .expect("dropdown-host exists inside key-root");
    let dd_gate_start = key_root[..dd_rel]
        .rfind("if (")
        .expect("dropdown-host has a conditional mount gate");
    let dd_gate = &key_root[dd_gate_start..dd_rel];
    assert!(
        dd_gate.contains("DropdownFacts.consumer != DropdownConsumer.capture-target"),
        "dropdown-host's mount gate excludes DropdownConsumer.capture-target"
    );
    let dd_block = block_after(&src, span.0 + dd_rel);
    assert!(
        !src.text[dd_block.0..dd_block.1].contains("DropdownConsumer.capture-target"),
        "dropdown-host carries no dead capture-target arm"
    );

    // Closed background dropdowns never clobber `DropdownFacts.anchor-*`
    // on resize/reflow.
    let dd_widget = blanked_ui("widgets/dropdown.slint");
    for hook in [
        "changed anchor-abs-x => {",
        "changed anchor-abs-y => {",
        "changed anchor-w => {",
    ] {
        let at = dd_widget
            .text
            .find(hook)
            .unwrap_or_else(|| panic!("dropdown.slint declares `{hook}`"));
        let block = block_after(&dd_widget, at);
        let body = &dd_widget.text[block.0..block.1];
        assert!(
            body.contains("if (root.open)"),
            "dropdown.slint `{hook}` guards anchor-fact writes on `if (root.open)`"
        );
    }

    // Modal-dropdown totality walk: only the 5 known UI files host a
    // `Dropdown`, and among all `ModalDialogHost` bodies in
    // `app-window.slint`, only `CaptureOverlay` (inside `capture-unit`)
    // hosts one.
    let ui_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("ui");
    let slint_files = all_ui_slint_files();
    let expected_dd_files = [
        ("compositions/board-bar.slint", 2usize),
        ("compositions/capture-overlay.slint", 1),
        ("compositions/habits.slint", 1),
        ("views/settings-view.slint", 1),
        // 3 since #1766 (2026-12-15): the habit edit form's Board row
        // joins the task variant's two — window-level (the shared
        // detail surface is not a ModalDialogHost body).
        ("views/task-view.slint", 3),
    ];
    let mut seen_dd_files = 0usize;
    for path in &slint_files {
        let rel = path
            .strip_prefix(&ui_root)
            .expect("under ui_root")
            .to_string_lossy()
            .replace('\\', "/");
        if rel == "widgets/dropdown.slint" {
            continue;
        }
        let file = blanked_ui(&rel);
        let found = count(&file, "Dropdown {") + count(&file, "inherits Dropdown")
            - count(&file, "inherits Dropdown {");
        if let Some((_, expected)) = expected_dd_files.iter().find(|(f, _)| *f == rel) {
            seen_dd_files += 1;
            assert_eq!(found, *expected, "{rel} Dropdown consumer count matches");
        } else {
            assert_eq!(
                found, 0,
                "{rel} introduced a new Dropdown consumer; if modal-embedded it must nest as a ChildOverlayPanel"
            );
        }
    }
    assert_eq!(seen_dd_files, expected_dd_files.len());

    let modal_heads = host_heads(&src, span, "ModalDialogHost");
    let dd_host_markers = [
        "Dropdown {",
        "BoardBar {",
        "CaptureOverlay {",
        "HabitsSection {",
        "SettingsView {",
        "SettingsPicker {",
        "TaskView {",
    ];
    let mut capture_overlay_seen = 0usize;
    for head in modal_heads {
        let block = block_after(&src, head);
        let body = &src.text[block.0..block.1];
        for marker in dd_host_markers {
            if body.contains(marker) {
                assert!(
                    marker == "CaptureOverlay {" && head > unit_block.0 && head < unit_block.1,
                    "ModalDialogHost at byte {head} mounts Dropdown consumer `{marker}` outside capture-unit"
                );
                capture_overlay_seen += 1;
            }
        }
    }
    assert_eq!(
        capture_overlay_seen, 1,
        "exactly one ModalDialogHost (capture-host) mounts CaptureOverlay"
    );

    // Lifecycle close arms: closing capture clears `DropdownFacts.open`
    // for `CaptureTarget` in both `adapter/sync.rs` and `adapter/refresh.rs`.
    for (file, fn_marker) in [
        ("adapter/sync.rs", "pub(in crate::adapter) fn sync("),
        ("adapter/refresh.rs", "fn push_capture_target("),
    ] {
        let rust = blanked_rust(file);
        let at = rust
            .text
            .find(fn_marker)
            .unwrap_or_else(|| panic!("{file} defines `{fn_marker}`"));
        let block = block_after(&rust, at);
        let body = &rust.text[block.0..block.1];
        assert!(
            body.contains("DropdownConsumer::CaptureTarget") && body.contains("set_open(false)"),
            "{file} `{fn_marker}` clears DropdownFacts.open when capture closes"
        );
    }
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
    let quick = editor_body[route..]
        .find("TimeFieldFacts.open")
        .expect("the quick-list rung leads the mount route (M3b B2c)");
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
        quick < gate && gate < child && child < parent,
        "child-first: the quick-list rung, then the picker gate, the \
         picker's dismiss seam, then the parent's settle"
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
    // The modal-takeover settle closes the dropdown flyout (the
    // shared `keep: None` half — #1911; the OpenMenu arm's #813
    // z-order law now owns every Global-chord opener through the
    // one funnel).
    let sync = blanked_rust("adapter/sync.rs");
    let settle_at = sync
        .text
        .find("fn settle_sibling_popovers")
        .expect("the shared popover settle exists");
    let settle_block = block_after(&sync, settle_at);
    let settle_body = &sync.text[settle_block.0..settle_block.1];
    assert!(
        settle_body.contains("close_switcher_flyout")
            && settle_body.contains("DropdownFacts")
            && settle_body.contains("set_open(false)"),
        "the modal-takeover settle closes the dropdown family"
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
/// time, CLOSES-THE-OTHER everywhere, never refuse; the family's
/// modal member extended by Decision 28, #1990 — the habit-history
/// dialog's subject-resolved opener, joined by the palette's
/// id-exact habit commit, #2006). Every opener of the independent
/// popover family settles its armed siblings through the one funnel
/// (`settle_sibling_popovers`, `sync.rs`), and the funnel disarms
/// each of the three popovers through its existing dismissal funnel.
/// This is the flipped stage-A absence scan: the behaviour halves are
/// the sibling journeys' pins (`us4_s1`, `us4_s2`, `us4_s3`); this
/// scan asserts the arms exist at each opener site (the
/// `HabitPauseOpen` effect arm over the armed setter is the one arm
/// with no journey leg of its own — the seam arm of the same opener
/// is pinned, and both arms run the one funnel).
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

    // Decision 28 (#1990): the habit-history dialog joins the family —
    // its subject-resolved opener (the interpret arm's and the editor
    // History-row seam's shared funnel) runs the settle before the
    // dialog mounts, the export dialog's shape. #2006: the palette's
    // id-exact habit commit joins through its own funnel below.
    let open_at = effects
        .text
        .find("pub(in crate::adapter) fn open_habit_history_from_subject")
        .expect("the history opener funnel exists");
    let open_block = block_after(&effects, open_at);
    let open_body = &effects.text[open_block.0..open_block.1];
    assert!(
        open_body.contains("settle_sibling_popovers"),
        "the history opener settles the armed popovers (setter, \
         quota, pause) before the dialog mounts"
    );
    assert!(
        open_body.find("settle_sibling_popovers") < open_body.find("open_habit_history("),
        "the settle runs before the history dialog mounts"
    );

    // #2006 (clause 4's universal sentence — the palette route): the
    // palette's habit commit is an independent opener — its
    // id-parameterized settle funnel runs the family settle, and all
    // three commit sites run the funnel BEFORE the jump (each site's
    // ordering pin mirrors the sibling opener's above).
    let target_settle_at = effects
        .text
        .find("fn settle_palette_target")
        .expect("the palette jump's settle funnel exists");
    let target_settle_block = block_after(&effects, target_settle_at);
    assert!(
        effects.text[target_settle_block.0..target_settle_block.1]
            .contains("settle_sibling_popovers"),
        "the palette jump's settle funnel runs the family settle"
    );
    let invoke_at = effects
        .text
        .find("fn apply_palette_invoke")
        .expect("the palette invoke funnel exists");
    let invoke_block = block_after(&effects, invoke_at);
    let invoke_body = &effects.text[invoke_block.0..invoke_block.1];
    assert!(
        invoke_body.contains("settle_palette_target")
            && invoke_body.find("settle_palette_target") < invoke_body.find(".palette_jump("),
        "the invoke funnel settles before the jump"
    );
    let show_task_at = interpret
        .text
        .find("(Flow::Palette { .. }, UiEffect::ShowTask) =>")
        .expect("the palette ShowTask interpret arm exists");
    let show_task_arrow = interpret.text[show_task_at..]
        .find("=>")
        .map(|offset| show_task_at + offset)
        .expect("the arm's fat arrow follows its pattern");
    let show_task_block = block_after(&interpret, show_task_arrow);
    let show_task_body = &interpret.text[show_task_block.0..show_task_block.1];
    assert!(
        show_task_body.contains("settle_palette_target")
            && show_task_body.find("settle_palette_target") < show_task_body.find(".palette_jump("),
        "the NavShowTask palette arm settles before the jump"
    );
    let board = blanked_rust("adapter/seams/board.rs");
    let row_at = board
        .text
        .find("on_palette_row_activated")
        .expect("the palette row-activation seam exists");
    let row_block = block_after(&board, row_at);
    let row_body = &board.text[row_block.0..row_block.1];
    assert!(
        row_body.contains("settle_palette_target")
            && row_body.find("settle_palette_target") < row_body.find(".palette_jump("),
        "the row-activation seam settles before the jump"
    );
}

/// The chord-route rows' settled basis (the stage-3 review's sweep
/// revision, RE-PINNED by the 2026-12-21 #2111 option-B ruling).
/// The SETTER now arms a TOTAL mask: the `TimerSetter` context
/// token joins `actions.rs`'s `ContextId` enum, `shell.rs`'s arming
/// facts, `keyscope.rs`'s mask arms, and every preset's masks list —
/// `Keymap::visible_chain` (the resolution walk, D11/D12, pinned at
/// the keymap layer) truncates at it and the Global-bound menu and
/// undo-picker chords NEVER resolve over the armed setter (the
/// quota's posture; the Decision-27-era "arms no masking key head"
/// record this scan replaced is the ruling's supersession, its
/// settle rows keeping the direct-route faces). The QUOTA arms the
/// same TOTAL mask — `ContextId::HabitQuota` sits in every preset's
/// masks list, so the same truncation blocks the chords over it.
/// Both presets bind the chords in the `Global` context (the route
/// the truncation retires).
#[test]
fn the_setter_arms_its_total_mask_so_the_global_chords_starve() {
    // The setter's mask arming: the context variant (actions), the
    // shell mirror fact, and the keyscope scope arm all carry their
    // token (the scanner blanks comments — the code tokens count).
    for (file, token) in [
        ("actions.rs", "TimerSetter"),
        ("shell.rs", "timer_setter"),
        ("keyscope.rs", "timer_setter"),
    ] {
        let src = blanked_rust(file);
        assert!(
            count(&src, token) > 0,
            "{file} carries the {token} token (the setter arms its \
             total mask — the #2111 option-B ruling)"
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
    // The quota's and the setter's arming heads are total masks (the
    // truncation's input: the visible chain stops at them, so the
    // Global tail never resolves while either is armed).
    let masks_at = presets
        .text
        .find("fn masks")
        .expect("the presets' masks list exists");
    let masks_body = block_after(&presets, masks_at);
    for context in ["ContextId::HabitQuota", "ContextId::TimerSetter"] {
        assert!(
            presets.text[masks_body.0..masks_body.1].contains(context),
            "the presets' masks list carries {context} (the arming \
             head is a total mask)"
        );
    }
}

/// The Decision 27 dialog rows' basis (#1825): the export and
/// habit-history dialogs' arming heads are TOTAL masks — the presets'
/// masks list carries both contexts, and keyscope's scope walk
/// returns the mask head + `ViInsert` + Global over each armed dialog.
/// `visible_chain` truncates at the mask head (D11/D12, pinned at
/// the keymap layer), so no Global-bound chord resolves while a
/// dialog is armed — the shape the quota's rows established.
#[test]
fn the_dialog_arming_heads_are_total_masks_excluding_the_chord_hosts() {
    let presets = blanked_rust("keymap/presets.rs");
    let masks_at = presets
        .text
        .find("fn masks")
        .expect("the presets' masks list exists");
    let masks_body = block_after(&presets, masks_at);
    for context in ["ContextId::ExportDialog", "ContextId::HabitHistory"] {
        assert!(
            presets.text[masks_body.0..masks_body.1].contains(context),
            "the presets' masks list carries {context} (the dialog's \
             arming head is a total mask)"
        );
    }
    let keyscope = blanked_rust("keyscope.rs");
    for (arm, head) in [
        ("if shell.export_dialog", "ContextId::ExportDialog"),
        ("if shell.habit_history", "ContextId::HabitHistory"),
    ] {
        let at = keyscope
            .text
            .find(arm)
            .unwrap_or_else(|| panic!("keyscope declares `{arm}`"));
        let block = block_after(&keyscope, at);
        let body = &keyscope.text[block.0..block.1];
        for context in [head, "ContextId::ViInsert", "ContextId::Global"] {
            assert!(
                body.contains(context),
                "the keyscope walk returns `{context}` over the armed \
                 dialog (the mask head + ViInsert + Global shape)"
            );
        }
    }
}

/// The Decision 28 history-dialog rows' basis (#1990, superseding
/// Decision 27's honest `StackedAccepted` tabulation; the PAUSE
/// half re-pinned by the 2026-12-21 #2150 option-1 ruling): the
/// chord route over the armed SETTER stays live by CHAIN MECHANICS
/// (the setter's plain chain — the Decision 28 record, the settle
/// keeping the direct-route faces), while the pause editor now arms
/// the `HabitPause` TOTAL mask — keyscope's walk carries the token,
/// the masks list names the context, `visible_chain` truncates at
/// it, and the Today-bound binding never resolves over the armed
/// editor (the route's class over the pause is `ExclusiveByMask`).
/// The opener's settle (`settle_sibling_popovers` inside
/// `open_habit_history_from_subject`, whose membership and
/// before-the-mount order the family scan pins) remains the
/// foreclosure for the setter face. The palette's id-exact habit
/// commit is the dialog's second route (#2006): it settles through
/// `settle_palette_target` and mounts by id, outside this
/// subject-chain basis.
#[test]
fn the_history_chord_route_is_chain_live_and_settled_by_the_opener() {
    // The pause editor arms its total mask: the scope arm reads the
    // flag and the masks list names the context (the #2150 option-1
    // ruling — the setter's half is pinned by
    // `the_setter_arms_its_total_mask_so_the_global_chords_starve`).
    let keyscope = blanked_rust("keyscope.rs");
    assert!(
        count(&keyscope, "HabitPause") > 0,
        "keyscope carries the HabitPause token (the pause editor \
         arms its masking head — the #2150 option-1 ruling)"
    );
    let presets = blanked_rust("keymap/presets.rs");
    let masks_at = presets
        .text
        .find("fn masks")
        .expect("the presets' masks list exists");
    let masks_body = block_after(&presets, masks_at);
    assert!(
        presets.text[masks_body.0..masks_body.1].contains("HabitPause"),
        "the presets' masks list names the HabitPause context (the \
         pause editor's arming head is a total mask)"
    );
    // The history chord stays Today-bound (the binding the mask
    // truncation retires over the armed editor; the setter's plain
    // chain keeps it live — the Decision 28 route).
    assert!(
        presets
            .text
            .contains("(ActionId::HabitHistory, ContextId::Today"),
        "the presets bind the history opener at ContextId::Today (the \
         chord resolves over a chain that retains Today)"
    );
    // The arm routes through the settle-carrying subject-resolved
    // opener (the arm convention: no settle duplicated in the arm —
    // the chord arm and the editor's History-row seam converge on the
    // funnel that owns the settle; the palette's id-exact commit
    // settles separately through `settle_palette_target`, #2006).
    let interpret = blanked_rust("adapter/interpret.rs");
    let arm_at = interpret
        .text
        .find("(Flow::None, UiEffect::HabitHistoryOpen) =>")
        .expect("the history opener's interpret arm exists");
    let arm_block = block_after(&interpret, arm_at);
    assert!(
        interpret.text[arm_block.0..arm_block.1].contains("open_habit_history_from_subject"),
        "the desktop arm routes through the one opener that carries \
         the settle"
    );
}

/// The view-bound row-menu chord's twin (#1916): the `Shift+F10`
/// route is live by CHAIN MECHANICS over the mask-less popovers —
/// the binding rows are Board- and Today-bound (the pair the
/// mask-less popovers' plain chain retains; neither popover arms a
/// mask and neither read sits in the presets' masks list, the
/// history scan's basis twins here) — and the route's ONE landing
/// (`open_row_menu_keyboard`) runs the modal-takeover prelude (the
/// foreign-flow settle + the `keep: None` sibling settle) BEFORE
/// either subject's opener mounts the menu. The co-open foreclosure
/// is the OPENER's settle (the `ExclusiveByAdapter` class, not
/// `ExclusiveByMask`), in the before-the-open order the setter
/// seam's scan pins for its own family.
#[test]
fn the_row_menu_chord_route_is_chain_live_and_settled_by_the_opener() {
    // The binding rows ride the plain chain: Board- and Today-bound
    // (the view context the mask-less popover's chain retains while
    // no text field holds the insert phase).
    let presets = blanked_rust("keymap/presets.rs");
    for context in ["ContextId::Board", "ContextId::Today"] {
        assert!(
            presets
                .text
                .contains(&format!("(ActionId::RowMenu, {context}")),
            "the presets bind the row-menu opener at {context} (the \
             chord resolves over a chain that retains the view \
             context)"
        );
    }
    // The chord route carries the settle at its one landing, before
    // the first opener call (the before-the-open order; the task
    // arm's mirror sits between the two checked names and is
    // doc-tested by the journey).
    let effects = blanked_rust("adapter/effects.rs");
    let route_at = effects
        .text
        .find("fn open_row_menu_keyboard")
        .expect("the row-menu chord route exists");
    let route_block = block_after(&effects, route_at);
    let route_body = &effects.text[route_block.0..route_block.1];
    assert!(
        route_body.contains("settle_foreign_flow_for_modal")
            && route_body.contains("settle_sibling_popovers"),
        "the chord route runs the modal-takeover prelude (the foreign \
         flow settle + the sibling popover settle)"
    );
    assert!(
        route_body.find("settle_sibling_popovers") < route_body.find("open_habit_context_menu"),
        "the settle runs before the opener mounts the menu"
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
