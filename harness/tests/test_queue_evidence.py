"""The evidence wait and its outcome table (stage-1 chunk-2 plan §7,
§10's test_queue_evidence.py catalogue): ``pr_wait`` scripted through
the intercept (real git only where a branch delete is observed), one
test per table row, typed assertions only.

The wait rides ``pr_watch``'s own outcome vocabulary — the queue adds
no green predicate of its own; every ledger write is conditional on
``testing`` and a lost condition is ``NotMine``.
"""

import json
import sqlite3
from datetime import UTC, datetime
from pathlib import Path

import pytest
from fixtures.gh_json import (
    api_ok,
    ruleset_detail_json,
    ruleset_list_json,
    ruleset_list_row,
    transport_failure,
)
from fixtures.git_repo import add_worktree, commit, git, git_out, make_repo_pair
from fixtures.intercept import InterceptRunner
from fixtures.pr_watch_json import check_row, excerpt_row, status_document

from harness.clock import FrozenClock
from harness.dispatch.ledger import connect, migrate
from harness.errors import Tooling
from harness.gh.client import GhClient
from harness.gh.rulesets import ruleset_detail_argv, ruleset_list_argv
from harness.logstore import EventStore
from harness.queue.advance import await_evidence
from harness.queue.outcomes import Aborted, AbortReason, Green, NotMine, Parked, Split
from harness.queue.rows import BatchState, EntryState, QueueEntry
from harness.queue.seams import QueueSeams
from harness.queue.store import enqueue, form_batch, get_batch, get_entry, members_of
from harness.runner import FakeResult

_NOW = FrozenClock(datetime(2027, 1, 2, 9, 0, 0, tzinfo=UTC))
_URL = "https://github.com/D4id4los/taskboard/pull/55"
_RULESET_CONTEXTS = ("CI",)


def _standing_rulesets(runner: InterceptRunner) -> None:
    """The repository's ruleset as a standing fact of the fake world
    (chunk-3 plan D19): the two reads are answered on every call, so
    the queue's scripted order models the other children only."""
    runner.standing(ruleset_list_argv(), api_ok(ruleset_list_json(ruleset_list_row(ruleset_id=1))))
    runner.standing(
        ruleset_detail_argv(1),
        api_ok(ruleset_detail_json(ruleset_id=1, contexts=list(_RULESET_CONTEXTS))),
    )


class _NoSleep:
    """The sleeper fake is LOUD: any sleep through the seam fails the
    test — the evidence wait's children do the waiting, the Python side
    never sleeps. One legitimate exception (D19): the client's bounded
    retry on an unreadable ruleset read. A world that provokes it opts
    in with ``allow_retry_sleep`` and asserts the record instead."""

    def __init__(self, *, allow_retry_sleep: bool = False) -> None:
        self.requested: list[float] = []
        self._allow_retry_sleep = allow_retry_sleep

    def sleep(self, seconds: float) -> None:
        self.requested.append(seconds)
        assert self._allow_retry_sleep, f"the evidence wait slept {seconds}s through the seam"


