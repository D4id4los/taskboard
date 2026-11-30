// SPDX-License-Identifier: MIT OR Apache-2.0
//! Typed Deck OCS REST client.
//!
//! Read surface for every Deck resource (`docs/testing_strategy.org` §8),
//! plus the boards write slice: envelope decoding, typed errors, and bounded
//! retries. The write surface for stacks/cards/labels grows here next.

use std::future::Future;
use std::time::Duration;

use chrono::{DateTime, Utc};
use reqwest::{
    Client, Method, StatusCode, Url,
    header::{self, ACCEPT},
    multipart,
};
use serde::{Deserialize, Serialize};

use crate::backoff::BackoffPolicy;
use crate::color::DeckColor;
use crate::error::DeckError;
use crate::model::{Attachment, Board, Card, Label, Stack, StackFilter};
use crate::ocs::OcsEnvelope;

/// The typed outcome a request method's logging closure inspects.
type CallResult<T> = Result<T, DeckError>;

const DECK_API_PATH: &str = "index.php/apps/deck/api/v1.0";

/// Multipart attachment-kind value; the only evidenced kind is `deck_file`
/// (D1 spike §3.2).
const ATTACHMENT_KIND: &str = "deck_file";

/// Seam for retry backoff waiting.
///
/// Production uses tokio timers ([`TokioSleep`]); tests inject a recording
/// or instant sleeper so retry-timing assertions are exact regardless of
/// real socket behavior.
pub trait RetrySleep: Send + Sync + std::fmt::Debug {
    fn sleep(&self, delay: Duration) -> std::pin::Pin<Box<dyn Future<Output = ()> + Send>>;
}

/// The production sleeper: `tokio::time::sleep`.
#[derive(Debug, Clone, Copy)]
pub struct TokioSleep;

impl RetrySleep for TokioSleep {
    fn sleep(&self, delay: Duration) -> std::pin::Pin<Box<dyn Future<Output = ()> + Send>> {
        Box::pin(tokio::time::sleep(delay))
    }
}

/// Minimal REST client for the Nextcloud Deck OCS API.
///
/// Requests carry Basic auth (`user:app_password`), the `OCS-APIRequest`
/// header Nextcloud requires, and `Accept: application/json`. Retries on
/// `429`, `503`, and transport errors using [`BackoffPolicy`].
#[derive(Clone)]
pub struct DeckClient {
    http: Client,
    base_url: Url,
    credentials: String,
    backoff: BackoffPolicy,
    sleeper: std::sync::Arc<dyn RetrySleep>,
}

impl std::fmt::Debug for DeckClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // The credentials field *is* the secret (`user:app-password`);
        // a `tracing::debug!(?client)` must never leak it (ADR 0008).
        f.debug_struct("DeckClient")
            .field("http", &self.http)
            .field("base_url", &self.base_url)
            .field("credentials", &"[redacted]")
            .field("backoff", &self.backoff)
            .field("sleeper", &self.sleeper)
            .finish()
    }
}

#[derive(Serialize)]
struct CreateBoardBody<'a> {
    title: &'a str,
    color: &'a DeckColor,
}

/// Sparse changeset for a board PUT.
///
/// Every field is required in the changeset (and always sent): Deck fills
/// server-side defaults for omitted PUT fields, so a "partial" update would
/// silently reset values. Mutate the struct and send it whole.
#[derive(Debug, Clone, Serialize)]
pub struct BoardChanges {
    pub title: String,
    pub color: DeckColor,
    pub archived: bool,
}

/// Options for a board clone; `Default` copies nothing but the structure.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CloneOptions {
    /// Title of the new board; `None` lets Deck derive one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default)]
    pub copy_description: bool,
    #[serde(default)]
    pub copy_labels: bool,
    #[serde(default)]
    pub copy_assigned_users: bool,
}

/// Sparse changeset for a stack PUT (same full-send rule as
/// [`BoardChanges`]).
#[derive(Debug, Clone, Serialize)]
pub struct StackChanges {
    pub title: String,
    pub order: i64,
}

/// Payload for creating a card; every field except the title is optional
/// and omitted from the body when `None`.
#[derive(Debug, Clone, Serialize)]
pub struct NewCard {
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// ISO-8601 deadline, serialized `+00:00`-style like the Deck API.
    #[serde(
        rename = "duedate",
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::model::ser_opt_datetime"
    )]
    pub duedate: Option<DateTime<Utc>>,
    /// ISO-8601 scheduled start; omitted lets the server default apply.
    #[serde(
        rename = "startdate",
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::model::ser_opt_datetime"
    )]
    pub startdate: Option<DateTime<Utc>>,
    /// `plain` or `rich`; omitted lets Deck default to `plain`.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
}

/// Sparse changeset for a label PUT (same full-send rule as
/// [`BoardChanges`]).
#[derive(Debug, Clone, Serialize)]
pub struct LabelChanges {
    pub title: String,
    pub color: DeckColor,
}

/// Body of the card reorder/move sub-endpoint.
#[derive(Serialize)]
struct ReorderBody {
    order: i64,
    #[serde(rename = "stackId")]
    stack_id: u64,
}

/// Body of the label assign/remove sub-endpoints.
#[derive(Serialize)]
struct LabelIdBody {
    #[serde(rename = "labelId")]
    label_id: u64,
}

/// One outgoing request as [`DeckClient::attempt`] consumes it.
struct Call {
    method: Method,
    resource: String,
    scope: Scope,
    body: Option<CallBody>,
    validators: Option<Validators>,
}

/// Route scope of a [`Call`]: under the versioned Deck API prefix, under
/// the app's own route namespace, or under the server-wide OCS wrapper.
#[derive(Debug, Clone, Copy)]
enum Scope {
    /// `index.php/apps/deck/api/v1.0` — the documented OCS API.
    OcsApi,
    /// `index.php/apps/deck` — app-level routes. The attachment content
    /// update lives here: the API-level multipart PUT returns `400` (PHP
    /// does not parse multipart PUT bodies), while the frontend's own
    /// app-level route works (D1 spike §3.2).
    App,
    /// `ocs/v2.php` — the server-wide OCS wrapper. The capabilities
    /// probe is the one consumer: it lives outside both Deck scopes but
    /// joins against the same base URL with the same auth headers.
    Ocs,
}

impl Scope {
    fn path_prefix(self) -> &'static str {
        match self {
            Scope::OcsApi => DECK_API_PATH,
            Scope::App => "index.php/apps/deck",
            Scope::Ocs => "ocs/v2.php",
        }
    }
}

/// Decoded result of the capabilities probe (D-V1): the Deck section's
/// version when the server advertises one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeckCapabilities {
    /// `capabilities.deck.version` (e.g. `"1.19.0"`); `None` when the
    /// `deck` key is absent — Deck not installed or an ancient build.
    /// Transport/HTTP failure is a typed [`DeckError`], not a `None`.
    pub deck_version: Option<String>,
}

/// The capabilities payload's consumed subset; unknown fields are
/// ignored (the `ocs.rs` rule).
#[derive(Debug, Deserialize)]
struct CapabilitiesPayload {
    capabilities: CapabilitiesSection,
}

#[derive(Debug, Deserialize)]
struct CapabilitiesSection {
    #[serde(default)]
    deck: Option<DeckSection>,
}

#[derive(Debug, Deserialize)]
struct DeckSection {
    version: String,
}

/// Request body of a [`Call`]: the JSON payloads every OCS endpoint takes,
/// or an attachment multipart upload. The multipart payload is stored as
/// the cloneable [`AttachmentUpload`] and rebuilt per attempt —
/// `reqwest::multipart::Form` is not `Clone`, and retries must re-send it.
#[derive(Clone)]
enum CallBody {
    Json(serde_json::Value),
    Multipart(AttachmentUpload),
}

/// Payload for uploading a card attachment, or for replacing an existing
/// attachment's content in place.
///
/// `file_name` is the *client filename* of the multipart `file` part — and
/// thereby the server-stored filename (the server's lookup uses it, D1
/// spike §3.2). Deck refuses a second attachment with the same
/// (card, filename) pair on create (`Conflict`), and an in-place update
/// must keep the name identical: there is no rename.
#[derive(Debug, Clone)]
pub struct AttachmentUpload {
    pub file_name: String,
    pub mime_type: String,
    pub content: Vec<u8>,
}

