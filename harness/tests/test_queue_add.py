"""``harness queue add <pr> [--force-batch]`` (stage-1 chunk-4 plan D14,
§6, §7, §8's test_queue_add.py) and the byte-identical guard pin on
``pr/merge.py`` (D9).
"""

from __future__ import annotations

import inspect
import json
import subprocess
from datetime import UTC, datetime, timedelta
from pathlib import Path

import pytest
from conftest import RecordingSleeper
from fixtures.clocks import AdvancingClock
from fixtures.gh_json import (
    api_ok,
    cli_json,
    pr_view_object,
    ruleset_detail_json,
    ruleset_list_json,
    ruleset_list_row,
    transport_failure,
)
from fixtures.git_repo import git, git_out, make_repo_pair
from fixtures.intercept import InterceptRunner
from fixtures.pr_watch_json import check_row, status_document

from harness.clock import Clock
from harness.dispatch.ledger import connect, migrate
from harness.errors import ExitCode
from harness.gh.client import GhClient, Transport
from harness.gh.pulls import merged_pulls_argv, pull_get_argv
from harness.gh.runs import ci_pull_runs_argv
from harness.logstore import EventStore
from harness.pr import merge as pr_merge_mod
from harness.pr.merge import (
    BaseNotMain,
    ChecksFailing,
    ChecksPending,
    Draft,
    HeadDrifted,
    MainRed,
    MergeStateNotClean,
    PrNotOpen,
    RequiredChecksUnknown,
)
from harness.queue.add import ADD_SCHEMA, add_document, add_rows, queue_add
from harness.queue.errors import NoEvidenceRun, NonLinearBranch, QueueBranchRefused
from harness.queue.rows import EntryState
from harness.queue.seams import QueueSeams
from harness.queue.store import get_entry
from harness.runner import FakeResult, SubprocessRunner

_MEASURED = (
    "Code Quality & Linting",
    "Security & License Audit",
    "Test Execution",
    "MSRV Check",
)
_HEAD = "b" * 40
_GREEN_MAIN_RUN = {"databaseId": 4100, "status": "completed", "conclusion": "success"}
_RED_MAIN_RUN = {"databaseId": 4098, "status": "completed", "conclusion": "failure"}


def _client(
    runner: SubprocessRunner, tmp_path: Path, clock: Clock, sleeper: RecordingSleeper
) -> GhClient:
    return GhClient(runner=runner, clock=clock, sleeper=sleeper, store=EventStore(home=tmp_path))


def _make_seams(
    tmp_path: Path,
    *,
    head: str = _HEAD,
    branch: str = "feat/walkless",
    pr: int = 55,
    runner: SubprocessRunner | None = None,
) -> tuple[QueueSeams, Path]:
    repo, _remote = make_repo_pair(tmp_path)
    clock = AdvancingClock(datetime(2027, 1, 2, 12, 0, 0, tzinfo=UTC), step=timedelta(seconds=1))
    sleeper = RecordingSleeper()
    store = EventStore(home=tmp_path / "home")
    conn = connect(tmp_path / "home" / "ledger.db")
    migrate(conn)
    active_runner: SubprocessRunner = runner if runner is not None else InterceptRunner()
    seams = QueueSeams(
        main_checkout=repo,
        runner=active_runner,
        client=_client(active_runner, tmp_path / "home", clock, sleeper),
        ledger=conn,
        store=store,
        clock=clock,
        sleeper=sleeper,
        home=tmp_path / "home",
        scratch_dir=tmp_path / "scratch",
        watch_script=repo / "scripts" / "pr-watch.sh",
        proc_root=tmp_path / "proc",
    )
    _ = (head, branch, pr)
    return seams, repo


def _green_doc(
    *,
    pr: int = 55,
    state: str = "OPEN",
    is_draft: bool = False,
    base: str = "main",
    head_oid: str = _HEAD,
    merge_state: str = "CLEAN",
    failing: bool = False,
    pending: bool = False,
) -> bytes:
    checks: list[dict[str, object]] = []
    for name in _MEASURED:
        if failing and name == "Test Execution":
            checks.append(check_row(check_class="FAIL", name=name))
        elif pending and name == "Test Execution":
            checks.append(check_row(check_class="PENDING", name=name))
        else:
            checks.append(check_row(check_class="PASS", name=name))
    return status_document(
        pr=str(pr),
        state=state,
        merge_state_status=merge_state,
        base_ref_name=base,
        head_ref_oid=head_oid,
        checks=tuple(checks),
    )


