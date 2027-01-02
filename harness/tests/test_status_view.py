"""The status view and milestone progress (stage-1 chunk-9 plan D4/D6,
§6; design §18).

``status.py`` is the aggregate view: composition and pure folds only —
no subprocess, no git or gh call (T17's AST scan pins the law); the CLI
wiring gathers with the existing read functions and composes. The
one-screen table is pinned by a golden byte-for-byte; the JSON is one
document with one schema string.
"""

import ast
import json
from datetime import UTC, datetime
from pathlib import Path

import pytest
from fixtures.pr_watch_json import check_row, status_document

from harness.cli import Seams, main
from harness.clock import FrozenClock
from harness.dispatch.ledger import (
    Run,
    RunState,
    connect,
    get_or_create_run,
    migrate,
    update_run,
)
from harness.gh.issues import Issue
from harness.issues import store as issues_store
from harness.issues.due import DueEntry
from harness.issues.rank import RankEntry
from harness.issues.store import Enrichment, StoredIssue, put_enrichment, upsert_issues
from harness.runner import FakeResult, FakeRunner

_NOW = datetime(2026, 12, 30, 12, 0, 0, tzinfo=UTC)
_SHA = "abcd1234" + "0" * 32
_MAIN = "/repo/main"
_PR = 2399


def _issue(number: int, *, milestone: str | None, state: str) -> StoredIssue:
    return StoredIssue(
        number=number,
        title=f"issue {number}",
        body=None,
        state=state,
        labels=(),
        milestone=milestone,
        created_at=None,
        updated_at=None,
        closed_at=None,
        fetched_at="2026-12-30T11:00:00+00:00",
    )


def _run(run_id: str, *, chunk: int, state: RunState, pr: int | None) -> Run:
    return Run(
        run_id=run_id,
        plan_path="p",
        plan_sha256="sha",
        chunk_id=chunk,
        branch="dx/b",
        worktree="/wt",
        target_dir="/t",
        pr=pr,
        state=state,
        verified_sha=None,
        no_merge=False,
        milestone=None,
        fixup_attempts=0,
        error_reason=None,
        created_at="2026-12-30T10:00:00+00:00",
        updated_at="2026-12-30T10:00:00+00:00",
        compressed=False,
    )


# --- the pure folds (T14, T15, T16, T17) ---


def test_milestone_progress_counts_and_orders() -> None:
    issues = (
        _issue(1, milestone="pipeline-harness", state="OPEN"),
        _issue(2, milestone="pipeline-harness", state="OPEN"),
        _issue(3, milestone="pipeline-harness", state="CLOSED"),
        _issue(4, milestone="v0.2", state="OPEN"),
        _issue(5, milestone="unknown-x", state="CLOSED"),
        _issue(6, milestone=None, state="OPEN"),
    )
    from harness.status import MilestoneProgressRow, milestone_progress

    assert milestone_progress(issues) == (
        MilestoneProgressRow(milestone="pipeline-harness", open=2, closed=1),
        MilestoneProgressRow(milestone="v0.2", open=1, closed=0),
        MilestoneProgressRow(milestone="unknown-x", open=0, closed=1),
    )