class _World:
    """A testing batch on a real fixture pair: the bash pr-watch
    children and the gh children are scripted; git is real."""

    def __init__(
        self,
        tmp_path: Path,
        *,
        prs: tuple[int, ...] = (101, 102),
        allow_retry_sleep: bool = False,
    ) -> None:
        self.upstream, self.main = make_repo_pair(tmp_path)
        self.ledger = connect(tmp_path / "ledger.db")
        migrate(self.ledger)
        self.runner = InterceptRunner()
        _standing_rulesets(self.runner)
        self.tmp_path = tmp_path
        self.sleeper = _NoSleep(allow_retry_sleep=allow_retry_sleep)
        self.seams = QueueSeams(
            main_checkout=self.main.resolve(),
            runner=self.runner,
            client=GhClient(
                runner=self.runner,
                clock=_NOW,
                sleeper=self.sleeper,
                store=EventStore(home=tmp_path / "home"),
            ),
            ledger=self.ledger,
            store=EventStore(home=tmp_path / "home"),
            clock=_NOW,
            sleeper=self.sleeper,
            home=tmp_path / "harness-home",
            scratch_dir=tmp_path / "scratch",
            watch_script=tmp_path / "pr-watch.sh",
            proc_root=tmp_path / "proc",
        )
        entries = []
        for index, pr in enumerate(prs, start=1):
            sha = self._member_sha(f"feat/member-{index}", pr)
            entries.append(
                _enqueue(
                    self.ledger,
                    pr=pr,
                    head_sha=sha,
                )
            )
        base = git_out("rev-parse", "origin/main", cwd=self.main)
        self.batch = form_batch(self.ledger, members=entries, base_sha=base, clock=_NOW)
        # The build's outcome row: in testing with the batch PR recorded.
        self.ledger.execute(
            "UPDATE queue_batch SET state = 'testing', pr = 55 WHERE batch_id = ?",
            (self.batch.batch_id,),
        )
        rebuilt = get_batch(self.ledger, self.batch.batch_id)
        assert rebuilt is not None
        self.batch = rebuilt

    def _member_sha(self, name: str, pr: int) -> str:
        worktree = add_worktree(self.main, name, f"wt-{name.replace('/', '-')}")
        sha = commit(worktree, f"{name} (#2506)", {name.split("/")[-1] + ".txt": "1\n"})
        git("push", "-q", "-u", "origin", name, cwd=worktree)
        git("update-ref", f"refs/pull/{pr}/head", sha, cwd=self.upstream)
        return sha

    def plant_queue_branch(self) -> None:
        """The local batch branch the retire deletes (real git)."""
        git("branch", "queue/1", cwd=self.main)

    def script_wait(self, *, exit_code: int, document: bytes) -> None:
        """The ``bash pr-watch.sh wait`` child and its follow-up
        ``status --json`` read (D4: one typed read after the child)."""
        self.runner.script(
            "bash",
            [
                FakeResult(returncode=exit_code, stdout=b"progress text\n"),
                FakeResult(returncode=0, stdout=document),
            ],
        )

    def script_retire(self, *, state: str = "OPEN") -> None:
        """The close phase of the retire: the PR read naming the state
        (``gh pr view`` is an object read — ``cli_json`` is the array
        builder and would trip the wire-drift Transport), then the
        close (its ``--delete-branch`` rides the close)."""
        self.runner.script(
            "gh",
            [
                FakeResult(
                    returncode=0,
                    stdout=json.dumps(
                        {"number": 55, "title": "queue: #101 → main", "state": state}
                    ).encode(),
                ),
                FakeResult(returncode=0),
            ],
        )


def _enqueue(conn: sqlite3.Connection, *, pr: int, head_sha: str) -> QueueEntry:
    entry, _verdict = enqueue(
        conn,
        pr=pr,
        branch=f"feat/member-{pr}",
        head_sha=head_sha,
        evidence_run_id=1,
        evidence_started_at=_NOW.now(),
        run_id=None,
        singleton=False,
        clock=_NOW,
    )
    return entry


_GREEN_DOCUMENT = status_document(pr="55", checks=(check_row(check_class="PASS", name="L1"),))


def test_evidence_green(tmp_path: Path) -> None:
    world = _World(tmp_path)
    world.script_wait(exit_code=0, document=_GREEN_DOCUMENT)
    outcome = await_evidence(world.seams, world.batch)
    assert isinstance(outcome, Green)
    row = get_batch(world.ledger, world.batch.batch_id)
    assert row is not None
    assert row.state is BatchState.GREEN


def test_evidence_behind_is_green(tmp_path: Path) -> None:
    # Every check passed and main moved under the run: the evidence is
    # complete — staleness is admit's MAIN_MOVED (plan §7); the batch
    # goes green and chunk 3 rebuilds.
    world = _World(tmp_path)
    world.script_wait(
        exit_code=3, document=status_document(pr="55", merge_state_status="BEHIND", behind=True)
    )
    outcome = await_evidence(world.seams, world.batch)
    assert isinstance(outcome, Green)
    row = get_batch(world.ledger, world.batch.batch_id)
    assert row is not None
    assert row.state is BatchState.GREEN


