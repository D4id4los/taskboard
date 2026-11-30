// SPDX-License-Identifier: MIT OR Apache-2.0
//! The #1533 Deck request-path duration instrumentation pins: the
//! spans and timing fields asserted *structurally* through a
//! recording `tracing` layer — span names, span fields, and the
//! settle event's `duration_ms`/`attempts` fields. No log text is
//! ever matched.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use taskboard_sync_nextcloud::DeckClient;
use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Record};
use tracing::{Event, Subscriber};
use tracing_subscriber::Registry;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::layer::{Context, Layer};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

/// One observed span: name + the string rendering of every field.
#[derive(Debug, Clone)]
struct SpanRecord {
    name: String,
    fields: BTreeMap<String, String>,
}

/// One observed event's fields (keyed; values rendered via `Debug`).
type EventRecord = BTreeMap<String, String>;

/// The recording layer: collects spans (with their fields) and events
/// observed under the thread-local default subscriber.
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

/// The one behaviour (#1533): one capabilities GET carries the
/// `deck_request` span (method + resource fields) containing the
/// `deck_attempt` span, and the settle event carries the timing
/// fields (`duration_ms`, `attempts = 1`).
#[tokio::test]
async fn the_request_path_spans_name_the_verb_and_time_the_round_trip() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/ocs/v2.php/cloud/capabilities"))
        .respond_with(ResponseTemplate::new(200).set_body_string(
            serde_json::json!({
                "ocs": {
                    "meta": { "statuscode": 200 },
                    "data": { "version": { "major": 35, "minor": 0, "subminor": 1 },
                              "capabilities": { "deck": { "version": "1.19.0", "apiVersion": "1.19.0" } } },
                }
            })
            .to_string(),
        ))
        .mount(&server)
        .await;
    let client = DeckClient::new(&server.uri(), "it-user", "it-token").expect("valid");

    let recorder = Recorder::default();
    // The thread-local default: the current-thread test runtime runs
    // the awaited client on this thread, under this subscriber.
    let _guard = tracing::subscriber::set_default(Registry::default().with(recorder.clone()));

    client.capabilities().await.expect("the probe succeeds");

    let spans = recorder.spans.lock().expect("recorder lock").clone();
    let request = spans
        .iter()
        .find(|span| span.name == "deck_request")
        .expect("the request span exists");
    assert_eq!(
        request.fields.get("method").map(String::as_str),
        Some("GET"),
        "the request span names the verb"
    );
    assert_eq!(
        request.fields.get("resource").map(String::as_str),
        Some("cloud/capabilities"),
        "the request span names the resource"
    );
    let attempt = spans
        .iter()
        .find(|span| span.name == "deck_attempt")
        .expect("the attempt span exists");
    assert_eq!(
        attempt.fields.get("resource").map(String::as_str),
        Some("cloud/capabilities"),
        "the attempt span names the resource"
    );
    let events = recorder.events.lock().expect("recorder lock").clone();
    let settle = events
        .iter()
        .find(|event| event.contains_key("duration_ms"))
        .expect("the settle event carries a duration_ms field");
    assert_eq!(
        settle.get("attempts").map(String::as_str),
        Some("1"),
        "the settle event counts the attempts"
    );
}
