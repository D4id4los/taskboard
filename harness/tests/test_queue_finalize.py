"""The finalize and its retry (stage-1 chunk-3 plan §6, D9, D10, D17,
§10's test_queue_finalize.py catalogue): the batch PR is commented on
and closed — never merged — the local ``queue/<n>`` branch is deleted
behind the prefix guard, and the ledger write comes last, so a retry is
a no-op. A failed close marks ``finalize_pending``; the next poll
retries terminal batches too (D9's widened readers).
"""

import json
from dataclasses import replace
from datetime import UTC, datetime
from pathlib import Path

import pytest
from fixtures.git_repo import git, git_out, make_repo_pair
from fixtures.intercept import InterceptRunner

from harness.clock import FrozenClock
from harness.dispatch.ledger import connect, migrate
from harness.errors import Usage
from harness.gh.client import GhClient
from harness.logstore import EventStore
from harness.queue.finalize import Done, FinalizePending, finalize, render_finalize_comment
from harness.queue.rows import BatchState, QueueBatch, QueueEntry
from harness.queue.seams import QueueSeams
from harness.queue.store import enqueue, finalize_pending_batches, form_batch, get_batch
from harness.runner import FakeResult

_NOW = FrozenClock(datetime(2027, 1, 2, 9, 0, 0, tzinfo=UTC))
_BATCH_PR = 55
_GOLDENS = Path(__file__).resolve().parent / "goldens"


class _Sleeper:
    """The recording sleeper fake — no real sleep, ever."""

    def __init__(self) -> None:
        self.requested: list[float] = []

    def sleep(self, seconds: float) -> None:
        self.requested.append(seconds)


class _World:
    """A green batch whose PR exists; the local branch is planted."""

    def __init__(self, tmp_path: Path) -> None:
        self.upstream, self.main = make_repo_pair(tmp_path)
        self.ledger = connect(tmp_path / "ledger.db")
        migrate(self.ledger)
        self.runner = InterceptRunner()
        self.store = EventStore(home=tmp_path / "home")
        self.home = tmp_path / "harness-home"
        self.sleeper = _Sleeper()
        self.seams = QueueSeams(
            main_checkout=self.main.resolve(),
            runner=self.runner,
            client=GhClient(runner=self.runner, clock=_NOW, sleeper=self.sleeper, store=self.store),
            ledger=self.ledger,
            store=self.store,
            clock=_NOW,
            sleeper=self.sleeper,
            home=self.home,
            scratch_dir=tmp_path / "scratch",
            watch_script=tmp_path / "pr-watch.sh",
            proc_root=tmp_path / "proc",
        )
        entry, _verdict = enqueue(
            self.ledger,
            pr=101,
            branch="feat/member-101",
            head_sha="a" * 40,
            evidence_run_id=1,
            evidence_started_at=_NOW.now(),
            run_id=None,
            singleton=False,
            clock=_NOW,
        )
        base = git_out("rev-parse", "origin/main", cwd=self.main)
        self.batch = form_batch(self.ledger, members=[entry], base_sha=base, clock=_NOW)
        self._state("green", note=None)
        git("branch", f"queue/{self.batch.batch_id}", cwd=self.main)

    def _state(self, state: str, *, note: str | None, pr: int | None = _BATCH_PR) -> QueueBatch:
        self.ledger.execute(
            "UPDATE queue_batch SET state = ?, note = ?, pr = ? WHERE batch_id = ?",
            (state, note, pr, self.batch.batch_id),
        )
        rebuilt = get_batch(self.ledger, self.batch.batch_id)
        assert rebuilt is not None
        self.batch = rebuilt
        return rebuilt

    def _script_pr(self, *, state: str, with_comment: bool = True, close_rc: int = 0) -> None:
        """The finalize's gh children: the state read, then — for an
        OPEN PR — the comment and the close."""
        self.runner.append_script(
            "gh",
            FakeResult(
                returncode=0,
                stdout=json.dumps({"number": _BATCH_PR, "title": "queue", "state": state}).encode(),
            ),
        )
        if state == "OPEN" and with_comment:
            self.runner.append_script("gh", FakeResult(returncode=0))
        if state == "OPEN":
            self.runner.append_script("gh", FakeResult(returncode=close_rc))


def test_finalize_comments_closes_and_deletes_the_branch_once(tmp_path: Path) -> None:
    world = _World(tmp_path)
    world._script_pr(state="OPEN")
    outcome = finalize(world.seams, world.batch)
    assert isinstance(outcome, Done)
    gh_calls = [c for c in world.runner.calls if c[0] == "gh"]
    assert len(gh_calls) == 3
    assert gh_calls[0][:3] == ["gh", "pr", "view"]
    # The comment rides --body-file through the run directory — never
    # the body text in argv.
    assert gh_calls[1][:3] == ["gh", "pr", "comment"]
    assert "--body-file" in gh_calls[1]
    body_path = Path(str(gh_calls[1][gh_calls[1].index("--body-file") + 1]))
    assert body_path == world.home / "runs" / f"queue-{world.batch.batch_id}" / (
        "finalize-comment.md"
    )
    assert body_path.read_text(encoding="utf-8")
    # Exactly one close, never a merge.
    assert gh_calls[2] == [
        "gh",
        "pr",
        "close",
        "55",
        "--repo",
        "D4id4los/taskboard",
        "--delete-branch",
    ]
    assert not [c for c in world.runner.calls if c[:3] == ["gh", "pr", "merge"]]
    # The local branch is gone and the ledger row says done.
    assert git_out("branch", "--list", f"queue/{world.batch.batch_id}", cwd=world.main) == ""
    row = get_batch(world.ledger, world.batch.batch_id)
    assert row is not None
    assert row.state is BatchState.LANDED
    assert row.note is None
    assert finalize_pending_batches(world.ledger) == []


