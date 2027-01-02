"""The stage verification (stage-1 plan §9, §13 phase E; design §13).

Real git in the fixture repository pair (the design §15 idiom); the
gate children (``uv``) and the gh reads are scripted through an
intercepting runner that delegates everything else to the real
subprocess seam. Typed findings only — never message text.
"""

import json
from datetime import UTC, datetime
from pathlib import Path

import pytest
from conftest import RecordingSleeper
from fixtures.intercept import InterceptRunner

from harness.clock import FrozenClock
from harness.dispatch.verify import (
    Finding,
    FindingKind,
    StageFacts,
    report_is_missing,
    verify_pr_facts,
    verify_stage,
)
from harness.gh.client import GhClient, Transport
from harness.logstore import EventStore
from harness.runner import FakeResult

_NOW = FrozenClock(datetime(2026, 12, 30, 12, 0, 0, tzinfo=UTC))

_REPORT_BODY = {
    "v": 1,
    "chunk": 8,
    "stage": 2,
    "status": "done",
    "commits": [],
    "gates": [
        {"cmd": "uv run pytest .", "exit": 0, "passed": 3, "failed": 0},
    ],
    "tests_added": 3,
    "goldens_touched": [],
    "deviations": [],
    "out_of_scope": [],
    "blocker": None,
}


def _report_text(stage: int = 2) -> str:
    body = dict(_REPORT_BODY, stage=stage)
    return (
        "Verdict line.\n\n"
        "```yaml\n"
        "harness_stage_report:\n"
        f"  {json.dumps(body, indent=2).replace(chr(10), chr(10) + '  ')}\n"
        "```\n"
    )


@pytest.fixture
def repo(tmp_path: Path) -> Path:
    """The clone half of a fixture pair, shaped as the run's worktree:
    branch main over origin/main, a committed plan file, a clean tree."""
    upstream = tmp_path / "upstream"
    main = tmp_path / "main-checkout"
    from fixtures.git_repo import commit, git

    upstream.mkdir()
    git("init", "-q", "--initial-branch=main", ".", cwd=upstream)
    git("config", "user.email", "test@example.invalid", cwd=upstream)
    git("config", "user.name", "test", cwd=upstream)
    git("config", "receive.denyCurrentBranch", "ignore", cwd=upstream)
    (upstream / "seed").write_text("seed\n", encoding="utf-8")
    git("add", "-A", cwd=upstream)
    git("commit", "-q", "-m", "seed", cwd=upstream)
    git("clone", "-q", str(upstream), str(main), cwd=tmp_path)
    git("config", "user.email", "test@example.invalid", cwd=main)
    git("config", "user.name", "test", cwd=main)
    commit(main, "docs(plan): the chunk plan (#2390)", {".artifacts/plans/plan.md": "plan\n"})
    return main


def _facts(worktree: Path, *, stage: int, final_text: str | None) -> StageFacts:
    return StageFacts(worktree=worktree, branch="main", final_text=final_text)


def _runner(tmp_path: Path, repo: Path) -> InterceptRunner:
    """A runner with the four package-gate children scripted green
    twice over (a test may verify two stages) plus the suite gate."""
    runner = InterceptRunner()
    runner.script("uv", [FakeResult(returncode=0) for _ in range(8)])
    runner.script(str(repo / "scripts" / "run-quality-gates.sh"), [FakeResult(returncode=0)])
    return runner


def test_stage1_requires_added_plan_file(repo: Path, tmp_path: Path) -> None:
    from fixtures.git_repo import git

    runner = _runner(tmp_path, repo)
    ok = verify_stage(
        runner,
        stage=1,
        facts=_facts(repo, stage=1, final_text=_report_text(stage=1)),
        store=EventStore(home=tmp_path),
        clock=_NOW,
    )
    assert ok.findings == ()
    assert ok.report is not None
    assert ok.report.v == 1
    # Without the added plan commit the typed finding names the miss.
    git("reset", "--hard", "origin/main", cwd=repo)
    bad = verify_stage(
        runner,
        stage=1,
        facts=_facts(repo, stage=1, final_text=_report_text(stage=1)),
        store=EventStore(home=tmp_path),
        clock=_NOW,
    )
    assert bad.findings == (Finding(kind=FindingKind.PLAN_FILE_MISSING),)