def test_compose_status_document_parts() -> None:
    from harness.status import MilestoneProgressRow, compose_status_document

    document = compose_status_document(
        due=(DueEntry(number=7, title="t", reason="overdue", next_look_at=None, fetched_at="f"),),
        queue_top=(
            RankEntry(
                number=2182,
                title="t",
                tier="p2",
                milestone=None,
                priority="p2",
                effort="low",
                created_at="c",
                due=False,
                fetched_at="f",
            ),
        ),
        milestones=(MilestoneProgressRow(milestone="pipeline-harness", open=2, closed=1),),
        worktrees=[{"class": "active", "dirty": False, "untracked_count": 0}],
        runs=(_run("r1", chunk=9, state=RunState.WATCHING, pr=_PR),),
        prs=[
            {
                "pr": _PR,
                "state": "OPEN",
                "merge_state_status": "CLEAN",
                "checks": {
                    "total": 2,
                    "success": 2,
                    "pending": 0,
                    "failed": 0,
                    "skipped": 0,
                },
            }
        ],
        generated_at="2026-12-30T12:00:00+00:00",
    )
    assert set(document) == {
        "due",
        "queue_top",
        "queue",
        "milestones",
        "worktrees",
        "runs",
        "prs",
        "generated_at",
    }
    assert document["queue"] == {"waiting": 0, "ejected": 0, "batch": None}
    assert document["generated_at"] == "2026-12-30T12:00:00+00:00"
    assert document["due"] == [
        {"number": 7, "title": "t", "reason": "overdue", "next_look_at": None, "fetched_at": "f"}
    ]
    queue = document["queue_top"]
    assert isinstance(queue, dict)
    assert queue["count"] == 1
    assert queue["entries"] == [
        {
            "number": 2182,
            "title": "t",
            "tier": "p2",
            "milestone": None,
            "priority": "p2",
            "effort": "low",
            "created_at": "c",
            "due": False,
            "fetched_at": "f",
        }
    ]
    assert document["milestones"] == [{"milestone": "pipeline-harness", "open": 2, "closed": 1}]
    assert document["worktrees"] == [{"class": "active", "dirty": False, "untracked_count": 0}]
    assert document["runs"] == [
        {"run_id": "r1", "chunk": 9, "state": "watching", "pr": _PR, "error_reason": None}
    ]
    assert document["prs"] == [
        {
            "pr": _PR,
            "state": "OPEN",
            "merge_state_status": "CLEAN",
            "checks": {"total": 2, "success": 2, "pending": 0, "failed": 0, "skipped": 0},
        }
    ]


def test_status_summary_rows_fixed_sections() -> None:
    from harness.status import compose_status_document, status_summary_rows

    empty = compose_status_document(
        due=(),
        queue_top=(),
        milestones=(),
        worktrees=[],
        runs=(),
        prs=[],
        generated_at="g",
    )
    assert status_summary_rows(empty) == (
        ("due", "0 due"),
        ("queue", "-"),
        ("milestones", "-"),
        ("worktrees", "-"),
        ("runs", "0 in flight"),
        ("prs", "-"),
        ("merge_queue", "idle"),
    )


def test_status_summary_cells_are_typed_compositions() -> None:
    from harness.status import (
        MilestoneProgressRow,
        compose_status_document,
        pr_disposition,
        status_summary_rows,
    )

    document = compose_status_document(
        due=(
            DueEntry(number=1, title="t", reason="overdue", next_look_at=None, fetched_at="f"),
            DueEntry(number=2, title="t", reason="overdue", next_look_at=None, fetched_at="f"),
            DueEntry(number=3, title="t", reason="overdue", next_look_at=None, fetched_at="f"),
        ),
        queue_top=(
            RankEntry(
                number=1,
                title="t",
                tier="p2",
                milestone=None,
                priority="p2",
                effort="low",
                created_at="c",
                due=False,
                fetched_at="f",
            ),
        ),
        milestones=(
            MilestoneProgressRow(milestone="a", open=5, closed=4),
            MilestoneProgressRow(milestone="b", open=0, closed=0),
        ),
        worktrees=[
            {"class": "active", "dirty": False, "untracked_count": 0},
            {"class": "dirty", "dirty": True, "untracked_count": 0},
            {"class": "active", "dirty": False, "untracked_count": 0},
        ],
        runs=(_run("r1", chunk=9, state=RunState.WATCHING, pr=_PR),),
        prs=[
            {
                "pr": _PR,
                "state": "OPEN",
                "merge_state_status": "CLEAN",
                "checks": {
                    "total": 3,
                    "success": 3,
                    "pending": 0,
                    "failed": 0,
                    "skipped": 0,
                },
            }
        ],
        generated_at="g",
    )
    assert status_summary_rows(document) == (
        ("due", "3 due"),
        ("queue", "1 cached; top: #1 actionable"),
        ("milestones", "2 milestones; 5 open / 4 closed"),
        ("worktrees", "3 lanes; 2 active, 1 dirty"),
        ("runs", "1 in flight"),
        ("prs", "1 watched; 1 green"),
        ("merge_queue", "idle"),
    )
    # The typed disposition: green, failing, pending, unknown.
    green = {"total": 3, "success": 3, "pending": 0, "failed": 0, "skipped": 0}
    assert pr_disposition(green) == "green"
    assert pr_disposition({**green, "failed": 1}) == "failing"
    assert pr_disposition({**green, "pending": 1}) == "pending"
    assert pr_disposition({**green, "total": 0, "success": 0}) == "unknown"


