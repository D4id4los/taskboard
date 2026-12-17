// SPDX-License-Identifier: MIT OR Apache-2.0

//! The roaming re-merge observer (the #701 consumption round,
//! US-2/S2): one app-lane actor watching the published roaming home.
//! When the home changes — a fleet ingest folded a row, or a local
//! publish landed — the observer re-merges the effective snapshot
//! (the config file's explicit map over the home) and applies it
//! through the landed whole-snapshot `UpdateSettings` path, so a
//! mid-session fleet edit applies live with no restart. The app lane
//! stays the snapshot's single writer (#685): the observer *mints*,
//! the engine applies.
//!
//! Silence laws: a pass whose fold output equals the published
//! snapshot applies nothing and stamps nothing (no `UpdateSettings`
//! apply, no publish, no stamp); a pass whose config read fails
//! contributes nothing (the US-1/S2 escape — the published snapshot
//! stands until a good pass). The observer never publishes: the home
//! is the source of this pass, and publishing its own contents back
//! would be a no-op at best and a fleet clobber at worst — the
//! divergence surfaces carry a both-present posture to the user
//! instead.
//!
//! Shutdown mirrors the config watcher: exit on the system bus's
//! graceful `Shutdown` broadcast or channel close, never outliving
//! the engine.

use std::path::PathBuf;

use taskboard_domain::{EngineSignal, StateCommand, SystemEvent};
use tokio::sync::broadcast;

use crate::config::AppConfig;

/// The observer actor's event loop (US-2/S1–S2): wake on every engine
/// signal, act only when the published roaming home changed since the
/// last look, re-merge, apply on difference. Exits on the system bus's
/// `Shutdown` or when the signal channel closes (the engine stopped —
/// the session keeps its last-known-good state).
pub(crate) async fn run(
    watched: PathBuf,
    engine: taskboard_state::EngineHandle,
    mut shutdown: broadcast::Receiver<SystemEvent>,
) {
    let mut signals = engine.subscribe();
    let mut last_home = engine.shared_state().load().roaming.clone();
    loop {
        tokio::select! {
            biased;
            () = wait_shutdown(&mut shutdown) => return,
            signal = signals.recv() => match signal {
                Ok(EngineSignal::StateUpdated) | Err(broadcast::error::RecvError::Lagged(_)) => {}
                Err(broadcast::error::RecvError::Closed) => return,
            },
        }
        let state = engine.shared_state().load();
        if state.roaming == last_home {
            // A publish whose home did not change (the ordinary
            // command traffic): no re-merge, no apply (US-2/S2's
            // no-op-ingest silence).
            continue;
        }
        last_home = state.roaming.clone();
        re_merge(&watched, &engine).await;
    }
}

/// One re-merge pass (US-2/S2): gather the config layer's inputs,
/// fold the home over the effective base, apply on difference.
///
/// The base mints from the *effective* chain (defaults → toml → env)
/// and is validated first: a refusal keeps the published snapshot —
/// the config layer's own gates are the authority for whether this
/// file boots at all.
async fn re_merge(watched: &std::path::Path, engine: &taskboard_state::EngineHandle) {
    let state = engine.shared_state().load();
    let home = state.roaming.clone();
    let published = state.settings.clone();
    let Some(inputs) = crate::ui::roaming_merge_inputs(Some(watched)) else {
        tracing::warn!("the re-merge pass's config read failed; the published snapshot stands");
        return;
    };
    let Ok(effective) = AppConfig::extract_raw(Some(watched)) else {
        tracing::warn!(
            "the re-merge pass's effective decode failed; the published snapshot stands"
        );
        return;
    };
    if effective.validate().is_err() {
        tracing::warn!(
            "the re-merge pass's config failed validation; the published snapshot stands"
        );
        return;
    }
    let merged = taskboard_domain::merge_roaming_settings(
        &effective.settings_snapshot(),
        &inputs.explicit,
        &home,
        &inputs.env_locked,
    );
    if merged == published {
        // The fold found nothing changed: silent — no apply, no stamp
        // (the trap list's re-merge silence law).
        return;
    }
    if let Err(err) = engine
        .execute(StateCommand::UpdateSettings {
            settings: Box::new(merged),
        })
        .await
    {
        tracing::warn!(%err, "the re-merged snapshot did not apply");
    }
}

/// Drive the shutdown wait: resolves on the graceful
/// `SystemEvent::Shutdown` (the watcher's shutdown-ordering contract)
/// or when the system bus closes — both are the actor's exit.
async fn wait_shutdown(rx: &mut broadcast::Receiver<SystemEvent>) {
    loop {
        match rx.recv().await {
            Ok(SystemEvent::Shutdown) | Err(broadcast::error::RecvError::Closed) => return,
            Ok(_) | Err(broadcast::error::RecvError::Lagged(_)) => {}
        }
    }
}

/// The observer's spawn glue: the same path-resolution rule and
/// shutdown subscription posture the config watcher's spawn uses.
/// Returns the spawned actor's join handle.
#[must_use]
pub fn spawn(
    system: &broadcast::Sender<SystemEvent>,
    engine: &taskboard_state::EngineHandle,
    resolved_path: PathBuf,
) -> tokio::task::JoinHandle<()> {
    let shutdown_rx = system.subscribe();
    let engine_clone = engine.clone();
    tokio::spawn(run(resolved_path, engine_clone, shutdown_rx))
}
