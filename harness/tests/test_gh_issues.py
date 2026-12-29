"""The issue verbs: typed reads, guarded writes, markers, similarity.

Part 1 (T-3.1-3.6) covers the reads; part 2 (T-3.7-3.23) the guarded
writes. Every test scripts the recording fake with canned shapes; the
clock and sleeper are injected; nothing touches the network.
"""

import json
from collections.abc import Callable
from pathlib import Path

import pytest
from conftest import RecordingSleeper
from fixtures.capturing import CapturingRunner
from fixtures.gh_json import (
    api_error,
    api_ok,
    cli_json,
    comments_json,
    issue_cli_json,
    issue_rest_json,
    transport_failure,
)
from hypothesis import given
from hypothesis import strategies as st

from harness.clock import Clock
from harness.errors import Tooling, Usage
from harness.gh.client import GhClient, GhPolicy, HttpError, Transport, marker_key
from harness.gh.issues import (
    CommentRef,
    DuplicateCandidate,
    Issue,
    IssueRef,
    Label,
    PossibleDuplicate,
    issue_close,
    issue_comment,
    issue_create,
    issue_edit,
    issue_get,
    issue_link,
    issue_list,
    issue_reopen,
    issue_search,
    issues_labels_scan,
    label_add,
    label_list,
    label_remove,
    label_set,
    rank_candidates,
    title_similarity,
)
from harness.gh.labels import LabelSchemaViolation, MissingKind, UnknownLabel
from harness.logstore import EventKind, EventStore, show_events
from harness.runner import FakeResult, FakeRunner


def _client(
    runner: FakeRunner,
    tmp_path: Path,
    clock: Clock,
    sleeper: RecordingSleeper,
    policy: GhPolicy | None = None,
) -> GhClient:
    return GhClient(
        runner=runner,
        clock=clock,
        sleeper=sleeper,
        store=EventStore(home=tmp_path),
        policy=policy if policy is not None else GhPolicy(),
    )


def _cli_result(payload: list[dict[str, object]]) -> FakeResult:
    return FakeResult(returncode=0, stdout=cli_json(*payload))


