// SPDX-License-Identifier: AGPL-3.0-only

//! The per-surface settle law (dispatch plan §2.6): every atlas
//! capture fn has exactly one entry naming its settle hook. A surface
//! with an extent-report pipeline settles to quiescence (the
//! `settle_today_facts` contract), everything else settles trivially
//! (`advance_time`(0) + a pass). One table, one place the law lives.
//!
//! Chunk 1 ships the table empty of entries; chunk 2's captures
//! register here by name, and the bijection guard
//! (`harness_selftest::the_settle_hook_table_bijects_with_the_atlas_
//! captures`) keeps the law structural — a capture fn added without a
//! settle entry fails the suite.

/// The settle behaviour a capture must run before its snapshot AND
/// its dump (a dump taken mid-settle poisons the sidecar with
/// mid-layout rects while the PNG — taken after — looks fine; #1336's
/// law, dispatch plan §2.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettleHook {
    /// Quiescence settle over the `TodayClipFacts` tuple — the
    /// `golden_visuals` settle loop (four unchanged passes, 32-pass
    /// deadline), moved here as the shared implementation in chunk 2
    /// (chunk 1 declares the variant only).
    TodayFacts,
    /// No extent-report pipeline: advance the mock clock once and
    /// pass — the `capture_golden` trivial-settle argument.
    Trivial,
}

/// The capture-fn-name → settle-hook table. Keys are the capture
/// functions' names (the repeater refresh guard's allowlist shape),
/// enforced bijectively against the `fn capture_*` definitions under
/// `tests/atlas/` by the structural guard.
pub const SETTLE_HOOKS: &[(&str, SettleHook)] = &[
    // ("capture_board_cell", SettleHook::Trivial), — chunk 2 fills
];
