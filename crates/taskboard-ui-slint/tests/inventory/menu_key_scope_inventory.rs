// SPDX-License-Identifier: AGPL-3.0-only

//! The single-key-scope containment inventory (#870 stage A): the
//! issue's headline premise — "the menu panel mounts outside the
//! single key scope" — is stale on `origin/main` (the M3b menu
//! key-scope plan's fact 1: the §5.1 chrome-inside law plus PR
//! #1800's hosted menu put every window-level mount, the menu host
//! included, inside `key-root`'s subtree). This inventory pins that
//! containment structurally so it cannot regress silently: the menu
//! host block sits exactly one brace level inside `key-root`, and
//! every window-level host-family head lives inside the scope's
//! span — the capture tunnel visits every focused item's ancestors,
//! so the single key path must wrap the whole tree.
//!
//! The behavioral half is the T25 raw-key journey (unit layer,
//! `keymap_adapter_tests::injected_keys_open_navigate_and_invoke_the_menu`):
//! `:` opens, `j`/`k` move the shell cursor, Return invokes — through
//! the root capture scope with the menu host mounted. It runs in
//! every suite; this inventory adds no duplicate.
//!
//! Structural scanning only (no platform init).

use crate::overlay_host_stacking_inventory::{host_heads, key_root_span};

#[test]
fn the_menu_host_mounts_one_level_inside_the_single_key_scope() {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("ui")
        .join("app-window.slint");
    let src = crate::source_scan::Blanked::blank(
        &std::fs::read_to_string(&path).expect("app-window.slint reads"),
    );
    let span = key_root_span(&src);

    // The menu host block exists and sits INSIDE key-root's span.
    let menu_at = src.text[span.0..span.1]
        .find("menu-host :=")
        .expect("menu-host := mounts inside key-root (#870's resolved headline)")
        + span.0;

    // Exactly one level inside: a sibling of the chrome VerticalLayout
    // (the §5.1 law's shape — the capture tunnel visits the focused
    // item's ancestors, so the menu rows' keys reach the root capture).
    assert_eq!(
        src.depth[menu_at], src.depth[span.0],
        "the menu host block sits at the key-root body's own level \
         (one level inside the scope), not nested deeper and never \
         outside the scope"
    );
}

#[test]
fn every_window_level_host_head_lives_inside_the_key_scope() {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("ui")
        .join("app-window.slint");
    let src = crate::source_scan::Blanked::blank(
        &std::fs::read_to_string(&path).expect("app-window.slint reads"),
    );
    let span = key_root_span(&src);

    // No host-family head of any window-level family may appear
    // OUTSIDE the key-root span (the import block names them above
    // it; a mount outside the scope would be the #870 regression).
    for family in [
        "AnchoredOverlayHost",
        "ModalDialogHost",
        "ActionMenu",
        "TooltipPanel",
        "ChildOverlayPanel",
    ] {
        let mut from = 0usize;
        while let Some(rel) = src.text[from..].find(family) {
            let at = from + rel;
            from = at + family.len();
            // Only instantiation heads (`Name {`), skipping imports.
            let rest = &src.text[at + family.len()..];
            let brace = rest.find('{').unwrap_or(rest.len());
            if !rest[..brace].chars().all(char::is_whitespace) {
                continue;
            }
            assert!(
                at >= span.0 && at <= span.1,
                "a {family} mount head sits OUTSIDE the key-root span \
                 (the #870 regression: the capture tunnel would never \
                 visit its subtree's focused items)"
            );
        }
    }

    // And positively: the host heads found inside the span are the
    // swept family's full set (no host lost).
    let mut inside = 0usize;
    for family in [
        "AnchoredOverlayHost",
        "ModalDialogHost",
        "ActionMenu",
        "TooltipPanel",
        "ChildOverlayPanel",
    ] {
        inside += host_heads(&src, span, family).len();
    }
    assert!(
        inside >= 26,
        "the swept host-head set lives inside key-root (got {inside})"
    );
}
