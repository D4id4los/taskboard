"""The gh client core: wire classification, retry, logging (T-1.1-1.11).

Every test scripts the recording fake (chunk-1's ``FakeRunner``) with
canned wire shapes from ``fixtures/gh_json.py``; the clock and sleeper
are injected; nothing touches the network and nothing sleeps.
"""

import inspect
import json
import string
from collections.abc import Callable
from datetime import UTC, datetime
from pathlib import Path

import pytest
from conftest import RecordingSleeper
from fixtures.gh_json import api_error, api_ok, failures, live_rulesets_include, transport_failure
from hypothesis import example, given
from hypothesis import strategies as st
from hypothesis.strategies import DrawFn, SearchStrategy

from harness.clock import Clock
from harness.config import REPOSITORY_SLUG
from harness.gh import WRITE_ARGV_BUILDERS
from harness.gh.client import GhClient, GhPolicy, HttpError, RateLimited, Transport, marker_key
from harness.gh.issues import (
    issue_close,
    issue_comment,
    issue_comment_argv,
    issue_create,
    issue_edit,
    issue_link,
    issue_reopen,
    label_add,
    label_remove,
    label_set,
)
from harness.gh.milestones import (
    issue_milestone_set,
    milestone_close,
    milestone_create,
    milestone_create_argv,
    milestone_edit,
)
from harness.logstore import EventKind, EventStore, show_events
from harness.runner import FakeResult, FakeRunner
from harness.sleep import Sleeper

_ISSUE_PATH_ARGV = ["gh", "api", "--include", "repos/D4id4los/taskboard/issues/1"]
_RULESET_LIST_ARGV = ["gh", "api", "--include", "repos/D4id4los/taskboard/rulesets"]


def _client(
    runner: FakeRunner,
    tmp_path: Path,
    clock: Clock,
    sleeper: Sleeper,
    policy: GhPolicy | None = None,
) -> GhClient:
    return GhClient(
        runner=runner,
        clock=clock,
        sleeper=sleeper,
        store=EventStore(home=tmp_path),
        policy=policy if policy is not None else GhPolicy(),
    )


