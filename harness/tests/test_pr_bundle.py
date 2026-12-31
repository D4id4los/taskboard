"""The failure bundle (D9): failed checks with excerpts, full logs from
``gh run view --log-failed``, truncation to the last 400 lines in the
dossier, the complete log beside it, monotonic numbering per run
directory, and the redactor before every write.

The script child, the diffstat read and the log fetches are all
scripted on the shared recording runner; nothing touches the network.
"""

from pathlib import Path

import pytest
from conftest import RecordingSleeper
from fixtures.gh_json import pr_view_object
from fixtures.pr_watch_json import check_row, excerpt_row, status_document

from harness.clock import Clock
from harness.config import script_path
from harness.gh.client import GhClient, Transport
from harness.logstore import EventStore
from harness.pr.bundle import (
    LOG_TAIL_LINES,
    BundleCommit,
    Diffstat,
    FailedCheck,
    pr_bundle,
)
from harness.runner import FakeResult, FakeRunner

_TOKEN = "ghp_" + "a" * 24
_ACTIONS_URL = "https://github.com/D4id4los/taskboard/actions/runs/77/job/1234"
_HEAD = "b" * 40
_BASE = "d" * 40


def _client(
    runner: FakeRunner, tmp_path: Path, clock: Clock, sleeper: RecordingSleeper
) -> GhClient:
    return GhClient(runner=runner, clock=clock, sleeper=sleeper, store=EventStore(home=tmp_path))


def _script_bundle(
    runner: FakeRunner,
    *,
    checks: tuple[dict[str, object], ...] = (),
    excerpts: tuple[dict[str, object], ...] = (),
    log_text: bytes = b"step log\n",
) -> Path:
    """Script probe + status child + diffstat read (+ one log fetch when
    a FAIL row carries an Actions link); return the resolved script
    path."""
    has_actions_link = any(
        isinstance(row, dict) and row.get("class") == "FAIL" and row.get("url") is not None
        for row in checks
    )
    runner._scripted = [
        FakeResult(returncode=0, stdout=b"/wt\n"),
        FakeResult(
            returncode=1,
            stdout=status_document(
                state="OPEN",
                merge_state_status="BLOCKED",
                head_ref_oid=_HEAD,
                checks=checks,
                failed_excerpts=excerpts,
            ),
        ),
        FakeResult(
            returncode=0,
            stdout=pr_view_object(
                commits=[
                    {"oid": "c" * 40, "messageHeadline": "feat(harness): the verbs"},
                    {"oid": "e" * 40, "messageHeadline": "fix(harness): the follow-up"},
                ],
                changedFiles=3,
                additions=10,
                deletions=2,
                baseRefOid=_BASE,
            ),
        ),
    ]
    if has_actions_link:
        runner._scripted.append(FakeResult(returncode=0, stdout=log_text))
    return script_path(runner, "pr-watch.sh")


def _fail_rows() -> tuple[dict[str, object], ...]:
    return (
        check_row(check_class="FAIL", name="CI Test", duration_seconds=31, url=_ACTIONS_URL),
        check_row(check_class="FAIL", name="SonarCloud Quality Gate"),
    )


