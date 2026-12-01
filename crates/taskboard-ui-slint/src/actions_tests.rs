// SPDX-License-Identifier: AGPL-3.0-only
//! The board consent captions' typed facts (wave-1 US-3, OD-4,
//! #357/#980): the phrase-table selection is asserted through the
//! typed [`crate::presentation::RecoveryFacts`] fold — never caption
//! text (the round law; the caption strings are unasserted render
//! output). The delete/archive copy used to claim the verbs were not
//! undoable; the wave-1 reclassification made that false copy (the
//! r1-erratum caption law).

use crate::presentation::{
    board_archive_caption, board_archive_recovery_facts, board_delete_caption,
    board_delete_recovery_facts, board_delete_redo_caption,
};

/// US-3/S1 (W-1, AC-1): the armed delete strip's caption facts — the
/// undoability fact is ON, and the remote leg is the typed
/// `remote_restored: false` (OD-1: the remote Deck board is never
/// resurrected; the restore is local, an already-pushed delete comes
/// back unbound).
#[test]
fn us3_s1_board_delete_caption_facts() {
    let facts = board_delete_recovery_facts();
    assert!(facts.undoable, "the delete names its undo window");
    assert!(!facts.remote_restored, "the remote board is not restored");
    // The phrase table renders the armed facts' selection; the string
    // is render output (never an oracle) — the structural fact is
    // that the armed facts produce a caption at all.
    assert_ne!(board_delete_caption(&facts), "");
    assert_ne!(board_delete_redo_caption(&facts, "Project Alpha"), "");
}

/// US-3/S2 (W-2, AC-1): the armed archive strip's caption fact — the
/// archive is undoable within the retention window; the old "this
/// verb has no undo" claim is gone.
#[test]
fn us3_s2_board_archive_caption_fact() {
    let facts = board_archive_recovery_facts();
    assert!(facts.undoable, "the archive names its undo window");
    assert!(
        !facts.remote_restored,
        "the archive has no remote-destruction leg"
    );
    assert_ne!(board_archive_caption(&facts), "");
}
