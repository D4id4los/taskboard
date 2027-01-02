"""The ``gh`` transport client: classification, retry, logging (design §7).

One classifier over a :class:`harness.runner.RunResult` per call —
structured HTTP artifacts from ``--include`` (the status line and the
header block), never gh's stderr text (D2.3: the stderr is never parsed
by anything in the package). Transport failures and 5xx back off
through the injected :class:`harness.sleep.Sleeper`; a rate limit and
other 4xx are typed and never retried. Every attempt logs one
``gh.read``/``gh.write`` event (D2.12).
"""

import contextlib
import json
import re
import uuid
from collections.abc import Callable, Mapping, Sequence
from dataclasses import dataclass, field
from datetime import UTC, datetime
from pathlib import Path

from harness.clock import Clock
from harness.errors import ExitCode, HarnessError
from harness.logstore import EventKind, EventStore, append, make_event
from harness.runner import RunResult, SubprocessRunner
from harness.sleep import Sleeper

#: One classifier maps a raw attempt to ``None`` (success) or its typed error.
AttemptClassifier = Callable[[RunResult], "HarnessError | None"]

#: The status line ``--include`` prints first, on success and on HTTP
#: errors alike (F4/F5); header lookup is case-insensitive (F5).
_STATUS_LINE = re.compile(r"^HTTP/\d+\.\d+ (\d{3})")


class Transport(HarnessError):
    """The child produced no structured artifact — could not check (exit 5)."""

    exit_code = ExitCode.TOOLING

    def __init__(self, cause: str) -> None:
        super().__init__(cause)
        self.cause = cause


class HttpError(HarnessError):
    """A typed HTTP failure from ``--include``'s status line (exit 5)."""

    exit_code = ExitCode.TOOLING

    def __init__(self, status: int) -> None:
        super().__init__(f"HTTP {status}")
        self.status = status


class RateLimited(HarnessError):
    """``X-Ratelimit-Remaining: 0`` — typed, never retried (exit 5)."""

    exit_code = ExitCode.TOOLING

    def __init__(self, reset_at: datetime) -> None:
        super().__init__(f"rate limited until {reset_at.isoformat()}")
        self.reset_at = reset_at


@dataclass(frozen=True)
class GhPolicy:
    """The client's tunables as injected configuration (D2.4)."""

    max_attempts: int = 5
    base_seconds: float = 2.0
    corpus_limit: int = 1000
    similarity_threshold: float = 0.5
    per_page: int = 100


@dataclass(frozen=True)
class GhResponse:
    """One parsed ``gh api --include`` success (F5)."""

    status: int
    headers: Mapping[str, str]
    body_text: str
    json_body: object


#: The fixed namespace is the constant design §7's ``uuid5(verb, number,
#: payload)`` sketch leaves implicit (D2.6).
_MARKER_NAMESPACE = uuid.uuid5(uuid.NAMESPACE_DNS, "taskboard-harness.local")


def canonical_payload(payload: Mapping[str, object]) -> str:
    """The byte-stable JSON spelling an idempotency key is computed over."""
    return json.dumps(payload, sort_keys=True, separators=(",", ":"))


def marker_key(verb: str, number: int | None, payload: Mapping[str, object]) -> str:
    """The deterministic idempotency key of one write (D2.6)."""
    return str(uuid.uuid5(_MARKER_NAMESPACE, f"{verb}:{number}:{canonical_payload(payload)}"))


def marker_line(key: str) -> str:
    """The HTML-comment marker that opens every marked body (D2.6)."""
    return f"<!-- harness:{key} -->"


def _headers_from(head: str) -> dict[str, str]:
    headers: dict[str, str] = {}
    for line in head.split("\n")[1:]:
        name, sep, value = line.partition(":")
        if sep:
            headers[name.strip().lower()] = value.strip()
    return headers


def _split_wire(stdout: bytes) -> tuple[int, dict[str, str], str]:
    """Split ``--include`` stdout into status, headers, body text.

    The body is everything after the first empty line (F5). gh
    terminates every header line with CRLF and separates the body with
    ``\\r\\n\\r\\n`` (the measured wire, ``tests/fixtures/wire/``;
    #2434); line endings are normalised first so an LF-terminated
    block reads the same way.
    """
    text = stdout.decode(errors="replace").replace("\r\n", "\n")
    head, _, body = text.partition("\n\n")
    status_match = _STATUS_LINE.match(head.split("\n", 1)[0])
    if status_match is None:
        raise Transport("gh --include stdout carried no status line")
    return int(status_match.group(1)), _headers_from(head), body