def test_status_module_is_pure() -> None:
    # The composition-only law, pinned by walking the AST — the
    # test_cli.py:171 idiom: no subprocess import, no harness.gh import,
    # and no `.run(...)` call of any receiver (a runner call would be
    # the one way this module could reach git or gh).
    source = (Path(__file__).resolve().parents[1] / "src" / "harness" / "status.py").read_text(
        encoding="utf-8"
    )
    tree = ast.parse(source)
    for node in ast.walk(tree):
        match node:
            case ast.Import(names=names):
                assert all(alias.name != "subprocess" for alias in names)
            case ast.ImportFrom(module=module):
                assert not (module or "").startswith("harness.gh")
            case ast.Call(func=ast.Attribute(attr="run")):
                raise AssertionError("status.py must not call a runner")


# --- the CLI world (T18-T21b) ---


def _lane_paths(tmp_path: Path) -> tuple[Path, Path, Path, Path]:
    """The fixture neighbourhood: the main checkout and its three lanes.
    The lanes exist on disk so collect's per-lane tree read runs — the
    scripted child sequence must match collect's call order exactly."""
    repo = tmp_path.resolve() / "repo"
    main = repo / "main"
    return (
        main,
        repo / "taskboard-WT-active",
        repo / "taskboard-WT-dirty",
        tmp_path.resolve() / "elsewhere" / "taskboard-WT-foreign",
    )


def _porcelain(tmp_path: Path) -> str:
    main, active, dirty, foreign = _lane_paths(tmp_path)
    return (
        f"worktree {main}\nHEAD {_SHA}\nbranch refs/heads/main\n\n"
        f"worktree {active}\nHEAD {_SHA}\nbranch refs/heads/active\n\n"
        f"worktree {dirty}\nHEAD {_SHA}\nbranch refs/heads/dirty\n\n"
        f"worktree {foreign}\nHEAD {_SHA}\nbranch refs/heads/foreign\n\n"
    )


def _lane_children(*, dirty: bool) -> list[FakeResult]:
    """One lane's per-fact children, in collect's order (the lane dir
    exists): the tree read, the unique count, the contained predicate
    (merge-base, plus the cherry fallback when it fails), the upstream
    read, the gh PR list, and the target-dir helper's three reads."""
    children = [
        FakeResult(returncode=0, stdout=b" M tracked.txt\n" if dirty else b""),
        FakeResult(returncode=0, stdout=b"0\n"),
        FakeResult(returncode=0 if not dirty else 1),  # merge-base
    ]
    if dirty:
        children.append(FakeResult(returncode=0, stdout=b"+abc1234\n"))  # cherry
    children.append(FakeResult(returncode=1))  # upstream rev-parse
    children.append(FakeResult(returncode=0, stdout=b"[]"))  # gh pr list
    children.append(FakeResult(returncode=0, stdout=b"slug\n"))  # --slug
    children.append(FakeResult(returncode=0, stdout=b"/repo-target/x\n"))  # --print-only
    children.append(FakeResult(returncode=1))  # du: no target dir
    return children


def _status_runner(tmp_path: Path, extra: FakeResult | None = None) -> FakeRunner:
    children: list[FakeResult] = [
        FakeResult(returncode=0, stdout=_SHA.encode()),  # origin/main tip
        FakeResult(returncode=0, stdout=_porcelain(tmp_path).encode()),  # porcelain batch
        *_lane_children(dirty=False),  # active lane
        *_lane_children(dirty=True),  # dirty lane
        *_lane_children(dirty=False),  # foreign lane
    ]
    if extra is not None:
        # The pr_status gather resolves the watch script first (config's
        # git rev-parse --show-toplevel), then runs the status child.
        children.append(FakeResult(returncode=0, stdout=b"/repo/main\n"))
        children.append(extra)
    return FakeRunner(children)