def _guard_results(
    *,
    document: bytes,
    is_draft: bool = False,
    contexts: tuple[str, ...] = _MEASURED,
    main_run: dict[str, object] = _GREEN_MAIN_RUN,
    labels: tuple[str, ...] = (),
) -> list[FakeResult]:
    """Results consumed by ``evaluate_guards``: status (bash), draft/labels,
    ruleset list (+ detail when non-empty), main CI runs."""
    draft_fields: dict[str, object] = {"isDraft": is_draft}
    if labels:
        draft_fields["labels"] = [{"name": label} for label in labels]
    results: list[FakeResult] = [
        FakeResult(returncode=0, stdout=document),
        FakeResult(returncode=0, stdout=pr_view_object(**draft_fields)),
        api_ok(ruleset_list_json(*[ruleset_list_row(ruleset_id=1)] if contexts else [])),
    ]
    if contexts:
        results.append(api_ok(ruleset_detail_json(ruleset_id=1, contexts=list(contexts))))
    results.append(FakeResult(returncode=0, stdout=cli_json(main_run)))
    return results


def _pull_json(
    *,
    pr: int = 55,
    branch: str = "feat/walkless",
    head: str = _HEAD,
    base: str = "main",
    state: str = "OPEN",
) -> FakeResult:
    return FakeResult(
        returncode=0,
        stdout=json.dumps(
            {
                "number": pr,
                "title": "walkless PR",
                "state": state,
                "headRefName": branch,
                "baseRefName": base,
                "headRefOid": head,
                "mergeStateStatus": "CLEAN",
                "mergeable": "MERGEABLE",
                "url": f"https://github.com/D4id4los/taskboard/pull/{pr}",
            }
        ).encode(),
    )


def _evidence_json(
    *,
    branch: str = "feat/walkless",
    head: str = _HEAD,
    run_id: int = 8001,
    created_at: str = "2027-01-02T11:00:00Z",
) -> FakeResult:
    return FakeResult(
        returncode=0,
        stdout=cli_json(
            {
                "databaseId": run_id,
                "headSha": head,
                "status": "completed",
                "conclusion": "success",
                "createdAt": created_at,
                "event": "pull_request",
                "headBranch": branch,
            }
        ),
    )


def _commit_on_branch(repo: Path, branch: str, filename: str, text: str) -> str:
    base = git_out("rev-parse", "HEAD", cwd=repo)
    git("checkout", "-q", "-b", branch, base, cwd=repo)
    target = repo / filename
    target.write_text(text, encoding="utf-8")
    git("add", "--", filename, cwd=repo)
    git("commit", "-q", "-m", f"feat(harness): add {filename} (#55)", cwd=repo)
    head = git_out("rev-parse", "HEAD", cwd=repo)
    git("checkout", "-q", "main", cwd=repo)
    return head


@pytest.mark.parametrize(
    ("expected_error", "doc_kwargs", "guard_kwargs"),
    [
        (PrNotOpen, {"state": "MERGED"}, {}),
        (Draft, {}, {"is_draft": True}),
        (BaseNotMain, {"base": "release"}, {}),
        (RequiredChecksUnknown, {}, {"contexts": ()}),
        (ChecksFailing, {"failing": True}, {}),
        (ChecksPending, {"pending": True}, {}),
        (MainRed, {}, {"main_run": _RED_MAIN_RUN}),
        (MergeStateNotClean, {"merge_state": "DIRTY"}, {}),
    ],
)
def _setup_non_linear_branch(repo: Path) -> str:
    base = git_out("rev-parse", "HEAD", cwd=repo)
    git("checkout", "-q", "-b", "feat/nonlinear", base, cwd=repo)
    git("checkout", "-q", "-b", "side", base, cwd=repo)
    (repo / "side.txt").write_text("side\n", encoding="utf-8")
    git("add", "side.txt", cwd=repo)
    git("commit", "-q", "-m", "feat(harness): side (#55)", cwd=repo)
    git("checkout", "-q", "feat/nonlinear", cwd=repo)
    (repo / "main_side.txt").write_text("main_side\n", encoding="utf-8")
    git("add", "main_side.txt", cwd=repo)
    git("commit", "-q", "-m", "feat(harness): main_side (#55)", cwd=repo)
    git("merge", "-q", "--no-ff", "side", "-m", "merge side", cwd=repo)
    non_linear_head = git_out("rev-parse", "HEAD", cwd=repo)
    git("checkout", "-q", "main", cwd=repo)
    return non_linear_head


