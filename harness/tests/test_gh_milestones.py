"""The milestone verbs: REST lifecycle, idempotent create, assignment.

Every test scripts the recording fake with the F6 REST shapes; the
clock and sleeper are injected; nothing touches the network.
"""

import json
from pathlib import Path

import pytest
from conftest import RecordingSleeper
from fixtures.capturing import CapturingRunner
from fixtures.gh_json import api_ok, milestone_rest_json, milestones_json

from harness.clock import Clock
from harness.gh.client import GhClient, GhPolicy, Transport
from harness.gh.milestones import (
    Milestone,
    MilestoneNotFound,
    issue_milestone_set,
    milestone_close,
    milestone_create,
    milestone_edit,
    milestone_list,
)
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


def test_milestone_list_parses_and_pages(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    page_one = [
        milestone_rest_json(number=8, title="pipeline-harness", open_issues=9),
        milestone_rest_json(number=3, title="v1.2.0", closed_issues=4),
        milestone_rest_json(number=5, title="v1.3.0"),
    ]
    page_two = [milestone_rest_json(number=11, title="v2.0.0", state="closed")]
    fake_runner._scripted = [
        api_ok(milestones_json(*page_one)),
        api_ok(milestones_json(*page_two)),
    ]
    client = _client(
        fake_runner, tmp_path, fake_clock, sleeper_recorder, policy=GhPolicy(per_page=3)
    )
    milestones = milestone_list(client, state="all")
    assert milestones == tuple(Milestone.from_rest_json(row) for row in page_one + page_two)
    assert len(fake_runner.calls) == 2
    for argv in fake_runner.calls:
        query = next(element for element in argv if element.startswith("repos/"))
        assert "per_page=3" in query
        assert "state=all" in query or "state=open" in query
    assert "page=1" in next(e for e in fake_runner.calls[0] if e.startswith("repos/"))
    assert "page=2" in next(e for e in fake_runner.calls[1] if e.startswith("repos/"))


def test_milestone_create_is_idempotent_by_title(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    created = milestone_rest_json(number=8, title="pipeline-harness")
    fake_runner._scripted = [
        api_ok(milestones_json()),  # first create: list has no match
        api_ok(json.dumps(created).encode()),  # the one POST
        api_ok(milestones_json(created)),  # second create: the list has it
    ]
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    first = milestone_create(client, "pipeline-harness")
    second = milestone_create(client, "pipeline-harness")
    assert first == Milestone.from_rest_json(created)
    assert second == Milestone.from_rest_json(created)
    posts = [
        argv
        for argv in fake_runner.calls
        if "--method" in argv and argv[argv.index("--method") + 1] == "POST"
    ]
    assert len(posts) == 1  # the fake counts one create for two calls
    assert len(fake_runner.calls) == 3  # list, POST, list


def test_milestone_create_title_match_is_exact_after_strip(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    existing = milestone_rest_json(number=8, title="pipeline-harness")
    fake_runner._scripted = [api_ok(milestones_json(existing))]
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    found = milestone_create(client, "  pipeline-harness  ")
    assert found.number == 8
    assert len(fake_runner.calls) == 1  # the resolution read; zero writes

    fresh = FakeRunner(
        [
            api_ok(milestones_json(existing)),
            api_ok(json.dumps(milestone_rest_json(number=12, title="Pipeline-Harness")).encode()),
        ]
    )
    client = _client(fresh, tmp_path, fake_clock, sleeper_recorder)
    created = milestone_create(client, "Pipeline-Harness")
    assert created.number == 12  # case-sensitive: a distinct milestone
    assert len(fresh.calls) == 2


def test_milestone_create_argv_is_repo_pinned_rest(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    capturing = CapturingRunner(
        [
            api_ok(milestones_json()),
            api_ok(json.dumps(milestone_rest_json(number=9, title="v2.0.0")).encode()),
        ]
    )
    client = _client(capturing, tmp_path, fake_clock, sleeper_recorder)
    milestone_create(client, "v2.0.0", description="the next minor", due_on="2027-03-01T00:00:00Z")
    post_argv = next(
        argv
        for argv in capturing.calls
        if "--method" in argv and argv[argv.index("--method") + 1] == "POST"
    )
    path = next(element for element in post_argv if element.startswith("repos/"))
    assert path == "repos/D4id4los/taskboard/milestones"
    assert capturing.request_payloads[0] == {
        "title": "v2.0.0",
        "description": "the next minor",
        "due_on": "2027-03-01T00:00:00Z",
    }


def test_milestone_edit_patches_typed_fields(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    capturing = CapturingRunner(
        [api_ok(json.dumps(milestone_rest_json(number=8, title="renamed")).encode())]
    )
    client = _client(capturing, tmp_path, fake_clock, sleeper_recorder)
    milestone = milestone_edit(client, 8, title="renamed")
    assert milestone.title == "renamed"
    patch_argv = capturing.calls[0]
    assert patch_argv[patch_argv.index("--method") + 1] == "PATCH"
    path = next(element for element in patch_argv if element.startswith("repos/"))
    assert path == "repos/D4id4los/taskboard/milestones/8"
    assert capturing.request_payloads[0] == {"title": "renamed"}


def test_milestone_close_patches_state_closed(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    capturing = CapturingRunner(
        [api_ok(json.dumps(milestone_rest_json(number=8, state="closed")).encode())]
    )
    client = _client(capturing, tmp_path, fake_clock, sleeper_recorder)
    milestone = milestone_close(client, 8)
    assert milestone.state == "closed"
    assert capturing.request_payloads[0] == {"state": "closed"}


def test_issue_milestone_set_produces_edit_milestone_argv(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    existing = milestone_rest_json(number=8, title="pipeline-harness")
    fake_runner._scripted = [
        api_ok(milestones_json(existing)),
        FakeResult(returncode=0, stdout=b""),
    ]
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    issue_milestone_set(client, 7, "pipeline-harness")
    assert fake_runner.calls[1] == [
        "gh",
        "issue",
        "edit",
        "7",
        "--repo",
        "D4id4los/taskboard",
        "--milestone",
        "pipeline-harness",
    ]


def test_issue_milestone_set_none_removes(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    fake_runner._scripted = [FakeResult(returncode=0, stdout=b"")]  # gh issue edit prints nothing
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    issue_milestone_set(client, 7, None)
    assert fake_runner.calls == [
        [
            "gh",
            "issue",
            "edit",
            "7",
            "--repo",
            "D4id4los/taskboard",
            "--remove-milestone",
        ]
    ]


def test_issue_milestone_set_unknown_title_refuses_with_zero_writes(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    fake_runner._scripted = [api_ok(milestones_json(milestone_rest_json(number=3, title="v1.2.0")))]
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    with pytest.raises(MilestoneNotFound) as raised:
        issue_milestone_set(client, 7, "no-such-milestone")
    assert raised.value.title == "no-such-milestone"
    assert len(fake_runner.calls) == 1  # the resolution read
    writes = [
        argv
        for argv in fake_runner.calls
        if "--method" in argv or (argv[:2] == ["gh", "issue"] and "edit" in argv)
    ]
    assert writes == []  # zero write calls
    events = show_events(tmp_path)
    assert [event.kind for event in events].count(EventKind.REFUSAL) == 1


def test_milestone_row_identity_is_required_loud() -> None:
    # Wire drift fails loudly at the parser (D2.15's law); it never
    # coerces to a silent number-0 milestone.
    with pytest.raises(Transport):
        Milestone.from_rest_json({"title": "no number"})
    with pytest.raises(Transport):
        Milestone.from_rest_json({"number": 8})
