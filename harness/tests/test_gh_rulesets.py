"""The ruleset required-contexts read (D11): the merge verb's required
checks come from the repository rulesets through the API (fact 21),
never hard-coded.

F-P7: list rows qualify by ``enforcement == "active"`` and
``target == "branch"`` (the ``state`` key is null in practice). F-P8:
contexts are the ``required_status_checks`` parameters' contexts. The
fixtures reproduce the measured wire shapes exactly.
"""

from pathlib import Path

import pytest
from conftest import RecordingSleeper
from fixtures.gh_json import api_ok, ruleset_detail_json, ruleset_list_json, ruleset_list_row

from harness.clock import Clock
from harness.gh.client import GhClient, Transport
from harness.gh.rulesets import required_contexts, ruleset_detail_argv
from harness.logstore import EventStore
from harness.runner import FakeRunner

#: F-P8's measured contexts, in wire order.
_MEASURED = (
    "Code Quality & Linting",
    "Security & License Audit",
    "Test Execution",
    "Code Coverage",
    "MSRV Check",
)


def _client(
    runner: FakeRunner, tmp_path: Path, clock: Clock, sleeper: RecordingSleeper
) -> GhClient:
    return GhClient(runner=runner, clock=clock, sleeper=sleeper, store=EventStore(home=tmp_path))


def test_required_contexts_from_active_branch_ruleset(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    fake_runner._scripted = [
        api_ok(ruleset_list_json(ruleset_list_row(ruleset_id=24679930))),
        api_ok(ruleset_detail_json(ruleset_id=24679930, contexts=list(_MEASURED))),
    ]
    contexts = required_contexts(_client(fake_runner, tmp_path, fake_clock, sleeper_recorder))
    assert contexts == _MEASURED
    assert fake_runner.calls[0] == [
        "gh",
        "api",
        "--include",
        "repos/D4id4los/taskboard/rulesets",
    ]
    assert fake_runner.calls[1] == ruleset_detail_argv(24679930)
    assert fake_runner.calls[1] == [
        "gh",
        "api",
        "--include",
        "repos/D4id4los/taskboard/rulesets/24679930",
    ]


def test_ruleset_union_dedupes_preserving_first_order(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    fake_runner._scripted = [
        api_ok(
            ruleset_list_json(
                ruleset_list_row(ruleset_id=1),
                ruleset_list_row(ruleset_id=2),
            )
        ),
        api_ok(ruleset_detail_json(ruleset_id=1, contexts=["A", "B"])),
        api_ok(ruleset_detail_json(ruleset_id=2, contexts=["B", "C"])),
    ]
    contexts = required_contexts(_client(fake_runner, tmp_path, fake_clock, sleeper_recorder))
    assert contexts == ("A", "B", "C")
    assert len(fake_runner.calls) == 3


def test_ruleset_list_skips_non_active_or_non_branch(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    fake_runner._scripted = [
        api_ok(
            ruleset_list_json(
                ruleset_list_row(ruleset_id=1, enforcement="disabled"),
                ruleset_list_row(ruleset_id=2, target="push"),
                ruleset_list_row(ruleset_id=3, enforcement="inactive"),
            )
        ),
    ]
    contexts = required_contexts(_client(fake_runner, tmp_path, fake_clock, sleeper_recorder))
    assert contexts == ()
    # Only the list read ran; no detail read for any non-qualifying row.
    assert len(fake_runner.calls) == 1


def test_no_qualifying_ruleset_yields_empty(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    fake_runner._scripted = [
        api_ok(ruleset_list_json()),
    ]
    contexts = required_contexts(_client(fake_runner, tmp_path, fake_clock, sleeper_recorder))
    assert contexts == ()


def test_ruleset_wire_drift_is_transport(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    fake_runner._scripted = [
        api_ok(ruleset_list_json(ruleset_list_row(ruleset_id=9))),
        api_ok(
            b'{"id": 9, "enforcement": "active", "target": "branch", '
            b'"rules": [{"type": "required_status_checks", "parameters": "drift"}]}'
        ),
    ]
    with pytest.raises(Transport):
        required_contexts(_client(fake_runner, tmp_path, fake_clock, sleeper_recorder))