def _green_status_child() -> FakeResult:
    return FakeResult(
        returncode=0,
        stdout=status_document(
            pr=str(_PR),
            checks=(check_row(check_class="PASS", name="CI"),),
        ),
    )


def _seams(tmp_path: Path, runner: FakeRunner) -> Seams:
    main, _active, _dirty, _foreign = _lane_paths(tmp_path)
    return Seams(
        runner=runner,
        env={"HARNESS_HOME": str(tmp_path / "home")},
        isatty=False,
        clock=FrozenClock(_NOW),
        main_checkout=main,
    )


def _seed_issues(tmp_path: Path) -> None:
    conn = issues_store.connect(tmp_path / "home" / "issues.db")
    issues_store.migrate(conn)
    upsert_issues(
        conn,
        (
            Issue(
                number=2182,
                title="the actionable one",
                state="OPEN",
                labels=("p2",),
                milestone="pipeline-harness",
            ),
            Issue(
                number=2400,
                title="another open",
                state="OPEN",
                labels=("p3",),
                milestone="pipeline-harness",
            ),
            Issue(
                number=2401, title="the closed one", state="CLOSED", milestone="pipeline-harness"
            ),
            Issue(number=2402, title="the due one", state="OPEN", labels=("p3",), milestone="v0.2"),
            Issue(number=2403, title="no milestone", state="OPEN"),
        ),
        fetched_at="2026-12-30T11:00:00+00:00",
    )
    put_enrichment(
        conn,
        Enrichment(
            number=2402,
            next_look_at="2026-12-01T00:00:00+00:00",
            upstream_last_checked_at=None,
            upstream_note=None,
            triage_state=None,
            updated_at="2026-12-30T11:00:00+00:00",
        ),
    )
    conn.close()


def _seed_ledger(tmp_path: Path) -> None:
    conn = connect(tmp_path / "home" / "ledger.db")
    migrate(conn)
    run = get_or_create_run(
        conn,
        plan_path="dispatch-plan.md",
        plan_sha256="sha",
        chunk_id=9,
        clock=FrozenClock(_NOW),
    )
    update_run(conn, run.run_id, pr=_PR)
    done = get_or_create_run(
        conn,
        plan_path="other.md",
        plan_sha256="other",
        chunk_id=8,
        clock=FrozenClock(_NOW),
    )
    conn.execute("UPDATE run SET state = 'done' WHERE run_id = ?", (done.run_id,))
    conn.close()


def _world(tmp_path: Path, *, extra_child: FakeResult | None = None) -> Seams:
    (tmp_path / "home").mkdir()
    for lane in _lane_paths(tmp_path)[1:]:
        lane.mkdir(parents=True)
    _seed_issues(tmp_path)
    _seed_ledger(tmp_path)
    return _seams(tmp_path, _status_runner(tmp_path, extra_child))


def test_status_json_composes_the_world(tmp_path: Path, capsys: pytest.CaptureFixture[str]) -> None:
    seams = _world(tmp_path, extra_child=_green_status_child())
    assert main(["--json", "status"], seams=seams) == 0
    document = json.loads(capsys.readouterr().out)
    assert document["schema"] == "harness/status"
    assert document["v"] == 1
    # One envelope (schema + v) around the one document's eight parts.
    assert set(document) == {
        "schema",
        "v",
        "due",
        "queue_top",
        "queue",
        "milestones",
        "worktrees",
        "runs",
        "prs",
        "generated_at",
    }
    assert document["queue"] == {"waiting": 0, "ejected": 0, "batch": None}
    assert [row["number"] for row in document["due"]] == [2402]
    queue = document["queue_top"]
    assert queue["count"] == 4
    assert queue["entries"][0]["number"] == 2182
    assert len(queue["entries"]) == 4
    assert document["milestones"] == [
        {"milestone": "pipeline-harness", "open": 2, "closed": 1},
        {"milestone": "v0.2", "open": 1, "closed": 0},
    ]
    assert len(document["worktrees"]) == 3
    assert {row["class"] for row in document["worktrees"]} == {"active", "dirty", "foreign"}
    assert [row["state"] for row in document["runs"]] == ["admitted"]
    assert document["runs"][0]["pr"] == _PR
    assert len(document["prs"]) == 1
    assert document["prs"][0]["checks"] == {
        "total": 1,
        "success": 1,
        "pending": 0,
        "failed": 0,
        "skipped": 0,
    }


