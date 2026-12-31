"""The out-of-scope filing step (stage-1 plan D7, Phase D).

``file_out_of_scope`` composes the GitHub layer (search-first via the
corpus carrier and ``rank_candidates``, then ``issue_create`` /
``issue_comment``) and records one NOTE run event per item. Every ``gh``
child is scripted — the intercepting runner refuses an unscripted
``gh`` child loudly — so "zero calls" and "search-then-create" are
observable argv facts, and the request payloads ride
``CapturingRunner``'s mid-flight capture (the write verbs unlink their
request files after the call). Typed assertions only.
"""

import json
import sqlite3
from datetime import UTC, datetime
from pathlib import Path

from conftest import RecordingSleeper
from fixtures.capturing import CapturingRunner
from fixtures.gh_json import api_ok, comments_json, failures, transport_failure
from fixtures.intercept import InterceptRunner

from harness.clock import Clock, FrozenClock
from harness.config import FILED_OUT_OF_SCOPE_LABELS
from harness.dispatch.filing import FiledComment, FiledNew, file_out_of_scope
from harness.dispatch.ledger import connect, migrate
from harness.dispatch.report_block import GateReport, OutOfScopeItem, StageReport
from harness.gh.client import GhClient, GhPolicy
from harness.gh.labels import LABEL_KINDS, validate_labels
from harness.logstore import EventKind, EventStore, show_events
from harness.runner import FakeResult

_NOW = datetime(2026, 12, 31, 12, 0, 0, tzinfo=UTC)
_ITEM = OutOfScopeItem(
    title="backlog: the fixture finding rides the hand-off block",
    body="The finding's body, written by the stage agent.",
)
_RUN_ID = "run-fixture-1"


def _report_with(*items: OutOfScopeItem) -> StageReport:
    return StageReport(
        v=1,
        chunk=9,
        stage=2,
        status="done",
        commits=("0123456789abcdef0123456789abcdef01234567",),
        gates=(GateReport(cmd="uv run pytest .", exit=0, passed=2, failed=0),),
        tests_added=2,
        goldens_touched=(),
        deviations=(),
        out_of_scope=items,
        blocker=None,
    )


def _ledger(tmp_path: Path) -> sqlite3.Connection:
    ledger = connect(tmp_path / "ledger.db")
    migrate(ledger)
    return ledger


def _file(
    client: GhClient,
    ledger: sqlite3.Connection,
    store: EventStore,
    report: StageReport,
    *,
    pr: int | None = None,
) -> tuple[FiledNew | FiledComment, ...]:
    clock: Clock = FrozenClock(_NOW)
    return file_out_of_scope(
        client,
        report=report,
        run_id=_RUN_ID,
        chunk=9,
        stage=2,
        pr=pr,
        ledger=ledger,
        store=store,
        clock=clock,
    )


def _filing_notes(store_home: Path) -> list[dict[str, object]]:
    return [
        dict(event.data)
        for event in show_events(store_home)
        if event.kind is EventKind.NOTE and event.data.get("verb") == "dispatch.filing"
    ]


def _corpus(rows: list[dict[str, object]]) -> FakeResult:
    return FakeResult(returncode=0, stdout=json.dumps(rows).encode())


def test_files_new_issue_with_full_label_set_when_no_hit(tmp_path: Path) -> None:
    store = EventStore(home=tmp_path / "home")
    runner = InterceptRunner()
    client = GhClient(
        runner=runner, clock=FrozenClock(_NOW), sleeper=RecordingSleeper(), store=store
    )
    # The corpus search finds nothing; the create POST succeeds. THREE
    # children: the filing step's own search, issue_create's internal
    # search-before-create, then the POST.
    runner.script(
        "gh",
        [
            _corpus([]),
            _corpus([]),
            api_ok(json.dumps({"number": 3001, "html_url": "https://x/i/3001"}).encode()),
        ],
    )
    outcomes = _file(client, _ledger(tmp_path), store, _report_with(_ITEM))
    assert len(outcomes) == 1
    outcome = outcomes[0]
    assert isinstance(outcome, FiledNew)
    assert outcome.issue.number == 3001
    assert outcome.item is _ITEM
    # Search-then-create: the corpus reads precede the POST, all on the
    # recording runner's argv list.
    gh_calls = [argv for argv in runner.calls if argv[0] == "gh"]
    assert len(gh_calls) == 3
    assert "list" in gh_calls[0] and "list" in gh_calls[1] and "POST" in gh_calls[2]
    notes = _filing_notes(store.home)
    assert len(notes) == 1
    assert notes[0]["outcome"] == "created"
    assert notes[0]["issue"] == 3001
    assert notes[0]["title"] == _ITEM.title