def test_finalize_retry_skips_a_closed_pr_and_still_deletes_the_branch(
    tmp_path: Path,
) -> None:
    world = _World(tmp_path)
    world._state("landed", note="finalize_pending")
    world._script_pr(state="CLOSED")
    outcome = finalize(world.seams, world.batch)
    assert isinstance(outcome, Done)
    gh_calls = [c for c in world.runner.calls if c[0] == "gh"]
    # The PR's lifecycle state is read fresh; a closed PR gets nothing
    # on GitHub — no comment, no close.
    assert len(gh_calls) == 1
    assert gh_calls[0][:3] == ["gh", "pr", "view"]
    assert git_out("branch", "--list", f"queue/{world.batch.batch_id}", cwd=world.main) == ""
    row = get_batch(world.ledger, world.batch.batch_id)
    assert row is not None
    assert row.state is BatchState.LANDED
    assert row.note is None


def test_finalize_close_failure_records_finalize_pending(tmp_path: Path) -> None:
    world = _World(tmp_path)
    # The close child fails through the client's whole retry window —
    # the parkable Transport.
    world._script_pr(state="OPEN", close_rc=1)
    for _ in range(4):
        world.runner.append_script("gh", FakeResult(returncode=1))
    outcome = finalize(world.seams, world.batch)
    assert isinstance(outcome, FinalizePending)
    row = get_batch(world.ledger, world.batch.batch_id)
    assert row is not None
    assert row.state is BatchState.LANDED
    assert row.note == "finalize_pending"
    assert [b.batch_id for b in finalize_pending_batches(world.ledger)] == [world.batch.batch_id]


def test_finalize_pending_batch_is_retried_by_the_next_poll(tmp_path: Path) -> None:
    """The pending retry completes a LANDED row (PR now closed) — and an
    ABORTED row keeps its state while its note clears (D9: every
    closed-late batch PR is retried)."""
    world = _World(tmp_path)
    world._state("landed", note="finalize_pending")
    world._script_pr(state="OPEN")
    outcome = finalize(world.seams, world.batch)
    assert isinstance(outcome, Done)
    assert finalize_pending_batches(world.ledger) == []
    row = get_batch(world.ledger, world.batch.batch_id)
    assert row is not None
    assert row.state is BatchState.LANDED

    aborted_dir = tmp_path / "aborted"
    aborted_dir.mkdir()
    aborted = _World(aborted_dir)
    # The failed close marked the aborted batch pending (its abort
    # reason moved into the NOTE, D9); the retry finds the PR already
    # closed, deletes the branch, and clears the note — the state is
    # kept.
    aborted._state("aborted", note="finalize_pending")
    aborted._script_pr(state="CLOSED")
    outcome = finalize(aborted.seams, aborted.batch)
    assert isinstance(outcome, Done)
    gh_calls = [c for c in aborted.runner.calls if c[0] == "gh"]
    assert len(gh_calls) == 1  # the fresh state read; nothing on GitHub
    row = get_batch(aborted.ledger, aborted.batch.batch_id)
    assert row is not None
    assert row.state is BatchState.ABORTED
    assert row.note is None
    assert git_out("branch", "--list", f"queue/{aborted.batch.batch_id}", cwd=aborted.main) == ""


def test_finalize_refuses_a_branch_without_the_queue_prefix(tmp_path: Path) -> None:
    world = _World(tmp_path)
    world.ledger.execute(
        "UPDATE queue_batch SET branch = 'main' WHERE batch_id = ?", (world.batch.batch_id,)
    )
    refreshed = get_batch(world.ledger, world.batch.batch_id)
    assert refreshed is not None
    with pytest.raises(Usage):
        finalize(world.seams, refreshed)
    assert world.runner.calls == []


def test_render_finalize_comment_is_the_golden(tmp_path: Path) -> None:
    """The closing comment is human text on a pull request: pinned
    byte-for-byte per outcome (the house idiom for human tables), the
    member table in landing order included."""
    conn = connect(tmp_path / "ledger.db")
    migrate(conn)
    members: list[QueueEntry] = []
    for position, pr in enumerate((101, 102), start=1):
        entry, _verdict = enqueue(
            conn,
            pr=pr,
            branch=f"feat/member-{pr}",
            head_sha=format(pr, "040x"),
            evidence_run_id=1,
            evidence_started_at=_NOW.now(),
            run_id=None,
            singleton=False,
            clock=_NOW,
        )
        members.append(replace(entry, position=position))
    conn.close()
    landed = render_finalize_comment(batch_id=1, outcome="landed", note=None, members=members)
    assert landed == (_GOLDENS / "queue_finalize_comment_landed.md").read_text(encoding="utf-8")
    stopped = render_finalize_comment(
        batch_id=2, outcome="aborted", note="landing_tree_mismatch", members=members
    )
    assert stopped == (_GOLDENS / "queue_finalize_comment_aborted.md").read_text(encoding="utf-8")
