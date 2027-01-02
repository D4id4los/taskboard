"""The pr-watch.sh wrappers: parser, exit mapping, wait, rebase (§6.1).

The "fake ``pr-watch.sh``" is the recording runner scripted with canned
exit codes and canned ``--json`` documents (F-P2 via
``fixtures/pr_watch_json.py``) — the real script never executes in the
suite. Every test is a pure function over the injected seams; typed
assertions only; the log store lives under ``tmp_path``.
"""

import json
from pathlib import Path

import pytest
from conftest import RecordingSleeper
from fixtures.pr_watch_json import check_row, excerpt_row, status_document

from harness.clock import Clock
from harness.config import script_path
from harness.errors import Tooling, Usage
from harness.gh.client import GhPolicy, Transport
from harness.logstore import EventKind, EventStore, show_events
from harness.pr.watch import (
    BehindOrDirty,
    CheckRow,
    FailedExcerpt,
    Failing,
    Green,
    PendingTimeout,
    PrClosed,
    PrStatus,
    RebaseConflict,
    Rebased,
    StatusCounts,
    StatusResult,
    pr_rebase,
    pr_status,
    pr_wait,
    rebase_argv,
    status_child_argv,
    wait_child_argv,
)
from harness.runner import FakeResult, FakeRunner

_ACTIONS_URL = "https://github.com/D4id4los/taskboard/actions/runs/77/job/1234"


def _store(tmp_path: Path) -> EventStore:
    return EventStore(home=tmp_path)


def _script_child(
    runner: FakeRunner, *, returncode: int, document: bytes = b"", stderr: bytes = b""
) -> Path:
    """Script the checkout probe and the ``bash <script>`` child, then
    resolve the script path through the same fake — the acceptance's
    exit-mapping fixture, so every call in ``runner.calls`` is
    inspectable."""
    runner._scripted.append(FakeResult(returncode=0, stdout=b"/wt\n"))
    runner._scripted.append(FakeResult(returncode=returncode, stdout=document, stderr=stderr))
    return script_path(runner, "pr-watch.sh")