def _queue_script_gh(runner: SubprocessRunner, *results: FakeResult) -> None:
    assert isinstance(runner, InterceptRunner)
    for res in results:
        runner.append_script("gh", res)


def _queue_script_bash(runner: SubprocessRunner, *results: FakeResult) -> None:
    assert isinstance(runner, InterceptRunner)
    for res in results:
        runner.append_script("bash", res)


@pytest.mark.parametrize(
    ("expected_error", "doc_kwargs", "guard_kwargs"),
    [
        (PrNotOpen, {"state": "MERGED"}, {}),
        (Draft, {}, {"is_draft": True}),
        (BaseNotMain, {"base": "release"}, {}),
        (RequiredChecksUnknown, {}, {"contexts": ()}),
        (ChecksFailing, {"failing": True}, {}),
        (ChecksPending, {"pending": True}, {}),
        (MainRed, {}, {"main_run": _RED_MAIN_RUN}),
        (MergeStateNotClean, {"merge_state": "DIRTY"}, {}),
    ],
)
def test_queue_add_refuses_each_merge_guard_with_its_own_type(
    tmp_path: Path,
    expected_error: type[Exception],
    doc_kwargs: dict[str, object],
    guard_kwargs: dict[str, object],
) -> None:
    seams, _repo = _make_seams(tmp_path)
    pull_res = _pull_json(pr=55, branch="feat/walkless", head=_HEAD)
    guard_res = _guard_results(document=_green_doc(**doc_kwargs), **guard_kwargs)  # type: ignore[arg-type]
    _queue_script_gh(seams.runner, pull_res)
    _queue_script_bash(seams.runner, guard_res[0])
    _queue_script_gh(seams.runner, *guard_res[1:])

    with pytest.raises(expected_error) as exc_info:
        queue_add(seams, 55)
    assert isinstance(exc_info.value, expected_error)
    assert getattr(exc_info.value, "exit_code", None) == ExitCode.REFUSED
    # Nothing written on refusal.
    assert get_entry(seams.ledger, 55) is None
    seams.ledger.close()


def test_queue_add_refuses_head_drifted(tmp_path: Path) -> None:
    seams, _repo = _make_seams(tmp_path)
    pull_res = _pull_json(pr=55, branch="feat/walkless", head=_HEAD)
    guard_res = _guard_results(document=_green_doc(head_oid="c" * 40))
    _queue_script_gh(seams.runner, pull_res)
    _queue_script_bash(seams.runner, guard_res[0])
    _queue_script_gh(seams.runner, *guard_res[1:])

    with pytest.raises(HeadDrifted) as exc_info:
        queue_add(seams, 55)
    assert exc_info.value.exit_code == ExitCode.REFUSED
    assert get_entry(seams.ledger, 55) is None
    seams.ledger.close()


def test_queue_add_refuses_a_queue_head_branch(tmp_path: Path) -> None:
    seams, _repo = _make_seams(tmp_path)
    _queue_script_gh(seams.runner, _pull_json(pr=9001, branch="queue/1", head=_HEAD))

    with pytest.raises(QueueBranchRefused) as exc_info:
        queue_add(seams, 9001)
    assert exc_info.value.branch == "queue/1"
    assert exc_info.value.exit_code == ExitCode.REFUSED
    # Refused before any guard read (only pull_get ran).
    assert len(seams.runner.calls) == 1  # type: ignore[attr-defined]
    assert seams.runner.calls[0] == pull_get_argv(9001)  # type: ignore[attr-defined]
    assert get_entry(seams.ledger, 9001) is None
    seams.ledger.close()


def test_queue_add_refuses_a_non_linear_branch(tmp_path: Path) -> None:
    seams, repo = _make_seams(tmp_path)
    _remote = tmp_path / "upstream"
    _ = _remote
    non_linear_head = _setup_non_linear_branch(repo)
    # Fetch local feat/nonlinear into origin/main? No: member_is_linear runs
    # `git -C main rev-list --merges --count origin/main..<head>`.
    # In make_repo_pair, main's remote is `tmp_path/upstream` (bare repo),
    # and `origin/main` in repo is already at `base`, while `non_linear_head`
    # is in `repo`'s object DB — wait: why did `git rev-list --merges --count
    # origin/main..<head>` exit nonzero? Let's check!
    git("update-ref", "refs/remotes/origin/main", git_out("rev-parse", "main", cwd=repo), cwd=repo)

    pull_res = _pull_json(pr=55, branch="feat/nonlinear", head=non_linear_head)
    guard_res = _guard_results(document=_green_doc(head_oid=non_linear_head))
    _queue_script_gh(seams.runner, pull_res)
    _queue_script_bash(seams.runner, guard_res[0])
    _queue_script_gh(seams.runner, *guard_res[1:])

    with pytest.raises(NonLinearBranch) as exc_info:
        queue_add(seams, 55)
    assert exc_info.value.pr == 55
    assert exc_info.value.exit_code == ExitCode.REFUSED
    assert get_entry(seams.ledger, 55) is None
    seams.ledger.close()