/// Builds the Deck attachment multipart form from an [`AttachmentUpload`].
///
/// Field names are fixed by the D1 spike §3.2 wire evidence: `type`
/// (hardcoded `deck_file`) and `file` (the content, with `file_name` as the
/// part's client filename and `mime_type` as the part's content type). The
/// form **unconditionally** carries `data` (D-V3.1, value = the client
/// filename): required by Deck 1.17.5, tolerated by 1.19.0 — one request
/// form for every measured version; the *stored* filename stays the file
/// part's client filename either way. Local input validation happens here,
/// before any HTTP: an empty `file_name` or unparseable `mime_type` yields
/// [`DeckError::InvalidUpload`].
fn multipart_form(upload: &AttachmentUpload) -> Result<multipart::Form, DeckError> {
    if upload.file_name.is_empty() {
        return Err(DeckError::InvalidUpload);
    }
    let file = multipart::Part::bytes(upload.content.clone())
        .file_name(upload.file_name.clone())
        .mime_str(&upload.mime_type)
        .map_err(|_| DeckError::InvalidUpload)?;
    Ok(multipart::Form::new()
        .text("type", ATTACHMENT_KIND)
        .text("data", upload.file_name.clone())
        .part("file", file))
}

/// One raw successful response: status, validators from the headers, and
/// the (still encoded) body.
struct Raw {
    status: StatusCode,
    validators: Validators,
    /// `Retry-After` response header, parsed in the delay-seconds and
    /// HTTP-date forms (the HTTP-date resolved against *now* at attempt
    /// time); status-agnostic extraction (only the 429/503 arms consume
    /// it).
    retry_after: Option<Duration>,
    body: Vec<u8>,
}

/// Opaque conditional-read validators carried between polls.
///
/// Both fields are header strings and are treated as opaque: the `ETag` must
/// not be interpreted (RFC 9110), and the `Last-Modified` HTTP-date is only
/// ever re-emitted, never parsed. `Default` means "first poll, no
/// validators".
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Validators {
    /// `ETag` response header (`If-None-Match` on the next poll).
    pub etag: Option<String>,
    /// `Last-Modified` response header (`If-Modified-Since` on the next
    /// poll).
    pub last_modified: Option<String>,
}

/// Result of a conditional read. `data: None` means the server answered
/// `304 Not Modified` — the caller keeps its cached copy. `validators` are
/// the ones to present on the *next* poll.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fetch<T> {
    /// `None` on `304 Not Modified`.
    pub data: Option<T>,
    pub validators: Validators,
}

/// Parses a `Retry-After` header in either RFC 9110 form:
///
/// - *delay-seconds*: strict ASCII digits only; a digit string that
///   overflows `u64` reads as absent. Huge in-range values stay
///   representable; consumption clamps them.
/// - *HTTP-date* (IMF-fixdate, RFC 2822-compatible): resolved against
///   `now`. A date at/below `now` means "retry now" — `Some(ZERO)`,
///   present, not absent; a future date yields the saturated delta.
///
/// Anything else (empty, signed, decimal, garbage, a malformed date)
/// is `None` — *absent, never an error*; the caller falls back to the
/// policy backoff. The only impure call site is [`DeckClient::attempt`],
/// which supplies `chrono::Utc::now()`, keeping this parser pure.
fn parse_retry_after(header: &str, now: taskboard_domain::time::Timestamp) -> Option<Duration> {
    if !header.is_empty() && header.bytes().all(|b| b.is_ascii_digit()) {
        return header.parse::<u64>().ok().map(Duration::from_secs);
    }
    // IMF-fixdate parses as RFC 2822 (the `GMT` zone name is
    // RFC 2822-compatible with chrono); the seam wrapper is the
    // migration-facing spelling (#987).
    let date = taskboard_domain::time::parse_http_date(header)?;
    let delta = date - now;
    if delta <= taskboard_domain::time::Delta::zero() {
        return Some(Duration::ZERO);
    }
    delta.to_std().ok().or(Some(Duration::MAX))
}

/// Maps an HTTP status to a typed [`DeckError`]; `Ok(())` means "not an
/// error case here" (including `304`, which conditional callers interpret).
fn map_status(raw: &Raw) -> Result<(), DeckError> {
    match raw.status {
        StatusCode::UNAUTHORIZED => Err(DeckError::Unauthorized),
        StatusCode::FORBIDDEN => Err(DeckError::Forbidden),
        StatusCode::NOT_FOUND => Err(DeckError::NotFound),
        StatusCode::BAD_REQUEST => Err(DeckError::BadRequest),
        StatusCode::CONFLICT => Err(DeckError::Conflict),
        StatusCode::PRECONDITION_FAILED => Err(DeckError::PreconditionFailed),
        StatusCode::TOO_MANY_REQUESTS => Err(DeckError::RateLimited {
            retry_after: raw.retry_after,
        }),
        StatusCode::SERVICE_UNAVAILABLE => Err(DeckError::Unavailable {
            retry_after: raw.retry_after,
        }),
        s if s.is_server_error() => Err(DeckError::Server(s.as_u16())),
        _ => Ok(()),
    }
}

/// The `(scheme, authority)` of a URL-ish string: the lenient,
/// structural split both the sync crate and the app's config/key
/// layers share. The scheme is `None` when the input has no `://`
/// (garbage-tolerant, never panics); the authority is everything after
/// the scheme up to the first `/`, `?`, or `#`. Policy decisions —
/// userinfo rejection, port stripping, scheme allow-lists — live with
/// the consumers, not here (the helper is grammar, not policy).
#[must_use]
pub fn authority_of(raw: &str) -> (Option<&str>, &str) {
    let (scheme, rest) = raw
        .split_once("://")
        .map_or((None, raw), |(s, r)| (Some(s), r));
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    (scheme, &rest[..end])
}

/// Bounds the dial of every Deck request: an unreachable/dead peer
/// fails the connect phase after 10 s instead of hanging on the OS TCP
/// stack's minute-scale retransmission ladder (#1485).
///
/// Public as the config default's single definition: `taskboard-app`'s
/// `DEFAULT_HTTP_CONNECT_TIMEOUT_SECS` is derived from this const (plan
/// D-1 of the configurable-timeouts chunk), so the two can never drift.
pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

/// Bounds the *idle-read* gap of every Deck request: 30 s without any
/// bytes from the peer aborts the attempt (#1485). This is reqwest's
/// `read_timeout`, deliberately chosen over a total `.timeout()` —
/// the attachment verbs upload/download arbitrary-size bodies, and a
/// global total timeout would be a correctness bug on large (but
/// legitimately flowing) transfers. A stalled or black-holed
/// established connection has no other bound: without this the retry
/// wrapper only bounds failures, never hangs.
///
/// Public as the config default's single definition, like
/// [`CONNECT_TIMEOUT`] (plan D-1 of the configurable-timeouts chunk).
pub const READ_TIMEOUT: Duration = Duration::from_secs(30);

impl DeckClient {
    /// Builds a client for `{base_url}/index.php/apps/deck/api/v1.0`.
    ///
    /// `base_url` must be an absolute http(s) URL pointing at the Nextcloud
    /// root (a trailing slash is tolerated). Authentication is Nextcloud
    /// Basic auth: the login user plus an *app password*.
    ///
    /// # Errors
    ///
    /// Returns [`DeckError::InvalidBaseUrl`] when `base_url` is not a usable
    /// http(s) URL; [`DeckError::Transport`] when the HTTP client itself
    /// cannot be built.
    pub fn new(base_url: &str, user: &str, token: &str) -> Result<Self, DeckError> {
        Self::with_timeouts(base_url, user, token, CONNECT_TIMEOUT, READ_TIMEOUT)
    }

    /// [`DeckClient::new`] with explicit transport timeouts — the
    /// production constructor the config threading uses (plan D-4/D-6
    /// of the configurable-timeouts chunk). Plain `Duration`s: the type
    /// system makes "arm no timer" unrepresentable on the production
    /// path; `new` delegates with [`CONNECT_TIMEOUT`] and
    /// [`READ_TIMEOUT`].
    ///
    /// # Errors
    ///
    /// See [`DeckClient::new`].
    pub fn with_timeouts(
        base_url: &str,
        user: &str,
        token: &str,
        connect_timeout: Duration,
        read_timeout: Duration,
    ) -> Result<Self, DeckError> {
        let url = Self::validated_base_url(base_url)?;
        let http = Client::builder()
            .connect_timeout(connect_timeout)
            .read_timeout(read_timeout)
            .build()?;
        Ok(Self {
            http,
            base_url: url,
            credentials: format!("{user}:{token}"),
            backoff: BackoffPolicy::new(),
            sleeper: std::sync::Arc::new(TokioSleep),
        })
    }

