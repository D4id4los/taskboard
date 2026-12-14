// SPDX-License-Identifier: MIT OR Apache-2.0
//! The shared recording [`tracing`] layer (the #1533 span-test
//! convention): collects observed spans (name + every field, string
//! rendered) and events (field map) under a thread-local default
//! subscriber, so span/field assertions stay structural — span names,
//! span fields, event fields — and no test ever matches log text.
//!
//! Shared by the sync-path instrumentation pins (#1533): one
//! implementation instead of per-crate copies (the Sonar new-code
//! duplication gate), distributed through this crate's `test-support`
//! feature — the same dev-facing channel as the in-memory repository.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Record};
use tracing::{Event, Subscriber};
use tracing_subscriber::layer::{Context, Layer};

/// One observed span: name + the string rendering of every field.
#[derive(Debug, Clone)]
pub struct SpanRecord {
    pub name: String,
    pub fields: BTreeMap<String, String>,
}

/// One observed event's fields (keyed; values rendered via `Debug`).
pub type EventRecord = BTreeMap<String, String>;

/// One observed event: its level plus the field map. The level-aware
/// view the watch-metric tests assert on (`tracing::Level`, never log
/// text).
#[derive(Debug, Clone)]
pub struct RecordedEvent {
    /// The event's level (`DEBUG`/`INFO`/`WARN`/...).
    pub level: tracing::Level,
    /// The event's fields, keyed; values rendered as strings.
    pub fields: EventRecord,
}

/// A `Visit` that renders every field kind into its string form.
struct FieldCollector(BTreeMap<String, String>);

impl Visit for FieldCollector {
    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        self.0.insert(field.name().to_owned(), format!("{value:?}"));
    }
    fn record_bool(&mut self, field: &Field, value: bool) {
        self.0.insert(field.name().to_owned(), value.to_string());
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

/// The recording layer: clone it, mount one clone under
/// `tracing::subscriber::set_default` (the current-thread test runtime
/// runs awaited futures on that thread), and read the other after the
/// awaits.
#[derive(Default, Clone)]
pub struct TracingRecorder {
    pub spans: Arc<Mutex<Vec<SpanRecord>>>,
    pub events: Arc<Mutex<Vec<EventRecord>>>,
    /// The level-aware view, recorded alongside [`Self::events`].
    pub recorded_events: Arc<Mutex<Vec<RecordedEvent>>>,
}

impl TracingRecorder {
    /// Every observed span (with its fields), oldest first.
    ///
    /// # Panics
    ///
    /// Only if the recorder's mutex is poisoned by a panicking test.
    #[must_use]
    pub fn spans(&self) -> Vec<SpanRecord> {
        self.spans.lock().expect("recorder lock").clone()
    }

    /// Every observed event's field map, oldest first.
    ///
    /// # Panics
    ///
    /// Only if the recorder's mutex is poisoned by a panicking test.
    #[must_use]
    pub fn events(&self) -> Vec<EventRecord> {
        self.events.lock().expect("recorder lock").clone()
    }

    /// Every observed event with its `tracing::Level`, oldest first.
    ///
    /// # Panics
    ///
    /// Only if the recorder's mutex is poisoned by a panicking test.
    #[must_use]
    pub fn recorded_events(&self) -> Vec<RecordedEvent> {
        self.recorded_events.lock().expect("recorder lock").clone()
    }
}

impl<S: Subscriber> Layer<S> for TracingRecorder {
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
        let fields = collector.0;
        self.events
            .lock()
            .expect("recorder lock")
            .push(fields.clone());
        self.recorded_events
            .lock()
            .expect("recorder lock")
            .push(RecordedEvent {
                level: *event.metadata().level(),
                fields,
            });
    }
}