def test_bundle_builds_typed_dossier(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    path = _script_bundle(
        fake_runner,
        checks=_fail_rows(),
        excerpts=(
            excerpt_row(name="CI Test", excerpt="error: boom"),
            excerpt_row(name="SonarCloud Quality Gate", excerpt="(no GitHub Actions link)"),
        ),
    )
    bundle = pr_bundle(
        _client(fake_runner, tmp_path, fake_clock, sleeper_recorder),
        fake_runner,
        path,
        5,
        home=tmp_path,
        store=EventStore(home=tmp_path),
        clock=fake_clock,
    )
    assert bundle.pr == 5
    assert bundle.state == "OPEN"
    assert bundle.merge_state_status == "BLOCKED"
    assert bundle.behind is False
    assert bundle.base_sha == _BASE
    assert bundle.head_sha == _HEAD
    assert bundle.diffstat == Diffstat(files_changed=3, additions=10, deletions=2)
    assert bundle.commits == (
        BundleCommit(oid="c" * 40, headline="feat(harness): the verbs"),
        BundleCommit(oid="e" * 40, headline="fix(harness): the follow-up"),
    )
    assert len(bundle.failed) == 2
    first = bundle.failed[0]
    assert first == FailedCheck(
        name="CI Test",
        excerpt="error: boom",
        run_id="77",
        job_id="1234",
        full_log_path=first.full_log_path,
    )
    assert first.excerpt == "error: boom"
    assert first.run_id == "77"
    assert first.job_id == "1234"
    assert first.full_log_path is not None and first.full_log_path.exists()
    second = bundle.failed[1]
    assert second.run_id is None and second.job_id is None
    assert second.full_log_path is None
    run_dir = tmp_path / "runs" / "pr-5" / "bundles"
    assert bundle.bundle_path == run_dir / "bundle-1.md"
    assert bundle.bundle_path.exists()


def test_bundle_truncates_to_last_400_lines(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    log_text = "\n".join(f"line {i}" for i in range(1, 501))
    path = _script_bundle(
        fake_runner,
        checks=(check_row(check_class="FAIL", name="CI Test", url=_ACTIONS_URL),),
        excerpts=(excerpt_row(name="CI Test"),),
        log_text=log_text.encode(),
    )
    bundle = pr_bundle(
        _client(fake_runner, tmp_path, fake_clock, sleeper_recorder),
        fake_runner,
        path,
        5,
        home=tmp_path,
        store=EventStore(home=tmp_path),
        clock=fake_clock,
    )
    expected_tail = [f"line {i}" for i in range(501 - LOG_TAIL_LINES, 501)]
    dossier_lines = bundle.bundle_path.read_text(encoding="utf-8").splitlines()
    assert dossier_lines[-LOG_TAIL_LINES:] == expected_tail
    full_log = bundle.failed[0].full_log_path
    assert full_log is not None
    assert len(full_log.read_text(encoding="utf-8").splitlines()) == 500


def test_bundle_full_log_written_beside_the_md(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    path = _script_bundle(
        fake_runner,
        checks=_fail_rows(),
        excerpts=(excerpt_row(name="CI Test"),),
    )
    bundle = pr_bundle(
        _client(fake_runner, tmp_path, fake_clock, sleeper_recorder),
        fake_runner,
        path,
        5,
        home=tmp_path,
        store=EventStore(home=tmp_path),
        clock=fake_clock,
    )
    run_dir = tmp_path / "runs" / "pr-5" / "bundles"
    full_log = bundle.failed[0].full_log_path
    assert full_log is not None
    assert full_log.parent == run_dir
    assert full_log.name.startswith("bundle-1-log-1-ci-test")
    assert full_log.name.endswith(".log")
    assert bundle.bundle_path.parent == run_dir


def test_bundle_redacts_written_text(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    path = _script_bundle(
        fake_runner,
        checks=(check_row(check_class="FAIL", name="CI Test", url=_ACTIONS_URL),),
        excerpts=(excerpt_row(name="CI Test", excerpt=f"token {_TOKEN} leaked"),),
        log_text=f"downloaded {_TOKEN}\n".encode(),
    )
    bundle = pr_bundle(
        _client(fake_runner, tmp_path, fake_clock, sleeper_recorder),
        fake_runner,
        path,
        5,
        home=tmp_path,
        store=EventStore(home=tmp_path),
        clock=fake_clock,
    )
    full_log = bundle.failed[0].full_log_path
    assert full_log is not None
    for written in (bundle.bundle_path, full_log):
        text = written.read_text(encoding="utf-8")
        assert _TOKEN not in text
        assert "ghp_***" in text


def test_bundle_numbering_monotonic_per_run(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    path = _script_bundle(
        fake_runner,
        checks=(check_row(check_class="FAIL", name="CI Test", url=_ACTIONS_URL),),
        excerpts=(excerpt_row(name="CI Test"),),
    )
    client = _client(fake_runner, tmp_path, fake_clock, sleeper_recorder)
    store = EventStore(home=tmp_path)
    first = pr_bundle(client, fake_runner, path, 5, home=tmp_path, store=store, clock=fake_clock)
    # A fresh runner (the replay cursor is spent) scripts the same reads
    # for the second bundle into the SAME run dir (same home).
    second_runner = FakeRunner([])
    second_path = _script_bundle(
        second_runner,
        checks=(check_row(check_class="FAIL", name="CI Test", url=_ACTIONS_URL),),
        excerpts=(excerpt_row(name="CI Test"),),
    )
    second_client = _client(second_runner, tmp_path, fake_clock, sleeper_recorder)
    second = pr_bundle(
        second_client, second_runner, second_path, 5, home=tmp_path, store=store, clock=fake_clock
    )
    assert first.bundle_path.name == "bundle-1.md"
    assert second.bundle_path.name == "bundle-2.md"


def test_bundle_non_actions_link_skips_log_fetch(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    path = _script_bundle(
        fake_runner,
        checks=(check_row(check_class="FAIL", name="SonarCloud"),),
        excerpts=(excerpt_row(name="SonarCloud"),),
    )
    bundle = pr_bundle(
        _client(fake_runner, tmp_path, fake_clock, sleeper_recorder),
        fake_runner,
        path,
        5,
        home=tmp_path,
        store=EventStore(home=tmp_path),
        clock=fake_clock,
    )
    assert bundle.failed[0].full_log_path is None
    assert not any(call[:2] == ["gh", "run"] for call in fake_runner.calls)


def test_bundle_log_fetch_argv_pinned(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    path = _script_bundle(
        fake_runner,
        checks=(check_row(check_class="FAIL", name="CI Test", url=_ACTIONS_URL),),
        excerpts=(excerpt_row(name="CI Test"),),
    )
    pr_bundle(
        _client(fake_runner, tmp_path, fake_clock, sleeper_recorder),
        fake_runner,
        path,
        5,
        home=tmp_path,
        store=EventStore(home=tmp_path),
        clock=fake_clock,
    )
    (fetch_index,) = [i for i, call in enumerate(fake_runner.calls) if call[:2] == ["gh", "run"]]
    assert fake_runner.calls[fetch_index] == [
        "gh",
        "run",
        "view",
        "77",
        "--repo",
        "D4id4los/taskboard",
        "--job",
        "1234",
        "--log-failed",
    ]


def test_bundle_status_child_is_retried(
    fake_runner: FakeRunner, tmp_path: Path, fake_clock: Clock, sleeper_recorder: RecordingSleeper
) -> None:
    # B8 (D3.2): the bundle's snapshot read is checked and retried — one
    # exit-6 child then green builds the dossier (today the unchecked
    # read's empty stdout parses to Transport, #2465 fact 2); five
    # exit-6 children exhaust to the typed Transport.
    document = status_document(state="OPEN", merge_state_status="BLOCKED", head_ref_oid=_HEAD)
    fake_runner._scripted = [
        FakeResult(returncode=0, stdout=b"/wt\n"),
        FakeResult(returncode=6),
        FakeResult(returncode=0, stdout=document),
        FakeResult(
            returncode=0,
            stdout=pr_view_object(
                commits=[], changedFiles=0, additions=0, deletions=0, baseRefOid=_BASE
            ),
        ),
    ]
    path = script_path(fake_runner, "pr-watch.sh")
    bundle = pr_bundle(
        _client(fake_runner, tmp_path, fake_clock, sleeper_recorder),
        fake_runner,
        path,
        5,
        home=tmp_path,
        store=EventStore(home=tmp_path),
        clock=fake_clock,
    )
    assert bundle.head_sha == _HEAD
    status_children = [call for call in fake_runner.calls if call[:1] == ["bash"]]
    assert len(status_children) == 2
    assert sleeper_recorder.requested == [2.0]

    exhausted_sleeper = RecordingSleeper()
    exhausted = FakeRunner(
        [
            FakeResult(returncode=0, stdout=b"/wt\n"),
            *[FakeResult(returncode=6) for _ in range(5)],
        ]
    )
    with pytest.raises(Transport):
        pr_bundle(
            _client(exhausted, tmp_path / "second", fake_clock, exhausted_sleeper),
            exhausted,
            script_path(exhausted, "pr-watch.sh"),
            5,
            home=tmp_path / "second",
            store=EventStore(home=tmp_path / "second"),
            clock=fake_clock,
        )
    assert len([call for call in exhausted.calls if call[:1] == ["bash"]]) == 5
    assert exhausted_sleeper.requested == [2.0, 4.0, 8.0, 16.0]
