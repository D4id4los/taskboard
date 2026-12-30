"""The pr-watch.sh wrappers: parser, exit mapping, wait, rebase (§6.1).

The "fake ``pr-watch.sh``" is the recording runner scripted with canned
exit codes and canned ``--json`` documents (F-P2 via
``fixtures/pr_watch_json.py``) — the real script never executes in the
suite. Every test is a pure function over the injected seams; typed
assertions only; the log store lives under ``tmp_path``.
"""

from pathlib import Path

import pytest
from fixtures.pr_watch_json import check_row, excerpt_row, status_document

from harness.clock import Clock
from harness.config import script_path
from harness.errors import Tooling, Usage
from harness.gh.client import Transport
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
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock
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
    result = pr_status(fake_runner, path, 5, store=_store(tmp_path), clock=fake_clock)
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
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock
) -> None:
    path = _script_child(fake_runner, returncode=0, document=status_document(pr="x5"))
    with pytest.raises(Transport):
        pr_status(fake_runner, path, 5, store=_store(tmp_path), clock=fake_clock)


def test_status_wire_drift_fails_loud(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock
) -> None:
    document = status_document()
    drifted = document.replace(b'"headRefOid"', b'"headOid"')
    path = _script_child(fake_runner, returncode=0, document=drifted)
    with pytest.raises(Transport):
        pr_status(fake_runner, path, 5, store=_store(tmp_path), clock=fake_clock)


def test_status_exit_0_maps_ok(fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock) -> None:
    path = _script_child(fake_runner, returncode=0, document=status_document())
    result = pr_status(fake_runner, path, 5, store=_store(tmp_path), clock=fake_clock)
    assert isinstance(result, StatusResult)
    assert result.exit_code == 0
    assert result.status.counts == StatusCounts(passed=0, failed=0, pending=0, skipped=0)


def test_status_exit_1_maps_red(fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock) -> None:
    path = _script_child(
        fake_runner,
        returncode=1,
        document=status_document(checks=(check_row(check_class="FAIL", name="CI Test"),)),
    )
    result = pr_status(fake_runner, path, 5, store=_store(tmp_path), clock=fake_clock)
    assert result.exit_code == 1
    assert result.status.counts.failed == 1


def test_status_exit_2_maps_pending(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock
) -> None:
    path = _script_child(
        fake_runner,
        returncode=2,
        document=status_document(checks=(check_row(check_class="PENDING"),)),
    )
    result = pr_status(fake_runner, path, 5, store=_store(tmp_path), clock=fake_clock)
    assert result.exit_code == 2


def test_status_exit_3_maps_behind(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock
) -> None:
    path = _script_child(
        fake_runner,
        returncode=3,
        document=status_document(behind=True, merge_state_status="BEHIND"),
    )
    result = pr_status(fake_runner, path, 5, store=_store(tmp_path), clock=fake_clock)
    assert result.exit_code == 3
    assert result.status.behind is True


def test_status_exit_4_maps_usage(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock
) -> None:
    path = _script_child(fake_runner, returncode=4)
    with pytest.raises(Usage):
        pr_status(fake_runner, path, 5, store=_store(tmp_path), clock=fake_clock)


def test_status_exit_5_maps_tooling(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock
) -> None:
    path = _script_child(fake_runner, returncode=5)
    with pytest.raises(Tooling):
        pr_status(fake_runner, path, 5, store=_store(tmp_path), clock=fake_clock)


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


def test_wait_green_on_child_exit_0_open(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock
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
    )
    assert isinstance(outcome, Green)


def test_wait_pr_closed_on_child_exit_0_closed(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock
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
    )
    assert isinstance(outcome, PrClosed)


def test_wait_failing_on_child_exit_1(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock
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
    )
    assert outcome == Failing(checks=(FailedExcerpt(name="CI Test", excerpt="error: nope"),))


def test_wait_behind_or_dirty_on_child_exit_3(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock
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
    )
    assert outcome == BehindOrDirty(merge_state="BEHIND")


def test_wait_pending_timeout_on_child_exit_2(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock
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
    )
    assert isinstance(outcome, PendingTimeout)


def test_wait_exit_2_with_merged_readback_is_green(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock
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
    )
    assert isinstance(outcome, Green)


def test_wait_usage_on_child_exit_4(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock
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
        )


def test_status_child_logs_one_gate_run_event(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock
) -> None:
    path = _script_child(fake_runner, returncode=0, document=status_document())
    pr_status(fake_runner, path, 5, store=_store(tmp_path), clock=fake_clock)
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
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock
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
    )
    assert isinstance(outcome, Rebased)


def test_rebase_conflict_on_child_exit_5(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock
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
        )
    assert int(raised.value.exit_code) == 5


def test_rebase_usage_on_child_exit_4(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock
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
        )


def test_rebase_argv_script_worktree_and_branch(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock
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
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock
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