    /// [`DeckClient::new`] with explicit transport timeouts.
    ///
    /// Test seam (#1485): the production path is `new`, whose only
    /// sources of values are [`CONNECT_TIMEOUT`] and [`READ_TIMEOUT`];
    /// the timeout experiments inject sub-second bounds so the
    /// typed-timeout oracle runs in wall-clock-fraction time instead of
    /// waiting out the production 10 s / 30 s budget. `None` arms no
    /// timer: a paused-clock harness must, because under
    /// `tokio::time::start_paused` auto-advance jumps the virtual clock
    /// to the nearest armed deadline while the runtime waits on real
    /// wiremock I/O — any armed bound fires spuriously regardless of
    /// its value (a 1 h bound was observed firing within ~10 ms).
    ///
    /// Constraint: `None` is for paused-clock test harnesses only —
    /// never a production call site. `with_timeouts` is the only
    /// sanctioned production constructor.
    ///
    /// # Errors
    ///
    /// See [`DeckClient::new`].
    #[doc(hidden)]
    pub fn with_test_timeouts(
        base_url: &str,
        user: &str,
        token: &str,
        connect_timeout: Option<Duration>,
        read_timeout: Option<Duration>,
    ) -> Result<Self, DeckError> {
        let url = Self::validated_base_url(base_url)?;
        let mut builder = Client::builder();
        if let Some(bound) = connect_timeout {
            builder = builder.connect_timeout(bound);
        }
        if let Some(bound) = read_timeout {
            builder = builder.read_timeout(bound);
        }
        Ok(Self {
            http: builder.build()?,
            base_url: url,
            credentials: format!("{user}:{token}"),
            backoff: BackoffPolicy::new(),
            sleeper: std::sync::Arc::new(TokioSleep),
        })
    }

    /// The constructors' shared prologue: base-URL validation and
    /// normalization (scheme/host/userinfo rejection, query/fragment
    /// stripping, the trailing-slash-trimmed Deck root) — the two
    /// constructors differ only in how they arm the timers.
    fn validated_base_url(base_url: &str) -> Result<Url, DeckError> {
        let mut url = Url::parse(base_url).map_err(|_| DeckError::InvalidBaseUrl)?;
        if !matches!(url.scheme(), "http" | "https") {
            return Err(DeckError::InvalidBaseUrl);
        }
        if url.host_str().is_none_or(str::is_empty) {
            return Err(DeckError::InvalidBaseUrl);
        }
        // Reject userinfo-bearing URLs (F12-02 #260): reqwest never
        // applies URL userinfo as auth, so a pasted WebDAV-style
        // credential could only ever leak (into logs, config, client
        // Debug) — never authenticate. Rejection names the mistake at
        // the earliest typed surface.
        if !url.username().is_empty() || url.password().is_some() {
            return Err(DeckError::InvalidBaseUrl);
        }
        url.set_query(None);
        url.set_fragment(None);
        let path = url.path().trim_end_matches('/').to_owned();
        if path.is_empty() {
            url.set_path("/");
        } else {
            url.set_path(&path);
        }
        Ok(url)
    }

    /// Overrides the retry-backoff sleeper (test seam).
    #[must_use]
    pub fn with_sleeper(mut self, sleeper: std::sync::Arc<dyn RetrySleep>) -> Self {
        self.sleeper = sleeper;
        self
    }

    /// Lists all boards visible to the account.
    ///
    /// # Errors
    ///
    /// See [`DeckError`]: typed outcomes for auth, HTTP, envelope, and
    /// (after retries) transport/rate-limit failures.
    pub async fn boards(&self) -> Result<Vec<Board>, DeckError> {
        tracing::debug!("listing deck boards");
        self.call(
            Method::GET,
            "boards",
            None::<serde_json::Value>,
            |result: &CallResult<Vec<Board>>| match result {
                Ok(boards) => tracing::info!(count = boards.len(), "deck boards listed"),
                Err(err) => tracing::warn!(error = %err, "listing deck boards failed"),
            },
        )
        .await
    }

    /// Conditional variant of [`DeckClient::boards`].
    ///
    /// `If-None-Match`/`If-Modified-Since` are sent from the given
    /// [`Validators`] (pass [`Validators::default()`] for the first poll);
    /// a `304` surfaces as `data: None`, never as an error.
    ///
    /// # Errors
    ///
    /// See [`DeckError`].
    pub async fn fetch_boards(
        &self,
        validators: &Validators,
    ) -> Result<Fetch<Vec<Board>>, DeckError> {
        tracing::debug!("conditionally listing deck boards");
        self.fetch_conditional("boards", validators).await
    }

    /// Conditional variant of [`DeckClient::stacks`].
    ///
    /// # Errors
    ///
    /// See [`DeckError`].
    pub async fn fetch_stacks(
        &self,
        board_id: u64,
        filter: StackFilter,
        validators: &Validators,
    ) -> Result<Fetch<Vec<Stack>>, DeckError> {
        tracing::debug!(board_id, ?filter, "conditionally listing deck stacks");
        let resource = format!("boards/{board_id}/{}", filter.path_segment());
        self.fetch_conditional(&resource, validators).await
    }

    /// Conditional variant of [`DeckClient::card`].
    ///
    /// # Errors
    ///
    /// See [`DeckError`].
    pub async fn fetch_card(
        &self,
        board_id: u64,
        stack_id: u64,
        card_id: u64,
        validators: &Validators,
    ) -> Result<Fetch<Card>, DeckError> {
        tracing::debug!(
            board_id,
            stack_id,
            card_id,
            "conditionally fetching deck card"
        );
        let resource = format!("boards/{board_id}/stacks/{stack_id}/cards/{card_id}");
        self.fetch_conditional(&resource, validators).await
    }

    /// Fetches a single board by id.
    ///
    /// # Errors
    ///
    /// See [`DeckError`].
    pub async fn board(&self, id: u64) -> Result<Board, DeckError> {
        tracing::debug!(board_id = id, "fetching deck board");
        self.call(
            Method::GET,
            &format!("boards/{id}"),
            None::<serde_json::Value>,
            |result: &CallResult<Board>| match result {
                Ok(_) => tracing::info!(board_id = id, "deck board fetched"),
                Err(err) => {
                    tracing::warn!(board_id = id, error = %err, "fetching deck board failed");
                }
            },
        )
        .await
    }

    /// Creates a board with a six-digit hex [`DeckColor`].
    ///
    /// # Errors
    ///
    /// See [`DeckError`].
    pub async fn create_board(&self, title: &str, color: &DeckColor) -> Result<Board, DeckError> {
        tracing::debug!(title, color = %color, "creating deck board");
        self.call(
            Method::POST,
            "boards",
            Some(CreateBoardBody { title, color }),
            |result: &CallResult<Board>| match result {
                Ok(board) => tracing::info!(board_id = board.id, "deck board created"),
                Err(err) => tracing::warn!(error = %err, "creating deck board failed"),
            },
        )
        .await
    }

    /// Deletes a board by id.
    ///
    /// Returns the deleted board as the server reports it. Deck's DELETE is
    /// a *soft* delete: the response (authoritative, unlike the listing,
    /// which can lag behind Deck's board cache) carries a non-zero
    /// `Board::deleted_at`.
    ///
    /// # Errors
    ///
    /// See [`DeckError`].
    pub async fn delete_board(&self, id: u64) -> Result<Board, DeckError> {
        tracing::debug!(board_id = id, "deleting deck board");
        self.call(
            Method::DELETE,
            &format!("boards/{id}"),
            None::<serde_json::Value>,
            |result: &CallResult<Board>| match result {
                Ok(board) => tracing::info!(
                    board_id = id,
                    deleted_at = board.deleted_at,
                    "deck board deleted"
                ),
                Err(err) => {
                    tracing::warn!(board_id = id, error = %err, "deleting deck board failed");
                }
            },
        )
        .await
    }

    /// Lists a board's stacks with their nested cards.
    ///
    /// # Errors
    ///
    /// See [`DeckError`].
    pub async fn stacks(
        &self,
        board_id: u64,
        filter: StackFilter,
    ) -> Result<Vec<Stack>, DeckError> {
        tracing::debug!(board_id, ?filter, "listing deck stacks");
        self.call(
            Method::GET,
            &format!("boards/{board_id}/{}", filter.path_segment()),
            None::<serde_json::Value>,
            |result: &CallResult<Vec<Stack>>| match result {
                Ok(stacks) => tracing::info!(count = stacks.len(), "deck stacks listed"),
                Err(err) => tracing::warn!(error = %err, "listing deck stacks failed"),
            },
        )
        .await
    }

    /// Fetches a single stack (with its cards).
    ///
    /// # Errors
    ///
    /// See [`DeckError`].
    pub async fn stack(&self, board_id: u64, stack_id: u64) -> Result<Stack, DeckError> {
        tracing::debug!(board_id, stack_id, "fetching deck stack");
        self.call(
            Method::GET,
            &format!("boards/{board_id}/stacks/{stack_id}"),
            None::<serde_json::Value>,
            |result: &CallResult<Stack>| match result {
                Ok(_) => tracing::info!(stack_id, "deck stack fetched"),
                Err(err) => tracing::warn!(error = %err, "fetching deck stack failed"),
            },
        )
        .await
    }

