// SPDX-License-Identifier: AGPL-3.0-only

//! The delivery-health and audio-posture test hand-overs (round-3
//! chunk 7, D31; ruling 37a, #1322).

use taskboard_ui_slint::presentation::{AudioPosture, DeliveryHealth};

/// A detached delivery-health receiver (its sender dropped): the
/// hand-over the mount tests that don't exercise the health lane use.
#[must_use]
pub fn detached_health() -> tokio::sync::watch::Receiver<DeliveryHealth> {
    let (_tx, rx) = tokio::sync::watch::channel(DeliveryHealth::default());
    rx
}

/// A default-seeded detached audio-posture receiver (its sender
/// dropped): the posture lane's twin of [`detached_health`] — the
/// mount sites that don't exercise the posture lane use it; the
/// posture journeys bring their own channel.
#[must_use]
pub fn detached_audio() -> tokio::sync::watch::Receiver<AudioPosture> {
    let (_tx, rx) = tokio::sync::watch::channel(AudioPosture::default());
    rx
}