def _rate_limit_reset(headers: Mapping[str, str]) -> RateLimited | None:
    if headers.get("x-ratelimit-remaining") == "0":
        reset = headers.get("x-ratelimit-reset")
        if reset is not None and reset.isdigit():
            return RateLimited(datetime.fromtimestamp(int(reset), tz=UTC))
        # A missing or unparseable reset header still refuses (never
        # retried); the epoch floor stands in for an unknown reset.
        return RateLimited(datetime.min.replace(tzinfo=UTC))
    return None


def _classify_api(result: RunResult) -> HarnessError | None:
    """D2.3's classifier over one ``gh api --include`` attempt.

    ``None`` = success; a returned error is raised by the retry loop —
    retryable (transport / 5xx) or fatal (rate limit / other 4xx).
    """
    first_line = result.stdout.decode(errors="replace").split("\n", 1)[0]
    status_match = _STATUS_LINE.match(first_line)
    if result.returncode == 0:
        return (
            None
            if status_match is not None
            else Transport("gh --include stdout carried no status line")
        )
    if status_match is None:
        return Transport("no structured artifact (empty or non-HTTP stdout)")
    status = int(status_match.group(1))
    _, headers, _ = _split_wire(result.stdout)
    limited = _rate_limit_reset(headers)
    if limited is not None:
        return limited
    return HttpError(status)


def _classify_cli(result: RunResult) -> HarnessError | None:
    """The plain CLI ``--json`` reads' classifier: a nonzero exit is
    honestly "could not check" (D2.1 — no structured artifact exists)."""
    if result.returncode == 0:
        return None
    return Transport("gh subcommand exited nonzero")


#: The CLI classifier under its public name (D12): :meth:`GhClient.call_raw`'s
#: default for callers that need the raw result without JSON parsing.
CLASSIFY_CLI: AttemptClassifier = _classify_cli


def _outcome_name(error: HarnessError | None) -> str:
    if error is None:
        return "ok"
    if isinstance(error, HttpError):
        return f"HttpError:{error.status}"
    return type(error).__name__


def _is_retryable(error: HarnessError) -> bool:
    if isinstance(error, Transport):
        return True
    return isinstance(error, HttpError) and error.status >= 500


@dataclass(frozen=True)
class GhClient:
    """The repo-pinned transport over the runner seam (design §7).

    All seams are injected; the client never reads the wall clock
    except through ``clock`` and never sleeps except through
    ``sleeper``. ``run_id`` stamps every event it logs.
    """

    runner: SubprocessRunner
    clock: Clock
    sleeper: Sleeper
    store: EventStore
    policy: GhPolicy = field(default_factory=GhPolicy)
    run_id: str | None = None

    def call(self, argv: Sequence[str], *, write: bool) -> GhResponse:
        """The ``gh api --include`` carrier: retry, classify, parse."""
        result = self._retry(argv, write, _classify_api)
        status, headers, body = _split_wire(result.stdout)
        try:
            parsed: object = json.loads(body)
        except json.JSONDecodeError as error:
            raise Transport(f"gh --include body was not JSON: {error.msg}") from error
        return GhResponse(status=status, headers=headers, body_text=body, json_body=parsed)

    def call_json(self, argv: Sequence[str], *, write: bool) -> object:
        """The plain CLI ``--json`` read carrier (D2.1's enumeration verbs)."""
        result = self._retry(argv, write, _classify_cli)
        try:
            parsed: object = json.loads(result.stdout)
        except json.JSONDecodeError as error:
            raise Transport(f"gh stdout was not JSON: {error.msg}") from error
        return parsed

    def call_ok(self, argv: Sequence[str], *, write: bool) -> None:
        """The no-output CLI carrier (``gh issue edit --milestone`` —
        D2.1: "no JSON output; success = exit 0"). A nonzero exit is
        the bounded-retry Transport, honest could-not-check."""
        self._retry(argv, write, _classify_cli)

    def call_raw(
        self,
        argv: Sequence[str],
        *,
        write: bool,
        classifier: AttemptClassifier | None = None,
    ) -> RunResult:
        """The un-parsed carrier (D12): retry + classify, return the raw
        :class:`RunResult`. Serves text reads (``gh run view
        --log-failed`` — the output is text, not JSON) and callers with
        their own classifier (the merge refusal, which must never
        retry)."""
        return self._retry(argv, write, classifier if classifier is not None else CLASSIFY_CLI)

    def _log_attempt(
        self,
        argv: Sequence[str],
        *,
        write: bool,
        attempt: int,
        result: RunResult,
        error: HarnessError | None,
    ) -> None:
        event = make_event(
            EventKind.GH_WRITE if write else EventKind.GH_READ,
            "harness",
            {
                "argv": list(argv),
                "write": write,
                "attempt": attempt,
                "returncode": result.returncode,
                "outcome": _outcome_name(error),
            },
            clock=self.clock,
            run_id=self.run_id,
        )
        append(self.store, event)

    def log_refusal(self, verb: str, reason_kind: str, detail: Mapping[str, object]) -> None:
        """One ``refusal`` event for a guard that stopped a write before
        any ``gh`` call (D2.12): no argv, no payload — the typed detail
        only."""
        event = make_event(
            EventKind.REFUSAL,
            "harness",
            {"verb": verb, "reason_kind": reason_kind, **detail},
            clock=self.clock,
            run_id=self.run_id,
        )
        append(self.store, event)

    def _retry(
        self,
        argv: Sequence[str],
        write: bool,
        classify: AttemptClassifier,
    ) -> RunResult:
        """The bounded retry loop shared by both carriers (D2.4).

        ``classify`` maps one :class:`RunResult` to ``None`` (success) or
        the typed error; retryable errors sleep ``base * 2**(attempt-1)``
        through the injected sleeper and re-run; exhaustion raises
        :class:`Transport`.
        """
        last_error: HarnessError | None = None
        for attempt in range(1, self.policy.max_attempts + 1):
            result = self.runner.run(argv)
            error = classify(result)
            self._log_attempt(argv, write=write, attempt=attempt, result=result, error=error)
            if error is None:
                return result
            last_error = error
            if not _is_retryable(error):
                raise error
            if attempt < self.policy.max_attempts:
                self.sleeper.sleep(self.policy.base_seconds * 2 ** (attempt - 1))
        cause = _outcome_name(last_error)
        raise Transport(f"retries exhausted after {self.policy.max_attempts} attempts ({cause})")