    /// Fetches a single card.
    ///
    /// # Errors
    ///
    /// See [`DeckError`].
    pub async fn card(
        &self,
        board_id: u64,
        stack_id: u64,
        card_id: u64,
    ) -> Result<Card, DeckError> {
        tracing::debug!(board_id, stack_id, card_id, "fetching deck card");
        self.call(
            Method::GET,
            &format!("boards/{board_id}/stacks/{stack_id}/cards/{card_id}"),
            None::<serde_json::Value>,
            |result: &CallResult<Card>| match result {
                Ok(_) => tracing::info!(card_id, "deck card fetched"),
                Err(err) => tracing::warn!(error = %err, "fetching deck card failed"),
            },
        )
        .await
    }

    /// Lists a board's labels.
    ///
    /// # Errors
    ///
    /// See [`DeckError`].
    pub async fn labels(&self, board_id: u64) -> Result<Vec<Label>, DeckError> {
        tracing::debug!(board_id, "listing deck labels");
        self.call(
            Method::GET,
            &format!("boards/{board_id}/labels"),
            None::<serde_json::Value>,
            |result: &CallResult<Vec<Label>>| match result {
                Ok(labels) => tracing::info!(count = labels.len(), "deck labels listed"),
                Err(err) => tracing::warn!(error = %err, "listing deck labels failed"),
            },
        )
        .await
    }

    /// Lists a card's attachment metadata.
    ///
    /// Content download is [`DeckClient::download_attachment`]; the write
    /// surface is [`DeckClient::upload_attachment`] and friends.
    ///
    /// # Errors
    ///
    /// See [`DeckError`].
    pub async fn attachments(
        &self,
        board_id: u64,
        stack_id: u64,
        card_id: u64,
    ) -> Result<Vec<Attachment>, DeckError> {
        tracing::debug!(board_id, stack_id, card_id, "listing deck attachments");
        self.call(
            Method::GET,
            &format!("boards/{board_id}/stacks/{stack_id}/cards/{card_id}/attachments"),
            None::<serde_json::Value>,
            |result: &CallResult<Vec<Attachment>>| match result {
                Ok(attachments) => {
                    tracing::info!(count = attachments.len(), "deck attachments listed");
                }
                Err(err) => tracing::warn!(error = %err, "listing deck attachments failed"),
            },
        )
        .await
    }

    /// Uploads a file attachment to a card via `multipart/form-data`.
    ///
    /// The stored filename comes from [`AttachmentUpload::file_name`] (the
    /// file part's client filename): Deck refuses a second attachment with
    /// the same (card, filename) pair with a typed [`DeckError::Conflict`].
    /// Every attachment write also advances the owning card's entity stamp
    /// (D1 spike §3.3) — conditional-read validators for the card
    /// invalidate.
    ///
    /// # Errors
    ///
    /// See [`DeckError`]; [`DeckError::InvalidUpload`] for local input
    /// validation (empty filename, unparseable MIME type) before any
    /// request is sent.
    pub async fn upload_attachment(
        &self,
        board_id: u64,
        stack_id: u64,
        card_id: u64,
        upload: &AttachmentUpload,
    ) -> Result<Attachment, DeckError> {
        tracing::debug!(
            board_id,
            stack_id,
            card_id,
            file_name = %upload.file_name,
            bytes = upload.content.len(),
            "uploading deck attachment"
        );
        self.call_multipart(
            Method::POST,
            &format!("boards/{board_id}/stacks/{stack_id}/cards/{card_id}/attachments"),
            Scope::OcsApi,
            upload,
            |result: &CallResult<Attachment>| match result {
                Ok(attachment) => {
                    tracing::info!(attachment_id = attachment.id, "deck attachment uploaded");
                }
                Err(err) => tracing::warn!(error = %err, "uploading deck attachment failed"),
            },
        )
        .await
    }

    /// Downloads an attachment's content as raw bytes.
    ///
    /// The route is the API-level `GET …/attachments/{id}`; the response is
    /// returned byte-for-byte (no JSON envelope, no String detour). The
    /// server serves no HTTP validators on this route, so there is no
    /// conditional variant — detect changes via [`DeckClient::attachments`]
    /// metadata (`last_modified`/`extended_data.size`) instead. GET is
    /// idempotent, so the full retry policy (including `Retry-After`
    /// handling) applies.
    ///
    /// # Errors
    ///
    /// See [`DeckError`].
    pub async fn download_attachment(
        &self,
        board_id: u64,
        stack_id: u64,
        card_id: u64,
        attachment_id: u64,
    ) -> Result<Vec<u8>, DeckError> {
        tracing::debug!(
            board_id,
            stack_id,
            card_id,
            attachment_id,
            "downloading deck attachment content"
        );
        let resource = format!(
            "boards/{board_id}/stacks/{stack_id}/cards/{card_id}/attachments/{attachment_id}"
        );
        let result = self.send_bytes(Method::GET, &resource).await;
        match &result {
            Ok(bytes) => tracing::info!(
                attachment_id,
                bytes = bytes.len(),
                "deck attachment content downloaded"
            ),
            Err(err) => tracing::warn!(error = %err, "downloading deck attachment content failed"),
        }
        result
    }

    /// Performs the attachment-content GET and reports only the HTTP
    /// validators the response carried (`ETag`/`Last-Modified`, typed).
    ///
    /// Fixture seam for the no-validators-on-content pin (D1 spike §3.2):
    /// change detection on attachment content rides the metadata endpoints
    /// precisely because this route serves no validators, and the tier-2
    /// fixtures assert that fact against the real servers. The actor does
    /// not use it.
    ///
    /// # Errors
    ///
    /// See [`DeckError`].
    pub async fn download_attachment_validators(
        &self,
        board_id: u64,
        stack_id: u64,
        card_id: u64,
        attachment_id: u64,
    ) -> Result<Validators, DeckError> {
        let call = Call {
            method: Method::GET,
            resource: format!(
                "boards/{board_id}/stacks/{stack_id}/cards/{card_id}/attachments/{attachment_id}"
            ),
            scope: Scope::OcsApi,
            body: None,
            validators: None,
        };
        self.send_with_retries(call, |raw| {
            map_status(&raw)?;
            Ok(raw.validators)
        })
        .await
    }

    /// Probes the server's capability document
    /// (`GET ocs/v2.php/cloud/capabilities`, D-V1) and decodes the Deck
    /// section's version. One GET per client/actor lifetime, before the
    /// first sync cycle; the derived [`DeckFeatures`] fall back to the
    /// conservative arm on any failure (`actor.rs`).
    ///
    /// # Errors
    ///
    /// See [`DeckError`] — a missing `deck` key is *not* an error (it
    /// decodes as [`DeckCapabilities::deck_version`]'s `None`).
    pub async fn capabilities(&self) -> Result<DeckCapabilities, DeckError> {
        tracing::debug!("probing server capabilities");
        let call = Call {
            method: Method::GET,
            resource: "cloud/capabilities".to_owned(),
            scope: Scope::Ocs,
            body: None,
            validators: None,
        };
        let result = self
            .send_with_retries(call, |raw| {
                map_status(&raw)?;
                let payload: CapabilitiesPayload = decode_envelope(&raw.body)?;
                Ok(DeckCapabilities {
                    deck_version: payload.capabilities.deck.map(|deck| deck.version),
                })
            })
            .await;
        match &result {
            Ok(caps) => {
                if let Some(version) = &caps.deck_version {
                    tracing::info!(deck_version = %version, "capabilities probed");
                } else {
                    tracing::info!("capabilities probed: no deck section");
                }
            }
            Err(err) => tracing::warn!(error = %err, "capabilities probe failed"),
        }
        result
    }

    /// Replaces an attachment's content in place.
    ///
    /// This is the frontend's app-level route — POST
    /// `index.php/apps/deck/cards/{card}/attachment/deck_file:{id}` with
    /// the `boardId` query — because the API-level multipart PUT fails
    /// with `400` (PHP does not parse multipart PUT bodies; D1 spike
    /// §3.2). With the *same* [`AttachmentUpload::file_name`] this is a
    /// true in-place replacement: `id` and `created_at` are preserved and
    /// `last_modified`/size advance. A different filename fails on the
    /// server (`500`) — there is no rename; upload a new attachment
    /// instead. `stack_id` is not part of the route.
    ///
    /// As with every attachment write, the owning card's entity stamp
    /// advances (D1 §3.3).
    ///
    /// # Errors
    ///
    /// See [`DeckError`]; [`DeckError::InvalidUpload`] for local input
    /// validation before any request is sent.
    pub async fn update_attachment_content(
        &self,
        board_id: u64,
        card_id: u64,
        attachment_id: u64,
        upload: &AttachmentUpload,
    ) -> Result<Attachment, DeckError> {
        tracing::debug!(
            board_id,
            card_id,
            attachment_id,
            file_name = %upload.file_name,
            bytes = upload.content.len(),
            "updating deck attachment content"
        );
        self.call_multipart(
            Method::POST,
            &format!("cards/{card_id}/attachment/deck_file:{attachment_id}?boardId={board_id}"),
            Scope::App,
            upload,
            |result: &CallResult<Attachment>| match result {
                Ok(attachment) => tracing::info!(
                    attachment_id = attachment.id,
                    "deck attachment content updated"
                ),
                Err(err) => tracing::warn!(error = %err, "updating deck attachment content failed"),
            },
        )
        .await
    }