def test_the_create_request_carries_the_labels_and_provenance(tmp_path: Path) -> None:
    store = EventStore(home=tmp_path / "home")
    # CapturingRunner parses each --input file mid-flight (the write
    # verb unlinks it after the call).
    runner = CapturingRunner(
        [
            _corpus([]),  # the filing step's own search
            _corpus([]),  # issue_create's internal search-before-create
            api_ok(json.dumps({"number": 3001}).encode()),
        ]
    )
    client = GhClient(
        runner=runner, clock=FrozenClock(_NOW), sleeper=RecordingSleeper(), store=store
    )
    _file(client, _ledger(tmp_path), store, _report_with(_ITEM), pr=2445)
    assert len(runner.request_payloads) == 1
    payload = runner.request_payloads[0]
    assert payload["title"] == _ITEM.title
    assert payload["labels"] == sorted(FILED_OUT_OF_SCOPE_LABELS)
    assert _ITEM.body in str(payload["body"])
    assert f"run {_RUN_ID}" in str(payload["body"])
    assert "chunk 9, stage 2, PR 2445" in str(payload["body"])


def test_comments_on_search_hit_instead_of_creating(tmp_path: Path) -> None:
    store = EventStore(home=tmp_path / "home")
    runner = InterceptRunner()
    client = GhClient(
        runner=runner, clock=FrozenClock(_NOW), sleeper=RecordingSleeper(), store=store
    )
    # The corpus already carries the same-title issue (similarity 1.0);
    # only the comment path is scripted — a create would run the script
    # dry and fail loudly.
    runner.script(
        "gh",
        [
            _corpus([{"number": 2442, "title": _ITEM.title}]),
            api_ok(comments_json()),  # the marker scan: no comments yet
            api_ok(json.dumps({"id": 501, "html_url": "https://x/c/501"}).encode()),
        ],
    )
    outcomes = _file(client, _ledger(tmp_path), store, _report_with(_ITEM))
    assert len(outcomes) == 1
    outcome = outcomes[0]
    assert isinstance(outcome, FiledComment)
    assert outcome.issue == 2442
    assert outcome.comment.id == 501
    gh_calls = [argv for argv in runner.calls if argv[0] == "gh"]
    assert len(gh_calls) == 3  # corpus read, marker scan, comment POST
    notes = _filing_notes(store.home)
    assert len(notes) == 1
    assert notes[0]["outcome"] == "commented"
    assert notes[0]["issue"] == 2442


def test_search_first_makes_resume_idempotent(tmp_path: Path) -> None:
    # The re-run path: the corpus contains the issue filed by the first
    # pass (similarity 1.0), so the replay files a comment on it and
    # never creates a duplicate.
    store = EventStore(home=tmp_path / "home")
    runner = InterceptRunner()
    client = GhClient(
        runner=runner, clock=FrozenClock(_NOW), sleeper=RecordingSleeper(), store=store
    )
    runner.script(
        "gh",
        [
            _corpus([{"number": 3001, "title": _ITEM.title}]),
            api_ok(comments_json("an unrelated earlier comment")),
            api_ok(json.dumps({"id": 502, "html_url": "https://x/c/502"}).encode()),
        ],
    )
    outcomes = _file(client, _ledger(tmp_path), store, _report_with(_ITEM))
    assert len(outcomes) == 1
    assert isinstance(outcomes[0], FiledComment)
    assert outcomes[0].issue == 3001


def test_empty_out_of_scope_makes_zero_calls(tmp_path: Path) -> None:
    store = EventStore(home=tmp_path / "home")
    runner = InterceptRunner()
    client = GhClient(
        runner=runner, clock=FrozenClock(_NOW), sleeper=RecordingSleeper(), store=store
    )
    outcomes = _file(client, _ledger(tmp_path), store, _report_with())
    assert outcomes == ()
    # Zero gh children anywhere on the recording runner, zero notes.
    assert [argv for argv in runner.calls if argv[0] == "gh"] == []
    assert _filing_notes(store.home) == []


def test_filing_failure_is_a_note_never_an_exception(tmp_path: Path) -> None:
    store = EventStore(home=tmp_path / "home")
    runner = InterceptRunner()
    client = GhClient(
        runner=runner, clock=FrozenClock(_NOW), sleeper=RecordingSleeper(), store=store
    )
    # The corpus read fails through the whole bounded-retry budget (F3),
    # then Transport is the typed failure the NOTE records.
    runner.script("gh", failures(GhPolicy().max_attempts, transport_failure))
    outcomes = _file(client, _ledger(tmp_path), store, _report_with(_ITEM))
    assert outcomes == ()  # no typed outcome, and no exception out
    notes = _filing_notes(store.home)
    assert len(notes) == 1
    assert notes[0]["outcome"] == "failed"
    assert notes[0]["error"] == "Transport"


def test_filed_labels_satisfy_the_schema() -> None:
    # The D7 drift pin: the constant set is valid against LABEL_KINDS —
    # exactly one label of each required kind, no unknown labels.
    assert validate_labels(FILED_OUT_OF_SCOPE_LABELS) == []
    present = frozenset(FILED_OUT_OF_SCOPE_LABELS)
    for kind, kind_labels in LABEL_KINDS.items():
        assert len(present & kind_labels) == 1, f"kind {kind} not covered exactly once"