def test_evidence_dirty_splits(tmp_path: Path) -> None:
    world = _World(tmp_path, prs=(101, 102))
    world.plant_queue_branch()
    world.script_wait(exit_code=3, document=status_document(pr="55", merge_state_status="DIRTY"))
    world.script_retire()
    outcome = await_evidence(world.seams, world.batch)
    assert isinstance(outcome, Split)
    row = get_batch(world.ledger, world.batch.batch_id)
    assert row is not None
    assert row.state is BatchState.SPLIT
    for member in members_of(world.ledger, world.batch.batch_id):
        assert member.state is EntryState.WAITING
        assert member.singleton is True  # the split marks them (design D7)
    # The red batch's PR is dead the moment its members wait (§7):
    # the local branch is gone.
    assert git_out("branch", "--list", "queue/1", cwd=world.main) == ""


def test_evidence_dirty_batch_of_one_ejects(tmp_path: Path) -> None:
    world = _World(tmp_path, prs=(201,))
    world.plant_queue_branch()
    world.script_wait(exit_code=3, document=status_document(pr="55", merge_state_status="DIRTY"))
    world.script_retire()
    outcome = await_evidence(world.seams, world.batch)
    assert isinstance(outcome, Split)
    member = get_entry(world.ledger, 201)
    assert member is not None
    assert member.state is EntryState.EJECTED
    assert member.eject_reason == "dirty"
    row = get_batch(world.ledger, world.batch.batch_id)
    assert row is not None
    assert row.state is BatchState.ABORTED
    assert row.note == "ejected:201"


def test_evidence_failing_batch_of_one_after_a_build_departure_ejects(
    tmp_path: Path,
) -> None:
    # The build ejected 102 on a conflict and it left the batch (the
    # build's own departure contract): 101 tested alone, at position 1.
    # Red then means 101 is the culprit by definition (design D7) — an
    # ejection with the evidence, never a split back into a singleton
    # run.
    world = _World(tmp_path, prs=(101, 102))
    world.plant_queue_branch()
    world.ledger.execute(
        "UPDATE queue_entry SET state = 'ejected', eject_reason = 'conflict', "
        "batch_id = NULL, position = NULL WHERE pr = 102"
    )
    world.ledger.execute("UPDATE queue_entry SET position = 1 WHERE pr = 101")
    world.script_wait(
        exit_code=1,
        document=status_document(
            pr="55",
            checks=(check_row(check_class="FAIL", name="Test Execution"),),
            failed_excerpts=(excerpt_row(name="Test Execution"),),
        ),
    )
    world.script_retire()
    outcome = await_evidence(world.seams, world.batch)
    assert isinstance(outcome, Split)
    member = get_entry(world.ledger, 101)
    assert member is not None
    assert member.state is EntryState.EJECTED
    assert member.eject_reason == "red"
    assert member.eject_detail == "Test Execution"
    row = get_batch(world.ledger, world.batch.batch_id)
    assert row is not None
    assert row.state is BatchState.ABORTED
    assert row.note == "ejected:101"


def test_evidence_failing_splits(tmp_path: Path) -> None:
    world = _World(tmp_path)
    world.plant_queue_branch()
    world.script_wait(
        exit_code=1,
        document=status_document(
            pr="55",
            checks=(
                check_row(check_class="FAIL", name="Test Execution"),
                check_row(check_class="FAIL", name="Code Quality & Linting"),
            ),
            failed_excerpts=(
                excerpt_row(name="Test Execution"),
                excerpt_row(name="Code Quality & Linting"),
            ),
        ),
    )
    world.script_retire()
    outcome = await_evidence(world.seams, world.batch)
    assert isinstance(outcome, Split)
    row = get_batch(world.ledger, world.batch.batch_id)
    assert row is not None
    assert row.state is BatchState.SPLIT
    for member in members_of(world.ledger, world.batch.batch_id):
        assert member.state is EntryState.WAITING
        assert member.singleton is True


def test_evidence_failing_batch_of_one_ejects_with_the_failed_checks(
    tmp_path: Path,
) -> None:
    world = _World(tmp_path, prs=(201,))
    world.plant_queue_branch()
    world.script_wait(
        exit_code=1,
        document=status_document(
            pr="55",
            checks=(check_row(check_class="FAIL", name="MSRV Check"),),
            failed_excerpts=(excerpt_row(name="MSRV Check"),),
        ),
    )
    world.script_retire()
    outcome = await_evidence(world.seams, world.batch)
    assert isinstance(outcome, Split)
    member = get_entry(world.ledger, 201)
    assert member is not None
    assert member.state is EntryState.EJECTED
    assert member.eject_reason == "red"
    assert member.eject_detail == "MSRV Check"