    /// Soft-deletes an attachment. The response carries a non-zero
    /// [`Attachment::deleted_at`]; the entry stays visible in the
    /// [`DeckClient::attachments`] listing (a tombstone, not a removal).
    /// Restores via [`DeckClient::restore_attachment`]. The owning card's
    /// entity stamp advances (D1 §3.3).
    ///
    /// # Errors
    ///
    /// See [`DeckError`].
    pub async fn delete_attachment(
        &self,
        board_id: u64,
        stack_id: u64,
        card_id: u64,
        attachment_id: u64,
    ) -> Result<Attachment, DeckError> {
        tracing::debug!(
            board_id,
            stack_id,
            card_id,
            attachment_id,
            "deleting deck attachment"
        );
        self.call(
            Method::DELETE,
            &format!(
                "boards/{board_id}/stacks/{stack_id}/cards/{card_id}/attachments/{attachment_id}"
            ),
            None::<serde_json::Value>,
            |result: &CallResult<Attachment>| match result {
                Ok(attachment) => tracing::info!(
                    attachment_id,
                    deleted_at = attachment.deleted_at,
                    "deck attachment deleted"
                ),
                Err(err) => tracing::warn!(error = %err, "deleting deck attachment failed"),
            },
        )
        .await
    }

    /// Restores a soft-deleted attachment (`deleted_at` back to `0`; the
    /// content's own `lastModified` is preserved, D1 spike §3.2).
    ///
    /// # Errors
    ///
    /// See [`DeckError`].
    pub async fn restore_attachment(
        &self,
        board_id: u64,
        stack_id: u64,
        card_id: u64,
        attachment_id: u64,
    ) -> Result<Attachment, DeckError> {
        tracing::debug!(
            board_id,
            stack_id,
            card_id,
            attachment_id,
            "restoring deck attachment"
        );
        self.call(
            Method::PUT,
            &format!(
                "boards/{board_id}/stacks/{stack_id}/cards/{card_id}/attachments/{attachment_id}/restore"
            ),
            None::<serde_json::Value>,
            |result: &CallResult<Attachment>| match result {
                Ok(attachment) => tracing::info!(
                    attachment_id,
                    deleted_at = attachment.deleted_at,
                    "deck attachment restored"
                ),
                Err(err) => tracing::warn!(error = %err, "restoring deck attachment failed"),
            },
        )
        .await
    }

    /// Applies a full [`BoardChanges`] changeset to a board (PUT).
    ///
    /// # Errors
    ///
    /// See [`DeckError`].
    pub async fn update_board(&self, id: u64, changes: &BoardChanges) -> Result<Board, DeckError> {
        tracing::debug!(board_id = id, "updating deck board");
        self.call(
            Method::PUT,
            &format!("boards/{id}"),
            Some(changes),
            |result: &CallResult<Board>| match result {
                Ok(_) => tracing::info!(board_id = id, "deck board updated"),
                Err(err) => {
                    tracing::warn!(board_id = id, error = %err, "updating deck board failed");
                }
            },
        )
        .await
    }

    /// Restores a soft-deleted board (`undoDelete`).
    ///
    /// # Errors
    ///
    /// See [`DeckError`].
    pub async fn restore_board(&self, id: u64) -> Result<Board, DeckError> {
        tracing::debug!(board_id = id, "restoring deck board");
        self.call(
            Method::PUT,
            &format!("boards/{id}/undoDelete"),
            None::<serde_json::Value>,
            |result: &CallResult<Board>| match result {
                Ok(_) => tracing::info!(board_id = id, "deck board restored"),
                Err(err) => {
                    tracing::warn!(board_id = id, error = %err, "restoring deck board failed");
                }
            },
        )
        .await
    }

    /// Clones a board with the given [`CloneOptions`].
    ///
    /// # Errors
    ///
    /// See [`DeckError`].
    pub async fn clone_board(&self, id: u64, options: &CloneOptions) -> Result<Board, DeckError> {
        tracing::debug!(board_id = id, "cloning deck board");
        self.call(
            Method::POST,
            &format!("boards/{id}/clone"),
            Some(options),
            |result: &CallResult<Board>| match result {
                Ok(board) => tracing::info!(board_id = board.id, "deck board cloned"),
                Err(err) => {
                    tracing::warn!(board_id = id, error = %err, "cloning deck board failed");
                }
            },
        )
        .await
    }

    /// Creates a stack on a board at display position `order`.
    ///
    /// # Errors
    ///
    /// See [`DeckError`].
    pub async fn create_stack(
        &self,
        board_id: u64,
        title: &str,
        order: i64,
    ) -> Result<Stack, DeckError> {
        tracing::debug!(board_id, title, order, "creating deck stack");
        let body = serde_json::json!({"title": title, "order": order});
        self.call(
            Method::POST,
            &format!("boards/{board_id}/stacks"),
            Some(body),
            |result: &CallResult<Stack>| match result {
                Ok(stack) => tracing::info!(stack_id = stack.id, "deck stack created"),
                Err(err) => tracing::warn!(error = %err, "creating deck stack failed"),
            },
        )
        .await
    }

    /// Applies a full [`StackChanges`] changeset to a stack (PUT).
    ///
    /// # Errors
    ///
    /// See [`DeckError`].
    pub async fn update_stack(
        &self,
        board_id: u64,
        stack_id: u64,
        changes: &StackChanges,
    ) -> Result<Stack, DeckError> {
        tracing::debug!(board_id, stack_id, "updating deck stack");
        self.call(
            Method::PUT,
            &format!("boards/{board_id}/stacks/{stack_id}"),
            Some(changes),
            |result: &CallResult<Stack>| match result {
                Ok(_) => tracing::info!(stack_id, "deck stack updated"),
                Err(err) => tracing::warn!(stack_id, error = %err, "updating deck stack failed"),
            },
        )
        .await
    }

    /// Deletes a stack. Returns the deleted stack as the server reports it.
    ///
    /// # Errors
    ///
    /// See [`DeckError`].
    pub async fn delete_stack(&self, board_id: u64, stack_id: u64) -> Result<Stack, DeckError> {
        tracing::debug!(board_id, stack_id, "deleting deck stack");
        self.call(
            Method::DELETE,
            &format!("boards/{board_id}/stacks/{stack_id}"),
            None::<serde_json::Value>,
            |result: &CallResult<Stack>| match result {
                Ok(_) => tracing::info!(stack_id, "deck stack deleted"),
                Err(err) => tracing::warn!(stack_id, error = %err, "deleting deck stack failed"),
            },
        )
        .await
    }

    /// Creates a card on a stack from a [`NewCard`] payload.
    ///
    /// # Errors
    ///
    /// See [`DeckError`].
    pub async fn create_card(
        &self,
        board_id: u64,
        stack_id: u64,
        new_card: &NewCard,
    ) -> Result<Card, DeckError> {
        tracing::debug!(board_id, stack_id, title = %new_card.title, "creating deck card");
        self.call(
            Method::POST,
            &format!("boards/{board_id}/stacks/{stack_id}/cards"),
            Some(new_card),
            |result: &CallResult<Card>| match result {
                Ok(card) => tracing::info!(card_id = card.id, "deck card created"),
                Err(err) => tracing::warn!(error = %err, "creating deck card failed"),
            },
        )
        .await
    }

    /// Updates a card by `PUT`-ing the *full* card back (round-trip).
    ///
    /// Deck fills server-side defaults for missing PUT fields, and the card
    /// PUT consumes too many fields to safely rebuild a partial body: mutate
    /// the `Card` returned by a read, then pass it here unchanged otherwise.
    /// `board_id` is the path prefix (the wire `Card` carries only
    /// `stackId`).
    ///
    /// # Errors
    ///
    /// See [`DeckError`].
    pub async fn update_card(&self, board_id: u64, card: &Card) -> Result<Card, DeckError> {
        tracing::debug!(board_id, card_id = card.id, "updating deck card");
        self.call(
            Method::PUT,
            &format!(
                "boards/{board_id}/stacks/{}/cards/{}",
                card.stack_id, card.id
            ),
            Some(card),
            |result: &CallResult<Card>| match result {
                Ok(_) => tracing::info!(card_id = card.id, "deck card updated"),
                Err(err) => {
                    tracing::warn!(card_id = card.id, error = %err, "updating deck card failed");
                }
            },
        )
        .await
    }

