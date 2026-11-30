// SPDX-License-Identifier: MIT OR Apache-2.0
//! The #1533 engine persist-leg duration instrumentation pin: one
//! command's persist batch carries the `engine_persist` span (with the
//! `actions` field) and an event carrying `duration_ms` — asserted
//! structurally through a recording `tracing` layer, never log text.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use crate::common::{FixedClock, T0, seed_board_state};
use taskboard_domain::StateCommand;
use taskboard_domain::test_support::{CountingIds, InMemoryRepository};
use taskboard_state::spawn_state_engine;
use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Record};
use tracing::{Event, Subscriber};
use tracing_subscriber::Registry;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::layer::{Context, Layer};

/// One observed span: name + the string rendering of every field.
#[derive(Debug, Clone)]
struct SpanRecord {
    name: String,
    fields: BTreeMap<String, String>,
}

/// One observed event's fields (keyed; values rendered via `Debug`).
type EventRecord = BTreeMap<String, String>;

/// The recording layer: collects spans (with their fields) and events
/// observed under the thread-local default subscriber (the
/// current-thread test runtime runs the engine task on this thread).
#[derive(Default, Clone)]
struct Recorder {
    spans: Arc<Mutex<Vec<SpanRecord>>>,
    events: Arc<Mutex<Vec<EventRecord>>>,
}

/// A `Visit` that renders every field kind into its string form.
struct FieldCollector(BTreeMap<String, String>);

impl Visit for FieldCollector {
    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        self.0.insert(field.name().to_owned(), format!("{value:?}"));
    }
    fn record_i64(&mut self, field: &Field, value: i64) {
        self.0.insert(field.name().to_owned(), value.to_string());
    }
    fn record_u64(&mut self, field: &Field, value: u64) {
        self.0.insert(field.name().to_owned(), value.to_string());
    }
    fn record_str(&mut self, field: &Field, value: &str) {
        self.0.insert(field.name().to_owned(), value.to_owned());
    }
}

impl<S: Subscriber> Layer<S> for Recorder {
    fn on_new_span(&self, attrs: &Attributes<'_>, _id: &tracing::Id, _ctx: Context<'_, S>) {
        let mut collector = FieldCollector(BTreeMap::new());
        attrs.record(&mut collector);
        self.spans.lock().expect("recorder lock").push(SpanRecord {
            name: attrs.metadata().name().to_owned(),
            fields: collector.0,
        });
    }

    fn on_record(&self, _id: &tracing::Id, values: &Record<'_>, _ctx: Context<'_, S>) {
        let mut collector = FieldCollector(BTreeMap::new());
        values.record(&mut collector);
        let mut spans = self.spans.lock().expect("recorder lock");
        if let Some(span) = spans.last_mut() {
            span.fields.extend(collector.0);
        }
    }

    fn on_event(&self, event: &Event<'_>, _ctx: Context<'_, S>) {
        let mut collector = FieldCollector(BTreeMap::new());
        event.record(&mut collector);
        self.events.lock().expect("recorder lock").push(collector.0);
    }
}

/// The one behaviour (#1533): one mutating command's persist batch is
/// timed — the `engine_persist` span names the action count and the
/// settle event carries `duration_ms`.
#[tokio::test]
async fn the_persist_leg_spans_the_batch_and_times_it() {
    let repo = Arc::new(InMemoryRepository::with_state(seed_board_state("span")));
    let (sync_out, _sync_in) = tokio::sync::mpsc::channel::<taskboard_domain::SyncCommand>(8);
    let (_report_tx, report_rx) = tokio::sync::mpsc::channel::<taskboard_domain::SyncReport>(8);
    let (system_tx, system_rx) = tokio::sync::broadcast::channel(8);
    let (notifier, _notifications) = tokio::sync::mpsc::channel(64);
    let (handle, _join) = spawn_state_engine(
        repo,
        Arc::new(CountingIds::new()),
        Arc::new(FixedClock::from_secs(T0)),
        sync_out,
        report_rx,
        system_tx,
        system_rx,
        notifier,
        taskboard_domain::SettingsSnapshot::default(),
        taskboard_state::DayRollConfig::disabled(),
        None,
    )
    .await
    .expect("engine boots");

    let board = *handle
        .shared_state()
        .load()
        .boards
        .keys()
        .next()
        .expect("the fixture has one board");

    let recorder = Recorder::default();
    let _guard = tracing::subscriber::set_default(Registry::default().with(recorder.clone()));

    handle
        .execute(StateCommand::CreateStack {
            board,
            title: "backlog".into(),
            order: 1,
        })
        .await
        .expect("accepted");

    let spans = recorder.spans.lock().expect("recorder lock").clone();
    let persist = spans
        .iter()
        .find(|span| span.name == "engine_persist")
        .expect("the persist span exists");
    let actions = persist
        .fields
        .get("actions")
        .expect("the persist span names the action count")
        .parse::<u64>()
        .expect("the action count is a number");
    assert!(actions >= 1, "the persist span names the batch's actions");
    let events = recorder.events.lock().expect("recorder lock").clone();
    let settle = events
        .iter()
        .find(|event| event.contains_key("duration_ms"))
        .expect("the settle event carries a duration_ms field");
    let settle_actions = settle
        .get("actions")
        .expect("the settle event carries the action count")
        .parse::<u64>()
        .expect("the action count is a number");
    assert_eq!(
        settle_actions, actions,
        "the settle event counts the same batch"
    );
}