def test_evidence_pending_timeout_counts_a_park(tmp_path: Path) -> None:
    world = _World(tmp_path)
    world.script_wait(
        exit_code=2, document=status_document(pr="55", checks=(check_row(check_class="PENDING"),))
    )
    outcome = await_evidence(world.seams, world.batch)
    assert isinstance(outcome, Parked)
    row = get_batch(world.ledger, world.batch.batch_id)
    assert row is not None
    assert row.state is BatchState.TESTING  # counted, not aborted yet
    for member in members_of(world.ledger, world.batch.batch_id):
        assert member.attempts == 1


def test_evidence_pending_timeout_third_park_aborts(tmp_path: Path) -> None:
    world = _World(tmp_path)
    # Two parks already counted on every member (the count is the
    # entry's, kept across batches — design §5).
    world.ledger.execute(
        "UPDATE queue_entry SET attempts = 2 WHERE batch_id = ?", (world.batch.batch_id,)
    )
    world.script_wait(
        exit_code=2, document=status_document(pr="55", checks=(check_row(check_class="PENDING"),))
    )
    outcome = await_evidence(world.seams, world.batch)
    assert isinstance(outcome, Aborted)
    assert outcome.reason is AbortReason.PARKED_THREE_TIMES
    row = get_batch(world.ledger, world.batch.batch_id)
    assert row is not None
    assert row.state is BatchState.ABORTED
    assert row.note == AbortReason.PARKED_THREE_TIMES.value
    for member in members_of(world.ledger, world.batch.batch_id):
        assert member.state is EntryState.WAITING
        assert member.attempts == 3  # the count is never reset (plan D9)


def test_evidence_closed_aborts(tmp_path: Path) -> None:
    world = _World(tmp_path)
    world.script_wait(exit_code=0, document=status_document(pr="55", state="CLOSED"))
    outcome = await_evidence(world.seams, world.batch)
    assert isinstance(outcome, Aborted)
    assert outcome.reason is AbortReason.BATCH_PR_CLOSED
    row = get_batch(world.ledger, world.batch.batch_id)
    assert row is not None
    assert row.state is BatchState.ABORTED
    assert row.note == AbortReason.BATCH_PR_CLOSED.value
    for member in members_of(world.ledger, world.batch.batch_id):
        assert member.state is EntryState.WAITING


def test_evidence_unknown_merge_state_is_tooling(tmp_path: Path) -> None:
    # P3: a merge state the script never yields is could-not-check —
    # no write, never green.
    world = _World(tmp_path)
    world.script_wait(exit_code=3, document=status_document(pr="55", merge_state_status="UNKNOWN"))
    with pytest.raises(Tooling):
        await_evidence(world.seams, world.batch)
    row = get_batch(world.ledger, world.batch.batch_id)
    assert row is not None
    assert row.state is BatchState.TESTING  # unchanged


def test_evidence_loser_after_a_lost_condition_is_not_mine(tmp_path: Path) -> None:
    # The batch left testing before the write: every conditional write
    # matches no row and the outcome is NotMine (§7's law).
    world = _World(tmp_path)
    world.ledger.execute(
        "UPDATE queue_batch SET state = 'green' WHERE batch_id = ?", (world.batch.batch_id,)
    )
    world.script_wait(exit_code=0, document=_GREEN_DOCUMENT)
    outcome = await_evidence(world.seams, world.batch)
    assert isinstance(outcome, NotMine)