def test_api_success_splits_headers_and_body(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    fake_runner._scripted = [api_ok(b'{"n": 1}')]
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    response = client.call(_ISSUE_PATH_ARGV, write=False)
    assert response.json_body == {"n": 1}
    assert response.headers.get("x-ratelimit-remaining") is None
    events = show_events(tmp_path)
    assert [event.kind for event in events] == [EventKind.GH_READ]


def test_include_wire_with_crlf_headers_splits_body(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    """#2434: the real gh terminates the ``--include`` header block with
    CRLF and separates the body with ``\\r\\n\\r\\n``. The bytes are the
    measured wire's (``fixtures/wire/``), not a re-typed shape."""
    fake_runner._scripted = [live_rulesets_include()]
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    response = client.call(_RULESET_LIST_ARGV, write=False)
    assert response.status == 200
    assert response.headers["x-ratelimit-remaining"] == "4998"
    rows = response.json_body
    assert isinstance(rows, list)
    assert len(rows) == 1
    assert isinstance(rows[0], dict)
    assert rows[0]["enforcement"] == "active"
    assert rows[0]["target"] == "branch"


def test_include_wire_with_lf_headers_still_splits_body(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    """The reader is tolerant on purpose: a header block a proxy or a
    future gh might terminate with bare LF still parses (#2434)."""
    fake_runner._scripted = [
        FakeResult(
            returncode=0,
            stdout=b"HTTP/2.0 200 OK\nX-Ratelimit-Remaining: 60\n\n" + b'{"n": 2}',
            stderr=b"",
        )
    ]
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    response = client.call(_ISSUE_PATH_ARGV, write=False)
    assert response.status == 200
    assert response.headers == {"x-ratelimit-remaining": "60"}
    assert response.json_body == {"n": 2}


def test_http_error_is_typed_with_status_and_not_retried(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    fake_runner._scripted = [api_error(404)]
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    with pytest.raises(HttpError) as raised:
        client.call(_ISSUE_PATH_ARGV, write=False)
    assert raised.value.status == 404
    assert len(fake_runner.calls) == 1
    assert sleeper_recorder.requested == []


def test_rate_limit_is_typed_and_not_retried(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    fake_runner._scripted = [
        api_error(
            403,
            headers={"X-Ratelimit-Remaining": "0", "X-Ratelimit-Reset": "1798579660"},
        )
    ]
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    with pytest.raises(RateLimited) as raised:
        client.call(_ISSUE_PATH_ARGV, write=False)
    assert raised.value.reset_at == datetime.fromtimestamp(1798579660, tz=UTC)
    assert len(fake_runner.calls) == 1
    assert sleeper_recorder.requested == []


def test_transport_retries_bounded_then_succeeds(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    scripted = [*failures(4, transport_failure), api_ok(b'{"n": 2}')]
    fake_runner._scripted = scripted
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    response = client.call(_ISSUE_PATH_ARGV, write=False)
    assert response.json_body == {"n": 2}
    assert len(fake_runner.calls) == 5
    assert sleeper_recorder.requested == [2.0, 4.0, 8.0, 16.0]


def test_transport_after_bound_is_typed_transport(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    fake_runner._scripted = failures(5, transport_failure)
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    with pytest.raises(Transport):
        client.call(_ISSUE_PATH_ARGV, write=False)
    assert len(fake_runner.calls) == 5
    assert sleeper_recorder.requested == [2.0, 4.0, 8.0, 16.0]


def test_http_5xx_retries_then_is_typed_transport(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    fake_runner._scripted = failures(5, lambda: api_error(502))
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    with pytest.raises(Transport):
        client.call(_ISSUE_PATH_ARGV, write=False)
    assert len(fake_runner.calls) == 5
    assert sleeper_recorder.requested == [2.0, 4.0, 8.0, 16.0]


def test_other_4xx_is_not_retried(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    fake_runner._scripted = [api_error(422)]
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    with pytest.raises(HttpError) as raised:
        client.call(_ISSUE_PATH_ARGV, write=False)
    assert raised.value.status == 422
    assert len(fake_runner.calls) == 1
    assert sleeper_recorder.requested == []


def test_policy_constants_are_injected(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    fake_runner._scripted = failures(2, transport_failure)
    policy = GhPolicy(max_attempts=2, base_seconds=3.0)
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder, policy=policy)
    with pytest.raises(Transport):
        client.call(_ISSUE_PATH_ARGV, write=False)
    assert len(fake_runner.calls) == 2
    assert sleeper_recorder.requested == [3.0]


def test_every_attempt_logs_one_read_or_write_event(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    fake_runner._scripted = [*failures(2, transport_failure), api_ok(b"{}")]
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    client.call(_ISSUE_PATH_ARGV, write=True)
    events = show_events(tmp_path)
    assert [event.kind for event in events] == [EventKind.GH_WRITE] * 3
    assert [event.data.get("attempt") for event in events] == [1, 2, 3]

    fake_runner_read = FakeRunner([api_ok(b"{}")])
    client_read = _client(fake_runner_read, tmp_path, fake_clock, sleeper_recorder)
    client_read.call(_ISSUE_PATH_ARGV, write=False)
    events = show_events(tmp_path)
    assert [event.kind for event in events] == [EventKind.GH_WRITE] * 3 + [EventKind.GH_READ]


def test_logged_argv_is_redacted(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    token = "ghp_" + "a1B2c3D4e5F6g7H8i9J0k1L2m3"
    assert len(token) >= 30  # the redactor's length floor on this class
    fake_runner._scripted = [api_ok(b"{}")]
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    client.call(
        ["gh", "api", "--include", "-H", f"Authorization: token {token}", "repos/x"], write=False
    )
    events = show_events(tmp_path)
    logged_argv: list[str] = []
    for event in events:
        argv = event.data.get("argv")
        assert isinstance(argv, list)
        logged_argv.extend(str(element) for element in argv)
    redacted = [element for element in logged_argv if "ghp_" in element]
    assert redacted == ["Authorization: token ghp_***"]
    assert token not in json.dumps([event.data for event in events])


def test_marker_key_is_deterministic_uuid5() -> None:
    payload_a = {"title": "t", "labels": ["bug"]}
    payload_b = {"labels": ["bug"], "title": "t"}
    same = marker_key("issue_comment", 7, payload_a)
    assert same == marker_key("issue_comment", 7, payload_b)
    assert same != marker_key("issue_comment", 8, payload_a)
    assert same != marker_key("issue_create", 7, payload_a)
    assert same != marker_key("issue_comment", 7, {"title": "other"})


# --- T-1.12/T-1.13/T-1.14: repository pinning by construction (D2.1) ---

_PATH_ALPHABET = "abcdefghijklmnopqrstuvwxyz0123456789-_/."


def _request_paths() -> SearchStrategy[str]:
    return st.builds(
        lambda body: "/var/tmp/harness-tmp/" + body,
        st.text(alphabet=_PATH_ALPHABET, min_size=5, max_size=30),
    )


_MILESTONE_NAMES = st.text(alphabet=string.ascii_letters + "-_ ", min_size=1, max_size=20)

_WRITE_INPUTS = {
    "number": st.integers(min_value=1, max_value=10_000),
    "request_path": _request_paths(),
    "milestone_name": _MILESTONE_NAMES,
}


@st.composite
def _write_builder_calls(draw: DrawFn) -> tuple[str, list[str]]:
    name = draw(st.sampled_from(sorted(WRITE_ARGV_BUILDERS)))
    builder = WRITE_ARGV_BUILDERS[name]
    pool = {key: draw(strategy) for key, strategy in _WRITE_INPUTS.items()}
    kwargs = {parameter: pool[parameter] for parameter in inspect.signature(builder).parameters}
    return name, builder(**kwargs)


@given(_write_builder_calls())
@example(("milestone_create", milestone_create_argv(request_path=Path("/var/tmp/x.json"))))
def test_every_write_argv_carries_the_pinned_repository(case: tuple[str, list[str]]) -> None:
    name, argv = case
    # The slug rides either as the --repo value (the gh issue edit
    # carrier) or inside the REST path element (repos/<slug>/...).
    assert any(REPOSITORY_SLUG in element for element in argv), name
    alternate = "other-owner/taskboard"
    assert all(element != alternate for element in argv), name


def test_no_write_function_has_a_repository_parameter() -> None:
    for name, builder in WRITE_ARGV_BUILDERS.items():
        parameters = inspect.signature(builder).parameters
        assert not ({"repo", "repository"} & set(parameters)), name


def test_body_content_never_appears_in_argv(tmp_path: Path) -> None:
    token = "unique-body-token-8f3a1"
    body_path = tmp_path / "body.md"
    body_path.write_text(f"<!-- harness:key -->\n\nEvidence with {token}\n", encoding="utf-8")
    argv = issue_comment_argv(7, body_path)
    assert all(token not in element for element in argv)
    assert str(body_path) in argv


def test_no_guarded_write_verb_has_a_repository_parameter() -> None:
    # The other half of T-1.13's "both sides" (D2.1): the guarded write
    # verbs themselves, not only their argv builders.
    guarded: list[Callable[..., object]] = [
        issue_create,
        issue_comment,
        issue_close,
        issue_reopen,
        issue_edit,
        label_add,
        label_remove,
        label_set,
        issue_link,
        issue_milestone_set,
        milestone_create,
        milestone_edit,
        milestone_close,
    ]
    for verb in guarded:
        parameters = inspect.signature(verb).parameters
        assert not ({"repo", "repository"} & set(parameters)), verb.__name__
