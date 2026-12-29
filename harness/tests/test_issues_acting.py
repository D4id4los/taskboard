"""The acting wrappers: read-before-write on every acting verb of
chunk 2 (stage-1 plan B7, D3.14). The call order on the recording fake
is the pin; the pure guards still fire with zero gh calls."""

import json
import sqlite3
from datetime import UTC, datetime
from pathlib import Path

import pytest
from conftest import RecordingSleeper
from fixtures.capturing import CapturingRunner
from fixtures.gh_json import api_ok, cli_json, comments_json, issue_rest_json

from harness.clock import FrozenClock
from harness.gh.client import GhClient
from harness.gh.issues import issue_create
from harness.gh.labels import LabelSchemaViolation
from harness.issues.store import close_cached, label_set_cached
from harness.logstore import EventStore
from harness.runner import FakeResult

_FROZEN = datetime(2026, 1, 1, 12, 0, 0, tzinfo=UTC)
_CLOCK = FrozenClock(_FROZEN)


def _client(runner: CapturingRunner, tmp_path: Path, sleeper: RecordingSleeper) -> GhClient:
    return GhClient(runner=runner, clock=_CLOCK, sleeper=sleeper, store=EventStore(home=tmp_path))


def test_close_refreshes_target_before_anything(
    tmp_path: Path, tmp_store: sqlite3.Connection, sleeper_recorder: RecordingSleeper
) -> None:
    runner = CapturingRunner(
        [
            api_ok(json.dumps(issue_rest_json(number=7)).encode()),
            api_ok(comments_json()),  # refresh_target's page
            api_ok(comments_json()),  # the verb's own marker scan
            api_ok(json.dumps({"id": 9, "html_url": "https://x#c9"}).encode()),
            api_ok(json.dumps(issue_rest_json(number=7, state="closed")).encode()),
        ]
    )
    ref = close_cached(
        _client(runner, tmp_path, sleeper_recorder), tmp_store, 7, "the evidence", clock=_CLOCK
    )
    assert ref.id == 9
    # argv[0] is the issues/7 REST get, argv[1] the comments page, then
    # the verb's scan/post/patch (the acceptance's call-order pin).
    assert runner.calls[0][-1] == "repos/D4id4los/taskboard/issues/7"
    assert "comments?" in runner.calls[1][-1]
    assert "comments?" in runner.calls[2][-1]
    assert runner.calls[3][runner.calls[3].index("--method") + 1] == "POST"
    assert runner.calls[4][runner.calls[4].index("--method") + 1] == "PATCH"


def test_label_set_guard_runs_before_refresh(
    tmp_path: Path, tmp_store: sqlite3.Connection, sleeper_recorder: RecordingSleeper
) -> None:
    runner = CapturingRunner([])  # nothing scripted: any gh call would fail loudly
    with pytest.raises(LabelSchemaViolation):
        label_set_cached(
            _client(runner, tmp_path, sleeper_recorder),
            tmp_store,
            7,
            ("not-in-schema",),
            clock=_CLOCK,
        )
    assert runner.calls == []  # the pure guard first: zero gh calls


def test_create_is_exempt_from_refresh(
    tmp_path: Path, tmp_store: sqlite3.Connection, sleeper_recorder: RecordingSleeper
) -> None:
    runner = CapturingRunner(
        [
            FakeResult(returncode=0, stdout=cli_json()),  # the corpus read
            api_ok(json.dumps({"number": 5, "html_url": "https://x#5"}).encode()),
        ]
    )
    ref = issue_create(
        _client(runner, tmp_path, sleeper_recorder),
        title="t",
        body="b",
        labels=("backlog", "bug", "p2", "effort:low", "scope:existing"),
        confirm_not_duplicate=True,
    )
    assert ref.number == 5
    # The corpus read is the first call (chunk 2 pinned it); no leading get.
    assert "--json" in runner.calls[0]
    assert runner.calls[0][runner.calls[0].index("--json") + 1] == "number,title"