def test_stage1_report_missing(repo: Path, tmp_path: Path) -> None:
    runner = _runner(tmp_path, repo)
    result = verify_stage(
        runner,
        stage=1,
        facts=_facts(repo, stage=1, final_text="no block at all"),
        store=EventStore(home=tmp_path),
        clock=_NOW,
    )
    assert Finding(kind=FindingKind.REPORT_MISSING) in result.findings


def test_stage2_no_commits_and_dirty_tree_findings(repo: Path, tmp_path: Path) -> None:
    from fixtures.git_repo import git

    runner = _runner(tmp_path, repo)
    git("reset", "--hard", "origin/main", cwd=repo)
    (repo / "scratch.txt").write_text("dirty\n", encoding="utf-8")
    result = verify_stage(
        runner,
        stage=2,
        facts=_facts(repo, stage=2, final_text=_report_text()),
        store=EventStore(home=tmp_path),
        clock=_NOW,
    )
    kinds = {finding.kind for finding in result.findings}
    assert FindingKind.NO_COMMITS in kinds
    assert FindingKind.DIRTY_TREE in kinds
    dirty = next(f for f in result.findings if f.kind is FindingKind.DIRTY_TREE)
    assert "scratch.txt" in dirty.files


def test_stage2_report_missing_and_malformed(repo: Path, tmp_path: Path) -> None:
    from fixtures.git_repo import commit, git

    runner = _runner(tmp_path, repo)
    git("reset", "--hard", "origin/main", cwd=repo)
    commit(repo, "feat(harness): work (#2390)", {"x.txt": "x\n"})
    missing = verify_stage(
        runner,
        stage=2,
        facts=_facts(repo, stage=2, final_text=None),
        store=EventStore(home=tmp_path),
        clock=_NOW,
    )
    assert missing.findings == (Finding(kind=FindingKind.REPORT_MISSING),)
    malformed = verify_stage(
        runner,
        stage=2,
        facts=_facts(repo, stage=2, final_text="```yaml\nharness_stage_report: {}\n```\n"),
        store=EventStore(home=tmp_path),
        clock=_NOW,
    )
    assert Finding(kind=FindingKind.REPORT_MALFORMED) in malformed.findings


def test_stage2_reruns_package_gates_at_head(repo: Path, tmp_path: Path) -> None:
    runner = _runner(tmp_path, repo)
    result = verify_stage(
        runner,
        stage=2,
        facts=_facts(repo, stage=2, final_text=_report_text()),
        store=EventStore(home=tmp_path),
        clock=_NOW,
    )
    assert result.findings == ()
    # The recording runner shows the four package-gate commands re-run
    # at HEAD, each with cwd = the worktree's harness/ (design §13).
    gate_calls = [argv for argv in runner.calls if argv[0] == "uv"]
    assert gate_calls == [
        ["uv", "run", "ruff", "check", "."],
        ["uv", "run", "ruff", "format", "--check", "."],
        ["uv", "run", "mypy", "."],
        ["uv", "run", "pytest", "."],
    ]
    gate_cwds = [
        cwd for argv, cwd in zip(runner.calls, runner.cwds, strict=True) if argv[0] == "uv"
    ]
    assert gate_cwds == [repo / "harness"] * 4


def test_stage2_gates_failed_finding(repo: Path, tmp_path: Path) -> None:
    runner = _runner(tmp_path, repo)
    runner.script(
        "uv",
        [
            FakeResult(returncode=0),
            FakeResult(returncode=0),
            FakeResult(returncode=0),
            FakeResult(returncode=1, stdout=b"1 failed"),
        ],
    )
    result = verify_stage(
        runner,
        stage=2,
        facts=_facts(repo, stage=2, final_text=_report_text()),
        store=EventStore(home=tmp_path),
        clock=_NOW,
    )
    assert result.findings == (
        Finding(
            kind=FindingKind.GATES_FAILED,
            cmd="uv run pytest .",
            exit_code=1,
        ),
    )