    /// Deletes a card. Returns the deleted card as the server reports it.
    ///
    /// # Errors
    ///
    /// See [`DeckError`].
    pub async fn delete_card(
        &self,
        board_id: u64,
        stack_id: u64,
        card_id: u64,
    ) -> Result<Card, DeckError> {
        tracing::debug!(board_id, stack_id, card_id, "deleting deck card");
        self.call(
            Method::DELETE,
            &format!("boards/{board_id}/stacks/{stack_id}/cards/{card_id}"),
            None::<serde_json::Value>,
            |result: &CallResult<Card>| match result {
                Ok(_) => tracing::info!(card_id, "deck card deleted"),
                Err(err) => tracing::warn!(card_id, error = %err, "deleting deck card failed"),
            },
        )
        .await
    }

    /// Archives a card (dedicated sub-endpoint, not a card PUT).
    ///
    /// # Errors
    ///
    /// See [`DeckError`].
    pub async fn archive_card(
        &self,
        board_id: u64,
        stack_id: u64,
        card_id: u64,
    ) -> Result<Card, DeckError> {
        self.card_flag(board_id, stack_id, card_id, "archive").await
    }

    /// Unarchives a card (dedicated sub-endpoint, not a card PUT).
    ///
    /// # Errors
    ///
    /// See [`DeckError`].
    pub async fn unarchive_card(
        &self,
        board_id: u64,
        stack_id: u64,
        card_id: u64,
    ) -> Result<Card, DeckError> {
        self.card_flag(board_id, stack_id, card_id, "unarchive")
            .await
    }

    /// Reorders a card within its stack, or moves it when `target_stack`
    /// differs (also the move primitive). Deck wants the new position and
    /// the destination stack in the *body*, not the path.
    ///
    /// The response body is deliberately not decoded: observed Deck
    /// versions return either a card object, an array of cards, or nothing,
    /// and the moved card's own listing can lag Deck's cache. Read the card
    /// back via [`DeckClient::card`] when the new state is needed.
    ///
    /// # Errors
    ///
    /// See [`DeckError`].
    pub async fn reorder_card(
        &self,
        board_id: u64,
        stack_id: u64,
        card_id: u64,
        order: i64,
        target_stack: u64,
    ) -> Result<(), DeckError> {
        tracing::debug!(
            board_id,
            stack_id,
            card_id,
            order,
            target_stack,
            "reordering deck card"
        );
        let resource = format!("boards/{board_id}/stacks/{stack_id}/cards/{card_id}/reorder");
        // The body is ignored: observed Deck versions return a card object,
        // an array of cards, or nothing at all, and the moved card's own
        // listing can lag Deck's cache. Read back via `card()` if needed.
        // A body that does not decode as JSON is indistinguishable from an
        // empty one and is not an error; status errors were already mapped.
        let outcome: Result<serde_json::Value, DeckError> = self
            .send_json(
                Method::PUT,
                &resource,
                Some(ReorderBody {
                    order,
                    stack_id: target_stack,
                }),
            )
            .await;
        let result = outcome.map(|_| ()).or_else(|err| match err {
            DeckError::Json(_) => Ok(()),
            other => Err(other),
        });
        match &result {
            Ok(()) => tracing::info!(card_id, "deck card reordered"),
            Err(err) => tracing::warn!(card_id, error = %err, "reordering deck card failed"),
        }
        result
    }

    /// Assigns a label to a card.
    ///
    /// # Errors
    ///
    /// See [`DeckError`].
    pub async fn assign_label(
        &self,
        board_id: u64,
        stack_id: u64,
        card_id: u64,
        label_id: u64,
    ) -> Result<Card, DeckError> {
        self.card_label(board_id, stack_id, card_id, label_id, "assignLabel")
            .await
    }

    /// Removes a label from a card.
    ///
    /// # Errors
    ///
    /// See [`DeckError`].
    pub async fn remove_label(
        &self,
        board_id: u64,
        stack_id: u64,
        card_id: u64,
        label_id: u64,
    ) -> Result<Card, DeckError> {
        self.card_label(board_id, stack_id, card_id, label_id, "removeLabel")
            .await
    }

    /// Creates a label on a board.
    ///
    /// # Errors
    ///
    /// See [`DeckError`].
    pub async fn create_label(
        &self,
        board_id: u64,
        title: &str,
        color: &DeckColor,
    ) -> Result<Label, DeckError> {
        tracing::debug!(board_id, title, color = %color, "creating deck label");
        let body = serde_json::json!({"title": title, "color": color.as_str()});
        self.call(
            Method::POST,
            &format!("boards/{board_id}/labels"),
            Some(body),
            |result: &CallResult<Label>| match result {
                Ok(label) => tracing::info!(label_id = label.id, "deck label created"),
                Err(err) => tracing::warn!(error = %err, "creating deck label failed"),
            },
        )
        .await
    }

    /// Applies a full [`LabelChanges`] changeset to a label (PUT).
    ///
    /// # Errors
    ///
    /// See [`DeckError`].
    pub async fn update_label(
        &self,
        board_id: u64,
        label_id: u64,
        changes: &LabelChanges,
    ) -> Result<Label, DeckError> {
        tracing::debug!(board_id, label_id, "updating deck label");
        self.call(
            Method::PUT,
            &format!("boards/{board_id}/labels/{label_id}"),
            Some(changes),
            |result: &CallResult<Label>| match result {
                Ok(_) => tracing::info!(label_id, "deck label updated"),
                Err(err) => tracing::warn!(label_id, error = %err, "updating deck label failed"),
            },
        )
        .await
    }

    /// Deletes a label.
    ///
    /// # Errors
    ///
    /// See [`DeckError`].
    pub async fn delete_label(&self, board_id: u64, label_id: u64) -> Result<Label, DeckError> {
        tracing::debug!(board_id, label_id, "deleting deck label");
        self.call(
            Method::DELETE,
            &format!("boards/{board_id}/labels/{label_id}"),
            None::<serde_json::Value>,
            |result: &CallResult<Label>| match result {
                Ok(_) => tracing::info!(label_id, "deck label deleted"),
                Err(err) => tracing::warn!(label_id, error = %err, "deleting deck label failed"),
            },
        )
        .await
    }

    /// Shared body of the archive/unarchive sub-endpoints (no request body).
    async fn card_flag(
        &self,
        board_id: u64,
        stack_id: u64,
        card_id: u64,
        flag: &str,
    ) -> Result<Card, DeckError> {
        tracing::debug!(board_id, stack_id, card_id, flag, "flagging deck card");
        self.call(
            Method::PUT,
            &format!("boards/{board_id}/stacks/{stack_id}/cards/{card_id}/{flag}"),
            None::<serde_json::Value>,
            |result: &CallResult<Card>| match result {
                Ok(_) => tracing::info!(card_id, flag, "deck card flagged"),
                Err(err) => {
                    tracing::warn!(card_id, flag, error = %err, "flagging deck card failed");
                }
            },
        )
        .await
    }

    /// Shared body of the assignLabel/removeLabel sub-endpoints.
    async fn card_label(
        &self,
        board_id: u64,
        stack_id: u64,
        card_id: u64,
        label_id: u64,
        action: &str,
    ) -> Result<Card, DeckError> {
        tracing::debug!(
            board_id,
            stack_id,
            card_id,
            label_id,
            action,
            "card label change"
        );
        self.call(
            Method::PUT,
            &format!("boards/{board_id}/stacks/{stack_id}/cards/{card_id}/{action}"),
            Some(LabelIdBody { label_id }),
            |result: &CallResult<Card>| match result {
                Ok(_) => tracing::info!(card_id, label_id, action, "deck card label changed"),
                Err(err) => {
                    tracing::warn!(card_id, label_id, action, error = %err, "card label change failed");
                }
            },
        )
        .await
    }

    /// Sends one JSON request (with retries) and logs the typed outcome
    /// through `log`. The scaffold every request method shares; the
    /// per-site event fields and texts live in each method's `log`
    /// closure.
    async fn call<T, L>(
        &self,
        method: Method,
        resource: &str,
        body: Option<impl Serialize>,
        log: L,
    ) -> Result<T, DeckError>
    where
        T: serde::de::DeserializeOwned,
        L: FnOnce(&CallResult<T>),
    {
        let result = self.send_json(method, resource, body).await;
        log(&result);
        result
    }

    /// Multipart sibling of [`DeckClient::call`] for the two
    /// attachment-content routes; `scope` carries the app-level update
    /// route's shape (D1 spike §3.2).
    async fn call_multipart<T, L>(
        &self,
        method: Method,
        resource: &str,
        scope: Scope,
        upload: &AttachmentUpload,
        log: L,
    ) -> Result<T, DeckError>
    where
        T: serde::de::DeserializeOwned,
        L: FnOnce(&CallResult<T>),
    {
        let call = Call {
            method,
            resource: resource.to_owned(),
            scope,
            body: Some(CallBody::Multipart(upload.clone())),
            validators: None,
        };
        let result = self
            .send_with_retries(call, |raw| {
                map_status(&raw)?;
                decode_envelope::<T>(&raw.body)
            })
            .await;
        log(&result);
        result
    }