# --- wire-row primitives (D2.15: the gh field spellings never leak
# --- past this package; identity fields fail loudly on wire drift) ---


def optional_str(row: Mapping[str, object], key: str) -> str | None:
    value = row.get(key)
    return value if isinstance(value, str) else None


def optional_bool(row: Mapping[str, object], key: str) -> bool | None:
    value = row.get(key)
    return value if isinstance(value, bool) else None


def optional_int(row: Mapping[str, object], key: str) -> int:
    """Lenient count extraction: absent or non-integer reads as 0."""
    value = row.get(key)
    return value if isinstance(value, int) and not isinstance(value, bool) else 0


def required_int(row: Mapping[str, object], key: str) -> int:
    value = row.get(key)
    if isinstance(value, int) and not isinstance(value, bool):
        return value
    raise Transport(f"gh row field {key!r} is not an integer")


def required_str(row: Mapping[str, object], key: str) -> str:
    value = row.get(key)
    if isinstance(value, str):
        return value
    raise Transport(f"gh row field {key!r} is not a string")


def aware_instant(value: object, key: str) -> datetime:
    """An aware ISO-8601 instant from a ``gh`` row's ``key`` cell
    (D2.15's law): a missing, naive or unparseable cell is wire drift —
    :class:`Transport`, never a guess."""
    if not isinstance(value, str):
        raise Transport(f"gh row field {key!r} is not a string")
    try:
        instant = datetime.fromisoformat(value)
    except ValueError as error:
        raise Transport(f"gh row field {key!r} is not an ISO instant: {error}") from error
    if instant.tzinfo is None:
        raise Transport(f"gh row field {key!r} is a naive instant")
    return instant


def rows_of(payload: object, cause: str) -> list[dict[str, object]]:
    """The object rows of a CLI ``--json`` array, failing loudly on wire drift."""
    if not isinstance(payload, list):
        raise Transport(cause)
    rows: list[dict[str, object]] = []
    for row in payload:
        if not isinstance(row, dict):
            raise Transport(cause)
        rows.append(row)
    return rows


# --- request files (D2.19): the payload carrier of every ``--input`` write ---


def request_file(client: GhClient, payload: Mapping[str, object]) -> Path:
    """One canonical-JSON request file under ``<harness_home>/tmp/``:
    outside the checkout, unlinked best-effort after the call. The
    logged argv carries the exact path, so the log line names its
    payload."""
    tmp_dir = client.store.home / "tmp"
    tmp_dir.mkdir(parents=True, exist_ok=True)
    path = tmp_dir / f"{uuid.uuid4().hex}.json"
    path.write_text(canonical_payload(payload), encoding="utf-8")
    return path


def unlink_quietly(path: Path) -> None:
    """Best-effort unlink of a consumed request file (D2.19)."""
    with contextlib.suppress(OSError):
        path.unlink()
