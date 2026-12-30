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
from harness.logstore import EventStore
from harness.pr.watch import (
    CheckRow,
    FailedExcerpt,
    PrStatus,
    StatusCounts,
    StatusResult,
    pr_status,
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