    /// Performs the request (with retries) and decodes the OCS envelope.
    async fn send_json<T: serde::de::DeserializeOwned>(
        &self,
        method: Method,
        resource: &str,
        body: Option<impl Serialize>,
    ) -> Result<T, DeckError> {
        let call = Call {
            method,
            resource: resource.to_owned(),
            scope: Scope::OcsApi,
            body: body
                .map(serde_json::to_value)
                .transpose()
                .map_err(DeckError::from)?
                .map(CallBody::Json),
            validators: None,
        };
        self.send_with_retries(call, |raw| {
            map_status(&raw)?;
            decode_envelope(&raw.body)
        })
        .await
    }

    /// Performs the request (with retries) and returns the raw response
    /// body bytes, no envelope decode and no content-type gate: the
    /// attachment content route answers `text/plain;charset=UTF-8`
    /// regardless of the stored mimetype and serves no `ETag`/
    /// `Last-Modified` (D1 spike §3.2), so conditional download does not
    /// exist and no validator plumbing is offered — change detection goes
    /// through the attachment metadata instead.
    async fn send_bytes(&self, method: Method, resource: &str) -> Result<Vec<u8>, DeckError> {
        let call = Call {
            method,
            resource: resource.to_owned(),
            scope: Scope::OcsApi,
            body: None,
            validators: None,
        };
        self.send_with_retries(call, |raw| {
            map_status(&raw)?;
            Ok(raw.body)
        })
        .await
    }

    /// Performs a conditional GET: the opaque [`Validators`] are re-emitted
    /// verbatim (`If-None-Match`/`If-Modified-Since`), a `304` is returned
    /// as [`Fetch`] with `data: None` (never decoded, never an error), and
    /// a `200` comes back with the validators from the response headers for
    /// the next poll.
    async fn fetch_conditional<T: serde::de::DeserializeOwned>(
        &self,
        resource: &str,
        validators: &Validators,
    ) -> Result<Fetch<T>, DeckError> {
        let call = Call {
            method: Method::GET,
            resource: resource.to_owned(),
            scope: Scope::OcsApi,
            body: None,
            validators: Some(validators.clone()),
        };
        self.send_with_retries(call, |raw| {
            if raw.status == StatusCode::NOT_MODIFIED {
                // The response body is empty and must not be decoded.
                return Ok(Fetch {
                    data: None,
                    validators: raw.validators,
                });
            }
            map_status(&raw)?;
            Ok(Fetch {
                data: Some(decode_envelope(&raw.body)?),
                validators: raw.validators,
            })
        })
        .await
    }

    /// Drives `attempt` with the [`BackoffPolicy`] until `handle` reports a
    /// final outcome or the retry budget is exhausted.
    ///
    /// The request-path duration instrumentation (#1533): the span
    /// names the verb and resource; the settle event carries
    /// `duration_ms` and the attempt count, so a hung attempt is
    /// distinguishable from a fast failure in any trace read.
    #[tracing::instrument(
        level = "debug",
        name = "deck_request",
        skip_all,
        fields(method = %call.method, resource = %call.resource)
    )]
    async fn send_with_retries<T>(
        &self,
        call: Call,
        handle: impl Fn(Raw) -> Result<T, DeckError>,
    ) -> Result<T, DeckError> {
        let started = std::time::Instant::now();
        let mut retry_index = 0u32;
        loop {
            let outcome = match self.attempt(&call).await {
                Ok(raw) => handle(raw),
                Err(err) => Err(err),
            };
            match outcome {
                Ok(value) => {
                    tracing::debug!(
                        duration_ms =
                            u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
                        attempts = retry_index + 1,
                        "deck request settled"
                    );
                    return Ok(value);
                }
                Err(retryable) if retryable.is_transport() => {
                    let Some(deferred) =
                        self.backoff.defer(retry_index, retryable.advertised_hint())
                    else {
                        tracing::debug!(
                            duration_ms =
                                u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
                            attempts = retry_index + 1,
                            "deck request exhausted its retry budget"
                        );
                        return Err(retryable);
                    };
                    let delay = deferred.delay();
                    tracing::warn!(
                        retry_index,
                        ?delay,
                        ?deferred,
                        resource = call.resource,
                        "retryable failure"
                    );
                    self.sleeper.sleep(delay).await;
                    retry_index += 1;
                }
                Err(other) => {
                    tracing::debug!(
                        duration_ms =
                            u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
                        attempts = retry_index + 1,
                        "deck request failed"
                    );
                    return Err(other);
                }
            }
        }
    }

    /// One request/response round trip. Error statuses are mapped to typed
    /// outcomes; everything else (including `304` for conditional calls)
    /// comes back raw for the caller to interpret.
    #[tracing::instrument(
        level = "debug",
        name = "deck_attempt",
        skip_all,
        fields(method = %call.method, resource = %call.resource)
    )]
    async fn attempt(&self, call: &Call) -> Result<Raw, DeckError> {
        let url = self
            .base_url
            .join(&format!("{}/{}", call.scope.path_prefix(), call.resource))
            .map_err(|_| DeckError::InvalidBaseUrl)?;

        let mut request = self
            .http
            .request(call.method.clone(), url)
            .header("OCS-APIRequest", "true")
            .header(ACCEPT, "application/json")
            .basic_auth(self.credentials_user(), Some(self.credentials_token()));
        match &call.body {
            Some(CallBody::Json(value)) => request = request.json(value),
            Some(CallBody::Multipart(upload)) => {
                let form = multipart_form(upload)?;
                request = request.multipart(form);
            }
            None => {}
        }
        if let Some(validators) = &call.validators {
            if let Some(etag) = &validators.etag {
                request = request.header(header::IF_NONE_MATCH, etag);
            }
            if let Some(last_modified) = &validators.last_modified {
                request = request.header(header::IF_MODIFIED_SINCE, last_modified);
            }
        }

        let response = request.send().await?;
        let status = response.status();
        let headers = response.headers();
        let validators = Validators {
            etag: headers
                .get(header::ETAG)
                .and_then(|v| v.to_str().ok())
                .map(str::to_owned),
            last_modified: headers
                .get(header::LAST_MODIFIED)
                .and_then(|v| v.to_str().ok())
                .map(str::to_owned),
        };
        let retry_after = headers
            .get(header::RETRY_AFTER)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| parse_retry_after(v, chrono::Utc::now()));
        Ok(Raw {
            status,
            validators,
            retry_after,
            body: response.bytes().await?.to_vec(),
        })
    }

    /// Splits the stored `user:token` back apart for `basic_auth`.
    /// Splitting at the *first* `:` is correct because Nextcloud app
    /// passwords never contain colons.
    fn credentials_user(&self) -> &str {
        self.credentials
            .split_once(':')
            .map_or(&self.credentials, |(u, _)| u)
    }

    fn credentials_token(&self) -> &str {
        self.credentials.split_once(':').map_or("", |(_, t)| t)
    }
}

/// Decodes a Deck API response payload.
///
/// Tolerates both response shapes in the wild: older servers always wrap in
/// the OCS envelope; newer Deck releases return the bare payload for
/// `Accept: application/json` (verified against Nextcloud 35).
pub(crate) fn decode_envelope<T: serde::de::DeserializeOwned>(
    bytes: &[u8],
) -> Result<T, DeckError> {
    if let Ok(envelope) = serde_json::from_slice::<OcsEnvelope<T>>(bytes) {
        return Ok(envelope.ocs.data);
    }
    Ok(serde_json::from_slice(bytes)?)
}

#[cfg(test)]
mod authority_of_tests {
    use super::authority_of;