def test_status_parses_the_script_document(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    path = _script_child(
        fake_runner,
        returncode=1,
        document=status_document(
            pr="5",
            state="OPEN",
            merge_state_status="BLOCKED",
            head_ref_name="feat/x",
            head_ref_oid="b" * 40,
            checks=(
                check_row(
                    check_class="FAIL",
                    name="CI Test",
                    duration_seconds=312,
                    url=_ACTIONS_URL,
                ),
                check_row(check_class="FAIL", name="SonarCloud"),
                check_row(check_class="PENDING", name="Code Coverage"),
                check_row(
                    check_class="PASS",
                    name="Code Quality & Linting",
                    duration_seconds=42,
                    url="https://example.com/lint",
                ),
                check_row(check_class="PASS", name="MSRV Check", duration_seconds=7),
                check_row(check_class="SKIP", name="optional", duration_seconds=1),
            ),
            failed_excerpts=(
                excerpt_row(name="CI Test", excerpt="error: test blew up"),
                excerpt_row(name="SonarCloud", excerpt="(no GitHub Actions link)"),
            ),
        ),
    )
    result = pr_status(
        fake_runner, path, 5, store=_store(tmp_path), clock=fake_clock, sleeper=sleeper_recorder
    )
    assert result.exit_code == 1
    assert result.status == PrStatus(
        pr=5,
        state="OPEN",
        merge_state_status="BLOCKED",
        behind=False,
        head_ref_name="feat/x",
        base_ref_name="main",
        head_ref_oid="b" * 40,
        counts=StatusCounts(passed=2, failed=2, pending=1, skipped=1),
        checks=(
            CheckRow(
                name="CI Test",
                check_class="FAIL",
                duration_seconds=312,
                url=_ACTIONS_URL,
            ),
            CheckRow(name="SonarCloud", check_class="FAIL", duration_seconds=None, url=None),
            CheckRow(name="Code Coverage", check_class="PENDING", duration_seconds=None, url=None),
            CheckRow(
                name="Code Quality & Linting",
                check_class="PASS",
                duration_seconds=42,
                url="https://example.com/lint",
            ),
            CheckRow(name="MSRV Check", check_class="PASS", duration_seconds=7, url=None),
            CheckRow(name="optional", check_class="SKIP", duration_seconds=1, url=None),
        ),
        failed_excerpts=(
            FailedExcerpt(name="CI Test", excerpt="error: test blew up"),
            FailedExcerpt(name="SonarCloud", excerpt="(no GitHub Actions link)"),
        ),
    )


def test_status_pr_string_field_parses_digits_only(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    path = _script_child(fake_runner, returncode=0, document=status_document(pr="x5"))
    with pytest.raises(Transport):
        pr_status(
            fake_runner, path, 5, store=_store(tmp_path), clock=fake_clock, sleeper=sleeper_recorder
        )


def test_status_wire_drift_fails_loud(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    document = status_document()
    drifted = document.replace(b'"headRefOid"', b'"headOid"')
    path = _script_child(fake_runner, returncode=0, document=drifted)
    with pytest.raises(Transport):
        pr_status(
            fake_runner, path, 5, store=_store(tmp_path), clock=fake_clock, sleeper=sleeper_recorder
        )


def test_status_exit_0_maps_ok(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    path = _script_child(fake_runner, returncode=0, document=status_document())
    result = pr_status(
        fake_runner, path, 5, store=_store(tmp_path), clock=fake_clock, sleeper=sleeper_recorder
    )
    assert isinstance(result, StatusResult)
    assert result.exit_code == 0
    assert result.status.counts == StatusCounts(passed=0, failed=0, pending=0, skipped=0)


def test_status_exit_1_maps_red(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    path = _script_child(
        fake_runner,
        returncode=1,
        document=status_document(checks=(check_row(check_class="FAIL", name="CI Test"),)),
    )
    result = pr_status(
        fake_runner, path, 5, store=_store(tmp_path), clock=fake_clock, sleeper=sleeper_recorder
    )
    assert result.exit_code == 1
    assert result.status.counts.failed == 1


def test_status_exit_2_maps_pending(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    path = _script_child(
        fake_runner,
        returncode=2,
        document=status_document(checks=(check_row(check_class="PENDING"),)),
    )
    result = pr_status(
        fake_runner, path, 5, store=_store(tmp_path), clock=fake_clock, sleeper=sleeper_recorder
    )
    assert result.exit_code == 2


def test_status_exit_3_maps_behind(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    path = _script_child(
        fake_runner,
        returncode=3,
        document=status_document(behind=True, merge_state_status="BEHIND"),
    )
    result = pr_status(
        fake_runner, path, 5, store=_store(tmp_path), clock=fake_clock, sleeper=sleeper_recorder
    )
    assert result.exit_code == 3
    assert result.status.behind is True


def test_status_exit_4_maps_usage(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    path = _script_child(fake_runner, returncode=4)
    with pytest.raises(Usage):
        pr_status(
            fake_runner, path, 5, store=_store(tmp_path), clock=fake_clock, sleeper=sleeper_recorder
        )


def test_status_exit_5_maps_tooling(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    path = _script_child(fake_runner, returncode=5)
    with pytest.raises(Tooling):
        pr_status(
            fake_runner, path, 5, store=_store(tmp_path), clock=fake_clock, sleeper=sleeper_recorder
        )


# --- the transport tolerance (D3.2; the plan's B1-B7) ---


def _bash_children(runner: FakeRunner) -> list[list[str]]:
    """The runner's ``bash`` children (the script's invocation shape)."""
    return [call for call in runner.calls if call[:1] == ["bash"]]


def test_status_exit_6_maps_transport(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    # B1: the script's lookup/transport exit is the Transport class,
    # never Tooling (today exit 6 lands in the Tooling bucket — a
    # lookup failure typed as a programming error, #2465 fact 2).
    path = _script_child(fake_runner, returncode=6)
    with pytest.raises(Transport):
        pr_status(
            fake_runner,
            path,
            5,
            store=_store(tmp_path),
            clock=fake_clock,
            sleeper=sleeper_recorder,
            policy=GhPolicy(max_attempts=1),
        )
    assert len(_bash_children(fake_runner)) == 1


def test_status_retries_transport_then_succeeds(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    # B2: four exit-6 children then green — the client's own backoff
    # schedule, recorded through the injected sleeper.
    fake_runner._scripted = [
        FakeResult(returncode=0, stdout=b"/wt\n"),
        *[FakeResult(returncode=6) for _ in range(4)],
        FakeResult(returncode=0, stdout=status_document()),
    ]
    path = script_path(fake_runner, "pr-watch.sh")
    result = pr_status(
        fake_runner, path, 5, store=_store(tmp_path), clock=fake_clock, sleeper=sleeper_recorder
    )
    assert isinstance(result, StatusResult)
    assert result.exit_code == 0
    assert sleeper_recorder.requested == [2.0, 4.0, 8.0, 16.0]
    assert len(_bash_children(fake_runner)) == 5


def test_status_transport_bound_exhausts(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    # B3: five exit-6 children exhaust the bound -> the typed Transport.
    fake_runner._scripted = [
        FakeResult(returncode=0, stdout=b"/wt\n"),
        *[FakeResult(returncode=6) for _ in range(5)],
    ]
    path = script_path(fake_runner, "pr-watch.sh")
    with pytest.raises(Transport):
        pr_status(
            fake_runner, path, 5, store=_store(tmp_path), clock=fake_clock, sleeper=sleeper_recorder
        )
    assert len(_bash_children(fake_runner)) == 5
    assert sleeper_recorder.requested == [2.0, 4.0, 8.0, 16.0]


def _script_wait(
    runner: FakeRunner,
    *,
    returncode: int,
    document: bytes = b"",
    read_returncode: int = 0,
) -> Path:
    """Script probe + ``wait`` child + the follow-up ``status --json``
    read (D4: one typed read after the child; the child's own stdout is
    human progress text and is never parsed)."""
    runner._scripted.append(FakeResult(returncode=0, stdout=b"/wt\n"))
    runner._scripted.append(
        FakeResult(returncode=returncode, stdout=b"12:00:00 2 pass, 1 pending, 0 fail\n")
    )
    runner._scripted.append(FakeResult(returncode=read_returncode, stdout=document))
    return script_path(runner, "pr-watch.sh")


def test_wait_child_argv_carries_defaults_and_overrides() -> None:
    defaults = ["bash", "/s/pr-watch.sh", "wait", "5", "--timeout", "90", "--interval", "30"]
    assert wait_child_argv(Path("/s/pr-watch.sh"), 5, timeout_minutes=90, interval_seconds=30) == (
        defaults
    )
    assert wait_child_argv(Path("/s/pr-watch.sh"), 7, timeout_minutes=5, interval_seconds=10) == [
        "bash",
        "/s/pr-watch.sh",
        "wait",
        "7",
        "--timeout",
        "5",
        "--interval",
        "10",
    ]


def test_child_argv_carries_the_required_filter_only_when_known() -> None:
    # #2521: the ruleset's contexts ride as ONE --required flag on both
    # verb children; unknown requirements (empty) pass no flag — the
    # script then counts every check, the pre-#2521 behaviour.
    script = Path("/s/pr-watch.sh")
    assert status_child_argv(script, 5) == ["bash", "/s/pr-watch.sh", "status", "5", "--json"]
    assert status_child_argv(script, 5, required=("CI",)) == [
        "bash",
        "/s/pr-watch.sh",
        "status",
        "5",
        "--json",
        "--required",
        "CI",
    ]
    assert wait_child_argv(
        script, 5, timeout_minutes=90, interval_seconds=30, required=("CI", "Test Execution")
    ) == [
        "bash",
        "/s/pr-watch.sh",
        "wait",
        "5",
        "--timeout",
        "90",
        "--interval",
        "30",
        "--required",
        "CI,Test Execution",
    ]


def test_wait_green_names_the_failed_advisory_checks(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    # #2521 (ruling Q2): the ruleset requires CI; Code Coverage is
    # advisory on Rust PRs. The child exits 0 (its tallies are the
    # required checks') and the document's counts fail is 0 — the
    # outcome is GREEN with the advisory failure named, never Failing.
    document = status_document(
        checks=(
            check_row(name="CI"),
            check_row(check_class="FAIL", name="Code Coverage", required=False, url="u"),
        ),
        failed_excerpts=(excerpt_row(name="Code Coverage"),),
    )
    path = _script_wait(fake_runner, returncode=0, document=document)
    outcome = pr_wait(
        fake_runner,
        path,
        5,
        timeout_minutes=90,
        interval_seconds=30,
        store=_store(tmp_path),
        clock=fake_clock,
        sleeper=sleeper_recorder,
        required=("CI",),
    )
    assert isinstance(outcome, Green)
    assert outcome.advisory_failed == ("Code Coverage",)
    # Both verb children carried the filter.
    assert [call[-2:] for call in _bash_children(fake_runner)] == [["--required", "CI"]] * 2


def test_wait_green_without_advisory_failure_is_plain_green(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    document = status_document(
        checks=(check_row(name="CI"), check_row(name="Code Coverage", required=False))
    )
    path = _script_wait(fake_runner, returncode=0, document=document)
    outcome = pr_wait(
        fake_runner,
        path,
        5,
        timeout_minutes=90,
        interval_seconds=30,
        store=_store(tmp_path),
        clock=fake_clock,
        sleeper=sleeper_recorder,
        required=("CI",),
    )
    assert outcome == Green()


def test_check_row_without_the_required_field_reads_required(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    # A document from before the flag (no ``required`` key) is the
    # pre-#2521 wire: every check required, so a FAIL row is the
    # script's own red — nothing advisory to name.
    document = status_document(checks=(check_row(check_class="FAIL", name="CI Test"),))
    legacy = json.loads(document)
    for row in legacy["checks"]:
        del row["required"]
    del legacy["advisory"]
    path = _script_child(fake_runner, returncode=1, document=json.dumps(legacy).encode())
    result = pr_status(
        fake_runner,
        path,
        5,
        store=_store(tmp_path),
        clock=fake_clock,
        sleeper=sleeper_recorder,
    )
    assert result.status.checks[0].required is True
    assert result.status.advisory_failed() == ()


def test_wait_green_on_child_exit_0_open(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    # The default document carries zero checks: exit 0 + OPEN + an empty
    # table is the script's post-push false green (#2415) — the wrapper
    # passes it through (D4's table); pr merge refuses this snapshot.
    path = _script_wait(fake_runner, returncode=0, document=status_document())
    outcome = pr_wait(
        fake_runner,
        path,
        5,
        timeout_minutes=90,
        interval_seconds=30,
        store=_store(tmp_path),
        clock=fake_clock,
        sleeper=sleeper_recorder,
    )
    assert isinstance(outcome, Green)


def test_wait_pr_closed_on_child_exit_0_closed(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    path = _script_wait(fake_runner, returncode=0, document=status_document(state="CLOSED"))
    outcome = pr_wait(
        fake_runner,
        path,
        5,
        timeout_minutes=90,
        interval_seconds=30,
        store=_store(tmp_path),
        clock=fake_clock,
        sleeper=sleeper_recorder,
    )
    assert isinstance(outcome, PrClosed)


def test_wait_failing_on_child_exit_1(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    path = _script_wait(
        fake_runner,
        returncode=1,
        document=status_document(
            checks=(check_row(check_class="FAIL", name="CI Test"),),
            failed_excerpts=(excerpt_row(name="CI Test", excerpt="error: nope"),),
        ),
    )
    outcome = pr_wait(
        fake_runner,
        path,
        5,
        timeout_minutes=90,
        interval_seconds=30,
        store=_store(tmp_path),
        clock=fake_clock,
        sleeper=sleeper_recorder,
    )
    assert outcome == Failing(checks=(FailedExcerpt(name="CI Test", excerpt="error: nope"),))


def test_wait_behind_or_dirty_on_child_exit_3(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    path = _script_wait(
        fake_runner,
        returncode=3,
        document=status_document(behind=True, merge_state_status="BEHIND"),
    )
    outcome = pr_wait(
        fake_runner,
        path,
        5,
        timeout_minutes=90,
        interval_seconds=30,
        store=_store(tmp_path),
        clock=fake_clock,
        sleeper=sleeper_recorder,
    )
    assert outcome == BehindOrDirty(merge_state="BEHIND")


def test_wait_pending_timeout_on_child_exit_2(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    path = _script_wait(
        fake_runner,
        returncode=2,
        document=status_document(checks=(check_row(check_class="PENDING"),)),
    )
    outcome = pr_wait(
        fake_runner,
        path,
        5,
        timeout_minutes=90,
        interval_seconds=30,
        store=_store(tmp_path),
        clock=fake_clock,
        sleeper=sleeper_recorder,
    )
    assert isinstance(outcome, PendingTimeout)


def test_wait_pending_timeout_on_child_exit_2_with_zero_checks(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    # F1 must-show 4 (#2465): the wait child's deadline exit (2) over the
    # zero-checks window — the empty table — is PendingTimeout, the
    # typed pending outcome, never Transport; the script now keeps
    # polling through that window (the wait half of #2415), so this is
    # the only shape a zero-checks wait can end on besides green.
    path = _script_wait(fake_runner, returncode=2, document=status_document())
    outcome = pr_wait(
        fake_runner,
        path,
        5,
        timeout_minutes=90,
        interval_seconds=30,
        store=_store(tmp_path),
        clock=fake_clock,
        sleeper=sleeper_recorder,
    )
    assert isinstance(outcome, PendingTimeout)


def test_wait_exit_2_with_merged_readback_is_green(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    path = _script_wait(fake_runner, returncode=2, document=status_document(state="MERGED"))
    outcome = pr_wait(
        fake_runner,
        path,
        5,
        timeout_minutes=90,
        interval_seconds=30,
        store=_store(tmp_path),
        clock=fake_clock,
        sleeper=sleeper_recorder,
    )
    assert isinstance(outcome, Green)


def test_wait_usage_on_child_exit_4(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    path = _script_wait(fake_runner, returncode=4)
    with pytest.raises(Usage):
        pr_wait(
            fake_runner,
            path,
            5,
            timeout_minutes=90,
            interval_seconds=30,
            store=_store(tmp_path),
            clock=fake_clock,
            sleeper=sleeper_recorder,
        )


def test_wait_followup_read_is_checked_and_retried(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    # B5: the wait child is not retried (it is already a bounded retry
    # loop whose only failure exit is the deadline); the follow-up
    # status read IS checked and retried — five exit-6 reads exhaust to
    # the typed Transport (today: one unchecked read, Transport by
    # parse accident, #2465 fact 2).
    fake_runner._scripted = [
        FakeResult(returncode=0, stdout=b"/wt\n"),
        FakeResult(returncode=0, stdout=b"12:00:00 2 pass, 1 pending, 0 fail\n"),
        *[FakeResult(returncode=6) for _ in range(5)],
    ]
    path = script_path(fake_runner, "pr-watch.sh")
    with pytest.raises(Transport):
        pr_wait(
            fake_runner,
            path,
            5,
            timeout_minutes=90,
            interval_seconds=30,
            store=_store(tmp_path),
            clock=fake_clock,
            sleeper=sleeper_recorder,
        )
    followups = [call for call in _bash_children(fake_runner) if "status" in call]
    assert len(followups) == 5
    assert sleeper_recorder.requested == [2.0, 4.0, 8.0, 16.0]


def test_wait_followup_exit_4_is_usage(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    # B6: a follow-up snapshot argv bug is a programming error, exactly
    # as pr_status types it — exit 4 is Usage (today: the unchecked
    # read's empty stdout parses to Transport, #2465 fact 2).
    fake_runner._scripted = [
        FakeResult(returncode=0, stdout=b"/wt\n"),
        FakeResult(returncode=0, stdout=b"12:00:00 2 pass, 0 pending, 0 fail\n"),
        FakeResult(returncode=4),
    ]
    path = script_path(fake_runner, "pr-watch.sh")
    with pytest.raises(Usage):
        pr_wait(
            fake_runner,
            path,
            5,
            timeout_minutes=90,
            interval_seconds=30,
            store=_store(tmp_path),
            clock=fake_clock,
            sleeper=sleeper_recorder,
        )


def test_status_child_logs_one_gate_run_event(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    path = _script_child(fake_runner, returncode=0, document=status_document())
    pr_status(
        fake_runner, path, 5, store=_store(tmp_path), clock=fake_clock, sleeper=sleeper_recorder
    )
    events = show_events(tmp_path)
    assert [event.kind for event in events] == [EventKind.GATE_RUN]
    assert events[0].data["argv"] == [
        "bash",
        "/wt/scripts/pr-watch.sh",
        "status",
        "5",
        "--json",
    ]
    assert events[0].data["subcommand"] == "status"
    assert events[0].data["returncode"] == 0


def test_rebase_rebased_on_child_exit_0(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    path = _script_child(fake_runner, returncode=0)
    outcome = pr_rebase(
        fake_runner,
        path,
        5,
        Path("/wt-branch"),
        branch=None,
        store=_store(tmp_path),
        clock=fake_clock,
        sleeper=sleeper_recorder,
    )
    assert isinstance(outcome, Rebased)


def test_rebase_conflict_on_child_exit_5(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    path = _script_child(fake_runner, returncode=5)
    with pytest.raises(RebaseConflict) as raised:
        pr_rebase(
            fake_runner,
            path,
            5,
            Path("/wt-branch"),
            branch=None,
            store=_store(tmp_path),
            clock=fake_clock,
            sleeper=sleeper_recorder,
        )
    assert int(raised.value.exit_code) == 5


def test_rebase_usage_on_child_exit_4(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    path = _script_child(fake_runner, returncode=4)
    with pytest.raises(Usage):
        pr_rebase(
            fake_runner,
            path,
            5,
            Path("/wt-branch"),
            branch=None,
            store=_store(tmp_path),
            clock=fake_clock,
            sleeper=sleeper_recorder,
        )


def test_rebase_exit_6_maps_transport(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    # B7a: the script's lookup failure before the rebase is weather,
    # not misuse — exit 6 is the Transport class (today: Tooling).
    path = _script_child(fake_runner, returncode=6)
    with pytest.raises(Transport):
        pr_rebase(
            fake_runner,
            path,
            5,
            Path("/wt-branch"),
            branch=None,
            store=_store(tmp_path),
            clock=fake_clock,
            sleeper=sleeper_recorder,
            policy=GhPolicy(max_attempts=1),
        )


def test_rebase_retries_transport_then_rebased(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    # B7b: one exit-6 child then green -> Rebased, two children, one
    # recorded backoff sleep.
    fake_runner._scripted = [
        FakeResult(returncode=0, stdout=b"/wt\n"),
        FakeResult(returncode=6),
        FakeResult(returncode=0),
    ]
    path = script_path(fake_runner, "pr-watch.sh")
    outcome = pr_rebase(
        fake_runner,
        path,
        5,
        Path("/wt-branch"),
        branch=None,
        store=_store(tmp_path),
        clock=fake_clock,
        sleeper=sleeper_recorder,
    )
    assert isinstance(outcome, Rebased)
    assert len(_bash_children(fake_runner)) == 2
    assert sleeper_recorder.requested == [2.0]


def test_rebase_argv_script_worktree_and_branch(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    path = _script_child(fake_runner, returncode=0)
    pr_rebase(
        fake_runner,
        path,
        5,
        Path("/wt-branch"),
        branch="feat/x",
        store=_store(tmp_path),
        clock=fake_clock,
        sleeper=sleeper_recorder,
    )
    assert fake_runner.calls[-1] == [
        "bash",
        "/wt/scripts/pr-watch.sh",
        "rebase",
        "5",
        "/wt-branch",
        "--branch",
        "feat/x",
    ]
    assert rebase_argv(Path("/s"), 9, Path("/w"), branch=None) == [
        "bash",
        "/s",
        "rebase",
        "9",
        "/w",
    ]


def test_rebase_logs_before_and_after_events(
    fake_runner: FakeRunner,
    tmp_path: Path,
    fake_clock: Clock,
    sleeper_recorder: RecordingSleeper,
) -> None:
    path = _script_child(fake_runner, returncode=0)
    pr_rebase(
        fake_runner,
        path,
        5,
        Path("/wt-branch"),
        branch=None,
        store=_store(tmp_path),
        clock=fake_clock,
        sleeper=sleeper_recorder,
    )
    events = show_events(tmp_path)
    assert [event.kind for event in events] == [EventKind.GATE_RUN, EventKind.GATE_RUN]
    assert events[0].data["argv"] == [
        "bash",
        "/wt/scripts/pr-watch.sh",
        "rebase",
        "5",
        "/wt-branch",
    ]
    assert "returncode" not in events[0].data
    assert events[1].data["argv"] == events[0].data["argv"]
    assert events[1].data["returncode"] == 0
