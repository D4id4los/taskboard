// SPDX-License-Identifier: AGPL-3.0-only
//! `taskboard-app` bootstrap library.
//!
//! Everything the `taskboard` binary does except process-glue lives
//! here so integration tests, doc tests, and every future frontend
//! (Phase 6 CLI subcommands, Phase 7 UI) can boot the same in-process
//! core (ADR 0008):
//!
//! - [`config`]: figment-backed, secret-free-by-construction
//!   [`AppConfig`](config::AppConfig).
//! - [`secrets`]: the [`CredentialStore`](secrets::CredentialStore)
//!   port, keyring + env stores, and the redacting
//!   [`AppPassword`](secrets::AppPassword).
//! - [`bootstrap`]: the actor-graph wiring and the [`App`] handle with
//!   its graceful [`shutdown`](bootstrap::App::shutdown) sequence.
//! - [`lockfile`]: the per-database instance lock (one core per
//!   database; OS-released on process death).
//! - [`commands`]: the operator-facing command handlers (ADR 0009) —
//!   `login`, `boards`, `tasks`, `sync` — with the `--json` output
//!   contract; the binary is dispatch + exit codes.
//! - [`repl`]: the interactive session frontend (ADR 0011) — one booted
//!   core, one line per invocation.
//! - [`cli`]: the clap surface.
//!
//! This is internal API (the workspace is `publish = false`): no
//! stability promises across crates. Tracing is initialized by the
//! binary; the lib only *emits* spans (subscriber-less tests make the
//! macros no-ops).

#![forbid(unsafe_code)]

pub mod authority;
pub mod board_move_ceremony;
pub mod bootstrap;
pub mod cli;
pub mod commands;
mod completion;
pub mod config;
mod config_watcher;
pub mod connections;
mod connector_ceremonies;
pub mod connectors;
pub mod escalation;
pub mod files_sync_surface;
mod focus;
pub mod ipc;
pub mod lockfile;
#[cfg(unix)]
pub mod masked_read;
pub mod migration;
pub mod notifications;
pub(crate) mod platform_dirs;
pub mod repl;
mod repl_history;
pub mod secrets;
pub mod settings_merge;
pub mod settings_overlay;
pub mod signals;
pub mod status_remediation;
#[cfg(test)]
mod test_support;
pub mod ui;
pub mod ui_requests;
pub mod web;
// PDF export & print (#624 stage B): compiled only behind the
// `pdf-export` feature — the default (kiosk) tree carries none of it
// (no krilla, no font bytes, no `--what pdf` variant). Private: the
// module serves this crate's export verb only.
pub(crate) mod export_paths;
#[cfg(feature = "pdf-export")]
mod pdf;

/// Application version, taken from the shared workspace version.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub use bootstrap::{App, BootstrapError, ShutdownOutcome, bootstrap, run_until_signal};