    /// The grammar table: scheme detected or absent, authority cut at
    /// each terminator, empty authority preserved, garbage never
    /// panics. The consumers' policy tests (config's `reqwest_host_ok`
    /// pins, `credential_key`'s garbage table) stay green unchanged —
    /// that is the behavior-preservation proof for the F8-09 fold.
    #[test]
    fn authority_of_splits_the_lenient_url_grammar() {
        assert_eq!(
            authority_of("https://cloud.example.com/index.php/apps/deck"),
            (Some("https"), "cloud.example.com")
        );
        assert_eq!(
            authority_of("http://host:8080?a=1#frag"),
            (Some("http"), "host:8080")
        );
        assert_eq!(authority_of("https://host#frag"), (Some("https"), "host"));
        assert_eq!(
            authority_of("cloud.example.com/remote.php"),
            (None, "cloud.example.com")
        );
        assert_eq!(
            authority_of("cloud.example.com"),
            (None, "cloud.example.com")
        );
        // Empty authority is preserved, not substituted — the
        // non-empty policy is the consumer's call.
        assert_eq!(authority_of("https:///path"), (Some("https"), ""));
        assert_eq!(authority_of("://garbage"), (Some(""), "garbage"));
        assert_eq!(authority_of(""), (None, ""));
        assert_eq!(authority_of("  "), (None, "  "));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn err_of(base: &str) -> Result<DeckClient, DeckError> {
        DeckClient::new(base, "user", "token")
    }

    /// The consts are the issue's stated defaults; pinned as typed
    /// values (the config layer derives its defaults from them, so a
    /// silent edit here would move every install's timeout).
    #[test]
    fn transport_timeout_consts_pin_the_issue_defaults() {
        assert_eq!(CONNECT_TIMEOUT, Duration::from_secs(10));
        assert_eq!(READ_TIMEOUT, Duration::from_secs(30));
    }

    #[test]
    fn parse_retry_after_reads_strict_delay_seconds() {
        let now = chrono::Utc::now();
        assert_eq!(parse_retry_after("30", now), Some(Duration::from_secs(30)));
        // "immediate": a no-op floor by construction.
        assert_eq!(parse_retry_after("0", now), Some(Duration::ZERO));
        // Huge values stay representable; consumption clamps at the cap.
        assert_eq!(
            parse_retry_after("999999999999", now),
            Some(Duration::from_secs(999_999_999_999))
        );
    }

    #[test]
    fn parse_retry_after_treats_everything_else_as_absent() {
        for absent in ["", " 30", "30 ", "+30", "-1", "abc", "3.5"] {
            assert_eq!(
                parse_retry_after(absent, chrono::Utc::now()),
                None,
                "{absent:?}"
            );
        }
    }

    #[test]
    fn parse_retry_after_reads_the_http_date_form() {
        use chrono::TimeZone;
        let now = chrono::Utc
            .with_ymd_and_hms(2026, 11, 16, 12, 0, 0)
            .unwrap();
        // One hour ahead: the full delta, second-exact.
        let future = (now + chrono::Duration::seconds(3600))
            .format("%a, %d %b %Y %H:%M:%S GMT")
            .to_string();
        assert_eq!(
            parse_retry_after(&future, now),
            Some(Duration::from_secs(3600))
        );
        // In the past: present but already elapsed — "retry now".
        let past = (now - chrono::Duration::seconds(60))
            .format("%a, %d %b %Y %H:%M:%S GMT")
            .to_string();
        assert_eq!(parse_retry_after(&past, now), Some(Duration::ZERO));
        // Exactly now: "retry now".
        let same = now.format("%a, %d %b %Y %H:%M:%S GMT").to_string();
        assert_eq!(parse_retry_after(&same, now), Some(Duration::ZERO));
        // Far future (RFC 2822 caps years at 4 digits): still present,
        // with the exact delta — huge in-range values stay representable
        // and consumption clamps at the policy cap.
        let far = (now + chrono::Duration::seconds(250_000 * 24 * 3600))
            .format("%a, %d %b %Y %H:%M:%S GMT")
            .to_string();
        assert_eq!(
            parse_retry_after(&far, now),
            Some(Duration::from_hours(6_000_000))
        );
    }

    #[test]
    fn parse_retry_after_treats_malformed_dates_as_absent() {
        let now = chrono::Utc::now();
        for absent in [
            "soon",
            "Wed, 99 Foo 2015 07:28:00 GMT",
            "2026-11-16T12:00:00Z",
        ] {
            assert_eq!(parse_retry_after(absent, now), None, "{absent:?}");
        }
    }

    #[test]
    fn accepts_clean_base_url() {
        assert!(err_of("https://cloud.example.com").is_ok());
    }

    /// Leak floor: the `Debug` output of a client built with a known
    /// password must not contain it (ADR 0008 — `?client` in a log line
    /// used to print the app password).
    #[test]
    fn debug_output_never_contains_the_credentials() {
        let client = DeckClient::new("https://cloud.example.com", "alice", "s3cret-app-pw")
            .expect("base URL must be valid");
        let formatted = format!("{client:?}");
        assert!(!formatted.contains("s3cret-app-pw"));
        assert!(!formatted.contains("alice:s3cret-app-pw"));
    }

    #[test]
    fn normalizes_trailing_slash_and_strips_path_query_fragment() {
        let client =
            DeckClient::new("https://cloud.example.com/nextcloud/?utm=x#frag", "u", "t").unwrap();
        assert_eq!(
            client.base_url.as_str(),
            "https://cloud.example.com/nextcloud"
        );
    }

    #[test]
    fn rejects_missing_scheme_host_and_bad_scheme() {
        assert!(matches!(
            err_of("cloud.example.com"),
            Err(DeckError::InvalidBaseUrl)
        ));
        assert!(matches!(err_of("https://"), Err(DeckError::InvalidBaseUrl)));
        assert!(matches!(
            err_of("ftp://cloud.example.com"),
            Err(DeckError::InvalidBaseUrl)
        ));
    }

    /// F12-02 (#260): userinfo-bearing base URLs are rejected, never
    /// parsed as auth — reqwest never applies URL userinfo, so the
    /// credential could only ever leak (pasted WebDAV-style URLs).
    #[test]
    fn rejects_userinfo_bearing_base_urls() {
        assert!(matches!(
            err_of("https://user:app-password@cloud.example.com"),
            Err(DeckError::InvalidBaseUrl)
        ));
        assert!(matches!(
            err_of("http://user@cloud.example.com"),
            Err(DeckError::InvalidBaseUrl)
        ));
    }

    /// F12-02 (#260): the common case must keep parsing — plain hosts,
    /// ports, IPv6 authorities, paths.
    #[test]
    fn accepts_urls_without_userinfo_across_http_https_ipv6_ports_paths() {
        assert!(err_of("http://cloud.example.com").is_ok());
        assert!(err_of("https://cloud.example.com:8443").is_ok());
        assert!(err_of("https://[2001:db8::1]/nextcloud").is_ok());
        assert!(err_of("https://cloud.example.com/nextcloud").is_ok());
    }

    /// F12-02 (#260) leak floor: the typed failure of a rejected
    /// userinfo URL must never carry the pasted credential through any
    /// formatting path (Display, Debug, or the Result's Debug).
    #[test]
    fn userinfo_rejection_never_formats_the_credential() {
        let err = err_of("https://alice:s3cret-pw@cloud.example.com").expect_err("rejected");
        let display = format!("{err}");
        let debug = format!("{err:?}");
        let result_debug = format!("{:?}", Err::<DeckClient, DeckError>(err));
        for formatted in [display, debug, result_debug] {
            assert!(!formatted.contains("alice:s3cret-pw"));
            assert!(!formatted.contains("s3cret-pw"));
        }
    }

    #[test]
    fn envelope_decode_tolerates_unknown_fields() {
        #[derive(Debug, serde::Deserialize, PartialEq)]
        struct Payload {
            v: u32,
        }
        let bytes =
            br#"{"ocs":{"meta":{"statuscode":200,"unknown":"x"},"data":{"v":7,"extra":[1]}}}"#;
        let decoded: Payload = decode_envelope(bytes).unwrap();
        assert_eq!(decoded, Payload { v: 7 });
    }

    #[test]
    fn envelope_decode_rejects_malformed() {
        let res: Result<serde_json::Value, _> = decode_envelope(br#"{"ocs": {"meta": {}"#);
        assert!(matches!(res, Err(DeckError::Json(_))));
    }

    #[test]
    fn bare_payload_without_envelope_decodes() {
        // Nextcloud 35 returns a bare array for Accept: application/json.
        let decoded: Vec<Board> =
            decode_envelope(br#"[{"id": 3, "title": "t", "color": "5c2751"}]"#).unwrap();
        assert_eq!(decoded.len(), 1);
        assert_eq!(decoded[0].id, 3);
    }

    fn upload(file_name: &str, mime_type: &str) -> AttachmentUpload {
        AttachmentUpload {
            file_name: file_name.into(),
            mime_type: mime_type.into(),
            content: b"payload".to_vec(),
        }
    }

    /// The part inventory on the wire (part names, filename, MIME, bytes)
    /// is pinned by the tier-1 contract tests against real request bytes;
    /// here only the typed local-validation outcomes are asserted.
    #[test]
    fn upload_form_rejects_empty_filename_and_bad_mime_before_any_http() {
        assert!(matches!(
            multipart_form(&upload("", "application/json")),
            Err(DeckError::InvalidUpload)
        ));
        assert!(matches!(
            multipart_form(&upload("f.json", "bogus")),
            Err(DeckError::InvalidUpload)
        ));
    }
}
