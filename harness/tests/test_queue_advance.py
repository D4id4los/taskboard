"""``advance``'s routing (stage-1 chunk-2 plan §8, §10's
test_queue_advance.py catalogue): the due step reads the batch fresh
and routes — ``building`` builds, ``testing`` waits for the evidence,
everything else is ``NotDue``, an unknown id ``NoBatch``."""

from datetime import UTC, datetime
from pathlib import Path

from fixtures.gh_json import (
    api_ok,
    cli_json,
    ruleset_detail_json,
    ruleset_list_json,
    ruleset_list_row,
)
from fixtures.git_repo import add_worktree, commit, git, git_out, make_repo_pair
from fixtures.intercept import InterceptRunner
from fixtures.pr_watch_json import check_row, status_document

from harness.clock import FrozenClock
from harness.dispatch.ledger import connect, migrate
from harness.gh.client import GhClient
from harness.gh.rulesets import ruleset_detail_argv, ruleset_list_argv
from harness.logstore import EventStore
from harness.queue.advance import advance
from harness.queue.outcomes import Built, Green, NoBatch, NotDue, NotMine
from harness.queue.rows import BatchState, QueueBatch
from harness.queue.seams import QueueSeams
from harness.queue.store import claim_build, enqueue, form_batch, get_batch
from harness.runner import FakeResult

_NOW = FrozenClock(datetime(2027, 1, 2, 9, 0, 0, tzinfo=UTC))


def _seams(tmp_path: Path, main: Path | None = None) -> tuple[InterceptRunner, QueueSeams]:
    runner = InterceptRunner()
    seams = QueueSeams(
        main_checkout=main if main is not None else tmp_path / "main",
        runner=runner,
        client=GhClient(
            runner=runner, clock=_NOW, sleeper=_NoSleep(), store=EventStore(home=tmp_path / "h")
        ),
        ledger=connect(tmp_path / "ledger.db"),
        store=EventStore(home=tmp_path / "h"),
        clock=_NOW,
        sleeper=_NoSleep(),
        home=tmp_path / "harness-home",
        scratch_dir=tmp_path / "scratch",
        watch_script=tmp_path / "pr-watch.sh",
        proc_root=tmp_path / "proc",
    )
    return runner, seams


class _NoSleep:
    def sleep(self, seconds: float) -> None:  # pragma: no cover - the loud path
        raise AssertionError(f"advance slept {seconds}s")


def _batch(seams: QueueSeams, prs: tuple[int, ...] = (101,)) -> QueueBatch:
    entries = [
        enqueue(
            seams.ledger,
            pr=pr,
            branch=f"feat/b-{pr}",
            head_sha="a" * 40,
            evidence_run_id=1,
            evidence_started_at=_NOW.now(),
            run_id=None,
            singleton=False,
            clock=_NOW,
        )[0]
        for pr in prs
    ]
    return form_batch(seams.ledger, members=entries, base_sha="b" * 40, clock=_NOW)


def test_advance_routes_each_state(tmp_path: Path) -> None:
    runner, seams = _seams(tmp_path)
    migrate(seams.ledger)
    batch = _batch(seams)
    # An unknown id: NoBatch.
    assert isinstance(advance(seams, 404), NoBatch)
    # building: the build's claim is won by "other" first, so the
    # routing reaches build_batch and its NotMine comes back — the
    # route ran without creating anything (the intercept scripts no
    # gh and refuses loudly if one ran).
    assert claim_build(seams.ledger, batch.batch_id, actor="other", clock=_NOW) is True
    assert isinstance(advance(seams, batch.batch_id), NotMine)
    # testing: the route reaches the evidence wait — the scripted wait
    # children report green and the batch goes green (the outcome
    # table's rows are §7's tests; this pins the route). The ruleset
    # reads are standing answers — part of the evidence call's contract
    # since chunk 3's D19 (#2521).
    runner.standing(ruleset_list_argv(), api_ok(ruleset_list_json(ruleset_list_row(ruleset_id=1))))
    runner.standing(
        ruleset_detail_argv(1),
        api_ok(ruleset_detail_json(ruleset_id=1, contexts=["CI"])),
    )
    seams.ledger.execute(
        "UPDATE queue_batch SET state = 'testing', pr = 55, claimed_by = NULL WHERE batch_id = ?",
        (batch.batch_id,),
    )
    runner.script(
        "bash",
        [
            FakeResult(returncode=0, stdout=b"progress\n"),
            FakeResult(returncode=0, stdout=status_document(pr="55", checks=(check_row(),))),
        ],
    )
    outcome = advance(seams, batch.batch_id)
    assert isinstance(outcome, Green)
    row = get_batch(seams.ledger, batch.batch_id)
    assert row is not None
    assert row.state is BatchState.GREEN
    # The first turn's clock starts here: a walk-driven first member
    # must age out of its turn like every other (design D6 — a NULL
    # next_since reads as age zero and would never time out).
    assert row.next_since == _NOW.now()
    # A terminal state is not due; nor is green (chunk 3 lands it).
    for state in ("split", "landed", "aborted", "green", "landing"):
        seams.ledger.execute(
            "UPDATE queue_batch SET state = ? WHERE batch_id = ?",
            (state, batch.batch_id),
        )
        assert isinstance(advance(seams, batch.batch_id), NotDue)
    row = get_batch(seams.ledger, batch.batch_id)
    assert row is not None
    assert row.state is BatchState.LANDING  # the last route moved nothing


def test_advance_building_route_builds(tmp_path: Path) -> None:
    """The building route runs the real build against the fixture pair:
    the outcome is Built (the full procedure is §5's tests; this pins
    the route)."""
    upstream, main = make_repo_pair(tmp_path)
    runner, seams = _seams(tmp_path, main=main.resolve())
    migrate(seams.ledger)
    worktree = add_worktree(main, "feat/one", "wt-adv")
    sha = commit(worktree, "feat/one (#2506)", {"one.txt": "1\n"})
    git("push", "-q", "-u", "origin", "feat/one", cwd=worktree)
    git("update-ref", "refs/pull/101/head", sha, cwd=upstream)
    entry, _ = enqueue(
        seams.ledger,
        pr=101,
        branch="feat/one",
        head_sha=sha,
        evidence_run_id=1,
        evidence_started_at=_NOW.now(),
        run_id=None,
        singleton=False,
        clock=_NOW,
    )
    base = git_out("rev-parse", "origin/main", cwd=main)
    batch = form_batch(seams.ledger, members=[entry], base_sha=base, clock=_NOW)
    runner.script(
        "gh",
        [
            FakeResult(returncode=0, stdout=cli_json()),
            FakeResult(returncode=0),
            FakeResult(
                returncode=0,
                stdout=cli_json(
                    {
                        "number": 55,
                        "url": "https://github.com/D4id4los/taskboard/pull/55",
                    }
                ),
            ),
        ],
    )
    outcome = advance(seams, batch.batch_id)
    assert isinstance(outcome, Built)
    assert outcome.pr == 55