def test_stage2_rust_relevant_path_adds_suite_gate(repo: Path, tmp_path: Path) -> None:
    from fixtures.git_repo import commit

    commit(repo, "feat(app): a rust change (#2390)", {"crates/app/src/lib.rs": "fn f() {}\n"})
    runner = _runner(tmp_path, repo)
    result = verify_stage(
        runner,
        stage=2,
        facts=_facts(repo, stage=2, final_text=_report_text()),
        store=EventStore(home=tmp_path),
        clock=_NOW,
    )
    assert result.findings == ()
    gate_calls = [argv for argv in runner.calls if argv[0] == "uv"]
    assert len(gate_calls) == 4
    # The suite gate child appears after the four package gates.
    suite_calls = [argv for argv in runner.calls if argv[0].endswith("run-quality-gates.sh")]
    assert len(suite_calls) == 1
    suite_index = runner.calls.index(suite_calls[0])
    last_gate_index = max(i for i, argv in enumerate(runner.calls) if argv[0] == "uv")
    assert suite_index > last_gate_index
    suite_cwd = runner.cwds[suite_index]
    assert suite_cwd == repo


def _gh_json(rows: dict[str, object]) -> bytes:
    return json.dumps(rows).encode()


def _stage3_client(tmp_path: Path, runner: InterceptRunner) -> GhClient:
    return GhClient(
        runner=runner,
        clock=_NOW,
        sleeper=RecordingSleeper(),
        store=EventStore(home=tmp_path),
    )


def test_stage3_local_findings(repo: Path, tmp_path: Path) -> None:
    """Stage 3's LOCAL facts (D3, ruling Q5/#2461): the clean tree and
    the parsed hand-off block — no PR read at this layer (the
    orchestrator ships after the local verify, so the verification
    never touches gh; the PR facts are ``verify_pr_facts``'s)."""
    from fixtures.git_repo import git_out

    runner = _runner(tmp_path, repo)
    result = verify_stage(
        runner,
        stage=3,
        facts=_facts(repo, stage=3, final_text=_report_text(stage=3)),
        store=EventStore(home=tmp_path),
        clock=_NOW,
    )
    assert result.findings == ()
    assert result.report is not None
    assert result.verified_sha == git_out("rev-parse", "HEAD", cwd=repo)
    # The local verification never touches gh (the unscripted-gh law
    # would raise; the count stays zero).
    assert [argv for argv in runner.calls if argv[0] == "gh"] == []

    # The tree must be clean before the orchestrator pushes: uncommitted
    # work would silently vanish at the push, so a dirty file is the
    # typed finding with its name.
    (repo / "scratch.txt").write_text("dirty\n", encoding="utf-8")
    dirty = verify_stage(
        runner,
        stage=3,
        facts=_facts(repo, stage=3, final_text=_report_text(stage=3)),
        store=EventStore(home=tmp_path),
        clock=_NOW,
    )
    assert dirty.findings == (Finding(kind=FindingKind.DIRTY_TREE, files=("scratch.txt",)),)
    (repo / "scratch.txt").unlink()

    # The hand-off block's fate stays the stage's own finding.
    missing = verify_stage(
        runner,
        stage=3,
        facts=_facts(repo, stage=3, final_text=None),
        store=EventStore(home=tmp_path),
        clock=_NOW,
    )
    assert missing.findings == (Finding(kind=FindingKind.REPORT_MISSING),)