def test_evidence_split_retires_the_batch_pr(tmp_path: Path) -> None:
    world = _World(tmp_path)
    world.plant_queue_branch()
    world.script_wait(
        exit_code=1,
        document=status_document(
            pr="55",
            checks=(check_row(check_class="FAIL"),),
            failed_excerpts=(excerpt_row(name="check"),),
        ),
    )
    world.script_retire()
    outcome = await_evidence(world.seams, world.batch)
    assert isinstance(outcome, Split)
    # Exactly one pr close naming the batch PR — and no pr merge
    # anywhere (P1: nothing lands).
    closes = [c for c in world.runner.calls if c[:3] == ["gh", "pr", "close"]]
    assert closes == [
        ["gh", "pr", "close", "55", "--repo", "D4id4los/taskboard", "--delete-branch"]
    ]
    assert not [c for c in world.runner.calls if c[:3] == ["gh", "pr", "merge"]]
    assert git_out("branch", "--list", "queue/1", cwd=world.main) == ""


# --- the ruleset's required contexts (chunk-3 plan D19, #2521) ---


def _bash_children(runner: InterceptRunner) -> list[list[str]]:
    return [c for c in runner.calls if c[0] == "bash"]


def _queue_notes(ledger: sqlite3.Connection) -> list[dict[str, object]]:
    rows = ledger.execute("SELECT data_json FROM event WHERE kind = 'note' ORDER BY id").fetchall()
    return [
        json.loads(str(row[0]))
        for row in rows
        if json.loads(str(row[0])).get("verb") == "dispatch.queue"
    ]


def test_await_evidence_passes_the_rulesets_required_contexts(tmp_path: Path) -> None:
    """The wait's verdict is the ruleset's REQUIRED checks: both verb
    children carry the ``--required`` filter; a clean green NOTE carries
    no advisory key."""
    world = _World(tmp_path)
    world.script_wait(exit_code=0, document=_GREEN_DOCUMENT)
    outcome = await_evidence(world.seams, world.batch)
    assert isinstance(outcome, Green)
    children = _bash_children(world.runner)
    assert len(children) == 2
    for argv in children:
        assert argv[-2:] == ["--required", "CI"]
    notes = _queue_notes(world.ledger)
    assert [note.get("action") for note in notes] == ["evidence"]
    assert "advisory_failed" not in notes[0]
    assert "required_contexts" not in notes[0]
    assert world.sleeper.requested == []


def test_await_evidence_green_with_a_failed_advisory_check_is_green(tmp_path: Path) -> None:
    """A red advisory check neither fails the wait nor turns the batch
    red: the evidence NOTE names it, the green rule holds."""
    world = _World(tmp_path)
    world.script_wait(
        exit_code=0,
        document=status_document(
            pr="55",
            checks=(
                check_row(check_class="PASS", name="CI"),
                check_row(check_class="FAIL", name="Code Coverage", required=False),
            ),
        ),
    )
    outcome = await_evidence(world.seams, world.batch)
    assert isinstance(outcome, Green)
    row = get_batch(world.ledger, world.batch.batch_id)
    assert row is not None
    assert row.state is BatchState.GREEN
    notes = _queue_notes(world.ledger)
    assert [note.get("action") for note in notes] == ["evidence"]
    assert notes[0]["advisory_failed"] == ["Code Coverage"]


def test_await_evidence_unreadable_ruleset_counts_every_check(tmp_path: Path) -> None:
    """An unreadable ruleset is NOT a park: the filter falls back to
    empty — every check deciding, the pre-#2521 behaviour — under one
    NOTE; the outcome table is unchanged. The client's bounded retry
    is the one sleep through the seam — recorded, never real."""
    world = _World(tmp_path, allow_retry_sleep=True)
    world.runner.standing(ruleset_list_argv(), transport_failure())
    world.script_wait(exit_code=0, document=_GREEN_DOCUMENT)
    outcome = await_evidence(world.seams, world.batch)
    assert isinstance(outcome, Green)
    assert world.sleeper.requested
    children = _bash_children(world.runner)
    assert len(children) == 2
    for argv in children:
        assert "--required" not in argv
    notes = _queue_notes(world.ledger)
    actions = [note.get("action") for note in notes]
    assert actions.count("evidence") == 2  # the unknown NOTE + the verdict NOTE
    unknown = [note for note in notes if note.get("required_contexts") == "unknown"]
    assert len(unknown) == 1
    assert unknown[0]["action"] == "evidence"
    row = get_batch(world.ledger, world.batch.batch_id)
    assert row is not None
    assert row.state is BatchState.GREEN