def test_queue_add_refuses_without_an_evidence_run(tmp_path: Path) -> None:
    seams, repo = _make_seams(tmp_path)
    head = _commit_on_branch(repo, "feat/no-ev", "a.txt", "a\n")
    git("update-ref", "refs/remotes/origin/main", git_out("rev-parse", "main", cwd=repo), cwd=repo)
    pull_res = _pull_json(pr=55, branch="feat/no-ev", head=head)
    guard_res = _guard_results(document=_green_doc(head_oid=head))
    # Evidence run exists only for an OLDER head -> evidence_run_of returns None.
    wrong_ev = _evidence_json(branch="feat/no-ev", head="a" * 40)
    _queue_script_gh(seams.runner, pull_res)
    _queue_script_bash(seams.runner, guard_res[0])
    _queue_script_gh(seams.runner, *guard_res[1:], wrong_ev)

    with pytest.raises(NoEvidenceRun) as exc_info:
        queue_add(seams, 55)
    assert exc_info.value.pr == 55
    assert exc_info.value.head == head
    assert exc_info.value.exit_code == ExitCode.REFUSED
    assert get_entry(seams.ledger, 55) is None
    seams.ledger.close()


def test_queue_add_reports_direct_batch_and_waiting(tmp_path: Path) -> None:
    seams, repo = _make_seams(tmp_path)
    head = _commit_on_branch(repo, "feat/direct", "d.txt", "d\n")
    git("update-ref", "refs/remotes/origin/main", git_out("rev-parse", "main", cwd=repo), cwd=repo)

    # 1. Direct plan: lone waiting entry, no batch in flight, no merges after evidence.
    guard_res = _guard_results(document=_green_doc(pr=55, head_oid=head))
    _queue_script_gh(seams.runner, _pull_json(pr=55, branch="feat/direct", head=head))
    _queue_script_bash(seams.runner, guard_res[0])
    _queue_script_gh(
        seams.runner,
        *guard_res[1:],
        _evidence_json(branch="feat/direct", head=head, created_at="2027-01-02T11:00:00Z"),
        FakeResult(returncode=0, stdout=b"[]"),  # merged_pulls -> empty
    )
    out_direct = queue_add(seams, 55)
    assert out_direct.verdict == "accepted"
    assert out_direct.entry_state == EntryState.WAITING.value
    assert out_direct.plan == "direct"
    assert out_direct.batch_id is None
    doc = add_document(out_direct)
    assert doc["schema"] == ADD_SCHEMA
    assert doc["v"] == 1
    assert doc["plan"] == "direct"
    assert add_rows(doc)[3] == ("plan", "direct")

    # 2. Waiting plan: a batch is already in flight (batch 1 has PR 55; PR 56 waits).
    from harness.queue.rows import QueueBatch
    from harness.queue.store import form_batch

    entry_55 = get_entry(seams.ledger, 55)
    assert entry_55 is not None
    batch = form_batch(seams.ledger, members=[entry_55], base_sha=head, clock=seams.clock)
    assert isinstance(batch, QueueBatch)

    head2 = _commit_on_branch(repo, "feat/waiting", "w.txt", "w\n")
    guard_res2 = _guard_results(document=_green_doc(pr=56, head_oid=head2))
    _queue_script_gh(seams.runner, _pull_json(pr=56, branch="feat/waiting", head=head2))
    _queue_script_bash(seams.runner, guard_res2[0])
    _queue_script_gh(
        seams.runner,
        *guard_res2[1:],
        _evidence_json(branch="feat/waiting", head=head2, created_at="2027-01-02T11:30:00Z"),
        FakeResult(
            returncode=0,
            stdout=json.dumps(
                [{"number": 10, "mergedAt": "2027-01-02T11:20:00Z", "headRefOid": head}]
            ).encode(),
        ),
    )
    out_waiting = queue_add(seams, 56)
    assert out_waiting.verdict == "accepted"
    assert out_waiting.entry_state == EntryState.WAITING.value
    assert out_waiting.plan == "waiting"
    assert out_waiting.batch_id is None
    seams.ledger.close()