def test_status_human_matches_golden(tmp_path: Path, capsys: pytest.CaptureFixture[str]) -> None:
    seams = _world(tmp_path, extra_child=_green_status_child())
    out_path = Path(__file__).resolve().parent / "goldens"
    assert main(["status"], seams=seams) == 0
    assert capsys.readouterr().out == (out_path / "status_summary_table.txt").read_text(
        encoding="utf-8"
    )


def test_status_exit_zero_on_empty_world(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    (tmp_path / "home").mkdir()
    runner = FakeRunner(
        [
            FakeResult(returncode=0, stdout=_SHA.encode()),  # origin/main tip
            FakeResult(returncode=0, stdout=b""),  # no registered worktree
        ]
    )
    seams = _seams(tmp_path, runner)
    assert main(["--json", "status"], seams=seams) == 0
    document = json.loads(capsys.readouterr().out)
    assert document["due"] == []
    assert document["queue_top"] == {"count": 0, "entries": []}
    assert document["milestones"] == []
    assert document["worktrees"] == []
    assert document["runs"] == []
    assert document["prs"] == []


def test_milestone_progress_cli(tmp_path: Path, capsys: pytest.CaptureFixture[str]) -> None:
    (tmp_path / "home").mkdir()
    conn = issues_store.connect(tmp_path / "home" / "issues.db")
    issues_store.migrate(conn)
    upsert_issues(
        conn,
        (
            Issue(number=1, title="a", state="OPEN", milestone="pipeline-harness"),
            Issue(number=2, title="b", state="OPEN", milestone="pipeline-harness"),
            Issue(number=3, title="c", state="CLOSED", milestone="pipeline-harness"),
            Issue(number=4, title="d", state="OPEN", milestone="v0.2"),
            Issue(number=5, title="e", state="CLOSED", milestone="unknown-x"),
        ),
        fetched_at="2026-12-30T11:00:00+00:00",
    )
    conn.close()
    seams = _seams(tmp_path, FakeRunner([]))
    assert main(["--json", "milestone", "progress"], seams=seams) == 0
    document = json.loads(capsys.readouterr().out)
    assert document["schema"] == "harness/milestone/progress"
    assert document["count"] == 3
    assert document["milestones"] == [
        {"milestone": "pipeline-harness", "open": 2, "closed": 1},
        {"milestone": "v0.2", "open": 1, "closed": 0},
        {"milestone": "unknown-x", "open": 0, "closed": 1},
    ]
    assert document["fetched_at"] == "2026-12-30T11:00:00+00:00"


def test_status_prs_unknown_row_on_read_failure(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    seams = _world(tmp_path, extra_child=FakeResult(returncode=5, stderr=b"script lost"))
    assert main(["--json", "status"], seams=seams) == 0
    document = json.loads(capsys.readouterr().out)
    assert document["prs"] == [
        {"pr": _PR, "state": None, "merge_state_status": None, "checks": None}
    ]


def test_status_queue_section_and_golden(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    """Stage-1 chunk-4 plan D17, §8: ``harness status`` includes the
    ``queue`` JSON section (waiting, ejected, batch summary) and renders
    both empty-queue ``idle`` and active-batch rows, matching the
    re-pinned golden."""
    from harness.dispatch.ledger import connect as ledger_connect
    from harness.dispatch.ledger import migrate as ledger_migrate
    from harness.queue.rows import BatchState, EntryState
    from harness.queue.store import (
        BatchPatch,
        enqueue,
        form_batch,
        mark_landed,
        transition_batch,
        transition_entry,
    )
    from harness.status import (
        QueueBatchStatus,
        QueueStatusSection,
        compose_status_document,
        status_summary_rows,
    )

    # 1. Empty queue through CLI: JSON section is empty, human table matches golden.
    empty_dir = tmp_path / "empty"
    empty_dir.mkdir()
    seams_empty = _world(empty_dir, extra_child=_green_status_child())
    assert main(["--json", "status"], seams=seams_empty) == 0
    doc_empty = json.loads(capsys.readouterr().out)
    assert doc_empty["queue"] == {"waiting": 0, "ejected": 0, "batch": None}

    # 2. Active batch + waiting + ejected through CLI ledger.
    active_dir = tmp_path / "active"
    active_dir.mkdir()
    home = active_dir / "home"
    home.mkdir()
    ledger = ledger_connect(home / "ledger.db")
    ledger_migrate(ledger)
    from harness.clock import FrozenClock

    clock = FrozenClock(datetime(2027, 1, 2, 12, 0, 0, tzinfo=UTC))
    e1, _ = enqueue(
        ledger,
        pr=101,
        branch="dx/one",
        head_sha="a" * 40,
        evidence_run_id=1,
        evidence_started_at=clock.now(),
        run_id=None,
        singleton=False,
        clock=clock,
    )
    e2, _ = enqueue(
        ledger,
        pr=102,
        branch="dx/two",
        head_sha="b" * 40,
        evidence_run_id=2,
        evidence_started_at=clock.now(),
        run_id=None,
        singleton=False,
        clock=clock,
    )
    enqueue(
        ledger,
        pr=103,
        branch="dx/three",
        head_sha="c" * 40,
        evidence_run_id=3,
        evidence_started_at=clock.now(),
        run_id=None,
        singleton=False,
        clock=clock,
    )
    e_ej, _ = enqueue(
        ledger,
        pr=104,
        branch="dx/ejected",
        head_sha="d" * 40,
        evidence_run_id=4,
        evidence_started_at=clock.now(),
        run_id=None,
        singleton=False,
        clock=clock,
    )
    batch = form_batch(ledger, members=[e1, e2], base_sha="0" * 40, clock=clock)
    transition_batch(
        ledger,
        batch.batch_id,
        sources=frozenset({BatchState.BUILDING}),
        target=BatchState.LANDING,
        clock=clock,
        patch=BatchPatch(pr=9001),
    )
    mark_landed(ledger, 101, batch_id=batch.batch_id, clock=clock)
    transition_entry(
        ledger,
        e_ej.pr,
        sources=frozenset({EntryState.WAITING}),
        target=EntryState.BATCHED,
        clock=clock,
    )
    from harness.queue.store import eject_entry

    eject_entry(ledger, e_ej.pr, reason="conflict", detail="x", clock=clock)
    ledger.close()

    runner = FakeRunner(
        [
            FakeResult(returncode=0, stdout=_SHA.encode()),
            FakeResult(returncode=0, stdout=b""),
        ]
    )
    seams_active = _seams(active_dir, runner)
    assert main(["--json", "status"], seams=seams_active) == 0
    doc_active = json.loads(capsys.readouterr().out)
    assert doc_active["queue"] == {
        "waiting": 1,
        "ejected": 1,
        "batch": {"id": 1, "state": "landing", "landed": 1, "size": 2},
    }

    # 3. Pure summary formatting for active batch.
    doc_pure = compose_status_document(
        due=(),
        queue_top=(),
        milestones=(),
        worktrees=[],
        runs=(),
        prs=[],
        generated_at="g",
        merge_queue=QueueStatusSection(
            waiting=2,
            ejected=1,
            batch=QueueBatchStatus(batch_id=7, state="landing", landed=1, size=3),
        ),
    )
    assert dict(status_summary_rows(doc_pure))["merge_queue"] == ("2 waiting; batch 7 landing 1/3")
    # And verify the golden itself shows the idle merge_queue line.
    golden = (Path(__file__).resolve().parent / "goldens" / "status_summary_table.txt").read_text(
        encoding="utf-8"
    )
    assert "merge_queue" in golden
    assert "idle" in golden