def test_issue_list_returns_typed_issues(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    rows = [
        issue_cli_json(number=101, title="first", labels=["bug", "p2"], milestone="v1.2.0"),
        issue_cli_json(
            number=102, title="second", state="CLOSED", closed_at="2026-03-01T00:00:00Z"
        ),
    ]
    fake_runner._scripted = [_cli_result(rows)]
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    issues = issue_list(client, state="open", limit=50)
    assert issues == (
        Issue(
            number=101,
            title="first",
            state="OPEN",
            created_at="2026-01-01T00:00:00Z",
            updated_at="2026-01-02T00:00:00Z",
            labels=("bug", "p2"),
            milestone="v1.2.0",
        ),
        Issue(
            number=102,
            title="second",
            state="CLOSED",
            created_at="2026-01-01T00:00:00Z",
            updated_at="2026-01-02T00:00:00Z",
            closed_at="2026-03-01T00:00:00Z",
        ),
    )
    # The carrier and its field set are pinned structurally (D2.1).
    argv = fake_runner.calls[0]
    assert argv[:5] == ["gh", "issue", "list", "--repo", "D4id4los/taskboard"]
    assert "--state" in argv and "open" in argv
    assert "--limit" in argv and "50" in argv
    assert "number,title,state,createdAt,updatedAt,closedAt,labels,milestone" in argv


def test_issue_list_failure_after_retries_is_transport(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    fake_runner._scripted = [transport_failure()] * 5
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    with pytest.raises(Transport):
        issue_list(client)
    assert len(fake_runner.calls) == 5
    assert sleeper_recorder.requested == [2.0, 4.0, 8.0, 16.0]


def test_issue_search_returns_typed_issues(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    fake_runner._scripted = [
        _cli_result(
            [
                {
                    "number": 7,
                    "title": "searched",
                    "state": "OPEN",
                    "updatedAt": "2026-01-03T00:00:00Z",
                },
                {
                    "number": 9,
                    "title": "other",
                    "state": "CLOSED",
                    "updatedAt": "2026-01-04T00:00:00Z",
                },
            ]
        )
    ]
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    issues = issue_search(client, "searched", limit=10)
    assert issues == (
        Issue(number=7, title="searched", state="OPEN", updated_at="2026-01-03T00:00:00Z"),
        Issue(number=9, title="other", state="CLOSED", updated_at="2026-01-04T00:00:00Z"),
    )
    argv = fake_runner.calls[0]
    assert argv[:5] == ["gh", "search", "issues", "--repo", "D4id4los/taskboard"]
    assert "searched" in argv
    assert "number,title,state,updatedAt" in argv


def test_issue_get_rest_returns_typed_issue(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    row = issue_rest_json(
        number=42,
        title="rest issue",
        body="the body",
        labels=["bug"],
        milestone="v2.0.0",
        state_reason="completed",
        closed_at="2026-04-01T00:00:00Z",
    )
    fake_runner._scripted = [api_ok(json.dumps(row).encode())]
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    issue = issue_get(client, 42)
    assert issue == Issue(
        number=42,
        title="rest issue",
        state="open",
        created_at="2026-01-01T00:00:00Z",
        updated_at="2026-01-02T00:00:00Z",
        closed_at="2026-04-01T00:00:00Z",
        labels=("bug",),
        milestone="v2.0.0",
        body="the body",
        state_reason="completed",
        url="https://github.com/D4id4los/taskboard/issues/42",
    )
    assert fake_runner.calls[0][:4] == [
        "gh",
        "api",
        "--include",
        "repos/D4id4los/taskboard/issues/42",
    ]


def test_issue_get_404_is_typed_and_not_retried(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    fake_runner._scripted = [api_error(404)]
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    with pytest.raises(HttpError) as raised:
        issue_get(client, 40404)
    assert raised.value.status == 404
    assert len(fake_runner.calls) == 1
    assert sleeper_recorder.requested == []


def test_label_list_returns_typed_labels(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    fake_runner._scripted = [
        _cli_result([{"name": "bug", "color": "d73a4a", "description": None, "isDefault": False}])
    ]
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    labels = label_list(client)
    assert labels == (Label(name="bug", color="d73a4a", description=None, is_default=False),)
    argv = fake_runner.calls[0]
    assert argv[:5] == ["gh", "label", "list", "--repo", "D4id4los/taskboard"]


def test_labels_scan_corpus_cap_is_typed_tooling(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    rows = [issue_cli_json(number=n, title=f"t{n}") for n in range(2)]
    fake_runner._scripted = [_cli_result(rows)]
    client = _client(
        fake_runner, tmp_path, fake_clock, sleeper_recorder, policy=GhPolicy(corpus_limit=2)
    )
    with pytest.raises(Tooling):
        issues_labels_scan(client)
    assert len(fake_runner.calls) == 1  # the corpus read; never a silent partial green


# --- Part 2 (T-3.7-3.23): guarded writes, markers, similarity ---

_CORPUS = [
    {"number": 101, "title": "backlog: log rotation for the harness home"},
    {"number": 102, "title": "backlog: log retention for the harness home"},
]


def _path_of(argv: list[str]) -> str:
    """The REST path element of an api argv (after any --method flag)."""
    return next(element for element in argv if element.startswith("repos/"))


def _write_argvs(runner: FakeRunner) -> list[list[str]]:
    """The recorded argvs that mutate GitHub state (POST/PATCH/PUT api
    calls and ``gh issue edit``)."""
    writes: list[list[str]] = []
    for argv in runner.calls:
        is_api_write = "--method" in argv and argv[argv.index("--method") + 1] in {
            "POST",
            "PATCH",
            "PUT",
        }
        is_issue_edit = argv[:2] == ["gh", "issue"] and "edit" in argv
        if is_api_write or is_issue_edit:
            writes.append(argv)
    return writes


def test_issue_create_refuses_on_similar_open_title(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    fake_runner._scripted = [_cli_result(_CORPUS)]
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    with pytest.raises(PossibleDuplicate) as raised:
        issue_create(
            client,
            title="backlog: log rotation in the harness home",
            body="body text",
            labels=("backlog", "bug", "p2", "effort:low", "scope:existing"),
        )
    # Computed expectations per D2.5's metric (Jaccard, no stop words):
    # 101 differs in one token (6/8); 102 differs in two (5/9). The
    # stage-1 plan's 0.625 for 102 was an arithmetic slip (union is 9
    # tokens, not 8); both stay above the 0.5 threshold in the same order.
    assert raised.value.candidates == (
        DuplicateCandidate(101, "backlog: log rotation for the harness home", 0.75),
        DuplicateCandidate(102, "backlog: log retention for the harness home", 5 / 9),
    )
    assert len(fake_runner.calls) == 1  # the corpus read only; zero writes
    events = show_events(tmp_path)
    assert [event.kind for event in events].count(EventKind.REFUSAL) == 1


def test_issue_create_below_threshold_creates(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    capturing = CapturingRunner(
        [
            _cli_result(_CORPUS),
            api_ok(json.dumps({"number": 555, "html_url": "https://x/555"}).encode()),
        ]
    )
    client = _client(capturing, tmp_path, fake_clock, sleeper_recorder)
    ref = issue_create(
        client,
        title="a wholly unrelated title",
        body="the proposed change",
        labels=("backlog", "bug", "p2", "effort:low", "scope:existing"),
    )
    assert ref == IssueRef(number=555, url="https://x/555")
    assert len(capturing.calls) == 2
    assert len(_write_argvs(capturing)) == 1
    post_argv = _write_argvs(capturing)[0]
    assert "--method" in post_argv and "POST" in post_argv
    assert "repos/D4id4los/taskboard/issues" in post_argv
    payload = capturing.request_payloads[0]
    assert payload["title"] == "a wholly unrelated title"
    labels = payload["labels"]
    assert isinstance(labels, list)
    assert set(labels) == {"backlog", "bug", "p2", "effort:low", "scope:existing"}


def test_issue_create_request_file_carries_marker_first_line(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    # T-3.8/T-3.10: the request file the client wrote under <home>/tmp
    # (read mid-flight, D2.19) has the marker as line 1 and the injected
    # values present.
    capturing = CapturingRunner(
        [_cli_result(_CORPUS), api_ok(json.dumps({"number": 1, "html_url": None}).encode())]
    )
    client = _client(capturing, tmp_path, fake_clock, sleeper_recorder)
    title = "a wholly unrelated title"
    body = "the proposed change"
    labels = ("backlog", "bug", "p2", "effort:low", "scope:existing")
    issue_create(client, title=title, body=body, labels=labels)
    payload = capturing.request_payloads[0]
    expected_key = marker_key(
        "issue_create", None, {"title": title, "body": body, "labels": sorted(labels)}
    )
    first_line = str(payload["body"]).split("\n", 1)[0]
    assert first_line == f"<!-- harness:{expected_key} -->"
    assert body in str(payload["body"])


def test_issue_create_confirmed_proceeds(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    fake_runner._scripted = [
        _cli_result(_CORPUS),
        api_ok(json.dumps({"number": 556, "html_url": "https://x/556"}).encode()),
    ]
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    ref = issue_create(
        client,
        title="backlog: log rotation in the harness home",
        body="body text",
        labels=("backlog", "bug", "p2", "effort:low", "scope:existing"),
        confirm_not_duplicate=True,
    )
    assert ref == IssueRef(number=556, url="https://x/556")
    assert len(_write_argvs(fake_runner)) == 1


def test_issue_create_refuses_incomplete_label_set_with_zero_calls(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    with pytest.raises(LabelSchemaViolation) as raised:
        issue_create(client, title="t", body="b", labels=("bug", "p2"))
    violations = raised.value.violations
    assert MissingKind("queue") in violations
    assert MissingKind("effort") in violations
    assert MissingKind("scope") in violations
    assert fake_runner.calls == []  # the validator ran before ANY gh call
    events = show_events(tmp_path)
    assert [event.kind for event in events].count(EventKind.REFUSAL) == 1


def test_issue_create_corpus_cap_is_typed_tooling(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    rows = [{"number": n, "title": f"t{n}"} for n in range(1000)]
    fake_runner._scripted = [_cli_result(rows)]
    policy = GhPolicy(corpus_limit=1000)
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder, policy=policy)
    with pytest.raises(Tooling):
        issue_create(
            client,
            title="t",
            body="b",
            labels=("backlog", "bug", "p2", "effort:low", "scope:existing"),
        )
    assert len(fake_runner.calls) == 1  # the corpus read; no write


def test_issue_close_posts_evidence_before_closing(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    capturing = CapturingRunner(
        [
            api_ok(comments_json()),
            api_ok(json.dumps({"id": 9, "html_url": "https://x#c9"}).encode()),
            api_ok(json.dumps(issue_rest_json(number=7, state="closed")).encode()),
        ]
    )
    client = _client(capturing, tmp_path, fake_clock, sleeper_recorder)
    ref = issue_close(client, 7, "the evidence note")
    assert ref == CommentRef(id=9, url="https://x#c9")
    assert len(capturing.calls) == 3
    get_argv, post_argv, patch_argv = capturing.calls
    assert get_argv[0:2] == ["gh", "api"] and "comments?" in _path_of(get_argv)
    assert post_argv[post_argv.index("--method") + 1] == "POST"
    assert patch_argv[patch_argv.index("--method") + 1] == "PATCH"
    assert _path_of(patch_argv) == "repos/D4id4los/taskboard/issues/7"
    evidence_payload = capturing.request_payloads[0]
    close_payload = capturing.request_payloads[1]
    expected_key = marker_key("issue_close", 7, {"evidence": "the evidence note"})
    assert str(evidence_payload["body"]).startswith(f"<!-- harness:{expected_key} -->")
    assert "the evidence note" in str(evidence_payload["body"])
    assert close_payload == {"state": "closed", "state_reason": "completed"}


def test_issue_close_replay_is_noop(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    key = marker_key("issue_close", 7, {"evidence": "the evidence note"})
    marked = comments_json(f"<!-- harness:{key} -->\n\nthe evidence note", start_id=41)
    fake_runner._scripted = [api_ok(marked)]
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    ref = issue_close(client, 7, "the evidence note")
    assert ref == CommentRef(id=41, url="https://github.com/D4id4los/taskboard/issues/1#comment-41")
    assert len(fake_runner.calls) == 1  # the scan read
    assert _write_argvs(fake_runner) == []


def test_issue_reopen_refuses_without_new_information(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    with pytest.raises(Usage):
        issue_reopen(client, 7, "")
    with pytest.raises(Usage):
        issue_reopen(client, 7, "   ")
    assert fake_runner.calls == []


def test_issue_reopen_posts_information_then_reopens(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    capturing = CapturingRunner(
        [
            api_ok(comments_json()),
            api_ok(json.dumps({"id": 12, "html_url": "https://x#c12"}).encode()),
            api_ok(json.dumps(issue_rest_json(number=7, state="open")).encode()),
        ]
    )
    client = _client(capturing, tmp_path, fake_clock, sleeper_recorder)
    ref = issue_reopen(client, 7, "upstream fixed the API")
    assert ref == CommentRef(id=12, url="https://x#c12")
    assert len(capturing.calls) == 3
    _, post_argv, patch_argv = capturing.calls
    assert post_argv[post_argv.index("--method") + 1] == "POST"
    assert patch_argv[patch_argv.index("--method") + 1] == "PATCH"
    info_payload = capturing.request_payloads[0]
    reopen_payload = capturing.request_payloads[1]
    expected_key = marker_key("issue_reopen", 7, {"new_information": "upstream fixed the API"})
    assert str(info_payload["body"]).startswith(f"<!-- harness:{expected_key} -->")
    assert reopen_payload == {"state": "open"}


def test_issue_comment_posts_marked_body(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    capturing = CapturingRunner(
        [
            api_ok(comments_json()),
            api_ok(json.dumps({"id": 5, "html_url": "https://x#c5"}).encode()),
        ]
    )
    client = _client(capturing, tmp_path, fake_clock, sleeper_recorder)
    ref = issue_comment(client, 3, "a note")
    assert ref == CommentRef(id=5, url="https://x#c5")
    assert len(capturing.calls) == 2
    payload = capturing.request_payloads[0]
    expected_key = marker_key("issue_comment", 3, {"body": "a note"})
    assert str(payload["body"]).startswith(f"<!-- harness:{expected_key} -->")
    assert "a note" in str(payload["body"])
    assert set(payload) == {"body"}


def test_issue_comment_replay_is_noop(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    key = marker_key("issue_comment", 3, {"body": "a note"})
    fake_runner._scripted = [api_ok(comments_json(f"<!-- harness:{key} -->\n\na note", start_id=6))]
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    ref = issue_comment(client, 3, "a note")
    assert ref.id == 6
    assert len(fake_runner.calls) == 1
    assert _write_argvs(fake_runner) == []


def test_issue_edit_title_only_patches_title(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    capturing = CapturingRunner([api_ok(json.dumps(issue_rest_json(number=7)).encode())])
    client = _client(capturing, tmp_path, fake_clock, sleeper_recorder)
    issue = issue_edit(client, 7, title="the new title")
    assert issue.number == 7
    assert len(capturing.calls) == 1  # the PATCH; no scan read for a title edit
    payload = capturing.request_payloads[0]
    assert payload == {"title": "the new title"}


def test_issue_edit_body_replay_is_noop(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    key = marker_key("issue_edit", 7, {"body": "the new body"})
    row = issue_rest_json(number=7, body=f"<!-- harness:{key} -->\n\nthe new body")
    fake_runner._scripted = [api_ok(json.dumps(row).encode())]
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    issue = issue_edit(client, 7, body="the new body")
    assert issue.number == 7
    assert len(fake_runner.calls) == 1  # the issue_get scan read
    assert _write_argvs(fake_runner) == []


def test_label_writes_compute_the_absolute_set(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    # Schema-valid transitions only: the computed target must still
    # carry exactly one label of each kind, so add/remove exercise the
    # optional-label lane and set replaces wholesale.
    current = ["backlog", "bug", "p2", "effort:low", "scope:existing", "watchlist"]
    cases = [
        (
            label_add,
            ["under-watch"],
            ["backlog", "bug", "effort:low", "p2", "scope:existing", "under-watch", "watchlist"],
        ),
        (label_remove, ["watchlist"], ["backlog", "bug", "effort:low", "p2", "scope:existing"]),
        (
            label_set,
            ["backlog", "ui", "p3", "effort:medium", "scope:new"],
            # The PUT payload is the sorted absolute target (production law).
            ["backlog", "effort:medium", "p3", "scope:new", "ui"],
        ),
    ]
    for verb, delta, expected_target in cases:
        label_rows = [{"id": 1, "name": name} for name in expected_target]
        put_response = api_ok(json.dumps(label_rows).encode())
        # add/remove read the current labels first; set validates the
        # given set and PUTs directly (one call total).
        script = (
            [api_ok(json.dumps(issue_rest_json(number=7, labels=current)).encode()), put_response]
            if verb is not label_set
            else [put_response]
        )
        capturing = CapturingRunner(script)
        client = _client(capturing, tmp_path, fake_clock, sleeper_recorder)
        verb(client, 7, delta)
        put_argv = _write_argvs(capturing)[0]
        assert put_argv[put_argv.index("--method") + 1] == "PUT"
        assert _path_of(put_argv) == "repos/D4id4los/taskboard/issues/7/labels"
        assert capturing.request_payloads[0] == {"labels": expected_target}


@pytest.mark.parametrize("verb", [label_add, label_remove, label_set])
def test_label_write_refuses_on_violation_with_zero_calls(
    verb: Callable[[GhClient, int, list[str]], object],
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    with pytest.raises(LabelSchemaViolation) as raised:
        verb(client, 7, ["typo-not-in-schema"])
    violations = raised.value.violations
    assert UnknownLabel("typo-not-in-schema") in violations
    assert fake_runner.calls == []  # the validator ran before ANY gh call
    events = show_events(tmp_path)
    assert [event.kind for event in events].count(EventKind.REFUSAL) == 1


def test_issue_link_posts_structured_line(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    capturing = CapturingRunner(
        [
            api_ok(comments_json()),
            api_ok(json.dumps({"id": 8, "html_url": "https://x#c8"}).encode()),
        ]
    )
    client = _client(capturing, tmp_path, fake_clock, sleeper_recorder)
    ref = issue_link(client, 3, 7, kind="blocked-by")
    assert ref == CommentRef(id=8, url="https://x#c8")
    post_argv = _write_argvs(capturing)[0]
    assert _path_of(post_argv) == "repos/D4id4los/taskboard/issues/3/comments"
    payload = capturing.request_payloads[0]
    assert "Blocked by: #7" in str(payload["body"])


def test_issue_link_kind_is_closed_enum(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    with pytest.raises(Usage):
        issue_link(client, 3, 7, kind="blocks-on")
    assert fake_runner.calls == []


@given(
    st.lists(
        st.tuples(st.integers(min_value=1), st.text(min_size=1)),
        min_size=0,
        max_size=20,
        unique_by=lambda row: row[0],
    ),
    st.text(min_size=1),
)
def test_similarity_is_symmetric_bounded_and_orders_candidates(
    corpus: list[tuple[int, str]], proposed: str
) -> None:
    # Bounded, symmetric, identical-after-normalization is 1.0.
    assert 0.0 <= title_similarity(proposed, proposed) <= 1.0
    assert title_similarity("alpha beta", "beta alpha") == title_similarity(
        "beta alpha", "alpha beta"
    )
    assert title_similarity("alpha beta gamma", "alpha beta gamma") == 1.0
    # The candidate order is a total order independent of corpus order.
    forward = rank_candidates(proposed, corpus, threshold=0.0)
    shuffled = rank_candidates(proposed, list(reversed(corpus)), threshold=0.0)
    assert forward == shuffled
    keys = [(-c.similarity, c.number) for c in forward]
    assert keys == sorted(keys)