def test_pr_facts_findings(repo: Path, tmp_path: Path) -> None:
    """The PR facts after the orchestrator's ship (D3): the head the PR
    carries is the worktree tip and the body is non-empty; a drifted
    head is BRANCH_NOT_PUSHED (the branch's remote head is not the
    local tip — GitHub's view is the P6-authoritative one, and it is
    the value pr merge's HeadDrifted guard consumes); a broken read
    PROPAGATES Transport (the parkable class — #2465 D5.4: the
    PR_MISSING conflation is retired here; the finding survives only on
    the branch-None path below); an empty body is PR_BODY_EMPTY.
    verified_sha pins the worktree HEAD."""
    from fixtures.git_repo import git_out

    head = git_out("rev-parse", "HEAD", cwd=repo)
    facts = _facts(repo, stage=3, final_text=None)

    def _pull_row(head_oid: str) -> FakeResult:
        return FakeResult(
            returncode=0,
            stdout=_gh_json(
                {
                    "number": 2390,
                    "title": "t",
                    "state": "OPEN",
                    "headRefName": "main",
                    "baseRefName": "main",
                    "headRefOid": head_oid,
                    "mergeStateStatus": "CLEAN",
                    "mergeable": "MERGEABLE",
                    "url": "https://x/pr/2390",
                }
            ),
        )

    runner = _runner(tmp_path, repo)
    runner.script(
        "gh",
        [
            _pull_row(head),
            FakeResult(returncode=0, stdout=_gh_json({"body": "Closes #2390\n"})),
        ],
    )
    clean = verify_pr_facts(runner, facts=facts, client=_stage3_client(tmp_path, runner))
    assert clean.findings == ()
    assert clean.verified_sha == head

    runner2 = _runner(tmp_path, repo)
    runner2.script(
        "gh",
        [
            _pull_row("0" * 40),
            FakeResult(returncode=0, stdout=_gh_json({"body": "b"})),
        ],
    )
    drifted = verify_pr_facts(runner2, facts=facts, client=_stage3_client(tmp_path, runner2))
    assert drifted.findings == (Finding(kind=FindingKind.BRANCH_NOT_PUSHED),)
    assert drifted.verified_sha == head

    runner3 = _runner(tmp_path, repo)
    runner3.script("gh", [FakeResult(returncode=1) for _ in range(5)])
    with pytest.raises(Transport):
        verify_pr_facts(runner3, facts=facts, client=_stage3_client(tmp_path, runner3))

    # The PR_MISSING finding survives ONLY on the branch-None path (the
    # run names no branch — a fact, not a read outcome).
    runner5 = _runner(tmp_path, repo)
    branchless = verify_pr_facts(
        runner5,
        facts=StageFacts(worktree=repo, branch=None, final_text=None),
        client=_stage3_client(tmp_path, runner5),
    )
    assert branchless.findings == (Finding(kind=FindingKind.PR_MISSING),)
    assert branchless.verified_sha == head

    runner4 = _runner(tmp_path, repo)
    runner4.script(
        "gh",
        [
            _pull_row(head),
            FakeResult(returncode=0, stdout=_gh_json({"body": None})),
        ],
    )
    empty = verify_pr_facts(runner4, facts=facts, client=_stage3_client(tmp_path, runner4))
    assert empty.findings == (Finding(kind=FindingKind.PR_BODY_EMPTY),)


def test_evidence_block_forwarded_verbatim(repo: Path, tmp_path: Path) -> None:
    runner = _runner(tmp_path, repo)
    result = verify_stage(
        runner,
        stage=2,
        facts=_facts(repo, stage=2, final_text=_report_text()),
        store=EventStore(home=tmp_path),
        clock=_NOW,
    )
    assert result.report is not None
    report = result.report
    # The evidence block forwarded to stage 3 is the stage-2 hand-off
    # block's gates, tests_added, goldens_touched and deviations
    # verbatim (design §13; docs/agent_dispatch.org §3) — typed
    # equality against the parsed block's fields.
    expected_gates = report.gates
    assert len(expected_gates) == 1
    assert expected_gates[0].cmd == "uv run pytest ."
    assert expected_gates[0].exit == 0
    assert expected_gates[0].passed == 3
    assert report.tests_added == 3
    assert report.goldens_touched == ()
    assert report.deviations == ()


def test_report_is_missing_predicate() -> None:
    """Stage-retry plan D2: ``report_is_missing`` agrees with
    ``_parsed_report``'s ``REPORT_MISSING`` finding."""
    from harness.dispatch.verify import _parsed_report

    cases: tuple[str | None, ...] = (
        None,
        "",
        "plain prose with no block",
        "```text\nharness_stage_report:\n  v: 1\n```",
        "```yaml\nother_key: 1\n```",
        "```yaml\nharness_stage_report: [\n```",
        _report_text(),
    )
    for text in cases:
        finding, _ = _parsed_report(text)
        expected = finding is not None and finding.kind is FindingKind.REPORT_MISSING
        assert report_is_missing(text) is expected
