// SPDX-License-Identifier: AGPL-3.0-only
use crate::mount_tests::handover;
use crate::test_platform::on_slint_thread;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use tracing_subscriber::prelude::*;

type Captured = Arc<Mutex<Vec<(String, BTreeMap<String, String>)>>>;

/// A capturing layer: every event lands as (target, field map),
/// stringified via `Debug` — the typed field survives verbatim.
struct FieldCapture(Captured);

struct FieldVisitor<'a>(&'a mut BTreeMap<String, String>);

impl tracing::field::Visit for FieldVisitor<'_> {
    fn record_str(&mut self, field: &tracing::field::Field, value: &str) {
        self.0.insert(field.name().to_owned(), value.to_owned());
    }

    fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn std::fmt::Debug) {
        self.0.insert(field.name().to_owned(), format!("{value:?}"));
    }
}

impl<S> tracing_subscriber::Layer<S> for FieldCapture
where
    S: tracing::Subscriber,
{
    fn on_event(
        &self,
        event: &tracing::Event<'_>,
        _ctx: tracing_subscriber::layer::Context<'_, S>,
    ) {
        let mut fields = BTreeMap::new();
        event.record(&mut FieldVisitor(&mut fields));
        self.0
            .lock()
            .expect("capture lock")
            .push((event.metadata().target().to_owned(), fields));
    }
}

#[test]
fn mount_emits_exactly_one_structured_first_frame_event() {
    let captured: Captured = Arc::new(Mutex::new(Vec::new()));
    let reader: Captured = Arc::clone(&captured);
    on_slint_thread(move || {
        let subscriber =
            tracing_subscriber::Registry::default().with(FieldCapture(Arc::clone(&captured)));
        // Thread-local default on the slint thread; `mount` runs
        // there, so its event is captured. The guard is dropped at
        // closure end.
        let guard = tracing::subscriber::set_default(subscriber);
        let (state, signals, system, commands, requests_tx, _requests_rx, health) = handover();
        crate::mount(
            state,
            signals,
            system,
            commands,
            requests_tx,
            crate::UiSettings::default(),
            health,
            crate::detached_audio_posture(),
            None,
        )
        .expect("mount succeeds on the null platform");
        drop(guard);
    });
    let events = reader.lock().expect("capture lock");
    let perf_events: Vec<_> = events
        .iter()
        .filter(|(target, _)| target == "taskboard_perf")
        .collect();
    assert_eq!(
        perf_events.len(),
        1,
        "exactly one taskboard_perf event per mount, got: {events:?}"
    );
    let moment = perf_events[0]
        .1
        .get("moment")
        .expect("the first-frame event carries a `moment` field");
    assert_eq!(moment, "first-frame");
}
