// SPDX-License-Identifier: AGPL-3.0-only

//! The layout-atlas suites (#1411), one merged binary: per surface, a
//! golden PNG and a `*.geometry.toml` geometry sidecar captured in the
//! same job — settle, then snapshot, then dump, so pixels and
//! geometry describe the same frame (dispatch plan §2.3). Regeneration
//! runs under the single-job contract (#2171): a regen run names
//! exactly one capture job — `TASKBOARD_REGEN_GOLDENS=1` plus
//! `TASKBOARD_REGEN_JOB=<job>`, filtered to `<job>` — and the harness
//! refuses an unnamed, mismatched, or running-name-disagreeing
//! request before any render or write. The one citable spelling is
//! `scripts/regen-atlas-goldens.sh <job>`; a regen run fails at its
//! marker by design, and the PNG + sidecar diff is the review
//! artefact (`docs/testing_strategy.org` §7 Tier 3).
//!
//! Chunk 1 shipped the harness (the sidecar module
//! (`support::atlas_dump`), the settle-hook table and its structural
//! guard, and the corpus verification over the committed set);
//! chunk 2 lands the primary matrix (board/today/task-view + the
//! task-view short row) and chunk 3 the surface completions.

// The shared harness module, declared exactly once per merged binary:
// `driver.rs`'s platform dispatch runs off process-global `OnceLock`s,
// so a per-member `mod support` copy would multiply the platform init
// and deadlock plain `cargo test` on this target. Members consume it
// via `crate::support`.
#[path = "support/mod.rs"]
mod support;

/// The one-platform mode this merged binary standardizes on: the
/// `support` self-tests read it so their `DriverOptions` agree with
/// the members sharing the process (`driver::run`'s guard asserts one
/// platform per process; see #1016).
pub(crate) const HEADLESS_RENDERER: bool = true;

#[path = "atlas/catalogue.rs"]
mod catalogue;
#[path = "atlas/common.rs"]
mod common;
#[path = "atlas/harness_selftest.rs"]
mod harness_selftest;
#[path = "atlas/legacy_remount.rs"]
mod legacy_remount;
#[path = "atlas/legacy_tail.rs"]
mod legacy_tail;
#[path = "atlas/primary.rs"]
mod primary;
#[path = "atlas/settle_hooks.rs"]
mod settle_hooks;
#[path = "atlas/surfaces.rs"]
mod surfaces;
