// SPDX-License-Identifier: MIT OR Apache-2.0
//! The #1533 request-path duration instrumentation pins: the spans and
//! timing fields asserted *structurally* through a recording
//! `tracing` layer — span names, span fields, and the settle event's
//! `duration_ms`/`attempts` fields. No log text is ever matched.

use taskboard_domain::test_support::tracing_recorder::TracingRecorder;
use taskboard_sync_files_nextcloud::client::WebDavFilesTransport;
use taskboard_sync_files_nextcloud::transport::FilesTransport as _;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use tracing_subscriber::layer::SubscriberExt as _;

/// The one behaviour (#1533): one PROPFIND round trip carries the
/// `files_sync_request` span (method + path fields) containing the
/// `files_sync_attempt` span, and the settle event carries the timing
/// fields (`duration_ms`, `attempts = 1`).
#[tokio::test]
async fn the_request_path_spans_name_the_verb_and_time_the_round_trip() {
    let server = MockServer::start().await;
    Mock::given(method("PROPFIND"))
        .and(path("/remote.php/dav/files/alice/taskboard/devices/"))
        .respond_with(ResponseTemplate::new(207).set_body_string(
            r#"<?xml version="1.0"?><d:multistatus xmlns:d="DAV:"></d:multistatus>"#,
        ))
        .mount(&server)
        .await;
    let transport = WebDavFilesTransport::new(&server.uri(), "alice", "t").expect("valid");

    let recorder = TracingRecorder::default();
    // The thread-local default: the current-thread test runtime runs
    // the awaited transport on this thread, under this subscriber.
    let _guard = tracing::subscriber::set_default(
        tracing_subscriber::Registry::default().with(recorder.clone()),
    );

    transport
        .propfind_devices()
        .await
        .expect("the listing succeeds");

    let spans = recorder.spans();
    let request = spans
        .iter()
        .find(|span| span.name == "files_sync_request")
        .expect("the request span exists");
    assert_eq!(
        request.fields.get("method").map(String::as_str),
        Some("PROPFIND"),
        "the request span names the verb"
    );
    assert!(
        request.fields.contains_key("path"),
        "the request span carries the path field"
    );
    let attempt = spans
        .iter()
        .find(|span| span.name == "files_sync_attempt")
        .expect("the attempt span exists");
    assert_eq!(
        attempt.fields.get("method").map(String::as_str),
        Some("PROPFIND"),
        "the attempt span names the verb"
    );
    let events = recorder.events();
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
