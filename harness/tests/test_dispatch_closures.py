"""The close-keyword grammar and the at-merge closure loop
(stage-1 plan §11, §13 phase G; design §13, D17/D18).

The grammar tests are a pure-function table; the loop test observes
the call order through the scripted fake gh: the body read first, then
per number the marker scan, the evidence comment's POST, and the close
PATCH — the POST precedes the PATCH (chunk 2's guarded verb).
"""

import json
from datetime import UTC, datetime
from pathlib import Path

from conftest import RecordingSleeper
from fixtures.capturing import CapturingRunner
from fixtures.gh_json import api_ok

from harness.clock import FrozenClock
from harness.dispatch.closures import (
    close_numbers_of,
    evidence_comment,
    run_closures,
)
from harness.gh.client import GhClient
from harness.logstore import EventStore
from harness.runner import FakeResult

_NOW = FrozenClock(datetime(2026, 12, 30, 12, 0, 0, tzinfo=UTC))


def test_grammar_matches_close_fix_resolve_forms() -> None:
    body = "\n".join(
        [
            "Closes #1",
            "Fixes #2",
            "fixes #3",
            "Resolved #4",
            "close #5",
            "also resolves #6 and closes #6 again on one line",
        ]
    )
    assert close_numbers_of(body) == (1, 2, 3, 4, 5, 6)
    # None of these spellings matches: a bare reference, a keyword
    # without a number, or a word that merely embeds a keyword
    # (word boundaries are required on both sides).
    for negative in (
        "references #7 alone",
        "closes #x",
        "the closure #8 mechanism",
        "fixed # nothing",
        "prefixes #9",
        "refixes #10",
        "Recloses #11",
        "unrelated prose",
    ):
        assert close_numbers_of(negative) == (), negative


def test_duplicate_numbers_close_once() -> None:
    body = "Closes #2390\n\nThis also fixes #2390 and closes #2390."
    assert close_numbers_of(body) == (2390,)


def test_evidence_comment_names_the_merge_facts() -> None:
    text = evidence_comment(
        pr=2390,
        pr_url="https://github.com/D4id4los/taskboard/pull/2390",
        merge_sha="abc123",
        run_id="run1",
    )
    assert "#2390" in text
    assert "abc123" in text
    assert "run1" in text


def test_closures_comment_precedes_close(tmp_path: Path) -> None:
    # Call order through the fake: the body read (plain CLI --json),
    # then per number the marker scan (empty page), the comment POST,
    # the close PATCH.
    runner = CapturingRunner(
        [
            FakeResult(returncode=0, stdout=json.dumps({"body": "Closes #2390"}).encode()),
            api_ok(b"[]"),  # comments page scan: no marker yet
            api_ok(b'{"id": 501, "html_url": "https://x/c/501"}'),  # POST comment
            api_ok(b"{}"),  # PATCH close
        ]
    )
    client = GhClient(
        runner=runner,
        clock=_NOW,
        sleeper=RecordingSleeper(),
        store=EventStore(home=tmp_path),
    )
    outcomes = run_closures(
        client,
        pr=2390,
        pr_url="https://github.com/D4id4los/taskboard/pull/2390",
        merge_sha="abc123",
        run_id="run1",
    )
    assert outcomes[0].number == 2390
    assert outcomes[0].comment_id == 501
    # The evidence comment's POST precedes the close PATCH on the
    # recorded argv order.
    calls = runner.calls
    post_index = next(i for i, argv in enumerate(calls) if "POST" in argv)
    patch_index = next(i for i, argv in enumerate(calls) if "PATCH" in argv)
    assert post_index < patch_index
    # The evidence comment's payload names the PR, its URL, the merge
    # sha and the run (the request file the fake parsed mid-flight).
    payload = runner.request_payloads[0]
    evidence = str(payload["body"])
    assert "#2390" in evidence
    assert "abc123" in evidence
    assert "run1" in evidence