def test_queue_add_force_batch_reports_batch_when_direct_was_possible(tmp_path: Path) -> None:
    seams, repo = _make_seams(tmp_path)
    head = _commit_on_branch(repo, "feat/forced", "f.txt", "f\n")
    git("update-ref", "refs/remotes/origin/main", git_out("rev-parse", "main", cwd=repo), cwd=repo)
    guard_res = _guard_results(document=_green_doc(pr=77, head_oid=head))
    _queue_script_gh(seams.runner, _pull_json(pr=77, branch="feat/forced", head=head))
    _queue_script_bash(seams.runner, guard_res[0])
    _queue_script_gh(
        seams.runner,
        *guard_res[1:],
        _evidence_json(branch="feat/forced", head=head, created_at="2027-01-02T11:00:00Z"),
        FakeResult(returncode=0, stdout=b"[]"),  # nothing merged since -> direct WAS possible
    )
    outcome = queue_add(seams, 77, force_batch=True)
    assert outcome.verdict == "accepted"
    assert outcome.entry_state == EntryState.WAITING.value
    assert outcome.plan == "batch"
    entry = get_entry(seams.ledger, 77)
    assert entry is not None
    assert entry.singleton is True
    assert entry.run_id is None
    seams.ledger.close()


def test_queue_add_writes_the_entry_without_a_walk(tmp_path: Path) -> None:
    seams, repo = _make_seams(tmp_path)
    head = _commit_on_branch(repo, "feat/walkless-row", "z.txt", "z\n")
    git("update-ref", "refs/remotes/origin/main", git_out("rev-parse", "main", cwd=repo), cwd=repo)
    guard_res = _guard_results(document=_green_doc(pr=88, head_oid=head))
    _queue_script_gh(seams.runner, _pull_json(pr=88, branch="feat/walkless-row", head=head))
    _queue_script_bash(seams.runner, guard_res[0])
    _queue_script_gh(
        seams.runner,
        *guard_res[1:],
        _evidence_json(branch="feat/walkless-row", head=head, run_id=8088),
        FakeResult(returncode=0, stdout=b"[]"),
    )
    outcome = queue_add(seams, 88)
    assert outcome.verdict == "accepted"
    entry = get_entry(seams.ledger, 88)
    assert entry is not None
    assert entry.pr == 88
    assert entry.branch == "feat/walkless-row"
    assert entry.head_sha == head
    assert entry.evidence_run_id == 8088
    assert entry.run_id is None
    assert entry.state is EntryState.WAITING
    # Idempotent second add -> no_op.
    _queue_script_gh(seams.runner, _pull_json(pr=88, branch="feat/walkless-row", head=head))
    _queue_script_bash(seams.runner, guard_res[0])
    _queue_script_gh(
        seams.runner,
        *guard_res[1:],
        _evidence_json(branch="feat/walkless-row", head=head, run_id=8088),
        FakeResult(returncode=0, stdout=b"[]"),
    )
    again = queue_add(seams, 88)
    assert again.verdict == "no_op"
    assert again.plan == "direct"
    seams.ledger.close()


def test_queue_add_transport_error_propagates(tmp_path: Path) -> None:
    seams, _repo = _make_seams(tmp_path)
    _queue_script_gh(seams.runner, *(transport_failure() for _ in range(10)))
    with pytest.raises(Transport) as exc_info:
        queue_add(seams, 99)
    assert exc_info.value.exit_code == ExitCode.TOOLING
    assert merged_pulls_argv(100)[0] == "gh"
    assert ci_pull_runs_argv("x")[0] == "gh"
    seams.ledger.close()


def test_pr_merge_guard_list_is_byte_identical() -> None:
    """D9 / chunk-4 acceptance law: ``_first_guard`` in ``pr/merge.py`` is
    byte-identical to ``origin/main`` — zero duplicated or modified guards."""
    current_source = inspect.getsource(pr_merge_mod._first_guard)
    repo_root = Path(__file__).resolve().parents[2]
    result = subprocess.run(
        ["git", "-C", str(repo_root), "show", "origin/main:harness/src/harness/pr/merge.py"],
        capture_output=True,
        text=True,
        check=True,
    )
    origin_text = result.stdout
    start = origin_text.index("def _first_guard(")
    end = origin_text.index("\ndef _readback_state(", start)
    origin_source = origin_text[start : end + 1].rstrip("\n")
    assert current_source.rstrip("\n") == origin_source
